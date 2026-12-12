use serde::Deserialize;

use crate::model::Builtin;
use crate::shared::builtin_output_schema::BuiltinOutputSchema;
use crate::shared::file_rules_schema::FileRulesSchema;

#[derive(Deserialize)]
pub(crate) struct BuiltinSchema {
    files: FileRulesSchema,
    output: BuiltinOutputSchema,
}

impl BuiltinSchema {
    pub(crate) fn into_builtin(self) -> Builtin {
        Builtin {
            exit_failed: self.output.into_exit_failed(),
            files: self.files.into_file_rules(),
        }
    }
}
