use crate::model::Render;
use crate::shared::Pattern;

#[derive(Debug)]
pub struct NameStyle {
    pub pattern: Pattern,
    pub render: Render,
}
