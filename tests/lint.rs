use core::error::Error;
use core::fmt::Write as _;

use googletest::prelude::*;
use jargonlint::{
    Config, ConfigCheck, Deserialization, FileHitSet, FilePath, Format, GradeRuleSet, Hit, Lint,
    LintService, Memo, Num, ParseService, PickTree, Problem, ReadingLevel, Report, RuleSet,
    RunError, RunFault, Set, SettingsRepo, Source, Str, StrBuf, SyllableRepo, Tokenization,
    UseKind,
};

fn check<'lint>(lint: &'lint Lint, path: &str, text: &str) -> Result<FileHitSet<'lint>> {
    LintService::check(lint, &Memo::default(), FilePath::from(path), text).or_fail()
}

fn config(text: &str) -> jargonlint::AppError<Config> {
    Deserialization::layered(
        SettingsRepo::defaults(),
        &SettingsRepo::builtin()?.files,
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(text),
        },
    )
    .map(|(config, _)| config)
}

fn lint(grade_rules: Option<GradeRuleSet>, symbols: Set<char>, words: Set<Str>) -> Result<Lint> {
    let rules = rules()?;
    Ok(Lint {
        name_pick: PickTree::new(&rules.files, &[], &[]).or_fail()?,
        text_pick: PickTree::new(&rules.files, &[], &[]).or_fail()?,
        dictionary: SyllableRepo::dictionary(),
        skip_words_shorter_than: 4,
        skip_words_longer_than: 30,
        grade_rules,
        keep: Vec::with_capacity(usize::MIN),
        rules,
        strip: Vec::with_capacity(usize::MIN),
        cut_quotes_longer_than: 60,
        symbols,
        syntax: config("").or_fail()?.syntax,
        terms: None,
        words,
    })
}

fn num(text: &str) -> Result<Num> {
    text.parse().or_fail()
}

fn report(files: &[FileHitSet<'_>], format: Format) -> Result<Str> {
    let mut text = StrBuf::new();
    write!(text, "{}", Report { files, format }).or_fail()?;
    Ok(text.take())
}

fn rules() -> Result<RuleSet> {
    SettingsRepo::rules().or_fail()
}

fn sentences(path: &str, text: &str) -> Result<Vec<(usize, Str)>> {
    let lint = lint(None, Set::new(), Set::new())?;
    let spans = ParseService::spans(
        &Memo::default(),
        &FilePath::from(path),
        text,
        &lint.rules.syntax,
    )
    .or_fail()?;
    Ok(lint
        .graded(text, &spans)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect())
}

fn uses(path: &str, text: &str) -> Result<Vec<UseKind>> {
    Ok(check(&lint(None, Set::new(), Set::new())?, path, text)?
        .hits
        .into_iter()
        .filter_map(|found| {
            if let Problem::UnknownWord {
                word: _unused,
                kind,
            } = found.problem
            {
                Some(kind)
            } else {
                None
            }
        })
        .collect())
}

#[gtest]
fn grades_match_hand_counts() -> Result<()> {
    let rules = rules()?;
    let grades = ReadingLevel::grades(
        "The service restarts when the config file changes.",
        SyllableRepo::dictionary(),
        &rules,
    );
    verify_that!(
        grades,
        eq(&vec![
            num("5.23")?,
            num("3.2")?,
            num("3.1291")?,
            num("11.37")?,
            num("7.2975")?,
        ])
    )
}

#[gtest]
fn words_over_max_length_are_skipped() -> Result<()> {
    let mut lint = lint(None, Set::new(), Set::new())?;
    lint.skip_words_longer_than = 8;
    let problems: Vec<Problem<'_>> = check(&lint, "a.txt", "syllable readability")?
        .hits
        .into_iter()
        .map(|item| item.problem)
        .collect();
    verify_that!(
        problems,
        eq(&vec![Problem::UnknownWord {
            word: Str::from("syllable"),
            kind: UseKind::Text,
        }])
    )
}

#[gtest]
fn hard_sentences_fail_and_short_ones_are_skipped() -> Result<()> {
    let mut lint = lint(
        Some(GradeRuleSet {
            include: PickTree::new(&rules()?.files, &[Str::from("*.md")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(8),
            max_negative_words: usize::MAX,
            max_words: usize::MAX,
            skip_sentences_shorter_than: 5,
            formulas_over_grade: 3,
        }),
        Set::new(),
        Set::new(),
    )?;
    lint.skip_words_shorter_than = 100;
    let text = "# Extraordinarily\n\nUnquestionably sophisticated institutional terminology overwhelms readers.\n";
    let lines: Vec<usize> = check(&lint, "a.md", text)?
        .hits
        .into_iter()
        .map(|item| item.line)
        .collect();
    verify_that!(lines, eq(&vec![3]))
}

#[gtest]
fn readability_grade_parse() -> Result<()> {
    let grade = |value: &str| {
        let mut text = StrBuf::new();
        text.push_str("[text]\ncheck = []\n[words]\ncommon = []\n[grade]\nmax = ");
        text.push_str(value);
        text.push_str("\n");
        config(text.as_str()).map(|config| config.grade.max).ok()
    };
    verify_that!(grade("9"), eq(&Some(Num::from(9))))?;
    verify_that!(grade("8.5"), eq(&Some(num("8.5")?)))?;
    verify_that!(grade("nan"), eq(&None))?;
    verify_that!("inf".parse::<Num>().is_err(), eq(true))
}

#[gtest]
fn report_formats() -> Result<()> {
    let limit = Num::from(9);
    let files = [
        FileHitSet {
            path: FilePath::from("a.md"),
            hits: vec![
                Hit {
                    line: 1,
                    col: 2,
                    problem: Problem::UnknownWord {
                        word: Str::from("first"),
                        kind: UseKind::Name,
                    },
                },
                Hit {
                    line: 10,
                    col: 3,
                    problem: Problem::Symbol(Str::from("\u{e9}")),
                },
            ],
            heads: Vec::with_capacity(usize::MIN),
        },
        FileHitSet {
            path: FilePath::from("b.rs"),
            hits: vec![Hit {
                line: 4,
                col: 1,
                problem: Problem::Grade {
                    mean: num("10.5")?,
                    over: 4,
                    formulas: 5,
                    limit: &limit,
                    sentence: Str::from("Long one."),
                },
            }],
            heads: Vec::with_capacity(usize::MIN),
        },
    ];
    verify_that!(
        report(&files, Format::Stylish)?,
        eq(
            "a.md\n  1:2   error  unknown word \"first\" (name)\n  10:3  error  symbol '\u{e9}' not allowed\n\nb.rs\n  4:1  error  grade 10.5 (4/5 formulas over 9): \"Long one.\"\n\n3 problems\n"
        )
    )?;
    verify_that!(
        report(&files[1..], Format::Compact)?,
        eq("b.rs: line 4, col 1, Error - grade 10.5 (4/5 formulas over 9): \"Long one.\"\n")
    )?;
    verify_that!(
        report(&files[..1], Format::Unix)?,
        eq("a.md:1:2: unknown word \"first\" (name)\na.md:10:3: symbol '\u{e9}' not allowed\n")
    )?;
    verify_that!(report(&[], Format::Stylish)?, eq(""))
}

#[gtest]
fn words_format_lists_most_used_first() -> Result<()> {
    let hit = |line: usize, word: &str, kind: UseKind| Hit {
        line,
        col: 1,
        problem: Problem::UnknownWord {
            word: Str::from(word),
            kind,
        },
    };
    let files = [
        FileHitSet::new(
            FilePath::from("a.md"),
            vec![
                hit(2, "used", UseKind::Text),
                hit(3, "rare", UseKind::Text),
                Hit {
                    line: 4,
                    col: 5,
                    problem: Problem::Symbol(Str::from("\u{e9}")),
                },
            ],
        ),
        FileHitSet::new(
            FilePath::from("b.rs"),
            vec![
                hit(1, "used", UseKind::Name),
                Hit {
                    line: 7,
                    col: 1,
                    problem: Problem::Use {
                        word: Str::from("used"),
                        kind: UseKind::Text,
                    },
                },
            ],
        ),
    ];
    verify_that!(
        report(&files, Format::Words)?,
        eq("3 used name a.md:2\n1 rare text a.md:3\na.md:4:5: symbol '\u{e9}' not allowed\n")
    )
}

#[gtest]
fn sentences_skip_code_and_front_matter() -> Result<()> {
    let markdown = "---\ntitle: x\n---\n# Heading\n\nOne two. Three\nfour!\n\n```\nnot text.\n```\n| a | b |\n|---|---|\n| 1 | 2 |\n\nUse `cargo run` and [the docs](https://example.com).\n";
    let texts = sentences("a.md", markdown)?;
    verify_that!(
        texts,
        eq(&vec![
            (4, Str::from("Heading")),
            (6, Str::from("One two.")),
            (6, Str::from("Three four!")),
            (12, Str::from("a")),
            (12, Str::from("b")),
            (16, Str::from("Use and the docs.")),
        ])
    )
}

#[gtest]
fn grade_hits_cut_long_sentences() -> Result<()> {
    let mut long = StrBuf::new();
    (0..20).for_each(|_| long.push_str("word "));
    let mut expected = StrBuf::new();
    (0..12).for_each(|_| expected.push_str("word "));
    expected.push_str("\u{2026}");
    let lint = lint(
        Some(GradeRuleSet {
            include: PickTree::new(&rules()?.files, &[Str::from("*.md")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(9),
            max_negative_words: usize::MAX,
            max_words: usize::MAX,
            skip_sentences_shorter_than: 5,
            formulas_over_grade: 0,
        }),
        Set::new(),
        Set::new(),
    )?;
    let found = check(&lint, "a.md", long.as_str())?;
    expected.push('"');
    verify_that!(
        report(&[found], Format::Unix)?.as_ref(),
        contains_substring(expected.as_str())
    )
}

#[gtest]
fn a_shebang_is_not_graded() -> Result<()> {
    verify_that!(
        sentences(
            "a.py",
            "#!/usr/bin/env python3\n# The cat sat on the mat.\n"
        )?,
        elements_are![eq(&(2, Str::from("The cat sat on the mat.")))]
    )
}

#[gtest]
fn a_doc_tag_starts_a_new_sentence() -> Result<()> {
    verify_that!(
        sentences(
            "a.js",
            "/**\n * Sum the items\n * @return {Item} the new item\n */\n"
        )?,
        elements_are![
            eq(&(2, Str::from("Sum the items"))),
            eq(&(3, Str::from("the new item")))
        ]
    )
}

#[gtest]
fn a_newline_escape_ends_a_sentence() -> Result<()> {
    let cases = [
        (
            "a.json",
            "{\"a\": \"The cat sat.\\nThe dog ran.\\tA man sat\\nhome.\"}\n",
        ),
        (
            "a.js",
            "s = \"The cat sat.\\nThe dog ran.\\tA man sat\\nhome.\";\n",
        ),
    ];
    for (path, text) in cases {
        verify_that!(
            sentences(path, text)?,
            elements_are![
                eq(&(1, Str::from("The cat sat."))),
                eq(&(1, Str::from("The dog ran."))),
                eq(&(1, Str::from("A man sat home")))
            ]
        )?;
    }
    Ok(())
}

#[gtest]
fn a_sentence_hit_starts_at_its_first_letter() -> Result<()> {
    let lint = lint(None, Set::new(), Set::new())?;
    let text = "# Zork\n\nThe zork ran. Then `zork` sat **in** here.\n\n- Zork ran home.\n";
    let spans = ParseService::spans(
        &Memo::default(),
        &FilePath::from("a.md"),
        text,
        &lint.rules.syntax,
    )
    .or_fail()?;
    let places: Vec<(usize, usize, Str)> = lint
        .graded(text, &spans)
        .into_iter()
        .map(|found| (found.line, found.col, found.text))
        .collect();
    verify_that!(
        places,
        eq(&vec![
            (1, 3, Str::from("Zork")),
            (3, 1, Str::from("The zork ran.")),
            (3, 15, Str::from("Then sat in here.")),
            (5, 3, Str::from("Zork ran home.")),
        ])
    )
}

#[gtest]
fn each_list_item_is_its_own_sentence() -> Result<()> {
    verify_that!(
        sentences("a.md", "- Run home\n- The cat sat\n")?,
        elements_are![
            eq(&(1, Str::from("Run home"))),
            eq(&(2, Str::from("The cat sat")))
        ]
    )
}

#[gtest]
fn punctuation_between_text_words_keeps_a_sentence_whole() -> Result<()> {
    verify_that!(
        sentences("a.html", "<p>Run, my dog;\nthe cat sat (on the mat).</p>\n")?,
        elements_are![eq(&(1, Str::from("Run, my dog; the cat sat (on the mat")))]
    )
}

#[gtest]
fn jsx_inline_tags_keep_a_sentence_whole() -> Result<()> {
    verify_that!(
        sentences(
            "a.jsx",
            "const page = () => <p>Go back to the <b>new</b> page now.</p>;\n",
        )?,
        elements_are![eq(&(1, Str::from("Go back to the new page now")))]
    )
}

#[gtest]
fn html_inline_tags_keep_a_sentence_whole() -> Result<()> {
    verify_that!(
        sentences(
            "a.html",
            "<!DOCTYPE html>\n<p>The big <em id=\"x\">red fox</em> ran over the <a href=\"/dog\">old dog</a>.</p>\n",
        )?,
        elements_are![eq(&(2, Str::from("The big red fox ran over the old dog")))]
    )
}

#[gtest]
fn html_grades_only_text_attributes() -> Result<()> {
    verify_that!(
        sentences(
            "a.html",
            "<img src=\"cat.png\" id=\"x\" alt=\"A cat sat on the mat.\">\n",
        )?,
        elements_are![eq(&(1, Str::from("A cat sat on the mat")))]
    )
}

#[gtest]
fn an_interpolation_keeps_a_sentence_whole() -> Result<()> {
    let cases = [
        ("a.pp", "$s = \"Your total is ${sum} for the day.\"\n"),
        (
            "a.js",
            "const s = `Your total is ${sum(items)} for the day.`;\n",
        ),
        (
            "a.py",
            "s = f\"Your total is {sum(items):.2f} for the day.\"\n",
        ),
        ("a.py", "s = \"Your total is %d for the day.\" % total\n"),
        (
            "a.c",
            "printf(\"Your total is %5.2f for the day.\", total);\n",
        ),
        (
            "a.py",
            "s = \"Your total is {} for the day.\".format(total)\n",
        ),
        ("a.ftl", "s = Your total is { $sum } for the day\n"),
        ("a.j2", "<p>Your total is {{ sum }} for the day.</p>\n"),
    ];
    for (path, text) in cases {
        verify_that!(
            sentences(path, text)?,
            elements_are![eq(&(1, Str::from("Your total is for the day")))]
        )?;
    }
    Ok(())
}

#[gtest]
fn doc_text_and_link_text_are_graded() -> Result<()> {
    let cases = [
        (
            "a.js",
            "/**\n * @property {Item} item The item to sum now.\n */\n",
            2,
            "The item to sum now.",
        ),
        (
            "a.js",
            "/**\n * The item to sum now.\n */\n",
            2,
            "The item to sum now.",
        ),
        (
            "a.rst",
            "See `the full page <https://x.io>`_ for more help.\n",
            1,
            "See the full page for more help.",
        ),
    ];
    for (path, text, line, sentence) in cases {
        verify_that!(
            sentences(path, text)?,
            elements_are![eq(&(line, Str::from(sentence)))]
        )?;
    }
    Ok(())
}

#[gtest]
fn marks_do_not_count_as_words() -> Result<()> {
    let lint = lint(
        Some(GradeRuleSet {
            include: PickTree::new(&rules()?.files, &[Str::from("*")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(99),
            max_negative_words: usize::MAX,
            max_words: 3,
            skip_sentences_shorter_than: 1,
            formulas_over_grade: usize::MAX,
        }),
        Set::new(),
        Set::new(),
    )?;
    verify_that!(check(&lint, "a.lua", "-- one two six\n")?.hits, is_empty())
}

#[gtest]
fn inline_holes_keep_a_sentence_whole() -> Result<()> {
    let lint = lint(
        Some(GradeRuleSet {
            include: PickTree::new(&rules()?.files, &[Str::from("*")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(99),
            max_negative_words: usize::MAX,
            max_words: 8,
            skip_sentences_shorter_than: 1,
            formulas_over_grade: usize::MAX,
        }),
        Set::new(),
        Set::new(),
    )?;
    let longs = [
        (
            "a.tex",
            "One two three \\emph{four} five six seven eight nine ten.\n",
        ),
        (
            "a.rst",
            "One two three ``four`` five six seven eight nine ten eleven.\n",
        ),
        (
            "a.1",
            "One two three \\fBfour\\fR five six seven eight nine ten.\n",
        ),
    ]
    .map(|(path, text)| {
        check(&lint, path, text).map(|found| {
            found
                .hits
                .iter()
                .filter(|found| {
                    matches!(
                        &found.problem,
                        Problem::Long {
                            words: _words,
                            limit: _limit,
                            sentence: _sentence,
                        }
                    )
                })
                .count()
        })
    });
    verify_that!(
        longs.into_iter().collect::<Result<Vec<usize>>>()?,
        eq(&vec![1, 1, 1])
    )
}

#[gtest]
fn split_words_handles_case_and_apostrophes() -> Result<()> {
    verify_that!(
        Tokenization::words(
            &rules()?.words,
            "parseHTTPServer don't snake_case \\nname \u{130}stanbulCity"
        )
        .collect::<Vec<_>>(),
        eq(&vec![
            (1, "parse"),
            (6, "HTTP"),
            (10, "Server"),
            (17, "don't"),
            (23, "snake"),
            (29, "case"),
            (36, "name"),
            (41, "\u{130}stanbul"),
            (49, "City"),
        ])
    )
}

#[gtest]
fn sentences_drop_code_links_and_list_marks() -> Result<()> {
    let markdown = "Run `x` see [docs](a.md) at https://x.io **now**.\n\n1. First item here\n2. [ ] See ![a cat](cat.png) too\n\n<div>\nhidden.\n</div>\n";
    let texts = sentences("a.md", markdown)?;
    verify_that!(
        texts,
        eq(&vec![
            (1, Str::from("Run see docs at now.")),
            (3, Str::from("First item here")),
            (4, Str::from("See a cat too")),
        ])
    )
}

#[gtest]
fn sentences_need_a_letter() -> Result<()> {
    let texts: Vec<(usize, Str)> = Tokenization::sentences(". Done. ?! 42.\n", &rules()?.words)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect();
    verify_that!(texts, eq(&vec![(1, Str::from("Done."))]))
}

#[gtest]
fn sentences_skip_markdown_edge_cases() -> Result<()> {
    let cases: [(&str, Vec<(usize, &str)>); 14] = [
        (
            "Intro.\r\n\r\n```\r\nnot text.\r\n```\r\n",
            vec![(1, "Intro.")],
        ),
        (
            "1. Step\n\n   ```sh\n   cargo run.\n   ```\n",
            vec![(1, "Step")],
        ),
        ("~~~\nnot text.\n~~~\nAfter.\n", vec![(4, "After.")]),
        ("Text.\n\n```\nnot closed.\n", vec![(1, "Text.")]),
        (
            "Text.\n\n    one.\n\n    two.\nAfter.\n",
            vec![(1, "Text."), (6, "After.")],
        ),
        ("    code.\r\n\r\nText.\r\n", vec![(3, "Text.")]),
        ("- a\n\n    - b.\n", vec![(1, "a"), (3, "b.")]),
        ("- a\n\n    Code.\n", vec![(1, "a")]),
        (
            "# Install\nRun this.\n",
            vec![(1, "Install"), (2, "Run this.")],
        ),
        ("# Title\r\nBody.\r\n", vec![(1, "Title"), (2, "Body.")]),
        (
            "Use a < b.\nThen c > d.\n",
            vec![(1, "Use a < b."), (2, "Then c > d.")],
        ),
        ("Use <b>bold</b> text.\n", vec![(1, "Use bold text.")]),
        (
            "This is _very_ __good__.\n",
            vec![(1, "This is very good.")],
        ),
        ("Set max_words now.\n", vec![(1, "Set max_words now.")]),
    ];
    for (text, expected) in cases {
        let found = sentences("a.md", text)?;
        let expected: Vec<(usize, Str)> = expected
            .into_iter()
            .map(|(line, sentence)| (line, Str::from(sentence)))
            .collect();
        verify_that!(found, eq(&expected))?;
    }
    Ok(())
}

#[gtest]
fn sentences_come_from_any_file() -> Result<()> {
    let code = "fn main() {}\n\n// Comment one. Comment\n// two!\n";
    let texts: Vec<(usize, Str)> = Tokenization::sentences(code, &rules()?.words)
        .into_iter()
        .map(|found| (found.line, found.text))
        .collect();
    verify_that!(
        texts,
        eq(&vec![
            (1, Str::from("fn main() {}")),
            (3, Str::from("Comment one.")),
            (3, Str::from("Comment two!")),
        ])
    )
}

#[gtest]
fn syllable_counts() -> Result<()> {
    let expected: [(&str, usize); 13] = [
        ("area,", 3),
        ("create", 2),
        ("created.", 3),
        ("Create", 2),
        ("fs", 1),
        ("jargonlint", 3),
        ("the", 1),
        ("take", 1),
        ("table", 2),
        ("people", 2),
        ("service", 2),
        ("smile", 1),
        ("system", 2),
    ];
    let rules = rules()?;
    let dictionary = SyllableRepo::dictionary();
    let counts: Vec<(&str, usize)> = expected
        .iter()
        .map(|&(word, _)| {
            (
                word,
                ReadingLevel::syllables(word, dictionary, &rules.syllables),
            )
        })
        .collect();
    verify_that!(counts, eq(&expected))
}

#[gtest]
fn symbols_outside_list_are_hits() -> Result<()> {
    let lint = lint(
        None,
        Set::from(['\u{2026}', '\u{e9}']),
        Set::from([Str::from("caf\u{e9}")]),
    )?;
    let found = check(&lint, "a.md", "caf\u{e9}\u{2026} na\u{ef}ve")?;
    verify_that!(
        report(&[found], Format::Unix)?,
        eq("a.md:1:7: unknown word \"na\u{ef}ve\" (text)\na.md:1:9: symbol '\u{ef}' not allowed\n")
    )
}

#[gtest]
fn unknown_config_key_fails() -> Result<()> {
    let error = config("wrods = []\n[text]\ncheck = []\n[words]\ncommon = []\n")
        .err()
        .or_fail()?;
    let mut text = StrBuf::new();
    let error = RunFault(error);
    let source = Error::source(&error).or_fail()?;
    write!(text, "{source}").or_fail()?;
    verify_that!(text.as_str(), contains_substring("unknown field"))
}

#[gtest]
fn user_config_overrides_rules() -> Result<()> {
    let config =
        config("[text]\ncheck = []\n[words]\ncommon = []\n[rules.words]\nsentence_ends = \".\"\n")
            .or_fail()?;
    verify_that!(config.rules.words.sentence_ends.as_ref(), eq("."))?;
    verify_that!(config.rules.formulas.fog_weight, eq(&num("0.4")?))
}

#[gtest]
fn unknown_rules_key_fails() -> Result<()> {
    let error = config("[text]\ncheck = []\n[words]\ncommon = []\n[rules.formulas]\nsilent = 1\n")
        .err()
        .or_fail()?;
    let mut text = StrBuf::new();
    let error = RunFault(error);
    let source = Error::source(&error).or_fail()?;
    write!(text, "{source}").or_fail()?;
    verify_that!(text.as_str(), contains_substring("unknown field"))
}

#[gtest]
fn user_config_sets_text_patterns() -> Result<()> {
    let custom = config(
        "[text]\ncheck = []\n[words]\ncommon = []\n[rules.words]\nhide = ['(?m)^NOTE.*$']\n",
    )
    .or_fail()?;
    let texts: Vec<Str> =
        Tokenization::sentences("NOTE: skip me.\nKeep me.\n", &custom.rules.words)
            .into_iter()
            .map(|found| found.text)
            .collect();
    verify_that!(texts, eq(&vec![Str::from("Keep me.")]))?;
    let error = config("[text]\ncheck = []\n[words]\ncommon = []\n[rules.words]\nhide = ['(']\n")
        .err()
        .or_fail()?;
    let mut text = StrBuf::new();
    let error = RunFault(error);
    let source = Error::source(&error).or_fail()?;
    write!(text, "{source}").or_fail()?;
    verify_that!(text.as_str(), contains_substring("regex parse error"))
}

#[gtest]
fn defaults_pass_the_value_checks() -> Result<()> {
    ConfigCheck::run(&config("").or_fail()?).or_fail()
}

#[gtest]
fn values_out_of_range_are_invalid() -> Result<()> {
    let cases = [
        (
            "[output]\ncut_quotes_longer_than = 0",
            "output.cut_quotes_longer_than",
        ),
        ("[grade]\nformulas_over = 0", "grade.formulas_over"),
        ("[grade]\nformulas_over = 6", "grade.formulas_over"),
        ("[rules]\nrounding_scale = 0.5", "rules.rounding_scale"),
        (
            "[rules.formulas]\nsmog_sample = -1.0",
            "rules.formulas.smog_sample",
        ),
        (
            "[rules.formulas]\npolysyllable = 0",
            "rules.formulas.polysyllable",
        ),
        (
            "[rules.syllables]\nmin_per_word = 0",
            "rules.syllables.min_per_word",
        ),
        ("[rules.syllables]\nvowels = []", "rules.syllables.vowels"),
        ("[rules.syntax]\nnesting = 1025", "rules.syntax.nesting"),
        ("[syntax]\njoin = [\"inline\", \"string\"]", "syntax.join"),
        (
            "[words]\ncommon = [\"path\", \"name\"]\nterms = [\"Path\"]",
            "words.common: has \"Path\" in terms too",
        ),
        (
            "[rules.words]\nsentence_ends = \"\"",
            "rules.words.sentence_ends",
        ),
    ];
    for (toml, key) in cases {
        let mut text = StrBuf::new();
        if let Err(RunError::Invalid { source }) = ConfigCheck::run(&config(toml).or_fail()?) {
            write!(text, "{}", source.0).or_fail()?;
        }
        verify_that!(text.as_str(), starts_with(key))?;
    }
    Ok(())
}

#[gtest]
fn syntax_kind_must_be_valid() -> Result<()> {
    verify_that!(config("[syntax]\ncheck = [\"comment\"]").is_ok(), eq(true))?;
    verify_that!(config("[syntax]\ncheck = [\"code\"]").is_ok(), eq(false))?;
    verify_that!(
        config("[rules.syntax.captures]\ncomment = \"code\"").is_ok(),
        eq(false)
    )
}

#[gtest]
fn exit_failed_must_not_shadow_clean_or_hits() -> Result<()> {
    let code = |value: &str| {
        let mut text = StrBuf::new();
        text.push_str("[text]\ncheck = []\n[words]\ncommon = []\n[rules]\nexit_failed = ");
        text.push_str(value);
        text.push_str("\n");
        config(text.as_str())
            .map(|config| config.rules.exit_failed)
            .ok()
    };
    verify_that!(code("0"), eq(None))?;
    verify_that!(code("1"), eq(None))?;
    verify_that!(code("7"), eq(Some(7)))
}

#[gtest]
fn unknown_words_say_name_or_text() -> Result<()> {
    verify_that!(uses("a.md", "word")?, eq(&vec![UseKind::Text]))?;
    verify_that!(
        uses("a.unknown", "fn code() { \"text\"; } // note")?,
        eq(&vec![UseKind::Text, UseKind::Text, UseKind::Text])
    )
}

#[gtest]
fn rust_words_say_name_or_text_and_skip_keywords() -> Result<()> {
    verify_that!(
        uses(
            "a.rs",
            "fn code() { \"text\"; } // note\nimpl Item for Other {}"
        )?,
        eq(&vec![
            UseKind::Name,
            UseKind::Text,
            UseKind::Text,
            UseKind::Name,
            UseKind::Name
        ])
    )
}

#[gtest]
fn script_keywords_are_not_names() -> Result<()> {
    verify_that!(
        uses("a.htm", "<script>function code() { return text; }</script>")?,
        eq(&vec![UseKind::Name; 4])
    )
}

#[gtest]
fn json_true_is_not_a_name() -> Result<()> {
    verify_that!(
        uses("a.json", "{\"flag\": true, \"other\": null}")?,
        eq(&vec![UseKind::Name, UseKind::Name])
    )
}

#[gtest]
fn yaml_key_is_a_name() -> Result<()> {
    verify_that!(
        uses("a.yaml", "other:\n  - some text\n")?,
        eq(&vec![UseKind::Name, UseKind::Text, UseKind::Text])
    )
}

#[gtest]
fn yaml_run_skips_templates() -> Result<()> {
    verify_that!(
        report(
            &[check(
                &lint(None, Set::new(), Set::new())?,
                "a.yaml",
                "run: |\n  zork \"some ${{ other.zork }} text\"\n"
            )?],
            Format::Unix
        )?,
        eq(
            "a.yaml:2:3: unknown word \"zork\" (name)\na.yaml:2:9: unknown word \"some\" (text)\na.yaml:2:32: unknown word \"text\" (text)\n"
        )
    )
}

#[gtest]
fn long_sentences_and_negative_words_are_hits() -> Result<()> {
    let grade_rules = |max_words: usize, max_negative_words: usize| -> Result<GradeRuleSet> {
        Ok(GradeRuleSet {
            include: PickTree::new(&rules()?.files, &[Str::from("*.md")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(100),
            max_negative_words,
            max_words,
            skip_sentences_shorter_than: 1,
            formulas_over_grade: 5,
        })
    };
    let text = "Don't run this if you cannot build this, not here.\n";
    let problems = |max_words: usize, max_negative_words: usize| -> Result<Str> {
        let mut lint = lint(
            Some(grade_rules(max_words, max_negative_words)?),
            Set::new(),
            Set::new(),
        )?;
        lint.skip_words_shorter_than = 100;
        report(&[check(&lint, "a.md", text)?], Format::Unix)
    };
    verify_that!(
        problems(5, 1)?,
        eq(
            "a.md:1:1: too long (10/5 words): \"Don't run this if you cannot build this, not here.\"\na.md:1:1: too many negative words (3/1): \"Don't run this if you cannot build this, not here.\"\n"
        )
    )?;
    verify_that!(problems(10, 3)?, eq(""))?;
    verify_that!(
        problems(10, 0)?,
        eq(
            "a.md:1:1: too many negative words (3/0): \"Don't run this if you cannot build this, not here.\"\n"
        )
    )?;
    verify_that!(problems(usize::MAX, usize::MAX)?, eq(""))
}

#[gtest]
fn negative_words_match() -> Result<()> {
    let rules = rules()?;
    let cases = [
        ("No.", 1),
        ("never none nothing", 3),
        ("nobody nowhere", 2),
        ("neither this nor that", 2),
        ("cannot, can not, NOT", 3),
        ("don't don\u{2019}t don\u{2bc}t no-op", 4),
        ("note noun unknown canonicalize gitignore n't", 0),
    ];
    let counts: Vec<(&str, usize)> = cases
        .iter()
        .map(|(text, _)| (*text, rules.words.negative_words.find_iter(text).count()))
        .collect();
    verify_that!(counts, eq(&cases.to_vec()))
}

#[gtest]
fn big_files_are_hits() -> Result<()> {
    let text = "One two.\n";
    let problems = |path: &str, max_file_bytes: usize| -> Result<Str> {
        let mut lint = lint(
            Some(GradeRuleSet {
                include: PickTree::new(&rules()?.files, &[Str::from("*.md")], &[]).or_fail()?,
                max_file_bytes,
                max_grade: Num::from(100),
                max_negative_words: usize::MAX,
                max_words: usize::MAX,
                skip_sentences_shorter_than: 1,
                formulas_over_grade: 5,
            }),
            Set::new(),
            Set::new(),
        )?;
        lint.skip_words_shorter_than = 100;
        report(&[check(&lint, path, text)?], Format::Unix)
    };
    verify_that!(problems("a.md", 7)?, eq("a.md:1:1: too big (8/7 bytes)\n"))?;
    verify_that!(problems("a.md", 8)?, eq(""))?;
    verify_that!(problems("a.rs", 8)?, eq(""))
}

#[gtest]
fn json_grades_values_only() -> Result<()> {
    let mut lint = lint(
        Some(GradeRuleSet {
            include: PickTree::new(&rules()?.files, &[Str::from("*.json")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(100),
            max_negative_words: usize::MAX,
            max_words: 5,
            skip_sentences_shorter_than: 1,
            formulas_over_grade: 5,
        }),
        Set::new(),
        Set::new(),
    )?;
    lint.skip_words_shorter_than = 100;
    let text = "{\n  \"title\": \"Short one\",\n  \"body\": \"This value has \\\"far\\\" more than five words in this.\"\n}\n";
    verify_that!(
        report(&[check(&lint, "a.json", text)?], Format::Unix)?,
        eq(
            "a.json:3:12: too long (10/5 words): \"This value has \"far\" more than five words in this\"\n"
        )
    )
}

#[gtest]
fn json_with_a_bad_line_still_checks_good_lines() -> Result<()> {
    let lint = lint(None, Set::new(), Set::new())?;
    let found = check(
        &lint,
        "a.json",
        "{\"name\": \"words\",\n not json at all ,,,\n \"other\": \"words\"}\n",
    )?;
    let lines: Vec<usize> = found
        .hits
        .into_iter()
        .filter(|found| {
            matches!(&found.problem, Problem::UnknownWord { word, kind: _unused } if word.as_ref() == "words")
        })
        .map(|found| found.line)
        .collect();
    verify_that!(lines, eq(&vec![1, 3]))
}
