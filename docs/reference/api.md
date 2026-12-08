# API

All items are re-exported from the crate root (`havoc::...`). `use havoc::prelude::*;` imports the ones a harness
file needs: `action!`, `invariant!`, `Action`, `Actor`, `Amount`, `Arg`, `Bytes`, `Config`, `Harness`, `Invariant`,
`Step`, `Address` and `Env`.

## Running

| Function | Returns | Notes |
| --- | --- | --- |
| `check::<H: Harness>(cfg: Config)` | `Result<Stats, Box<Failure>>` | Applies `HAVOC_*` overrides, runs the campaign, shrinks the first failure |
| `run::<H>(cfg: Config)` | `Stats` | Panics with the failure report; use in `#[test]` |
| `replay::<H>(cfg: &Config, steps: &[Step])` | `Result<Stats, Box<Failure>>` | Runs one fixed sequence; reads only the budget limits from `cfg`; ignores `HAVOC_*` |

## `Harness`

```rust,ignore
pub trait Harness: Sized + 'static {
    const ACTORS: usize = 3;
    fn setup(env: &Env) -> Self;
    fn actions() -> Vec<Action<Self>>;
    fn invariants() -> Vec<Invariant<Self>>;
}
```

## Actions

| Item | Description |
| --- | --- |
| `action!("name", \|s: Self, p1: T1, ..\| body)` | Builds an `Action<Self>`. Each `T` implements `Param`. The body returns `()`, an `Outcome`, `Result<T, soroban_sdk::Error>`, or a client `try_*` result |
| `Action::new(name, gens, run)` | Low-level constructor used by the macro |
| `.expect_errors(&[u32])` | Allowed contract error codes; others are `UnexpectedError` |
| `.tolerate_traps()` | Traps count as rejections |
| `Outcome` | `Ok`, `Rejected(Option<u32>)`, `Trap(String)` |
| `IntoOutcome` | Conversion trait for action bodies |

## Parameter types (`Param`)

| Type | Generated value |
| --- | --- |
| `Actor` | Index in `0..ACTORS`; `.index()` returns it |
| `Amount<MIN, MAX>` | `i128` in `MIN..=MAX`, boundary-biased; the value is `.0` |
| `u32`, `u64`, `i128` | Full range, boundary-biased |
| `bool` | Uniform |
| `Bytes<N>` | `N` random bytes in `.0` |

Generated values are recorded as `Arg::Actor(usize)`, `Arg::Int(i128)`, `Arg::Bool(bool)` or `Arg::Bytes(Vec<u8>)`.

## Invariants

| Item | Description |
| --- | --- |
| `invariant!("name", \|s: Self\| bool)` | Fails with "`name` evaluated to false" |
| `Invariant::new(name, f)` | Same, without the macro |
| `Invariant::with_message(name, \|s\| Result<(), String>)` | Fails with your message |

## Results

| Type | Fields |
| --- | --- |
| `Stats` | `runs`, `steps`, `rejected` |
| `Failure` | `kind: FailureKind`, `step_index: Option<usize>`, `run_index: u32`, `seed: u64`, `depth: usize`, `steps: Vec<Step>`, `original_len: usize`, `harness: &'static str` |
| `FailureKind` | `Invariant { name, message }`, `Trap { action, message }`, `UnexpectedError { action, code }`, `Budget { action, cpu, mem }` |
| `Step` | `action: String`, `args: Vec<Arg>`; `Step::new(action, args)`; `Display` prints valid Rust |

## Built-in actions

| Function | Action name | Effect |
| --- | --- | --- |
| `advance_ledger(\|s: &Self\| &s.env)` | `advance_ledger` | Sequence +1..=1,000, timestamp +5 s per ledger |
| `advance_time(\|s: &Self\| &s.env)` | `advance_time` | Timestamp +1 s..=30 days |

## SEP-41

`sep41::invariants(view: fn(&S) -> TokenView) -> Vec<Invariant<S>>`, with
`TokenView { env, token, holders, total_supply: Option<i128>, closed_world: bool }`. See
[the SEP-41 guide](../guides/sep41-tokens.md).

## Gen

`Gen` is the deterministic generator (ChaCha8 seeded from `u64`). Custom `Param` implementations receive it:
`u64()`, `below(n)`, `bool()`, `fill(&mut [u8])`, `int(min, max)`, `actors()`.
