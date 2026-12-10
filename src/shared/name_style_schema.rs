use serde::Deserialize;

use crate::model::NameStyle;
use crate::shared::anchored_schema::AnchoredSchema;
use crate::shared::render_schema::RenderSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameStyleSchema {
    pattern: AnchoredSchema,
    render: RenderSchema,
}

impl NameStyleSchema {
    pub(crate) const fn into_name_style(self) -> NameStyle {
        NameStyle {
            pattern: self.pattern.into_pattern(),
            render: self.render.into_render(),
        }
    }
}
