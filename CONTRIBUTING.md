# Contributing

Use GitHub Issues for bugs and feature requests. Include the CLI version,
the command, and a small synthetic CSV with expected and actual results.
Use the [security policy](SECURITY.md) for private reports.

Issues and pull requests in English are welcome. Fork the repository,
create a branch for your change, and open a pull request against main.
Describe the change, include verification results, and address review
feedback before merging.

Use Rust 1.89 or later. From a checkout, run:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Add an integration test for behaviour changes and update the README or
changelog when the CLI contract changes. Keep fixtures small, auditable,
and free of personal data. Include the upstream link and snapshot date
when a fixture is based on a real source. Contributions are licensed
under Apache-2.0.

## Releases

Update the Cargo version, regenerate the lockfile if needed, and record
user-visible changes in the changelog. Wait for CI on the release commit
before pushing the matching `vMAJOR.MINOR.PATCH` tag. Check the four
archives and `SHA256SUMS` in the draft release before publishing it.
