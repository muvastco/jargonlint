mod source;

use core::fmt::{Display, Write as _};
use core::str::FromStr as _;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

use source::rust_files;

const IO: [&str; 9] = [
    "ignore::DirEntry",
    "ignore::Walk",
    "ignore::WalkBuilder",
    "ignore::WalkParallel",
    "ignore::WalkState",
    "std::env",
    "std::fs",
    "std::io",
    "std::net",
];
const IO_CRATES: [&str; 2] = ["tracing", "tracing_subscriber"];
const IO_HOME: &str = "src/repo/io";
const IO_METHODS: [&str; 10] = [
    "canonicalize",
    "exists",
    "is_dir",
    "is_file",
    "is_symlink",
    "metadata",
    "read_dir",
    "read_link",
    "symlink_metadata",
    "try_exists",
];
const IO_SHOWN: &str = "show_from";
const KINDS: [&str; 5] = ["enum", "struct", "trait", "type", "union"];
const LAYERS: [(&str, &[&str]); 6] = [
    ("controller", &["controller", "shared", "service", "model"]),
    ("domain", &["domain", "shared", "model"]),
    ("model", &["model", "shared"]),
    ("repo", &["repo", "shared", "model"]),
    ("service", &["service", "shared", "domain", "model", "repo"]),
    ("shared", &["shared", "model"]),
];
const STD: [&str; 3] = ["std", "core", "alloc"];

struct Head {
    name: Str,
    next: Str,
}

struct Items {
    impls: Vec<Str>,
    types: Vec<Str>,
}

fn crates() -> Result<Vec<Str>> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let table: toml::Table = Str::from_utf8(fs::read(manifest).or_fail()?)
        .or_fail()?
        .parse()
        .or_fail()?;
    let deps = table
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .or_fail()?;
    Ok(deps
        .keys()
        .map(|name| {
            let mut out = StrBuf::new();
            name.chars()
                .for_each(|ch| out.push(if ch == '-' { '_' } else { ch }));
            out.take()
        })
        .collect())
}

fn flat(stream: TokenStream, out: &mut Vec<TokenTree>) {
    for tree in stream {
        let inner = match &tree {
            TokenTree::Group(group) => Some(group.stream()),
            TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => None,
        };
        out.push(tree);
        if let Some(inner) = inner {
            flat(inner, out);
        }
    }
}

fn flat_source(source: &str) -> Result<Vec<TokenTree>> {
    let mut trees = Vec::with_capacity(usize::MIN);
    flat(TokenStream::from_str(source).or_fail()?, &mut trees);
    Ok(trees)
}

fn has_inline_test(source: &str) -> Result<bool> {
    let trees = flat_source(source)?;
    for (at, tree) in trees.iter().enumerate() {
        if !punct_is(Some(tree), '#') {
            continue;
        }
        let skip = usize::from(punct_is(trees.get(at + 1), '!'));
        if let Some(TokenTree::Group(group)) = trees.get(at + 1 + skip)
            && group.delimiter() == Delimiter::Bracket
        {
            let mut inner = Vec::with_capacity(usize::MIN);
            flat(group.stream(), &mut inner);
            let named = |name: &str| matches!(inner.first(), Some(TokenTree::Ident(ident)) if ident == name);
            let test = inner
                .iter()
                .any(|token| matches!(token, TokenTree::Ident(ident) if ident == "test"));
            if named("test") || (named("cfg") || named("cfg_attr")) && test {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn heads(source: &str) -> Result<Vec<Head>> {
    let trees = flat_source(source)?;
    let mut found = Vec::with_capacity(usize::MIN);
    for (at, tree) in trees.iter().enumerate() {
        let back = at.checked_sub(1).and_then(|before| trees.get(before));
        let mark = at.checked_sub(2).and_then(|before| trees.get(before));
        let part = at.checked_sub(3).and_then(|before| trees.get(before));
        let root = punct_is(mark, ':')
            && mark.zip(part).is_none_or(|(mark, part)| {
                !(matches!(part, TokenTree::Ident(_)) || punct_is(Some(part), '>'))
                    || part.span().end() != mark.span().start()
            });
        match tree {
            TokenTree::Ident(ident)
                if (!punct_is(back, ':') || root)
                    && punct_is(trees.get(at + 1), ':')
                    && punct_is(trees.get(at + 2), ':') =>
            {
                let next = match trees.get(at + 3) {
                    Some(next) => text(next)?,
                    None => Str::from(""),
                };
                found.push(Head {
                    name: text(ident)?,
                    next,
                });
            }
            TokenTree::Group(_)
            | TokenTree::Ident(_)
            | TokenTree::Punct(_)
            | TokenTree::Literal(_) => {}
        }
    }
    Ok(found)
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

fn io_problems(path: &Path, source: &str) -> Result<Vec<Str>> {
    let mut problems = Vec::with_capacity(usize::MIN);
    if path.starts_with(IO_HOME) {
        return Ok(problems);
    }
    for head in heads(source)? {
        let named = text(format_args!("{}::{}", head.name, head.next))?;
        let io = named.starts_with("std::{")
            || named.starts_with("ignore::{")
            || IO.contains(&named.as_ref())
            || IO_CRATES.contains(&head.name.as_ref());
        if io {
            problems.push(text(format_args!("{}: {named}", path.display()))?);
        }
    }
    let trees = flat_source(source)?;
    for (at, tree) in trees.iter().enumerate() {
        let TokenTree::Ident(ident) = tree else {
            continue;
        };
        let name = text(ident)?;
        let back = at.checked_sub(1).and_then(|before| trees.get(before));
        let call = punct_is(back, '.') && IO_METHODS.contains(&name.as_ref())
            || punct_is(back, ':') && name.as_ref() == IO_SHOWN;
        let spawn = name.as_ref() == "process"
            && punct_is(trees.get(at + 1), ':')
            && match trees.get(at + 3) {
                Some(TokenTree::Ident(next)) => next == "Command",
                Some(TokenTree::Group(_)) => true,
                Some(TokenTree::Punct(_) | TokenTree::Literal(_)) | None => false,
            };
        if call || spawn {
            problems.push(text(format_args!("{}: {name}", path.display()))?);
        }
    }
    Ok(problems)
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

fn layer_problems(path: &Path, source: &str) -> Result<Vec<Str>> {
    let rest = path.strip_prefix("src").or_fail()?;
    let top = rest.components().count() == 1;
    let layer = rest.components().next().or_fail()?.as_os_str();
    let uses = LAYERS
        .iter()
        .find(|&&(name, _)| layer == name)
        .map(|&(_, uses)| uses);
    let mut problems = Vec::with_capacity(usize::MIN);
    for head in heads(source)? {
        let next: &str = head.next.as_ref();
        let bad = match head.name.as_ref() {
            "crate" => {
                !top && (next.starts_with('{') || next.starts_with(char::is_uppercase))
                    || next.starts_with(char::is_lowercase)
                        && uses.is_some_and(|uses| !uses.contains(&next))
            }
            "super" => !top && next == "super",
            _ => false,
        };
        if bad {
            problems.push(text(format_args!(
                "{}: {}::{next}",
                path.display(),
                head.name
            ))?);
        }
    }
    Ok(problems)
}

fn place_problems(path: &Path, source: &str) -> Result<Vec<Str>> {
    let trees: Vec<TokenTree> = TokenStream::from_str(source)
        .or_fail()?
        .into_iter()
        .collect();
    let inside = |dirs: &[&str]| dirs.iter().any(|dir| path.starts_with(dir));
    let home = inside(&["src/model/kind"]);
    let layer = inside(&["src/repo", "src/service", "src/controller"]);
    let mut problems = Vec::with_capacity(usize::MIN);
    for (at, tree) in trees.iter().enumerate() {
        let (TokenTree::Ident(kind), Some(TokenTree::Ident(name))) = (tree, trees.get(at + 1))
        else {
            continue;
        };
        let unit = punct_is(trees.get(at + 2), ';');
        let bad = match text(kind)?.as_ref() {
            "enum" => !home,
            "struct" => home || layer && !unit,
            _ => false,
        };
        if bad {
            problems.push(text(format_args!("{}: {kind} {name}", path.display()))?);
        }
    }
    Ok(problems)
}

fn pub_use_problems(path: &Path, source: &str) -> Result<Vec<Str>> {
    let trees: Vec<TokenTree> = TokenStream::from_str(source)
        .or_fail()?
        .into_iter()
        .collect();
    let named = |at: Option<usize>, name: &str| matches!(at.and_then(|at| trees.get(at)), Some(TokenTree::Ident(ident)) if ident == name);
    let mut problems = Vec::with_capacity(usize::MIN);
    for at in 0..trees.len() {
        let scoped = matches!(
            at.checked_sub(1).and_then(|back| trees.get(back)),
            Some(TokenTree::Group(_))
        );
        let public = named(at.checked_sub(1), "pub") || scoped && named(at.checked_sub(2), "pub");
        let io = Path::new(IO_HOME)
            .file_name()
            .and_then(OsStr::to_str)
            .or_fail()?;
        if public && named(Some(at), "use") && named(at.checked_add(1), io) {
            problems.push(text(format_args!("{}: pub use io", path.display()))?);
        }
        if public && named(Some(at), "mod") && named(at.checked_add(1), io) {
            problems.push(text(format_args!("{}: pub mod io", path.display()))?);
        }
        if public && named(Some(at), "use") && named(at.checked_add(1), "crate") {
            let from = trees.get(at + 4).or_fail()?;
            problems.push(text(format_args!(
                "{}: pub use crate::{from}",
                path.display()
            ))?);
        }
    }
    Ok(problems)
}

fn punct_is(tree: Option<&TokenTree>, ch: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(punct)) if punct.as_char() == ch)
}

fn shared_problems(sources: &[(PathBuf, Str)], crates: &[Str]) -> Result<Vec<Str>> {
    let mut problems = Vec::with_capacity(usize::MIN);
    let mut places: BTreeMap<&str, BTreeSet<&Path>> = BTreeMap::new();
    for (path, source) in sources {
        let shared = path.starts_with("src/shared") || path.starts_with(IO_HOME);
        for head in heads(source)? {
            let outside = crates.iter().any(|name| name == &head.name);
            let std = STD.iter().any(|&name| head.name.as_ref() == name);
            if shared && outside {
                let name = crates.iter().find(|name| *name == &head.name).or_fail()?;
                places
                    .entry(name.as_ref())
                    .or_default()
                    .extend([path.as_path()]);
            }
            if !shared && (outside || std) {
                problems.push(text(format_args!("{}: {}::", path.display(), head.name))?);
            }
        }
    }
    for (name, files) in places {
        let jobs: BTreeSet<&str> = files
            .iter()
            .filter_map(|file| file.file_stem()?.to_str()?.rsplit('_').next())
            .collect();
        if let [_, _, ..] = jobs.iter().collect::<Vec<_>>().as_slice() {
            problems.push(text(format_args!(
                "{name} is named in files with more than one job: {files:?}"
            ))?);
        }
    }
    Ok(problems)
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
    sources_in(&["src"])
}

fn sources_in(dirs: &[&str]) -> Result<Vec<(PathBuf, Str)>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::with_capacity(usize::MIN);
    for dir in dirs {
        let path = root.join(dir);
        if path.is_dir() {
            rust_files(&path, &mut files)?;
        } else {
            files.push(path);
        }
    }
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
        .failure_message("give each type its own file, named for the type, with its impls")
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

#[gtest]
fn crates_and_std_only_in_shared() -> Result<()> {
    let problems = shared_problems(&sources()?, &crates()?)?;
    verify_that!(problems, is_empty()).failure_message(
        "outside crates, std, core and alloc go in src/shared/<job>.rs, or in src/repo/io/<job>.rs when the code uses a file or a stream; name the file for the job and not the crate, and keep each crate in files of one job (one file, or files that share a _job suffix); other layers use shared types like Map, Set and FilePath, and rules of the tool go in src/domain",
    )
}

#[gtest]
fn gate_flags_planted_inline_tests() -> Result<()> {
    let hits = [
        "#[test] fn one() {}",
        "#[cfg(test)] mod two {}",
        "#![cfg_attr(not(test), deny(x))]",
        "#[derive(Debug)] struct Kept; #[doc = \"test\"] fn kept() {}",
    ]
    .map(has_inline_test);
    verify_that!(
        hits.into_iter().collect::<Result<Vec<bool>>>()?,
        elements_are![eq(&true), eq(&true), eq(&true), eq(&false)]
    )
}

#[gtest]
fn gate_flags_planted_io() -> Result<()> {
    let source = "use std::fs; use std::{path, io}; use std::path::Path; fn f() { std::env::args(); tracing::info!(); ::std::net::lookup(); core::mem::take(); }";
    let planted = "use ignore::{Error, Walk}; use ignore::overrides::Override; use std::process::{Command}; use std::process::ExitCode; fn f(path: FilePath) { ignore::WalkBuilder::new(); path.0.exists(); FileRepo::exists(&path); path.0.is_symlink(); FilePath::show_from(path.0); std::process::Command::new(); } fn show_from() {}";
    let found = io_problems(Path::new("src/domain/planted.rs"), planted)?;
    verify_that!(
        found.iter().map(Str::as_ref).collect::<Vec<&str>>(),
        elements_are![
            starts_with("src/domain/planted.rs: ignore::{"),
            ends_with("ignore::WalkBuilder"),
            ends_with(": process"),
            ends_with(": exists"),
            ends_with(": is_symlink"),
            ends_with(": show_from"),
            ends_with(": process"),
        ]
    )?;
    let problems = io_problems(Path::new("src/shared/planted.rs"), source)?;
    let lines = problems.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(
        lines,
        elements_are![
            ends_with("std::fs"),
            starts_with("src/shared/planted.rs: std::{"),
            ends_with("std::env"),
            ends_with("tracing::info"),
            ends_with("std::net"),
        ]
    )?;
    verify_that!(
        io_problems(Path::new("src/repo/io/planted.rs"), source)?,
        is_empty()
    )
}

#[gtest]
fn gate_flags_planted_layers() -> Result<()> {
    let source = "
        use crate::model::Kept;
        use crate::service::Away;
        use crate::{model, shared};
        use crate::Plain;
        use super::super::Up;
    ";
    let problems = layer_problems(Path::new("src/domain/planted.rs"), source)?;
    let top = layer_problems(
        Path::new("src/lib.rs"),
        "pub use crate::Plain; use crate::{a};",
    )?;
    let lines = problems.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(top, is_empty())?;
    verify_that!(
        lines,
        elements_are![
            ends_with("crate::service"),
            contains_substring("crate::{"),
            ends_with("crate::Plain"),
            ends_with("super::super"),
        ]
    )
}

#[gtest]
fn gate_flags_planted_places() -> Result<()> {
    let cases = [
        ("src/model/record/planted.rs", "pub enum Planted {}"),
        ("src/shared/planted.rs", "pub(crate) enum Planted {}"),
        (
            "src/model/kind/planted.rs",
            "pub enum Kept {} struct Planted;",
        ),
        (
            "src/service/planted.rs",
            "pub struct Kept; pub struct Planted { a: u8 }",
        ),
        ("src/repo/planted.rs", "enum Planted {}"),
    ];
    let mut lines = Vec::with_capacity(cases.len());
    for (path, source) in cases {
        lines.extend(place_problems(Path::new(path), source)?);
    }
    let lines = lines.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(
        lines,
        elements_are![
            ends_with("record/planted.rs: enum Planted"),
            ends_with("shared/planted.rs: enum Planted"),
            ends_with("kind/planted.rs: struct Planted"),
            ends_with("service/planted.rs: struct Planted"),
            ends_with("repo/planted.rs: enum Planted"),
        ]
    )
}

#[gtest]
fn gate_flags_planted_pub_uses() -> Result<()> {
    let source = "
        mod child;
        pub use child::Kept;
        use crate::shared::Kept;
        pub use crate::shared::{Away, Gone};
        pub(crate) use crate::model::Away;
        pub(in crate::model) use crate::repo::Away;
        mod io;
        use io::Kept;
        pub(crate) use io::Away;
        pub mod io;
        pub(crate) mod io;
    ";
    let problems = pub_use_problems(Path::new("src/model/mod.rs"), source)?;
    let lines = problems.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(
        lines,
        elements_are![
            ends_with("pub use crate::shared"),
            ends_with("pub use crate::model"),
            ends_with("pub use crate::repo"),
            ends_with("pub use io"),
            ends_with("pub mod io"),
            ends_with("pub mod io"),
        ]
    )
}

#[gtest]
fn gate_flags_planted_shared() -> Result<()> {
    let sources = [
        (
            "src/domain/planted.rs",
            "use serde::Kept; use ::std::fmt; fn f(x: &mut ::core::X) { std::mem::take(); a::alloc::b(); Vec::<u8>::core::c(); let y: Vec<::alloc::Z> = &::std::q; }",
        ),
        (
            "src/model/planted.rs",
            "use std::fmt; fn g() { core::mem::drop(1); }",
        ),
        ("src/shared/a_json.rs", "fn h() { serde::x(); }"),
        ("src/shared/b_toml.rs", "fn i() { serde::y(); }"),
        (
            "src/shared/c_json.rs",
            "fn j() { ::serde::z(); self::serde::z(); }",
        ),
    ]
    .map(|(path, source)| (PathBuf::from(path), Str::from(source)));
    let problems = shared_problems(&sources, &[Str::from("serde")])?;
    let lines = problems.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(
        lines,
        elements_are![
            ends_with("domain/planted.rs: serde::"),
            ends_with("domain/planted.rs: std::"),
            ends_with("domain/planted.rs: core::"),
            ends_with("domain/planted.rs: std::"),
            ends_with("domain/planted.rs: alloc::"),
            ends_with("domain/planted.rs: std::"),
            ends_with("model/planted.rs: std::"),
            ends_with("model/planted.rs: core::"),
            starts_with("serde is named in files with more than one job"),
        ]
    )
}

#[gtest]
fn io_only_in_repo_io() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources()? {
        problems.extend(io_problems(&path, &source)?);
    }
    verify_that!(problems, is_empty()).failure_message(
        "put file, stream and log code in src/repo/io: std::fs, std::io, std::net, std::env, std::process::Command, tracing, each ignore walk type, and each Path method that opens a file or folder, like exists; write each std and ignore path out, with no use std::{..} group; other layers call a repo type like FileRepo or ConsoleRepo",
    )
}

#[gtest]
fn layers_use_only_layers_below() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources()? {
        problems.extend(layer_problems(&path, &source)?);
    }
    verify_that!(problems, is_empty()).failure_message(
        "name the module in each crate path; each layer uses shared; shared and domain use model; repo uses shared and model; service uses shared, domain, model and repo; controller uses shared, service and model",
    )
}

#[gtest]
fn pub_use_names_child_modules_only() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources()? {
        problems.extend(pub_use_problems(&path, &source)?);
    }
    verify_that!(problems, is_empty()).failure_message(
        "a pub use names a child module only, and never the io module, which stays a private mod: use each type from the layer that holds the type, like crate::shared::Str, and use src/repo/io through a repo type",
    )
}

#[gtest]
fn str_types_in_place_of_the_std_string() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources_in(&["benches", "build.rs", "examples", "src", "tests"])? {
        let named = flat_source(&source)?
            .iter()
            .any(|tree| matches!(tree, TokenTree::Ident(ident) if ident == "String"));
        if named && !path.starts_with("src/shared") {
            problems.push(path);
        }
    }
    verify_that!(problems, is_empty())
        .failure_message("use Str or StrBuf; String is only for the Str and StrBuf types")
}

#[gtest]
fn tests_only_in_tests_dir() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources_in(&["benches", "build.rs", "examples", "src"])? {
        if has_inline_test(&source)? {
            problems.push(path);
        }
    }
    verify_that!(problems, is_empty()).failure_message("move the tests above into tests/")
}

#[gtest]
fn types_in_their_place() -> Result<()> {
    let mut problems = Vec::with_capacity(usize::MIN);
    for (path, source) in sources()? {
        problems.extend(place_problems(&path, &source)?);
    }
    verify_that!(problems, is_empty()).failure_message(
        "enums go only in src/model/kind; src/repo, src/service and src/controller may hold one unit struct per file",
    )
}
