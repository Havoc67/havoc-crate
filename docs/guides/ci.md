# CI maintainers: campaigns in CI

## Pull requests: fixed seeds

Give every campaign in your test suite a fixed `seed`. A PR then runs the same sequences every time, so a red build
means the code changed, not the dice.

```rust,ignore
havoc::run::<MySystem>(Config { runs: 100, depth: 40, seed: Some(1), ..Config::default() });
```

## Nightly: more runs, new seeds

The environment overrides apply to every campaign in the process:

```yaml
# .github/workflows/nightly.yml
on:
  schedule: [{ cron: "0 3 * * *" }]
  workflow_dispatch:
jobs:
  havoc:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test --locked
        env:
          HAVOC_RUNS: "5000"
          HAVOC_SEED: ${{ github.run_id }}
```

`HAVOC_SEED` replaces the seed in code, so each night explores new sequences while staying reproducible from the
logs: the failure report prints the per-run seed and depth.

## Reproducing a CI failure locally

Copy the `replay:` line from the log and prefix your test command with it:

```sh
HAVOC_SEED=0x1f3a HAVOC_RUNS=1 HAVOC_DEPTH=40 cargo test --test havoc
```

Then turn the shrunk steps into a `havoc::replay` regression test (see
[Failures, shrinking and replay](../concepts/failures.md#replay)).

## Budgets in CI

Budget limits are only meaningful on compiled Wasm. Build first, then run the Wasm campaigns, as havoc-target does:

```yaml
      - run: rustup target add wasm32v1-none
      - run: stellar contract build --locked --optimize=false
      - run: cargo test --locked -p my-harnesses --test wasm -- --ignored
```

## Snapshots on disk

Havoc creates its environments with `capture_snapshot_at_drop: false`, so campaigns do not write `test_snapshots/`
files.
