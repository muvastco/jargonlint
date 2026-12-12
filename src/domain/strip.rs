use crate::model::{Comment, CommentPlace, Cut, StripTarget, TextRuleSet};
use crate::shared::{Pattern, StrBuf};

#[derive(Debug)]
pub struct Strip;

impl Strip {
    pub fn apply(text: &str, cuts: &[Cut], words: &TextRuleSet, space: &str) -> StrBuf {
        let mut out = StrBuf::new();
        let mut cursor = usize::MIN;
        for cut in cuts {
            let (start, end, pad) = Self::edit(text, cut.comment, words);
            let start = start.max(cursor);
            if let Some(kept) = text.get(cursor..start) {
                out.push_str(kept);
            }
            if pad {
                out.push_str(space);
            }
            cursor = cursor.max(end);
        }
        if let Some(rest) = text.get(cursor..) {
            out.push_str(rest);
        }
        out
    }

    fn edit(text: &str, comment: Comment, words: &TextRuleSet) -> (usize, usize, bool) {
        let (start, end, newline) = (comment.start, comment.end, words.newline);
        let line_start = Self::line_start(text, start, newline);
        let line_end = text
            .get(end..)
            .and_then(|rest| rest.find(newline))
            .map_or(text.len(), |at| end + at);
        let (Some(before), Some(after)) = (text.get(line_start..start), text.get(end..line_end))
        else {
            return (start, end, false);
        };
        let gap_after = after.len() - after.trim_start().len();
        let mark = text
            .get(start..end)
            .and_then(|body| body.chars().next())
            .filter(|_mark| comment.token.join)
            .map_or(usize::MIN, char::len_utf8);
        match (before.trim().is_empty(), after.trim().is_empty()) {
            (false, true) if mark > usize::MIN => (start + mark, line_end, false),
            (true, true) => {
                let keep_line = text
                    .get(..line_start)
                    .is_some_and(|head| Self::odd(head.trim_end(), words.escape));
                let gap = if keep_line {
                    usize::MIN
                } else {
                    newline.len_utf8()
                };
                (line_start, text.len().min(line_end + gap), false)
            }
            (true, false) => (start, end + gap_after, false),
            (false, true) => (
                line_start + Self::kept(before, words.escape),
                line_end.min(
                    end + text
                        .get(end..)
                        .and_then(|rest| rest.lines().next())
                        .map_or(usize::MIN, str::len),
                ),
                false,
            ),
            (false, false) => (
                line_start + Self::kept(before, words.escape),
                end + gap_after,
                true,
            ),
        }
    }

    fn kept(before: &str, escape: char) -> usize {
        let code = before.trim_end();
        let space = before
            .get(code.len()..)
            .and_then(|gap| gap.chars().next())
            .filter(|_gap| Self::odd(code, escape));
        code.len() + space.map_or(usize::MIN, char::len_utf8)
    }

    fn line_start(text: &str, at: usize, newline: char) -> usize {
        text.get(..at)
            .and_then(|head| head.rfind(newline))
            .map_or(usize::MIN, |found| found + newline.len_utf8())
    }

    fn odd(code: &str, escape: char) -> bool {
        code.chars()
            .rev()
            .take_while(|&ch| ch == escape)
            .fold(false, |odd, _ch| !odd)
    }

    pub fn select(
        text: &str,
        mut comments: Vec<Comment>,
        target: &StripTarget,
        keep: &[Pattern],
        newline: char,
    ) -> Vec<Cut> {
        comments.sort_by(|left, right| left.start.cmp(&right.start).then(right.end.cmp(&left.end)));
        let mut cuts = Vec::with_capacity(comments.len());
        let mut last = usize::MIN;
        for mut comment in comments {
            if comment.start < last {
                continue;
            }
            last = comment.end;
            let Some(body) = text.get(comment.start..comment.end) else {
                continue;
            };
            comment.end = comment.start + body.trim_end().len();
            let own_line = text
                .get(Self::line_start(text, comment.start, newline)..comment.start)
                .is_some_and(|before| before.trim().is_empty());
            let place = if own_line {
                CommentPlace::OwnLine
            } else {
                CommentPlace::Trailing
            };
            if target.form.contains(&comment.token.form)
                && target.kind.contains(&comment.token.kind)
                && target.place.contains(&place)
                && (own_line
                    || !comment.token.join
                    || body.trim_end().chars().nth(usize::from(true)).is_some())
                && !keep
                    .iter()
                    .chain(&target.keep)
                    .any(|pattern| pattern.is_match(body))
            {
                cuts.push(Cut { comment, place });
            }
        }
        cuts
    }

    pub fn solid(text: &str) -> usize {
        text.chars().filter(|ch| !ch.is_whitespace()).count()
    }

    pub fn space(text: &str, cuts: &[Cut], space: &str) -> StrBuf {
        let mut out = StrBuf::new();
        let mut at = usize::MIN;
        for cut in cuts {
            let start = at.max(cut.comment.start);
            let end = at.max(cut.comment.end);
            if let Some(piece) = text.get(at..start) {
                out.push_str(piece);
            }
            for ch in text.get(start..end).into_iter().flat_map(str::chars) {
                if ch.is_whitespace() {
                    out.push(ch);
                } else {
                    out.push_str(space);
                }
            }
            at = end;
        }
        if let Some(piece) = text.get(at..) {
            out.push_str(piece);
        }
        out
    }
}
