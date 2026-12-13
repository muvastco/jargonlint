use crate::domain::{
    CommentFormText, CommentKindText, CommentPlaceText, GitFaultText, NameFaultText, UseKindText,
};
use crate::model::Problem;
use crate::shared::{Display, Formatter, fmt};

#[derive(Clone, Copy, Debug)]
pub struct ProblemText<'value, 'lint>(pub &'value Problem<'lint>);

impl Display for ProblemText<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Problem::Big { bytes, limit } => write!(f, "too big ({bytes}/{limit} bytes)"),
            Problem::Comment { place, kind, form } => {
                write!(
                    f,
                    "{} to strip ({}, {})",
                    CommentKindText(kind),
                    CommentFormText(form),
                    CommentPlaceText(place)
                )
            }
            Problem::Encoding => write!(f, "not UTF-8 text"),
            Problem::Git(fault) => write!(f, "{}", GitFaultText(fault)),
            Problem::Grade {
                mean,
                over,
                formulas,
                limit,
                sentence,
            } => write!(
                f,
                "grade {mean:.1} ({over}/{formulas} formulas over {limit}): \"{sentence}\""
            ),
            Problem::Long {
                words,
                limit,
                sentence,
            } => write!(f, "too long ({words}/{limit} words): \"{sentence}\""),
            Problem::Name {
                fault,
                rename: Some(rename),
            } => write!(f, "{} (rename to \"{rename}\")", NameFaultText(fault)),
            Problem::Name {
                fault,
                rename: None,
            } => write!(f, "{}", NameFaultText(fault)),
            Problem::NegativeWords {
                count,
                limit,
                sentence,
            } => write!(
                f,
                "too many negative words ({count}/{limit}): \"{sentence}\""
            ),
            Problem::Symbol(symbol) => write!(f, "symbol '{symbol}' not allowed"),
            Problem::Term { term, word } => write!(f, "use \"{term}\" for \"{word}\""),
            Problem::UnknownWord { word, kind } => {
                write!(f, "unknown word \"{word}\" ({})", UseKindText(kind))
            }
            Problem::Use { word, kind } => write!(f, "use of \"{word}\" ({})", UseKindText(kind)),
        }
    }
}
