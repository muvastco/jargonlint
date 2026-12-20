use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use googletest::prelude::*;
use jargonlint::Str;

const BARE: &str = "[words]\ncommon = [\"add\", \"the\", \"thing\"]\n";
const FIXED: &str = "[git.commit]\nlog = [\"mkdir\", \"leak\"]\n";
const FIXED_BRANCH: &str = "[git.branch]\ncurrent = [\"mkdir\", \"leak\"]\n";
const RULES: &str = "[words]\ncommon = [\"add\", \"the\", \"thing\", \"body\", \"is\", \"plain\"]\n[git.commit]\ntypes = [\"feat\", \"fix\"]\nscopes = [\"api\"]\nrequire_scope = true\nmax_subject_chars = 40\n[git.branch]\ncases = [\"kebab\"]\nprefixes = [\"feat\", \"fix\"]\nskip = [\"main\"]\n";
const SUFFIX: &str = "[words]\ncommon = [\"add\", \"the\", \"thing\"]\n[git.commit]\ntypes = [\"feat\"]\nmax_subject_chars = 40\nsuffix = ' \\(#[0-9]+\\)'\n";

fn fixture(name: &str) -> Result<Str> {
    Str::from_utf8(fs::read(Path::new("tests/fixtures/git").join(name)).or_fail()?).or_fail()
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

fn git(dir: &Path, args: &[&str]) -> Result<Str> {
    let output = Command::new("git")
        .args(["-c", "user.name=A", "-c", "user.email=a@example.org"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env_remove("GIT_CONFIG_COUNT")
        .args(args)
        .current_dir(dir)
        .output()
        .or_fail()?;
    verify_that!(output.status.success(), eq(true))?;
    Str::from_utf8(output.stdout).or_fail()
}

fn message(dir: &Path, text: &str) -> Result<(Option<i32>, Str)> {
    let (code, out, _err) = run(dir, &["commit", "--stdin", "-f", "unix"], text)?;
    Ok((code, out))
}

fn repo(case: &str, config: &str) -> Result<PathBuf> {
    let dir = folder(case, config)?;
    step(&dir, &["init", "-q", "-b", "main"])?;
    step(
        &dir,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "feat(api): add the thing",
        ],
    )?;
    Ok(dir)
}

fn run(dir: &Path, args: &[&str], stdin: &str) -> Result<(Option<i32>, Str, Str)> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .or_fail()?;
    child
        .stdin
        .take()
        .or_fail()?
        .write_all(stdin.as_bytes())
        .or_fail()?;
    let output = child.wait_with_output().or_fail()?;
    Ok((
        output.status.code(),
        Str::from_utf8(output.stdout).or_fail()?,
        Str::from_utf8(output.stderr).or_fail()?,
    ))
}

fn step(dir: &Path, args: &[&str]) -> Result<()> {
    git(dir, args).map(|_out| ())
}

#[gtest]
fn a_plain_message_in_the_form_is_clean() -> Result<()> {
    let dir = folder("git_clean", RULES)?;
    let text = "feat(api)!: add the thing\n\nThe body is plain.\n";
    verify_that!(message(&dir, text)?, eq(&(Some(0_i32), Str::from(""))))?;
    fs::write(dir.join("message"), text).or_fail()?;
    let (code, out, _err) = run(&dir, &["commit", "--file", "message"], "")?;
    verify_that!((code, out.as_ref()), eq((Some(0_i32), "")))
}

#[gtest]
fn each_form_check_has_its_hit() -> Result<()> {
    let dir = folder("git_form", RULES)?;
    let cases = [
        (
            "feat(api): add the zork\n",
            "<text>:1:20: unknown word \"zork\" (text)\n",
        ),
        (
            "zork(api): add the thing\n",
            "<text>:1:1: type \"zork\" is not on git.commit.types: use feat, fix\n",
        ),
        (
            "feat(zork): add the thing\n",
            "<text>:1:1: scope \"zork\" is not on git.commit.scopes: use api\n",
        ),
        (
            "feat: add the thing\n",
            "<text>:1:1: subject has no scope: use \"type(scope): text\"\n",
        ),
        (
            "feat(API): add the thing\n",
            "<text>:1:1: scope \"API\": use lowercase letters, digits and \"-\" (^[a-z0-9]+(-[a-z0-9]+)*$)\n",
        ),
        (
            "feat(api): add the thing.\n",
            "<text>:1:1: text after the type: use a lowercase letter first and no \".\" last (^[a-z].*[^.]$)\n",
        ),
        (
            "add the thing\n",
            "<text>:1:1: subject is not \"type(scope): text\"\n",
        ),
        (
            "feat(api): add the thing the thing the thing\n",
            "<text>:1:1: subject too long (44/40 chars)\n",
        ),
        (
            "feat(api): add the thing\nbody\n",
            "<text>:2:1: no empty line below the subject\n",
        ),
    ];
    for (text, hit) in cases {
        verify_that!(message(&dir, text)?, eq(&(Some(1_i32), Str::from(hit))))?;
    }
    Ok(())
}

#[gtest]
fn git_lines_have_no_hits() -> Result<()> {
    let dir = folder("git_template", RULES)?;
    let (code, out, _err) = run(
        &dir,
        &[
            "commit",
            "--file",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/git/template"),
        ],
        "",
    )?;
    verify_that!((code, out), eq(&(Some(0_i32), Str::from(""))))?;
    let kept = "feat(api): add the thing\n\n#7 zork\n";
    verify_that!(
        message(&dir, kept)?,
        eq(&(
            Some(1_i32),
            Str::from("<text>:3:4: unknown word \"zork\" (text)\n")
        ))
    )?;
    for subject in ["fixup! zork zork.\n", "amend! zork\n", "Revert \"zork\"\n"] {
        verify_that!(message(&dir, subject)?, eq(&(Some(0_i32), Str::from(""))))?;
    }
    Ok(())
}

#[gtest]
fn the_subject_and_the_body_are_graded() -> Result<()> {
    let dir = folder("git_grade", "[git.commit]\nmax_subject_chars = 200\n")?;
    let text = fixture("hard")?;
    let (code, out) = message(&dir, &text)?;
    let grades: Vec<&str> = out
        .lines()
        .filter(|line| line.contains(": grade "))
        .collect();
    verify_that!(code, eq(Some(1_i32)))?;
    verify_that!(
        grades,
        elements_are![starts_with("<text>:1:"), starts_with("<text>:3:1: grade ")]
    )
}

#[gtest]
fn no_types_means_no_form_check() -> Result<()> {
    let dir = folder("git_bare", BARE)?;
    verify_that!(
        message(&dir, "Add the thing.\n")?,
        eq(&(Some(0_i32), Str::from("")))
    )
}

#[gtest]
fn a_suffix_is_not_counted() -> Result<()> {
    let dir = folder("git_suffix", SUFFIX)?;
    let kept = "feat(api): add the thing the thing (#12) (#345)\n";
    verify_that!(message(&dir, kept)?, eq(&(Some(0_i32), Str::from(""))))?;
    verify_that!(
        message(&dir, "feat(api): add the thing the thing the thing (#1)\n")?,
        eq(&(
            Some(1_i32),
            Str::from("<text>:1:1: subject too long (44/40 chars)\n")
        ))
    )?;
    let empty = folder(
        "git_suffix_empty",
        "[words]\ncommon = [\"add\", \"the\", \"thing\"]\n[git.commit]\nsuffix = ' *'\n",
    )?;
    verify_that!(
        message(&empty, "feat(api): add the thing\n")?,
        eq(&(Some(0_i32), Str::from("")))
    )
}

#[gtest]
fn a_range_lints_each_commit_but_no_merge() -> Result<()> {
    let dir = repo("git_range", RULES)?;
    step(&dir, &["checkout", "-q", "-b", "fix/thing"])?;
    step(
        &dir,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "feat(api): add the zork",
        ],
    )?;
    let sha = git(&dir, &["rev-parse", "--short", "HEAD"])?;
    step(&dir, &["checkout", "-q", "main"])?;
    step(
        &dir,
        &["merge", "-q", "--no-ff", "fix/thing", "-m", "zork zork"],
    )?;
    let (code, out, _err) = run(&dir, &["commit", "main~1..main", "-f", "unix"], "")?;
    let mut hit = Str::from(sha.trim()).0;
    hit.push_str(":1:20: unknown word \"zork\" (text)\n");
    verify_that!((code, out.as_ref()), eq((Some(1_i32), hit.as_str())))?;
    let (bad, _none, err) = run(&dir, &["commit", "nope..main"], "")?;
    verify_that!(bad, eq(Some(2_i32)))?;
    verify_that!(err.as_ref(), starts_with("jargonlint: git failed: "))?;
    let (flag, _text, _fault) = run(&dir, &["commit", "--", "--output=leak"], "")?;
    verify_that!(flag, eq(Some(2_i32)))?;
    verify_that!(dir.join("leak").exists(), eq(false))
}

#[gtest]
fn a_config_file_cannot_set_the_git_command() -> Result<()> {
    for (case, config, args) in [
        ("git_fixed", FIXED, ["commit", "main"]),
        ("git_fixed_branch", FIXED_BRANCH, ["branch", "fix"]),
    ] {
        let dir = repo(case, config)?;
        let (code, _out, err) = run(&dir, &args, "")?;
        verify_that!(code, eq(Some(2_i32)))?;
        verify_that!(
            err.as_ref(),
            contains_substring("cannot set git.commit.log or git.branch.current")
        )?;
        verify_that!(dir.join("leak").exists(), eq(false))?;
    }
    Ok(())
}

#[gtest]
fn each_branch_check_has_its_hit() -> Result<()> {
    let dir = repo("git_branch", RULES)?;
    let cases = [
        ("feat/add-thing", Some(0_i32), ""),
        ("main", Some(0_i32), ""),
        (
            "feat/add-zork",
            Some(1_i32),
            "feat/add-zork:1:1: unknown word \"zork\" (name)\n",
        ),
        (
            "feat/Add_thing",
            Some(1_i32),
            "feat/Add_thing:1:1: name is not kebab (rename to \"feat/add-thing\")\n",
        ),
        (
            "add-thing",
            Some(1_i32),
            "add-thing:1:1: name has no prefix from git.branch.prefixes: use feat, fix\n",
        ),
    ];
    for (name, code, hits) in cases {
        let (found, out, _err) = run(&dir, &["branch", name, "-f", "unix"], "")?;
        verify_that!((found, out.as_ref()), eq((code, hits)))?;
    }
    let (clean, _text, _fault) = run(&dir, &["branch"], "")?;
    verify_that!(clean, eq(Some(0_i32)))?;
    step(&dir, &["checkout", "-q", "-b", "fix/zork"])?;
    let (code, out, _err) = run(&dir, &["branch", "-f", "unix"], "")?;
    let hit = "fix/zork:1:1: unknown word \"zork\" (name)\n";
    verify_that!((code, out.as_ref()), eq((Some(1_i32), hit)))?;
    step(&dir, &["checkout", "-q", "main~0"])?;
    let (none, _empty, err) = run(&dir, &["branch"], "")?;
    verify_that!(none, eq(Some(2_i32)))?;
    verify_that!(err.as_ref(), contains_substring("HEAD is on no branch"))
}
