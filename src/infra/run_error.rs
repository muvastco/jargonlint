use core::error::Error;
use core::fmt::{self, Display, Formatter};

use crate::infra::Cause;
use crate::models::{FilePath, Str};

#[derive(Debug)]
pub enum RunError {
    Builtin { source: Cause },
    Config { path: FilePath, source: Cause },
    Exists { path: FilePath },
    ExitFailed { path: FilePath, code: u8 },
    Invalid { source: Cause },
    NoParser { language: Str },
    NoWords { path: FilePath },
    NotFinite { text: Str },
    Parser { language: Str, source: Cause },
    Read { path: FilePath, source: Cause },
    Sniff { pattern: Str, source: Cause },
    Token { language: Str, token: Str },
    Utf16 { path: FilePath },
    Walk { source: Cause },
    Write { path: FilePath, source: Cause },
}

impl Display for RunError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Builtin { source: _source } => write!(f, "cannot parse the builtin settings"),
            Self::Config {
                path,
                source: _source,
            } => write!(f, "cannot parse {path}"),
            Self::Exists { path } => write!(f, "{path} already exists"),
            Self::ExitFailed { path, code } => write!(
                f,
                "{path} sets rules.exit_failed to {code}, which clean or hits use"
            ),
            Self::Invalid { source: _source } => write!(f, "settings have invalid values"),
            Self::NoParser { language } => write!(f, "no parser is named {language}"),
            Self::NoWords { path } => write!(f, "{path} has no words.allowed list"),
            Self::NotFinite { text } => write!(f, "{text} is not a finite number"),
            Self::Parser {
                language,
                source: _source,
            } => write!(f, "cannot build the {language} parser"),
            Self::Read {
                path,
                source: _source,
            } => write!(f, "cannot read {path}"),
            Self::Sniff {
                pattern,
                source: _source,
            } => write!(f, "cannot build the rules.syntax.sniff pattern {pattern}"),
            Self::Token { language, token } => {
                write!(
                    f,
                    "the {language} parser names {token}, which is not in its tokens"
                )
            }
            Self::Utf16 { path } => write!(f, "{path} is UTF-16, which strip cannot write"),
            Self::Walk { source: _source } => write!(f, "cannot list files"),
            Self::Write {
                path,
                source: _source,
            } => write!(f, "cannot write {path}"),
        }
    }
}

impl Error for RunError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Builtin { source } | Self::Invalid { source } | Self::Walk { source } => {
                Some(source)
            }
            Self::Config {
                path: _path,
                source,
            }
            | Self::Read {
                path: _path,
                source,
            }
            | Self::Write {
                path: _path,
                source,
            } => Some(source),
            Self::Parser {
                language: _language,
                source,
            } => Some(source),
            Self::Sniff {
                pattern: _pattern,
                source,
            } => Some(source),
            Self::Exists { path: _path }
            | Self::NoWords { path: _path }
            | Self::Utf16 { path: _path } => None,
            Self::ExitFailed {
                path: _path,
                code: _code,
            } => None,
            Self::NoParser {
                language: _language,
            } => None,
            Self::NotFinite { text: _text } => None,
            Self::Token {
                language: _language,
                token: _token,
            } => None,
        }
    }
}
