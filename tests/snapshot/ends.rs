use std::collections::{BTreeMap, BTreeSet};

use googletest::prelude::*;
use jargonlint::{SettingsRepo, Str};

pub(crate) fn ends() -> Result<BTreeMap<&'static str, BTreeSet<Str>>> {
    let rules = SettingsRepo::rules().or_fail()?;
    let mut ends: BTreeMap<&str, BTreeSet<Str>> = SettingsRepo::parsers()
        .iter()
        .map(|&(name, _text)| (name, BTreeSet::new()))
        .collect();
    let sniffed = rules
        .syntax
        .sniff
        .iter()
        .flat_map(|(end, picks)| picks.iter().map(move |sniff| (end, &sniff.parser)));
    for (end, parser) in rules.syntax.files.iter().chain(sniffed) {
        let _added = ends
            .get_mut(parser.as_ref())
            .or_fail()?
            .insert(Str::from(end.as_ref()));
    }
    Ok(ends)
}
