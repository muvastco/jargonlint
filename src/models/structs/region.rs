use crate::models::{Pattern, Str};

#[derive(Debug)]
pub struct Region {
    pub close: Str,
    pub embed: Str,
    pub escape: Option<Str>,
    pub escapes: Vec<Str>,
    pub follow: Option<Pattern>,
    pub groups: Vec<usize>,
    pub hole: Option<usize>,
    pub holes: Option<Pattern>,
    pub indent: bool,
    pub inner: Option<Pattern>,
    pub interpolate: Option<Str>,
    pub line: bool,
    pub nest: bool,
    pub open: Pattern,
    pub scope: Option<usize>,
    pub token: Option<usize>,
    pub words: Option<usize>,
}
