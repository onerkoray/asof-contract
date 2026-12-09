# Example inputs

## Bordro Motoru, 2023

The fixture contains three parameters from the live read-only Bordro Motoru
API, retrieved on 8 December 2026. The two responses gave 6 December
2026 as the parameter update date.

| Parameter | 30 June 2023 | 1 July 2023 |
|---|---:|---:|
| Gross monthly minimum wage | 10008.00 TRY | 13414.50 TRY |
| Monthly SGK contribution ceiling | 75060.00 TRY | 100608.90 TRY |
| Severance ceiling per year of service | 19982.83 TRY | 23489.83 TRY |

[Bordro Motoru](https://korayoner.dev/bordro/) ·
[June API response](https://korayoner.dev/api/mevzuat/v1/parametreler/?tarih=2023-06-30) ·
[July API response](https://korayoner.dev/api/mevzuat/v1/parametreler/?tarih=2023-07-01)

The API's effective end dates are inclusive. The fixture adds one day to
encode them as exclusive end dates. It uses the capture date as the
knowledge start for the archived values. The original publication date
of a historical rule is outside the scope of this snapshot. Each row
includes the source link supplied by the API. Tests use the pinned
snapshot so an API outage or later edit cannot change their result.

## Retroactive price correction

The synthetic `retroactive.csv` sets a 19.00 USD monthly price effective
1 July. A correction published 15 August raises it to 20.00 USD from
the same effective date. A July lookup made with an August 14
knowledge date returns the original price. From August 15 it returns the
corrected price.

Use `retroactive-before.csv` as the baseline snapshot before that
correction. The history guard accepts the revised CSV at an August 14
knowledge date because it still returns the original price for July.
At an August 15 knowledge date, the two snapshots differ.

## Bordro Motoru parameter history

`bordro-motoru-history.csv` is the bitemporal history of sixteen Turkish
payroll parameters for 2020–2026, as the public parameter file behind
[Bordro Motoru](https://korayoner.dev/bordro/) published them. The effective
dates come from the year and month blocks of each version of
[`bordro/parametreler.js`](https://github.com/onerkoray/onerkoray.github.io/commits/main/bordro/parametreler.js);
the knowledge dates are the Istanbul calendar days of its commits, from the
first public commit on 5 September 2026 to 6 December 2026. Every row links
to the commit it was first published in.

The corrections in it are real. Until 25 September 2026 the file carried
2026's employer social security share (21.75%) into every earlier year; the
correction restored 20.5% for 2020 to August 2024 and 20.75% after. On
6 December 2026 the 2023–2025 contribution ceilings moved to the rounded
daily ceiling times 30 (for example 100,608.75 to 100,608.90 TRY for July
2023). A lookup with an earlier knowledge date still returns what the file
said then:

```sh
asof-contract get examples/bordro-motoru-history.csv --key sgk-employer-share --on 2023-07-01 --known-on 2026-09-24   # 21.75
asof-contract get examples/bordro-motoru-history.csv --key sgk-employer-share --on 2023-07-01 --known-on 2026-09-25   # 20.50
```

`bordro-motoru-history.mjs` rebuilds the table from a clone of that
repository; the header of the script gives the command and the last commit
included. Parameters the file adds later (such as the disability deductions)
appear from the day they were published, so they are absent at earlier
knowledge dates.
