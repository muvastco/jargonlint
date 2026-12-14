use core::fmt::{Display, Write as _};
use core::slice;
use std::env;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write as _};
use std::path::{self, Path, PathBuf};
use std::process;

use crate::model::{AppError, RunError, Source};
use crate::repo::io::Log;
use crate::shared::{Cause, FilePath, Str};

#[derive(Debug)]
pub(crate) struct Storage;

impl Storage {
    pub(crate) fn absolute(path: PathBuf) -> FilePath {
        match path::absolute(&path) {
            Ok(full) => FilePath(full),
            Err(_kept) => FilePath(path),
        }
    }

    fn binary(bytes: &[u8], bom: char, binary_bytes: usize) -> bool {
        let utf16 = u16::try_from(u32::from(bom)).is_ok_and(|unit| {
            bytes.starts_with(&unit.to_le_bytes()) || bytes.starts_with(&unit.to_be_bytes())
        });
        !utf16 && bytes.iter().take(binary_bytes).any(|byte| *byte == u8::MIN)
    }

    pub(crate) fn create(path: FilePath, text: &str) -> AppError<FilePath> {
        let open = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path.0);
        let written = match open {
            Ok(mut file) => file.write_all(text.as_bytes()).inspect_err(|_| {
                let _: Option<()> = fs::remove_file(&path.0).ok();
            }),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                return Err(RunError::Exists { path });
            }
            Err(error) => Err(error),
        };
        match written {
            Ok(()) => Ok(path),
            Err(source) => Err(RunError::Write {
                path,
                source: Cause(Box::new(source)),
            }),
        }
    }

    pub(crate) fn decode(path: FilePath, read: io::Result<Vec<u8>>) -> AppError<Source> {
        match read.map(Str::from_utf8) {
            Ok(Ok(text)) => Ok(Source { path, text }),
            Ok(Err(_bytes)) => Err(RunError::Encoding { path }),
            Err(source) => Err(RunError::Read {
                path,
                source: Cause(Box::new(source)),
            }),
        }
    }

    pub(crate) fn exe() -> AppError<FilePath> {
        match env::current_exe() {
            Ok(path) => Ok(Self::absolute(path)),
            Err(source) => Err(RunError::Binary {
                source: Cause(Box::new(source)),
            }),
        }
    }

    pub(crate) fn exists(path: &FilePath) -> bool {
        !matches!(fs::metadata(&path.0), Err(error) if error.kind() == io::ErrorKind::NotFound)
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
        let config = FilePath(found.join(name));
        if !Self::inside(&config, &[FilePath(found.to_path_buf())]) {
            return Err(RunError::Outside { path: config });
        }
        Self::move_into(found, &config.0)
    }

    pub(crate) fn here() -> FilePath {
        match env::current_dir() {
            Ok(here) => FilePath(here),
            Err(_gone) => FilePath(PathBuf::default()),
        }
    }

    pub(crate) fn inside(path: &FilePath, folders: &[FilePath]) -> bool {
        fs::canonicalize(&path.0).is_ok_and(|full| {
            folders.iter().any(|folder| {
                fs::canonicalize(&folder.0).is_ok_and(|folder| full.starts_with(folder))
            })
        })
    }

    pub(crate) fn is_link(path: &FilePath) -> bool {
        path.0.is_symlink()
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
            path: FilePath(config.to_path_buf()),
            source: Cause(Box::new(source)),
        })?;
        FilePath::show_from(inside.to_path_buf());
        Ok(Some(inside.to_path_buf()))
    }

    pub(crate) fn move_into_config(config: PathBuf) -> AppError<(PathBuf, Option<PathBuf>)> {
        let full = match env::current_dir() {
            Ok(here) => FilePath::rebase(&here, config),
            Err(_unknown) => Self::absolute(config).0,
        };
        let inside = match full.parent() {
            Some(folder) => Self::move_into(folder, &full)?,
            None => None,
        };
        Ok((full, inside))
    }

    pub(crate) fn read(path: FilePath) -> AppError<Source> {
        let read = fs::read(&path.0);
        Self::decode(path, read)
    }

    pub(crate) fn read_if_text(
        path: FilePath,
        bom: char,
        binary_bytes: usize,
    ) -> AppError<Option<Source>> {
        match fs::read(&path.0).map(Str::from_utf8) {
            Ok(Ok(text)) if Self::binary(text.as_bytes(), bom, binary_bytes) => Ok(None),
            Ok(Ok(text)) => Ok(Some(Source { path, text })),
            Ok(Err(error))
                if Str::from_utf8(Str::utf16(error.as_bytes().to_vec(), bom)).is_ok() =>
            {
                Err(RunError::Utf16 { path })
            }
            Ok(Err(_bytes)) => Ok(None),
            Err(error) => Self::decode(path, Err(error)).map(Some),
        }
    }

    pub(crate) fn read_or_empty(path: FilePath) -> AppError<Source> {
        match fs::read(&path.0) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Log::no_config(&path);
                Self::decode(path, Ok(Vec::with_capacity(usize::MIN)))
            }
            read => Self::decode(path, read),
        }
    }

    pub(crate) fn read_text(
        path: FilePath,
        bom: char,
        binary_bytes: usize,
    ) -> AppError<Option<Source>> {
        let read = fs::read(&path.0);
        if read
            .as_ref()
            .is_ok_and(|bytes| Self::binary(bytes, bom, binary_bytes))
        {
            return Ok(None);
        }
        Self::decode(path, read.map(|bytes| Str::utf16(bytes, bom))).map(Some)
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

    pub(crate) fn roots(paths: &[Str]) -> AppError<Vec<FilePath>> {
        let here = Self::here();
        paths
            .iter()
            .map(|path| {
                let path = FilePath::from(path.as_ref());
                if Self::exists(&path) && !Self::inside(&path, slice::from_ref(&here)) {
                    return Err(RunError::Outside { path });
                }
                Ok(path)
            })
            .collect()
    }

    pub(crate) fn same(path: &FilePath, other: &FilePath) -> bool {
        matches!(
            (fs::canonicalize(&path.0), fs::canonicalize(&other.0)),
            (Ok(left), Ok(right)) if left == right
        )
    }

    pub(crate) fn save(path: FilePath, text: &str) -> AppError<()> {
        let written = fs::canonicalize(&path.0).and_then(|target| Self::replace(&target, text));
        written.map_err(|source| RunError::Write {
            path,
            source: Cause(Box::new(source)),
        })
    }

    pub(crate) fn write<Text>(path: FilePath, report: &Text) -> AppError<()>
    where
        Text: Display,
    {
        let written = File::create(&path.0).and_then(|file| {
            let mut out = BufWriter::new(file);
            write!(out, "{report}")?;
            out.flush()
        });
        written.map_err(|source| RunError::Write {
            path,
            source: Cause(Box::new(source)),
        })
    }
}
