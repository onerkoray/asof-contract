use std::{fmt::Write as _, path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand, ValueEnum};
use history::GuardReport;
use serde::Serialize;
use time_rules::{Catalog, Day, Rule, RuleValue};

mod history;
mod time_rules;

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
