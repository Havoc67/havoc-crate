# Token issuers: the SEP-41 pack

`havoc::sep41::invariants(view)` returns three invariants for any contract that implements the SEP-41 token
interface:

| Invariant | Check |
| --- | --- |
| `sep41.no_negative_balance` | `balance(h) >= 0` for every holder you list |
| `sep41.no_negative_allowance` | `allowance(a, b) >= 0` for every pair of listed holders |
| `sep41.supply_accounting` | If you supply a total: the sum of balances equals it (closed world) or does not exceed it |

SEP-41 itself has no `total_supply` function. If your token has one, pass it; if not, track mints and burns in the
harness, as `tests/features.rs` does for the Stellar Asset Contract.

```rust,ignore
fn view(s: &TokenSystem) -> TokenView {
    TokenView {
        env: s.env.clone(),
        token: s.token.address.clone(),
        holders: s.users.clone(),
        total_supply: Some(s.token.total_supply()),
        closed_world: true,
    }
}

fn invariants() -> Vec<Invariant<Self>> {
    sep41::invariants(view)
}
```

Set `closed_world: true` only if `holders` includes every address that can ever hold the token. In the AMM example
the pool contract is added to the holders for that reason.

## Worked example

The havoc-target token test runs 100 sequences of up to 40 steps over `mint`, `transfer`, `approve`,
`transfer_from`, `burn`, `burn_from` and `advance_ledger`, with three holders. After every step the three SEP-41
invariants are evaluated: 3 balance reads, 9 allowance reads and 3 more balance reads for the sum.

## What the pack does not check

- Events, `decimals`, `name` and `symbol`.
- Allowance expiry semantics beyond non-negativity. Add your own invariant if your token has rules for them.
- Authorization (see [Writing a harness](writing-a-harness.md#authorization)).
