use fluent_syntax::ast::{
    CallArguments, Comment, Entry, Expression, InlineExpression, Pattern, PatternElement,
    VariantKey,
};
use fluent_syntax::parser::parse;
use jargonlint::{Span, SpanKind, Str};

pub fn fluent_spans(text: &str) -> Vec<Span> {
    let (Ok(resource) | Err((resource, _))) = parse(text);
    let mut spans = Vec::with_capacity(usize::MIN);
    for entry in &resource.body {
        match entry {
            Entry::Message(message) => {
                mark(text, message.id.name, SpanKind::Name, &mut spans);
                if let Some(value) = &message.value {
                    walk_pattern(text, value, &mut spans);
                }
                for attribute in &message.attributes {
                    mark(text, attribute.id.name, SpanKind::Name, &mut spans);
                    walk_pattern(text, &attribute.value, &mut spans);
                }
                walk_comment(text, message.comment.as_ref(), &mut spans);
            }
            Entry::Term(term) => {
                mark(text, term.id.name, SpanKind::Name, &mut spans);
                walk_pattern(text, &term.value, &mut spans);
                for attribute in &term.attributes {
                    mark(text, attribute.id.name, SpanKind::Name, &mut spans);
                    walk_pattern(text, &attribute.value, &mut spans);
                }
                walk_comment(text, term.comment.as_ref(), &mut spans);
            }
            Entry::Comment(comment)
            | Entry::GroupComment(comment)
            | Entry::ResourceComment(comment) => walk_comment(text, Some(comment), &mut spans),
            Entry::Junk { content: _content } => {}
        }
    }
    spans.sort_by_key(|span| span.start);
    spans
}

fn mark(text: &str, part: &str, kind: SpanKind, spans: &mut Vec<Span>) {
    let start = Str::offset(text, part);
    let end = start + part.len();
    if start < end && end <= text.len() && text.get(start..end) == Some(part) {
        spans.push(Span { start, end, kind });
    }
}

fn walk_arguments(text: &str, arguments: &CallArguments<&str>, spans: &mut Vec<Span>) {
    for argument in &arguments.positional {
        walk_inline(text, argument, spans);
    }
    for argument in &arguments.named {
        mark(text, argument.name.name, SpanKind::Name, spans);
        walk_inline(text, &argument.value, spans);
    }
}

fn walk_comment(text: &str, comment: Option<&Comment<&str>>, spans: &mut Vec<Span>) {
    for line in comment.into_iter().flat_map(|comment| &comment.content) {
        mark(text, line, SpanKind::Comment, spans);
    }
}

fn walk_expression(text: &str, expression: &Expression<&str>, spans: &mut Vec<Span>) {
    match expression {
        Expression::Select { selector, variants } => {
            walk_inline(text, selector, spans);
            for variant in variants {
                if let VariantKey::Identifier { name } = &variant.key {
                    mark(text, name, SpanKind::Name, spans);
                }
                walk_pattern(text, &variant.value, spans);
            }
        }
        Expression::Inline(inline) => walk_inline(text, inline, spans),
    }
}

fn walk_inline(text: &str, inline: &InlineExpression<&str>, spans: &mut Vec<Span>) {
    match inline {
        InlineExpression::StringLiteral { value } => {
            mark(text, value, SpanKind::Quoted, spans);
        }
        InlineExpression::NumberLiteral { value: _value } => {}
        InlineExpression::FunctionReference { id, arguments } => {
            mark(text, id.name, SpanKind::Name, spans);
            walk_arguments(text, arguments, spans);
        }
        InlineExpression::MessageReference { id, attribute } => {
            mark(text, id.name, SpanKind::Name, spans);
            if let Some(attribute) = attribute {
                mark(text, attribute.name, SpanKind::Name, spans);
            }
        }
        InlineExpression::TermReference {
            id,
            attribute,
            arguments,
        } => {
            mark(text, id.name, SpanKind::Name, spans);
            if let Some(attribute) = attribute {
                mark(text, attribute.name, SpanKind::Name, spans);
            }
            if let Some(arguments) = arguments {
                walk_arguments(text, arguments, spans);
            }
        }
        InlineExpression::VariableReference { id } => {
            mark(text, id.name, SpanKind::Name, spans);
        }
        InlineExpression::Placeable { expression } => walk_expression(text, expression, spans),
    }
}

fn walk_pattern(text: &str, pattern: &Pattern<&str>, spans: &mut Vec<Span>) {
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } => {
                mark(text, value, SpanKind::Quoted, spans);
            }
            PatternElement::Placeable { expression } => {
                walk_expression(text, expression, spans);
            }
        }
    }
}
