mod controller;
mod domain;
mod model;
mod repo;
mod service;
mod shared;

pub use controller::LintController;
pub use domain::{
    Casing, CommentFormText, CommentKindText, CommentPlaceText, FileHitSet, FileList, Lint,
    NameFaultText, Naming, Parsing, PosLookup, ProblemText, ReadingLevel, Report, Strip,
    SwapKeepText, SwapLinkText, SwapLookup, SwapReport, Tally, TermLookup, TermReport,
    Tokenization, UseKindText, WordTreeLookup,
};
pub use model::{
    AppError, Binding, Builtin, COMMENT_FORMS, COMMENT_KINDS, COMMENT_PLACES, Command, Comment,
    CommentConfig, CommentForm, CommentKind, CommentPlace, CommentTarget, CommentToken, Config,
    Cut, Embed, FORMATS, FieldRule, FileConfig, Format, FormulaConfig, GradeConfig, GradeRuleSet,
    Hit, InitRequest, Input, Lexeme, Lexer, LintRequest, LintResponse, Merge, NameCase, NameFault,
    NameRule, NameScope, NameSet, NameStyle, Output, OverrideSet, PORTABILITIES, Paragraph,
    PartsOfSpeech, PathConfig, PathLimit, PickConfig, Portability, Problem, PruneConfig,
    PruneFilter, PruneRequest, RENDERS, Region, Render, RunError, SPAN_KINDS, Section, SectionRule,
    Sense, Sentence, SkipConfig, Sniff, Source, Span, SpanKind, StripFile, StripRequest,
    StripTarget, Swap, SwapKeep, SwapLink, SwapList, SwapRequest, SwapTarget, SyllableConfig,
    SymbolConfig, Syntax, TEXT_KINDS, TermConfig, TermList, TermPair, TermRequest, TermSet,
    TermTally, TermUse, UseKind, WordClass, WordConfig, WordTree,
};
pub use repo::{
    ConsoleRepo, FileRepo, ParserRepo, PosRepo, SettingsRepo, SyllableRepo, WordRepo, WordTreeRepo,
};
pub use service::{
    InitService, LintService, ParseService, PruneService, StripService, SwapService, TermService,
};
pub use shared::{
    Cause, ConfigCheck, Deserialization, Dictionary, Exit, FilePath, LintCli, Memo, Num, Pattern,
    PickTree, RunFault, Serialization, Set, SniffPattern, Str, StrBuf,
};
