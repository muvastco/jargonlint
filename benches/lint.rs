use core::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use jargonlint::{
    FilePath, GradeRuleSet, Lint, LintService, Memo, Num, ReadingLevel, Set, SettingsRepo,
    SpanKind, Str, SyllableRepo, Syntax, Tokenization, Traversal,
};

const CODE: &str = include_str!("../src/lib.rs");
const README: &str = include_str!("../README.md");

fn bench(criterion: &mut Criterion) {
    let Ok(rules) = SettingsRepo::rules() else {
        return;
    };
    let dictionary = SyllableRepo::dictionary();
    let Ok(name_pick) = Traversal::new(&rules.files, &[], &[]) else {
        return;
    };
    let Ok(text_pick) = Traversal::new(&rules.files, &[], &[]) else {
        return;
    };
    let mut lint = Lint {
        dictionary,
        skip_words_shorter_than: 4,
        skip_words_longer_than: 30,
        grade_rules: Traversal::new(&rules.files, &[Str::from("*.md")], &[])
            .ok()
            .map(|include| GradeRuleSet {
                include,
                max_file_bytes: usize::MAX,
                max_grade: Num::from(9),
                max_negative_words: usize::MAX,
                max_words: usize::MAX,
                skip_sentences_shorter_than: 5,
                formulas_over_grade: 3,
            }),
        keep: Vec::with_capacity(usize::MIN),
        name_pick,
        rules,
        strip: Vec::with_capacity(usize::MIN),
        cut_quotes_longer_than: 60,
        symbols: Set::new(),
        syntax: Syntax {
            check: vec![
                SpanKind::Comment,
                SpanKind::Name,
                SpanKind::Quoted,
                SpanKind::Text,
            ],
            grade: vec![SpanKind::Comment, SpanKind::Quoted, SpanKind::Text],
        },
        text_pick,
        words: Set::new(),
    };
    lint.words = [CODE, README]
        .iter()
        .flat_map(|text| text.lines())
        .flat_map(|line| Tokenization::words(&lint.rules.words, line))
        .map(|(_, word)| Str::lowercase(word))
        .collect();
    let lexers = Memo::default();
    let _: &mut Criterion = criterion
        .bench_function("check code", |bencher| {
            bencher.iter(|| {
                LintService::check(&lint, &lexers, FilePath::from("lib.rs"), black_box(CODE))
            });
        })
        .bench_function("check readme", |bencher| {
            bencher.iter(|| {
                LintService::check(
                    &lint,
                    &lexers,
                    FilePath::from("README.md"),
                    black_box(README),
                )
            });
        })
        .bench_function("sentences", |bencher| {
            bencher.iter(|| Tokenization::sentences(black_box(README), &lint.rules.words));
        })
        .bench_function("grades", |bencher| {
            bencher.iter(|| {
                ReadingLevel::grades(
                    black_box("The service restarts when the config file changes."),
                    dictionary,
                    &lint.rules,
                )
            });
        });
}

criterion_group!(benches, bench);
criterion_main!(benches);
