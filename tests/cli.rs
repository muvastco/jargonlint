use core::fmt::Write as _;
use std::ffi::OsStr;
use std::fs::{self, Permissions};
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};
use regex::Regex;

const ADDED: &str = "[words]\ncommon = [\"word\"]\n[syntax.files]\ndemo = \"demo\"\n[syntax.parsers.demo]\ntokens = { Code = \"none\", Comment = \"comment\", Name = \"name\" }\nidentifier = \"Name\"\nkeyword = \"Code\"\nkeywords = [\"hidden\"]\nregions = [{ open = '#[^\\n]*', token = \"Comment\" }]\n";
const BAD_REGEX: &str = "[syntax.parsers.rust]\nword = '('\n";
const BAD_SNIFF: &str = "[syntax.sniff]\nrs = [['(', \"rust\"]]\n";
const BAD_TOKEN: &str = "[syntax.parsers.rust]\nidentifier = \"Nope\"\n";
const BIG_SNIFF: &str = "[syntax.sniff]\nrs = [['\\w{500}{500}', \"rust\"]]\n";
const COMMENTS: &str = "[words]\ncommon = [\"main\"]\n[[comments.strip]]\ncheck = [\"**/*.rs\"]\n";
const CONFIG: &str = "[words]\ncommon = [\"word\"]\n[text]\ncheck = [\"**/*.md\"]\n";
const EMPTY_PLACE: &str = "[[comments.strip]]\ncheck = [\"**/*.rs\"]\nplace = []\n";
const KIND: &str =
    "[words]\ncommon = [\"word\"]\n[syntax.parsers.rust.tokens]\nKeyword = \"name\"\n";
const LONG: &str = "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"short\", \"allowed\", \"used\", \"unknown\"]\n";
const MATCHER: [&str; 2] = [r"^(\S.*)$", r"^\s+(\d+):(\d+)\s+(error|warning)\s+(.+)$"];
const MISSING: &str = "[syntax.files]\nrs = \"nope\"\n";
const NAMES: &str = "[words]\ncommon = [\"card\", \"docs\", \"home\", \"src\", \"types\", \"user\", \"word\"]\n[text]\ncheck = [\"**/*.md\"]\n[path]\ncheck = [\"**\"]\nfiles = \"kebab\"\nfolders = \"kebab\"\nskip = [\".*\", \"jargonlint.toml\", \"Makefile\"]\n[path.in.src]\nforbid = [\"js\"]\n[path.in.\"src/types\"]\nends = { cs = { case = \"pascal_acronyms\", prefix = [\"i\"] } }\n";
const NO_DEFAULT: &str = "[syntax]\ndefault = \"nope2\"\n";
const RARE: &str =
    "# keep\n[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"Used\", \"rare\", \"unused\"]\n";
const SWAP: &str = "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"category\", \"class\", \"header\", \"headers\", \"heading\", \"linux\", \"area\", \"region\"]\n";
const SYLLABLES: &str = "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"short\", \"syllable\", \"unused\", \"used\"]\n";
const TERMS: &str = "[text]\ncheck = [\"**/*.md\", \"**/*.html\"]\n[name]\ncheck = [\"**/*.rs\", \"**/*.go\", \"**/*.java\"]\n[words]\ncommon = [\"pub\", \"struct\", \"rule\", \"set\", \"grade\", \"prune\", \"name\", \"names\", \"type\", \"keys\", \"case\", \"folders\", \"again\", \"class\", \"private\", \"code\", \"body\", \"html\"]\nterms = ";

fn empty(case: &str) -> Result<PathBuf> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    if dir.exists() {
        fs::remove_dir_all(&dir).or_fail()?;
    }
    fs::create_dir_all(&dir).or_fail()?;
    Ok(dir)
}

fn folder(case: &str, config: &str) -> Result<PathBuf> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    if dir.exists() {
        fs::remove_dir_all(&dir).or_fail()?;
    }
    fs::create_dir_all(&dir).or_fail()?;
    fs::write(dir.join("jargonlint.toml"), config).or_fail()?;
    Ok(dir)
}

fn init(dir: &Path) -> Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("init")
        .current_dir(dir)
        .output()
        .or_fail()
}

fn lint_folder(dir: &Path) -> Result<Output> {
    run(dir, &[dir.to_str().or_fail()?], &[])
}

fn named(dir: &Path) -> Result<Str> {
    named_paths(dir, &[])
}

fn named_paths(dir: &Path, paths: &[&str]) -> Result<Str> {
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["-f", "unix"])
        .args(paths)
        .current_dir(dir)
        .output()
        .or_fail()?;
    Str::from_utf8(output.stdout).or_fail()
}

fn outside(dir: &Path) -> Result<(Option<i32>, Str)> {
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .current_dir(dir)
        .output()
        .or_fail()?;
    Ok((
        output.status.code(),
        Str::from_utf8(output.stderr).or_fail()?,
    ))
}

fn prune(dir: &Path, args: &[&str]) -> Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("prune")
        .arg("--config")
        .arg(dir.join("jargonlint.toml"))
        .args(args)
        .arg(dir)
        .output()
        .or_fail()
}

fn run(dir: &Path, args: &[&str], stdin: &[u8]) -> Result<Output> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("--config")
        .arg(dir.join("jargonlint.toml"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .or_fail()?;
    child.stdin.take().or_fail()?.write_all(stdin).or_fail()?;
    child.wait_with_output().or_fail()
}

fn short_word_text(dir: &Path) -> Result<()> {
    let text = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/words/short.md");
    let _bytes = fs::copy(text, dir.join("a.md")).or_fail()?;
    Ok(())
}

fn skipped_tree(case: &str, config: &str) -> Result<Str> {
    let dir = folder(case, config)?;
    fs::create_dir_all(dir.join(".git")).or_fail()?;
    fs::create_dir_all(dir.join(".hidden")).or_fail()?;
    fs::create_dir_all(dir.join("build")).or_fail()?;
    fs::write(dir.join(".gitignore"), "build/\nprivate.md\n").or_fail()?;
    for file in ["a.md", "private.md", "build/b.md", ".hidden/h.md"] {
        fs::write(dir.join(file), "unknown\n").or_fail()?;
    }
    let output = run(&dir, &["-f", "unix", dir.to_str().or_fail()?], &[])?;
    verify_that!(output.status.code(), some(eq(1_i32)))?;
    Str::from_utf8(output.stdout).or_fail()
}

fn swap(dir: &Path, args: &[&str]) -> Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("swap")
        .arg("--config")
        .arg(dir.join("jargonlint.toml"))
        .args(args)
        .arg(dir)
        .output()
        .or_fail()
}

fn term_folder(case: &str, terms: &str) -> Result<PathBuf> {
    let mut config = StrBuf::new();
    config.push_str(TERMS);
    config.push_str(terms);
    folder(case, &config.take())
}

fn terms(dir: &Path, args: &[&str]) -> Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("terms")
        .arg("--config")
        .arg(dir.join("jargonlint.toml"))
        .args(args)
        .arg(dir)
        .output()
        .or_fail()
}

#[gtest]
fn clean_exits_zero_and_hits_exit_one() -> Result<()> {
    let dir = folder("hits", CONFIG)?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))?;
    fs::write(dir.join("b.md"), "unknown\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(1)))
}

#[gtest]
fn each_stylish_hit_is_a_match_for_the_action_matcher() -> Result<()> {
    let dir = folder("matcher", CONFIG)?;
    fs::write(dir.join("a.md"), "unknown\nword other\n").or_fail()?;
    let output = lint_folder(&dir)?;
    let stdout = str::from_utf8(&output.stdout).or_fail()?;
    let json =
        fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/matcher.json")).or_fail()?;
    let json = str::from_utf8(&json).or_fail()?;
    for pattern in MATCHER {
        let mut text = StrBuf::new();
        for ch in pattern.chars() {
            if ch == '\\' {
                text.push(ch);
            }
            text.push(ch);
        }
        verify_that!(json, contains_substring(text.as_str()))?;
    }
    let [file, hit] = MATCHER;
    let hit = Regex::new(hit).or_fail()?;
    let mut lines = stdout.lines();
    verify_that!(
        Regex::new(file)
            .or_fail()?
            .is_match(lines.next().or_fail()?),
        eq(true)
    )?;
    verify_that!(lines.filter(|line| hit.is_match(line)).count(), eq(2))
}

#[gtest]
fn a_term_passes_the_word_check_and_prune_keeps_the_term() -> Result<()> {
    let dir = folder(
        "terms",
        "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"rare\"]\nterms = [\"word\"]\n",
    )?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))?;
    verify_that!(prune(&dir, &[])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = []\nterms = [\"word\"]\n")
    )
}

#[gtest]
fn prune_keeps_a_word_that_only_a_file_name_uses() -> Result<()> {
    let config = "[text]\ncheck = [\"**/*.md\"]\n[path]\ncheck = [\"**/*.md\"]\nfiles = \"kebab\"\n[words]\ncommon = [\"notes\", \"sha\", \"sum\", \"word\"]\n";
    let dir = folder("prune-paths", config)?;
    fs::write(dir.join("notes.md"), "word\n").or_fail()?;
    fs::write(dir.join("sha256sum-notes.md"), "word\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))?;
    verify_that!(prune(&dir, &[])?.status.code(), some(eq(0)))?;
    let text_only = prune(&dir, &["--dry-run", "--only-text", "--max-count", "9"])?;
    verify_that!(
        Str::from_utf8(text_only.stdout).or_fail()?.as_ref(),
        not(contains_substring("notes"))
    )?;
    let uses = prune(
        &dir,
        &["--dry-run", "--uses", "--word", "sha", "-f", "unix"],
    )?;
    verify_that!(
        Str::from_utf8(uses.stdout).or_fail()?.as_ref(),
        contains_substring("sha256sum-notes.md:1:1: use of \"sha\" (path)")
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq(config)
    )?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))
}

#[gtest]
fn a_second_word_for_a_term_hits_with_the_term() -> Result<()> {
    let dir = term_folder("terms-hits", "[\"path\", \"start\"]")?;
    fs::write(
        dir.join("a.rs"),
        "pub struct RuleSet {\n    pub grade: GradeRuleSet,\n    pub prune: PruneRuleSet,\n    pub path: NameRuleSet,\n}\n",
    )
    .or_fail()?;
    fs::write(
        dir.join("b.go"),
        "type RuleSet struct {\n\tGrade GradeRuleSet\n\tPrune PruneRuleSet\n\tPath  NameRuleSet\n}\n",
    )
    .or_fail()?;
    fs::write(
        dir.join("c.md"),
        "# Names\n\nSet `path` keys: `path.case`, `path.folders`, `path` again.\n\nCommence again.\n",
    )
    .or_fail()?;
    fs::write(
        dir.join("d.java"),
        "class RuleSet {\n    private GradeRuleSet grade;\n    private PruneRuleSet prune;\n    private NameRuleSet path;\n}\n",
    )
    .or_fail()?;
    fs::write(
        dir.join("e.html"),
        "<html><body>\n<h2>Names</h2>\n<p><code>path</code> <code>path.case</code> <code>path.folders</code></p>\n</body></html>\n",
    )
    .or_fail()?;
    let root = dir.to_str().or_fail()?;
    let output = run(&dir, &["-f", "unix", root], &[])?;
    verify_that!(output.status.code(), some(eq(1)))?;
    let mut want = StrBuf::new();
    for (place, term, word) in [
        ("a.rs:4:15", "path", "name"),
        ("b.go:4:8", "path", "name"),
        ("c.md:1:3", "path", "name"),
        ("c.md:5:1", "start", "commence"),
        ("d.java:4:13", "path", "name"),
        ("e.html:2:5", "path", "name"),
    ] {
        writeln!(want, "{root}/{place}: use \"{term}\" for \"{word}\"").or_fail()?;
    }
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq(want.take().as_ref())
    )
}

#[gtest]
fn a_heading_without_a_code_pair_has_no_hit() -> Result<()> {
    let dir = term_folder("terms-heading", "[\"path\"]")?;
    fs::write(
        dir.join("c.md"),
        "# Names\n\nSet `path` keys: `path.case`, `path.folders`, `path` again.\n",
    )
    .or_fail()?;
    let output = run(&dir, &["-f", "unix", dir.to_str().or_fail()?], &[])?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        not(contains_substring("use \""))
    )
}

#[gtest]
fn a_plural_term_hits_like_its_stem() -> Result<()> {
    let dir = term_folder("terms-plural", "[\"paths\"]")?;
    fs::write(
        dir.join("a.rs"),
        "pub struct RuleSet {\n    pub grade: GradeRuleSet,\n    pub prune: PruneRuleSet,\n    pub path: NameRuleSet,\n}\n",
    )
    .or_fail()?;
    let output = run(&dir, &["-f", "unix", dir.to_str().or_fail()?], &[])?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        contains_substring("a.rs:4:15: use \"path\" for \"name\"")
    )
}

#[gtest]
fn a_term_used_in_its_place_has_no_hit() -> Result<()> {
    let dir = term_folder("terms-kept", "[\"path\", \"start\"]")?;
    fs::write(
        dir.join("a.rs"),
        "pub struct RuleSet {\n    pub grade: GradeRuleSet,\n    pub prune: PruneRuleSet,\n    pub path: PathRuleSet,\n}\n",
    )
    .or_fail()?;
    fs::write(
        dir.join("c.md"),
        "# Path\n\nSet `path` keys: `path.case`, `path.folders`, `path` again.\n\nThe name again.\n",
    )
    .or_fail()?;
    fs::write(dir.join("d.md"), "# Names\n\nSet keys again.\n").or_fail()?;
    let output = run(&dir, &["-f", "unix", dir.to_str().or_fail()?], &[])?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        not(contains_substring("use \""))
    )
}

#[gtest]
fn terms_skips_false_pairs_and_short_stems() -> Result<()> {
    let dir = term_folder("terms-skips", "[]")?;
    fs::write(
        dir.join("a.rs"),
        "pub struct Site {\n    pub user: UserRef,\n    pub group: GroupRef,\n    pub file: fn(PathRef),\n}\npub struct Text {\n    pub page: PageRef,\n    pub line: LineRef,\n    pub name: TypeRef,\n}\npub struct Rules {\n    pub words: WordConfig,\n    pub paths: PathConfig,\n    pub policies: PolicyConfig,\n}\npub struct Hooks {\n    pub on_start: Option<StartData>,\n    pub on_close: Option<CloseData>,\n    pub on_exit: Option<Box<Event<StopData>>>,\n    pub tls: TlsInfo,\n}\n",
    )
    .or_fail()?;
    let output = Str::from_utf8(terms(&dir, &["-f", "unix"])?.stdout).or_fail()?;
    verify_that!(
        output.as_ref(),
        not(contains_substring("same:"))
            .and(not(contains_substring("consistent:tl:")))
            .and(contains_substring("consistent:policy:1\n"))
    )
}

#[gtest]
fn terms_lists_two_words_for_one_thing_and_kept_words() -> Result<()> {
    let dir = term_folder("terms-list", "[]")?;
    fs::write(
        dir.join("a.rs"),
        "pub struct RuleSet {\n    pub grade: GradeRuleSet,\n    pub prune: PruneRuleSet,\n    pub nested: NestedRuleSet,\n    pub path: NameRuleSet,\n    pub open: OpenRuleSet,\n}\n",
    )
    .or_fail()?;
    fs::write(
        dir.join("c.md"),
        "# Names\n\nSet `path` keys: `path.case`, `path.folders`, `path` again.\n",
    )
    .or_fail()?;
    let root = dir.to_str().or_fail()?;
    let unix = terms(&dir, &["-f", "unix"])?;
    verify_that!(unix.status.code(), some(eq(0)))?;
    let mut want = StrBuf::new();
    writeln!(want, "same:path:name:{root}/a.rs:5:{root}/c.md:1").or_fail()?;
    writeln!(want, "consistent:grade:1\nconsistent:prune:1\nsummary:1:2").or_fail()?;
    verify_that!(
        Str::from_utf8(unix.stdout).or_fail()?.as_ref(),
        eq(want.take().as_ref())
    )?;
    let words = terms(&dir, &["-f", "words"])?;
    verify_that!(
        Str::from_utf8(words.stdout).or_fail()?.as_ref(),
        contains_substring("same thing: path ~ name (2:")
            .and(contains_substring(") -> add path to words.terms\n"))
            .and(contains_substring(
                "consistent: grade (1) -> move grade to words.terms\n"
            ))
            .and(ends_with("summary: 1 same thing, 2 consistent\n"))
    )
}

#[gtest]
fn missing_default_config_means_defaults() -> Result<()> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("defaults");
    fs::create_dir_all(dir.join(".git")).or_fail()?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(1)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("defaults")
    )?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(2)))
}

#[gtest]
fn a_folder_inside_uses_the_config_in_a_parent_folder() -> Result<()> {
    let dir = folder("parent", "[text]\ncheck = [\"docs/**/*.md\"]\n")?;
    fs::create_dir_all(dir.join(".git")).or_fail()?;
    fs::create_dir_all(dir.join("docs/deep")).or_fail()?;
    fs::create_dir_all(dir.join("other")).or_fail()?;
    fs::write(dir.join("docs/deep/a.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("other/b.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("top.md"), "unknown\n").or_fail()?;
    verify_that!(
        named(&dir.join("docs"))?.as_ref(),
        eq("deep/a.md:1:1: unknown word \"unknown\" (text)\n")
    )?;
    verify_that!(
        named(&dir.join("docs/deep"))?.as_ref(),
        eq("a.md:1:1: unknown word \"unknown\" (text)\n")
    )?;
    verify_that!(
        named_paths(&dir.join("docs/deep"), &["../../top.md", "."])?.as_ref(),
        eq(
            "a.md:1:1: unknown word \"unknown\" (text)\n../../top.md:1:1: unknown word \"unknown\" (text)\n"
        )
    )?;
    verify_that!(named(&dir.join("other"))?.as_ref(), eq(""))
}

#[gtest]
fn a_named_config_in_a_parent_folder_is_the_root() -> Result<()> {
    let dir = folder("parent-named", "[text]\ncheck = [\"docs/**/*.md\"]\n")?;
    fs::create_dir_all(dir.join("docs/deep")).or_fail()?;
    fs::create_dir_all(dir.join("other")).or_fail()?;
    fs::write(dir.join("docs/deep/a.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("other/b.md"), "unknown\n").or_fail()?;
    fs::write(
        dir.join("other/jargonlint.toml"),
        "[text]\ncheck = [\"**/*.md\"]\n",
    )
    .or_fail()?;
    verify_that!(
        named_paths(&dir.join("docs"), &["-c", "../jargonlint.toml"])?.as_ref(),
        eq("deep/a.md:1:1: unknown word \"unknown\" (text)\n")
    )?;
    verify_that!(
        named_paths(
            &dir.join("docs/deep"),
            &["-c", "../../jargonlint.toml", "."]
        )?
        .as_ref(),
        eq("a.md:1:1: unknown word \"unknown\" (text)\n")
    )?;
    verify_that!(
        named_paths(&dir.join("docs"), &["-c", "../other/jargonlint.toml"])?.as_ref(),
        eq("./deep/a.md:1:1: unknown word \"unknown\" (text)\n")
    )
}

#[gtest]
fn the_known_file_names_pass_the_path_word_check() -> Result<()> {
    let dir = folder(
        "known-names",
        "[words]\ncommon = [\"word\"]\n[path]\ncheck = [\"**/*.md\"]\npresets = [\"markdown\"]\n",
    )?;
    for name in ["README.md", "SECURITY.md", "NOTES.md", "Changelog.md"] {
        fs::write(dir.join(name), "word\n").or_fail()?;
    }
    let stdout = named(&dir)?;
    verify_that!(stdout.as_ref(), not(contains_substring("README.md")))?;
    verify_that!(stdout.as_ref(), not(contains_substring("SECURITY.md")))?;
    verify_that!(
        stdout.as_ref(),
        contains_substring("NOTES.md:1:1: unknown word \"notes\" (path)")
    )?;
    verify_that!(
        stdout.as_ref(),
        contains_substring(
            "Changelog.md:1:1: name is not screaming_snake (rename to \"CHANGELOG.md\")"
        )
    )?;
    verify_that!(stdout.as_ref(), not(contains_substring("\"changelog\"")))
}

#[gtest]
fn a_missing_path_fails_with_its_name_and_a_glob_path_with_a_hint() -> Result<()> {
    let dir = folder("missing-path", CONFIG)?;
    symlink(dir.join("gone"), dir.join("link.md")).or_fail()?;
    let stderr = |args: &[&str]| -> Result<(Option<i32>, Str)> {
        let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
            .args(args)
            .current_dir(&dir)
            .output()
            .or_fail()?;
        Ok((
            output.status.code(),
            Str::from_utf8(output.stderr).or_fail()?,
        ))
    };
    let (code, text) = stderr(&["nope.md"])?;
    verify_that!(code, some(eq(2)))?;
    verify_that!(
        text.as_ref(),
        contains_substring("no file or folder named nope.md")
    )?;
    verify_that!(text.as_ref(), not(contains_substring("glob")))?;
    let (glob_code, glob_text) = stderr(&["*.yml"])?;
    verify_that!(glob_code, some(eq(2)))?;
    verify_that!(
        glob_text.as_ref(),
        contains_substring("no file or folder named *.yml; the shell did not expand the glob")
    )?;
    verify_that!(stderr(&["link.md"])?.0, some(eq(0)))?;
    let locked = dir.join("locked");
    fs::create_dir_all(&locked).or_fail()?;
    fs::write(locked.join("a.md"), "word\n").or_fail()?;
    fs::set_permissions(&locked, Permissions::from_mode(u32::MIN)).or_fail()?;
    let (locked_code, locked_text) = stderr(&["locked/a.md"])?;
    fs::set_permissions(&locked, Permissions::from_mode(0o750)).or_fail()?;
    verify_that!(locked_code, some(eq(2)))?;
    verify_that!(
        locked_text.as_ref(),
        not(contains_substring("no file or folder named"))
    )
}

#[gtest]
fn the_config_search_ends_at_the_git_root() -> Result<()> {
    let dir = folder("parent-git", CONFIG)?;
    fs::create_dir_all(dir.join("inner/.git")).or_fail()?;
    fs::write(dir.join("inner/a.md"), "word\n").or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .current_dir(dir.join("inner"))
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(1)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("defaults")
    )
}

#[gtest]
fn a_binary_file_with_a_code_end_is_skipped() -> Result<()> {
    let dir = empty("binary")?;
    fs::create_dir_all(dir.join(".git")).or_fail()?;
    fs::write(dir.join("word.ts"), b"G\0\0\x10unknown\xff\xfe").or_fail()?;
    fs::write(dir.join("const.ts"), "const word = 1;\n").or_fail()?;
    verify_that!(init(&dir)?.status.code(), some(eq(0)))?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(output.stdout, is_empty())
}

#[gtest]
fn the_config_flag_may_come_before_the_subcommand() -> Result<()> {
    let dir = folder("config-first", RARE)?;
    fs::write(dir.join("a.md"), "used\n").or_fail()?;
    let run = |args: &[&str]| -> Result<Output> {
        Command::new(env!("CARGO_BIN_EXE_jargonlint"))
            .args(args)
            .current_dir(&dir)
            .output()
            .or_fail()
    };
    let output = run(&["-c", "jargonlint.toml", "prune", "--dry-run"])?;
    verify_that!(output.status.code(), some(eq(0)))?;
    let other = run(&["-f", "unix", "prune", "--dry-run"])?;
    verify_that!(other.status.code(), some(eq(2)))?;
    verify_that!(
        Str::from_utf8(other.stderr).or_fail()?.as_ref(),
        contains_substring("put prune first, as only -c may come before the subcommand")
    )
}

#[gtest]
fn where_prints_the_path_of_the_binary_and_writes_no_file() -> Result<()> {
    let dir = empty("where")?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("where")
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(0)))?;
    let stdout = Str::from_utf8(output.stdout).or_fail()?;
    let path = stdout.as_ref().strip_suffix('\n').or_fail()?;
    verify_that!(
        fs::canonicalize(path).or_fail()?,
        eq(&fs::canonicalize(env!("CARGO_BIN_EXE_jargonlint")).or_fail()?)
    )?;
    verify_that!(fs::read_dir(&dir).or_fail()?.count(), eq(0))
}

#[gtest]
fn the_stdout_mark_as_a_path_means_stdin() -> Result<()> {
    let dir = folder("stdin-mark", CONFIG)?;
    let output = run(&dir, &["-f", "unix", "-"], b"zork\n")?;
    verify_that!(output.status.code(), some(eq(1)))?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq("<text>:1:1: unknown word \"zork\" (text)\n")
    )
}

#[gtest]
fn clean_stdin_exits_zero_and_prints_nothing() -> Result<()> {
    let dir = folder("stdin", CONFIG)?;
    let output = run(&dir, &["--stdin"], b"word\n")?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(output.stdout, is_empty())
}

#[gtest]
fn exclude_applies_to_absolute_paths() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let skip = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("exclude")
        .join("skip");
    let mut config = StrBuf::new();
    config.push_str(CONFIG);
    config.push_str("[skip]\npaths = [\"");
    config.push_str(skip.strip_prefix(root).or_fail()?.to_str().or_fail()?);
    config.push_str("/**\"]\n");
    let dir = folder("exclude", config.as_str())?;
    fs::create_dir_all(&skip).or_fail()?;
    fs::write(skip.join("a.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))
}

#[gtest]
fn skip_gitignored_true_skips_files_and_folders() -> Result<()> {
    let stdout = skipped_tree("gitignore", CONFIG)?;
    verify_that!(
        stdout.as_ref(),
        all!(
            contains_substring("/a.md:"),
            contains_substring("/.hidden/h.md:"),
            not(contains_substring("private.md")),
            not(contains_substring("b.md"))
        )
    )
}

#[gtest]
fn skip_gitignored_false_lints_each_path() -> Result<()> {
    let mut config = StrBuf::new();
    config.push_str(CONFIG);
    config.push_str("[skip]\ngitignored = false\n");
    let stdout = skipped_tree("no-gitignore", config.as_str())?;
    verify_that!(
        stdout.as_ref(),
        all!(
            contains_substring("/a.md:"),
            contains_substring("/.hidden/h.md:"),
            contains_substring("/private.md:"),
            contains_substring("/build/b.md:")
        )
    )
}

#[gtest]
fn threads_one_finds_what_many_threads_find() -> Result<()> {
    let mut one = StrBuf::new();
    one.push_str("threads = 1\n");
    one.push_str(CONFIG);
    let mut many = StrBuf::new();
    many.push_str("threads = 64\n");
    many.push_str(CONFIG);
    let lines = |stdout: Str| -> Vec<Str> {
        stdout
            .lines()
            .map(|line| Str::from(line.rsplit_once('/').map_or(line, |(_dir, name)| name)))
            .collect()
    };
    verify_that!(
        lines(skipped_tree("threads-one", one.as_str())?),
        eq(&lines(skipped_tree("threads-many", many.as_str())?))
    )
}

#[gtest]
fn threads_zero_fails() -> Result<()> {
    let dir = folder("threads-zero", "threads = 0\n")?;
    let output = run(&dir, &[dir.to_str().or_fail()?], &[])?;
    verify_that!(output.status.code(), some(eq(2_i32)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("threads")
    )
}

#[gtest]
fn skip_bytes_skip_short_and_long_files() -> Result<()> {
    let mut config = StrBuf::new();
    config.push_str(CONFIG);
    config.push_str("[skip]\nsmaller_than_bytes = 4\nlarger_than_bytes = 10\n");
    let dir = folder("skip-bytes", config.as_str())?;
    fs::write(dir.join("short.md"), "\u{e9}\n").or_fail()?;
    fs::write(dir.join("mid.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("long.md"), "unknown unknown\n").or_fail()?;
    let stdout = Str::from_utf8(lint_folder(&dir)?.stdout).or_fail()?;
    verify_that!(
        stdout.as_ref(),
        all!(
            contains_substring("/mid.md"),
            not(contains_substring("short.md")),
            not(contains_substring("long.md"))
        )
    )
}

#[gtest]
fn name_and_text_checks_pick_their_files() -> Result<()> {
    let dir = folder(
        "picks",
        "[words]\ncommon = []\n[text]\ncheck = [\"**/*.md\"]\n[name]\ncheck = [\"**/*.rs\"]\n",
    )?;
    fs::write(dir.join("a.rs"), "fn rare(){} // gone\n").or_fail()?;
    fs::write(dir.join("b.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("c.txt"), "skipped\n").or_fail()?;
    let stdout = Str::from_utf8(lint_folder(&dir)?.stdout).or_fail()?;
    verify_that!(
        stdout.as_ref(),
        all!(
            contains_substring("rare"),
            contains_substring("unknown"),
            not(contains_substring("gone")),
            not(contains_substring("skipped"))
        )
    )
}

#[gtest]
fn utf16_with_a_byte_order_mark_is_read() -> Result<()> {
    let dir = folder("utf16", CONFIG)?;
    let text = "\u{feff}unknown\n";
    let little: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let big: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
    fs::write(dir.join("little.md"), little).or_fail()?;
    fs::write(dir.join("big.md"), big).or_fail()?;
    let output = lint_folder(&dir)?;
    let stdout = Str::from_utf8(output.stdout).or_fail()?;
    verify_that!(
        (output.status.code(), stdout.as_ref()),
        (
            eq(Some(1)),
            all!(
                contains_substring("/little.md\n  1:1  error  unknown word"),
                contains_substring("/big.md\n  1:1  error  unknown word")
            )
        )
    )
}

#[gtest]
fn utf16_stdin_with_a_byte_order_mark_is_read() -> Result<()> {
    let dir = folder("utf16-stdin", CONFIG)?;
    let text: Vec<u8> = "\u{feff}unknown\n"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let output = run(&dir, &["--stdin"], &text)?;
    let stdout = Str::from_utf8(output.stdout).or_fail()?;
    verify_that!(
        (output.status.code(), stdout.as_ref()),
        (eq(Some(1)), contains_substring("unknown word \"unknown\""))
    )
}

#[gtest]
fn utf16_without_whole_units_is_a_hit_and_without_a_mark_is_binary() -> Result<()> {
    let dir = folder("utf16-broken", CONFIG)?;
    let units =
        |text: &[u16]| -> Vec<u8> { text.iter().flat_map(|unit| unit.to_le_bytes()).collect() };
    let plain: Vec<u16> = "caf\u{e9}\n".encode_utf16().collect();
    let mut odd = units(&[0xfeff, 0x61]);
    odd.push(0x62);
    fs::write(dir.join("nomark.md"), units(&plain)).or_fail()?;
    fs::write(dir.join("odd.md"), odd).or_fail()?;
    fs::write(dir.join("lone.md"), units(&[0xfeff, 0xd800, 0x61])).or_fail()?;
    fs::write(dir.join("good.md"), "unknown\n").or_fail()?;
    let output = run(&dir, &["-f", "unix", dir.to_str().or_fail()?], &[])?;
    let stdout = Str::from_utf8(output.stdout).or_fail()?;
    verify_that!(
        (output.status.code(), stdout.as_ref()),
        (
            eq(Some(1)),
            all!(
                contains_substring("/good.md"),
                not(contains_substring("nomark.md")),
                contains_substring("odd.md:1:1: not UTF-8 text"),
                contains_substring("lone.md:1:1: not UTF-8 text")
            )
        )
    )
}

#[gtest]
fn named_file_outside_include_is_checked() -> Result<()> {
    let dir = folder("named", CONFIG)?;
    let file = dir.join("text.txt");
    fs::write(&file, "unknown\n").or_fail()?;
    let output = run(&dir, &[file.to_str().or_fail()?], &[])?;
    verify_that!(output.status.code(), some(eq(1_i32)))
}

#[gtest]
fn word_length_flags_skip_short_and_long_words() -> Result<()> {
    let dir = folder("word-length", CONFIG)?;
    let output = run(
        &dir,
        &[
            "--stdin",
            "-f",
            "unix",
            "--skip-words-shorter-than",
            "3",
            "--skip-words-longer-than",
            "5",
        ],
        b"an use syllable\n",
    )?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq("<text>:1:4: unknown word \"use\" (text)\n")
    )
}

#[gtest]
fn formulas_over_grade_flag_out_of_range_exits_two() -> Result<()> {
    let dir = folder("formulas-over-grade", CONFIG)?;
    let output = run(&dir, &["--stdin", "--formulas-over-grade", "9"], b"word\n")?;
    verify_that!(output.status.code(), some(eq(2)))?;
    let stderr = Str::from_utf8(output.stderr).or_fail()?;
    verify_that!(
        stderr.as_ref(),
        all!(
            contains_substring("settings have invalid values"),
            contains_substring("grade.formulas_over")
        )
    )
}

#[gtest]
fn swap_terms_and_prune_check_the_settings() -> Result<()> {
    let dir = folder(
        "both-lists",
        "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"copy\"]\nterms = [\"copy\"]\n",
    )?;
    for sub in ["swap", "terms", "prune"] {
        let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
            .args([sub, "--config"])
            .arg(dir.join("jargonlint.toml"))
            .arg(&dir)
            .output()
            .or_fail()?;
        verify_that!(output.status.code(), some(eq(2)))?;
        let stderr = Str::from_utf8(output.stderr).or_fail()?;
        verify_that!(
            stderr.as_ref(),
            all!(
                contains_substring("settings have invalid values"),
                contains_substring("words.common")
            )
        )?;
    }
    Ok(())
}

#[gtest]
fn a_type_error_in_the_config_uses_plain_words() -> Result<()> {
    let cases = [
        (
            "type-words-whole",
            "[grade]\nmax_words = \"x\"\n",
            "a whole number",
            "usize",
        ),
        (
            "type-words-one-up",
            "threads = 0\n",
            "a whole number of 1 or more",
            "usize",
        ),
        (
            "type-words-flag",
            "[skip]\ngitignored = 1\n",
            "true or false",
            "boolean",
        ),
    ];
    for (name, text, plain, jargon) in cases {
        let dir = folder(name, text)?;
        let output = run(&dir, &["--stdin"], b"word\n")?;
        verify_that!(output.status.code(), some(eq(2)))?;
        let stderr = Str::from_utf8(output.stderr).or_fail()?;
        verify_that!(stderr.as_ref(), contains_substring(plain))?;
        verify_that!(stderr.as_ref(), not(contains_substring(jargon)))?;
    }
    Ok(())
}

#[gtest]
fn an_empty_root_or_probe_list_names_its_key() -> Result<()> {
    let cases = [
        ("empty-root", "[files]\nroot = \"\"\n", "files.root"),
        ("empty-probe", "[path]\nprobe = []\n", "path.probe"),
    ];
    for (name, text, key) in cases {
        let dir = folder(name, text)?;
        let output = run(&dir, &["--stdin"], b"word\n")?;
        verify_that!(output.status.code(), some(eq(2)))?;
        let stderr = Str::from_utf8(output.stderr).or_fail()?;
        verify_that!(
            stderr.as_ref(),
            all!(
                contains_substring("settings have invalid values"),
                contains_substring(key)
            )
        )?;
    }
    Ok(())
}

#[gtest]
fn threads_over_the_cap_exits_two() -> Result<()> {
    let dir = folder(
        "threads-cap",
        "threads = 1_000_000_000_000\n[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = []\n",
    )?;
    let output = run(&dir, &["--stdin"], b"word\n")?;
    verify_that!(output.status.code(), some(eq(2)))?;
    let stderr = Str::from_utf8(output.stderr).or_fail()?;
    verify_that!(
        stderr.as_ref(),
        all!(
            contains_substring("settings have invalid values"),
            contains_substring("threads")
        )
    )
}

#[gtest]
fn symlink_to_folder_is_skipped() -> Result<()> {
    let dir = folder("symlink", CONFIG)?;
    fs::create_dir_all(dir.join("docs")).or_fail()?;
    fs::write(dir.join("docs").join("a.md"), "word\n").or_fail()?;
    symlink(dir.join("docs"), dir.join("link.md")).or_fail()?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))
}

#[gtest]
fn config_paths_out_of_the_repo_fail() -> Result<()> {
    let top = empty("outside-paths")?;
    let repo = top.join("repo");
    fs::create_dir_all(&repo).or_fail()?;
    fs::write(top.join("secret.md"), "unknown\n").or_fail()?;
    for paths in ["\"..\"", "\"/\""] {
        let mut config = StrBuf::new();
        config.push_str(CONFIG);
        config.push_str("[files]\npaths = [");
        config.push_str(paths);
        config.push_str("]\n");
        fs::write(repo.join("jargonlint.toml"), config.as_str()).or_fail()?;
        let (code, text) = outside(&repo)?;
        verify_that!(code, some(eq(2)))?;
        verify_that!(
            text.as_ref(),
            all!(
                contains_substring("is out of the repo folder"),
                not(contains_substring("unknown"))
            )
        )?;
    }
    Ok(())
}

#[gtest]
fn a_link_out_of_the_walk_is_read_only_when_named() -> Result<()> {
    let top = empty("outside-link")?;
    let repo = top.join("repo");
    fs::create_dir_all(repo.join("sub")).or_fail()?;
    fs::write(repo.join("jargonlint.toml"), CONFIG).or_fail()?;
    fs::write(repo.join("sub").join("a.txt"), "unknown\n").or_fail()?;
    fs::write(top.join("secret.md"), "unknown\n").or_fail()?;
    symlink(repo.join("sub").join("a.txt"), repo.join("inner.md")).or_fail()?;
    symlink(top.join("secret.md"), repo.join("outer.md")).or_fail()?;
    verify_that!(
        named(&repo)?.as_ref(),
        all!(
            contains_substring("inner.md"),
            not(contains_substring("outer.md"))
        )
    )?;
    verify_that!(
        named_paths(&repo, &["outer.md"])?.as_ref(),
        contains_substring("outer.md")
    )
}

#[gtest]
fn a_config_link_out_of_its_folder_fails() -> Result<()> {
    let top = empty("outside-config")?;
    let repo = top.join("repo");
    fs::create_dir_all(&repo).or_fail()?;
    fs::write(top.join("jargonlint.toml"), CONFIG).or_fail()?;
    symlink(top.join("jargonlint.toml"), repo.join("jargonlint.toml")).or_fail()?;
    let (code, text) = outside(&repo)?;
    verify_that!(code, some(eq(2)))?;
    verify_that!(
        text.as_ref(),
        contains_substring("is out of the repo folder")
    )
}

#[gtest]
fn stdin_over_the_byte_cap_fails_and_a_named_file_is_skipped() -> Result<()> {
    let mut config = StrBuf::new();
    config.push_str(CONFIG);
    config.push_str("[skip]\nlarger_than_bytes = 10\n");
    let dir = folder("stdin-cap", config.as_str())?;
    let output = run(&dir, &["--stdin"], b"unknown unknown\n")?;
    verify_that!(output.status.code(), some(eq(2)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("over 10 bytes")
    )?;
    verify_that!(
        run(&dir, &["--stdin"], b"word\n")?.status.code(),
        some(eq(0))
    )?;
    let long = dir.join("long.md");
    fs::write(&long, "unknown unknown\n").or_fail()?;
    verify_that!(
        run(&dir, &[long.to_str().or_fail()?], &[])?.status.code(),
        some(eq(0))
    )
}

#[gtest]
fn a_file_that_is_not_utf8_is_a_hit_and_the_rest_is_checked() -> Result<()> {
    let dir = folder("unreadable", CONFIG)?;
    fs::write(dir.join("a.md"), b"word \xe9\n").or_fail()?;
    fs::write(dir.join("b.md"), "unknown\n").or_fail()?;
    let output = run(&dir, &["-f", "unix", dir.to_str().or_fail()?], &[])?;
    verify_that!(output.status.code(), some(eq(1)))?;
    let stdout = Str::from_utf8(output.stdout).or_fail()?;
    verify_that!(
        stdout.as_ref(),
        contains_substring("a.md:1:1: not UTF-8 text")
    )?;
    verify_that!(
        stdout.as_ref(),
        contains_substring("b.md:1:1: unknown word")
    )
}

#[gtest]
fn prune_skips_a_file_that_is_not_utf8() -> Result<()> {
    let dir = folder("prune-not-utf8", RARE)?;
    fs::write(dir.join("a.md"), b"used \xe9\n").or_fail()?;
    fs::write(dir.join("b.md"), "used\n").or_fail()?;
    let output = prune(&dir, &["--dry-run"])?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("skipped")
    )
}

#[gtest]
fn init_with_a_config_in_a_parent_folder_counts_the_parent() -> Result<()> {
    let dir = empty("init-parent")?;
    fs::create_dir_all(dir.join("sub")).or_fail()?;
    fs::write(dir.join("top.md"), "Keep the file.\n").or_fail()?;
    fs::write(dir.join("sub/a.md"), "Keep the words.\n").or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["-c", "../jargonlint.toml", "init"])
        .current_dir(dir.join("sub"))
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        contains_substring("\"file\"")
    )?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(0)))
}

#[gtest]
fn strip_lists_then_cuts_comments() -> Result<()> {
    let dir = folder("strip", COMMENTS)?;
    let file = dir.join("a.rs");
    fs::write(&file, "// gone\nfn main() {} // gone\n").or_fail()?;
    let jargonlint = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_jargonlint"))
            .args(args)
            .current_dir(&dir)
            .output()
            .or_fail()
    };
    let output = jargonlint(&["-f", "unix", "a.rs"])?;
    verify_that!(output.status.code(), some(eq(1_i32)))?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        contains_substring("normal comment to strip (line, after code)")
    )?;
    verify_that!(
        jargonlint(&["strip", "--dry-run"])?.status.code(),
        some(eq(1_i32))
    )?;
    verify_that!(
        fs::read(&file).or_fail()?,
        eq(b"// gone\nfn main() {} // gone\n")
    )?;
    verify_that!(jargonlint(&["strip"])?.status.code(), some(eq(0_i32)))?;
    verify_that!(fs::read(&file).or_fail()?, eq(b"fn main() {}\n"))?;
    verify_that!(
        jargonlint(&["strip", "--dry-run"])?.status.code(),
        some(eq(0_i32))
    )?;
    verify_that!(jargonlint(&["a.rs"])?.status.code(), some(eq(0_i32)))
}

#[gtest]
fn strip_skips_bad_files_and_fails() -> Result<()> {
    let dir = folder("strip-bad", COMMENTS)?;
    let (raw, good) = (dir.join("a.rs"), dir.join("b.rs"));
    let locked = dir.join("c.rs");
    fs::write(&locked, "// kept\n").or_fail()?;
    fs::set_permissions(&locked, Permissions::from_mode(u32::MIN)).or_fail()?;
    fs::write(&raw, b"// \xff\n").or_fail()?;
    fs::write(&good, "// gone\nfn main() {}\n").or_fail()?;
    fs::set_permissions(&good, Permissions::from_mode(0o640)).or_fail()?;
    let encoded = dir.join("d.rs");
    let utf16: Vec<u8> = "\u{feff}// kept\n"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    fs::write(&encoded, &utf16).or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("strip")
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(2_i32)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        all![
            contains_substring("c.rs"),
            contains_substring("d.rs is UTF-16"),
            not(contains_substring("a.rs"))
        ]
    )?;
    verify_that!(fs::read(&raw).or_fail()?, eq(b"// \xff\n"))?;
    verify_that!(fs::read(&encoded).or_fail()?, eq(&utf16))?;
    verify_that!(
        fs::metadata(&good).or_fail()?.permissions().mode() & 0o777,
        eq(0o640)
    )?;
    verify_that!(fs::read(&good).or_fail()?, eq(b"fn main() {}\n"))
}

#[gtest]
fn strip_kept_file_exits_one() -> Result<()> {
    let case = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/strip/code-change-kept");
    let dir = folder(
        "strip-kept",
        &Str::from_utf8(fs::read(case.join("config.toml")).or_fail()?).or_fail()?,
    )?;
    let mut copied = Vec::with_capacity(usize::MIN);
    for entry in fs::read_dir(&case).or_fail()? {
        let from = entry.or_fail()?.path();
        if from.file_stem().is_some_and(|stem| stem == "input") {
            let (to, text) = (
                dir.join(from.file_name().or_fail()?),
                fs::read(&from).or_fail()?,
            );
            fs::write(&to, &text).or_fail()?;
            copied.push((to, text));
        }
    }
    verify_that!(copied, len(eq(1)))?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("strip")
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(output.status.code(), some(eq(1_i32)))?;
    for (file, text) in &copied {
        verify_that!(fs::read(file).or_fail()?, eq(text))?;
    }
    let (file, text) = copied.first().or_fail()?;
    let mut child = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["strip", "--dry-run", "--stdin", "--stdin-filename"])
        .arg(file.file_name().or_fail()?)
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .or_fail()?;
    child.stdin.take().or_fail()?.write_all(text).or_fail()?;
    verify_that!(
        child.wait_with_output().or_fail()?.status.code(),
        some(eq(1_i32))
    )
}

#[gtest]
fn prune_lists_fewest_first_and_drops_unused_words() -> Result<()> {
    let dir = folder("prune", RARE)?;
    fs::write(dir.join("a.md"), "used USED rare\n").or_fail()?;
    let output = prune(&dir, &[])?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq("   0 unused\n")
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("# keep\n[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"Used\", \"rare\"]\n")
    )
}

#[gtest]
fn prune_max_count_drops_rare_words() -> Result<()> {
    let dir = folder("prune-max", RARE)?;
    fs::write(dir.join("a.md"), "used used rare\n").or_fail()?;
    verify_that!(
        prune(&dir, &["--max-count", "1"])?.status.code(),
        some(eq(0))
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("# keep\n[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"Used\"]\n")
    )
}

#[gtest]
fn prune_longer_than_drops_long_words() -> Result<()> {
    let dir = folder("prune-long", LONG)?;
    fs::write(dir.join("a.md"), "allowed used\n").or_fail()?;
    verify_that!(
        prune(&dir, &["--longer-than", "5"])?.status.code(),
        some(eq(0))
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"short\", \"used\"]\n")
    )
}

#[gtest]
fn prune_longer_than_with_max_count_drops_matches_of_both() -> Result<()> {
    let dir = folder("prune-long-max", LONG)?;
    fs::write(dir.join("a.md"), "allowed used\n").or_fail()?;
    verify_that!(
        prune(&dir, &["--longer-than", "5", "--max-count", "0"])?
            .status
            .code(),
        some(eq(0))
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"short\", \"allowed\", \"used\"]\n")
    )
}

#[gtest]
fn prune_more_syllables_than_drops_polysyllables() -> Result<()> {
    let dir = folder("prune-syllables", SYLLABLES)?;
    fs::write(dir.join("a.md"), "syllable used\n").or_fail()?;
    verify_that!(
        prune(&dir, &["--more-syllables-than", "2"])?.status.code(),
        some(eq(0))
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"short\", \"unused\", \"used\"]\n")
    )
}

#[gtest]
fn prune_more_syllables_than_with_max_count_drops_matches_of_both() -> Result<()> {
    let dir = folder("prune-syllables-max", SYLLABLES)?;
    fs::write(dir.join("a.md"), "syllable used\n").or_fail()?;
    verify_that!(
        prune(&dir, &["--more-syllables-than", "1", "--max-count", "0"])?
            .status
            .code(),
        some(eq(0))
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq(
            "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"short\", \"syllable\", \"used\"]\n"
        )
    )
}

#[gtest]
fn prune_uses_lists_each_use_of_dropped_words() -> Result<()> {
    let dir = folder("prune-uses", RARE)?;
    fs::write(
        dir.join("a.md"),
        "used used rare
",
    )
    .or_fail()?;
    let words = prune(
        &dir,
        &["--dry-run", "--uses", "-f", "words", "--max-count", "1"],
    )?;
    verify_that!(
        Str::from_utf8(words.stdout).or_fail()?.as_ref(),
        contains_substring("1 rare text ")
    )?;
    let output = prune(&dir, &["--uses", "-f", "unix", "--max-count", "1"])?;
    verify_that!(output.status.code(), some(eq(0)))?;
    let stdout = Str::from_utf8(output.stdout).or_fail()?;
    verify_that!(
        stdout.as_ref(),
        contains_substring("a.md:1:11: use of \"rare\"")
    )?;
    verify_that!(stdout.as_ref(), not(contains_substring("use of \"used\"")))
}

#[gtest]
fn prune_word_drops_only_that_word() -> Result<()> {
    let dir = folder("prune-word", RARE)?;
    fs::write(
        dir.join("a.md"),
        "used rare
",
    )
    .or_fail()?;
    verify_that!(prune(&dir, &["--word", "Rare"])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("# keep\n[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"Used\", \"unused\"]\n")
    )
}

#[gtest]
fn prune_dry_run_keeps_the_config() -> Result<()> {
    let dir = folder("prune-dry", RARE)?;
    fs::write(dir.join("a.md"), "used\n").or_fail()?;
    let output = prune(&dir, &["--dry-run"])?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("2 words to prune")
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq(RARE)
    )
}

#[gtest]
fn prune_only_in_drops_words_used_only_in_matches() -> Result<()> {
    let dir = folder("prune-only-in", RARE)?;
    fs::create_dir_all(dir.join("t")).or_fail()?;
    fs::write(dir.join("a.md"), "used\n").or_fail()?;
    fs::write(dir.join("t/b.md"), "rare used\n").or_fail()?;
    verify_that!(
        prune(&dir, &["--only-in", "**/t/*.md"])?.status.code(),
        some(eq(0))
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("# keep\n[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"Used\", \"unused\"]\n")
    )
}

#[gtest]
fn prune_has_base_drops_words_with_an_allowed_base() -> Result<()> {
    let dir = folder(
        "prune-base",
        "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"exit\", \"exits\", \"tests\"]\n",
    )?;
    fs::write(dir.join("a.md"), "exit exits tests\n").or_fail()?;
    verify_that!(prune(&dir, &["--has-base"])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\"exit\", \"tests\"]\n")
    )
}

#[gtest]
fn prune_uses_marks_names_and_text() -> Result<()> {
    let dir = folder(
        "prune-kind",
        "[text]\ncheck = [\"**/*.rs\"]\n[name]\ncheck = [\"**/*.rs\"]\n[words]\ncommon = [\"rare\", \"used\", \"word\"]\n",
    )?;
    fs::write(dir.join("a.rs"), "fn rare(){\"used\";} // word\n").or_fail()?;
    let output = prune(
        &dir,
        &["--dry-run", "--uses", "-f", "unix", "--max-count", "1"],
    )?;
    let stdout = Str::from_utf8(output.stdout).or_fail()?;
    verify_that!(
        stdout.as_ref(),
        all![
            contains_substring("a.rs:1:4: use of \"rare\" (name)"),
            contains_substring("a.rs:1:12: use of \"used\" (text)"),
            contains_substring("a.rs:1:23: use of \"word\" (text)")
        ]
    )
}

#[gtest]
fn prune_only_text_keeps_words_used_as_names() -> Result<()> {
    let dir = folder(
        "prune-text",
        "[text]\ncheck = [\"**/*.rs\"]\n[name]\ncheck = [\"**/*.rs\"]\n[words]\ncommon = [\"rare\", \"used\"]\n",
    )?;
    fs::write(dir.join("a.rs"), "fn rare(){\"used\";}\n").or_fail()?;
    verify_that!(prune(&dir, &["--only-text"])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq(
            "[text]\ncheck = [\"**/*.rs\"]\n[name]\ncheck = [\"**/*.rs\"]\n[words]\ncommon = [\"rare\"]\n"
        )
    )
}

#[gtest]
fn prune_only_text_keeps_words_used_only_in_code() -> Result<()> {
    let dir = folder(
        "prune-code",
        "[text]\ncheck = [\"**/*.rs\"]\n[name]\ncheck = [\"**/*.rs\"]\n[words]\ncommon = [\"rare\", \"return\", \"used\"]\n",
    )?;
    fs::write(dir.join("a.rs"), "fn rare(){return \"used\";}\n").or_fail()?;
    verify_that!(prune(&dir, &["--only-text"])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq(
            "[text]\ncheck = [\"**/*.rs\"]\n[name]\ncheck = [\"**/*.rs\"]\n[words]\ncommon = [\"rare\", \"return\"]\n"
        )
    )
}

#[gtest]
fn prune_skips_the_config_words_list() -> Result<()> {
    let dir = folder(
        "prune-self",
        "[text]\ncheck = [\"**/*.toml\"]\n[words]\ncommon = [\"word\"]\n",
    )?;
    verify_that!(prune(&dir, &[])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("[text]\ncheck = [\"**/*.toml\"]\n[words]\ncommon = []\n")
    )
}

#[gtest]
fn prune_finds_words_allowed_on_one_line() -> Result<()> {
    let dir = folder(
        "prune-one-line",
        "words.common = [\"used\", \"gone\"]\n[text]\ncheck = [\"**/*.md\"]\n",
    )?;
    fs::write(dir.join("a.md"), "used\n").or_fail()?;
    verify_that!(prune(&dir, &[])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("words.common = [\"used\"]\n[text]\ncheck = [\"**/*.md\"]\n")
    )
}

#[gtest]
fn prune_without_words_fails() -> Result<()> {
    let dir = folder("prune-none", "[text]\ncheck = [\"**/*.md\"]\n")?;
    let output = prune(&dir, &[])?;
    verify_that!(output.status.code(), some(eq(2)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("has no words.common list")
    )
}

#[gtest]
fn prune_keeps_each_line_of_the_list() -> Result<()> {
    let dir = folder(
        "prune-lines",
        "[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\n    \"gone\", \"used\",\n    \"dead\",\n    \"left\",\n]\n",
    )?;
    fs::write(dir.join("a.md"), "used left\n").or_fail()?;
    verify_that!(prune(&dir, &[])?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq("[text]\ncheck = [\"**/*.md\"]\n[words]\ncommon = [\n    \"used\",\n    \"left\",\n]\n")
    )
}

#[gtest]
fn init_writes_only_the_base_words_in_use() -> Result<()> {
    let dir = empty("init")?;
    fs::write(dir.join("a.md"), "Keep the words, jargonlint.\n").or_fail()?;
    let output = init(&dir)?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("wrote 3 words to jargonlint.toml")
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq(
            "[skip]\npaths = []\nsmaller_than_bytes = 1\nlarger_than_bytes = 1_048_576\n\n[text]\ncheck = [\"**/*.md\"]\nskip = []\n\n[grade]\ncheck = [\"**/*.md\"]\nmax = 9\nmax_words = 25\nmax_negative_words = 1\nmax_file_bytes = 15_000\n\n[symbols]\nallowed = []\n\n[words]\nskip_longer_than = 30\nskip_shorter_than = 1\nterms = []\ncommon = [\n    \"keep\",\n    \"the\",\n    \"words\",\n]\n"
        )
    )?;
    verify_that!(lint_folder(&dir)?.status.code(), some(eq(1)))
}

#[gtest]
fn init_writes_only_words_on_the_base_list() -> Result<()> {
    let dir = empty("init-short")?;
    short_word_text(&dir)?;
    verify_that!(init(&dir)?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        ends_with("skip_shorter_than = 1\nterms = []\ncommon = [\n    \"runs\",\n]\n")
    )?;
    verify_that!(
        named(&dir)?.lines().map(Str::from).collect::<Vec<_>>(),
        elements_are![starts_with("./a.md:1:1: unknown word")]
    )
}

#[gtest]
fn short_words_are_checked_by_default() -> Result<()> {
    let dir = folder("short-default", "[words]\ncommon = [\"runs\"]\n")?;
    short_word_text(&dir)?;
    verify_that!(
        named(&dir)?.lines().map(Str::from).collect::<Vec<_>>(),
        elements_are![starts_with("./a.md:1:1: unknown word")]
    )
}

#[gtest]
fn init_sets_the_presets_of_the_code_in_the_repo() -> Result<()> {
    let dir = empty("init-presets")?;
    fs::write(dir.join("a.rs"), "fn main() {}\n").or_fail()?;
    fs::write(dir.join("b.py"), "x = 1\n").or_fail()?;
    fs::write(dir.join("README.md"), "Keep the words.\n").or_fail()?;
    verify_that!(init(&dir)?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        contains_substring(
            "[name]\ncheck = [\"**/*.py\", \"**/*.rs\"]\n\n[path]\ncheck = [\"**\"]\nskip = [\".*\"]\npresets = [\"python\", \"rust\"]\n"
        )
    )
}

#[gtest]
fn init_skips_name_globs_covered_by_broader_globs() -> Result<()> {
    let dir = empty("init-covered")?;
    fs::write(dir.join("Card.cs"), "class Card {}\n").or_fail()?;
    verify_that!(init(&dir)?.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        contains_substring("[name]\ncheck = [\"**/*.cs\"]\n")
    )
}

#[gtest]
fn init_skips_a_file_that_cannot_be_read() -> Result<()> {
    let dir = empty("init-unreadable")?;
    fs::write(dir.join("a.md"), [0xff]).or_fail()?;
    fs::write(dir.join("b.md"), "keep\n").or_fail()?;
    let output = init(&dir)?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("skipped ./a.md")
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        contains_substring("paths = [\"a.md\"]")
    )?;
    let lint = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(lint.status.code(), some(eq(0)))
}

#[gtest]
fn init_writes_consistent_words_as_terms() -> Result<()> {
    let dir = empty("init-terms")?;
    fs::write(
        dir.join("a.rs"),
        "pub struct RuleSet {\n    pub grade: GradeRuleSet,\n    pub prune: PruneRuleSet,\n    pub path: NameRuleSet,\n}\npub struct Other {\n    pub path: PathRuleSet,\n}\n",
    )
    .or_fail()?;
    let output = init(&dir)?;
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("to jargonlint.toml, 2 as terms, and")
    )?;
    let config = Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?).or_fail()?;
    verify_that!(
        config.as_ref(),
        contains_substring("terms = [\"grade\", \"prune\"]\n")
            .and(contains_substring("    \"path\",\n"))
            .and(not(contains_substring("    \"grade\",\n")))
            .and(not(contains_substring("    \"prune\",\n")))
    )?;
    verify_that!(
        named(&dir)?.as_ref(),
        not(contains_substring("grade")).and(not(contains_substring("prune")))
    )
}

#[gtest]
fn init_keeps_a_config_that_exists() -> Result<()> {
    let dir = folder("init-exists", CONFIG)?;
    let output = init(&dir)?;
    verify_that!(output.status.code(), some(eq(2)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("already exists")
    )?;
    verify_that!(
        Str::from_utf8(fs::read(dir.join("jargonlint.toml")).or_fail()?)
            .or_fail()?
            .as_ref(),
        eq(CONFIG)
    )
}

#[gtest]
fn list_files_prints_matches_and_lints_none() -> Result<()> {
    let dir = folder("list-files", CONFIG)?;
    fs::write(dir.join("b.md"), "unknown\n").or_fail()?;
    fs::write(dir.join("a.md"), "word\n").or_fail()?;
    fs::write(dir.join("c.txt"), "unknown\n").or_fail()?;
    let output = run(&dir, &["--list-files", dir.to_str().or_fail()?], &[])?;
    let mut expected = StrBuf::new();
    for name in ["a.md", "b.md"] {
        writeln!(expected, "{}", dir.join(name).display()).or_fail()?;
    }
    verify_that!(output.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq(expected.take().as_ref())
    )
}

#[gtest]
fn parser_override_remaps_a_token_kind() -> Result<()> {
    let args = ["--stdin", "--stdin-filename", "a.rs"];
    let plain = folder("parser-plain", CONFIG)?;
    verify_that!(
        run(&plain, &args, b"return word\n")?.status.code(),
        some(eq(0))
    )?;
    let remapped = folder("parser-kind", KIND)?;
    let output = run(&remapped, &args, b"return word\n")?;
    verify_that!(output.status.code(), some(eq(1)))?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        contains_substring("return")
    )
}

#[gtest]
fn parser_added_in_config_lints_its_files() -> Result<()> {
    let dir = folder("parser-added", ADDED)?;
    let text = b"hidden word # word\n";
    let plain = run(&dir, &["--stdin", "--stdin-filename", "a.txt"], text)?;
    verify_that!(plain.status.code(), some(eq(1)))?;
    let parsed = run(&dir, &["--stdin", "--stdin-filename", "a.demo"], text)?;
    verify_that!(parsed.status.code(), some(eq(0)))?;
    let hit = run(
        &dir,
        &["--stdin", "--stdin-filename", "a.demo"],
        b"word # unknown\n",
    )?;
    verify_that!(hit.status.code(), some(eq(1)))
}

#[gtest]
fn broken_parser_config_exits_two_and_names_the_parser() -> Result<()> {
    let args = ["--stdin", "--stdin-filename", "a.rs"];
    for (case, config, named) in [
        ("parser-regex", BAD_REGEX, "the rust parser"),
        ("parser-sniff", BAD_SNIFF, "syntax.sniff"),
        ("parser-sniff-size", BIG_SNIFF, "syntax.sniff"),
        ("comments-empty", EMPTY_PLACE, "place"),
        ("parser-token", BAD_TOKEN, "Nope"),
        ("parser-missing", MISSING, "nope"),
        ("parser-default", NO_DEFAULT, "syntax.default"),
    ] {
        let dir = folder(case, config)?;
        let output = run(&dir, &args, b"word\n")?;
        verify_that!(output.status.code(), some(eq(2)))?;
        verify_that!(
            Str::from_utf8(output.stderr).or_fail()?.as_ref(),
            contains_substring(named)
        )?;
    }
    Ok(())
}

#[gtest]
fn deep_nesting_does_not_crash() -> Result<()> {
    let dir = folder("deep-nesting", CONFIG)?;
    let mut text = StrBuf::new();
    text.push_str("word = `");
    for _level in 0..20_000 {
        text.push_str("${`");
    }
    let output = run(
        &dir,
        &["--stdin", "--stdin-filename", "a.js"],
        text.as_str().as_bytes(),
    )?;
    verify_that!(output.status.code(), some(eq(0)))
}

#[gtest]
fn names_report_the_case_and_a_rename() -> Result<()> {
    let dir = folder("names", NAMES)?;
    fs::create_dir_all(dir.join("src/types")).or_fail()?;
    fs::create_dir_all(dir.join("My_Docs")).or_fail()?;
    fs::create_dir_all(dir.join(".My_Tools")).or_fail()?;
    for file in [
        ".My_Tools/home.md",
        ".userCard.md",
        "Makefile",
        "user-card.md",
        "userCard.md",
        "My_Docs/home.md",
        "src/old.js",
        "src/types/Disposable.cs",
        "src/types/IHome.cs",
    ] {
        fs::write(dir.join(file), "word\n").or_fail()?;
    }
    verify_that!(
        named(&dir)?.lines().map(Str::from).collect::<Vec<_>>(),
        elements_are![
            eq("./My_Docs:1:1: name is not kebab (rename to \"my-docs\")"),
            eq("./src/old.js:1:1: end \".js\" is not allowed here"),
            eq(
                "./src/types/Disposable.cs:1:1: name is not pascal_acronyms (rename to \"IDisposable.cs\")"
            ),
            eq("./userCard.md:1:1: name is not kebab (rename to \"user-card.md\")"),
        ]
    )
}

#[gtest]
fn name_and_text_hits_share_one_file() -> Result<()> {
    let dir = folder("names_merge", NAMES)?;
    fs::write(dir.join("userCard.md"), "unknown\n").or_fail()?;
    verify_that!(
        named(&dir)?.lines().map(Str::from).collect::<Vec<_>>(),
        elements_are![
            eq("./userCard.md:1:1: name is not kebab (rename to \"user-card.md\")"),
            eq("./userCard.md:1:1: unknown word \"unknown\" (text)"),
        ]
    )
}

#[gtest]
fn names_stay_off_without_include() -> Result<()> {
    let dir = folder("names_off", CONFIG)?;
    fs::write(dir.join("userCard.md"), "word\n").or_fail()?;
    verify_that!(named(&dir)?, eq(""))
}

#[gtest]
fn names_that_are_not_utf8_get_a_hit() -> Result<()> {
    let dir = folder("names_bytes", NAMES)?;
    fs::write(dir.join(OsStr::from_bytes(b"bad\xff.md")), "word\n").or_fail()?;
    verify_that!(
        named(&dir)?.lines().map(Str::from).collect::<Vec<_>>(),
        elements_are![ends_with(": name is not UTF-8")]
    )
}

#[gtest]
fn swap_lists_merges_keeps_and_targets() -> Result<()> {
    let dir = folder("swap", SWAP)?;
    fs::write(
        dir.join("a.md"),
        "Class class class category. Then Linux header headers heading heading in one area of the region, a region.\n",
    )
    .or_fail()?;
    let words = swap(&dir, &["-f", "words", "--max-count", "1"])?;
    verify_that!(words.status.code(), some(eq(0)))?;
    verify_that!(
        Str::from_utf8(words.stdout).or_fail()?.as_ref(),
        eq(concat!(
            "merge: class(3) category(1) -> keep class, cut 1, 1 uses to rewrite\n",
            "merge: heading(2) header(1) headers(1) -> keep heading, cut 2, 2 uses to rewrite\n",
            "1 area common -> region (broader, sense 1/6, 2 uses)\n",
            "1 linux name -> keep (a name)\n",
            "summary: 8 words, 2 merges (cut 3), 1 keep, 1 with a target, best case 4\n",
        ))
    )?;
    let word = swap(&dir, &["-f", "unix", "--word", "header"])?;
    verify_that!(
        Str::from_utf8(word.stdout).or_fail()?.as_ref(),
        eq("swap:header:1:common:heading:same:1:7:2\nsummary:8:0:0:0:1:7\n")
    )?;
    let unix = swap(&dir, &["-f", "unix", "--max-count", "1"])?;
    verify_that!(
        Str::from_utf8(unix.stdout).or_fail()?.as_ref(),
        eq(concat!(
            "merge:same:class:3:category:1\n",
            "merge:same:heading:2:header:1:headers:1\n",
            "swap:area:1:common:region:broader:1:6:2\n",
            "keep:linux:1:name:a name\n",
            "summary:8:2:3:1:1:4\n",
        ))
    )
}

#[gtest]
fn a_bare_name_that_is_also_an_extension_uses_the_shebang() -> Result<()> {
    let dir = folder(
        "bare-name",
        "[text]\ncheck = [\"**\"]\n[words]\ncommon = [\"bin\", \"sh\"]\n",
    )?;
    fs::write(dir.join("install"), "#!/bin/sh\n# unknown\necho unknown\n").or_fail()?;
    verify_that!(
        named(&dir)?.lines().map(Str::from).collect::<Vec<_>>(),
        elements_are![eq("./install:2:3: unknown word \"unknown\" (text)")]
    )
}

#[gtest]
fn a_path_reports_every_unknown_word_as_path() -> Result<()> {
    let dir = folder("path-words", NAMES)?;
    fs::write(dir.join("parser-report.md"), "word\n").or_fail()?;
    verify_that!(
        named(&dir)?.lines().map(Str::from).collect::<Vec<_>>(),
        elements_are![
            eq("./parser-report.md:1:1: unknown word \"parser\" (path)"),
            eq("./parser-report.md:1:1: unknown word \"report\" (path)"),
        ]
    )?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["-f", "words"])
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq("1 parser path ./parser-report.md:1\n1 report path ./parser-report.md:1\n")
    )
}

#[gtest]
fn strip_skips_a_symlink_to_a_file() -> Result<()> {
    let dir = folder("strip-link", COMMENTS)?;
    fs::write(dir.join("a.rs"), "// gone\nfn main() {}\n").or_fail()?;
    symlink(dir.join("a.rs"), dir.join("b.rs")).or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["strip", "--dry-run", "-f", "unix"])
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq("./a.rs:1:1: normal comment to strip (line, on its own line)\n")
    )
}

#[gtest]
fn a_named_symlink_to_a_file_is_checked() -> Result<()> {
    let dir = folder("named-link", CONFIG)?;
    fs::write(dir.join("a.md"), "unknown\n").or_fail()?;
    symlink(dir.join("a.md"), dir.join("b.md")).or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["-f", "unix", "b.md"])
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq("b.md:1:1: unknown word \"unknown\" (text)\n")
    )
}

#[gtest]
fn strip_keeps_a_utf16_file_and_exits_one() -> Result<()> {
    let dir = folder("strip-utf16", COMMENTS)?;
    let encoded = dir.join("a.rs");
    let utf16: Vec<u8> = "\u{feff}// kept\n"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    fs::write(&encoded, &utf16).or_fail()?;
    for dry_run in [true, false] {
        let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
            .arg("strip")
            .args(dry_run.then_some("--dry-run"))
            .current_dir(&dir)
            .output()
            .or_fail()?;
        verify_that!(output.status.code(), some(eq(1)))?;
        verify_that!(
            Str::from_utf8(output.stderr).or_fail()?.as_ref(),
            contains_substring("a.rs is UTF-16")
        )?;
    }
    verify_that!(fs::read(&encoded).or_fail()?, eq(&utf16))
}

#[gtest]
fn prune_uses_lists_uses_outside_the_checked_parts_as_text() -> Result<()> {
    let dir = folder(
        "prune-uses-code",
        "[name]\ncheck = [\"**/*.rs\"]\n[words]\ncommon = [\"block\", \"main\"]\n",
    )?;
    fs::write(dir.join("a.rs"), "// block\nfn main() {}\n").or_fail()?;
    let output = prune(
        &dir,
        &["--dry-run", "--uses", "-f", "unix", "--max-count", "1"],
    )?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        contains_substring("a.rs:1:4: use of \"block\" (text)\n")
            .and(contains_substring("a.rs:2:4: use of \"main\" (name)\n"))
    )
}

#[gtest]
fn a_closed_stdout_keeps_the_hits_exit_code() -> Result<()> {
    let dir = folder("closed-stdout", CONFIG)?;
    let mut text = StrBuf::new();
    for _line in 0..300 {
        text.push_str("unknown\n");
    }
    for index in 0..40 {
        let mut name = StrBuf::new();
        write!(name, "{index}.md").or_fail()?;
        fs::write(dir.join(name.as_str()), text.as_str()).or_fail()?;
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["-f", "unix"])
        .current_dir(&dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .or_fail()?;
    drop(child.stdout.take());
    let output = child.wait_with_output().or_fail()?;
    verify_that!(output.status.code(), some(eq(1)))?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        not(contains_substring("cannot write"))
    )
}

#[gtest]
fn prune_dry_run_lists_only_the_words_to_prune() -> Result<()> {
    let dir = folder("prune-dry-list", RARE)?;
    fs::write(dir.join("a.md"), "used\n").or_fail()?;
    let stdout = Str::from_utf8(prune(&dir, &["--dry-run"])?.stdout).or_fail()?;
    verify_that!(stdout.as_ref(), contains_substring("rare"))?;
    verify_that!(stdout.as_ref(), contains_substring("unused"))?;
    verify_that!(stdout.as_ref(), not(contains_substring(" used")))
}

#[gtest]
fn prune_names_one_word_as_word() -> Result<()> {
    let dir = folder("prune-one", RARE)?;
    fs::write(dir.join("a.md"), "used\n").or_fail()?;
    let dry = prune(&dir, &["--dry-run", "--word", "unused"])?;
    verify_that!(
        Str::from_utf8(dry.stderr).or_fail()?.as_ref(),
        contains_substring("1 word to prune")
    )?;
    let output = prune(&dir, &["--word", "unused"])?;
    verify_that!(
        Str::from_utf8(output.stderr).or_fail()?.as_ref(),
        contains_substring("pruned 1 word from")
    )
}

#[gtest]
fn the_same_path_named_twice_hits_once() -> Result<()> {
    let dir = empty("twice")?;
    verify_that!(init(&dir)?.status.code(), some(eq(0)))?;
    fs::write(dir.join("a.md"), "Unknown.\n").or_fail()?;
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(["-f", "unix", "a.md", "./a.md", "."])
        .current_dir(&dir)
        .output()
        .or_fail()?;
    verify_that!(
        Str::from_utf8(output.stdout).or_fail()?.as_ref(),
        eq("./a.md:1:1: unknown word \"unknown\" (text)\n")
    )
}

#[gtest]
fn symbols_are_checked_only_in_the_files_symbols_check_picks() -> Result<()> {
    let dir = folder(
        "symbols-check",
        "[words]\ncommon = [\"keep\"]\n[symbols]\ncheck = [\"docs/**\"]\n",
    )?;
    fs::create_dir_all(dir.join("docs")).or_fail()?;
    fs::write(dir.join("docs/a.md"), "keep \u{2603}\n").or_fail()?;
    fs::write(dir.join("b.md"), "keep \u{2603}\n").or_fail()?;
    verify_that!(
        named(&dir)?.as_ref(),
        eq("./docs/a.md:1:6: symbol '\u{2603}' not allowed\n")
    )
}

#[gtest]
fn only_files_in_grade_size_check_have_a_size_limit() -> Result<()> {
    let dir = folder(
        "size-check",
        "[words]\ncommon = [\"keep\"]\n[grade]\nmax_file_bytes = 10\nsize_check = [\"**\", \"!big.md\"]\n",
    )?;
    fs::write(dir.join("a.md"), "keep keep keep\n").or_fail()?;
    fs::write(dir.join("big.md"), "keep keep keep\n").or_fail()?;
    verify_that!(
        named(&dir)?.as_ref(),
        eq("./a.md:1:1: too big (14/10 bytes)\n")
    )
}

#[gtest]
fn a_word_inside_a_words_skip_match_is_not_checked() -> Result<()> {
    let dir = folder(
        "words-skip",
        "[words]\ncommon = [\"keep\"]\nskip = ['<[a-z]+>']\n",
    )?;
    fs::write(dir.join("a.md"), "keep <word> keep\n").or_fail()?;
    verify_that!(named(&dir)?.as_ref(), eq(""))?;
    fs::write(dir.join("a.md"), "keep word keep\n").or_fail()?;
    verify_that!(
        named(&dir)?.as_ref(),
        eq("./a.md:1:6: unknown word \"word\" (text)\n")
    )
}
