use crate::model::{CommitConfig, GitFault, Hit, Problem, WordConfig};
use crate::shared::{Pattern, Str};

#[derive(Debug)]
pub struct Commit;

impl Commit {
    pub fn check(
        rules: &CommitConfig,
        text_rules: &WordConfig,
        text: &str,
        hits: &mut Vec<Hit<'_>>,
    ) {
        let mut lines = text
            .lines()
            .zip(text_rules.first_line..)
            .skip_while(|(line, _number)| line.trim().is_empty());
        let Some((subject, number)) = lines.next() else {
            return;
        };
        let skip = rules.skip.is_match(subject);
        hits.retain(|hit| !skip || hit.line != number);
        let mut found = Vec::with_capacity(usize::MIN);
        let subject = Self::cut_suffix(&rules.suffix, subject);
        let chars = subject.chars().count();
        if !skip && chars > rules.max_subject_chars {
            found.push(GitFault::Long {
                chars,
                limit: rules.max_subject_chars,
            });
        }
        if !skip {
            Self::form(rules, subject, &mut found);
        }
        hits.extend(found.into_iter().map(|fault| Hit {
            line: number,
            col: text_rules.first_col,
            problem: Problem::Git(fault),
        }));
        if let Some((_next, line)) = lines.next().filter(|(next, _line)| !next.trim().is_empty()) {
            hits.push(Hit {
                line,
                col: text_rules.first_col,
                problem: Problem::Git(GitFault::Gap),
            });
        }
        hits.sort();
    }

    pub fn clean(rules: &CommitConfig, text_rules: &WordConfig, text: &str) -> Str {
        let from: Vec<usize> = (usize::MIN..text.len()).collect();
        let (kept, _map) = Pattern::strip_all(&rules.strip, text, &from, text_rules);
        Str::from(kept.as_ref())
    }

    fn copy(list: &[Str]) -> Vec<Str> {
        list.iter().map(|item| Str::from(item.as_ref())).collect()
    }

    fn cut_suffix<'text>(suffix: &Pattern, subject: &'text str) -> &'text str {
        let mut kept = subject;
        while let Some(rest) = suffix
            .find_iter(kept)
            .last()
            .filter(|(start, found)| !found.is_empty() && start + found.len() == kept.len())
            .and_then(|(start, _found)| kept.get(..start))
        {
            kept = rest;
        }
        kept
    }

    fn form(rules: &CommitConfig, subject: &str, found: &mut Vec<GitFault>) {
        if rules.types.is_empty() {
            return;
        }
        let groups: Vec<&str> = rules
            .subject
            .groups(subject)
            .filter_map(|(_slot, start, end)| subject.get(start..end))
            .collect();
        let (name, scope, description) = match groups.as_slice() {
            [name, description] => (*name, None, *description),
            [name, scope, description] => (*name, Some(*scope), *description),
            _ => return found.push(GitFault::Form),
        };
        if !rules.types.iter().any(|known| known.as_ref() == name) {
            found.push(GitFault::Type {
                name: Str::from(name),
                types: Self::copy(&rules.types),
            });
        }
        match scope {
            None if rules.require_scope => found.push(GitFault::NoScope),
            Some(scope) if !rules.scope.is_match(scope) => found.push(GitFault::ScopeForm {
                scope: Str::from(scope),
                pattern: Str::from(rules.scope.text()),
            }),
            Some(scope)
                if !rules.scopes.is_empty()
                    && !rules.scopes.iter().any(|known| known.as_ref() == scope) =>
            {
                found.push(GitFault::Scope {
                    scope: Str::from(scope),
                    scopes: Self::copy(&rules.scopes),
                });
            }
            None | Some(_) => (),
        }
        if !rules.description.is_match(description) {
            found.push(GitFault::Description {
                pattern: Str::from(rules.description.text()),
            });
        }
    }

    pub fn split(log: &str) -> Vec<(&str, &str)> {
        let mut parts = log.split(char::MIN);
        let mut found = Vec::with_capacity(usize::MIN);
        while let (Some(label), Some(message)) = (parts.next(), parts.next()) {
            found.push((label, message));
        }
        found
    }
}
