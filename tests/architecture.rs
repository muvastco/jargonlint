mod source;

use core::fmt::{Display, Write as _};
use core::str::FromStr as _;
use std::fs;
use std::path::{Path, PathBuf};

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

use source::rust_files;

const KINDS: [&str; 5] = ["enum", "struct", "trait", "type", "union"];

struct Items {
    impls: Vec<Str>,
    types: Vec<Str>,
}

fn impl_target(trees: &[TokenTree]) -> Result<Option<Str>> {
    let mut depth = 0_usize;
    let mut target = None;
    for tree in trees {
        match tree {
            TokenTree::Punct(punct) if punct.as_char() == '<' => depth += 1,
            TokenTree::Punct(punct) if punct.as_char() == '>' => depth = depth.saturating_sub(1),
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => break,
            TokenTree::Ident(ident) if depth == 0 && ident == "where" => break,
            TokenTree::Ident(ident) if depth == 0 && ident == "for" => target = None,
            TokenTree::Ident(ident) if depth == 0 => target = Some(text(ident)?),
            TokenTree::Punct(_)
            | TokenTree::Group(_)
            | TokenTree::Literal(_)
            | TokenTree::Ident(_) => {}
        }
    }
    Ok(target)
}

fn impls(trees: &[TokenTree], found: &mut Vec<Str>) -> Result<()> {
    for (at, tree) in trees.iter().enumerate() {
        let back = at.checked_sub(1).and_then(|before| trees.get(before));
        match tree {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                let inner: Vec<TokenTree> = group.stream().into_iter().collect();
                impls(&inner, found)?;
            }
            TokenTree::Ident(ident) if ident == "impl" && item_level(back) => {
                if let Some(rest) = trees.get(at + 1..) {
                    found.extend(impl_target(rest)?);
                }
            }
            TokenTree::Group(_)
            | TokenTree::Ident(_)
            | TokenTree::Punct(_)
            | TokenTree::Literal(_) => {}
        }
    }
    Ok(())
}

fn item_level(back: Option<&TokenTree>) -> bool {
    match back {
        None => true,
        Some(TokenTree::Punct(punct)) => punct.as_char() == ';',
        Some(TokenTree::Group(group)) => {
            matches!(group.delimiter(), Delimiter::Brace | Delimiter::Bracket)
        }
        Some(TokenTree::Ident(ident)) => ident == "unsafe",
        Some(TokenTree::Literal(_)) => false,
    }
}

fn items(source: &str) -> Result<Items> {
    let trees: Vec<TokenTree> = TokenStream::from_str(source)
        .or_fail()?
        .into_iter()
        .collect();
    let mut found = Items {
        impls: Vec::with_capacity(usize::MIN),
        types: Vec::with_capacity(usize::MIN),
    };
    impls(&trees, &mut found.impls)?;
    for (at, tree) in trees.iter().enumerate() {
        if let TokenTree::Ident(ident) = tree
            && KINDS.iter().any(|kind| ident == kind)
            && let Some(TokenTree::Ident(name)) = trees.get(at + 1)
        {
            found.types.push(text(name)?);
        }
    }
    Ok(found)
}

fn snake(name: &str) -> Str {
    let chars: Vec<char> = name.chars().collect();
    let mut out = StrBuf::new();
    for (at, ch) in chars.iter().enumerate() {
        let back = at.checked_sub(1).and_then(|before| chars.get(before));
        let next = chars.get(at + 1);
        let word_start = back.is_some_and(|prev| !prev.is_uppercase())
            || back.is_some() && next.is_some_and(|after| after.is_lowercase());
        if ch.is_uppercase() && word_start {
            out.push('_');
        }
        ch.to_lowercase().for_each(|lower| out.push(lower));
    }
    out.take()
}

fn sources() -> Result<Vec<(PathBuf, Str)>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::with_capacity(usize::MIN);
    rust_files(&root.join("src"), &mut files)?;
    files.sort();
    let mut out = Vec::with_capacity(usize::MIN);
    for file in files {
        let source = Str::from_utf8(fs::read(&file).or_fail()?).or_fail()?;
        out.push((file.strip_prefix(root).or_fail()?.to_path_buf(), source));
    }
    Ok(out)
}

fn text(value: impl Display) -> Result<Str> {
    let mut out = StrBuf::new();
    write!(out, "{value}").or_fail()?;
    Ok(out.take())
}

fn type_problems(path: &Path, source: &str) -> Result<Vec<Str>> {
    let found = items(source)?;
    let stem = path.file_stem().or_fail()?.to_string_lossy();
    let mut problems = Vec::with_capacity(usize::MIN);
    if let [_, _, ..] = found.types.as_slice() {
        let names = found.types.iter().map(Str::as_ref).collect::<Vec<&str>>();
        problems.push(text(format_args!("{}: types {names:?}", path.display()))?);
    }
    for name in &found.types {
        let want = snake(name);
        if want.as_ref() != stem {
            problems.push(text(format_args!(
                "{}: {name} belongs in {want}.rs",
                path.display()
            ))?);
        }
    }
    for target in &found.impls {
        if !found.types.contains(target) {
            problems.push(text(format_args!(
                "{}: impl {target} is not beside {target}",
                path.display()
            ))?);
        }
    }
    Ok(problems)
}

#[gtest]
fn gate_flags_planted_model_impl() -> Result<()> {
    let found = items("pub struct Plain; impl Plain {} const _: () = { impl Plain {} };")?;
    let impls = found.impls.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(impls, elements_are![eq(&"Plain"), eq(&"Plain")])
}

#[gtest]
fn gate_flags_planted_types() -> Result<()> {
    let source = "
        pub struct Planted(u8);
        enum Other {}
        impl Planted {
            type Output = u8;
            fn iter(&self) -> impl Iterator<Item = u8> { [self.0].into_iter() }
        }
        #[derive(Debug)]
        impl<'a> From<&'a str> for crate::model::Away<'a> {}
        unsafe impl Send for Planted {}
        fn helper() { impl Hidden {} }
        pub struct HTTPServer;
    ";
    let problems = type_problems(Path::new("src/planted.rs"), source)?;
    let lines = problems.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(
        lines,
        elements_are![
            contains_substring("types [\"Planted\", \"Other\", \"HTTPServer\"]"),
            contains_substring("Other belongs in other.rs"),
            contains_substring("HTTPServer belongs in http_server.rs"),
            contains_substring("impl Away is not beside Away"),
            contains_substring("impl Hidden is not beside Hidden"),
        ]
    )
}

#[gtest]
fn impl_beside_type_and_one_type_per_file() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources()? {
        problems.extend(type_problems(&path, &source)?);
    }
    verify_that!(problems, is_empty())
        .failure_message("give each type its own file, named for it, with its impls")
}

#[gtest]
fn model_pure() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources()? {
        if path.starts_with("src/model") && !items(&source)?.impls.is_empty() {
            problems.push(path);
        }
    }
    verify_that!(problems, is_empty())
        .failure_message("src/model holds data only: move each impl to shared or domain")
}
