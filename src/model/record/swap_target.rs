use crate::model::SwapLink;

#[derive(Debug, Eq, PartialEq)]
pub struct SwapTarget<'words> {
    pub hint: Vec<&'static str>,
    pub link: SwapLink,
    pub sense: usize,
    pub senses: usize,
    pub uses: usize,
    pub word: &'words str,
}
