//! `lint`: findings that are valid CSV but likely mistakes in a rule table.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::time_rules::{Catalog, Day, Rule};

/// The checks `lint` runs.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lint {
    /// One key uses more than one unit.
    MixedUnits,
    /// At the latest knowledge date, a key has a hole between its first and
    /// last effective dates.
    EffectiveGap,
    /// A row was superseded and nothing known from that day covers its
    /// effective dates: the value was withdrawn, not corrected.
    Withdrawn,
    /// A row became known more than `--max-retroactive-days` after it took
    /// effect.
    LateCorrection,
}

impl Lint {
    pub const ALL: [Lint; 4] = [
        Lint::MixedUnits,
        Lint::EffectiveGap,
        Lint::Withdrawn,
        Lint::LateCorrection,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Lint::MixedUnits => "mixed-units",
            Lint::EffectiveGap => "effective-gap",
            Lint::Withdrawn => "withdrawn",
            Lint::LateCorrection => "late-correction",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.id() == id)
    }
}

#[derive(Debug, Serialize)]
pub struct Finding {
    pub lint: Lint,
    pub key: String,
    pub rows: Vec<u64>,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct Options {
    pub allow: BTreeSet<Lint>,
    pub max_retroactive_days: Option<i64>,
}

fn end(day: Option<Day>) -> String {
    day.map_or_else(|| "open".to_owned(), |d| d.to_string())
}

fn overlaps(a: &Rule, from: Day, until: Option<Day>) -> bool {
    let a_before_b_ends = until.is_none_or(|u| a.valid_from < u);
    let b_before_a_ends = a.valid_until.is_none_or(|u| from < u);
    a_before_b_ends && b_before_a_ends
}

pub fn lint(catalog: &Catalog, options: &Options) -> Vec<Finding> {
    let on = |l: Lint| !options.allow.contains(&l);
    let mut out = Vec::new();
    for (key, rules) in catalog.groups() {
        if on(Lint::MixedUnits) {
            let units: BTreeSet<&str> = rules.iter().map(|r| r.value_and_unit().unit).collect();
            if units.len() > 1 {
                out.push(Finding {
                    lint: Lint::MixedUnits,
                    key: key.to_owned(),
                    rows: rules.iter().map(Rule::row).collect(),
                    message: format!(
                        "uses {} units: {}",
                        units.len(),
                        units.into_iter().collect::<Vec<_>>().join(", ")
                    ),
                });
            }
        }
        if on(Lint::Withdrawn) {
            for r in rules {
                let Some(gone) = r.known_until() else {
                    continue;
                };
                let replaced = rules.iter().any(|other| {
                    other.known_on(gone) && overlaps(other, r.valid_from, r.valid_until)
                });
                if !replaced {
                    out.push(Finding {
                        lint: Lint::Withdrawn,
                        key: key.to_owned(),
                        rows: vec![r.row()],
                        message: format!(
                            "superseded on {gone} with nothing known from that day for {} to {}",
                            r.valid_from,
                            end(r.valid_until)
                        ),
                    });
                }
            }
        }
        if on(Lint::EffectiveGap) {
            // The latest knowledge: rows still open on the knowledge axis.
            let mut current: Vec<&Rule> =
                rules.iter().filter(|r| r.known_until().is_none()).collect();
            current.sort_by_key(|r| r.valid_from);
            for pair in current.windows(2) {
                if let Some(until) = pair[0].valid_until
                    && until < pair[1].valid_from
                {
                    out.push(Finding {
                        lint: Lint::EffectiveGap,
                        key: key.to_owned(),
                        rows: vec![pair[0].row(), pair[1].row()],
                        message: format!("no value from {until} until {}", pair[1].valid_from),
                    });
                }
            }
        }
        if let (true, Some(max)) = (on(Lint::LateCorrection), options.max_retroactive_days) {
            for r in rules {
                let late = r.valid_from.days_until(r.known_from());
                if late > max {
                    out.push(Finding {
                        lint: Lint::LateCorrection,
                        key: key.to_owned(),
                        rows: vec![r.row()],
                        message: format!(
                            "known on {}, {late} day(s) after taking effect on {} (limit {max})",
                            r.known_from(),
                            r.valid_from
                        ),
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| (&a.key, a.lint, &a.rows).cmp(&(&b.key, b.lint, &b.rows)));
    out
}
