use crate::model::{Format, Source, TermList};
use crate::shared::{Display, Formatter, fmt};

#[derive(Debug)]
pub struct TermReport<'run> {
    pub format: Format,
    pub list: &'run TermList,
    pub sources: &'run [Source],
}

impl Display for TermReport<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let list = self.list;
        let unix = matches!(self.format, Format::Unix);
        for pair in &list.pairs {
            let (field, lead) = (&pair.field, &pair.lead);
            if unix {
                write!(f, "same:{field}:{lead}")?;
            } else {
                write!(f, "same thing: {field} ~ {lead} ({}:", pair.uses.len())?;
            }
            for &(file, line) in &pair.uses {
                if let Some(source) = self.sources.get(file) {
                    if unix {
                        write!(f, ":{}:{line}", source.path)?;
                    } else {
                        write!(f, " {}:{line}", source.path)?;
                    }
                }
            }
            if unix {
                writeln!(f)?;
            } else {
                writeln!(f, ") -> add {field} to words.terms")?;
            }
        }
        for (word, uses) in &list.consistent {
            if unix {
                writeln!(f, "consistent:{word}:{uses}")?;
            } else {
                writeln!(
                    f,
                    "consistent: {word} ({uses}) -> move {word} to words.terms"
                )?;
            }
        }
        let (same, consistent) = (list.pairs.len(), list.consistent.len());
        if unix {
            writeln!(f, "summary:{same}:{consistent}")
        } else {
            writeln!(f, "summary: {same} same thing, {consistent} consistent")
        }
    }
}
