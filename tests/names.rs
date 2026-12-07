mod source;

use core::fmt::Write as _;
use core::str::FromStr as _;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{SettingsRepo, Str, StrBuf};
use proc_macro2::{TokenStream, TokenTree};

use source::rust_files;

fn named(source: &str) -> Result<Vec<Str>> {
    let quoted: BTreeSet<Str> = SettingsRepo::parsers()
        .iter()
        .map(|&(name, _text)| {
            let mut out = StrBuf::new();
            out.push('"');
            out.push_str(name);
            out.push('"');
            out.take()
        })
        .collect();
    let mut found = Vec::with_capacity(usize::MIN);
    strings(TokenStream::from_str(source).or_fail()?, &mut found)?;
    found.retain(|literal| quoted.contains(literal));
    Ok(found)
}

fn strings(tokens: TokenStream, found: &mut Vec<Str>) -> Result<()> {
    for tree in tokens {
        match tree {
            TokenTree::Group(group) => strings(group.stream(), found)?,
            TokenTree::Literal(literal) => {
                let mut out = StrBuf::new();
                write!(out, "{literal}").or_fail()?;
                found.push(out.take());
            }
            TokenTree::Ident(_) | TokenTree::Punct(_) => {}
        }
    }
    Ok(())
}

#[gtest]
fn gate_flags_a_planted_parser_name() -> Result<()> {
    verify_that!(
        named("fn pick() -> &'static str { if true { \"rust\" } else { \"rusty\" } }")?,
        elements_are![eq(&Str::from("\"rust\""))]
    )
}

#[gtest]
fn no_code_names_a_parser() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixtures = root.join("tests/fixtures");
    let mut files = vec![root.join("build.rs")];
    rust_files(&root.join("src"), &mut files)?;
    rust_files(&root.join("tests"), &mut files)?;
    let mut failed = Vec::with_capacity(usize::MIN);
    for path in files.iter().filter(|path| !path.starts_with(&fixtures)) {
        let source = Str::from_utf8(fs::read(path).or_fail()?).or_fail()?;
        for literal in named(&source)? {
            failed.push((Str::from(path.to_str().or_fail()?), literal));
        }
    }
    verify_that!(failed, is_empty())
}
