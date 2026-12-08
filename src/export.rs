//! `export`: the rule table as SQL, so a database can hold the same
//! contract and answer the same as-of question.

use std::fmt::Write as _;

use crate::time_rules::{Catalog, Day};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dialect {
    Postgres,
    Sqlite,
    Mysql,
    SqlServer,
}

impl Dialect {
    fn ident(self, name: &str) -> String {
        match self {
            Dialect::Mysql => format!("`{}`", name.replace('`', "``")),
            Dialect::SqlServer => format!("[{}]", name.replace(']', "]]")),
            Dialect::Postgres | Dialect::Sqlite => format!("\"{}\"", name.replace('"', "\"\"")),
        }
    }

    fn text(self, value: &str) -> String {
        let quoted = value.replace('\'', "''");
        match self {
            // MySQL's default mode reads backslashes as escapes.
            Dialect::Mysql => format!("'{}'", quoted.replace('\\', "\\\\")),
            Dialect::SqlServer => format!("N'{quoted}'"),
            Dialect::Postgres | Dialect::Sqlite => format!("'{quoted}'"),
        }
    }

    fn date(self, day: Option<Day>) -> String {
        match day {
            None => "NULL".to_owned(),
            Some(d) => match self {
                Dialect::Postgres => format!("DATE '{d}'"),
                _ => format!("'{d}'"),
            },
        }
    }

    fn types(self) -> (&'static str, &'static str, &'static str) {
        // (key/unit, value/source, date)
        match self {
            Dialect::Postgres => ("varchar(200)", "text", "date"),
            Dialect::Sqlite => ("text", "text", "text"),
            Dialect::Mysql => ("varchar(200)", "text", "date"),
            Dialect::SqlServer => ("nvarchar(200)", "nvarchar(max)", "date"),
        }
    }
}

pub struct Options<'a> {
    pub dialect: Dialect,
    pub table: &'a str,
    /// PostgreSQL: let the database reject overlapping rows itself, with an
    /// exclusion constraint (needs the btree_gist extension).
    pub enforce_overlap: bool,
}

/// The canonical as-of query for the exported table.
pub fn query(dialect: Dialect, table: &str) -> String {
    let t = dialect.ident(table);
    let c = |n: &str| dialect.ident(n);
    format!(
        "SELECT {value}, {unit}, {source} FROM {t}\n\
         WHERE {key} = :key\n\
         \x20 AND {vf} <= :on AND ({vu} IS NULL OR :on < {vu})\n\
         \x20 AND {kf} <= :known_on AND ({ku} IS NULL OR :known_on < {ku})",
        value = c("value"),
        unit = c("unit"),
        source = c("source"),
        key = c("key"),
        vf = c("valid_from"),
        vu = c("valid_until"),
        kf = c("known_from"),
        ku = c("known_until"),
    )
}

pub fn export(catalog: &Catalog, options: &Options<'_>) -> String {
    let d = options.dialect;
    let t = d.ident(options.table);
    let c = |n: &str| d.ident(n);
    let (short, long, date) = d.types();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "-- Exported by asof-contract {}: {} rule(s), {} key(s).",
        env!("CARGO_PKG_VERSION"),
        catalog.rule_count(),
        catalog.keys()
    );
    let _ = writeln!(
        out,
        "-- Both intervals are [from, until): from inclusive, until exclusive, NULL open."
    );
    let _ = writeln!(out, "-- As-of lookup:");
    for line in query(d, options.table).lines() {
        let _ = writeln!(out, "--   {line}");
    }
    if options.enforce_overlap && d == Dialect::Postgres {
        let _ = writeln!(out, "CREATE EXTENSION IF NOT EXISTS btree_gist;");
    }
    let mut columns = vec![
        format!("{} {short} NOT NULL", c("key")),
        format!("{} {date} NOT NULL", c("valid_from")),
        format!("{} {date}", c("valid_until")),
        format!("{} {date} NOT NULL", c("known_from")),
        format!("{} {date}", c("known_until")),
        format!("{} {long} NOT NULL", c("value")),
        format!("{} {short} NOT NULL", c("unit")),
        format!("{} {long} NOT NULL", c("source")),
        // Non-overlap makes these three unique per row.
        format!(
            "PRIMARY KEY ({}, {}, {})",
            c("key"),
            c("valid_from"),
            c("known_from")
        ),
        format!(
            "CHECK ({vu} IS NULL OR {vu} > {vf})",
            vu = c("valid_until"),
            vf = c("valid_from")
        ),
        format!(
            "CHECK ({ku} IS NULL OR {ku} > {kf})",
            ku = c("known_until"),
            kf = c("known_from")
        ),
    ];
    if options.enforce_overlap && d == Dialect::Postgres {
        columns.push(format!(
            "EXCLUDE USING gist ({k} WITH =, daterange({vf}, {vu}) WITH &&, daterange({kf}, {ku}) WITH &&)",
            k = c("key"),
            vf = c("valid_from"),
            vu = c("valid_until"),
            kf = c("known_from"),
            ku = c("known_until"),
        ));
    }
    let _ = writeln!(out, "CREATE TABLE {t} (\n  {}\n);", columns.join(",\n  "));
    let names = [
        "key",
        "valid_from",
        "valid_until",
        "known_from",
        "known_until",
        "value",
        "unit",
        "source",
    ]
    .map(c)
    .join(", ");
    for (key, rules) in catalog.groups() {
        for r in rules {
            let v = r.value_and_unit();
            let _ = writeln!(
                out,
                "INSERT INTO {t} ({names}) VALUES ({}, {}, {}, {}, {}, {}, {}, {});",
                d.text(key),
                d.date(Some(r.valid_from)),
                d.date(r.valid_until),
                d.date(Some(r.known_from())),
                d.date(r.known_until()),
                d.text(v.value),
                d.text(v.unit),
                d.text(r.source())
            );
        }
    }
    out
}
