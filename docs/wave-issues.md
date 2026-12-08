# Wave issues: havoc-crate

Each issue below is scoped for one contributor within one Wave. `scripts/create-issues.sh` creates them on GitHub
from this file's titles, labels and bodies. Every PR must say `Closes #<issue>` and pass
`cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --all-targets --locked`.

## feat(ttl): detect expired persistent and instance entries
- Complexity: high
- Type: feature
- Files: `src/ttl.rs` (new), `src/runner.rs`, `src/lib.rs`, `tests/ttl.rs` (new), `docs/concepts/how-it-works.md`

**Summary.** Since Protocol 23 the test host restores archived entries automatically, so a contract that never calls
`extend_ttl` passes every Havoc run. Add an opt-in check that, after each step, finds persistent or instance entries
of the harness's contracts whose live-until ledger is below the current ledger, without restoring them (read the
host's storage map, not `get_ttl`, which restores).

**Acceptance criteria**
- [ ] `Config::check_ttl: bool` (default `false`) and a new `FailureKind::ExpiredEntry { contract, key, live_until }`.
- [ ] A test contract that writes a persistent entry without `extend_ttl` fails after `advance_ledger` moves past its TTL.
- [ ] The same contract with `extend_ttl` on every write passes 100 runs.
- [ ] The docs page explains why reading through the SDK hides expiry.

## feat(auth): real-authorization mode that proves `require_auth` is enforced
- Complexity: high
- Type: feature
- Files: `src/action.rs`, `src/runner.rs`, `tests/auth.rs` (new), `docs/guides/writing-a-harness.md`

**Summary.** All examples mock every authorization, so a missing `require_auth` is invisible. Let an action declare
its signers (`.signed_by(|s, args| vec![addr])`) and, when `Config::check_auth` is set, run the action once with
`env.mock_auths` limited to those signers and once with none: the unsigned call must not change state.

**Acceptance criteria**
- [ ] A test contract with a `transfer` that forgets `from.require_auth()` is reported as `FailureKind::MissingAuth`.
- [ ] The correct contract passes 100 runs with the check on.
- [ ] Harnesses that do not opt in behave exactly as before (existing tests unchanged).

## feat(shrink): shrink integer arguments as well as steps
- Complexity: medium
- Type: feature
- Files: `src/gen.rs`, `src/action.rs`, `src/runner.rs`, `tests/detection.rs`

**Summary.** Shrinking removes steps but leaves values such as `Int(731)`. Record each parameter's range when the
action is built (`Amount<MIN, MAX>` knows it) and, after step removal, try moving each integer towards the low end
of its range while the same failure still occurs.

**Acceptance criteria**
- [ ] The self-transfer bug in `tests/detection.rs` shrinks to `Int(1)` for both amounts.
- [ ] Shrinking never produces a value outside the parameter's range.
- [ ] `SHRINK_BUDGET` still bounds total re-executions.

## feat(stats): count checks per invariant and calls per action
- Complexity: medium
- Type: feature
- Files: `src/runner.rs`, `tests/features.rs`

**Summary.** A passing run reports only totals, so a harness whose actions are almost always rejected looks healthy.
Add per-action executed and rejected counts and per-invariant check counts to `Stats`, with a `Display` table.

**Acceptance criteria**
- [ ] `Stats` exposes counts keyed by action and invariant name.
- [ ] A test asserts two distinct invariants were each checked more than once.
- [ ] The README quick start shows the printed table.

## test(sep41): exercise allowances and expiry in the Stellar Asset Contract harness
- Complexity: trivial
- Type: test
- Files: `tests/features.rs`

**Summary.** The SAC harness only mints and burns, so `sep41.no_negative_allowance` is checked against zero
allowances. Add `approve`, `transfer_from` and `burn_from` actions with expirations within 0 to 1,000 ledgers.

**Acceptance criteria**
- [ ] The three actions run with the SAC's real error codes listed in `expect_errors`.
- [ ] The campaign passes with seed 3 and reports at least one rejection from an expired allowance.

## docs(examples): show `expect_errors` and `tolerate_traps` with a runnable example
- Complexity: trivial
- Type: docs
- Files: `examples/expected_errors.rs` (new), `docs/guides/writing-a-harness.md`

**Summary.** The difference between an expected contract error, an unexpected one and a trap is central to reading
Havoc reports but is only shown inside tests. Add a small runnable example and link it from the guide.

**Acceptance criteria**
- [ ] `cargo run --example expected_errors` prints one passing and one failing campaign and names the error code.
- [ ] CI runs the example.

## ci: run a long nightly campaign
- Complexity: trivial
- Type: ci
- Files: `.github/workflows/nightly.yml` (new)

**Summary.** CI runs short campaigns. Add a scheduled workflow that runs the test suite with `HAVOC_RUNS=5000` and
uploads the report of any failure.

**Acceptance criteria**
- [ ] Workflow runs on `schedule` and `workflow_dispatch`.
- [ ] A failing run's output, including the replay line, is attached as an artifact.
