use std::collections::HashMap;

use googletest::prelude::*;
use jargonlint::{
    SettingsRepo, Swap, SwapKeep, SwapLink, SwapLookup, SwapTarget, Tally, WordClass, WordTreeRepo,
};

#[gtest]
fn swaps_keep_names_and_count_each_cut_once() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let tally = Tally(HashMap::from([
        ("area", 1),
        ("category", 2),
        ("class", 30),
        ("clippy", 2),
        ("header", 1),
        ("heading", 19),
        ("linux", 3),
        ("region", 20),
        ("serde", 2),
    ]));
    let texts = Tally(HashMap::from([
        ("area", 1),
        ("category", 2),
        ("clippy", 2),
        ("header", 1),
        ("linux", 3),
    ]));
    let upper = Tally(HashMap::from([("area", 1), ("clippy", 2)]));
    let lookup = SwapLookup {
        prune: &defaults.prune,
        tally: &tally,
        texts: &texts,
        tree: WordTreeRepo::tree(),
        upper: &upper,
    };
    let rare = ["area", "category", "clippy", "header", "linux", "serde"];
    let list = lookup.list(&rare, tally.merges(WordTreeRepo::tree(), &defaults.prune));
    let keep = |word, class, keep, uses| Swap {
        class,
        keep: Some(keep),
        targets: Vec::with_capacity(usize::MIN),
        uses,
        word,
    };
    verify_that!(list.merges.len(), eq(2))?;
    verify_that!(
        list.swaps,
        elements_are![
            eq(&Swap {
                class: Some(WordClass::Common),
                keep: None,
                targets: vec![SwapTarget {
                    hint: Vec::with_capacity(usize::MIN),
                    link: SwapLink::Broader,
                    sense: 1,
                    senses: 6,
                    uses: 20,
                    word: "region",
                }],
                uses: 1,
                word: "area",
            }),
            eq(&keep("clippy", None, SwapKeep::UpperCase, 2)),
            eq(&keep("linux", Some(WordClass::Name), SwapKeep::Name, 3)),
            eq(&keep("serde", None, SwapKeep::NamesOnly, 2)),
        ]
    )?;
    verify_that!((list.words, list.best_case), eq((9, 6)))
}
