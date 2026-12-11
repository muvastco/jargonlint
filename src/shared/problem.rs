use core::fmt::{self, Display, Formatter};

use crate::model::{CommentForm, CommentKind, CommentPlace, NameFault, Num, Str, UseKind};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem<'lint> {
    Big {
        bytes: usize,
        limit: usize,
    },
    Comment {
        place: CommentPlace,
        kind: CommentKind,
        form: CommentForm,
    },
    Grade {
        mean: Num,
        over: usize,
        formulas: usize,
        limit: &'lint Num,
        sentence: Str,
    },
    Long {
        words: usize,
        limit: usize,
        sentence: Str,
    },
    Name {
        fault: NameFault,
        rename: Option<Str>,
    },
    NegativeWords {
        count: usize,
        limit: usize,
        sentence: Str,
    },
    Symbol(char),
    Term {
        term: Str,
        word: Str,
    },
    UnknownWord {
        word: Str,
        kind: UseKind,
    },
    Use {
        word: Str,
        kind: UseKind,
    },
}

impl Display for Problem<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Big { bytes, limit } => write!(f, "too big ({bytes}/{limit} bytes)"),
            Self::Comment { place, kind, form } => {
                write!(f, "{kind} to strip ({form}, {place})")
            }
            Self::Grade {
                mean,
                over,
                formulas,
                limit,
                sentence,
            } => write!(
                f,
                "grade {mean:.1} ({over}/{formulas} formulas over {limit}): \"{sentence}\""
            ),
            Self::Long {
                words,
                limit,
                sentence,
            } => write!(f, "too long ({words}/{limit} words): \"{sentence}\""),
            Self::Name {
                fault,
                rename: Some(rename),
            } => write!(f, "{fault} (rename to \"{rename}\")"),
            Self::Name {
                fault,
                rename: None,
            } => write!(f, "{fault}"),
            Self::NegativeWords {
                count,
                limit,
                sentence,
            } => write!(
                f,
                "too many negative words ({count}/{limit}): \"{sentence}\""
            ),
            Self::Symbol(symbol) => write!(f, "symbol '{symbol}' not allowed"),
            Self::Term { term, word } => write!(f, "use \"{term}\" for \"{word}\""),
            Self::UnknownWord { word, kind } => write!(f, "unknown word \"{word}\" ({kind})"),
            Self::Use { word, kind } => write!(f, "use of \"{word}\" ({kind})"),
        }
    }
}
