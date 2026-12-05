use crate::infra::languages::{
    AdaParser, AgdaParser, ArboriumParser, AsciidocParser, AsmParser, AwkParser, BashParser,
    BatchParser, CParser, CSharpParser, CaddyParser, CapnpParser, CedarParser, CedarschemaParser,
    ClojureParser, CmakeParser, CommonlispParser, CppParser, CssParser, DParser, DartParser,
    DevicetreeParser, DiffParser, DockerfileParser, DotParser, ElispParser, ElixirParser,
    ElmParser, ErlangParser, FishParser, FluentParser, GitattributesParser, GleamParser,
    GlslParser, GoParser, GraphqlParser, GroovyParser, HaskellParser, HclParser, HlslParser,
    HtmlParser, IdrisParser, IniParser, JavaParser, JavascriptParser, Jinja2Parser, JqParser,
    JsdocParser, JsonParser, JuliaParser, JustParser, KconfigParser, KdlParser, KotlinParser,
    LeanParser, Lexer, LuaParser, MakeParser, MatlabParser, MesonParser, NginxParser, NinjaParser,
    NixParser, ObjcParser, OcamlParser, OdinParser, OwnParser, PhpParser, PostscriptParser,
    PowershellParser, PrologParser, ProtoParser, PythonParser, QueryParser, RParser, RegexParser,
    RegoParser, RescriptParser, RonParser, RubyParser, RustParser, ScalaParser, SchemeParser,
    ScssParser, SolidityParser, SparqlParser, SqlParser, SshConfigParser, StarlarkParser,
    StyxParser, SvelteParser, SwiftParser, TextprotoParser, ThriftParser, TlaplusParser,
    TomlParser, TsxParser, TypescriptParser, TypstParser, UiuaParser, VbParser, VerilogParser,
    VhdlParser, VimParser, VueParser, WitParser, X86asmParser, XmlParser, YamlParser, YuriParser,
    ZigParser, ZshParser,
};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules};

#[derive(Debug)]
pub enum Parser {
    Arborium(ArboriumParser),
    Own(Box<dyn OwnParser>),
}

impl Parser {
    const BUILDERS: &[fn() -> Option<Self>] = &[
        || JsonParser::new().map(|parser| Self::Own(parser)),
        || TomlParser::new().map(|parser| Self::Own(parser)),
        || IniParser::new().map(|parser| Self::Own(parser)),
        || YamlParser::new().map(|parser| Self::Own(parser)),
        || RonParser::new().map(|parser| Self::Own(parser)),
        || KdlParser::new().map(|parser| Self::Own(parser)),
        || TextprotoParser::new().map(|parser| Self::Own(parser)),
        || GitattributesParser::new().map(|parser| Self::Own(parser)),
        || SshConfigParser::new().map(|parser| Self::Own(parser)),
        || DiffParser::new().map(|parser| Self::Own(parser)),
        || DotParser::new().map(|parser| Self::Own(parser)),
        || DevicetreeParser::new().map(|parser| Self::Own(parser)),
        || NginxParser::new().map(|parser| Self::Own(parser)),
        || NinjaParser::new().map(|parser| Self::Own(parser)),
        || KconfigParser::new().map(|parser| Self::Own(parser)),
        || CmakeParser::new().map(|parser| Self::Own(parser)),
        || JustParser::new().map(|parser| Self::Own(parser)),
        || DockerfileParser::new().map(|parser| Self::Own(parser)),
        || GraphqlParser::new().map(|parser| Self::Own(parser)),
        || ProtoParser::new().map(|parser| Self::Own(parser)),
        || ThriftParser::new().map(|parser| Self::Own(parser)),
        || CapnpParser::new().map(|parser| Self::Own(parser)),
        || WitParser::new().map(|parser| Self::Own(parser)),
        || SparqlParser::new().map(|parser| Self::Own(parser)),
        || QueryParser::new().map(|parser| Self::Own(parser)),
        || RegoParser::new().map(|parser| Self::Own(parser)),
        || CedarParser::new().map(|parser| Self::Own(parser)),
        || CedarschemaParser::new().map(|parser| Self::Own(parser)),
        || StyxParser::new().map(|parser| Self::Own(parser)),
        || YuriParser::new().map(|parser| Self::Own(parser)),
        || SqlParser::new().map(|parser| Self::Own(parser)),
        || RegexParser::new().map(|parser| Self::Own(parser)),
        || JsdocParser::new().map(|parser| Self::Own(parser)),
        || CParser::new().map(|parser| Self::Own(parser)),
        || CppParser::new().map(|parser| Self::Own(parser)),
        || ObjcParser::new().map(|parser| Self::Own(parser)),
        || CSharpParser::new().map(|parser| Self::Own(parser)),
        || JavaParser::new().map(|parser| Self::Own(parser)),
        || GoParser::new().map(|parser| Self::Own(parser)),
        || DParser::new().map(|parser| Self::Own(parser)),
        || ZigParser::new().map(|parser| Self::Own(parser)),
        || OdinParser::new().map(|parser| Self::Own(parser)),
        || GlslParser::new().map(|parser| Self::Own(parser)),
        || HlslParser::new().map(|parser| Self::Own(parser)),
        || SolidityParser::new().map(|parser| Self::Own(parser)),
        || DartParser::new().map(|parser| Self::Own(parser)),
        || KotlinParser::new().map(|parser| Self::Own(parser)),
        || GroovyParser::new().map(|parser| Self::Own(parser)),
        || ScalaParser::new().map(|parser| Self::Own(parser)),
        || SwiftParser::new().map(|parser| Self::Own(parser)),
        || RustParser::new().map(|parser| Self::Own(parser)),
        || JavascriptParser::new().map(|parser| Self::Own(parser)),
        || TypescriptParser::new().map(|parser| Self::Own(parser)),
        || TsxParser::new().map(|parser| Self::Own(parser)),
        || PythonParser::new().map(|parser| Self::Own(parser)),
        || StarlarkParser::new().map(|parser| Self::Own(parser)),
        || LuaParser::new().map(|parser| Self::Own(parser)),
        || BashParser::new().map(|parser| Self::Own(parser)),
        || ZshParser::new().map(|parser| Self::Own(parser)),
        || FishParser::new().map(|parser| Self::Own(parser)),
        || AwkParser::new().map(|parser| Self::Own(parser)),
        || PowershellParser::new().map(|parser| Self::Own(parser)),
        || BatchParser::new().map(|parser| Self::Own(parser)),
        || RParser::new().map(|parser| Self::Own(parser)),
        || JuliaParser::new().map(|parser| Self::Own(parser)),
        || MatlabParser::new().map(|parser| Self::Own(parser)),
        || ElixirParser::new().map(|parser| Self::Own(parser)),
        || ErlangParser::new().map(|parser| Self::Own(parser)),
        || GleamParser::new().map(|parser| Self::Own(parser)),
        || RubyParser::new().map(|parser| Self::Own(parser)),
        || JqParser::new().map(|parser| Self::Own(parser)),
        || VimParser::new().map(|parser| Self::Own(parser)),
        || CommonlispParser::new().map(|parser| Self::Own(parser)),
        || ClojureParser::new().map(|parser| Self::Own(parser)),
        || SchemeParser::new().map(|parser| Self::Own(parser)),
        || ElispParser::new().map(|parser| Self::Own(parser)),
        || HaskellParser::new().map(|parser| Self::Own(parser)),
        || ElmParser::new().map(|parser| Self::Own(parser)),
        || IdrisParser::new().map(|parser| Self::Own(parser)),
        || AgdaParser::new().map(|parser| Self::Own(parser)),
        || LeanParser::new().map(|parser| Self::Own(parser)),
        || OcamlParser::new().map(|parser| Self::Own(parser)),
        || RescriptParser::new().map(|parser| Self::Own(parser)),
        || HclParser::new().map(|parser| Self::Own(parser)),
        || TlaplusParser::new().map(|parser| Self::Own(parser)),
        || PrologParser::new().map(|parser| Self::Own(parser)),
        || UiuaParser::new().map(|parser| Self::Own(parser)),
        || VerilogParser::new().map(|parser| Self::Own(parser)),
        || VhdlParser::new().map(|parser| Self::Own(parser)),
        || AsmParser::new().map(|parser| Self::Own(parser)),
        || X86asmParser::new().map(|parser| Self::Own(parser)),
        || PostscriptParser::new().map(|parser| Self::Own(parser)),
        || VbParser::new().map(|parser| Self::Own(parser)),
        || AdaParser::new().map(|parser| Self::Own(parser)),
        || CssParser::new().map(|parser| Self::Own(parser)),
        || ScssParser::new().map(|parser| Self::Own(parser)),
        || HtmlParser::new().map(|parser| Self::Own(parser)),
        || XmlParser::new().map(|parser| Self::Own(parser)),
        || TypstParser::new().map(|parser| Self::Own(parser)),
        || Jinja2Parser::new().map(|parser| Self::Own(parser)),
        || PhpParser::new().map(|parser| Self::Own(parser)),
        || VueParser::new().map(|parser| Self::Own(parser)),
        || SvelteParser::new().map(|parser| Self::Own(parser)),
        || FluentParser::new().map(|parser| Self::Own(parser)),
        || MesonParser::new().map(|parser| Self::Own(parser)),
        || NixParser::new().map(|parser| Self::Own(parser)),
        || CaddyParser::new().map(|parser| Self::Own(parser)),
        || MakeParser::new().map(|parser| Self::Own(parser)),
        || AsciidocParser::new().map(|parser| Self::Own(parser)),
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

    pub fn lexer(&self) -> Option<&Lexer> {
        match self {
            Self::Arborium(_parser) => None,
            Self::Own(parser) => Some(parser.lexer()),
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
            Self::Own(parser) => parser.marks(parsers, text, rules, marks, depth),
        }
    }

    pub fn tokens(&self) -> usize {
        match self {
            Self::Arborium(_parser) => usize::MIN,
            Self::Own(parser) => parser.tokens(),
        }
    }
}
