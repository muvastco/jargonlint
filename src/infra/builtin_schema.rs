use serde::Deserialize;

use crate::infra::file_rules_schema::FileRulesSchema;
use crate::models::Builtin;

#[derive(Deserialize)]
pub(crate) struct BuiltinSchema {
    exit_failed: u8,
    files: FileRulesSchema,
}

impl BuiltinSchema {
    pub(crate) fn into_builtin(self) -> Builtin {
        Builtin {
            exit_failed: self.exit_failed,
            files: self.files.into_file_rules(),
        }
    }
}
