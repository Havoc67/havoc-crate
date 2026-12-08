# Limitations and prior art

## What Havoc does not do

| Gap | Effect | Tracked as |
| --- | --- | --- |
| No TTL or archival check | Since Protocol 23 the test host restores archived entries, so missing `extend_ttl` is invisible | Wave issue `feat(ttl)` |
| No real-auth mode; examples mock all auths | Missing `require_auth` is invisible | Wave issue `feat(auth)` |
| Shrinking removes steps only | Reports may show large argument values | Wave issue `feat(shrink)` |
| No per-action or per-invariant counters | A harness that rarely does anything looks healthy | Wave issue `feat(stats)` |
| No coverage-guided mode | Random search only | Not planned yet |
| Budget limits are absolute numbers | Not tied to current network limits | Use `stellar network settings` to pick values |
| Not on crates.io | Depend on the git URL | Maintainer task |

## Other tools

| Tool | Choose it when |
| --- | --- |
| [Soroban-Fuzzer](https://github.com/soroban-dev-labs/Soroban-Fuzzer) | You want missing-auth and expired-entry checks, model-based testing, mainnet-relative budgets or libFuzzer |
| [Breakwater](https://breakwater.belvast.de/docs) | You test OpenZeppelin smart-account policies or want failing cases exported as tests |
| [Stellar fuzzing guide](https://developers.stellar.org/docs/build/guides/testing/fuzzing) | You want plain `cargo-fuzz` or `cargo-afl` with `arbitrary` inputs |
| Havoc | You want a small library with two macros, no proptest dependency, and a SEP-41 pack |

These overlap heavily with Havoc. The comparison is here so you can pick the right one.
