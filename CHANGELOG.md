# Changelog

## Unreleased

### Changed

- The page follows the korayoner.dev site kit (scripts/kit/): one head with canonical address, theme colours, a favicon set (SVG, ICO, 96 px PNG, touch icon) and a social card (og.png); the family logo tile; a footer with the licence, the source and the other projects. CI checks that the page still matches the kit.

## 0.4.0

- **Browser workbench** at [asof.korayoner.dev](https://asof.korayoner.dev/):
  pick an effective date and a knowledge date and read the answer with the
  reason every other row lost; a time map draws each row as a rectangle on
  the two axes, and a chart sets the values as known then against the
  values known today. Tabs for date-pair comparison, the history guard,
  lint and coverage, the rows, and SQL export with the as-of query. Turkish
  and English, light and dark, keyboard steps between change points; CSV
  files stay on the device.
- The WebAssembly build exposes a `Workbench` (timelines, explain, diff,
  lint, coverage, export) next to `guard` and `query`.
- New example `examples/bordro-motoru-history.csv`: 133 rows of Turkish
  payroll parameters, 2020–2026, with knowledge dates taken from the public
  commit history of Bordro Motoru's parameter file, including its real
  corrections; `bordro-motoru-history.mjs` rebuilds it.

## 0.3.0

- `export` writes the table as SQL (PostgreSQL, SQLite, MySQL/MariaDB, SQL
  Server) with keys, interval checks and the canonical as-of query;
  `--enforce-overlap` adds a PostgreSQL exclusion constraint.
- `lint` reports mixed units, effective gaps, withdrawn values and
  corrections later than `--max-retroactive-days`; exits 4 on findings,
  `--allow` skips a check.
- The CLI is now built on a library crate (`asof_contract`) with
  `Catalog::from_reader` for in-memory tables.
- Property tests check lookups against a brute-force reading of random
  valid tables, self-comparison never drifting, single-value changes always
  caught by the guard, day round trips, and one SVG rectangle per row.
- `explain` lists every row of a key with the reason it did or did not
  answer a lookup (Markdown or JSON).
- `timeline` shows a key's bitemporal history as Markdown, JSON or an SVG
  chart, with retroactive delays in days and superseded rows marked.
- GitHub Action (`uses: onerkoray/asof-contract@…`): installs a verified
  release for the runner, runs one command, writes the job summary and
  exposes the exit code. Tested on Linux, macOS and Windows runners.

## 0.2.0

- Add a history guard that compares two rule files over an effective date
  range at a fixed knowledge date and fails CI when past values change.

## 0.1.0

- Validate effective and knowledge intervals in a CSV rule table.
- Check continuous coverage for a given knowledge date.
- Look up the original or revised value using two dates.
- Compare values and units and emit Markdown or JSON.
- Add the Bordro Motoru June–July 2023 example and a synthetic
  retroactive correction example.
