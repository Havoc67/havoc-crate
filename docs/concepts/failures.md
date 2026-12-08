# Failures, shrinking and replay

## Failure kinds

| Kind | Meaning |
| --- | --- |
| `Invariant { name, message }` | An invariant returned false, returned `Err(message)`, or panicked |
| `Trap { action, message }` | An action panicked or the host reported a non-contract error |
| `UnexpectedError { action, code }` | The action listed acceptable codes with `expect_errors`, and the contract returned another one (or an error without a code) |
| `Budget { action, cpu, mem }` | The last top-level invocation in the action used more CPU instructions or memory bytes than the configured limit |

## The report

```text
detection::VaultSystem<0> on run 1, step 2: invariant `balances sum to total` violated: `balances sum to total` evaluated to false
sequence (2 of 12 generated steps):
    1: Step::new("deposit", vec![Actor(2), Int(1)])
    2: Step::new("transfer", vec![Actor(2), Actor(2), Int(1)])
replay: HAVOC_SEED=0xb HAVOC_RUNS=1 HAVOC_DEPTH=30
```

| Line | Meaning |
| --- | --- |
| First line | Harness type, run number, step number within the shown sequence, and the failure |
| `sequence (2 of 12 ...)` | The shrunk sequence has 2 steps; the original run had generated 12 |
| `Step::new(...)` | Each step as Rust code you can paste into `havoc::replay` |
| `replay:` | Environment variables that regenerate the original, unshrunk run |

The `Failure` value carries the same data: `kind`, `step_index`, `run_index`, `seed`, `depth`, `steps`,
`original_len` and `harness`.

## Shrinking

When `Config::shrink` is true (the default), Havoc:

1. Cuts the sequence after the failing step.
2. Tries removing a chunk of half the steps, then quarters, and so on down to single steps.
3. Keeps a removal when the shorter sequence still fails with the **same failure**: the same kind, naming the same
   invariant or action. Messages and measured values may differ.
4. Stops when no single step can be removed, or after 2,000 re-executions.

Worked example from the test suite: a run generated 12 steps; the self-transfer bug needs only a deposit and a
transfer from an actor to itself, so shrinking returns those 2 steps. Argument values are not shrunk yet.

## Replay

Regenerate the original run:

```sh
HAVOC_SEED=0xb HAVOC_RUNS=1 HAVOC_DEPTH=30 cargo test vault_books_balance
```

Keep the shrunk case as a regression test:

```rust,ignore
#[test]
fn self_transfer_regression() {
    let steps = [
        Step::new("deposit", vec![Arg::Actor(2), Arg::Int(1)]),
        Step::new("transfer", vec![Arg::Actor(2), Arg::Actor(2), Arg::Int(1)]),
    ];
    havoc::replay::<VaultSystem>(&Config::default(), &steps).expect("fixed");
}
```

`replay` panics if a step names an unknown action or has the wrong number of arguments.
