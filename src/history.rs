use std::{collections::BTreeSet, iter::Peekable};

use serde::Serialize;

use crate::time_rules::{Catalog, Day, Rule, RuleValue};

#[derive(Serialize)]
pub struct Change<'a> {
    pub key: &'a str,
    pub before: Option<&'a Rule>,
    pub after: Option<&'a Rule>,
}

#[derive(Serialize)]
pub struct Comparison<'a> {
    pub before: Day,
    pub after: Day,
    pub before_known_on: Day,
    pub after_known_on: Day,
    pub changes: Vec<Change<'a>>,
}

pub fn diff(
    catalog: &Catalog,
    before: Day,
    after: Day,
    before_known_on: Day,
    after_known_on: Day,
) -> Comparison<'_> {
    let changes = catalog
        .groups()
        .filter_map(|(key, rules)| {
            let old = crate::time_rules::visible(rules, before, before_known_on);
            let new = crate::time_rules::visible(rules, after, after_known_on);
            (old.map(Rule::value_and_unit) != new.map(Rule::value_and_unit)).then_some(Change {
                key,
                before: old,
                after: new,
            })
        })
        .collect();
    Comparison {
        before,
        after,
        before_known_on,
        after_known_on,
        changes,
    }
}

#[derive(Serialize)]
pub struct Drift<'a> {
    pub key: &'a str,
    pub valid_from: Day,
    pub valid_until: Day,
    pub baseline: Option<RuleValue<'a>>,
    pub candidate: Option<RuleValue<'a>>,
}

#[derive(Serialize)]
pub struct GuardReport<'a> {
    pub known_on: Day,
    pub from: Day,
    pub until: Day,
    pub changes: Vec<Drift<'a>>,
}

pub fn compare<'a>(
    baseline: &'a Catalog,
    candidate: &'a Catalog,
    from: Day,
    until: Day,
    known_on: Day,
) -> Result<GuardReport<'a>, String> {
    if from >= until {
        return Err("--until must follow --from".to_owned());
    }

    let keys: BTreeSet<_> = baseline
        .groups()
        .chain(candidate.groups())
        .map(|(key, _)| key)
        .collect();
    let mut changes: Vec<Drift<'a>> = Vec::new();

    for key in keys {
        // At one knowledge date, the validated rules are sorted by effective
        // start and cannot overlap within a key.
        let mut baseline = baseline
            .rules(key)
            .iter()
            .filter(|r| r.known_on(known_on))
            .peekable();
        let mut candidate = candidate
            .rules(key)
            .iter()
            .filter(|r| r.known_on(known_on))
            .peekable();
        let mut day = from;

        while day < until {
            let (old, end_old) = section_at(&mut baseline, day, until);
            let (new, end_new) = section_at(&mut candidate, day, until);
            let end = end_old.min(end_new);

            if old != new {
                if let Some(previous) = changes.last_mut()
                    && previous.key == key
                    && previous.valid_until == day
                    && previous.baseline == old
                    && previous.candidate == new
                {
                    previous.valid_until = end;
                } else {
                    changes.push(Drift {
                        key,
                        valid_from: day,
                        valid_until: end,
                        baseline: old,
                        candidate: new,
                    });
                }
            }
            day = end;
        }
    }

    Ok(GuardReport {
        known_on,
        from,
        until,
        changes,
    })
}

fn section_at<'a>(
    rules: &mut Peekable<impl Iterator<Item = &'a Rule>>,
    day: Day,
    limit: Day,
) -> (Option<RuleValue<'a>>, Day) {
    while rules
        .peek()
        .is_some_and(|rule| rule.valid_until.is_some_and(|until| until <= day))
    {
        rules.next();
    }

    match rules.peek().copied() {
        Some(rule) if rule.valid_from <= day => (
            Some(rule.value_and_unit()),
            rule.valid_until.unwrap_or(limit).min(limit),
        ),
        Some(rule) => (None, rule.valid_from.min(limit)),
        None => (None, limit),
    }
}
