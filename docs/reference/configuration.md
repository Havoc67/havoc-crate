# Configuration and environment

## `Config`

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `runs` | `u32` | 256 | Sequences per campaign |
| `depth` | `usize` | 32 | Maximum steps per sequence; lengths are uniform in `1..=depth` |
| `seed` | `Option<u64>` | `None` (clock) | Base seed; run `i` uses `base + i` |
| `max_cpu_instructions` | `Option<u64>` | `None` | Limit for the last top-level invocation in each action |
| `max_memory_bytes` | `Option<u64>` | `None` | Same, for memory bytes |
| `shrink` | `bool` | `true` | Shrink failing sequences |

Always build `Config` with `..Config::default()` so new fields do not break your code.

## Environment variables

Read by `check` and `run` (not by `replay`). Empty values are ignored; invalid values panic with the variable name.

| Variable | Overrides | Format |
| --- | --- | --- |
| `HAVOC_SEED` | `seed` | Decimal or `0x` hexadecimal `u64` |
| `HAVOC_RUNS` | `runs` | Decimal or hex, must fit `u32` |
| `HAVOC_DEPTH` | `depth` | Decimal or hex |

None of them is a secret. Havoc reads no other variables, files or network resources.

## Versions

| Dependency | Version |
| --- | --- |
| `soroban-sdk` | 30.0.0 with `testutils` |
| `rand_chacha`, `rand_core` | 0.10 |
| Rust | 1.91 or newer (`rust-version` in `Cargo.toml`) |
