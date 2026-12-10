use std::collections::HashMap;

use googletest::prelude::*;
use jargonlint::{
    SettingsRepo, Swap, SwapKeep, SwapLink, SwapLookup, SwapTarget, Tally, WordClass, WordTreeRepo,
};

#[gtest]
fn swaps_keep_names_and_count_each_cut_once() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let tally = Tally(HashMap::from([
        ("category", 2),
        ("class", 30),
        ("clippy", 2),
        ("header", 1),
        ("heading", 19),
        ("linux", 3),
        ("serde", 2),
    ]));
    let texts = Tally(HashMap::from([
        ("category", 2),
        ("clippy", 2),
        ("header", 1),
        ("linux", 3),
    ]));
    let upper = Tally(HashMap::from([("clippy", 2)]));
    let lookup = SwapLookup {
        rules: &rules.prune,
        tally: &tally,
        texts: &texts,
        tree: WordTreeRepo::tree(),
        upper: &upper,
    };
    let rare = ["category", "clippy", "header", "linux", "serde"];
    let list = lookup.list(&rare, tally.merges(WordTreeRepo::tree(), &rules.prune));
    let keep = |word, class, keep, uses| Swap {
        class,
        keep: Some(keep),
        targets: Vec::with_capacity(usize::MIN),
        uses,
        word,
    };
    let swap = |word, uses, target, hint, target_uses, senses| Swap {
        class: Some(WordClass::Common),
        keep: None,
        targets: vec![SwapTarget {
            hint: vec![hint],
            link: SwapLink::Same,
            sense: 1,
            senses,
            uses: target_uses,
            word: target,
        }],
        uses,
        word,
    };
    verify_that!(list.merges.len(), eq(2))?;
    verify_that!(
        list.swaps,
        elements_are![
            eq(&swap("category", 2, "class", "family", 30, 2)),
            eq(&keep("clippy", None, SwapKeep::UpperCase, 2)),
            eq(&swap("header", 1, "heading", "head", 19, 7)),
            eq(&keep("linux", Some(WordClass::Name), SwapKeep::Name, 3)),
            eq(&keep("serde", None, SwapKeep::NamesOnly, 2)),
        ]
    )?;
    verify_that!((list.words, list.best_case), eq((7, 5)))
}
