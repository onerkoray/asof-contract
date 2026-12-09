//! The asof-contract rule engine for the browser workbench. One `Workbench`
//! holds a parsed rule table; every answer on the page comes from these
//! functions, not from JavaScript re-implementations.

use asof_contract::{
    export::{self, Dialect},
    history, lint,
    time_rules::{Catalog, Day},
    timeline,
};
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn day(text: &str) -> Result<Day, String> {
    text.parse()
}

fn json(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string(value).map_err(|err| err.to_string())
}

fn dialect(name: &str) -> Result<Dialect, String> {
    match name {
        "postgres" => Ok(Dialect::Postgres),
        "sqlite" => Ok(Dialect::Sqlite),
        "mysql" => Ok(Dialect::Mysql),
        "sqlserver" => Ok(Dialect::SqlServer),
        other => Err(format!("unknown SQL dialect {other:?}")),
    }
}

#[wasm_bindgen]
pub struct Workbench {
    catalog: Catalog,
}

#[wasm_bindgen]
impl Workbench {
    /// Parses and validates a rule table (same checks as `asof-contract check`).
    #[wasm_bindgen(constructor)]
    pub fn new(csv: &[u8]) -> Result<Workbench, String> {
        Ok(Workbench {
            catalog: Catalog::from_reader(csv)?,
        })
    }

    /// Every key with its rows in history order.
    pub fn timelines(&self) -> Result<String, String> {
        let all: Vec<_> = self
            .catalog
            .groups()
            .map(|(key, rules)| timeline::timeline(key, rules))
            .collect();
        json(&all)
    }

    /// Why each row of a key was or was not the answer on `on`, known on `known_on`.
    pub fn explain(&self, key: &str, on: &str, known_on: &str) -> Result<String, String> {
        json(&timeline::explain(
            key,
            self.catalog.rules(key),
            day(on)?,
            day(known_on)?,
        ))
    }

    /// Changes between two (effective, knowledge) date pairs.
    pub fn diff(
        &self,
        before: &str,
        after: &str,
        known_before: &str,
        known_after: &str,
    ) -> Result<String, String> {
        json(&history::diff(
            &self.catalog,
            day(before)?,
            day(after)?,
            day(known_before)?,
            day(known_after)?,
        ))
    }

    /// Lint findings; `max_retroactive_days` below zero turns that check off.
    pub fn lint(&self, max_retroactive_days: i32) -> Result<String, String> {
        let options = lint::Options {
            max_retroactive_days: (max_retroactive_days >= 0)
                .then_some(i64::from(max_retroactive_days)),
            ..Default::default()
        };
        json(&lint::lint(&self.catalog, &options))
    }

    /// `None` when every key has a value throughout `[from, until)` at `known_on`.
    pub fn coverage(
        &self,
        from: &str,
        until: &str,
        known_on: &str,
    ) -> Result<Option<String>, String> {
        Ok(self
            .catalog
            .check_coverage(day(from)?, day(until)?, day(known_on)?)
            .err())
    }

    /// The table as SQL, with the as-of query to read it.
    pub fn export(
        &self,
        dialect_name: &str,
        table: &str,
        enforce_overlap: bool,
    ) -> Result<String, String> {
        let dialect = dialect(dialect_name)?;
        Ok(export::export(
            &self.catalog,
            &export::Options {
                dialect,
                table,
                enforce_overlap,
            },
        ))
    }
}

/// The canonical as-of query for an exported table.
#[wasm_bindgen]
pub fn query(dialect_name: &str, table: &str) -> Result<String, String> {
    Ok(export::query(dialect(dialect_name)?, table))
}

/// Compares two snapshots over an effective interval at one knowledge date.
#[wasm_bindgen]
pub fn guard(
    baseline: &[u8],
    candidate: &[u8],
    from: &str,
    until: &str,
    known_on: &str,
) -> Result<String, String> {
    let baseline = Catalog::from_reader(baseline).map_err(|err| format!("Baseline: {err}"))?;
    let candidate = Catalog::from_reader(candidate).map_err(|err| format!("Candidate: {err}"))?;
    let report = history::compare(
        &baseline,
        &candidate,
        day(from)?,
        day(until)?,
        day(known_on)?,
    )?;
    json(&report)
}

/// The engine version, for the page footer.
#[wasm_bindgen]
pub fn version() -> String {
    asof_contract::VERSION.to_owned()
}
