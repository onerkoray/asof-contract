use std::process::{Command, Output};

use serde_json::Value;

const BORDRO: &str = "examples/bordro-2023.csv";
const RETROACTIVE: &str = "examples/retroactive.csv";
const HISTORY: &str = "examples/bordro-motoru-history.csv";

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_asof-contract"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run CLI")
}

fn expect_ok(output: Output) -> Vec<u8> {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn json(args: &[&str]) -> Value {
    serde_json::from_slice(&expect_ok(cli(args))).expect("valid JSON")
}

#[test]
fn bordro_motoru_boundary_and_full_year_coverage() {
    expect_ok(cli(&[
        "check",
        BORDRO,
        "--cover-from",
        "2023-01-01",
        "--cover-until",
        "2024-01-01",
        "--known-on",
        "2026-12-08",
    ]));

    let result = json(&[
        "diff",
        BORDRO,
        "--before",
        "2023-06-30",
        "--after",
        "2023-07-01",
        "--known-on",
        "2026-12-08",
        "--format",
        "json",
    ]);

    let changes = result["changes"].as_array().expect("array of changes");
    let expected = [
        ("minimum-wage-gross", "10008.00", "13414.50"),
        ("severance-ceiling", "19982.83", "23489.83"),
        ("sgk-contribution-ceiling", "75060.00", "100608.90"),
    ];
    assert_eq!(changes.len(), expected.len());
    for (change, (key, before, after)) in changes.iter().zip(expected) {
        assert_eq!(change["key"], key);
        assert_eq!(change["before"]["value"], before);
        assert_eq!(change["after"]["value"], after);
        assert_eq!(change["before"]["valid_until"], "2023-07-01");
        assert_eq!(change["after"]["valid_from"], "2023-07-01");
        assert!(
            change["after"]["source"]
                .as_str()
                .unwrap()
                .starts_with("https://")
        );
    }
}

#[test]
fn past_lookup_keeps_the_pre_correction_value() {
    let original = json(&[
        "get",
        RETROACTIVE,
        "--key",
        "starter-plan",
        "--on",
        "2025-07-01",
        "--known-on",
        "2025-08-14",
    ]);
    assert_eq!(original["value"], "19.00");

    let revision = json(&[
        "diff",
        RETROACTIVE,
        "--before",
        "2025-07-01",
        "--after",
        "2025-07-01",
        "--known-on",
        "2025-08-14",
        "--after-known-on",
        "2025-08-15",
        "--format",
        "json",
    ]);
    assert_eq!(revision["changes"][0]["before"]["value"], "19.00");
    assert_eq!(revision["changes"][0]["after"]["value"], "20.00");
}

#[test]
fn rejects_conflicting_rows_on_both_axes() {
    let output = cli(&["check", "tests/fixtures/overlap.csv"]);
    assert_eq!(output.status.code(), Some(1));
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("overlapping effective and knowledge dates"));
    assert!(error.contains("rows 2 and 3"), "{error}");
}

#[test]
fn a_gap_is_reported_on_the_first_uncovered_day() {
    let output = cli(&[
        "check",
        RETROACTIVE,
        "--cover-from",
        "2025-06-30",
        "--cover-until",
        "2025-07-02",
        "--known-on",
        "2025-06-30",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("coverage gap for \"starter-plan\" on 2025-06-30")
    );
}

#[test]
fn distinguishes_invalid_dates_from_missing_rule() {
    let invalid = cli(&[
        "get",
        BORDRO,
        "--key",
        "minimum-wage-gross",
        "--on",
        "2023-02-29",
        "--known-on",
        "2026-12-08",
    ]);
    assert_eq!(invalid.status.code(), Some(2));
    let missing = cli(&[
        "get",
        RETROACTIVE,
        "--key",
        "starter-plan",
        "--on",
        "2025-07-01",
        "--known-on",
        "2025-06-14",
    ]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("no rule"));
}

#[test]
fn history_guard_preserves_the_original_snapshot() {
    let mut args = [
        "guard",
        "examples/retroactive-before.csv",
        RETROACTIVE,
        "--from",
        "2025-06-30",
        "--until",
        "2026-01-01",
        "--known-on",
        "2025-08-14",
        "--format",
        "json",
    ];
    let report = json(&args);
    assert!(report["changes"].as_array().unwrap().is_empty());

    args[8] = "2025-08-15";
    let output = cli(&args);
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stderr.is_empty());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        report["changes"],
        serde_json::json!([{
            "key": "starter-plan",
            "valid_from": "2025-07-01",
            "valid_until": "2026-01-01",
            "baseline": {"value": "19.00", "unit": "USD/month"},
            "candidate": {"value": "20.00", "unit": "USD/month"}
        }])
    );
}

#[test]
fn history_guard_combines_adjacent_changes_and_detects_unit_changes() {
    let output = cli(&[
        "guard",
        "examples/retroactive-before.csv",
        "tests/fixtures/guard-split.csv",
        "--from",
        "2025-08-15",
        "--until",
        "2025-12-01",
        "--known-on",
        "2025-08-14",
    ]);
    assert_eq!(output.status.code(), Some(3));
    let table = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<_> = table
        .lines()
        .filter(|line| line.starts_with("| starter-plan"))
        .collect();
    assert_eq!(
        rows,
        [
            "| starter-plan | 2025-08-15 | 2025-11-01 | 19.00 USD/month | 20.00 USD/month |",
            "| starter-plan | 2025-11-01 | 2025-12-01 | 19.00 USD/month | 19.00 USD/year |",
        ]
    );
}

#[test]
fn history_guard_detects_added_and_removed_keys_inside_the_window() {
    let output = cli(&[
        "guard",
        BORDRO,
        RETROACTIVE,
        "--from",
        "2023-06-30",
        "--until",
        "2025-07-02",
        "--known-on",
        "2026-12-08",
        "--format",
        "json",
    ]);
    assert_eq!(output.status.code(), Some(3));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let changes = report["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 7);
    assert_eq!(changes[0]["key"], "minimum-wage-gross");
    assert_eq!(changes[0]["valid_from"], "2023-06-30");
    assert_eq!(changes[0]["valid_until"], "2023-07-01");
    assert!(changes[0]["candidate"].is_null());
    assert_eq!(changes[1]["baseline"]["value"], "13414.50");
    assert_eq!(changes[1]["valid_until"], "2024-01-01");
    assert_eq!(changes[6]["key"], "starter-plan");
    assert_eq!(changes[6]["valid_from"], "2025-07-01");
    assert_eq!(changes[6]["valid_until"], "2025-07-02");
    assert!(changes[6]["baseline"].is_null());
    assert_eq!(changes[6]["candidate"]["value"], "20.00");
}

#[test]
fn history_guard_rejects_an_empty_window() {
    let output = cli(&[
        "guard",
        BORDRO,
        BORDRO,
        "--from",
        "2023-07-01",
        "--until",
        "2023-07-01",
        "--known-on",
        "2026-12-08",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--until must follow --from"));
}

#[test]
fn explain_names_the_reason_for_every_row() {
    let before = json(&[
        "explain",
        RETROACTIVE,
        "--key",
        "starter-plan",
        "--on",
        "2025-07-10",
        "--known-on",
        "2025-08-14",
        "--format",
        "json",
    ]);
    assert_eq!(before["selected"], 2);
    let verdicts: Vec<&str> = before["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| r["verdict"].as_str().expect("verdict"))
        .collect();
    assert_eq!(verdicts, ["selected", "not_yet_known"]);

    let after = json(&[
        "explain",
        RETROACTIVE,
        "--key",
        "starter-plan",
        "--on",
        "2025-06-30",
        "--known-on",
        "2025-09-01",
        "--format",
        "json",
    ]);
    assert_eq!(after["selected"], Value::Null);
    let verdicts: Vec<&str> = after["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|r| r["verdict"].as_str().expect("verdict"))
        .collect();
    assert_eq!(verdicts, ["no_longer_known", "not_yet_effective"]);

    let markdown = String::from_utf8(expect_ok(cli(&[
        "explain",
        RETROACTIVE,
        "--key",
        "starter-plan",
        "--on",
        "2025-07-10",
        "--known-on",
        "2025-08-14",
    ])))
    .expect("UTF-8");
    assert!(markdown.contains("Row 2 applies."), "{markdown}");
    assert!(
        !cli(&[
            "explain",
            RETROACTIVE,
            "--key",
            "nope",
            "--on",
            "2025-07-10",
            "--known-on",
            "2025-08-14"
        ])
        .status
        .success()
    );
}

#[test]
fn timeline_marks_retroactive_and_superseded_rows() {
    let history = json(&[
        "timeline",
        RETROACTIVE,
        "--key",
        "starter-plan",
        "--format",
        "json",
    ]);
    let entries = history["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["superseded"], true);
    assert_eq!(entries[0]["retroactive_days"], 0);
    assert_eq!(entries[1]["superseded"], false);
    assert_eq!(entries[1]["retroactive_days"], 45);

    let svg = String::from_utf8(expect_ok(cli(&[
        "timeline",
        RETROACTIVE,
        "--key",
        "starter-plan",
        "--format",
        "svg",
    ])))
    .expect("UTF-8");
    assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
    assert_eq!(svg.matches("<rect x=").count(), 2, "one rectangle per row");
    assert!(svg.contains("stroke-dasharray"), "open ends are dashed");
    assert!(svg.contains("20.00 USD/month"));
}

#[test]
fn lint_reports_likely_mistakes_and_exits_four() {
    let output = cli(&["lint", "tests/fixtures/lint.csv", "--format", "json"]);
    assert_eq!(output.status.code(), Some(4));
    let findings: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    let found: Vec<(String, String)> = findings
        .as_array()
        .expect("array")
        .iter()
        .map(|f| {
            (
                f["lint"].as_str().expect("lint").to_owned(),
                f["key"].as_str().expect("key").to_owned(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("mixed-units".to_owned(), "fee".to_owned()),
            ("withdrawn".to_owned(), "promo".to_owned()),
            ("effective-gap".to_owned(), "rate".to_owned()),
        ]
    );

    let allowed = cli(&[
        "lint",
        "tests/fixtures/lint.csv",
        "--allow",
        "mixed-units",
        "--allow",
        "withdrawn",
        "--allow",
        "effective-gap",
    ]);
    assert_eq!(
        allowed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&allowed.stderr)
    );
    assert!(String::from_utf8_lossy(&allowed.stdout).contains("No findings."));

    // The retroactive correction is a finding only past a limit.
    assert_eq!(cli(&["lint", RETROACTIVE]).status.code(), Some(0));
    assert_eq!(
        cli(&["lint", RETROACTIVE, "--max-retroactive-days", "45"])
            .status
            .code(),
        Some(0)
    );
    assert_eq!(
        cli(&["lint", RETROACTIVE, "--max-retroactive-days", "44"])
            .status
            .code(),
        Some(4)
    );

    let unknown = cli(&["lint", RETROACTIVE, "--allow", "nonsense"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("mixed-units"));
}

#[test]
fn export_refuses_overlap_enforcement_outside_postgres() {
    let output = cli(&[
        "export",
        RETROACTIVE,
        "--dialect",
        "sqlite",
        "--enforce-overlap",
    ]);
    assert_eq!(output.status.code(), Some(1));
    let pg = String::from_utf8(expect_ok(cli(&[
        "export",
        RETROACTIVE,
        "--dialect",
        "postgres",
        "--enforce-overlap",
    ])))
    .expect("UTF-8");
    assert!(pg.contains("EXCLUDE USING gist"));
    assert_eq!(pg.matches("INSERT INTO").count(), 2);
}

#[test]
fn parameter_history_keeps_what_was_known_before_a_correction() {
    expect_ok(cli(&["check", HISTORY]));
    expect_ok(cli(&["lint", HISTORY]));
    let lookup = |known_on: &str| {
        json(&[
            "get",
            HISTORY,
            "--key",
            "sgk-employer-share",
            "--on",
            "2023-07-01",
            "--known-on",
            known_on,
        ])
    };
    // Until 2026-09-25 the published table carried 2026's employer share
    // into every earlier year; the correction restored 20.5%.
    assert_eq!(lookup("2026-09-24")["value"], "21.75");
    assert_eq!(lookup("2026-09-25")["value"], "20.50");
}
