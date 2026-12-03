use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct DefaultsSchema<Section> {
    rules: Section,
}

impl<Section> DefaultsSchema<Section> {
    pub(crate) fn into_section(self) -> Section {
        self.rules
    }
}
