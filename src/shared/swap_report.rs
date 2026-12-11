use core::fmt::{self, Display, Formatter};
use core::num::NonZeroUsize;

use crate::model::{Format, Merge, Swap, SwapList, WordClass};
use crate::shared::{SwapKeepText, SwapLinkText};

#[derive(Debug)]
pub struct SwapReport<'run> {
    pub format: Format,
    pub list: &'run SwapList<'run>,
}

impl Display for SwapReport<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let list = self.list;
        let cuts: usize = list.merges.iter().map(cut_count).sum();
        let keeps = list.swaps.iter().filter(|swap| swap.keep.is_some()).count();
        let found = list
            .swaps
            .iter()
            .filter(|swap| !swap.targets.is_empty())
            .count();
        let unix = matches!(self.format, Format::Unix);
        for merge in &list.merges {
            if unix {
                unix_merge(f, merge)?;
            } else {
                words_merge(f, merge)?;
            }
        }
        for swap in &list.swaps {
            if unix {
                unix_swap(f, swap)?;
            } else {
                words_swap(f, swap)?;
            }
        }
        let (words, merges, best) = (list.words, list.merges.len(), list.best_case);
        if unix {
            writeln!(f, "summary:{words}:{merges}:{cuts}:{keeps}:{found}:{best}")
        } else {
            writeln!(
                f,
                "summary: {words} words, {merges} merges (cut {cuts}), {keeps} keep, {found} with a target, best case {best}"
            )
        }
    }
}

fn class(out: &mut Formatter<'_>, class: Option<WordClass>) -> fmt::Result {
    match class {
        Some(WordClass::Common) => write!(out, "common"),
        Some(WordClass::Name) => write!(out, "name"),
        None => write!(out, "unknown"),
    }
}

const fn cut_count(merge: &Merge<'_>) -> usize {
    merge.uses.len().saturating_sub(NonZeroUsize::MIN.get())
}

fn unix_merge(out: &mut Formatter<'_>, merge: &Merge<'_>) -> fmt::Result {
    if merge.form {
        write!(out, "merge:form")?;
    } else {
        write!(out, "merge:same")?;
    }
    for (word, uses) in &merge.uses {
        write!(out, ":{word}:{uses}")?;
    }
    writeln!(out)
}

fn unix_swap(out: &mut Formatter<'_>, swap: &Swap<'_>) -> fmt::Result {
    let (word, uses) = (swap.word, swap.uses);
    if let Some(keep) = swap.keep {
        write!(out, "keep:{word}:{uses}:")?;
        class(out, swap.class)?;
        return writeln!(out, ":{}", SwapKeepText(&keep));
    }
    write!(out, "swap:{word}:{uses}:")?;
    class(out, swap.class)?;
    for target in &swap.targets {
        write!(
            out,
            ":{}:{}:{}:{}:{}",
            target.word,
            SwapLinkText(&target.link),
            target.sense,
            target.senses,
            target.uses
        )?;
    }
    writeln!(out)
}

fn words_merge(out: &mut Formatter<'_>, merge: &Merge<'_>) -> fmt::Result {
    write!(out, "merge:")?;
    for (word, uses) in &merge.uses {
        write!(out, " {word}({uses})")?;
    }
    let kept = merge
        .uses
        .first()
        .map_or_else(<&str>::default, |&(word, _)| word);
    write!(
        out,
        " -> keep {kept}, cut {}, {} uses to rewrite",
        cut_count(merge),
        merge.rewrites
    )?;
    if merge.form {
        write!(out, " (form)")?;
    }
    writeln!(out)
}

fn words_swap(out: &mut Formatter<'_>, swap: &Swap<'_>) -> fmt::Result {
    write!(out, "{} {} ", swap.uses, swap.word)?;
    class(out, swap.class)?;
    write!(out, " ->")?;
    if let Some(keep) = swap.keep {
        return writeln!(out, " keep ({})", SwapKeepText(&keep));
    }
    if swap.targets.is_empty() {
        return writeln!(out, " none");
    }
    for (at, target) in swap.targets.iter().enumerate() {
        if at > usize::MIN {
            write!(out, ";")?;
        }
        write!(
            out,
            " {} ({}, sense {}/{}, {} uses",
            target.word,
            SwapLinkText(&target.link),
            target.sense,
            target.senses,
            target.uses
        )?;
        if !target.hint.is_empty() {
            write!(out, ", like:")?;
        }
        for hint in &target.hint {
            write!(out, " {hint}")?;
        }
        write!(out, ")")?;
    }
    writeln!(out)
}
