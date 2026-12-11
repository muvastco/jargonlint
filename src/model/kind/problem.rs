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
