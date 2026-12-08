# Contributing to Havoc

Thank you for helping. Havoc takes part in the [Stellar Wave](https://www.drips.network/wave/stellar) on Drips.

## Before you start

1. Pick an open issue. Wave issues carry the `Stellar Wave` label and a complexity label.
2. Comment on the issue or apply through Drips, and wait to be assigned before you write code.
3. Keep one issue per pull request and write `Closes #<number>` in the description.

## Setup

Rust 1.91 or newer (`rustup update stable`). No network access, keys or Stellar CLI are needed for this repo.

```sh
git clone https://github.com/Havoc67/havoc-crate
cd havoc-crate
cargo test --all-targets --locked
```

## Checks (CI runs the same)

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

## Rules

- Every behaviour change comes with a test. A new failure kind needs a planted-bug test in `tests/detection.rs`
  that proves Havoc finds it.
- Do not delete or weaken an existing test to make a change pass.
- Use synthetic addresses (`Address::generate`) and amounts. Never commit keys or `.env` files.
- No `unwrap()` in library code outside tests unless the invariant is documented next to it.
- Commit messages follow `type(scope): description`, for example `feat(runner): shrink integer arguments`.
- Update `CHANGELOG.md` and the docs page that describes the behaviour you changed.

## Documentation

The `docs/` folder is the source of the documentation site. `docs/SUMMARY.md` is the table of contents; add new
pages there.

## Questions

Ask on the issue. Report security problems privately as described in [SECURITY.md](SECURITY.md).
