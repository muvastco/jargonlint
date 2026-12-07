use crate::model::{Cut, Source, Str};

#[derive(Debug)]
pub struct StripFile {
    pub source: Source,
    pub cuts: Vec<Cut>,
    pub done: Option<(usize, Str)>,
}
