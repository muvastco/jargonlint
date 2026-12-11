pub const COMMENT_KINDS: &[CommentKind] = &[CommentKind::Doc, CommentKind::Normal];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommentKind {
    Doc,
    Normal,
}
