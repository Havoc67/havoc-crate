# Changelog

All notable changes are listed here. The project follows semantic versioning.

## Unreleased

### Added
- Failure reports print the failing sequence and a `HAVOC_SEED` / `HAVOC_RUNS` / `HAVOC_DEPTH` replay line.
- Shrinking: steps are removed while the same failure still occurs (`Config::shrink`, on by default).
- `replay` runs a fixed sequence of `Step`s as a regression test.
- Planted-bug tests (`tests/detection.rs`) for invariant violations, traps, unexpected errors, determinism and replay.
- Documentation site source in `docs/`, Wave issue list and `scripts/create-issues.sh`.

### Fixed
- A panic in a contract whose client reports `soroban_sdk::Error` was counted as an expected rejection. It is now a
  trap. Authorization failures remain rejections.

### Changed
- Each run's sequence is generated before execution, so sequences for a given seed differ from 0.1.0.
- `Failure` has new fields (`seed`, `depth`, `steps`, `original_len`); `Config` has `shrink`.

## 0.1.0

- Local stateful contract tests, invariant diagnostics, ledger actions, budget checks, and a SEP-41 invariant pack.
