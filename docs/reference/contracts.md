# Fixture contract reference

The example contracts live in [havoc-target](https://github.com/Havoc67/havoc-target). They exist to be tested,
are unaudited, and are not deployed anywhere.

## Token (`contracts/token`, `havoc-target-token`)

SEP-41 token with an admin-only `mint` and a non-standard `total_supply`. 7 decimals, name "Havoc Target Token",
symbol "HVC".

| Function | Auth | Effect | Errors |
| --- | --- | --- | --- |
| `__constructor(admin)` | none | Stores admin, supply 0 | |
| `mint(to, amount)` | admin | Supply and `to` balance += amount; `mint` event | 1 NegativeAmount, 5 Overflow |
| `total_supply()` | none | Sum of all balances | |
| `balance(id)` | none | Balance, 0 if unset | |
| `transfer(from, to: MuxedAddress, amount)` | `from` | Moves amount; `transfer` event | 1, 2 InsufficientBalance, 5 |
| `approve(from, spender, amount, live_until_ledger)` | `from` | Sets allowance; `approve` event | 1, 4 BadExpiration |
| `allowance(from, spender)` | none | Amount, 0 once `live_until_ledger` has passed | |
| `transfer_from(spender, from, to, amount)` | `spender` | Spends allowance, moves amount | 1, 2, 3 InsufficientAllowance, 5 |
| `burn(from, amount)` | `from` | Balance and supply -= amount; `burn` event | 1, 2 |
| `burn_from(spender, from, amount)` | `spender` | Spends allowance, burns | 1, 2, 3 |
| `decimals()`, `name()`, `symbol()` | none | Metadata | |

Storage: `Admin` and `TotalSupply` in instance storage; `Balance(Address)` in persistent storage;
`Allowance(from, spender)` in temporary storage with TTL up to `live_until_ledger`. Balances and the instance are
extended to 120,960 ledgers (about 7 days at 5 seconds per ledger) when written, once fewer than 103,680 remain.

## Pool (`contracts/amm`, `havoc-target-amm`)

Constant-product pool for two SEP-41 tokens with a 0.3% swap fee.

| Function | Auth | Effect | Errors |
| --- | --- | --- | --- |
| `__constructor(token_a, token_b)` | none | Stores tokens, empty pool | |
| `deposit(from, amount_a, amount_b) -> i128` | `from` | First deposit mints `isqrt(a x b)` shares; later deposits mint `min(a x S / Ra, b x S / Rb)` | 1 BadAmount, 3 ZeroOutput, 5 Overflow |
| `withdraw(from, shares) -> (i128, i128)` | `from` | Pays `shares x Ra / S` and `shares x Rb / S`, rounded down | 1, 2 InsufficientShares, 5 |
| `swap(from, a_to_b, amount_in) -> i128` | `from` | Pays `floor(in x 997 x Rout / (Rin x 1000 + in x 997))` | 1, 3, 4 EmptyPool, 5 |
| `pool() -> Pool` | none | `{ reserve_a, reserve_b, total_shares }` | |
| `shares(who) -> i128` | none | Shares held | |

Errors from the token contracts (for example insufficient balance, code 2) propagate out of `deposit`, `withdraw`
and `swap`. `S` is total shares, `Ra`/`Rb` the reserves. Storage: tokens and `Pool` in instance storage (so every call to the pool
touches one entry and pool calls conflict with each other under parallel execution, CAP-0063); `Shares(Address)` in
persistent storage. Instance and share entries are extended like the token's.
