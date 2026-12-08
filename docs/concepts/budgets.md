# CPU and memory budgets

Set `Config::max_cpu_instructions` and `Config::max_memory_bytes` to fail any action whose contract call costs more
than you allow. This catches regressions such as a loop over a growing list.

## What is measured

- Before each action Havoc resets the test host's budget, and the host resets it again before every top-level
  contract invocation (`soroban-sdk` 30, `CostEstimate::budget`).
- After the action Havoc reads `env.cost_estimate().budget()`: CPU instructions and memory bytes of the **last
  top-level invocation** in that action. If an action makes two calls, only the second is measured.
- An action that makes no contract call is measured as zero, not as the previous invariant check.
- The limit is checked after the action's outcome is judged and before invariants run. A `Budget` failure names
  the action and both measured values.

## Native registration under-reports

`env.register(MyContract, args)` links the contract as Rust code. No Wasm VM runs, so VM instantiation and
execution costs are missing, and the figures are much lower than on the network. The `soroban-sdk` documentation for
`cost_estimate` states this. Register the compiled Wasm instead:

```rust,ignore
let wasm = std::fs::read("target/wasm32v1-none/release/my_contract.wasm").unwrap();
let id = env.register(wasm.as_slice(), (&admin,));
```

havoc-target does this behind a `Build` trait, so one harness runs either way: `AmmSystem<Native>` for fast
campaigns and `AmmSystem<Wasm>` for budget checks.

## Worked numbers

One swap of 1,000 token A into a pool holding 100,000 A and 100,000 B, measured by
`harnesses/tests/wasm.rs::wasm_costs_more_than_native_for_the_same_swap`:

| Build | CPU instructions | Memory bytes |
| --- | --- | --- |
| Native registration | 355,326 | 137,833 |
| Compiled Wasm | 1,605,493 | 2,567,708 |

Measured in havoc-target's CI on 2026-12-08 (`soroban-sdk` 30, Wasm built with `--optimize=false`). The Wasm build
uses about 4.5 times the CPU and 19 times the memory of the native one.

## Choosing limits

These limits are your own regression ceilings, not network limits. To relate them to the network, read the current
Soroban settings with `stellar network settings --network testnet` (or mainnet) and keep a margin: the test host
does not model every cost of a real transaction, such as transaction size.
