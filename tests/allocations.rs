use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use googletest::prelude::*;
use jargonlint::{
    FilePath, GradeRuleSet, Lexer, Lint, LintService, Memo, Num, PickTree, Set, SettingsRepo,
    SpanKind, Str, SyllableRepo, Tokenization,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn blocks(lint: &Lint, lexers: &Memo<Lexer>, path: &Path, text: &str) -> Result<u64> {
    let check = || LintService::check(lint, lexers, FilePath(path.to_path_buf()), text);
    let _first = check().or_fail()?;
    let before = dhat::HeapStats::get().total_blocks;
    let _hits = check().or_fail()?;
    Ok(dhat::HeapStats::get().total_blocks - before)
}

#[gtest]
fn each_source_keeps_its_allocation_count() -> Result<()> {
    let _profiler = dhat::Profiler::builder()
        .file_name(PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dhat-heap.json"))
        .build();
    let lint = lint()?;
    let lexers = Memo::default();
    let mut got = BTreeMap::new();
    for path in sources()? {
        let text = Str::from_utf8(fs::read(root().join(&path)).or_fail()?).or_fail()?;
        let count = blocks(&lint, &lexers, &path, &text)?;
        let _old = got.insert(Box::<str>::from(path.to_string_lossy()), count);
    }
    let golden = root().join("tests/fixtures/allocations.toml");
    if env::var_os("JARGONLINT_UPDATE_SNAPSHOTS").is_some() {
        fs::write(&golden, toml::to_string(&got).or_fail()?).or_fail()?;
    }
    let want: BTreeMap<Box<str>, u64> =
        toml::from_str(&Str::from_utf8(fs::read(golden).or_fail()?).or_fail()?).or_fail()?;
    let changed: Vec<(&Box<str>, Option<&u64>, Option<&u64>)> = got
        .keys()
        .chain(want.keys())
        .map(|path| (path, want.get(path), got.get(path)))
        .filter(|(_path, was, now)| was != now)
        .collect();
    verify_that!(changed, is_empty())
}

fn lint() -> Result<Lint> {
    let mut config = SettingsRepo::config().or_fail()?;
    let name_pick = PickTree::new(&config.files, &[], &[]).or_fail()?;
    let text_pick = PickTree::new(&config.files, &[], &[]).or_fail()?;
    let symbol_pick = PickTree::new(&config.files, &[Str::from("**")], &[]).or_fail()?;
    let grade_pick = PickTree::new(&config.files, &[Str::from("*.md")], &[]).or_fail()?;
    config.words.skip_shorter_than = 4;
    config.words.skip_longer_than = 30;
    config.comments.keep = Vec::with_capacity(usize::MIN);
    config.output.cut_quotes_longer_than = 60;
    config.syntax.check = vec![
        SpanKind::Comment,
        SpanKind::Name,
        SpanKind::Quoted,
        SpanKind::Text,
    ];
    config.syntax.gap_kinds = vec![SpanKind::Text];
    config.syntax.grade = vec![SpanKind::Comment, SpanKind::Quoted, SpanKind::Text];
    config.syntax.join = vec![SpanKind::Inline];
    let mut lint = Lint {
        dictionary: SyllableRepo::dictionary(),
        grade_rules: Some(GradeRuleSet {
            include: grade_pick,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(9),
            max_negative_words: usize::MAX,
            max_words: usize::MAX,
            skip_sentences_shorter_than: 5,
            formulas_over_grade: 3,
        }),
        name_pick,
        config,
        strip: Vec::with_capacity(usize::MIN),
        symbol_pick,
        symbols: Set::new(),
        terms: None,
        text_pick,
        words: Set::new(),
    };
    let readme = Str::from_utf8(fs::read(root().join("README.md")).or_fail()?).or_fail()?;
    lint.words = readme
        .lines()
        .flat_map(|line| Tokenization::words(&lint.config.words, line))
        .map(|(_, word)| Str::lowercase(word))
        .collect();
    Ok(lint)
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn sources() -> Result<Vec<PathBuf>> {
    let tokens = root().join("tests/fixtures/tokens");
    let mut found = vec![PathBuf::from("README.md"), PathBuf::from("src/lib.rs")];
    for dir in fs::read_dir(&tokens).or_fail()? {
        let dir = dir.or_fail()?.path();
        for file in fs::read_dir(&dir).or_fail()? {
            let file = file.or_fail()?.path();
            if file.file_stem().is_some_and(|stem| stem == "input") {
                found.push(file.strip_prefix(root()).or_fail()?.to_path_buf());
            }
        }
    }
    found.sort();
    Ok(found)
}
