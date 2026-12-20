use core::fmt::Write as _;

use googletest::prelude::*;
use jargonlint::{
    AppError, Casing, Config, Deserialization, FilePath, FileRepo, NameRule, Naming, PathConfig,
    Pattern, PosLookup, PosRepo, ProblemText, RunFault, SettingsRepo, Source, Str, StrBuf,
};
use toml::{Table, Value};

const KNOWN: [&str; 17] = [
    "app",
    "closeable",
    "com",
    "comparable",
    "http",
    "init",
    "iterable",
    "num",
    "parsable",
    "parseable",
    "readme",
    "runnable",
    "src",
    "uncomment",
    "unreadable",
    "utils",
    "zz",
];

const WORDS: &str = "[path]\ncheck = [\"**\"]\nportable = []\n";

fn checked(text: &str, names: &[&str], folder: bool) -> Result<Vec<Str>> {
    let config = layered(text).or_fail()?;
    let mut naming =
        Naming::new(&config, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    if folder {
        let mut found = Vec::with_capacity(usize::MIN);
        for preset in &config.path.presets {
            let set = config.path.preset.get(preset).or_fail()?;
            let mut ends: Vec<&Str> = set
                .paths
                .iter()
                .map(|(_path, scope)| scope)
                .chain([&set.scope])
                .flat_map(|scope| scope.ends.keys())
                .collect();
            ends.sort();
            for end in ends {
                for name in names {
                    let mut file = StrBuf::new();
                    write!(file, "{name}/kept.{end}").or_fail()?;
                    found.push((FilePath::from(file.take().as_ref()), false));
                }
            }
        }
        naming.hold(&found);
    }
    let mut out = Vec::with_capacity(usize::MIN);
    for name in names {
        let mut line = StrBuf::new();
        if let Some(problem) = naming.check(&FilePath::from(*name), folder).first() {
            write!(line, "{}", ProblemText(problem)).or_fail()?;
        }
        out.push(line.take());
    }
    Ok(out)
}

fn core(case: &str, prefix: &[&str], suffix: &[&str], stem: &str) -> Result<Option<Vec<Str>>> {
    let names = path()?;
    let rule = NameRule {
        case: Str::from(case),
        each: Vec::with_capacity(usize::MIN),
        first: Vec::with_capacity(usize::MIN),
        last: Vec::with_capacity(usize::MIN),
        prefix: prefix.iter().map(|word| Str::from(*word)).collect(),
        suffix: suffix.iter().map(|word| Str::from(*word)).collect(),
    };
    Ok(Casing::matched(&names, &rule, stem)
        .map(|pieces| pieces.into_iter().map(Str::from).collect()))
}

fn failure(text: &str) -> Result<Option<Str>> {
    let Err(error) = layered(text) else {
        return Ok(None);
    };
    let mut out = StrBuf::new();
    write!(out, "{}", RunFault(error)).or_fail()?;
    Ok(Some(out.take()))
}

fn inner<'name>(sigils: &[Pattern], name: &'name str) -> Option<&'name str> {
    let (start, end) = Casing::unwrap(sigils, name)?;
    name.get(start..end)
}

fn kept(text: &str, files: &[&str], folders: &[&str]) -> Result<Vec<Str>> {
    let config = layered(text).or_fail()?;
    let mut naming =
        Naming::new(&config, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    let found: Vec<(FilePath, bool)> = files
        .iter()
        .map(|file| (FilePath::from(*file), false))
        .collect();
    naming.hold(&found);
    let mut got = Vec::with_capacity(usize::MIN);
    for folder in folders {
        let mut line = StrBuf::new();
        if let Some(problem) = naming.check(&FilePath::from(*folder), true).first() {
            write!(line, "{}", ProblemText(problem)).or_fail()?;
        }
        got.push(line.take());
    }
    Ok(got)
}

fn layered(text: &str) -> AppError<Config> {
    let (mut config, _) = Deserialization::layered(
        SettingsRepo::defaults(),
        &SettingsRepo::builtin()?.files,
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(text),
        },
    )?;
    Casing::check_names(&config.path)?;
    config.words.common.extend(
        PosLookup(PosRepo::parts_of_speech())
            .entries()
            .map(|(word, _letters)| Str::from(word)),
    );
    config.words.common.extend(KNOWN.map(Str::from));
    Ok(config)
}

fn misfit(word: &str, kind: &str) -> Str {
    let mut line = StrBuf::new();
    line.push_str("word \"");
    line.push_str(word);
    line.push_str("\" can be ");
    line.push_str(kind);
    line.push_str(", which is not allowed here");
    line.take()
}

fn path() -> Result<PathConfig> {
    Ok(SettingsRepo::config().or_fail()?.path)
}

fn portable(names: &[&str]) -> Result<Vec<Str>> {
    let config = layered("[path]\ncheck = [\"**\"]\n").or_fail()?;
    let naming = Naming::new(&config, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    let found: Vec<(FilePath, bool)> = names
        .iter()
        .map(|name| (FilePath::from(*name), false))
        .collect();
    let mut out = Vec::with_capacity(usize::MIN);
    for (path, folder) in &found {
        let mut line = StrBuf::new();
        if let Some(problem) = naming.check(path, *folder).first() {
            write!(line, "{}", ProblemText(problem)).or_fail()?;
        }
        out.push(line.take());
    }
    let keys = found
        .iter()
        .map(|(path, _folder)| naming.key(path))
        .collect();
    for (index, problem) in Naming::clashes(keys) {
        let mut line = StrBuf::new();
        write!(line, "{index}: {}", ProblemText(&problem)).or_fail()?;
        out.push(line.take());
    }
    Ok(out)
}

fn preset(name: &str) -> Str {
    let mut text = StrBuf::new();
    text.push_str(WORDS);
    text.push_str("presets = [\"");
    text.push_str(name);
    text.push_str("\"]\n");
    text.take()
}

fn render(case: &str, words: &[&str]) -> Result<Option<Str>> {
    let names = path()?;
    let case = names.cases.get(case).or_fail()?;
    Ok(Casing::render(&names, case, words))
}

fn split(case: &str, name: &str) -> Result<Option<Vec<Str>>> {
    let names = path()?;
    let case = names.cases.get(case).or_fail()?;
    Ok(Casing::split(&names, case, name).map(|pieces| pieces.into_iter().map(Str::from).collect()))
}

fn words(rules: &str) -> Str {
    let mut text = StrBuf::new();
    text.push_str(WORDS);
    text.push_str(rules);
    text.push('\n');
    text.take()
}

#[gtest]
fn kebab_passes_words_numbers_and_versions() -> Result<()> {
    verify_that!(
        split("kebab", "user-card")?,
        some(elements_are![eq("user"), eq("card")])
    )?;
    verify_that!(split("kebab", "2fa-setup")?, some(len(eq(2))))?;
    verify_that!(split("kebab", "jquery-3.7.1")?, some(len(eq(2))))?;
    verify_that!(split("kebab", "0001-use-x")?, some(len(eq(3))))?;
    verify_that!(split("kebab", "cafe\u{301}-menu")?, some(len(eq(2))))?;
    verify_that!(split("kebab", "\u{7528}\u{6237}-card")?, some(len(eq(2))))
}

#[gtest]
fn kebab_fails_other_shapes() -> Result<()> {
    for name in [
        "userCard",
        "user_card",
        "-user",
        "user-",
        "a--b",
        "User-card",
        "",
    ] {
        verify_that!(split("kebab", name)?, none())?;
    }
    Ok(())
}

#[gtest]
fn acronyms_split_before_the_last_capital() -> Result<()> {
    verify_that!(
        split("pascal_acronyms", "HTTPServer")?,
        some(elements_are![eq("HTTP"), eq("Server")])
    )?;
    verify_that!(
        split("pascal_acronyms", "IDisposable")?,
        some(elements_are![eq("I"), eq("Disposable")])
    )?;
    verify_that!(
        split("pascal_acronyms", "IPAddress")?,
        some(elements_are![eq("IP"), eq("Address")])
    )?;
    verify_that!(
        split("pascal_acronyms", "Index")?,
        some(elements_are![eq("Index")])
    )?;
    verify_that!(split("camel", "HTTPServer")?, none())
}

#[gtest]
fn digits_stay_on_the_word_before() -> Result<()> {
    verify_that!(
        split("camel", "base64Encoder")?,
        some(elements_are![eq("base64"), eq("Encoder")])
    )?;
    verify_that!(
        split("pascal_acronyms", "HTTP2Server")?,
        some(elements_are![eq("HTTP2"), eq("Server")])
    )
}

#[gtest]
fn flat_takes_one_word() -> Result<()> {
    verify_that!(split("flat", "usercard")?, some(len(eq(1))))?;
    verify_that!(split("flat", "user_card")?, none())?;
    verify_that!(split("flat", "userCard")?, none())
}

#[gtest]
fn bcp47_is_a_pattern_case() -> Result<()> {
    for name in ["en", "en-US", "zh-Hant-TW", "pt_BR", "es-419"] {
        verify_that!(split("bcp47", name)?, some(len(eq(1))))?;
    }
    for name in ["english", "EN-us", "en-"] {
        verify_that!(split("bcp47", name)?, none())?;
    }
    verify_that!(render("bcp47", &["en"])?, none())
}

#[gtest]
fn render_uses_each_case() -> Result<()> {
    let words = ["user", "card"];
    for (case, want) in [
        ("camel", "userCard"),
        ("kebab", "user-card"),
        ("pascal_acronyms", "UserCard"),
        ("screaming_snake", "USER_CARD"),
        ("snake", "user_card"),
        ("train", "User-Card"),
    ] {
        verify_that!(render(case, &words)?, some(eq(want)))?;
    }
    verify_that!(render("pascal_acronyms", &["\u{df}a"])?, some(eq("Ssa")))?;
    verify_that!(render("kebab", &["v2", "3.1"])?, some(eq("v2-3.1")))
}

#[gtest]
fn words_split_any_name() -> Result<()> {
    let names = path()?;
    verify_that!(
        Casing::words(&names, "fooBar_baz-HTTPServer.v2"),
        elements_are![
            eq("foo"),
            eq("bar"),
            eq("baz"),
            eq("http"),
            eq("server"),
            eq("v2")
        ]
    )
}

#[gtest]
fn a_case_that_cannot_split_fails_at_load() -> Result<()> {
    verify_that!(
        failure("[path.cases.glued]\nfirst = [\"lower\"]\nrest = [\"lower\"]\n")?,
        some(eq(
            "case glued does not split back into the words the case renders"
        ))
    )
}

#[gtest]
fn unknown_names_fail_at_load() -> Result<()> {
    verify_that!(
        failure("[path.cases.odd]\nfirst = [\"nope\"]\nrest = [\"lower\"]\nseparator = \"-\"\n")?,
        some(eq("case odd uses style nope, which is not in path.styles"))
    )?;
    verify_that!(
        failure("[path]\npresets = [\"nope\"]\n")?,
        some(eq("no preset in path.preset is named nope"))
    )?;
    verify_that!(
        failure("[path.in.src]\nfiles = [\"snake\", { case = \"nope\" }]\n")?,
        some(eq("no case in path.cases is named nope"))
    )?;
    verify_that!(failure("[path]\nfiles = \"kebab\"\n")?, none())
}

#[gtest]
fn i_prefix_must_be_its_own_word() -> Result<()> {
    let interface = ["i"];
    verify_that!(
        core("pascal_acronyms", &interface, &[], "IDisposable")?,
        some(elements_are![eq("Disposable")])
    )?;
    verify_that!(
        core("pascal_acronyms", &interface, &[], "IPAddress")?,
        none()
    )?;
    verify_that!(core("pascal_acronyms", &interface, &[], "Index")?, none())?;
    verify_that!(core("pascal_acronyms", &interface, &[], "I")?, none())
}

#[gtest]
fn affixes_work_in_any_case() -> Result<()> {
    let controller = ["controller"];
    verify_that!(
        core("snake", &[], &controller, "users_controller")?,
        some(elements_are![eq("users")])
    )?;
    verify_that!(
        core("pascal_acronyms", &[], &controller, "UsersController")?,
        some(elements_are![eq("Users")])
    )?;
    verify_that!(core("snake", &[], &controller, "users")?, none())?;
    verify_that!(
        core("snake", &["test"], &["test"], "test_a_test")?,
        some(elements_are![eq("a")])
    )?;
    verify_that!(
        core(
            "snake",
            &[],
            &["windows_amd64", "linux"],
            "poll_windows_amd64"
        )?,
        some(elements_are![eq("poll")])
    )
}

#[gtest]
fn a_pattern_case_takes_no_affix() -> Result<()> {
    verify_that!(
        failure("[path]\nfiles = { case = \"bcp47\", prefix = [\"x\"] }\n")?,
        some(eq(
            "case bcp47 is a pattern case, so its rules cannot have a prefix or suffix"
        ))
    )
}

#[gtest]
fn sigils_unwrap_the_name_inside() -> Result<()> {
    let config = layered(
        "[path]\nsigils = ['\\[\\.\\.\\.(.+)\\]', '\\+(.+)', '__(.+)__', '_(.+)', '\\(.+\\)']\n",
    )
    .or_fail()?;
    let sigils = &config.path.set.scope.sigils;
    verify_that!(inner(sigils, "[...slug]"), some(eq("slug")))?;
    verify_that!(inner(sigils, "+page"), some(eq("page")))?;
    verify_that!(inner(sigils, "__init__"), some(eq("init")))?;
    verify_that!(inner(sigils, "_form"), some(eq("form")))?;
    verify_that!(inner(sigils, "(marketing)"), none())?;
    verify_that!(inner(sigils, "home"), some(eq("home")))
}

#[gtest]
fn a_files_rule_checks_up_to_the_last_dot() -> Result<()> {
    let mut text = StrBuf::new();
    writeln!(text, "{WORDS}files = \"kebab\"").or_fail()?;
    verify_that!(
        checked(
            text.as_str(),
            &["zz-app.c", "zz.App_Init.c", "zz-1.2_App.c"],
            false
        )?,
        elements_are![
            eq(""),
            eq("name is not kebab (rename to \"zz-app-init.c\")"),
            eq("name is not kebab (rename to \"zz-1-2-app.c\")"),
        ]
    )?;
    verify_that!(
        checked(text.as_str(), &["zz.test.js"], false)?,
        elements_are![eq("name is not kebab (rename to \"zz-test.js\")")]
    )?;
    writeln!(text, "ends = {{ \"test.js\" = \"kebab\" }}").or_fail()?;
    verify_that!(
        checked(text.as_str(), &["zz.test.js"], false)?,
        elements_are![eq("")]
    )
}

#[gtest]
fn reserved_stems_fail_in_any_case_and_end() -> Result<()> {
    verify_that!(
        portable(&["aux.c", "Com1.tar.gz", "NUL", "auxiliary.c", "con-fig.md"])?,
        elements_are![
            eq("\"aux\" is a reserved name on Windows"),
            eq("\"Com1\" is a reserved name on Windows"),
            eq("\"NUL\" is a reserved name on Windows"),
            eq(""),
            eq(""),
        ]
    )
}

#[gtest]
fn unsafe_chars_fail() -> Result<()> {
    verify_that!(
        portable(&[
            "a<b.md",
            "trail.",
            "-flag.md",
            "zero\u{200b}width.md",
            "evil\u{202e}txt.exe",
            "tab\there.md",
        ])?,
        elements_are![
            eq("name has \"<\", which breaks on some systems"),
            eq("name has \".\", which breaks on some systems"),
            eq("name has \"-\", which breaks on some systems"),
            eq("name has \"\\u{200b}\", which breaks on some systems"),
            eq("name has \"\\u{202e}\", which breaks on some systems"),
            eq("name has \"\\t\", which breaks on some systems"),
        ]
    )
}

#[gtest]
fn long_names_and_paths_fail_once() -> Result<()> {
    let mut long = StrBuf::new();
    let mut folder = StrBuf::new();
    for _ in 0..200_usize {
        long.push('a');
        folder.push('b');
    }
    for _ in 0..56_usize {
        long.push('a');
    }
    let long = long.take();
    let folder = folder.take();
    let mut deep = StrBuf::new();
    write!(deep, "{folder}/{folder}.md").or_fail()?;
    let mut deeper = StrBuf::new();
    write!(deeper, "{folder}/{folder}/home.md").or_fail()?;
    verify_that!(
        portable(&[&long, &deep.take(), &deeper.take()])?,
        elements_are![
            eq("name is 256 bytes, over the limit of 255"),
            eq("path is 404 bytes, over the limit of 260"),
            eq(""),
        ]
    )
}

#[gtest]
fn nfd_names_get_their_nfc_form() -> Result<()> {
    verify_that!(
        portable(&["cafe\u{301}.md", "caf\u{e9}.md"])?,
        elements_are![
            eq("name is not in NFC form (rename to \"caf\u{e9}.md\")"),
            eq(""),
            eq("0: name clashes with \"caf\u{e9}.md\" on macOS or Windows"),
            eq("1: name clashes with \"cafe\u{301}.md\" on macOS or Windows"),
        ]
    )
}

#[gtest]
fn words_must_keep_to_one_script() -> Result<()> {
    verify_that!(
        portable(&[
            "p\u{430}ckage.json",
            "\u{6771}\u{4eac}\u{30bf}\u{30ef}\u{30fc}.md",
            "\u{c11c}\u{c6b8}.md",
            "\u{43c}\u{435}\u{43d}\u{44e}-menu.md",
        ])?,
        elements_are![
            eq("word \"p\u{430}ckage\" mixes scripts"),
            eq(""),
            eq(""),
            eq(""),
        ]
    )
}

#[gtest]
fn names_that_differ_only_in_case_clash() -> Result<()> {
    verify_that!(
        portable(&["Foo.md", "foo.md", "bar.md", "STRASSE.md", "stra\u{df}e.md"])?,
        elements_are![
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq("0: name clashes with \"foo.md\" on macOS or Windows"),
            eq("1: name clashes with \"Foo.md\" on macOS or Windows"),
            eq("3: name clashes with \"stra\u{df}e.md\" on macOS or Windows"),
            eq("4: name clashes with \"STRASSE.md\" on macOS or Windows"),
        ]
    )
}

#[gtest]
fn portable_checks_turn_off() -> Result<()> {
    let config = layered("[path]\ncheck = [\"**\"]\nportable = [\"clash\"]\n").or_fail()?;
    let naming = Naming::new(&config, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    verify_that!(naming.check(&FilePath::from("aux.c"), false), is_empty())?;
    verify_that!(
        failure("[path]\nportable = [\"nope\"]\n")?,
        some(eq("cannot parse jargonlint.toml"))
    )
}

#[gtest]
fn word_sets_name_able_words() -> Result<()> {
    let text = words(
        "ends = { java = [{ case = \"pascal\", last = [\"able\"] }] }\n[path.word_sets]\nable = [\"parsable\", \"parseable\", \"runnable\", \"comparable\", \"iterable\", \"closeable\"]",
    );
    verify_that!(
        checked(
            &text,
            &[
                "Parsable.java",
                "Parseable.java",
                "Runnable.java",
                "Comparable.java",
                "Iterable.java",
                "Closeable.java",
                "Table.java",
                "Cable.java",
            ],
            false
        )?,
        elements_are![
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq(misfit("table", "noun").as_ref()),
            eq(misfit("cable", "noun").as_ref()),
        ]
    )
}

#[gtest]
fn affix_words_have_no_kind() -> Result<()> {
    let text = words(
        "ends = { cs = [{ case = \"pascal\", prefix = [\"i\"], last = [\"able\"] }] }\n[path.word_sets]\nable = [\"disposable\"]",
    );
    verify_that!(
        checked(&text, &["IDisposable.cs", "IStable.cs", "ITable.cs"], false)?,
        elements_are![
            eq(""),
            eq(misfit("stable", "adjective").as_ref()),
            eq(misfit("table", "noun").as_ref())
        ]
    )
}

#[gtest]
fn code_words_from_cspell_count_as_plural() -> Result<()> {
    let text = words("folders = [{ case = \"kebab\", last = [\"noun\"] }]");
    verify_that!(
        checked(&text, &["enums", "structs", "lexes"], true)?,
        elements_are![
            eq(misfit("enums", "plural").as_ref()),
            eq(misfit("structs", "plural").as_ref()),
            eq(misfit("lexes", "plural").as_ref())
        ]
    )
}

#[gtest]
fn plural_folders_take_irregular_and_short_forms() -> Result<()> {
    let text = words("folders = [{ case = \"kebab\", last = [\"plural\", \"verb\"] }]");
    verify_that!(
        checked(
            &text,
            &[
                "users",
                "data",
                "children",
                "indices",
                "utils",
                "test-cases",
                "table"
            ],
            true
        )?,
        elements_are![
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq(""),
            eq(misfit("table", "noun").as_ref()),
        ]
    )
}

#[gtest]
fn number_and_prefix_words_are_skipped_for_position() -> Result<()> {
    let text = words("ends = { sql = [{ case = \"snake\", first = [\"verb\", \"noun\"] }] }");
    verify_that!(
        checked(
            &text,
            &[
                "0001_add_users.sql",
                "0002_uncomment_rows.sql",
                "0003_happy_rows.sql",
                "0004_unreadable_rows.sql"
            ],
            false
        )?,
        elements_are![
            eq(""),
            eq(""),
            eq(misfit("happy", "adjective").as_ref()),
            eq("")
        ]
    )
}

#[gtest]
fn every_kind_of_a_word_must_be_allowed() -> Result<()> {
    let text = words(
        "files = [{ case = \"kebab\", each = [\"noun\", \"verb\", \"adjective\"], last = [\"noun\", \"verb\"] }]",
    );
    verify_that!(
        checked(
            &text,
            &["table", "users", "quickly-run", "big-table", "table-big"],
            false
        )?,
        elements_are![
            eq(""),
            eq(misfit("users", "plural").as_ref()),
            eq(""),
            eq(""),
            eq(misfit("big", "adjective").as_ref()),
        ]
    )
}

#[gtest]
fn verb_forms_have_the_verb_kind() -> Result<()> {
    let text = words("files = [{ case = \"kebab\", last = [\"verb\"] }]");
    verify_that!(
        checked(
            &text,
            &["parse", "parsed", "parsing", "builder", "longer"],
            false
        )?,
        elements_are![
            eq(""),
            eq(""),
            eq(""),
            eq(misfit("builder", "noun").as_ref()),
            eq(misfit("longer", "adjective").as_ref()),
        ]
    )
}

#[gtest]
fn kinds_of_sets_word_kinds() -> Result<()> {
    let text = words("files = [{ case = \"kebab\", last = [\"verb\"] }]");
    verify_that!(
        checked(&text, &["parse-2", "error"], false)?,
        elements_are![eq(""), eq(misfit("error", "noun").as_ref())]
    )?;
    let mut fixed = StrBuf::new();
    fixed.push_str(&text);
    fixed.push_str("[path.kinds_of]\nerror = [\"verb\"]\n");
    verify_that!(
        checked(&fixed.take(), &["error"], false)?,
        elements_are![eq("")]
    )?;
    verify_that!(
        failure("[path.kinds_of]\nerror = [\"nouns\"]\n")?,
        some(eq(
            "no kind in path.kind_letters or path.word_sets is named nouns"
        ))
    )
}

#[gtest]
fn names_word_kinds_apply_to_every_rule() -> Result<()> {
    let text = words(
        "word_kinds = [\"noun\", \"verb\"]\nfiles = \"kebab\"\nfolders = [{ case = \"kebab\", last = [\"plural\"] }]",
    );
    verify_that!(
        checked(&text, &["table-name", "table-names", "num"], false)?,
        elements_are![eq(""), eq(misfit("names", "plural").as_ref()), eq(""),]
    )?;
    verify_that!(
        checked(&text, &["users"], true)?,
        elements_are![eq(misfit("users", "plural").as_ref())]
    )
}

#[gtest]
fn word_sets_allow_their_words() -> Result<()> {
    let text = words("files = [{ case = \"snake\", first = [\"predicate\"] }]");
    verify_that!(
        checked(
            &text,
            &["is_empty", "has_words", "empty", "check_empty"],
            false
        )?,
        elements_are![
            eq(""),
            eq(""),
            eq(misfit("empty", "adjective").as_ref()),
            eq(misfit("check", "adjective").as_ref()),
        ]
    )
}

#[gtest]
fn word_sets_cannot_take_the_name_of_a_kind() -> Result<()> {
    verify_that!(
        failure("[path.word_sets]\nnoun = [\"table\"]\n")?,
        some(eq(
            "path.word_sets.noun has the name of a kind in path.kind_letters"
        ))
    )
}

#[gtest]
fn unknown_kinds_fail_at_load() -> Result<()> {
    verify_that!(
        failure(&words("files = [{ case = \"kebab\", last = [\"nouns\"] }]"))?,
        some(eq(
            "no kind in path.kind_letters or path.word_sets is named nouns"
        ))
    )?;
    verify_that!(
        failure(&words("word_kinds = [\"not_plural\"]"))?,
        some(eq(
            "no kind in path.kind_letters or path.word_sets is named not_plural"
        ))
    )
}

#[gtest]
fn presets_pass_and_fail_their_fixtures() -> Result<()> {
    let fixtures: Table = toml::from_str(include_str!("fixtures/presets.toml")).or_fail()?;
    let mut names: Vec<Str> = path()?.preset.into_keys().collect();
    names.sort();
    let mut listed: Vec<Str> = fixtures
        .keys()
        .map(|name| Str::from(name.as_str()))
        .collect();
    listed.sort();
    verify_that!(listed, eq(&names))?;
    let mut wrong = Vec::with_capacity(usize::MIN);
    for (name, cases) in &fixtures {
        for (key, folder) in [("files", false), ("folders", true)] {
            let pairs = cases.get(key).and_then(Value::as_array).or_fail()?;
            let mut paths = Vec::with_capacity(usize::MIN);
            let mut wants = Vec::with_capacity(usize::MIN);
            for pair in pairs {
                let pair = pair.as_array().or_fail()?;
                paths.push(pair.first().and_then(Value::as_str).or_fail()?);
                wants.push(pair.get(1).and_then(Value::as_str).or_fail()?);
            }
            let got = checked(&preset(name), &paths, folder)?;
            for ((path, want), have) in paths.iter().zip(&wants).zip(&got) {
                let fits = if want.is_empty() {
                    have.is_empty()
                } else {
                    have.starts_with(want)
                };
                if !fits {
                    wrong.push((
                        Str::from(name.as_str()),
                        Str::from(*path),
                        Str::from(have.as_ref()),
                    ));
                }
            }
        }
    }
    verify_that!(wrong, is_empty())
}

#[gtest]
fn preset_ends_beat_user_files() -> Result<()> {
    let mut text = StrBuf::new();
    text.push_str("[path.preset.home]\nends = { md = \"screaming_snake\" }\n");
    text.push_str(WORDS);
    text.push_str(
        "presets = [\"home\"]\nfiles = \"kebab\"\n[path.in.notes]\nends = { md = \"snake\" }\n",
    );
    verify_that!(
        checked(
            text.as_str(),
            &[
                "README.md",
                "build-docs.sh",
                "notes/my_note.md",
                "Notes.txt"
            ],
            false
        )?,
        elements_are![eq(""), eq(""), eq(""), starts_with("name is not kebab")]
    )
}

#[gtest]
fn preset_folders_check_only_folders_with_their_files() -> Result<()> {
    let mut text = StrBuf::new();
    text.push_str(WORDS);
    text.push_str("presets = [\"csharp\", \"go\"]\n");
    let got = kept(
        text.as_str(),
        &["app/Models/User.cs", "src/store/store.go", "docs/notes.md"],
        &["app", "app/Models", "src", "src/store", "docs"],
    )?;
    verify_that!(
        got,
        elements_are![
            starts_with("name is not pascal_acronyms"),
            eq(""),
            eq(""),
            eq(""),
            eq("")
        ]
    )
}

#[gtest]
fn deeper_rules_beat_preset_order() -> Result<()> {
    let mut text = StrBuf::new();
    text.push_str(WORDS);
    text.push_str("presets = [\"go\", \"rust\"]\n");
    let got = kept(
        text.as_str(),
        &[
            "src/my_mod/store.rs",
            "my-crate/store.go",
            "my-crate/store.rs",
            "my-app/store.go",
        ],
        &["src/my_mod", "my-crate", "my-app"],
    )?;
    verify_that!(
        got,
        elements_are![eq(""), eq(""), starts_with("name is not flat")]
    )
}

#[gtest]
fn name_words_must_be_on_the_word_list() -> Result<()> {
    let text = words("files = \"kebab\"\nfolders = \"kebab\"\n[words]\ncommon = [\"Clippy\"]");
    verify_that!(
        checked(
            &text,
            &[
                "user-jargonlint.md",
                "clippy-user.md",
                "jargonlint.md",
                "my-io.md"
            ],
            false
        )?,
        elements_are![
            eq("unknown word \"jargonlint\" (path)"),
            eq(""),
            eq("unknown word \"jargonlint\" (path)"),
            eq("unknown word \"io\" (path)"),
        ]
    )?;
    verify_that!(
        checked(&text, &["jargonlint"], true)?,
        elements_are![eq("unknown word \"jargonlint\" (path)")]
    )
}

#[gtest]
fn any_folder_fits_where_an_in_key_has_a_mark() -> Result<()> {
    let mut text = StrBuf::new();
    text.push_str(WORDS);
    text.push_str("files = \"kebab\"\n[path.in.\"crates/*/src\"]\nfiles = \"snake\"\n");
    verify_that!(
        checked(
            text.as_str(),
            &[
                "crates/app/src/my_file.rs",
                "crates/app/lib/my_file.rs",
                "crates/app/one/src/my_file.rs",
            ],
            false
        )?,
        elements_are![
            eq(""),
            starts_with("name is not kebab"),
            starts_with("name is not kebab")
        ]
    )
}
