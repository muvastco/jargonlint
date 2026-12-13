use crate::model::GitFault;
use crate::shared::{Display, Formatter, Str, fmt};

#[derive(Clone, Copy, Debug)]
pub struct GitFaultText<'value>(pub &'value GitFault);

impl Display for GitFaultText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            GitFault::Description { pattern } => {
                write!(
                    f,
                    "text after the type: use a lowercase letter first and no \".\" last ({pattern})"
                )
            }
            GitFault::Form => write!(f, "subject is not \"type(scope): text\""),
            GitFault::Gap => write!(f, "no empty line below the subject"),
            GitFault::Long { chars, limit } => {
                write!(f, "subject too long ({chars}/{limit} chars)")
            }
            GitFault::NoScope => write!(f, "subject has no scope: use \"type(scope): text\""),
            GitFault::Prefix { prefixes } => {
                write!(f, "name has no prefix from git.branch.prefixes: use ")?;
                one_of(f, prefixes)
            }
            GitFault::Scope { scope, scopes } => {
                write!(f, "scope \"{scope}\" is not on git.commit.scopes: use ")?;
                one_of(f, scopes)
            }
            GitFault::ScopeForm { scope, pattern } => {
                write!(
                    f,
                    "scope \"{scope}\": use lowercase letters, digits and \"-\" ({pattern})"
                )
            }
            GitFault::Type { name, types } => {
                write!(f, "type \"{name}\" is not on git.commit.types: use ")?;
                one_of(f, types)
            }
        }
    }
}

fn one_of(out: &mut Formatter<'_>, list: &[Str]) -> fmt::Result {
    for (index, item) in list.iter().enumerate() {
        if index > usize::MIN {
            write!(out, ", ")?;
        }
        write!(out, "{item}")?;
    }
    Ok(())
}
