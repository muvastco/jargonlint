use crate::model::{Cause, FilePath, Str};

#[derive(Debug)]
pub enum RunError {
    Builtin { source: Cause },
    Config { path: FilePath, source: Cause },
    Encoding { path: FilePath },
    Exists { path: FilePath },
    Hole { language: Str, open: Str },
    ExitFailed { path: FilePath, code: u8 },
    Invalid { source: Cause },
    NameAffix { case: Str },
    NameCase { case: Str },
    NameKind { kind: Str },
    NamePreset { preset: Str },
    NameProbe { case: Str },
    NameSet { set: Str },
    NameStyle { case: Str, style: Str },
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
