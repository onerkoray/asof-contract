use std::{fmt::Write as _, path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use time_rules::{Catalog, Day, Rule};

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

fn run(command: Command) -> Result<(), String> {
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
                    let old_value = old.map(|r| (&r.value, &r.unit));
                    let new_value = new.map(|r| (&r.value, &r.unit));
                    (old_value != new_value).then_some(Change {
                        key,
                        before: old,
                        after: new,
                    })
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
    Ok(())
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

fn markdown_value(rule: Option<&Rule>) -> String {
    rule.map_or_else(
        || "—".to_owned(),
        |r| format!("{} {}", markdown_text(&r.value), markdown_text(&r.unit)),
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
            markdown_value(change.before),
            markdown_value(change.after)
        );
    }
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("asof-contract: {message}");
            ExitCode::FAILURE
        }
    }
}
