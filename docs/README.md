# Introduction

Havoc is a Rust library for stateful invariant testing of Soroban smart contracts on Stellar. It runs inside
`cargo test`, in the same `soroban-sdk` test host as ordinary unit tests.

You give Havoc three things:

1. **Setup**: how to deploy your contracts and create test accounts in a fresh environment.
2. **Actions**: the calls a user may make, with typed parameters Havoc generates (an actor, an amount in a range).
3. **Invariants**: properties that must hold after every call, such as "balances sum to the total supply".

Havoc then runs many random sequences of actions. After every step it checks every invariant. When one fails, it
removes steps until the failure needs as few as possible, prints that sequence, and prints a seed that regenerates
the original run.

## Who this documentation is for

| Reader | Start with |
| --- | --- |
| Contract developer who wants to test a contract | [Quick start](guides/quick-start.md), then [Writing a harness](guides/writing-a-harness.md) |
| Token issuer checking a SEP-41 token | [The SEP-41 pack](guides/sep41-tokens.md) |
| Maintainer adding Havoc to CI | [Campaigns in CI](guides/ci.md) |
| Reviewer or auditor reading a Havoc result | [What a pass means](guides/reviewers.md) and [Limitations](limitations.md) |
| Contributor | [Contributing](contributing.md) and [Wave issues](wave-issues.md) |

## Why sequences matter on Soroban

Many contract bugs need more than one call. A pool that rounds a withdrawal in the caller's favour loses one unit
per withdrawal, and only a deposit followed by a partial withdrawal shows it. The example repository
[havoc-target](https://github.com/Havoc67/havoc-target) contains exactly that bug; Havoc finds it in the first
campaign and shrinks the report to a deposit and a withdrawal.

Some facts about the Soroban test host shape what Havoc can and cannot see:

- Contracts registered natively (as Rust code) skip the Wasm VM, so their CPU and memory figures are lower than on
  the network. The `soroban-sdk` documentation for `cost_estimate` says so, and the
  [budgets page](concepts/budgets.md) shows how to register compiled Wasm instead.
- The budget resets before every top-level contract invocation (`soroban-sdk` 30, `CostEstimate::budget`).
- Since Protocol 23 the host restores archived entries automatically (CAP-0066), and in tests reading an expired
  entry succeeds. Havoc does not detect missing TTL extensions yet; see [Limitations](limitations.md).

## Status

Version 0.1.0 plus unreleased changes listed in the CHANGELOG. Unaudited. Not published to crates.io. Supports
`soroban-sdk` 30 and Rust 1.91 or newer.
