use std::env;
use std::path::PathBuf;

use googletest::prelude::*;
use jargonlint::{WordClass, WordTreeLookup, WordTreeRepo};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[gtest]
fn tree_lookup_keeps_allocations_at_zero() -> Result<()> {
    let _profiler = dhat::Profiler::builder()
        .file_name(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dhat-tree.json"))
        .build();
    let tree = WordTreeLookup(WordTreeRepo::tree());
    let before = dhat::HeapStats::get().total_blocks;
    let linux = tree.class("linux");
    let remove = tree.class("remove");
    let marks = tree.class("marks");
    let missing = tree.class("serde");
    let children = tree.base("children");
    let senses = tree.senses("error").count();
    let broader = tree
        .senses("error")
        .flat_map(|sense| tree.broader(sense.set))
        .flat_map(|set| tree.words(set))
        .any(|(word, _)| word == "failure");
    let blocks = dhat::HeapStats::get().total_blocks - before;
    verify_that!(linux, some(eq(WordClass::Name)))?;
    verify_that!(remove, some(eq(WordClass::Common)))?;
    verify_that!(marks, some(eq(WordClass::Common)))?;
    verify_that!(missing, none())?;
    verify_that!(children, some(eq("child")))?;
    verify_that!(senses, gt(1_usize))?;
    verify_that!(broader, eq(true))?;
    verify_that!(blocks, eq(0))
}
