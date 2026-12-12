mod source;

use core::fmt::Write as _;
use core::mem;
use core::str::FromStr as _;
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

use source::rust_files;

const LABELS: [&str; 13] = [
    "about",
    "after_help",
    "conflicts_with",
    "help",
    "long",
    "max",
    "min",
    "name",
    "remote",
    "rename",
    "rename_all",
    "requires",
    "value_name",
];
const PATHS: [&str; 2] = ["include", "include_str"];
const TEMPLATES: [&str; 6] = ["error", "format_args", "info", "warn", "write", "writeln"];

fn ident_is(tree: Option<&TokenTree>, names: &[&str]) -> bool {
    matches!(tree, Some(TokenTree::Ident(ident)) if names.iter().any(|name| ident == name))
}

fn literals(path: &str, source: &str) -> Result<Vec<Str>> {
    let tokens = TokenStream::from_str(source).or_fail()?;
    let mut found = Vec::with_capacity(usize::MIN);
    scan(path, tokens, false, false, &mut found)?;
    Ok(found)
}

fn punct_is(tree: Option<&TokenTree>, ch: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(punct)) if punct.as_char() == ch)
}

fn scan(
    path: &str,
    tokens: TokenStream,
    template: bool,
    attribute: bool,
    found: &mut Vec<Str>,
) -> Result<()> {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let mut skip = template;
    for (at, tree) in trees.iter().enumerate() {
        let back = |by: usize| trees.get(at.checked_sub(by)?);
        match tree {
            TokenTree::Literal(literal) => {
                let labelled = attribute && punct_is(back(1), '=') && ident_is(back(2), &LABELS);
                let field = punct_is(back(1), '.');
                if field || mem::replace(&mut skip, false) || labelled {
                    continue;
                }
                let start = literal.span().start();
                let mut text = StrBuf::new();
                write!(text, "{path}:{}:{} {literal}", start.line, start.column).or_fail()?;
                found.push(text.take());
            }
            TokenTree::Group(group) => {
                let mac = punct_is(back(1), '!');
                let inner = group.stream();
                if mac && ident_is(back(2), &PATHS) {
                    continue;
                }
                if group.delimiter() == Delimiter::Bracket
                    && (punct_is(back(1), '#') || (mac && punct_is(back(2), '#')))
                {
                    scan(path, inner, false, true, found)?;
                } else if (mac || attribute) && ident_is(back(usize::from(mac) + 1), &TEMPLATES) {
                    scan(path, inner, true, attribute, found)?;
                } else {
                    scan(path, inner, false, attribute, found)?;
                }
            }
            TokenTree::Ident(_) | TokenTree::Punct(_) => {}
        }
    }
    Ok(())
}

#[gtest]
fn gate_flags_planted_literals() -> Result<()> {
    let source = r#"
        const N: usize = 2;
        #[arg(long = "grade", help = "Grade", default_value = "9")]
        fn flags() {}
        #[error("cannot read {path}")]
        fn failure() {}
        fn planted(out: &mut StrBuf, ch: char) -> fmt::Result {
            let five = 5;
            let word = "x";
            let zero = 0;
            let one = 1;
            let text = include_str!("../assets/defaults.toml");
            tracing::error!("failed {five}");
            let dot = matches!(ch, '.' | '!');
            let field = out.0;
            write!(out, "{five}{word}{zero}{one}{dot}{text}{field}", 'e')
        }
    "#;
    let found = literals("planted.rs", source)?;
    verify_that!(found.len(), eq(9))
}

#[gtest]
fn src_has_no_literals() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::with_capacity(usize::MIN);
    rust_files(&root.join("src"), &mut files)?;
    files.sort();
    let mut found = Vec::with_capacity(usize::MIN);
    for file in &files {
        let source = Str::from_utf8(fs::read(file).or_fail()?).or_fail()?;
        let mut name = StrBuf::new();
        write!(name, "{}", file.strip_prefix(root).or_fail()?.display()).or_fail()?;
        found.extend(literals(name.as_str(), &source)?);
    }
    verify_that!(found, is_empty())
        .failure_message("move each value to a file in assets/defaults.toml.d")
}
