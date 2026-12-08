# Reviewers and auditors: what a pass means

A passing Havoc campaign says: **for the sequences that were generated, every listed invariant held after every
step, no action trapped, and no action returned an error it was not allowed to return.** It does not say more.

## Questions to ask about a harness

| Question | Where to look |
| --- | --- |
| Are the invariants strong? "Balances are non-negative" catches little; "balances sum to supply" catches a lot. | `Harness::invariants` |
| Are authorization checks mocked? | `env.mock_all_auths()` in `setup` means auth is not tested |
| Do the actions reach deep states? Mostly rejected calls explore nothing. | `Stats::rejected` versus `Stats::steps` |
| Are expected errors listed? Without `expect_errors`, any contract error is accepted. | `.expect_errors` on each action |
| Is the closed-world flag honest? | `TokenView::closed_world` and its `holders` list |
| How many sequences ran, and how long were they? | `Config::runs`, `Config::depth`, `HAVOC_*` in CI |
| Were budget limits measured on Wasm? | Native registration under-reports CPU and memory |
| Does the contract extend TTLs? Havoc will not tell you. | Contract code, or a TTL-aware tool |

## Reading the example evidence

The havoc-target repository shows the tool working on both sides:

- the healthy token and pool pass 100-run campaigns with fixed seeds;
- a pool with one changed line (withdrawals rounded up) fails the same campaign, and the report is shrunk to a
  short deposit-and-withdraw sequence;
- the same harnesses run on the compiled Wasm with CPU and memory ceilings in CI.

Havoc's own repository has planted-bug tests for each failure kind in `tests/detection.rs`.

## Not covered

See [Limitations and prior art](../limitations.md). In particular: missing `require_auth`, missing `extend_ttl`,
and resource limits relative to the live network are outside what Havoc checks today.
