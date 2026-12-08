# Quick start

Five minutes from an existing Soroban contract crate to a first campaign.

## 1. Requirements

- Rust 1.91 or newer.
- A contract crate built with `soroban-sdk` 30 whose `Cargo.toml` has `crate-type = ["lib", "cdylib"]`, so tests
  can link it as a Rust library.

## 2. Add the dependency

```toml
[dev-dependencies]
havoc = { package = "soroban-havoc", git = "https://github.com/Havoc67/havoc-crate" }
soroban-sdk = { version = "30.0.0", features = ["testutils"] }
```

## 3. Write a harness

Create `tests/havoc.rs`:

```rust,ignore
use havoc::prelude::*;
use my_contract::{Counter, CounterClient};
use soroban_sdk::testutils::Address as _;

struct CounterSystem {
    counter: CounterClient<'static>,
    users: Vec<Address>,
}

impl Harness for CounterSystem {
    fn setup(env: &Env) -> Self {
        env.mock_all_auths();
        let id = env.register(Counter, ());
        CounterSystem {
            counter: CounterClient::new(env, &id),
            users: (0..Self::ACTORS).map(|_| Address::generate(env)).collect(),
        }
    }

    fn actions() -> Vec<Action<Self>> {
        vec![action!("add", |s: Self, who: Actor, n: Amount<0, 1_000>| {
            s.counter.try_add(&s.users[who.index()], &(n.0 as u32))
        })]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        vec![invariant!("per-user counts sum to the total", |s: Self| {
            s.users.iter().map(|u| s.counter.get(u) as u64).sum::<u64>() == s.counter.total()
        })]
    }
}

#[test]
fn counter_invariants_hold() {
    let stats = havoc::run::<CounterSystem>(Config { seed: Some(1), ..Config::default() });
    assert!(stats.steps > 0);
}
```

Replace `Counter`, `add`, `get` and `total` with your contract's names.

## 4. Run it

```sh
cargo test --test havoc
```

A pass prints nothing special. A failure panics with the report described in
[Failures, shrinking and replay](../concepts/failures.md).

## 5. Next steps

- List the contract errors each action may legitimately return with `.expect_errors(&[..])`.
- Add `havoc::advance_ledger(|s: &Self| &s.env)` if your contract depends on time or ledger numbers (store the `Env`
  in your system struct).
- Run on compiled Wasm when you set CPU or memory limits: see [CPU and memory budgets](../concepts/budgets.md).
