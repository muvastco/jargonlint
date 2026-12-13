use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct BuiltinOutputSchema {
    exit_failed: u8,
}

impl BuiltinOutputSchema {
    pub(crate) const fn into_exit_failed(self) -> u8 {
        self.exit_failed
    }
}
