use crate::infra::Deserialization;
use crate::models::{AppError, Builtin, Rules};

#[derive(Debug)]
pub struct SettingsRepo;

impl SettingsRepo {
    pub fn builtin() -> AppError<Builtin> {
        Deserialization::builtin(Self::defaults())
    }

    pub const fn defaults() -> &'static str {
        include_str!(concat!(env!("OUT_DIR"), "/defaults.toml"))
    }

    pub const fn parsers() -> &'static [(&'static str, &'static str)] {
        include!(concat!(env!("OUT_DIR"), "/parsers.rs"))
    }

    pub fn rules() -> AppError<Rules> {
        Deserialization::rules(Self::defaults())
    }
}
