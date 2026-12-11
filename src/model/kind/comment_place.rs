pub(crate) const COMMENT_PLACES: &[CommentPlace] = &[CommentPlace::OwnLine, CommentPlace::Trailing];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommentPlace {
    OwnLine,
    Trailing,
}
