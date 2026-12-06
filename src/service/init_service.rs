use crate::domain::ReadingLevel;
use crate::infra::{Deserialization, LintResponse, Log, Serialization};
use crate::model::{AppError, FilePath, InitRequest, Input, PruneFilter, RuleSet, Tally};
use crate::repo::{FileRepo, SettingsRepo, WordRepo};
use crate::service::lint_service::{build, walk};

#[derive(Debug)]
pub struct InitService;

impl InitService {
    pub(crate) fn init(request: InitRequest) -> LintResponse {
        let rules = match SettingsRepo::rules() {
            Ok(rules) => rules,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Broken;
            }
        };
        match run(request, &rules) {
            Ok(()) => LintResponse::Clean,
            Err(error) => {
                Log::failed(&error);
                LintResponse::Failed(rules.exit_failed)
            }
        }
    }
}

fn run(request: InitRequest, rules: &RuleSet) -> AppError<()> {
    let target = request
        .config
        .map_or_else(|| FilePath::from(rules.files.config.as_ref()), FilePath);
    let (source, count) =
        Serialization::init(target, rules, SettingsRepo::defaults(), WordRepo::base())?;
    let (config, source) = Deserialization::layered(SettingsRepo::defaults(), source)?;
    let input = Input {
        config: None,
        ignore_patterns: Vec::new(),
        paths: Vec::new(),
        stdin: false,
        stdin_filename: None,
    };
    let paths = walk(input, &config)?;
    let bom = config.rules.files.byte_order_mark;
    let lint = build(config)?;
    let mut tally = Tally::new(&lint.words);
    for path in paths {
        lint.tally(&FileRepo::read_text(path, bom)?.text, &mut tally);
    }
    let drop = tally.matching(
        &PruneFilter::default(),
        &Tally::new(&lint.words),
        &lint.rules.prune,
        |word| ReadingLevel::syllables(word, lint.dictionary, &lint.rules.syllables),
    );
    let (source, unused) = Serialization::prune(source, &lint.rules, &drop)?;
    let path = FileRepo::create(source)?;
    Log::wrote(count - unused, unused, &path);
    Ok(())
}
