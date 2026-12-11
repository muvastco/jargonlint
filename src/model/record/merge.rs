#[derive(Debug, Eq, PartialEq)]
pub struct Merge<'words> {
    pub rewrites: usize,
    pub form: bool,
    pub uses: Vec<(&'words str, usize)>,
}
