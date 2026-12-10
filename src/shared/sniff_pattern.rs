use std::sync::OnceLock;

use regex_syntax::ast::parse::Parser;

use crate::model::{AppError, Str};
use crate::shared::{Cause, Pattern, RunError};

#[derive(Debug)]
pub struct SniffPattern {
    compiled: OnceLock<Option<Pattern>>,
    text: Str,
}

impl SniffPattern {
    pub fn finds(&self, text: &str) -> AppError<bool> {
        let found = |pattern: &Pattern| pattern.find_at(text, usize::MIN).is_some();
        self.compiled
            .get_or_init(|| Pattern::new(&self.text).ok())
            .as_ref()
            .map_or_else(
                || {
                    Pattern::new(&self.text)
                        .map(|pattern| found(&pattern))
                        .map_err(|error| RunError::Sniff {
                            pattern: Str::from(self.text.as_ref()),
                            source: Cause(Box::new(error)),
                        })
                },
                |pattern| Ok(found(pattern)),
            )
    }

    pub(crate) fn new(text: &str) -> Result<Self, Box<regex_syntax::Error>> {
        let _checked = Parser::new()
            .parse(text)
            .map_err(|error| Box::new(regex_syntax::Error::Parse(error)))?;
        Ok(Self {
            compiled: OnceLock::new(),
            text: Str::from(text),
        })
    }
}
