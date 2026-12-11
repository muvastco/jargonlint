use core::cmp::Ordering;
use core::fmt::{self, Display, Formatter, Write as _};
use core::iter;
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read as _, Write as _};
use std::path::{self, Component, Path, PathBuf};
use std::process;

use crate::model::{AppError, RunError, Source, Str};
use crate::shared::{Cause, Log};

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FilePath(pub PathBuf);

impl FilePath {
    pub fn base(path: &str) -> Option<&str> {
        Path::new(path).file_name().and_then(OsStr::to_str)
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
        let text = read
            .map_err(|source| Cause(Box::new(source)))
            .and_then(|bytes| Str::from_utf8(bytes).map_err(|source| Cause(Box::new(source))));
        match text {
            Ok(text) => Ok(Source { path: self, text }),
            Err(source) => Err(RunError::Read { path: self, source }),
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

    pub fn here() -> Self {
        match env::current_dir() {
            Ok(here) => Self(here),
            Err(_gone) => Self(PathBuf::default()),
        }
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

    pub(crate) fn read_if_text(self, bom: char) -> AppError<Option<Source>> {
        match fs::read(&self.0).map(Str::from_utf8) {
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

    pub(crate) fn read_stdin(self, bom: char) -> AppError<Source> {
        let mut bytes = Vec::with_capacity(usize::MIN);
        let read = io::stdin()
            .read_to_end(&mut bytes)
            .map(|_| Self::utf16(bytes, bom));
        self.decode(read)
    }

    pub(crate) fn read_text(self, bom: char) -> AppError<Source> {
        let read = fs::read(&self.0).map(|bytes| Self::utf16(bytes, bom));
        self.decode(read)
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
            .map_err(|source| RunError::Write {
                path: self,
                source: Cause(Box::new(source)),
            })
    }
}

impl Display for FilePath {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0.display(), f)
    }
}

impl From<&str> for FilePath {
    fn from(path: &str) -> Self {
        Self(PathBuf::from(path))
    }
}
