use std::{collections::BTreeMap, fmt, path::Path, str::FromStr};

use serde::{Deserialize, Serialize};
use time::{Date, Month};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Day(Date);

impl FromStr for Day {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || format!("{value:?} is not a date in YYYY-MM-DD format (years 0001–9999)");
        let bytes = value.as_bytes();
        if bytes.len() != 10
            || bytes[..4] == *b"0000"
            || !bytes.iter().enumerate().all(|(i, byte)| {
                if i == 4 || i == 7 {
                    *byte == b'-'
                } else {
                    byte.is_ascii_digit()
                }
            })
        {
            return Err(invalid());
        }
        let year = value[..4].parse().map_err(|_| invalid())?;
        let month = value[5..7]
            .parse::<u8>()
            .ok()
            .and_then(|m| Month::try_from(m).ok())
            .ok_or_else(invalid)?;
        let day = value[8..].parse().map_err(|_| invalid())?;
        Date::from_calendar_date(year, month, day)
            .map(Self)
            .map_err(|_| invalid())
    }
}

impl TryFrom<String> for Day {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Day> for String {
    fn from(day: Day) -> Self {
        day.to_string()
    }
}

impl Day {
    /// Days from `self` to `later` (negative when `later` is earlier).
    pub fn days_until(self, later: Day) -> i64 {
        (later.0 - self.0).whole_days()
    }
}

impl fmt::Display for Day {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            output,
            "{:04}-{:02}-{:02}",
            self.0.year(),
            u8::from(self.0.month()),
            self.0.day()
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct RuleValue<'a> {
    pub value: &'a str,
    pub unit: &'a str,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Rule {
    key: String,
    pub valid_from: Day,
    pub valid_until: Option<Day>,
    known_from: Day,
    known_until: Option<Day>,
    value: String,
    unit: String,
    source: String,
    #[serde(skip)]
    row: u64,
}

impl Rule {
    fn validate(&self) -> Result<(), String> {
        for (field, value) in [
            ("key", &self.key),
            ("value", &self.value),
            ("unit", &self.unit),
            ("source", &self.source),
        ] {
            if value.trim().is_empty() {
                return Err(format!("row {}: {field} must have a value", self.row));
            }
        }
        validate_end("valid", self.row, self.valid_from, self.valid_until)?;
        validate_end("known", self.row, self.known_from, self.known_until)
    }

    pub fn value_and_unit(&self) -> RuleValue<'_> {
        RuleValue {
            value: &self.value,
            unit: &self.unit,
        }
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn known_from(&self) -> Day {
        self.known_from
    }

    pub fn known_until(&self) -> Option<Day> {
        self.known_until
    }

    /// CSV line of the rule (the header is line 1).
    pub fn row(&self) -> u64 {
        self.row
    }

    pub fn effective_on(&self, day: Day) -> bool {
        self.valid_from <= day && before_end(day, self.valid_until)
    }

    pub fn known_on(&self, day: Day) -> bool {
        self.known_from <= day && before_end(day, self.known_until)
    }
}

fn validate_end(axis: &str, row: u64, start: Day, end: Option<Day>) -> Result<(), String> {
    if !before_end(start, end) {
        return Err(format!("row {row}: {axis}_until must follow {axis}_from"));
    }
    Ok(())
}

fn before_end(day: Day, end: Option<Day>) -> bool {
    end.is_none_or(|end| day < end)
}

pub fn visible(rules: &[Rule], on: Day, known_on: Day) -> Option<&Rule> {
    rules.iter().find(|rule| {
        rule.known_on(known_on) && rule.valid_from <= on && before_end(on, rule.valid_until)
    })
}

pub struct Catalog {
    by_key: BTreeMap<String, Vec<Rule>>,
}

const HEADERS: [&str; 8] = [
    "key",
    "valid_from",
    "valid_until",
    "known_from",
    "known_until",
    "value",
    "unit",
    "source",
];

impl Catalog {
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::read(path).map_err(|err| format!("{}: {err}", path.display()))
    }

    fn read(path: &Path) -> Result<Self, String> {
        let file = std::fs::File::open(path).map_err(|err| err.to_string())?;
        Self::from_reader(file)
    }

    /// Reads a rule table from CSV text, with the same validation as
    /// [`Catalog::load`].
    pub fn from_reader(input: impl std::io::Read) -> Result<Self, String> {
        let mut reader = csv::Reader::from_reader(input);
        let headers = reader.headers().map_err(|err| err.to_string())?;
        if headers.len() != HEADERS.len()
            || !HEADERS.iter().all(|h| headers.iter().any(|v| v == *h))
        {
            return Err(format!("expected CSV headers: {}", HEADERS.join(",")));
        }

        let mut by_key: BTreeMap<String, Vec<Rule>> = BTreeMap::new();
        let mut record = csv::StringRecord::new();
        let mut row = 1;
        let headers = headers.clone();
        while reader
            .read_record(&mut record)
            .map_err(|err| err.to_string())?
        {
            let mut rule: Rule = record
                .deserialize(Some(&headers))
                .map_err(|err| err.to_string())?;
            row += 1;
            rule.row = row;
            rule.validate()?;
            by_key.entry(rule.key.clone()).or_default().push(rule);
        }
        if by_key.is_empty() {
            return Err("at least one rule is required".to_owned());
        }

        for (key, rules) in &mut by_key {
            rules.sort_by_key(|rule| (rule.valid_from, rule.known_from, rule.row));
            for (i, a) in rules.iter().enumerate() {
                for b in &rules[i + 1..] {
                    if !before_end(b.valid_from, a.valid_until) {
                        break;
                    }
                    if before_end(a.known_from, b.known_until)
                        && before_end(b.known_from, a.known_until)
                    {
                        return Err(format!(
                            "overlapping effective and knowledge dates for {key:?} at rows {} and {}",
                            a.row, b.row
                        ));
                    }
                }
            }
        }

        Ok(Self { by_key })
    }

    pub fn get(&self, key: &str, on: Day, known_on: Day) -> Option<&Rule> {
        visible(self.rules(key), on, known_on)
    }

    pub fn rules(&self, key: &str) -> &[Rule] {
        self.by_key.get(key).map_or(&[], Vec::as_slice)
    }

    pub fn groups(&self) -> impl Iterator<Item = (&str, &[Rule])> {
        self.by_key
            .iter()
            .map(|(key, rules)| (key.as_str(), rules.as_slice()))
    }

    pub fn keys(&self) -> usize {
        self.by_key.len()
    }

    pub fn rule_count(&self) -> usize {
        self.by_key.values().map(Vec::len).sum()
    }

    pub fn check_coverage(&self, from: Day, until: Day, known_on: Day) -> Result<(), String> {
        if from >= until {
            return Err("--cover-until must follow --cover-from".to_owned());
        }
        for (key, rules) in self.groups() {
            let mut covered = from;
            for rule in rules.iter().filter(|rule| rule.known_on(known_on)) {
                if !before_end(covered, rule.valid_until) {
                    continue;
                }
                if rule.valid_from > covered {
                    break;
                }
                covered = rule.valid_until.unwrap_or(until).min(until);
                if covered == until {
                    break;
                }
            }
            if covered != until {
                return Err(format!(
                    "coverage gap for {key:?} on {covered} as known on {known_on}"
                ));
            }
        }
        Ok(())
    }
}
