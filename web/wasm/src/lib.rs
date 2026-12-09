use asof_contract::{history, time_rules::Catalog};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn diff(
    csv: &[u8],
    before: &str,
    after: &str,
    known_before: &str,
    known_after: &str,
) -> Result<String, String> {
    let catalog = Catalog::from_reader(csv)?;
    let report = history::diff(
        &catalog,
        before.parse()?,
        after.parse()?,
        known_before.parse()?,
        known_after.parse()?,
    );
    serde_json::to_string(&report).map_err(|err| err.to_string())
}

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
        from.parse()?,
        until.parse()?,
        known_on.parse()?,
    )?;
    serde_json::to_string(&report).map_err(|err| err.to_string())
}
