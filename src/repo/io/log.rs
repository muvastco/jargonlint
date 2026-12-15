use core::error::Error as _;
use core::iter;
use core::num::NonZeroUsize;
use std::io;

use crate::model::RunError;
use crate::shared::{FilePath, RunFault};

#[derive(Debug)]
pub(crate) struct Log;

impl Log {
    pub(crate) fn cut(comments: usize, files: usize) {
        tracing::info!("jargonlint: cut {comments} comments from {files} files");
    }

    pub(crate) fn failed(error: RunError) {
        let error = RunFault(error);
        tracing::error!("jargonlint: {error}");
        for inner in iter::successors(error.source(), |&inner| inner.source()) {
            tracing::error!("  caused by: {inner}");
        }
    }

    pub(crate) fn init() {
        let _: Option<()> = tracing_subscriber::fmt()
            .with_writer(io::stderr)
            .without_time()
            .with_target(false)
            .with_level(false)
            .try_init()
            .ok();
    }

    pub(crate) fn kept(path: &FilePath) {
        tracing::warn!("jargonlint: left {path} as the file was, as a cut changes its code");
    }

    pub(crate) fn no_config(path: &FilePath) {
        tracing::warn!(
            "jargonlint: no {path} found here or in a parent folder, so the defaults apply"
        );
    }

    pub(crate) fn pruned(count: usize, path: &FilePath) {
        if count == NonZeroUsize::MIN.get() {
            tracing::info!("jargonlint: pruned 1 word from {path}");
        } else {
            tracing::info!("jargonlint: pruned {count} words from {path}");
        }
    }

    pub(crate) fn skipped(path: &FilePath) {
        tracing::warn!("jargonlint: skipped {path}, as the file cannot be read as text");
    }

    pub(crate) fn to_prune(count: usize, path: &FilePath) {
        if count == NonZeroUsize::MIN.get() {
            tracing::info!("jargonlint: 1 word to prune from {path}");
        } else {
            tracing::info!("jargonlint: {count} words to prune from {path}");
        }
    }

    pub(crate) fn wrote(count: usize, terms: usize, unused: usize, path: &FilePath) {
        if count == NonZeroUsize::MIN.get() {
            tracing::info!(
                "jargonlint: wrote 1 word to {path}, {terms} as terms, and left out {unused} that no file uses"
            );
        } else {
            tracing::info!(
                "jargonlint: wrote {count} words to {path}, {terms} as terms, and left out {unused} that no file uses"
            );
        }
    }
}
