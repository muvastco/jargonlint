use core::cmp::Ordering;
use core::fmt::{self, Display, Formatter, Write as _};
use core::{iter, slice};
use std::borrow::Cow;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read as _, Write as _};
use std::path::{self, Component, Path, PathBuf};
use std::process;
use std::sync::OnceLock;

use crate::model::{AppError, RunError, Source};
use crate::shared::{Cause, Log, Str};

static SHOWN_FROM: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FilePath(pub PathBuf);

impl FilePath {
    pub(crate) fn absolute(path: PathBuf) -> Self {
        match path::absolute(&path) {
            Ok(full) => Self(full),
            Err(_kept) => Self(path),
        }
    }

    pub fn base(path: &str) -> Option<&str> {
        Path::new(path).file_name().and_then(OsStr::to_str)
    }

    fn binary(bytes: &[u8], bom: char, binary_bytes: usize) -> bool {
        let utf16 = u16::try_from(u32::from(bom)).is_ok_and(|unit| {
            bytes.starts_with(&unit.to_le_bytes()) || bytes.starts_with(&unit.to_be_bytes())
        });
        !utf16 && bytes.iter().take(binary_bytes).any(|byte| *byte == u8::MIN)
    }

    pub(crate) fn create(self, text: &str) -> AppError<Self> {
        let open = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.0);
        let written = match open {
            Ok(mut file) => file.write_all(text.as_bytes()).inspect_err(|_| {
                let _: Option<()> = fs::remove_file(&self.0).ok();
            }),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                return Err(RunError::Exists { path: self });
            }
            Err(error) => Err(error),
        };
        match written {
            Ok(()) => Ok(self),
            Err(source) => Err(RunError::Write {
                path: self,
                source: Cause(Box::new(source)),
            }),
        }
    }

    fn decode(self, read: io::Result<Vec<u8>>) -> AppError<Source> {
        match read.map(Str::from_utf8) {
            Ok(Ok(text)) => Ok(Source { path: self, text }),
            Ok(Err(_bytes)) => Err(RunError::Encoding { path: self }),
            Err(source) => Err(RunError::Read {
                path: self,
                source: Cause(Box::new(source)),
            }),
        }
    }

    pub fn ends(&self) -> Vec<&str> {
        let Some(name) = self.name() else {
            return Vec::with_capacity(usize::MIN);
        };
        let mut ends: Vec<&str> = iter::successors(Some(Path::new(name)), |path| {
            path.file_stem().map(Path::new)
        })
        .map_while(|path| {
            let end = path.extension()?;
            name.get(path.as_os_str().len() - end.len()..)
        })
        .collect();
        ends.reverse();
        ends
    }

    pub fn ends_in(&self, ends: &[Str]) -> bool {
        let path = self.0.as_os_str().as_encoded_bytes();
        ends.iter().any(|end| path.ends_with(end.as_bytes()))
    }

    pub(crate) fn exists(&self) -> bool {
        !matches!(fs::metadata(&self.0), Err(error) if error.kind() == io::ErrorKind::NotFound)
    }

    pub(crate) fn find_config(name: &str, git: &str) -> AppError<Option<PathBuf>> {
        let Ok(here) = env::current_dir() else {
            return Ok(None);
        };
        let Some(found) = here
            .ancestors()
            .find(|folder| folder.join(name).is_file() || folder.join(git).exists())
            .filter(|folder| folder.join(name).is_file())
        else {
            return Ok(None);
        };
        let config = Self(found.join(name));
        if !config.inside(&[Self(found.to_path_buf())]) {
            return Err(RunError::Outside { path: config });
        }
        Self::move_into(found, &config.0)
    }

    pub(crate) fn has_any(&self, chars: &str) -> bool {
        self.0
            .to_string_lossy()
            .contains(|ch: char| chars.contains(ch))
    }

    pub fn here() -> Self {
        match env::current_dir() {
            Ok(here) => Self(here),
            Err(_gone) => Self(PathBuf::default()),
        }
    }

    pub(crate) fn inside(&self, folders: &[Self]) -> bool {
        fs::canonicalize(&self.0).is_ok_and(|full| {
            folders.iter().any(|folder| {
                fs::canonicalize(&folder.0).is_ok_and(|folder| full.starts_with(folder))
            })
        })
    }

    pub fn is_link(&self) -> bool {
        self.0.is_symlink()
    }

    fn move_into(found: &Path, config: &Path) -> AppError<Option<PathBuf>> {
        let Ok(here) = env::current_dir() else {
            return Ok(None);
        };
        let Ok(inside) = here.strip_prefix(found) else {
            return Ok(None);
        };
        if inside.as_os_str().is_empty() {
            return Ok(None);
        }
        env::set_current_dir(found).map_err(|source| RunError::Read {
            path: Self(config.to_path_buf()),
            source: Cause(Box::new(source)),
        })?;
        let _set: Result<(), PathBuf> = SHOWN_FROM.set(inside.to_path_buf());
        Ok(Some(inside.to_path_buf()))
    }

    pub(crate) fn move_into_config(config: PathBuf) -> AppError<(PathBuf, Option<PathBuf>)> {
        let full = match env::current_dir() {
            Ok(here) => Self::rebase(&here, config),
            Err(_unknown) => Self::absolute(config).0,
        };
        let inside = match full.parent() {
            Some(folder) => Self::move_into(folder, &full)?,
            None => None,
        };
        Ok((full, inside))
    }

    pub fn name(&self) -> Option<&str> {
        self.0.file_name().and_then(OsStr::to_str)
    }

    pub fn order(&self, other: &Self) -> Ordering {
        let place = |byte: &u8| {
            if path::is_separator(char::from(*byte)) {
                u8::MIN
            } else {
                *byte
            }
        };
        let mine = self.0.as_os_str().as_encoded_bytes().iter().map(place);
        mine.cmp(other.0.as_os_str().as_encoded_bytes().iter().map(place))
    }

    pub fn parts(&self, here: &Self, root: &Self) -> Option<Vec<Str>> {
        let full = here.0.join(&self.0);
        full.strip_prefix(&root.0)
            .ok()
            .map_or_else(|| self.0.as_path(), |inside| inside)
            .components()
            .filter_map(|part| match part {
                Component::Normal(part) => Some(part.to_str().map(Str::from)),
                Component::CurDir
                | Component::ParentDir
                | Component::Prefix(_)
                | Component::RootDir => None,
            })
            .collect()
    }

    pub(crate) fn read(self) -> AppError<Source> {
        let read = fs::read(&self.0);
        self.decode(read)
    }

    pub(crate) fn read_if_text(self, bom: char, binary_bytes: usize) -> AppError<Option<Source>> {
        match fs::read(&self.0).map(Str::from_utf8) {
            Ok(Ok(text)) if Self::binary(text.as_bytes(), bom, binary_bytes) => Ok(None),
            Ok(Ok(text)) => Ok(Some(Source { path: self, text })),
            Ok(Err(error))
                if Str::from_utf8(Self::utf16(error.as_bytes().to_vec(), bom)).is_ok() =>
            {
                Err(RunError::Utf16 { path: self })
            }
            Ok(Err(_bytes)) => Ok(None),
            Err(error) => self.decode(Err(error)).map(Some),
        }
    }

    pub(crate) fn read_or_empty(self) -> AppError<Source> {
        match fs::read(&self.0) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Log::no_config(&self);
                self.decode(Ok(Vec::with_capacity(usize::MIN)))
            }
            read => self.decode(read),
        }
    }

    pub(crate) fn read_stdin(self, bom: char, max: u64) -> AppError<Source> {
        let mut bytes = Vec::with_capacity(usize::MIN);
        let read = io::stdin()
            .take(max.saturating_add(u64::from(true)))
            .read_to_end(&mut bytes);
        if read.is_ok() && u64::try_from(bytes.len()).map_or(true, |len| len > max) {
            return Err(RunError::TooBig { path: self, max });
        }
        self.decode(read.map(|_| Self::utf16(bytes, bom)))
    }

    pub(crate) fn read_text(self, bom: char, binary_bytes: usize) -> AppError<Option<Source>> {
        let read = fs::read(&self.0);
        if read
            .as_ref()
            .is_ok_and(|bytes| Self::binary(bytes, bom, binary_bytes))
        {
            return Ok(None);
        }
        self.decode(read.map(|bytes| Self::utf16(bytes, bom)))
            .map(Some)
    }

    pub(crate) fn rebase(inside: &Path, path: PathBuf) -> PathBuf {
        if path.is_absolute() {
            return path;
        }
        let mut out = PathBuf::new();
        for part in inside.join(path).components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir
                    if matches!(out.components().next_back(), Some(Component::Normal(_))) =>
                {
                    let _gone = out.pop();
                }
                Component::ParentDir
                | Component::Normal(_)
                | Component::Prefix(_)
                | Component::RootDir => out.push(part),
            }
        }
        if out.as_os_str().is_empty() {
            out.push(Component::CurDir);
        }
        out
    }

    fn replace(target: &Path, text: &str) -> io::Result<()> {
        let mut temp = OsString::from(target);
        write!(temp, ".{}.tmp", process::id()).map_err(io::Error::other)?;
        let written = fs::metadata(target)
            .map(|meta| meta.permissions())
            .and_then(|permissions| {
                fs::write(&temp, text)?;
                fs::set_permissions(&temp, permissions)?;
                fs::rename(&temp, target)
            });
        if written.is_err() {
            let _removed: io::Result<()> = fs::remove_file(&temp);
        }
        written
    }

    pub(crate) fn roots(paths: &[Str]) -> AppError<Vec<Self>> {
        let here = Self::here();
        paths
            .iter()
            .map(|path| {
                let path = Self::from(path.as_ref());
                if path.exists() && !path.inside(slice::from_ref(&here)) {
                    return Err(RunError::Outside { path });
                }
                Ok(path)
            })
            .collect()
    }

    pub(crate) fn same(&self, other: &Self) -> bool {
        matches!(
            (fs::canonicalize(&self.0), fs::canonicalize(&other.0)),
            (Ok(left), Ok(right)) if left == right
        )
    }

    pub(crate) fn save(self, text: &str) -> AppError<()> {
        let written = fs::canonicalize(&self.0).and_then(|target| Self::replace(&target, text));
        written.map_err(|source| RunError::Write {
            path: self,
            source: Cause(Box::new(source)),
        })
    }

    pub(crate) fn shown(&self) -> Cow<'_, Path> {
        let Some(from) = SHOWN_FROM.get().filter(|_from| self.0.is_relative()) else {
            return Cow::Borrowed(self.0.as_path());
        };
        let mut from = from.components().peekable();
        let mut path = self
            .0
            .components()
            .filter(|part| *part != Component::CurDir)
            .peekable();
        while let (Some(left), Some(right)) = (from.peek(), path.peek())
            && left == right
        {
            let _same = (from.next(), path.next());
        }
        let mut out: PathBuf = from.map(|_up| Component::ParentDir).collect();
        out.extend(path);
        if out.as_os_str().is_empty() {
            out.push(Component::CurDir);
        }
        Cow::Owned(out)
    }

    fn utf16(bytes: Vec<u8>, bom: char) -> Vec<u8> {
        [u16::from_le_bytes, u16::from_be_bytes]
            .into_iter()
            .find_map(|order| {
                let (pairs, rest) = bytes.as_chunks::<{ size_of::<u16>() }>();
                if !rest.is_empty() {
                    return None;
                }
                let mut chars = char::decode_utf16(pairs.iter().copied().map(order));
                if chars.next()?.ok()? != bom {
                    return None;
                }
                chars.collect::<Result<String, _>>().ok()
            })
            .map_or(bytes, String::into_bytes)
    }

    pub(crate) fn write<Text>(self, report: &Text) -> AppError<()>
    where
        Text: Display,
    {
        let written = File::create(&self.0).and_then(|file| {
            let mut out = BufWriter::new(file);
            write!(out, "{report}")?;
            out.flush()
        });
        written.map_err(|source| RunError::Write {
            path: self,
            source: Cause(Box::new(source)),
        })
    }

    pub(crate) fn write_stdout<Text>(self, report: &Text, bytes: usize) -> AppError<()>
    where
        Text: Display,
    {
        let mut out = BufWriter::with_capacity(bytes, io::stdout().lock());
        write!(out, "{report}")
            .and_then(|()| out.flush())
            .or_else(|error| {
                (error.kind() == io::ErrorKind::BrokenPipe)
                    .then_some(())
                    .ok_or(error)
            })
            .map_err(|source| RunError::Write {
                path: self,
                source: Cause(Box::new(source)),
            })
    }
}

impl Display for FilePath {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.shown().display(), f)
    }
}

impl From<&str> for FilePath {
    fn from(path: &str) -> Self {
        Self(PathBuf::from(path))
    }
}
