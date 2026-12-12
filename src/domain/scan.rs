use crate::model::{Lexeme, Lexer, Region, SyntaxRuleSet};
use crate::shared::{Pattern, Str, StrBuf};

#[derive(Debug)]
pub(crate) struct Scan<'run> {
    cache: Vec<Option<usize>>,
    gap: Option<usize>,
    groups: Option<Vec<Option<(usize, usize)>>>,
    stop: Option<(Str, Option<&'run str>)>,
    lexer: &'run Lexer,
    member: &'run str,
    nesting: usize,
    newline: &'run str,
    out: Vec<Lexeme>,
    text: &'run str,
    word: &'run Pattern,
}

impl<'run> Scan<'run> {
    fn body(
        &mut self,
        region: &'run Region,
        from: usize,
        limit: usize,
        closer: Option<&str>,
        holes: &mut Vec<(usize, usize)>,
    ) -> Option<(usize, usize)> {
        let mut at = from;
        let mut nested = usize::MIN;
        let mut next_open = None;
        while at < limit {
            let rest = self.text.get(at..)?;
            if let Some(interpolate) = &region.interpolate
                && let Some((_open, close)) = &self.lexer.braces
                && rest.starts_with(interpolate.as_ref())
                && let Some(depth) = self.nesting.checked_sub(usize::from(true))
            {
                let inner = at + interpolate.len();
                let mark = self.out.len();
                let used = self.nested(depth, inner);
                holes.push((inner, used));
                let next = (used + close.len()).min(self.text.len());
                self.hole(mark, region, at, next);
                at = next;
                continue;
            }
            if let Some(escape) = region
                .escape
                .iter()
                .chain(&region.escapes)
                .find(|escape| rest.starts_with(escape.as_ref()))
            {
                at = self.next_char(at + escape.len());
                continue;
            }
            if let Some(close) = closer
                && rest.starts_with(close)
            {
                match nested.checked_sub(usize::from(true)) {
                    Some(lower) => nested = lower,
                    None => return Some((at, at + close.len())),
                }
                at += close.len();
                continue;
            }
            if region.nest && self.opens_at(region, at, &mut next_open) {
                nested += usize::from(true);
                at = region
                    .inner
                    .as_ref()
                    .map_or(&region.open, |inner| inner)
                    .find_at(self.text, at)
                    .map_or(limit, |(_start, end)| end)
                    .max(self.next_char(at));
                continue;
            }
            if region.line && rest.starts_with(self.newline) {
                return None;
            }
            at = self.next_char(at);
        }
        match closer {
            Some(_close) if region.line => None,
            _ => Some((limit, limit)),
        }
    }

    fn brace(&self, from: usize, to: usize, level: &mut usize) -> Option<usize> {
        let (open, close) = self.lexer.braces.as_ref()?;
        let mut at = from;
        while at < to {
            let rest = self.text.get(at..)?;
            if let Some((until, escape)) = &self.stop {
                if let Some(escape) = *escape
                    && rest.starts_with(escape)
                {
                    at = self.next_char(at + escape.len());
                    continue;
                }
                if rest.starts_with(until.as_ref()) {
                    return Some(at);
                }
            }
            match (
                rest.starts_with(close.as_ref()),
                rest.starts_with(open.as_ref()),
            ) {
                (true, _) => match level.checked_sub(usize::from(true)) {
                    Some(lower) => *level = lower,
                    None => return Some(at),
                },
                (false, true) => *level += usize::from(true),
                (false, false) => {}
            }
            at = self.next_char(at);
        }
        if *level == usize::MIN
            && self
                .text
                .get(to..)
                .is_some_and(|rest| rest.starts_with(close.as_ref()))
        {
            return Some(to);
        }
        self.stop
            .as_ref()
            .filter(|(until, _escape)| {
                self.text
                    .get(to..)
                    .is_some_and(|rest| rest.starts_with(until.as_ref()))
            })
            .map(|_stop| to)
    }

    fn cuts(&mut self, region: &Region, from: usize, to: usize) -> Vec<(usize, usize)> {
        let mut cuts = Vec::with_capacity(usize::MIN);
        let text = self.text;
        for (group, hole_from, hole_to) in region
            .holes
            .iter()
            .zip(text.get(from..to))
            .flat_map(|(names, body)| names.groups(body))
        {
            let kind = region
                .hole
                .get(group)
                .or_else(|| region.hole.first())
                .copied();
            self.emit(from + hole_from, from + hole_to, kind);
            if !region.embed.is_empty() {
                cuts.push((from + hole_from, from + hole_to));
            }
        }
        cuts
    }

    fn embed(
        &mut self,
        region: &Region,
        language: Str,
        (start, end, after): (usize, usize, usize),
        holes: &[(usize, usize)],
        cuts: &[(usize, usize)],
    ) {
        if region.embed.is_empty()
            || region.follow.as_ref().is_some_and(|follow| {
                follow
                    .find_at(self.text, after)
                    .is_none_or(|(found, _end)| found != after)
            })
        {
            return;
        }
        let skip = region
            .interpolate
            .as_ref()
            .map_or(usize::MIN, |open| open.len());
        let close = self
            .lexer
            .braces
            .as_ref()
            .map_or(usize::MIN, |(_open, close)| close.len());
        let mut all = Vec::with_capacity(holes.len() + cuts.len());
        all.extend(
            holes
                .iter()
                .map(|&(hole_start, hole_end)| (hole_start - skip, (hole_end + close).min(end))),
        );
        all.extend(
            cuts.iter()
                .copied()
                .filter(|&(hole_start, hole_end)| start <= hole_start && hole_end <= end),
        );
        all.sort_unstable();
        self.out.push(Lexeme::Embed {
            start,
            end,
            holes: all,
            language,
            token: region.token,
        });
    }

    fn emit(&mut self, start: usize, end: usize, index: Option<usize>) {
        if let Some(index) = index
            && start < end
        {
            self.out.push(Lexeme::Token { start, end, index });
        }
    }

    fn emit_groups(&mut self, region: &Region, groups: &[Option<(usize, usize)>]) {
        for (&token, group) in region
            .groups
            .iter()
            .zip(groups.iter().skip(usize::from(true)))
        {
            if let Some((from, to)) = *group {
                self.emit(from, to, Some(token));
            }
        }
    }

    fn fill(
        &mut self,
        region: &Region,
        (fill_start, fill_end): (usize, usize),
        holes: &[(usize, usize)],
    ) {
        let (open, close) = match (&region.interpolate, &self.lexer.braces, region.hole.first()) {
            (Some(open), Some((_open, close)), Some(_hole)) => (open.len(), close.len()),
            _ => (usize::MIN, usize::MIN),
        };
        let mut from = fill_start;
        for &(hole_start, hole_end) in holes {
            self.emit(from, (hole_start - open).min(fill_end), region.token);
            from = from.max((hole_end + close).min(fill_end));
        }
        self.emit(from, fill_end, region.token);
    }

    fn hole(&mut self, mark: usize, region: &Region, start: usize, end: usize) {
        if let Some(&index) = region.hole.first()
            && start < end
        {
            self.out.insert(mark, Lexeme::Token { start, end, index });
        }
    }

    fn indent(line: &str) -> usize {
        line.len() - line.trim_start().len()
    }

    fn indent_end(&self, start: usize, open_end: usize) -> usize {
        let text = self.text;
        let line_start = text
            .get(..start)
            .and_then(|before| before.rfind(self.newline))
            .map_or(usize::MIN, |found| found + self.newline.len());
        let base = text.get(line_start..).map_or(usize::MIN, Self::indent);
        let mut at = match text.get(..open_end) {
            Some(before) if !before.ends_with(self.newline) => text
                .get(open_end..)
                .and_then(|rest| rest.find(self.newline))
                .map_or(text.len(), |found| open_end + found + self.newline.len()),
            _ => open_end,
        };
        for line in text
            .get(at..)
            .into_iter()
            .flat_map(|rest| rest.split_inclusive(self.newline))
        {
            if !line.trim().is_empty() && Self::indent(line) <= base {
                return at;
            }
            at += line.len();
        }
        text.len()
    }

    fn lex(&mut self, from: usize, stop: bool) -> usize {
        let regions = &self.lexer.regions;
        let mut at = from;
        let mut level = usize::MIN;
        loop {
            let (emitted, level_from) = (self.out.len(), level);
            let mut best: Option<(usize, usize)> = None;
            for (index, (slot, region)) in self.cache.iter_mut().zip(regions).enumerate() {
                if region.scope.is_some_and(|scope| self.gap != Some(scope)) {
                    continue;
                }
                let found = match *slot {
                    Some(start) if start >= at => start,
                    Some(_) | None => {
                        let next = region
                            .open
                            .find_at(self.text, at)
                            .map_or(usize::MAX, |(start, _end)| start);
                        *slot = Some(next);
                        next
                    }
                };
                if found != usize::MAX && best.is_none_or(|(first, _index)| found < first) {
                    best = Some((found, index));
                }
            }
            let gap = best.map_or(self.text.len(), |(start, _index)| start);
            let limit = if stop {
                self.brace(at, gap, &mut level)
            } else {
                None
            };
            self.words(at, limit.map_or(gap, |end| end.min(gap)));
            if let Some(end) = limit {
                return end;
            }
            let Some((start, index)) = best else {
                return self.text.len();
            };
            let end = regions
                .get(index)
                .map_or(self.text.len(), |region| self.region(region, start));
            if end > start {
                if stop && let Some(region) = regions.get(index) {
                    self.open_braces(region, start, &mut level);
                }
                at = end;
            } else {
                let next = regions
                    .get(index)
                    .map_or(usize::MAX, |region| self.solid(region, start));
                if let Some(slot) = self.cache.get_mut(index) {
                    *slot = Some(next);
                }
                self.out.truncate(emitted);
                level = level_from;
            }
        }
    }

    fn nested(&mut self, depth: usize, from: usize) -> usize {
        self.nesting = depth;
        let used = self.lex(from, true);
        self.nesting = depth + usize::from(true);
        used
    }

    pub(crate) fn new(lexer: &'run Lexer, text: &'run str, rules: &'run SyntaxRuleSet) -> Self {
        Self {
            cache: lexer.regions.iter().map(|_region| None).collect(),
            gap: None,
            groups: None,
            stop: None,
            lexer,
            member: lexer.member.as_ref(),
            nesting: rules.nesting,
            newline: rules.newline.as_ref(),
            out: Vec::with_capacity(usize::MIN),
            text,
            word: &lexer.word,
        }
    }

    fn next_char(&self, at: usize) -> usize {
        at + self
            .text
            .get(at..)
            .and_then(|rest| rest.chars().next())
            .map_or_else(|| usize::from(true), char::len_utf8)
    }

    fn open_braces(&self, region: &Region, start: usize, level: &mut usize) {
        let (Some((open, close)), Some(groups), true) = (
            &self.lexer.braces,
            &self.groups,
            region.close.is_empty() && region.words.is_none() && !region.indent,
        ) else {
            return;
        };
        let Some(&Some((_start, end))) = groups.first() else {
            return;
        };
        let mut at = start;
        while at < end {
            match self.text.get(at..) {
                Some(rest) if rest.starts_with(close.as_ref()) => {
                    *level = level.saturating_sub(usize::from(true));
                }
                Some(rest) if rest.starts_with(open.as_ref()) => *level += usize::from(true),
                Some(_) | None => {}
            }
            at = self.next_char(at);
        }
    }

    fn opens_at(&self, region: &Region, at: usize, next_open: &mut Option<usize>) -> bool {
        let open = match *next_open {
            Some(found) if found >= at => found,
            Some(_) | None => {
                let found = region
                    .inner
                    .as_ref()
                    .map_or(&region.open, |inner| inner)
                    .find_at(self.text, at)
                    .map_or(usize::MAX, |(start, _end)| start);
                *next_open = Some(found);
                found
            }
        };
        open == at
    }

    fn region(&mut self, region: &'run Region, start: usize) -> usize {
        let mut groups = self.groups.take().map_or_else(
            || Vec::with_capacity(region.groups.len() + usize::from(true)),
            Vec::from,
        );
        let used = self.region_with(region, start, &mut groups);
        self.groups = Some(groups);
        used
    }

    fn region_with(
        &mut self,
        region: &'run Region,
        start: usize,
        groups: &mut Vec<Option<(usize, usize)>>,
    ) -> usize {
        let (mut closer, mut language) = (StrBuf::new(), StrBuf::new());
        if !region.open.captures_at(
            self.text,
            start,
            (&region.close, &region.embed),
            (&mut closer, &mut language, groups),
        ) {
            return self.next_char(start);
        }
        let Some(&Some((_start, open_end))) = groups.first() else {
            return self.next_char(start);
        };
        if let Some(words) = region.words
            && let Some((_open, close)) = &self.lexer.braces
            && let Some(depth) = self.nesting.checked_sub(usize::from(true))
        {
            let until =
                (!region.close.is_empty()).then(|| (closer.take(), region.escape.as_deref()));
            let mark = self.out.len();
            let outer_gap = self.gap.replace(words);
            let outer_stop = until.map(|until| self.stop.replace(until));
            let from = groups
                .get(region.groups.len() + usize::from(true))
                .copied()
                .flatten()
                .map_or(open_end, |(from, _to)| from);
            let used = self.nested(depth, from);
            self.gap = outer_gap;
            let skip = match outer_stop.map(|stop| match stop {
                Some(stop) => self.stop.replace(stop),
                None => self.stop.take(),
            }) {
                Some(Some((stop, _escape))) => self
                    .text
                    .get(used..)
                    .filter(|rest| rest.starts_with(stop.as_ref()))
                    .map_or(usize::MIN, |_rest| stop.len()),
                None if self
                    .text
                    .get(used..)
                    .is_some_and(|rest| rest.starts_with(close.as_ref())) =>
                {
                    close.len()
                }
                Some(None) | None => usize::MIN,
            };
            let end = (used + skip).min(self.text.len());
            self.hole(mark, region, start, end);
            self.emit(used, end, region.token);
            self.emit_groups(region, groups);
            return end;
        }
        let mut holes = Vec::with_capacity(usize::MIN);
        let (body_end, end) = if region.indent {
            let limit = self.indent_end(start, open_end);
            match self.body(region, open_end, limit, None, &mut holes) {
                Some((body_end, _end)) => (body_end, body_end),
                None => return open_end,
            }
        } else if region.close.is_empty() {
            let last = groups
                .iter()
                .skip(usize::from(true))
                .flatten()
                .map(|&(_from, to)| to)
                .max()
                .map_or(open_end, |to| to.max(start));
            (last, last)
        } else {
            let limit = self.text.len();
            match self.body(region, open_end, limit, Some(closer.as_str()), &mut holes) {
                Some(found) => found,
                None => return open_end,
            }
        };
        let (fill_start, fill_end) = match groups.get(usize::from(true)) {
            Some(&Some(group)) if region.close.is_empty() && !region.indent => group,
            Some(_) | None => (start, end),
        };
        self.fill(region, (fill_start, fill_end), &holes);
        self.emit_groups(region, groups);
        let (embed_start, embed_end) = if region.close.is_empty() && !region.indent {
            (fill_start, fill_end)
        } else {
            (open_end, body_end)
        };
        let cuts = self.cuts(region, fill_start, end);
        self.embed(
            region,
            language.take(),
            (embed_start, embed_end, end),
            &holes,
            &cuts,
        );
        end
    }

    pub(crate) fn run(mut self) -> Vec<Lexeme> {
        let _end = self.lex(usize::MIN, false);
        self.out
    }

    fn solid(&self, region: &Region, from: usize) -> usize {
        let mut at = self.next_char(from);
        while let Some((start, end)) = region.open.find_at(self.text, at) {
            if end > start {
                return start;
            }
            if start >= self.text.len() {
                break;
            }
            at = self.next_char(start);
        }
        usize::MAX
    }

    fn words(&mut self, from: usize, to: usize) {
        let Some(gap) = self.text.get(from..to) else {
            return;
        };
        for (start, word) in self.word.find_iter(gap) {
            let member = !self.member.is_empty()
                && gap
                    .get(..start)
                    .is_some_and(|before| before.ends_with(self.member));
            let index = match self.gap {
                _ if !member && self.lexer.keywords.contains(word) => self.lexer.keyword,
                Some(token) => token,
                None => self.lexer.identifier,
            };
            self.emit(from + start, from + start + word.len(), Some(index));
        }
    }
}
