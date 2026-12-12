use core::fmt::Write as _;
use core::num::NonZeroUsize;
use std::path::Path;

use toml_edit::{Array, DocumentMut, Item, Table, Value};

use crate::model::{AppError, RuleSet, RunError, Source};
use crate::shared::{Cause, FilePath, Set, Str, StrBuf};

#[derive(Debug)]
pub struct Serialization;

impl Serialization {
    pub(crate) fn init(
        path: FilePath,
        rules: &RuleSet,
        defaults: &str,
        words: &str,
    ) -> AppError<(Source, usize)> {
        let mut defaults = match defaults.parse::<DocumentMut>() {
            Ok(doc) => doc,
            Err(error) => {
                return Err(RunError::Builtin {
                    source: Cause(Box::new(error)),
                });
            }
        };
        let newline = rules.words.newline;
        let mut end = StrBuf::new();
        end.push(newline);
        let mut line_start = StrBuf::new();
        line_start.push_str(end.as_str());
        line_start.push_str(&rules.words.indent);
        let mut array = Array::new();
        for word in words.split(newline).filter(|word| !word.is_empty()) {
            let mut value = Value::from(word);
            value.decor_mut().set_prefix(line_start.as_str());
            array.push_formatted(value);
        }
        array.set_trailing_comma(true);
        array.set_trailing(end.as_str());
        let count = array.len();
        let check: Option<Array> = defaults
            .get(&rules.files.text)
            .and_then(|text| text.get(rules.files.check.as_ref()))
            .and_then(Item::as_array)
            .map(|globs| globs.iter().filter_map(Value::as_str).collect());
        let Some(Item::Table(mut table)) = defaults.remove(&rules.files.words) else {
            return Err(RunError::NoWords { path });
        };
        table.decor_mut().clear();
        drop(table.remove(&rules.files.common));
        drop(table.insert(&rules.files.common, Item::Value(Value::Array(array))));
        let mut doc = DocumentMut::new();
        let mut skip = Table::new();
        take(
            &mut defaults,
            &rules.files.skip,
            &rules.files.init_skip,
            &mut skip,
        );
        drop(doc.insert(&rules.files.skip, Item::Table(skip)));
        let mut text = Table::new();
        take(
            &mut defaults,
            &rules.files.text,
            &rules.files.init_text,
            &mut text,
        );
        drop(doc.insert(&rules.files.text, Item::Table(text)));
        let mut grade = Table::new();
        if let Some(check) = check {
            drop(grade.insert(&rules.files.check, Item::Value(Value::Array(check))));
        }
        take(
            &mut defaults,
            &rules.files.grade,
            &rules.files.init_grade,
            &mut grade,
        );
        drop(doc.insert(&rules.files.grade, Item::Table(grade)));
        let mut symbols = Table::new();
        take(
            &mut defaults,
            &rules.files.symbols,
            &rules.files.init_symbols,
            &mut symbols,
        );
        drop(doc.insert(&rules.files.symbols, Item::Table(symbols)));
        drop(doc.insert(&rules.files.words, Item::Table(table)));
        Ok((output(&doc, path)?, count))
    }

    pub(crate) fn path(
        source: Source,
        rules: &RuleSet,
        presets: &[Str],
        globs: &[Str],
    ) -> AppError<Source> {
        let (mut doc, path) = parse(source)?;
        let files = &rules.files;
        let words = doc.remove(&files.words);
        let mut name = Table::new();
        drop(name.insert(&files.check, Item::Value(Value::Array(array(globs)))));
        drop(doc.insert(&files.name, Item::Table(name)));
        let mut names = Table::new();
        drop(names.insert(&files.check, Item::Value(Value::Array(array(&files.every)))));
        drop(names.insert(&files.presets, Item::Value(Value::Array(array(presets)))));
        drop(doc.insert(&files.path, Item::Table(names)));
        if let Some(words) = words {
            drop(doc.insert(&files.words, words));
        }
        output(&doc, path)
    }

    pub(crate) fn prune(
        source: Source,
        rules: &RuleSet,
        drop: &Set<&str>,
    ) -> AppError<(Source, usize)> {
        let (mut doc, path) = parse(source)?;
        let Some(words) = doc
            .get_mut(&rules.files.words)
            .and_then(|item| item.as_table_like_mut())
            .and_then(|table| table.get_mut(&rules.files.common))
            .and_then(|item| item.as_array_mut())
        else {
            return Err(RunError::NoWords { path });
        };
        let removed = retain(words, rules.words.newline, drop);
        Ok((output(&doc, path)?, removed))
    }

    pub(crate) fn skip(source: Source, rules: &RuleSet, skipped: &[FilePath]) -> AppError<Source> {
        let (mut doc, path) = parse(source)?;
        let files = &rules.files;
        let root = Path::new(files.root.as_ref());
        let mut globs: Vec<Str> = skipped
            .iter()
            .map(|skip| {
                let inside = match skip.0.strip_prefix(root) {
                    Ok(inside) => inside,
                    Err(_outside) => skip.0.as_path(),
                };
                Str::from(inside.to_string_lossy().as_ref())
            })
            .collect();
        globs.sort();
        if let Some(skip) = doc
            .entry(files.skip.as_ref())
            .or_insert(Item::Table(Table::new()))
            .as_table_like_mut()
        {
            drop(skip.insert(
                files.skip_paths.as_ref(),
                Item::Value(Value::Array(array(&globs))),
            ));
        }
        output(&doc, path)
    }
}

fn array(items: &[Str]) -> Array {
    items.iter().map(AsRef::as_ref).collect()
}

fn output(doc: &DocumentMut, path: FilePath) -> AppError<Source> {
    let mut text = StrBuf::new();
    match write!(text, "{doc}") {
        Ok(()) => Ok(Source {
            path,
            text: text.take(),
        }),
        Err(error) => Err(RunError::Write {
            path,
            source: Cause(Box::new(error)),
        }),
    }
}

fn parse(source: Source) -> AppError<(DocumentMut, FilePath)> {
    match source.text.parse::<DocumentMut>() {
        Ok(doc) => Ok((doc, source.path)),
        Err(error) => Err(RunError::Config {
            path: source.path,
            source: Cause(Box::new(error)),
        }),
    }
}

fn prefix(value: &Value) -> Option<&str> {
    value.decor().prefix().and_then(|raw| raw.as_str())
}

fn retain(words: &mut Array, newline: char, drop: &Set<&str>) -> usize {
    let starts_line = |value: &Value| prefix(value).is_some_and(|text| text.contains(newline));
    let mut index = usize::MIN;
    let mut removed = usize::MIN;
    let mut line_start: Option<Str> = None;
    while let Some(value) = words.get(index) {
        let gone = value
            .as_str()
            .is_some_and(|word| drop.contains(Str::lowercase(word).as_ref()));
        if gone {
            let dropped = words.remove(index);
            removed += NonZeroUsize::MIN.get();
            if line_start.is_none() && starts_line(&dropped) {
                line_start = prefix(&dropped).map(Str::from);
            }
        } else {
            if let Some(start) = line_start.take()
                && let Some(kept) = words.get_mut(index)
                && !starts_line(kept)
            {
                kept.decor_mut().set_prefix(start.as_ref());
            }
            index += NonZeroUsize::MIN.get();
        }
    }
    removed
}

fn take(defaults: &mut DocumentMut, name: &str, names: &[Str], table: &mut Table) {
    let Some(from) = defaults.get_mut(name).and_then(Item::as_table_like_mut) else {
        return;
    };
    for key in names {
        if let Some(item) = from.remove(key) {
            drop(table.insert(key, item));
        }
    }
}
