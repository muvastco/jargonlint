use core::fmt::Write as _;
use core::hint::black_box;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;

use criterion::profiler::Profiler;
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use inferno::flamegraph::{self, Options};
use jargonlint::{
    FilePath, GradeRuleSet, Lint, LintService, Memo, Num, PickTree, ReadingLevel, Set,
    SettingsRepo, SpanKind, Str, StrBuf, SyllableRepo, Tokenization,
};
use pprof::ProfilerGuard;

const CODE: &str = include_str!("../src/lib.rs");
const HERTZ: i32 = 999;
const README: &str = include_str!("../README.md");
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const THREADS: [usize; 6] = [1, 2, 4, 8, 16, 32];

#[derive(Default)]
struct Profile(Option<ProfilerGuard<'static>>);

impl Profiler for Profile {
    fn start_profiling(&mut self, _benchmark_id: &str, _benchmark_dir: &Path) {
        self.0 = ProfilerGuard::new(HERTZ).ok();
    }

    fn stop_profiling(&mut self, _benchmark_id: &str, benchmark_dir: &Path) {
        let report = self.0.take().and_then(|guard| guard.report().build().ok());
        let file = fs::create_dir_all(benchmark_dir)
            .ok()
            .and_then(|()| File::create(benchmark_dir.join("flamegraph.svg")).ok());
        if let (Some(report), Some(file)) = (report, file) {
            let mut folded = StrBuf::new();
            let counts: BTreeMap<Str, isize> = report
                .data
                .iter()
                .map(|(frames, count)| {
                    let mut line = StrBuf::new();
                    for frame in frames.frames.iter().rev() {
                        for symbol in frame.iter().rev() {
                            if !line.as_str().is_empty() {
                                line.push_str(";");
                            }
                            line.push_str(&symbol.name());
                        }
                    }
                    (Str::from(line.as_str()), *count)
                })
                .collect();
            for (line, count) in counts {
                let _line: Option<()> = writeln!(folded.0, "{line} {count}").ok();
            }
            let _written: Option<()> =
                flamegraph::from_lines(&mut Options::default(), folded.as_str().lines(), file).ok();
        }
    }
}

fn bench(criterion: &mut Criterion) {
    let Ok(mut defaults) = SettingsRepo::config() else {
        return;
    };
    let dictionary = SyllableRepo::dictionary();
    let Ok(name_pick) = PickTree::new(&defaults.files, &[], &[]) else {
        return;
    };
    let Ok(text_pick) = PickTree::new(&defaults.files, &[], &[]) else {
        return;
    };
    let Ok(symbol_pick) = PickTree::new(&defaults.files, &[Str::from("**")], &[]) else {
        return;
    };
    defaults.words.skip_shorter_than = 4;
    defaults.words.skip_longer_than = 30;
    defaults.comments.keep = Vec::with_capacity(usize::MIN);
    defaults.output.cut_quotes_longer_than = 60;
    defaults.syntax.check = vec![
        SpanKind::Comment,
        SpanKind::Name,
        SpanKind::Quoted,
        SpanKind::Text,
    ];
    defaults.syntax.gap_kinds = vec![SpanKind::Text];
    defaults.syntax.grade = vec![SpanKind::Comment, SpanKind::Quoted, SpanKind::Text];
    defaults.syntax.join = vec![SpanKind::Inline];
    let mut lint = Lint {
        dictionary,
        grade_rules: PickTree::new(&defaults.files, &[Str::from("*.md")], &[])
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
        name_pick,
        config: defaults,
        strip: Vec::with_capacity(usize::MIN),
        symbol_pick,
        symbols: Set::new(),
        terms: None,
        text_pick,
        words: Set::new(),
    };
    lint.words = [CODE, README]
        .iter()
        .flat_map(|text| text.lines())
        .flat_map(|line| Tokenization::words(&lint.config.words, line))
        .map(|(_, word)| Str::lowercase(word))
        .collect();
    let lexers = Memo::default();
    let _: &mut Criterion = criterion
        .bench_function("sentences", |bencher| {
            bencher.iter(|| Tokenization::sentences(black_box(README), &lint.config.words));
        })
        .bench_function("grades", |bencher| {
            bencher.iter(|| {
                ReadingLevel::grades(
                    black_box("The service restarts when the config file changes."),
                    dictionary,
                    &lint.config,
                )
            });
        });
    let mut group = criterion.benchmark_group("check");
    if let Some(size) = bytes(CODE) {
        let _: &mut _ = group.throughput(size);
    }
    let _: &mut _ = group.bench_function("code", |bencher| {
        bencher
            .iter(|| LintService::check(&lint, &lexers, FilePath::from("lib.rs"), black_box(CODE)));
    });
    if let Some(size) = bytes(README) {
        let _: &mut _ = group.throughput(size);
    }
    let _: &mut _ = group.bench_function("readme", |bencher| {
        bencher.iter(|| {
            LintService::check(
                &lint,
                &lexers,
                FilePath::from("README.md"),
                black_box(README),
            )
        });
    });
    group.finish();
}

fn bytes(text: &str) -> Option<Throughput> {
    u64::try_from(text.len()).ok().map(Throughput::Bytes)
}

fn run(args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .args(args)
        .current_dir(ROOT)
        .output();
    let _size: Option<usize> = black_box(output.ok().map(|done| done.stdout.len()));
}

fn runs(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("run");
    let _: &mut _ = group.sample_size(20);
    for (name, path) in [("repo", "."), ("fixtures", "tests/fixtures")] {
        let _: &mut _ = group.bench_function(name, |bencher| bencher.iter(|| run(&[path])));
    }
    let config = fs::read(Path::new(ROOT).join("jargonlint.toml"))
        .ok()
        .and_then(|bytes| Str::from_utf8(bytes).ok());
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for threads in THREADS {
        let mut text = StrBuf::new();
        let mut name = StrBuf::new();
        if writeln!(text.0, "threads = {threads}").is_err()
            || write!(name.0, "threads-{threads}.toml").is_err()
        {
            continue;
        }
        text.push_str(config.as_deref().map_or("", |config| config));
        let path = dir.join(name.as_str());
        if fs::write(&path, text.as_str()).is_err() {
            continue;
        }
        let Some(path) = path.to_str() else {
            continue;
        };
        let _: &mut _ = group.bench_with_input(
            BenchmarkId::new("threads", threads),
            &path,
            |bencher, path| {
                bencher.iter(|| run(&["--config", path, "."]));
            },
        );
    }
    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default().with_profiler(Profile::default());
    targets = bench, runs
}
criterion_main!(benches);
