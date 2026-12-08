//! The SQL export answers the same as-of question as the CLI.

use asof_contract::export::{self, Dialect, Options};
use asof_contract::time_rules::{Catalog, Day};

fn day(n: u32) -> Day {
    let base = chrono::NaiveDate::from_ymd_opt(2022, 6, 1).expect("date");
    (base + chrono::Days::new(u64::from(n)))
        .format("%Y-%m-%d")
        .to_string()
        .parse()
        .expect("day")
}

fn sqlite(catalog: &Catalog) -> rusqlite::Connection {
    let sql = export::export(
        catalog,
        &Options {
            dialect: Dialect::Sqlite,
            table: "asof_rules",
            enforce_overlap: false,
        },
    );
    let db = rusqlite::Connection::open_in_memory().expect("sqlite");
    db.execute_batch(&sql).expect("exported SQL runs");
    db
}

#[test]
fn sqlite_export_answers_like_the_cli() {
    for file in ["examples/bordro-2023.csv", "examples/retroactive.csv"] {
        let catalog = Catalog::load(std::path::Path::new(file)).expect("example loads");
        let db = sqlite(&catalog);
        let count: i64 = db
            .query_row("SELECT count(*) FROM asof_rules", [], |r| r.get(0))
            .expect("count");
        assert_eq!(count as usize, catalog.rule_count());
        let query = export::query(Dialect::Sqlite, "asof_rules")
            .replace(":key", "?1")
            .replace(":on", "?2")
            .replace(":known_on", "?3");
        let mut stmt = db.prepare(&query).expect("canonical query prepares");
        for (key, _) in catalog.groups() {
            for on in (0..1700).step_by(17) {
                for known in (0..1700).step_by(41) {
                    let (on, known) = (day(on), day(known));
                    let sql: Option<String> = stmt
                        .query_row((key, on.to_string(), known.to_string()), |r| r.get(0))
                        .ok();
                    let cli = catalog
                        .get(key, on, known)
                        .map(|r| r.value_and_unit().value.to_owned());
                    assert_eq!(sql, cli, "{file} {key} on {on} known {known}");
                }
            }
        }
    }
}

#[test]
fn text_is_quoted_for_each_dialect() {
    let csv = "key,valid_from,valid_until,known_from,known_until,value,unit,source\n\
               \"o'brien\\fee\",2025-01-01,,2025-01-01,,\"çay; DROP TABLE x\",TRY,synthetic\n";
    let catalog = Catalog::from_reader(csv.as_bytes()).expect("valid");
    let out = |dialect| {
        export::export(
            &catalog,
            &Options {
                dialect,
                table: "rules",
                enforce_overlap: false,
            },
        )
    };
    assert!(out(Dialect::Postgres).contains("'o''brien\\fee'"));
    assert!(
        out(Dialect::Mysql).contains("'o''brien\\\\fee'"),
        "MySQL doubles backslashes"
    );
    assert!(out(Dialect::SqlServer).contains("N'çay; DROP TABLE x'"));
    // The hostile value is data, not a statement.
    let db = sqlite(&catalog);
    let value: String = db
        .query_row("SELECT value FROM asof_rules", [], |r| r.get(0))
        .expect("row");
    assert_eq!(value, "çay; DROP TABLE x");
}
