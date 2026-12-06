use std::collections::HashMap;

use crate::models::{CommentToken, Str};

#[derive(Debug)]
pub struct CommentRules {
    pub space: Str,
    pub splice: Str,
    pub tokens: HashMap<Str, CommentToken>,
}
