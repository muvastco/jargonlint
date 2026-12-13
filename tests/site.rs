mod snapshot;

use core::fmt::Write as _;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{SettingsRepo, Str, StrBuf};
use regex::Regex;
use toml::{Table, Value};

use snapshot::{check, ends, path, read};

const HOME: &str = "index.html";
const LINE: usize = 50;
const SITE: &str = "https://jargonlint.com";

struct Page {
    article: bool,
    file: Str,
    nav: Str,
    url: Str,
}

fn escape(text: &str) -> StrBuf {
    let mut out = StrBuf::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn file_types(ends: &BTreeMap<&str, BTreeSet<Str>>) -> StrBuf {
    let all: BTreeSet<&Str> = ends.values().flatten().collect();
    let mut out = StrBuf::new();
    let (mut group, mut width) = (None, 0);
    for end in all {
        let first = end.chars().next();
        let text = escape(end);
        if group.is_none() {
            group = first;
        } else if first != group {
            out.push_str("\n\n");
            (group, width) = (first, 0);
        } else if width + 1 + text.as_str().len() > LINE {
            out.push('\n');
            width = 0;
        } else {
            out.push(' ');
            width += 1;
        }
        out.push_str(text.as_str());
        width += text.as_str().len();
    }
    out
}

fn fill(text: &str, name: &str, body: &str) -> Result<StrBuf> {
    let mut pattern = StrBuf::new();
    write!(
        pattern,
        r"(?m)^([ \t]*)([^\n]*?<!-- gen:{name} -->)(\n?)(?s:.*?)(<!-- /gen -->)"
    )
    .or_fail()?;
    let region = Regex::new(pattern.as_str()).or_fail()?;
    let mut out = StrBuf::new();
    let mut last = 0;
    for found in region.captures_iter(text) {
        let (all, indent, open, block, close) = (
            found.get(0).or_fail()?,
            found.get(1).or_fail()?.as_str(),
            found.get(2).or_fail()?.as_str(),
            found.get(3).or_fail()?.as_str(),
            found.get(4).or_fail()?.as_str(),
        );
        out.push_str(text.get(last..all.start()).or_fail()?);
        write!(out, "{indent}{open}").or_fail()?;
        if block.is_empty() {
            out.push_str(body);
        } else {
            writeln!(out).or_fail()?;
            for line in body.lines() {
                writeln!(out, "{indent}{line}").or_fail()?;
            }
            out.push_str(indent);
        }
        out.push_str(close);
        last = all.end();
    }
    verify_that!(last, gt(0)).or_fail()?;
    out.push_str(text.get(last..).or_fail()?);
    Ok(out)
}

fn html_files(dir: &Path, root: &Path, files: &mut BTreeSet<Str>) -> Result<()> {
    for entry in fs::read_dir(dir).or_fail()? {
        let file = entry.or_fail()?.path();
        if file.is_dir() {
            html_files(&file, root, files)?;
        }
        if file.extension() == Path::new(HOME).extension() {
            let _added = files.insert(Str::from(
                file.strip_prefix(root).or_fail()?.to_str().or_fail()?,
            ));
        }
    }
    Ok(())
}

fn nav(pages: &[Page], current: &Page) -> Result<StrBuf> {
    let mut out = StrBuf::new();
    writeln!(out, "<ul>").or_fail()?;
    let mut links = pages
        .iter()
        .filter(|page| page.url.as_ref() != "/" && page.url.split('/').count() == 2)
        .peekable();
    while let Some(page) = links.next() {
        let mark = if page.file == current.file {
            " aria-current=\"page\""
        } else if parent(page) == parent(current) {
            " aria-current=\"true\""
        } else {
            ""
        };
        let dot = if links.peek().is_some() {
            "<span class=\"dot\"></span>"
        } else {
            ""
        };
        writeln!(
            out,
            "  <li><a href=\"{}\"{mark}>{}</a>{dot}</li>",
            page.url,
            escape(&page.nav).as_str()
        )
        .or_fail()?;
    }
    writeln!(out, "</ul>").or_fail()?;
    Ok(out)
}

fn pages() -> Result<Vec<Page>> {
    let table: Table = toml::from_str(&read(&path("site/pages.toml"))?).or_fail()?;
    let field = |page: &Value, key: &str| {
        page.get(key)
            .and_then(Value::as_str)
            .map(Str::from)
            .or_fail()
    };
    table
        .get("pages")
        .and_then(Value::as_array)
        .or_fail()?
        .iter()
        .map(|page| {
            Ok(Page {
                article: page.get("article").and_then(Value::as_bool) == Some(true),
                file: field(page, "file")?,
                nav: field(page, "nav")?,
                url: field(page, "url")?,
            })
        })
        .collect()
}

fn parent(page: &Page) -> Option<&str> {
    page.url.split('/').nth(1)
}

fn section(pages: &[&Page], current: &Page) -> Result<StrBuf> {
    let mut out = StrBuf::new();
    writeln!(out, "<ul class=\"contents section\">").or_fail()?;
    for page in pages {
        let mark = if page.file == current.file {
            " aria-current=\"page\""
        } else {
            ""
        };
        writeln!(
            out,
            "  <li><a href=\"{}\"{mark}>{}</a></li>",
            page.url,
            escape(&page.nav).as_str()
        )
        .or_fail()?;
    }
    writeln!(out, "</ul>").or_fail()?;
    Ok(out)
}

fn sitemap(pages: &[Page]) -> Result<StrBuf> {
    let mut out = StrBuf::new();
    writeln!(out, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>").or_fail()?;
    writeln!(
        out,
        "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">"
    )
    .or_fail()?;
    for page in pages {
        writeln!(out, "  <url><loc>{SITE}{}</loc></url>", page.url).or_fail()?;
    }
    writeln!(out, "</urlset>").or_fail()?;
    Ok(out)
}

#[gtest]
fn fill_writes_the_body_in_each_region() -> Result<()> {
    let text = "<p>v<!-- gen:parsers -->0<!-- /gen --></p>\n  <nav>\n  <!-- gen:nav -->\n  <!-- /gen -->\n  </nav>\n";
    let inline = fill(text, "parsers", "1\n2")?;
    let block = fill(inline.as_str(), "nav", "<ul>\n</ul>\n")?;
    verify_that!(
        block.as_str(),
        eq(
            "<p>v<!-- gen:parsers -->1\n2<!-- /gen --></p>\n  <nav>\n  <!-- gen:nav -->\n  <ul>\n  </ul>\n  <!-- /gen -->\n  </nav>\n"
        )
    )
}

#[gtest]
fn fill_fails_on_a_missing_region() -> Result<()> {
    verify_that!(fill("<p></p>", "nav", "x"), err(anything()))
}

#[gtest]
fn site_pages_match_the_crate() -> Result<()> {
    let found = ends()?;
    let all = pages()?;
    let mut parsers = StrBuf::new();
    write!(parsers, "{}", found.len()).or_fail()?;
    for page in &all {
        let mut name = StrBuf::new();
        write!(name, "site/public/{}", page.file).or_fail()?;
        let file = path(name.as_str());
        let mut text = fill(&read(&file)?, "nav", nav(&all, page)?.as_str())?;
        let group: Vec<&Page> = all
            .iter()
            .filter(|other| {
                parent(other) == parent(page) && (!other.article || other.file == page.file)
            })
            .collect();
        if group.len() > 1 {
            text = fill(text.as_str(), "section", section(&group, page)?.as_str())?;
        }
        if text.as_str().contains("<!-- gen:parsers -->") {
            text = fill(text.as_str(), "parsers", parsers.as_str())?;
        }
        if text.as_str().contains("<!-- gen:file-types -->") {
            text = fill(text.as_str(), "file-types", file_types(&found).as_str())?;
        }
        check(&file, &text)?;
    }
    check(&path("site/public/sitemap.xml"), &sitemap(&all)?)
}

#[gtest]
fn site_pages_link_each_page_by_its_url() -> Result<()> {
    let bad = Regex::new(r#"(?:href|src)="/[^"]*\.\w+[#"]|href="[^"]*\.html[#"]"#).or_fail()?;
    for page in pages()? {
        let mut name = StrBuf::new();
        write!(name, "site/public/{}", page.file).or_fail()?;
        verify_that!(bad.is_match(&read(&path(name.as_str()))?), eq(false))?;
    }
    Ok(())
}

#[gtest]
fn why_page_links_each_article() -> Result<()> {
    let why = read(&path("site/public/why.html"))?;
    let mut count = 0;
    for page in pages()?.iter().filter(|page| page.article) {
        let mut link = StrBuf::new();
        write!(link, "href=\"{}\"", page.url).or_fail()?;
        verify_that!(why.as_ref(), contains_substring(link.as_str()))?;
        count += 1;
    }
    verify_that!(count, gt(0))
}

#[gtest]
fn article_names_the_tool_only_in_its_fix() -> Result<()> {
    for page in pages()?.iter().filter(|page| page.article) {
        let mut name = StrBuf::new();
        write!(name, "site/public/{}", page.file).or_fail()?;
        let text = read(&path(name.as_str()))?;
        let (_head, rest) = text.split_once("<h1").or_fail()?;
        let (body, _end) = rest.split_once("</main>").or_fail()?;
        verify_that!(body, contains_substring("<time "))?;
        let fix = body.find("<h2 id=\"fix\"").or_fail()?;
        verify_that!(body.find("jargonlint"), some(gt(fix)))?;
        let last = body.rfind("<h2").or_fail()?;
        verify_that!(
            body.get(last..).or_fail()?,
            starts_with("<h2 id=\"references\"")
        )?;
    }
    Ok(())
}

#[gtest]
fn pages_toml_lists_each_page() -> Result<()> {
    let root = path("site/public");
    let mut files = BTreeSet::new();
    html_files(&root, &root, &mut files)?;
    let listed: BTreeSet<Str> = pages()?.into_iter().map(|page| page.file).collect();
    verify_that!(listed, eq(&files))
}

#[gtest]
fn config_page_shows_each_default() -> Result<()> {
    let defaults: Table = toml::from_str(SettingsRepo::defaults()).or_fail()?;
    let page = read(&path("site/public/how/config.html"))?;
    let (table, _rest) = page.split_once("</table>").or_fail()?;
    let row = Regex::new(r"<td><code>([a-z_.]+)</code></td>\s*<td>(.*?)</td>").or_fail()?;
    let marks = Regex::new("</?code>|_").or_fail()?;
    let mut rows = 0;
    for found in row.captures_iter(table) {
        let key = found.get(1).or_fail()?.as_str();
        let shown = marks.replace_all(found.get(2).or_fail()?.as_str(), "");
        let mut parts = key.split('.');
        let first = defaults.get(parts.next().or_fail()?).or_fail()?;
        let value = parts
            .try_fold(first, |value, part| value.get(part))
            .or_fail()?;
        rows += 1;
        if shown.is_empty() {
            continue;
        }
        let mut want = StrBuf::new();
        if let Some(items) = value.as_array() {
            if items.is_empty() {
                want.push_str("none");
            }
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    want.push_str(", ");
                }
                want.push_str(item.as_str().or_fail()?);
            }
        } else if let Some(text) = value.as_str() {
            want.push_str(text);
        } else if let Some(number) = value.as_integer() {
            write!(want, "{number}").or_fail()?;
        } else {
            write!(want, "{}", value.as_bool().or_fail()?).or_fail()?;
        }
        let want = marks.replace_all(want.as_str(), "");
        verify_that!((key, shown.as_ref()), eq((key, want.as_ref())))?;
    }
    verify_that!(rows, gt(0))
}
