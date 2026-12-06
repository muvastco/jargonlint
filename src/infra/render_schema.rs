use serde::Deserialize;

use crate::models::Render;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum RenderSchema {
    Keep,
    Lower,
    Title,
    Upper,
}

impl RenderSchema {
    pub(crate) const fn into_render(self) -> Render {
        match self {
            Self::Keep => Render::Keep,
            Self::Lower => Render::Lower,
            Self::Title => Render::Title,
            Self::Upper => Render::Upper,
        }
    }
}
