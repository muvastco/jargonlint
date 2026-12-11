use core::fmt::{self, Display, Formatter};

use crate::model::Render;

#[derive(Clone, Copy, Debug)]
pub(crate) struct RenderName(pub Render);

impl Display for RenderName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Render::Keep => write!(f, "keep"),
            Render::Lower => write!(f, "lower"),
            Render::Title => write!(f, "title"),
            Render::Upper => write!(f, "upper"),
        }
    }
}
