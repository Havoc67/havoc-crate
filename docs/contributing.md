# Contributing

Havoc welcomes contributions through the [Stellar Wave](https://www.drips.network/wave/stellar) on Drips and
through ordinary pull requests.

1. Choose an issue from [Wave issues](wave-issues.md) or the GitHub issue list and wait to be assigned.
2. Fork, branch, and keep the PR to one issue. Write `Closes #<number>` in the description.
3. Run the checks:

   ```sh
   cargo fmt --all --check
   cargo clippy --all-targets --locked -- -D warnings
   cargo test --all-targets --locked
   ```

4. Add a test for every behaviour change. A new failure kind needs a planted bug in `tests/detection.rs` that
   Havoc must find.
5. Update `CHANGELOG.md` and the page in `docs/` that describes the behaviour. New pages go in `docs/SUMMARY.md`.

The full guide is [CONTRIBUTING.md](https://github.com/Havoc67/havoc-crate/blob/main/CONTRIBUTING.md). Report
security problems privately: [SECURITY.md](https://github.com/Havoc67/havoc-crate/blob/main/SECURITY.md).

## Maintainers

| GitHub |
| --- |
| [precious1joe](https://github.com/precious1joe) |
