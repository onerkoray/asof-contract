# Security policy

The latest minor release series receives security fixes. Report
suspected vulnerabilities using GitHub's
[private vulnerability reporting](https://github.com/onerkoray/asof-contract/security/advisories/new).
Include the CLI version, impact, and a minimal synthetic reproducer.
Reports should omit credentials, payroll records, and other personal data.

Maintainers triage reports privately and coordinate disclosure through
GitHub Security Advisories. Security fixes and any user action will be
documented in the changelog and release notes.

## Security design and safe use

The CLI takes a local CSV file and emits a validation result or a report.
It does not connect to a service, execute input as a command, or use
credentials. Run it with the caller's normal filesystem privileges and
give it only the file it needs.

- CSV files are data. The parser checks the expected headers and date
  syntax. Conflicting intervals fail validation before a lookup.
- File size and validation cost are controlled by the caller. The CLI
  loads rules in memory and checks overlap among each key's candidate
  intervals. Cap input size and process resources before running it
  on files from untrusted sources.
- Source strings are recorded for provenance. The CLI does not fetch
  them. Markdown output escapes table delimiters and markup characters.
  Review any output before publishing it or including a job summary
  when a CSV contains confidential values.
- Use read-only workflow permissions for tests on contributed changes.
  Release publishing uses a separate job with narrowly scoped write
  access. Download release archives over HTTPS and verify their SHA-256
  sums against the release checklist.
