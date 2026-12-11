use core::fmt::{self, Display, Formatter, Write as _};
use core::num::NonZeroUsize;
use std::collections::HashMap;

use crate::model::{FileHitSet, FilePath, Format, Hit, Problem, Str, StrBuf, UseKind};
use crate::shared::{ProblemText, UseKindText};

#[derive(Debug)]
pub struct Report<'run> {
    pub files: &'run [FileHitSet<'run>],
    pub format: Format,
}

impl Display for Report<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.format {
            Format::Compact => {
                for file in self.files {
                    let path = file.path.0.to_string_lossy();
                    for found in &file.hits {
                        writeln!(
                            f,
                            "{path}: line {}, col {}, Error - {}",
                            found.line,
                            found.col,
                            ProblemText(&found.problem)
                        )?;
                    }
                }
            }
            Format::Stylish => {
                for file in self.files {
                    let mut width = usize::MIN;
                    for found in &file.hits {
                        width = width.max(place(found)?);
                    }
                    writeln!(f, "{}", file.path)?;
                    for found in &file.hits {
                        let pad = width - place(found)?;
                        writeln!(
                            f,
                            "  {}:{}{:pad$}  error  {}",
                            found.line,
                            found.col,
                            <&str>::default(),
                            ProblemText(&found.problem)
                        )?;
                    }
                    writeln!(f)?;
                }
                let count: usize = self.files.iter().map(|file| file.hits.len()).sum();
                if count == NonZeroUsize::MIN.get() {
                    writeln!(f, "1 problem")?;
                }
                if count > NonZeroUsize::MIN.get() {
                    writeln!(f, "{count} problems")?;
                }
            }
            Format::Words => {
                let mut words: HashMap<&Str, (usize, UseKind, &FilePath, usize)> =
                    HashMap::with_capacity(usize::MIN);
                let mut rest = Vec::with_capacity(usize::MIN);
                let all = self
                    .files
                    .iter()
                    .flat_map(|file| file.hits.iter().map(move |found| (&file.path, found)));
                for (path, found) in all {
                    let (Problem::UnknownWord { word, kind } | Problem::Use { word, kind }) =
                        &found.problem
                    else {
                        rest.push((path, found));
                        continue;
                    };
                    let entry =
                        words
                            .entry(word)
                            .or_insert((usize::MIN, UseKind::Text, path, found.line));
                    entry.0 += NonZeroUsize::MIN.get();
                    if *kind == UseKind::Name {
                        entry.1 = UseKind::Name;
                    }
                }
                let mut words: Vec<_> = words.into_iter().collect();
                words.sort_by(|left, right| right.1.0.cmp(&left.1.0).then(left.0.cmp(right.0)));
                for (word, (count, kind, path, line)) in words {
                    writeln!(f, "{count} {word} {} {path}:{line}", UseKindText(&kind))?;
                }
                for (path, found) in rest {
                    writeln!(
                        f,
                        "{path}:{}:{}: {}",
                        found.line,
                        found.col,
                        ProblemText(&found.problem)
                    )?;
                }
            }
            Format::Unix => {
                for file in self.files {
                    let path = file.path.0.to_string_lossy();
                    for found in &file.hits {
                        writeln!(
                            f,
                            "{path}:{}:{}: {}",
                            found.line,
                            found.col,
                            ProblemText(&found.problem)
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
}

fn place(found: &Hit<'_>) -> Result<usize, fmt::Error> {
    let mut text = StrBuf::new();
    write!(text, "{}:{}", found.line, found.col)?;
    Ok(text.as_str().len())
}
