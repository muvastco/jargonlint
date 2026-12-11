use googletest::prelude::*;
use jargonlint::{
    COMMENT_FORMS, COMMENT_KINDS, COMMENT_PLACES, CommentForm, CommentKind, CommentPlace, FORMATS,
    Format, PORTABILITIES, Portability, RENDERS, Render, SPAN_KINDS, SpanKind, TEXT_KINDS,
};

fn holds_each<T>(list: &[T], each: &[T]) -> Result<()>
where
    T: PartialEq,
{
    verify_that!(list.len(), eq(each.len()))?;
    verify_that!(each.iter().all(|item| list.contains(item)), eq(true))
}

#[gtest]
fn comment_forms_hold_each_form() -> Result<()> {
    let every = |form| match form {
        CommentForm::Block | CommentForm::Line => (),
    };
    for item in COMMENT_FORMS {
        every(*item);
    }
    holds_each(COMMENT_FORMS, &[CommentForm::Block, CommentForm::Line])
}

#[gtest]
fn comment_kinds_hold_each_kind() -> Result<()> {
    let every = |kind| match kind {
        CommentKind::Doc | CommentKind::Normal => (),
    };
    for item in COMMENT_KINDS {
        every(*item);
    }
    holds_each(COMMENT_KINDS, &[CommentKind::Doc, CommentKind::Normal])
}

#[gtest]
fn comment_places_hold_each_place() -> Result<()> {
    let every = |place| match place {
        CommentPlace::OwnLine | CommentPlace::Trailing => (),
    };
    for item in COMMENT_PLACES {
        every(*item);
    }
    holds_each(
        COMMENT_PLACES,
        &[CommentPlace::OwnLine, CommentPlace::Trailing],
    )
}

#[gtest]
fn formats_hold_each_format() -> Result<()> {
    let every = |format| match format {
        Format::Compact | Format::Stylish | Format::Unix | Format::Words => (),
    };
    for item in FORMATS {
        every(*item);
    }
    holds_each(
        FORMATS,
        &[
            Format::Compact,
            Format::Stylish,
            Format::Unix,
            Format::Words,
        ],
    )
}

#[gtest]
fn portabilities_hold_each_check() -> Result<()> {
    let every = |check| match check {
        Portability::Chars
        | Portability::Clash
        | Portability::Length
        | Portability::Nfc
        | Portability::Reserved
        | Portability::Scripts => (),
    };
    for item in PORTABILITIES {
        every(*item);
    }
    holds_each(
        PORTABILITIES,
        &[
            Portability::Chars,
            Portability::Clash,
            Portability::Length,
            Portability::Nfc,
            Portability::Reserved,
            Portability::Scripts,
        ],
    )
}

#[gtest]
fn renders_hold_each_render() -> Result<()> {
    let every = |render| match render {
        Render::Keep | Render::Lower | Render::Title | Render::Upper => (),
    };
    for item in RENDERS {
        every(*item);
    }
    holds_each(
        RENDERS,
        &[Render::Keep, Render::Lower, Render::Title, Render::Upper],
    )
}

#[gtest]
fn span_kinds_hold_each_kind_and_text_kinds_drop_skip() -> Result<()> {
    let every = |kind| match kind {
        SpanKind::Comment
        | SpanKind::Inline
        | SpanKind::Name
        | SpanKind::Quoted
        | SpanKind::Skip
        | SpanKind::Text => (),
    };
    for item in SPAN_KINDS {
        every(*item);
    }
    let each = [
        SpanKind::Comment,
        SpanKind::Inline,
        SpanKind::Name,
        SpanKind::Quoted,
        SpanKind::Skip,
        SpanKind::Text,
    ];
    holds_each(SPAN_KINDS, &each)?;
    let text: Vec<SpanKind> = each
        .into_iter()
        .filter(|kind| *kind != SpanKind::Skip)
        .collect();
    holds_each(TEXT_KINDS, &text)
}
