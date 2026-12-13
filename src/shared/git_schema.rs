use serde::Deserialize;

use crate::model::GitConfig;
use crate::shared::branch_schema::BranchSchema;
use crate::shared::commit_schema::CommitSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GitSchema {
    branch: BranchSchema,
    commit: CommitSchema,
}

impl GitSchema {
    pub(crate) fn into_git(self) -> GitConfig {
        GitConfig {
            branch: self.branch.into_branch(),
            commit: self.commit.into_commit(),
        }
    }
}
