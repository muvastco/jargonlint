use crate::model::{AppError, Builtin, Config};
use crate::shared::Deserialization;

#[derive(Debug)]
pub struct SettingsRepo;

impl SettingsRepo {
    pub fn builtin() -> AppError<Builtin> {
        Deserialization::builtin(Self::defaults())
    }

    pub fn config() -> AppError<Config> {
        Deserialization::config(Self::defaults())
    }

    pub const fn defaults() -> &'static str {
        include_str!(concat!(env!("OUT_DIR"), "/defaults.toml"))
    }

    pub const fn parsers() -> &'static [(&'static str, &'static str)] {
        include!(concat!(env!("OUT_DIR"), "/parsers.rs"))
    }
}
