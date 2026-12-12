use core::fmt::Write as _;
use core::num::NonZeroU8;

use toml::de::Error;
use toml::{Table, Value};

use crate::model::{AppError, Builtin, Config, FileRuleSet, Lexer, RuleSet, RunError, Source, Str};
use crate::shared::builtin_schema::BuiltinSchema;
use crate::shared::config_schema::ConfigSchema;
use crate::shared::defaults_schema::DefaultsSchema;
use crate::shared::language_schema::LanguageSchema;
use crate::shared::rules_schema::RulesSchema;
use crate::shared::{Cause, StrBuf};

#[derive(Debug)]
pub struct Deserialization;

impl Deserialization {
    pub fn builtin(defaults: &str) -> AppError<Builtin> {
        toml::from_str::<DefaultsSchema<BuiltinSchema>>(defaults)
            .map(|defaults| defaults.into_section().into_builtin())
            .map_err(Self::builtin_error)
    }

    fn builtin_error(error: Error) -> RunError {
        RunError::Builtin {
            source: Cause(Box::new(error)),
        }
    }

    pub fn layered(
        defaults: &str,
        files: &FileRuleSet,
        user: Source,
    ) -> AppError<(Config, Source)> {
        let mut merged: Table = toml::from_str(defaults).map_err(Self::builtin_error)?;
        let fail = |error: Error, path| {
            let mut text = StrBuf::new();
            let _: Option<()> = write!(text, "{error}").ok();
            for (from, to) in &files.type_words {
                let mut next = StrBuf::new();
                for (index, piece) in text.as_str().split(from.as_ref()).enumerate() {
                    if index > usize::MIN {
                        next.push_str(to);
                    }
                    next.push_str(piece);
                }
                text = next;
            }
            RunError::Config {
                path,
                source: Cause(Box::from(text.as_str())),
            }
        };
        match toml::from_str::<Table>(&user.text) {
            Ok(top) => Self::merge(&mut merged, top),
            Err(error) => return Err(fail(error, user.path)),
        }
        match Value::Table(merged).try_into::<ConfigSchema<Table>>() {
            Ok(schema) => {
                let config = schema.into_config(Self::text);
                if config.rules.exit_failed <= NonZeroU8::MIN.get() {
                    return Err(RunError::ExitFailed {
                        path: user.path,
                        code: config.rules.exit_failed,
                    });
                }
                Ok((config, user))
            }
            Err(error) => Err(fail(error, user.path)),
        }
    }

    pub fn lexer(language: &str, sources: &[&str]) -> AppError<Lexer> {
        let fail = |error: Error| RunError::Parser {
            language: Str::from(language),
            source: Cause(Box::from(error.message())),
        };
        let mut table = Table::new();
        for source in sources {
            Self::merge(&mut table, toml::from_str(source).map_err(fail)?);
        }
        let schema = Value::Table(table)
            .try_into::<LanguageSchema>()
            .map_err(fail)?;
        schema.into_lexer(language)
    }

    fn merge(base: &mut Table, top: Table) {
        for (key, value) in top {
            match (base.get_mut(&key), value) {
                (Some(Value::Table(below)), Value::Table(above)) => Self::merge(below, above),
                (Some(slot), value) => *slot = value,
                (None, value) => base.extend([(key, value)]),
            }
        }
    }

    pub fn rules(defaults: &str) -> AppError<RuleSet> {
        toml::from_str::<DefaultsSchema<RulesSchema<Table>>>(defaults)
            .map(|defaults| defaults.into_section().into_rules(Self::text))
            .map_err(Self::builtin_error)
    }

    fn text(table: &Table) -> Option<Str> {
        toml::to_string(table)
            .ok()
            .map(|text| Str::from(text.as_str()))
    }
}
