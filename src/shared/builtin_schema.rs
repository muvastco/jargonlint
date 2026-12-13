use serde::Deserialize;

use crate::model::Builtin;
use crate::shared::builtin_output_schema::BuiltinOutputSchema;
use crate::shared::files_schema::FilesSchema;
use crate::shared::git_schema::GitSchema;

#[derive(Deserialize)]
pub(crate) struct BuiltinSchema {
    files: FilesSchema,
    git: GitSchema,
    output: BuiltinOutputSchema,
}

impl BuiltinSchema {
    pub(crate) fn into_builtin(self) -> Builtin {
        Builtin {
            exit_failed: self.output.into_exit_failed(),
            files: self.files.into_files(),
            git: self.git.into_git(),
        }
    }
}
