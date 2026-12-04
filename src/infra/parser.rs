use crate::infra::languages::{
    ArboriumParser, CapnpParser, CedarParser, CedarschemaParser, CmakeParser, DevicetreeParser,
    DiffParser, DockerfileParser, DotParser, GitattributesParser, GraphqlParser, IniParser,
    JsonParser, JustParser, KconfigParser, KdlParser, Lexer, NginxParser, NinjaParser, ProtoParser,
    QueryParser, RegoParser, RonParser, SparqlParser, SshConfigParser, StyxParser, TextprotoParser,
    ThriftParser, TomlParser, WitParser, YamlParser,
};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules};

#[derive(Debug)]
pub enum Parser {
    Arborium(ArboriumParser),
    Capnp(Box<CapnpParser>),
    Cedar(Box<CedarParser>),
    Cedarschema(Box<CedarschemaParser>),
    Cmake(Box<CmakeParser>),
    Devicetree(Box<DevicetreeParser>),
    Diff(Box<DiffParser>),
    Dockerfile(Box<DockerfileParser>),
    Dot(Box<DotParser>),
    Gitattributes(Box<GitattributesParser>),
    Graphql(Box<GraphqlParser>),
    Ini(Box<IniParser>),
    Json(Box<JsonParser>),
    Just(Box<JustParser>),
    Kconfig(Box<KconfigParser>),
    Kdl(Box<KdlParser>),
    Nginx(Box<NginxParser>),
    Ninja(Box<NinjaParser>),
    Proto(Box<ProtoParser>),
    Query(Box<QueryParser>),
    Rego(Box<RegoParser>),
    Ron(Box<RonParser>),
    Sparql(Box<SparqlParser>),
    SshConfig(Box<SshConfigParser>),
    Styx(Box<StyxParser>),
    Textproto(Box<TextprotoParser>),
    Thrift(Box<ThriftParser>),
    Toml(Box<TomlParser>),
    Wit(Box<WitParser>),
    Yaml(Box<YamlParser>),
}

impl Parser {
    const BUILDERS: &[fn() -> Option<Self>] = &[
        || JsonParser::new().map(Self::Json),
        || TomlParser::new().map(Self::Toml),
        || IniParser::new().map(Self::Ini),
        || YamlParser::new().map(Self::Yaml),
        || RonParser::new().map(Self::Ron),
        || KdlParser::new().map(Self::Kdl),
        || TextprotoParser::new().map(Self::Textproto),
        || GitattributesParser::new().map(Self::Gitattributes),
        || SshConfigParser::new().map(Self::SshConfig),
        || DiffParser::new().map(Self::Diff),
        || DotParser::new().map(Self::Dot),
        || DevicetreeParser::new().map(Self::Devicetree),
        || NginxParser::new().map(Self::Nginx),
        || NinjaParser::new().map(Self::Ninja),
        || KconfigParser::new().map(Self::Kconfig),
        || CmakeParser::new().map(Self::Cmake),
        || JustParser::new().map(Self::Just),
        || DockerfileParser::new().map(Self::Dockerfile),
        || GraphqlParser::new().map(Self::Graphql),
        || ProtoParser::new().map(Self::Proto),
        || ThriftParser::new().map(Self::Thrift),
        || CapnpParser::new().map(Self::Capnp),
        || WitParser::new().map(Self::Wit),
        || SparqlParser::new().map(Self::Sparql),
        || QueryParser::new().map(Self::Query),
        || RegoParser::new().map(Self::Rego),
        || CedarParser::new().map(Self::Cedar),
        || CedarschemaParser::new().map(Self::Cedarschema),
        || StyxParser::new().map(Self::Styx),
    ];

    pub fn for_language(language: &str, rules: &SyntaxRules, oracle: bool) -> Option<Self> {
        let own = rules
            .parsers
            .iter()
            .position(|name| name.as_ref() == language)
            .and_then(|index| Self::BUILDERS.get(index))
            .filter(|_build| !oracle);
        own.map_or_else(
            || ArboriumParser::for_language(language).map(Self::Arborium),
            |build| build(),
        )
    }

    pub const fn lexer(&self) -> Option<&Lexer> {
        match self {
            Self::Arborium(_parser) => None,
            Self::Json(parser) => Some(parser.lexer()),
            Self::Styx(parser) => Some(parser.lexer()),
            Self::Cedarschema(parser) => Some(parser.lexer()),
            Self::Cedar(parser) => Some(parser.lexer()),
            Self::Rego(parser) => Some(parser.lexer()),
            Self::Query(parser) => Some(parser.lexer()),
            Self::Sparql(parser) => Some(parser.lexer()),
            Self::Wit(parser) => Some(parser.lexer()),
            Self::Capnp(parser) => Some(parser.lexer()),
            Self::Thrift(parser) => Some(parser.lexer()),
            Self::Proto(parser) => Some(parser.lexer()),
            Self::Graphql(parser) => Some(parser.lexer()),
            Self::Dockerfile(parser) => Some(parser.lexer()),
            Self::Just(parser) => Some(parser.lexer()),
            Self::Cmake(parser) => Some(parser.lexer()),
            Self::Kconfig(parser) => Some(parser.lexer()),
            Self::Ninja(parser) => Some(parser.lexer()),
            Self::Nginx(parser) => Some(parser.lexer()),
            Self::Devicetree(parser) => Some(parser.lexer()),
            Self::Dot(parser) => Some(parser.lexer()),
            Self::Diff(parser) => Some(parser.lexer()),
            Self::SshConfig(parser) => Some(parser.lexer()),
            Self::Gitattributes(parser) => Some(parser.lexer()),
            Self::Textproto(parser) => Some(parser.lexer()),
            Self::Kdl(parser) => Some(parser.lexer()),
            Self::Ron(parser) => Some(parser.lexer()),
            Self::Yaml(parser) => Some(parser.lexer()),
            Self::Ini(parser) => Some(parser.lexer()),
            Self::Toml(parser) => Some(parser.lexer()),
        }
    }

    pub fn marks(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        match self {
            Self::Arborium(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Json(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Styx(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Cedarschema(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Cedar(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Rego(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Query(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Sparql(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Wit(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Capnp(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Thrift(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Proto(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Graphql(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Dockerfile(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Just(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Cmake(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Kconfig(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Ninja(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Nginx(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Devicetree(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Dot(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Diff(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::SshConfig(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Gitattributes(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Textproto(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Kdl(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Ron(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Yaml(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Ini(parser) => parser.marks(parsers, text, rules, marks, depth),
            Self::Toml(parser) => parser.marks(parsers, text, rules, marks, depth),
        }
    }

    pub const fn tokens(&self) -> usize {
        match self {
            Self::Arborium(_parser) => usize::MIN,
            Self::Json(_parser) => JsonParser::TOKENS.len(),
            Self::Styx(_parser) => StyxParser::TOKENS.len(),
            Self::Cedarschema(_parser) => CedarschemaParser::TOKENS.len(),
            Self::Cedar(_parser) => CedarParser::TOKENS.len(),
            Self::Rego(_parser) => RegoParser::TOKENS.len(),
            Self::Query(_parser) => QueryParser::TOKENS.len(),
            Self::Sparql(_parser) => SparqlParser::TOKENS.len(),
            Self::Wit(_parser) => WitParser::TOKENS.len(),
            Self::Capnp(_parser) => CapnpParser::TOKENS.len(),
            Self::Thrift(_parser) => ThriftParser::TOKENS.len(),
            Self::Proto(_parser) => ProtoParser::TOKENS.len(),
            Self::Graphql(_parser) => GraphqlParser::TOKENS.len(),
            Self::Dockerfile(_parser) => DockerfileParser::TOKENS.len(),
            Self::Just(_parser) => JustParser::TOKENS.len(),
            Self::Cmake(_parser) => CmakeParser::TOKENS.len(),
            Self::Kconfig(_parser) => KconfigParser::TOKENS.len(),
            Self::Ninja(_parser) => NinjaParser::TOKENS.len(),
            Self::Nginx(_parser) => NginxParser::TOKENS.len(),
            Self::Devicetree(_parser) => DevicetreeParser::TOKENS.len(),
            Self::Dot(_parser) => DotParser::TOKENS.len(),
            Self::Diff(_parser) => DiffParser::TOKENS.len(),
            Self::SshConfig(_parser) => SshConfigParser::TOKENS.len(),
            Self::Gitattributes(_parser) => GitattributesParser::TOKENS.len(),
            Self::Textproto(_parser) => TextprotoParser::TOKENS.len(),
            Self::Kdl(_parser) => KdlParser::TOKENS.len(),
            Self::Ron(_parser) => RonParser::TOKENS.len(),
            Self::Yaml(_parser) => YamlParser::TOKENS.len(),
            Self::Ini(_parser) => IniParser::TOKENS.len(),
            Self::Toml(_parser) => TomlParser::TOKENS.len(),
        }
    }
}
