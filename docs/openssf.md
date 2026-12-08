# OpenSSF Best Practices Passing

This assessment records the evidence for asof-contract v0.1.0 as of
8 December 2026. The repository's [answer proposals](../.bestpractices.json)
follow the [OpenSSF Passing criteria](https://www.bestpractices.dev/en/projects/1/passing)
and can populate the authenticated assessment form.

OpenSSF awarded the [Passing badge](https://www.bestpractices.dev/en/projects/17739/passing)
on 8 December 2026. The maintainer confirmed the two developer-knowledge
criteria. Optional criteria remain unmet where the practice has no
verified evidence.

| Criterion | Level | Proposed answer | Evidence |
|---|---|---|---|
| `description_good` | MUST | Met | README introduces offline tests for effective-dated rules and backdated corrections. https://github.com/onerkoray/asof-contract |
| `interact` | MUST | Met | README links to releases and the contribution guide, which describes filing issues and pull requests. https://github.com/onerkoray/asof-contract |
| `contribution` | MUST | Met | The contribution guide explains how to file issues, open a pull request, and run checks. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `contribution_requirements` | SHOULD | Met | The guide states formatting, Clippy, test, documentation, and fixture requirements. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `floss_license` | MUST | Met | The project is released under Apache-2.0. https://github.com/onerkoray/asof-contract/blob/main/LICENSE |
| `floss_license_osi` | SUGGESTED | Met | Apache-2.0 is OSI-approved. https://opensource.org/license/apache-2-0 |
| `license_location` | MUST | Met | https://github.com/onerkoray/asof-contract/blob/main/LICENSE |
| `documentation_basics` | MUST | Met | The README explains installation, the quick start, usage, and links to safe use guidance. https://github.com/onerkoray/asof-contract |
| `documentation_interface` | MUST | Met | The README documents the CSV format, subcommands, result formats, and exit codes. https://github.com/onerkoray/asof-contract/blob/main/README.md#csv-contract |
| `sites_https` | MUST | Met | Repository, documentation, and all downloads are delivered over HTTPS. https://github.com/onerkoray/asof-contract/releases/tag/v0.1.0 |
| `discussion` | MUST | Met | Public GitHub issues and pull requests are searchable and URL-addressable. https://github.com/onerkoray/asof-contract/issues |
| `english` | SHOULD | Met | Documentation is in English. The contribution policy welcomes issues and pull requests in English. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `maintained` | MUST | Met | The repository is actively maintained, with a released CLI and documented vulnerability reporting. https://github.com/onerkoray/asof-contract/commits/main |
| `repo_public` | MUST | Met | The complete source is publicly downloadable via Git. https://github.com/onerkoray/asof-contract |
| `repo_track` | MUST | Met | Git records changes and their authors. https://github.com/onerkoray/asof-contract/commits/main |
| `repo_interim` | MUST | Met | The public main branch exposes work between versions. https://github.com/onerkoray/asof-contract/commits/main |
| `repo_distributed` | SUGGESTED | Met | The project uses Git, a distributed version control system. |
| `version_unique` | MUST | Met | Version 0.1.0 is recorded in Cargo.toml and identified by its Git tag. https://github.com/onerkoray/asof-contract/tree/v0.1.0 |
| `version_semver` | SUGGESTED | Met | The release process uses MAJOR.MINOR.PATCH. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md#releases |
| `version_tags` | SUGGESTED | Met | The release has the annotated v0.1.0 tag. https://github.com/onerkoray/asof-contract/tags |
| `release_notes` | MUST | Met | The changelog provides a human-readable summary of the release. https://github.com/onerkoray/asof-contract/blob/v0.1.0/CHANGELOG.md |
| `release_notes_vulns` | MUST | N/A | The initial release fixes no previously published runtime vulnerability in this project. |
| `report_process` | MUST | Met | Submit bug reports through GitHub Issues as documented in the contribution guide. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `report_tracker` | SHOULD | Met | Individual issues are tracked on GitHub. https://github.com/onerkoray/asof-contract/issues |
| `report_responses` | MUST | Met | This newly released project had no eligible public bug reports on 8 December 2026. Its issue archive is public. https://github.com/onerkoray/asof-contract/issues |
| `enhancement_responses` | SHOULD | Met | This newly released project had no eligible enhancement requests on 8 December 2026. https://github.com/onerkoray/asof-contract/issues |
| `report_archive` | MUST | Met | https://github.com/onerkoray/asof-contract/issues?q=is%3Aissue |
| `vulnerability_report_process` | MUST | Met | The security policy documents how to report suspected vulnerabilities. https://github.com/onerkoray/asof-contract/blob/main/SECURITY.md |
| `vulnerability_report_private` | MUST | Met | GitHub private vulnerability reporting is enabled. https://github.com/onerkoray/asof-contract/security/advisories/new |
| `vulnerability_report_response` | MUST | N/A | The GitHub repository had received no vulnerability reports as of 8 December 2026. |
| `build` | MUST | Met | Cargo builds the source from the manifest and lockfile. All four release targets built successfully. https://github.com/onerkoray/asof-contract/actions/runs/48009043607 |
| `build_common_tools` | SUGGESTED | Met | The code uses the standard Rust toolchain and Cargo. https://github.com/onerkoray/asof-contract/blob/main/Cargo.toml |
| `build_floss_tools` | SHOULD | Met | The Linux build uses the open-source Rust compiler, Cargo, and standard system toolchain. https://github.com/onerkoray/asof-contract/actions/runs/48009043607 |
| `test` | MUST | Met | Apache-2.0 integration tests run with cargo test --locked, as documented in the contributor guide. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `test_invocation` | SHOULD | Met | Cargo's standard test command runs the suite. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `test_most` | SUGGESTED | Unmet | The integration suite tests the exposed commands and selected failure cases. Branch coverage has not been measured. https://github.com/onerkoray/asof-contract/blob/main/tests/cli.rs |
| `test_continuous_integration` | SUGGESTED | Met | GitHub Actions tests pushes to main and pull requests on Linux, Windows, macOS, and minimum Rust. https://github.com/onerkoray/asof-contract/blob/main/.github/workflows/ci.yml |
| `test_policy` | MUST | Met | Behaviour changes require tests in the contribution guide. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `tests_are_added` | MUST | Met | The initial release includes tests for the payroll boundary and retroactive fixes, plus error paths. https://github.com/onerkoray/asof-contract/blob/v0.1.0/tests/cli.rs |
| `tests_documented_added` | SUGGESTED | Met | The contribution guide specifies integration tests for behaviour changes. https://github.com/onerkoray/asof-contract/blob/main/CONTRIBUTING.md |
| `warnings` | MUST | Met | CI runs Rust Clippy against all targets and rejects warnings. https://github.com/onerkoray/asof-contract/blob/main/.github/workflows/ci.yml |
| `warnings_fixed` | MUST | Met | Clippy completed without warnings on the v0.1.0 tag commit. https://github.com/onerkoray/asof-contract/actions/runs/48008889358 |
| `warnings_strict` | SUGGESTED | Met | CI treats all enabled Clippy warnings as errors. https://github.com/onerkoray/asof-contract/blob/main/.github/workflows/ci.yml |
| `know_secure_design` | MUST | Met | The maintainer confirmed that a primary developer understands secure software design principles. The CLI security design documents validation, least privilege, and execution boundaries. https://github.com/onerkoray/asof-contract/blob/main/SECURITY.md#security-design-and-safe-use |
| `know_common_errors` | MUST | Met | The maintainer confirmed that a primary developer understands common vulnerability-causing errors in this kind of CLI and ways to mitigate them, including untrusted inputs, report escaping, and resource exhaustion. https://github.com/onerkoray/asof-contract/blob/main/SECURITY.md#security-design-and-safe-use |
| `crypto_published` | MUST | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_call` | SHOULD | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_floss` | MUST | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_keylength` | MUST | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_working` | MUST | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_weaknesses` | SHOULD | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_pfs` | SHOULD | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_password_storage` | MUST | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `crypto_random` | MUST | N/A | The offline CLI has no authentication, credential storage, network protocols, or runtime cryptography. Release checksums are generated by standard external tooling. |
| `delivery_mitm` | MUST | Met | Release archives and SHA-256 sums are served on GitHub via HTTPS. https://github.com/onerkoray/asof-contract/releases/tag/v0.1.0 |
| `delivery_unsigned` | MUST | Met | The SHA-256 file is distributed over HTTPS. https://github.com/onerkoray/asof-contract/releases/download/v0.1.0/SHA256SUMS |
| `vulnerabilities_fixed_60_days` | MUST | Met | Review on 8 December 2026 found no public advisories for this project. GitHub Dependabot vulnerability alerts are enabled. https://github.com/onerkoray/asof-contract/security/advisories |
| `vulnerabilities_critical_fixed` | SHOULD | Met | The project had no known critical vulnerabilities or received reports when assessed on 8 December 2026. https://github.com/onerkoray/asof-contract/security/advisories |
| `no_leaked_credentials` | MUST | Met | Project history and workflow configuration contain no private credentials. The draft-release job receives a scoped GitHub token at runtime. https://github.com/onerkoray/asof-contract/blob/main/.github/workflows/release.yml |
| `static_analysis` | MUST | Met | Clippy analyzes Rust source beyond compiler warnings. The all-targets lint passed on the exact v0.1.0 commit before tagging and release. https://github.com/onerkoray/asof-contract/actions/runs/48008889358 |
| `static_analysis_common_vulnerabilities` | SUGGESTED | Unmet | Clippy is used for correctness and quality. A dedicated source security scanner has not been adopted. |
| `static_analysis_fixed` | MUST | Met | No medium or higher exploitable issue was identified by the checks on the release commit. https://github.com/onerkoray/asof-contract/actions/runs/48008889358 |
| `static_analysis_often` | SUGGESTED | Met | Clippy runs on pushes to main and pull requests. https://github.com/onerkoray/asof-contract/blob/main/.github/workflows/ci.yml |
| `dynamic_analysis` | SUGGESTED | Unmet | The project has functional integration tests. It has not yet adopted a fuzzer, dynamic analysis scanner, or measured 80% branch coverage. |
| `dynamic_analysis_unsafe` | SUGGESTED | N/A | Project code is written in safe Rust. https://github.com/onerkoray/asof-contract/tree/main/src |
| `dynamic_analysis_enable_assertions` | SUGGESTED | Met | The regular test workflow runs debug builds and integration assertions. https://github.com/onerkoray/asof-contract/blob/main/.github/workflows/ci.yml |
| `dynamic_analysis_fixed` | MUST | N/A | The project has not run dedicated dynamic security analysis. |
