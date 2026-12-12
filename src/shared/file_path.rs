use core::cmp::Ordering;
use core::fmt::{self, Display, Formatter};
use core::iter;
use std::borrow::Cow;
use std::ffi::OsStr;
use std::path::{self, Component, Path, PathBuf};
use std::sync::OnceLock;

use crate::shared::Str;

static SHOWN_FROM: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FilePath(pub PathBuf);

impl FilePath {
    pub fn base(path: &str) -> Option<&str> {
        Path::new(path).file_name().and_then(OsStr::to_str)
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

    pub(crate) fn has_any(&self, chars: &str) -> bool {
        self.0
            .to_string_lossy()
            .contains(|ch: char| chars.contains(ch))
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

    pub(crate) fn show_from(inside: PathBuf) {
        let _set: Result<(), PathBuf> = SHOWN_FROM.set(inside);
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
