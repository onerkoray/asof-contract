# OpenSSF Best Practices Passing

[Passing criteria](https://www.bestpractices.dev/en/projects/1/passing).
This page records evidence for a future self-assessment.

| Area | Evidence |
|---|---|
| Public project, documentation, and license | [README](../README.md) and [Apache-2.0](../LICENSE) |
| Reporting issues and submitting changes | [Contributing guide](../CONTRIBUTING.md) and [GitHub Issues](https://github.com/onerkoray/asof-contract/issues) |
| Private vulnerability reporting and release support | [Security policy](../SECURITY.md) |
| Automatic lint and tests | [CI](../.github/workflows/ci.yml) and [integration tests](../tests/cli.rs) |
| Dependency updates and controlled builds | [Cargo.lock](../Cargo.lock), [Dependabot](../.github/dependabot.yml), pinned Actions and job-scoped permissions |
| Versioned release notes and package integrity | [Changelog](../CHANGELOG.md) and [draft release workflow](../.github/workflows/release.yml) |

Review the full criteria with the maintainer, including review practices,
security response history and applicable tooling, before submitting the
self-assessment.
