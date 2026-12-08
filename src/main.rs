use std::{fmt::Write as _, path::PathBuf, process::ExitCode};

use asof_contract::export;
use asof_contract::history::{self, GuardReport};
use asof_contract::lint::{self, Lint};
use asof_contract::time_rules::{self, Catalog, Day, Rule, RuleValue};
use asof_contract::timeline;
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate a CSV and optionally require continuous coverage.
    Check {
        file: PathBuf,
        /// Include every day starting here.
        #[arg(long, requires_all = ["cover_until", "known_on"])]
        cover_from: Option<Day>,
        /// Stop before this day.
        #[arg(long, requires_all = ["cover_from", "known_on"])]
        cover_until: Option<Day>,
        /// Use the records known on this day for the coverage check.
        #[arg(long, requires_all = ["cover_from", "cover_until"])]
        known_on: Option<Day>,
    },
    /// Return the rule visible on one effective date and one knowledge date.
    Get {
        file: PathBuf,
        #[arg(long)]
        key: String,
        #[arg(long)]
        on: Day,
        #[arg(long)]
        known_on: Day,
    },
    /// Fail if a candidate rewrites values or units at a fixed knowledge date.
    Guard {
        baseline: PathBuf,
        candidate: PathBuf,
        /// Include effective dates starting here.
        #[arg(long)]
        from: Day,
        /// Stop before this effective date.
        #[arg(long)]
        until: Day,
        /// Evaluate both files using the same knowledge date.
        #[arg(long)]
        known_on: Day,
        #[arg(long, value_enum, default_value_t = Format::Markdown)]
        format: Format,
    },
    /// Report likely mistakes: mixed units, effective gaps, withdrawn values,
    /// late corrections. Exits 4 when anything is found.
    Lint {
        file: PathBuf,
        /// Skip a check: mixed-units, effective-gap, withdrawn or late-correction.
        #[arg(long, value_parser = parse_lint)]
        allow: Vec<Lint>,
        /// Report rows known more than this many days after taking effect.
        #[arg(long)]
        max_retroactive_days: Option<i64>,
        #[arg(long, value_enum, default_value_t = Format::Markdown)]
        format: Format,
    },
    /// Write the table as SQL (CREATE TABLE and INSERTs) for a database.
    Export {
        file: PathBuf,
        #[arg(long, value_enum)]
        dialect: SqlDialect,
        /// Name of the table to create.
        #[arg(long, default_value = "asof_rules")]
        table: String,
        /// PostgreSQL only: add an exclusion constraint so the database
        /// rejects overlapping rows itself (creates the btree_gist extension).
        #[arg(long)]
        enforce_overlap: bool,
    },
    /// Show every row of a key and why each did or did not apply to a lookup.
    Explain {
        file: PathBuf,
        #[arg(long)]
        key: String,
        #[arg(long)]
        on: Day,
        #[arg(long)]
        known_on: Day,
        #[arg(long, value_enum, default_value_t = Format::Markdown)]
        format: Format,
    },
    /// Show the bitemporal history of a key as a table, JSON or an SVG chart.
    Timeline {
        file: PathBuf,
        #[arg(long)]
        key: String,
        #[arg(long, value_enum, default_value_t = TimelineFormat::Markdown)]
        format: TimelineFormat,
    },
    /// Compare values between two effective dates.
    Diff {
        file: PathBuf,
        #[arg(long)]
        before: Day,
        #[arg(long)]
        after: Day,
        #[arg(long)]
        known_on: Day,
        /// Use a different knowledge date for the second lookup.
        #[arg(long)]
        after_known_on: Option<Day>,
        #[arg(long, value_enum, default_value_t = Format::Markdown)]
        format: Format,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Markdown,
    Json,
}

#[derive(Clone, Copy, ValueEnum)]
enum SqlDialect {
    Postgres,
    Sqlite,
    Mysql,
    Sqlserver,
}

#[derive(Clone, Copy, ValueEnum)]
enum TimelineFormat {
    Markdown,
    Json,
    Svg,
}

fn parse_lint(id: &str) -> Result<Lint, String> {
    Lint::from_id(id).ok_or_else(|| {
        let ids: Vec<&str> = Lint::ALL.iter().map(|l| l.id()).collect();
        format!("unknown check {id:?}; expected one of {}", ids.join(", "))
    })
}

fn json_text<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|err| err.to_string())
}

#[derive(Serialize)]
struct Change<'a> {
    key: &'a str,
    before: Option<&'a Rule>,
    after: Option<&'a Rule>,
}

#[derive(Serialize)]
struct Comparison<'a> {
    before: Day,
    after: Day,
    before_known_on: Day,
    after_known_on: Day,
    changes: Vec<Change<'a>>,
}

fn run(command: Command) -> Result<ExitCode, String> {
    match command {
        Command::Check {
            file,
            cover_from,
            cover_until,
            known_on,
        } => {
            let catalog = Catalog::load(&file)?;
            if let (Some(from), Some(until), Some(known)) = (cover_from, cover_until, known_on) {
                catalog.check_coverage(from, until, known)?;
            }
            println!(
                "OK: {} rules across {} keys",
                catalog.rule_count(),
                catalog.keys()
            );
        }
        Command::Get {
            file,
            key,
            on,
            known_on,
        } => {
            let catalog = Catalog::load(&file)?;
            let rule = catalog
                .get(&key, on, known_on)
                .ok_or_else(|| format!("no rule for {key:?} on {on} as known on {known_on}"))?;
            println!(
                "{}",
                serde_json::to_string_pretty(rule).map_err(|err| err.to_string())?
            );
        }
        Command::Lint {
            file,
            allow,
            max_retroactive_days,
            format,
        } => {
            let catalog = Catalog::load(&file)?;
            let options = lint::Options {
                allow: allow.into_iter().collect(),
                max_retroactive_days,
            };
            let findings = lint::lint(&catalog, &options);
            match format {
                Format::Json => println!("{}", json_text(&findings)?),
                Format::Markdown => {
                    println!("### Lint\n");
                    if findings.is_empty() {
                        println!("No findings.");
                    } else {
                        println!("| Check | Key | Rows | Finding |\n|---|---|---|---|");
                        for f in &findings {
                            let rows: Vec<String> = f.rows.iter().map(u64::to_string).collect();
                            println!(
                                "| {} | {} | {} | {} |",
                                f.lint.id(),
                                markdown_text(&f.key),
                                rows.join(", "),
                                markdown_text(&f.message)
                            );
                        }
                    }
                }
            }
            return Ok(if findings.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(4)
            });
        }
        Command::Export {
            file,
            dialect,
            table,
            enforce_overlap,
        } => {
            let catalog = Catalog::load(&file)?;
            let dialect = match dialect {
                SqlDialect::Postgres => export::Dialect::Postgres,
                SqlDialect::Sqlite => export::Dialect::Sqlite,
                SqlDialect::Mysql => export::Dialect::Mysql,
                SqlDialect::Sqlserver => export::Dialect::SqlServer,
            };
            if enforce_overlap && dialect != export::Dialect::Postgres {
                return Err("--enforce-overlap needs --dialect postgres".to_owned());
            }
            print!(
                "{}",
                export::export(
                    &catalog,
                    &export::Options {
                        dialect,
                        table: &table,
                        enforce_overlap,
                    }
                )
            );
        }
        Command::Explain {
            file,
            key,
            on,
            known_on,
            format,
        } => {
            let catalog = Catalog::load(&file)?;
            let rules = catalog.rules(&key);
            if rules.is_empty() {
                return Err(format!("no rows for {key:?}"));
            }
            let explanation = timeline::explain(&key, rules, on, known_on);
            match format {
                Format::Json => println!("{}", json_text(&explanation)?),
                Format::Markdown => {
                    print!(
                        "{}",
                        timeline::explanation_markdown(&explanation, markdown_text)
                    );
                }
            }
        }
        Command::Timeline { file, key, format } => {
            let catalog = Catalog::load(&file)?;
            let rules = catalog.rules(&key);
            if rules.is_empty() {
                return Err(format!("no rows for {key:?}"));
            }
            let history = timeline::timeline(&key, rules);
            match format {
                TimelineFormat::Json => println!("{}", json_text(&history)?),
                TimelineFormat::Markdown => {
                    print!("{}", timeline::timeline_markdown(&history, markdown_text));
                }
                TimelineFormat::Svg => print!("{}", timeline::timeline_svg(&history)),
            }
        }
        Command::Guard {
            baseline,
            candidate,
            from,
            until,
            known_on,
            format,
        } => {
            let baseline = Catalog::load(&baseline)?;
            let candidate = Catalog::load(&candidate)?;
            let report = history::compare(&baseline, &candidate, from, until, known_on)?;
            match format {
                Format::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&report).map_err(|err| err.to_string())?
                ),
                Format::Markdown => print_guard_markdown(&report),
            }
            return Ok(if report.changes.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(3)
            });
        }
        Command::Diff {
            file,
            before,
            after,
            known_on,
            after_known_on,
            format,
        } => {
            let catalog = Catalog::load(&file)?;
            let after_known_on = after_known_on.unwrap_or(known_on);
            let changes = catalog
                .groups()
                .filter_map(|(key, rules)| {
                    let old = time_rules::visible(rules, before, known_on);
                    let new = time_rules::visible(rules, after, after_known_on);
                    (old.map(Rule::value_and_unit) != new.map(Rule::value_and_unit)).then_some(
                        Change {
                            key,
                            before: old,
                            after: new,
                        },
                    )
                })
                .collect();
            let diff = Comparison {
                before,
                after,
                before_known_on: known_on,
                after_known_on,
                changes,
            };
            match format {
                Format::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&diff).map_err(|err| err.to_string())?
                ),
                Format::Markdown => print_markdown(&diff),
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn markdown_text(input: &str) -> String {
    let mut escaped = String::new();
    for c in input.chars() {
        match c {
            '&' | '<' | '>' | '|' | '[' | ']' | '*' | '_' | '~' | '\x60' | '\\' | '@' => {
                let _ = write!(escaped, "&#{};", u32::from(c));
            }
            c if c.is_control() => escaped.push(' '),
            c => escaped.push(c),
        }
    }
    escaped
}

fn markdown_value(value: Option<RuleValue<'_>>) -> String {
    value.map_or_else(
        || "—".to_owned(),
        |r| format!("{} {}", markdown_text(r.value), markdown_text(r.unit)),
    )
}

fn print_markdown(diff: &Comparison<'_>) {
    println!("### As-of comparison\n");
    println!(
        "{} (known {}) → {} (known {})\n",
        diff.before, diff.before_known_on, diff.after, diff.after_known_on
    );
    if diff.changes.is_empty() {
        println!("No value or unit changes.");
        return;
    }
    println!("| Key | Before | After |\n|---|---|---|");
    for change in &diff.changes {
        println!(
            "| {} | {} | {} |",
            markdown_text(change.key),
            markdown_value(change.before.map(Rule::value_and_unit)),
            markdown_value(change.after.map(Rule::value_and_unit))
        );
    }
}

fn print_guard_markdown(report: &GuardReport<'_>) {
    println!("### History guard\n");
    println!(
        "Effective range {} to {} (exclusive), as known on {}\n",
        report.from, report.until, report.known_on
    );
    if report.changes.is_empty() {
        println!("No historical value or unit changes.");
        return;
    }
    println!("| Key | From | Until (exclusive) | Baseline | Candidate |\n|---|---|---|---|---|");
    for change in &report.changes {
        println!(
            "| {} | {} | {} | {} | {} |",
            markdown_text(change.key),
            change.valid_from,
            change.valid_until,
            markdown_value(change.baseline),
            markdown_value(change.candidate)
        );
    }
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("asof-contract: {message}");
            ExitCode::FAILURE
        }
    }
}
