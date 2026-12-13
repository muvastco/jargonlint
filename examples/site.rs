use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jargonlint::{Str, StrBuf};
use regex::{Captures, Regex};

const CACHED: &str = "assets";
const DEV: &str = "dev";
const DIST: &str = "dist";
const FILE_LINK: &str = r##"(href|src)="([^"/#:][^"#:]*)""##;
const PAGE: &str = "html";
const PAGE_LINK: &str = r#"href="(/[^"/#]*(?:/[^"/#]+)*)(#[^"]*)?""#;
const SUM_START: u64 = 0xcbf2_9ce4_8422_2325;
const SUM_STEP: u64 = 0x0100_0000_01b3;
const UP: &str = "../";

struct File {
    bytes: Vec<u8>,
    name: Str,
}

fn add(files: &mut Vec<File>, from: &Path, name: &str) -> Option<()> {
    files.push(File {
        bytes: fs::read(from).ok()?,
        name: Str::from(name),
    });
    Some(())
}

fn dev(files: Vec<File>) -> Option<Vec<File>> {
    let link = Regex::new(PAGE_LINK).ok()?;
    files
        .into_iter()
        .map(|file| {
            if !is_page(&file.name) {
                return Some(file);
            }
            let mut up = StrBuf::new();
            for _dir in file.name.matches('/') {
                up.push_str(UP);
            }
            let text = Str::from_utf8(file.bytes).ok()?;
            let out = link.replace_all(&text, |found: &Captures<'_>| {
                let mut href = StrBuf::new();
                let target = found.get(1).map_or("", |url| url.as_str());
                let part = found.get(2).map_or("", |part| part.as_str());
                let page = if target == "/" { "/index" } else { target };
                let _written = write!(
                    href,
                    "href=\"{}{}.{PAGE}{part}\"",
                    up.as_str(),
                    page.get(1..).map_or("", |rest| rest)
                );
                href.take().0
            });
            Some(File {
                bytes: out.into_owned().into_bytes(),
                name: file.name,
            })
        })
        .collect()
}

fn dist(files: Vec<File>) -> Option<Vec<File>> {
    let mut renamed: BTreeMap<Str, Str> = BTreeMap::new();
    let mut out = Vec::with_capacity(files.len());
    let mut pages = Vec::with_capacity(files.len());
    for file in files {
        let path = Path::new(file.name.as_ref());
        let (Some(stem), Some(end)) = (
            path.file_stem().and_then(|stem| stem.to_str()),
            path.extension().and_then(|end| end.to_str()),
        ) else {
            out.push(file);
            continue;
        };
        if end == PAGE {
            pages.push(file);
            continue;
        }
        if !matches!(end, "css" | "js" | "svg") {
            out.push(file);
            continue;
        }
        let sum = file.bytes.iter().fold(SUM_START, |sum, byte| {
            (sum ^ u64::from(*byte)).wrapping_mul(SUM_STEP)
        });
        let mut name = StrBuf::new();
        write!(name, "{CACHED}/{stem}.{sum:016x}.{end}").ok()?;
        let name = name.take();
        out.push(File {
            bytes: file.bytes,
            name: Str::from(name.as_ref()),
        });
        let _old = renamed.insert(file.name, name);
    }
    let link = Regex::new(FILE_LINK).ok()?;
    for page in pages {
        let text = Str::from_utf8(page.bytes).ok()?;
        let mut missing = false;
        let text_out = link.replace_all(&text, |found: &Captures<'_>| {
            let attr = found.get(1).map_or("", |attr| attr.as_str());
            let target = found.get(2).map_or("", |target| target.as_str());
            let mut href = StrBuf::new();
            match renamed.get(&target_file(&page.name, target)) {
                Some(name) => {
                    let _written = write!(href, "{attr}=\"/{name}\"");
                }
                None => missing = true,
            }
            href.take().0
        });
        if missing {
            let _done = writeln!(io::stderr(), "site: {}: a link has no file", page.name);
            return None;
        }
        out.push(File {
            bytes: text_out.into_owned().into_bytes(),
            name: page.name,
        });
    }
    Some(out)
}

fn files(root: &Path) -> Option<Vec<File>> {
    let mut files = Vec::with_capacity(32);
    walk(&root.join("site/public"), "", &mut files)?;
    add(&mut files, &root.join("assets/icon.svg"), "icon.svg")?;
    for entry in fs::read_dir(root.join("assets/img")).ok()? {
        let path = entry.ok()?.path();
        let mut name = StrBuf::new();
        write!(name, "img/{}", path.file_name()?.to_str()?).ok()?;
        add(&mut files, &path, name.as_str())?;
    }
    Some(files)
}

fn is_page(name: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()) == Some(PAGE)
}

fn main() -> ExitCode {
    let done = run(env::args().nth(1).as_deref());
    if done.is_some() {
        ExitCode::SUCCESS
    } else {
        let _done = writeln!(io::stderr(), "run: cargo run --example site -- dist|dev");
        ExitCode::FAILURE
    }
}

fn run(kind: Option<&str>) -> Option<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let all = files(root)?;
    let (built, dir) = match kind? {
        DIST => (dist(all)?, DIST),
        DEV => (dev(all)?, DEV),
        _ => return None,
    };
    let out: PathBuf = root.join("site").join(dir);
    if out.exists() {
        fs::remove_dir_all(&out).ok()?;
    }
    for file in built {
        let path = out.join(file.name.as_ref());
        fs::create_dir_all(path.parent()?).ok()?;
        fs::write(path, file.bytes).ok()?;
    }
    writeln!(io::stdout(), "{}", out.join("index.html").display()).ok()
}

fn target_file(page: &str, target: &str) -> Str {
    let mut parts: Vec<&str> = page.split('/').collect();
    let _page = parts.pop();
    for part in target.split('/') {
        match part {
            ".." => {
                let _up = parts.pop();
            }
            "." => {}
            _ => parts.push(part),
        }
    }
    let mut out = StrBuf::new();
    for (index, part) in parts.into_iter().enumerate() {
        if index > 0 {
            out.push('/');
        }
        out.push_str(part);
    }
    out.take()
}

fn walk(dir: &Path, prefix: &str, files: &mut Vec<File>) -> Option<()> {
    for entry in fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        let mut name = StrBuf::new();
        write!(name, "{prefix}{}", path.file_name()?.to_str()?).ok()?;
        if path.is_dir() {
            name.push('/');
            walk(&path, name.as_str(), files)?;
        } else {
            add(files, &path, name.as_str())?;
        }
    }
    Some(())
}
