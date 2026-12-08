//! Property tests: random but valid rule tables, checked against a
//! brute-force reading of the same rows.

use asof_contract::history;
use asof_contract::time_rules::{Catalog, Day};
use asof_contract::timeline;
use proptest::prelude::*;

/// Day number `n` after 2020-01-01.
fn day(n: u32) -> Day {
    let base = chrono::NaiveDate::from_ymd_opt(2020, 1, 1).expect("date");
    (base + chrono::Days::new(u64::from(n)))
        .format("%Y-%m-%d")
        .to_string()
        .parse()
        .expect("valid day")
}

/// One generated row: key, effective and knowledge intervals as day
/// numbers (`None` = open), value.
#[derive(Clone, Debug)]
struct Row {
    key: &'static str,
    valid: (u32, Option<u32>),
    known: (u32, Option<u32>),
    value: u32,
}

/// A valid table: per key, contiguous effective segments; per segment, a
/// chain of versions whose knowledge intervals follow each other, the last
/// one open. Overlap is impossible by construction.
fn table() -> impl Strategy<Value = Vec<Row>> {
    let key_rows = |key: &'static str| {
        (
            prop::collection::vec(1u32..60, 1..5),
            prop::collection::vec(prop::collection::vec(1u32..40, 1..4), 4),
            any::<bool>(),
        )
            .prop_map(move |(lengths, knowledge, open_last)| {
                let mut rows = Vec::new();
                let mut start = 0;
                for (i, len) in lengths.iter().enumerate() {
                    let last = i + 1 == lengths.len();
                    let end = if last && open_last {
                        None
                    } else {
                        Some(start + len)
                    };
                    let mut known = start / 2;
                    let gaps = &knowledge[i % knowledge.len()];
                    for (v, gap) in gaps.iter().enumerate() {
                        let until = (v + 1 < gaps.len()).then(|| known + gap);
                        rows.push(Row {
                            key,
                            valid: (start, end),
                            known: (known, until),
                            value: (i * 10 + v) as u32,
                        });
                        if let Some(u) = until {
                            known = u;
                        }
                    }
                    start += len;
                }
                rows
            })
    };
    (key_rows("alpha"), key_rows("beta")).prop_map(|(mut a, b)| {
        a.extend(b);
        a
    })
}

fn csv(rows: &[Row]) -> String {
    let end = |d: Option<u32>| d.map(|d| day(d).to_string()).unwrap_or_default();
    let mut out =
        String::from("key,valid_from,valid_until,known_from,known_until,value,unit,source\n");
    for r in rows {
        out.push_str(&format!(
            "{},{},{},{},{},{},EUR,synthetic\n",
            r.key,
            day(r.valid.0),
            end(r.valid.1),
            day(r.known.0),
            end(r.known.1),
            r.value
        ));
    }
    out
}

fn within(n: u32, (from, until): (u32, Option<u32>)) -> bool {
    from <= n && until.is_none_or(|u| n < u)
}

/// What a lookup must return, read straight from the rows.
fn brute_force(rows: &[Row], key: &str, on: u32, known_on: u32) -> Option<String> {
    let hits: Vec<&Row> = rows
        .iter()
        .filter(|r| r.key == key && within(on, r.valid) && within(known_on, r.known))
        .collect();
    assert!(hits.len() <= 1, "generator produced an overlap");
    hits.first().map(|r| r.value.to_string())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    #[test]
    fn lookups_match_a_brute_force_reading(rows in table(), probes in prop::collection::vec((0u32..400, 0u32..400), 40)) {
        let catalog = Catalog::from_reader(csv(&rows).as_bytes()).expect("generated tables are valid");
        prop_assert_eq!(catalog.rule_count(), rows.len());
        for key in ["alpha", "beta"] {
            for &(on, known) in &probes {
                let got = catalog.get(key, day(on), day(known)).map(|r| r.value_and_unit().value.to_owned());
                prop_assert_eq!(&got, &brute_force(&rows, key, on, known));
                // explain selects exactly the row get returns.
                let explained = timeline::explain(key, catalog.rules(key), day(on), day(known));
                let selected = explained.rows.iter().filter(|r| r.verdict == timeline::Verdict::Selected).count();
                prop_assert_eq!(selected, usize::from(got.is_some()));
            }
        }
    }

    #[test]
    fn a_table_never_drifts_from_itself(rows in table(), from in 0u32..200, len in 1u32..200, known in 0u32..400) {
        let text = csv(&rows);
        let a = Catalog::from_reader(text.as_bytes()).expect("valid");
        let b = Catalog::from_reader(text.as_bytes()).expect("valid");
        let report = history::compare(&a, &b, day(from), day(from + len), day(known)).expect("range");
        prop_assert!(report.changes.is_empty());
    }

    #[test]
    fn changing_one_visible_value_is_caught(rows in table(), pick in any::<prop::sample::Index>(), known in 0u32..400) {
        let visible: Vec<usize> = (0..rows.len()).filter(|&i| within(known, rows[i].known)).collect();
        prop_assume!(!visible.is_empty());
        let i = visible[pick.index(visible.len())];
        let mut changed = rows.clone();
        changed[i].value += 1000;
        let a = Catalog::from_reader(csv(&rows).as_bytes()).expect("valid");
        let b = Catalog::from_reader(csv(&changed).as_bytes()).expect("valid");
        let from = rows[i].valid.0;
        let until = rows[i].valid.1.unwrap_or(from + 30);
        let report = history::compare(&a, &b, day(from), day(until), day(known)).expect("range");
        prop_assert!(!report.changes.is_empty(), "row {} changed but the guard saw nothing", i);
        prop_assert!(report.changes.iter().all(|c| c.key == rows[i].key));
    }

    #[test]
    fn days_round_trip(n in 0u32..2_900_000) {
        let d = day(n % 2_900_000);
        let text = d.to_string();
        prop_assert_eq!(text.parse::<Day>().expect("parses"), d);
    }

    #[test]
    fn timeline_keeps_every_row(rows in table()) {
        let catalog = Catalog::from_reader(csv(&rows).as_bytes()).expect("valid");
        for key in ["alpha", "beta"] {
            let t = timeline::timeline(key, catalog.rules(key));
            prop_assert_eq!(t.entries.len(), rows.iter().filter(|r| r.key == key).count());
            let svg = timeline::timeline_svg(&t);
            prop_assert_eq!(svg.matches("<rect x=").count(), t.entries.len());
        }
    }
}
