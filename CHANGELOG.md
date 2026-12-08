# Changelog

## Unreleased

- Add a history guard that compares two rule files over an effective date
  range at a fixed knowledge date and fails CI when past values change.

## 0.1.0

- Validate effective and knowledge intervals in a CSV rule table.
- Check continuous coverage for a given knowledge date.
- Look up the original or revised value using two dates.
- Compare values and units and emit Markdown or JSON.
- Add the Bordro Motoru June–July 2023 example and a synthetic
  retroactive correction example.
