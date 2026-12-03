use crate::models::{AppError, Builtin, Deserialization, Rules};

#[derive(Debug)]
pub struct SettingsRepo;

impl SettingsRepo {
    pub fn builtin() -> AppError<Builtin> {
        Deserialization::builtin(Self::defaults())
    }

    pub const fn defaults() -> &'static str {
        include_str!("../../assets/defaults.toml")
    }

    pub fn rules() -> AppError<Rules> {
        Deserialization::rules(Self::defaults())
    }
}
