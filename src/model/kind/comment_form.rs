pub(crate) const COMMENT_FORMS: &[CommentForm] = &[CommentForm::Block, CommentForm::Line];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommentForm {
    Block,
    Line,
}
