use crate::model::{FilePath, Str};

#[derive(Debug)]
pub struct Source {
    pub path: FilePath,
    pub text: Str,
}
