# asof-contract

<!-- project-logo -->
<img src="brand/logo.svg" alt="asof logo" width="72">

[![CI](https://github.com/onerkoray/asof-contract/actions/workflows/ci.yml/badge.svg)](https://github.com/onerkoray/asof-contract/actions/workflows/ci.yml)
[![asof-contract on crates.io](https://img.shields.io/crates/v/asof-contract)](https://crates.io/crates/asof-contract)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/17739/badge)](https://www.bestpractices.dev/en/projects/17739/passing)

[Cite v0.4.0](CITATION.cff) · [DOI 10.5281/zenodo.25832402](https://doi.org/10.5281/zenodo.25832402)

Test effective-dated rules and retroactive corrections in CI. The offline Rust
CLI answers which value was effective on one day, using the information
available on another day. It works with parameter tables for payroll,
pricing, insurance, and other applications.

## Browser

**[asof.korayoner.dev](https://asof.korayoner.dev/)** is the same Rust engine in
WebAssembly. Pick an effective date and a knowledge date: the page shows the
value, the row it came from and why every other row of the key lost, and
whether that answer changed later. The time map draws each row as a rectangle
over its effective period (across) and the period it was known in that form
(up); clicking the map picks both dates. Further tabs compare two date pairs,
run the history guard against a previous version, lint the table and check
coverage, list the rows, and export SQL with the as-of query. It opens on the
[Bordro Motoru parameter history](examples/README.md#bordro-motoru-parameter-history),
whose knowledge dates are the commit dates of a public parameter file. Drop
your own CSV on the page; it is read on your device and not uploaded.

## Quick start

[Download a prebuilt release](https://github.com/onerkoray/asof-contract/releases/latest) and verify the archive with the listed SHA-256 checksum. See [safe use](SECURITY.md#security-design-and-safe-use) before using untrusted or confidential CSV inputs.

Install from crates.io with Rust 1.89 or later.

```sh
cargo install --locked asof-contract --version 0.4.0
asof-contract --version
```

Run these examples from the repository root.

```sh
asof-contract check examples/bordro-2023.csv --cover-from 2023-01-01 --cover-until 2024-01-01 --known-on 2026-12-08
asof-contract get examples/bordro-2023.csv --key severance-ceiling --on 2023-07-01 --known-on 2026-12-08
asof-contract diff examples/bordro-2023.csv --before 2023-06-30 --after 2023-07-01 --known-on 2026-12-08
```

The comparison shows the changes in minimum wage, the social insurance
contribution ceiling, and the severance ceiling. The
[example notes](examples/README.md) explain the sources and snapshot date.

To inspect a correction for the same effective date, use a different
knowledge date for each lookup:

```sh
asof-contract diff examples/retroactive.csv --before 2025-07-01 --after 2025-07-01 --known-on 2025-08-14 --after-known-on 2025-08-15
```

## CSV contract

```csv
key,valid_from,valid_until,known_from,known_until,value,unit,source
starter-plan,2025-07-01,,2025-06-15,2025-08-15,19.00,USD/month,synthetic:2025-06-15
starter-plan,2025-07-01,,2025-08-15,,20.00,USD/month,synthetic:2025-08-15
```

- Use comma-delimited UTF-8 with the exact header names shown above. Header
  order is flexible. Each row describes one value for one key.
- Use Gregorian dates in `YYYY-MM-DD` form. Both start dates are inclusive.
  Both end dates are exclusive, and a blank end date means open-ended.
- `valid_*` describes when a rule applies. `known_*` describes when that
  version of the rule is visible in the source or snapshot you are modelling.
  Preserve superseded rows and close their knowledge intervals when a
  correction takes effect in that history.
- `key`, `value`, `unit`, and `source` must be non-blank. Source can be a
  document URL or an identifier. Values and units are compared as text, so
  `20.0` and `20.00` are different. The CLI reads the files locally.
- `check` rejects overlapping rows for the same key when both date intervals
  intersect. The optional coverage check requires a value for **every key**
  throughout the requested effective interval at the supplied knowledge date.

`get` returns JSON; `diff` produces Markdown or JSON (`--format json`).
A missing value is `null` in JSON comparisons. A difference is a successful
comparison. Exit code 1 indicates an input, validation, or lookup failure.
Exit code 2 indicates invalid command-line usage.

## Lint a rule table

`lint` reports tables that are valid but probably wrong, and exits with
**code 4** when it finds something:

| Check | Finding |
| --- | --- |
| `mixed-units` | one key uses more than one unit |
| `effective-gap` | at the latest knowledge, a key has no value between two of its rows |
| `withdrawn` | a row was superseded and nothing known from that day covers its dates |
| `late-correction` | a row became known more than `--max-retroactive-days` after taking effect |

```sh
asof-contract lint rules.csv --max-retroactive-days 30
asof-contract lint rules.csv --allow withdrawn --format json
```

## Export to SQL

`export` writes the table as SQL for PostgreSQL, SQLite, MySQL/MariaDB or SQL
Server: a `CREATE TABLE` with the primary key `(key, valid_from,
known_from)`, interval checks, one `INSERT` per row, and the canonical as-of
query as a comment. On PostgreSQL, `--enforce-overlap` adds an exclusion
constraint so the database itself rejects overlapping rows.

```sh
asof-contract export rules.csv --dialect postgres --enforce-overlap > rules.sql
```

```sql
SELECT "value", "unit", "source" FROM "asof_rules"
WHERE "key" = :key
  AND "valid_from" <= :on AND ("valid_until" IS NULL OR :on < "valid_until")
  AND "known_from" <= :known_on AND ("known_until" IS NULL OR :known_on < "known_until")
```

Tests load the SQLite export and check that this query answers exactly like
`get` across a grid of dates; text is quoted per dialect (MySQL's backslash
escapes included).

## Explain a lookup and draw a key's history

`explain` lists every row of a key with the reason it did or did not answer
a lookup: selected, not yet known, superseded before the knowledge date, not
yet effective, or no longer effective.

```sh
asof-contract explain examples/retroactive.csv --key starter-plan --on 2025-07-10 --known-on 2025-08-14
```

```text
| Row | Effective | Known | Value | Verdict |
|---|---|---|---|---|
| 2 | 2025-07-01 to open | 2025-06-15 to 2025-08-15 | 19.00 USD/month | selected |
| 3 | 2025-07-01 to open | 2025-08-15 to open | 20.00 USD/month | not yet known on the knowledge date |
```

`timeline` shows a key's whole history as a table (`--format markdown`),
JSON, or an SVG chart of the bitemporal plane (`--format svg`): effective
time across, knowledge time up, one rectangle per row, open ends dashed. A
retroactive correction is a rectangle that starts above the effective date
it covers; the table and JSON give the delay in days and mark superseded rows.

```sh
asof-contract timeline examples/retroactive.csv --key starter-plan --format svg > starter-plan.svg
```

![Bitemporal history of starter-plan](docs/starter-plan-timeline.svg)

## Guard a historical snapshot

The `guard` command compares a baseline CSV with
a candidate CSV across an effective date range at one knowledge date:

```sh
asof-contract guard examples/retroactive-before.csv examples/retroactive.csv \
  --from 2025-07-01 --until 2026-01-01 --known-on 2025-08-14
```

The range starts at `--from` and stops before `--until`. The command detects
added or removed values as well as changes to their text or unit. Source
metadata and row splits that preserve the same visible values are ignored.
It reports the changed intervals in Markdown or with `--format json`.
JSON uses `null` for a value missing from either file.

The example passes because the 15 August correction preserves the
information known on 14 August. Moving `--known-on` to 15 August produces
a change and exits with **code 3**. Codes 1 and 2 retain the meanings above.

For a pull request, compare the base commit's CSV with the proposed CSV.
The checkout must have the base commit available. This step reports the
result in the job summary and preserves the guard's exit code:

```yaml
- name: Protect the published snapshot
  shell: bash
  env:
    BASE_SHA: ${{ github.event.pull_request.base.sha }}
  run: |
    git show "$BASE_SHA:rules.csv" > "$RUNNER_TEMP/baseline.csv"
    asof-contract guard "$RUNNER_TEMP/baseline.csv" rules.csv \
      --from 2025-07-01 --until 2026-01-01 --known-on 2025-08-14 \
      >> "$GITHUB_STEP_SUMMARY"
```

## GitHub Actions

The repository is a GitHub Action. It downloads a release for the runner
(Linux x64, macOS arm64 or x64, Windows x64), verifies it against the
release's `SHA256SUMS`, puts it on `PATH`, runs one command if you pass
`args`, and copies the output to the job summary. The `exit-code` output
keeps the command's code, so a guard that finds a change (3) can fail the
job or be handled.

```yaml
- uses: actions/checkout@v7
  with:
    fetch-depth: 0
- uses: onerkoray/asof-contract@v0.3.0
  with:
    args: check rules.csv --cover-from 2025-01-01 --cover-until 2026-01-01 --known-on 2025-08-15
```

Arguments are split like a shell would split them, quotes included, but
never evaluated. Leave `args` empty to install the CLI for later steps.


Run the coverage or overlap check as a job step after installing the CLI.
Send the Markdown diff to the GitHub Actions job summary:

```yaml
- name: Review effective-dated changes
  shell: bash
  run: |
    asof-contract check rules.csv
    asof-contract diff rules.csv --before 2025-06-30 --after 2025-07-01 \
      --known-on 2025-08-15 >> "$GITHUB_STEP_SUMMARY"
```

[Project CI](.github/workflows/ci.yml) checks formatting, lints and tests on
Linux, macOS, and Windows. [Release automation](.github/workflows/release.yml)
builds tagged versions with locked dependencies and prepares a draft release
with archives and SHA-256 checksums.

## Rust library

The CLI is a thin layer over the `asof_contract` library: load a table with
`time_rules::Catalog::load` or `Catalog::from_reader`, then use
`Catalog::get`, `history::compare`, `timeline::explain` and
`timeline::timeline` directly. Property tests generate random valid tables
and check lookups against a brute-force reading of the rows, that a table
never drifts from itself, and that changing any visible value is caught by
the guard.

## Project

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) ·
[Security policy](SECURITY.md) · [OpenSSF Passing evidence](docs/openssf.md) ·
[Apache-2.0 license](LICENSE)
