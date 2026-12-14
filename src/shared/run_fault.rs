use core::error::Error;
use core::fmt::{self, Display, Formatter};

use crate::model::RunError;

#[derive(Debug)]
pub struct RunFault(pub RunError);

impl Display for RunFault {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match &self.0 {
            RunError::Binary { source: _source } => {
                write!(f, "cannot find the path of this binary")
            }
            RunError::Builtin { source: _source } => write!(f, "cannot parse the builtin settings"),
            RunError::Config {
                path,
                source: _source,
            } => write!(f, "cannot parse {path}"),
            RunError::NoBranch => write!(f, "HEAD is on no branch, so pass the branch name"),
            RunError::Exists { path } => write!(f, "{path} already exists"),
            RunError::Git { source: _source } => write!(f, "cannot run git"),
            RunError::GitFixed => write!(
                f,
                "a config file cannot set git.commit.log or git.branch.current"
            ),
            RunError::GitFailed { text } => write!(f, "git failed: {text}"),
            RunError::Hole { language, open } => write!(
                f,
                "the {language} region {open} lists a hole kind per group, so the region needs a holes pattern with that many groups and no interpolate"
            ),
            RunError::ExitFailed { path, code } => write!(
                f,
                "{path} sets output.exit_failed to {code}, which clean or hits use"
            ),
            RunError::Invalid { source: _source } => write!(f, "settings have invalid values"),
            RunError::NameAffix { case } => write!(
                f,
                "case {case} is a pattern case, so its rules cannot have a prefix or suffix"
            ),
            RunError::NameCase { case } => write!(f, "no case in path.cases is named {case}"),
            RunError::NameKind { kind } => write!(
                f,
                "no kind in path.kind_letters or path.word_sets is named {kind}"
            ),
            RunError::NamePreset { preset } => {
                write!(f, "no preset in path.preset is named {preset}")
            }
            RunError::NameProbe { case } => write!(
                f,
                "case {case} does not split back into the words the case renders"
            ),
            RunError::NameSet { set } => write!(
                f,
                "path.word_sets.{set} has the name of a kind in path.kind_letters"
            ),
            RunError::NameStyle { case, style } => write!(
                f,
                "case {case} uses style {style}, which is not in path.styles"
            ),
            RunError::NoParser { language } => write!(f, "no parser is named {language}"),
            RunError::Missing { path, glob: false } => write!(f, "no file or folder named {path}"),
            RunError::Missing { path, glob: true } => write!(
                f,
                "no file or folder named {path}; the shell did not expand the glob, so pass the files"
            ),
            RunError::NoWords { path } => write!(f, "{path} has no words.common list"),
            RunError::NotFinite { text } => write!(f, "{text} is not a finite number"),
            RunError::Outside { path } => write!(
                f,
                "{path} is out of the repo folder, so jargonlint does not read the file; name the file on the command line, or with -c for a config"
            ),
            RunError::TooBig { path, max } => write!(
                f,
                "{path} is over {max} bytes, the skip.larger_than_bytes limit"
            ),
            RunError::Parser {
                language,
                source: _source,
            } => write!(f, "cannot build the {language} parser"),
            RunError::Read {
                path,
                source: _source,
            } => write!(f, "cannot read {path}"),
            RunError::Sniff {
                pattern,
                source: _source,
            } => write!(f, "cannot build the syntax.sniff pattern {pattern}"),
            RunError::Token { language, token } => {
                write!(
                    f,
                    "the {language} parser names {token}, which is not in its tokens"
                )
            }
            RunError::Encoding { path } => write!(f, "{path} is not UTF-8 text"),
            RunError::Utf16 { path } => write!(f, "{path} is UTF-16, which strip cannot write"),
            RunError::Walk { source: _source } => write!(f, "cannot list files"),
            RunError::Write {
                path,
                source: _source,
            } => write!(f, "cannot write {path}"),
        }
    }
}

impl Error for RunFault {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.0 {
            RunError::Binary { source }
            | RunError::Builtin { source }
            | RunError::Git { source }
            | RunError::Invalid { source }
            | RunError::Walk { source } => Some(source),
            RunError::Config {
                path: _path,
                source,
            }
            | RunError::Read {
                path: _path,
                source,
            }
            | RunError::Write {
                path: _path,
                source,
            } => Some(source),
            RunError::Parser {
                language: _language,
                source,
            } => Some(source),
            RunError::Sniff {
                pattern: _pattern,
                source,
            } => Some(source),
            RunError::Encoding { path: _path }
            | RunError::Exists { path: _path }
            | RunError::NoWords { path: _path }
            | RunError::Outside { path: _path }
            | RunError::Utf16 { path: _path } => None,
            RunError::ExitFailed {
                path: _path,
                code: _code,
            } => None,
            RunError::NoBranch | RunError::GitFixed => None,
            RunError::GitFailed { text: _text } => None,
            RunError::NoParser {
                language: _language,
            } => None,
            RunError::Hole {
                language: _language,
                open: _open,
            } => None,
            RunError::NameAffix { case: _case }
            | RunError::NameCase { case: _case }
            | RunError::NameProbe { case: _case } => None,
            RunError::NameKind { kind: _kind } => None,
            RunError::Missing {
                path: _path,
                glob: _glob,
            } => None,
            RunError::NamePreset { preset: _preset } => None,
            RunError::NameSet { set: _set } => None,
            RunError::NameStyle {
                case: _case,
                style: _style,
            } => None,
            RunError::NotFinite { text: _text } => None,
            RunError::TooBig {
                path: _path,
                max: _max,
            } => None,
            RunError::Token {
                language: _language,
                token: _token,
            } => None,
        }
    }
}
