//! `explain` and `timeline`: why a lookup returned what it did, and the
//! whole bitemporal history of one key.

use std::fmt::Write as _;

use serde::Serialize;

use crate::time_rules::{Day, Rule};

/// Why a row was or was not the answer to a lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Selected,
    NotYetKnown,
    NoLongerKnown,
    NotYetEffective,
    NoLongerEffective,
}

impl Verdict {
    pub fn describe(self) -> &'static str {
        match self {
            Verdict::Selected => "selected",
            Verdict::NotYetKnown => "not yet known on the knowledge date",
            Verdict::NoLongerKnown => "superseded before the knowledge date",
            Verdict::NotYetEffective => "not yet effective on the date",
            Verdict::NoLongerEffective => "no longer effective on the date",
        }
    }
}

#[derive(Serialize)]
pub struct Considered<'a> {
    pub row: u64,
    pub verdict: Verdict,
    pub rule: &'a Rule,
}

#[derive(Serialize)]
pub struct Explanation<'a> {
    pub key: &'a str,
    pub on: Day,
    pub known_on: Day,
    pub selected: Option<u64>,
    pub rows: Vec<Considered<'a>>,
}

/// Every row of a key, with the reason it was or was not selected. The
/// knowledge axis is judged first: a row nobody knew about yet cannot apply.
pub fn explain<'a>(key: &'a str, rules: &'a [Rule], on: Day, known_on: Day) -> Explanation<'a> {
    let rows: Vec<Considered<'a>> = rules
        .iter()
        .map(|rule| {
            let verdict = if known_on < rule.known_from() {
                Verdict::NotYetKnown
            } else if !rule.known_on(known_on) {
                Verdict::NoLongerKnown
            } else if on < rule.valid_from {
                Verdict::NotYetEffective
            } else if !rule.effective_on(on) {
                Verdict::NoLongerEffective
            } else {
                Verdict::Selected
            };
            Considered {
                row: rule.row(),
                verdict,
                rule,
            }
        })
        .collect();
    let selected = rows
        .iter()
        .find(|r| r.verdict == Verdict::Selected)
        .map(|r| r.row);
    Explanation {
        key,
        on,
        known_on,
        selected,
        rows,
    }
}

/// One row of a key's history.
#[derive(Serialize)]
pub struct Entry<'a> {
    pub row: u64,
    pub rule: &'a Rule,
    /// Days between the start of effect and the day the row became known;
    /// positive for a retroactive row (known after it took effect).
    pub retroactive_days: i64,
    /// The row was superseded (its knowledge interval closed).
    pub superseded: bool,
}

#[derive(Serialize)]
pub struct Timeline<'a> {
    pub key: &'a str,
    pub entries: Vec<Entry<'a>>,
}

pub fn timeline<'a>(key: &'a str, rules: &'a [Rule]) -> Timeline<'a> {
    let mut entries: Vec<Entry<'a>> = rules
        .iter()
        .map(|rule| Entry {
            row: rule.row(),
            rule,
            retroactive_days: rule.valid_from.days_until(rule.known_from()).max(0),
            superseded: rule.known_until().is_some(),
        })
        .collect();
    entries.sort_by_key(|e| (e.rule.valid_from, e.rule.known_from(), e.row));
    Timeline { key, entries }
}

fn end(day: Option<Day>) -> String {
    day.map_or_else(|| "open".to_owned(), |d| d.to_string())
}

pub fn explanation_markdown(e: &Explanation<'_>, text: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "### Why {} on {} as known on {}\n",
        text(e.key),
        e.on,
        e.known_on
    );
    match e.selected {
        Some(row) => {
            let _ = writeln!(out, "Row {row} applies.\n");
        }
        None => {
            let _ = writeln!(out, "No row applies.\n");
        }
    }
    let _ = writeln!(
        out,
        "| Row | Effective | Known | Value | Verdict |\n|---|---|---|---|---|"
    );
    for c in &e.rows {
        let v = c.rule.value_and_unit();
        let _ = writeln!(
            out,
            "| {} | {} to {} | {} to {} | {} {} | {} |",
            c.row,
            c.rule.valid_from,
            end(c.rule.valid_until),
            c.rule.known_from(),
            end(c.rule.known_until()),
            text(v.value),
            text(v.unit),
            c.verdict.describe()
        );
    }
    out
}

pub fn timeline_markdown(t: &Timeline<'_>, text: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "### History of {}\n", text(t.key));
    let _ = writeln!(
        out,
        "| Row | Effective | Known | Value | Note |\n|---|---|---|---|---|"
    );
    for e in &t.entries {
        let v = e.rule.value_and_unit();
        let mut notes = Vec::new();
        if e.retroactive_days > 0 {
            notes.push(format!(
                "known {} day(s) after taking effect",
                e.retroactive_days
            ));
        }
        if e.superseded {
            notes.push("superseded".to_owned());
        }
        let _ = writeln!(
            out,
            "| {} | {} to {} | {} to {} | {} {} | {} |",
            e.row,
            e.rule.valid_from,
            end(e.rule.valid_until),
            e.rule.known_from(),
            end(e.rule.known_until()),
            text(v.value),
            text(v.unit),
            notes.join("; ")
        );
    }
    out
}

fn xml(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            '\'' => "&#39;".to_owned(),
            c if c.is_control() => " ".to_owned(),
            c => c.to_string(),
        })
        .collect()
}

/// One axis of the chart: maps days to pixels between `lo` and `hi`.
struct Axis {
    first: Day,
    span: f64,
    lo: f64,
    hi: f64,
    ticks: Vec<Day>,
}

impl Axis {
    fn new(mut days: Vec<Day>, lo: f64, hi: f64) -> Self {
        days.sort();
        days.dedup();
        let first = days[0];
        let last = days[days.len() - 1];
        // Room past the last date for open ends.
        let span = (first.days_until(last).max(1) as f64) * 1.2;
        Self {
            first,
            span,
            lo,
            hi,
            ticks: days,
        }
    }

    fn at(&self, day: Day) -> f64 {
        self.lo + self.first.days_until(day) as f64 / self.span * (self.hi - self.lo)
    }
}

/// A label that fits `width` pixels at about 6.2 px per character: value
/// and unit, else the value, else nothing.
fn fit(value: &str, unit: &str, width: f64) -> Option<String> {
    let room = ((width - 10.0) / 6.2).floor() as usize;
    let full = format!("{value} {unit}");
    if full.chars().count() <= room {
        Some(full)
    } else if value.chars().count() <= room {
        Some(value.to_owned())
    } else {
        None
    }
}

/// The key's history drawn on the bitemporal plane: effective time across,
/// knowledge time up. Each row is a rectangle; an open end runs to the edge
/// of the chart and is drawn dashed. A retroactive correction shows as a
/// rectangle that starts above the effective date it covers.
pub fn timeline_svg(t: &Timeline<'_>) -> String {
    const W: f64 = 760.0;
    const H: f64 = 440.0;
    const LEFT: f64 = 100.0;
    const RIGHT: f64 = 24.0;
    const TOP: f64 = 48.0;
    const BOTTOM: f64 = 72.0;
    if t.entries.is_empty() {
        return String::new();
    }
    let valid = Axis::new(
        t.entries
            .iter()
            .flat_map(|e| [Some(e.rule.valid_from), e.rule.valid_until])
            .flatten()
            .collect(),
        LEFT,
        W - RIGHT,
    );
    let known = Axis::new(
        t.entries
            .iter()
            .flat_map(|e| [Some(e.rule.known_from()), e.rule.known_until()])
            .flatten()
            .collect(),
        H - BOTTOM,
        TOP,
    );
    let ink = "#1d1d1f";
    let quiet = "#6e6e73";
    let grid = "#e5e5ea";
    let palette = [
        "#2f6fdb", "#d9822b", "#2e9e6b", "#b1478e", "#6d5fd3", "#c0392b",
    ];
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" font-family=\"system-ui, sans-serif\" font-size=\"11\" role=\"img\" aria-label=\"Bitemporal history of {key}\"><rect width=\"{W}\" height=\"{H}\" fill=\"#ffffff\"/><text x=\"{LEFT}\" y=\"26\" font-size=\"14\" font-weight=\"600\" fill=\"{ink}\">{key}</text>",
        key = xml(t.key)
    );
    for d in &valid.ticks {
        let x = valid.at(*d);
        let base = H - BOTTOM;
        let _ = write!(
            out,
            "<line x1=\"{x:.1}\" y1=\"{TOP}\" x2=\"{x:.1}\" y2=\"{base}\" stroke=\"{grid}\"/><text x=\"{x:.1}\" y=\"{ty}\" text-anchor=\"end\" transform=\"rotate(-35 {x:.1} {ty})\" fill=\"{quiet}\">{d}</text>",
            ty = base + 16.0
        );
    }
    for d in &known.ticks {
        let y = known.at(*d);
        let _ = write!(
            out,
            "<line x1=\"{LEFT}\" y1=\"{y:.1}\" x2=\"{x2}\" y2=\"{y:.1}\" stroke=\"{grid}\"/><text x=\"{tx}\" y=\"{ty:.1}\" text-anchor=\"end\" fill=\"{quiet}\">{d}</text>",
            x2 = W - RIGHT,
            tx = LEFT - 8.0,
            ty = y + 4.0
        );
    }
    let _ = write!(
        out,
        "<line x1=\"{LEFT}\" y1=\"{b}\" x2=\"{r}\" y2=\"{b}\" stroke=\"{quiet}\"/><line x1=\"{LEFT}\" y1=\"{TOP}\" x2=\"{LEFT}\" y2=\"{b}\" stroke=\"{quiet}\"/><text x=\"{r}\" y=\"{ly}\" text-anchor=\"end\" fill=\"{quiet}\">effective from →</text><text x=\"14\" y=\"{b}\" fill=\"{quiet}\" transform=\"rotate(-90 14 {b})\">known from →</text>",
        b = H - BOTTOM,
        r = W - RIGHT,
        ly = H - 8.0
    );
    for (i, e) in t.entries.iter().enumerate() {
        let color = palette[i % palette.len()];
        let x0 = valid.at(e.rule.valid_from);
        let x1 = e.rule.valid_until.map_or(W - RIGHT, |d| valid.at(d));
        let y0 = known.at(e.rule.known_from());
        let y1 = e.rule.known_until().map_or(TOP, |d| known.at(d));
        let (w, h) = ((x1 - x0).max(2.0), (y0 - y1).max(2.0));
        let v = e.rule.value_and_unit();
        let _ = write!(
            out,
            "<g><title>row {}: {} {}, effective {} to {}, known {} to {}</title><rect x=\"{x0:.1}\" y=\"{y1:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"{color}\" fill-opacity=\"0.16\"/>",
            e.row,
            xml(v.value),
            xml(v.unit),
            e.rule.valid_from,
            end(e.rule.valid_until),
            e.rule.known_from(),
            end(e.rule.known_until()),
        );
        // Closed edges solid, open edges dashed.
        let edges = [
            (x0, y0, x1, y0, false),
            (x0, y0, x0, y1, false),
            (x1, y0, x1, y1, e.rule.valid_until.is_none()),
            (x0, y1, x1, y1, e.rule.known_until().is_none()),
        ];
        for (ax, ay, bx, by, open) in edges {
            let _ = write!(
                out,
                "<line x1=\"{ax:.1}\" y1=\"{ay:.1}\" x2=\"{bx:.1}\" y2=\"{by:.1}\" stroke=\"{color}\" stroke-width=\"1.5\"{}/>",
                if open {
                    " stroke-dasharray=\"5 4\""
                } else {
                    ""
                }
            );
        }
        if h > 16.0
            && let Some(label) = fit(&xml(v.value), &xml(v.unit), w)
        {
            let _ = write!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{ink}\">{label}</text>",
                x0 + 6.0,
                y0 - 6.0
            );
        }
        out.push_str("</g>");
    }
    out.push_str("</svg>\n");
    out
}
