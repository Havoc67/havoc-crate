# The example contracts and their numbers

The [havoc-target](https://github.com/Havoc67/havoc-target) repository tests two contracts. This page works
through the pool's arithmetic, because its invariants are where Havoc earns its keep.
Function details are in the [fixture contract reference](../reference/contracts.md).

## State of the pool

The pool keeps `reserve_a`, `reserve_b` and `total_shares` in one instance-storage value. Each user's shares are a
persistent entry.

```text
empty  --deposit-->  funded  --deposit / swap / partial withdraw-->  funded
funded --withdraw of every share-->  empty (reserves may keep rounding dust)
```

`swap` on an empty pool returns error 4 (`EmptyPool`).

## Worked example

Start: user 0 deposits 100,000 A and 100,000 B into an empty pool.

| Step | Calculation | Result |
| --- | --- | --- |
| First deposit | shares = isqrt(100,000 x 100,000) | 100,000 shares |
| Swap 1,000 A for B | in after fee = 1,000 x 997 = 997,000 | |
| | out = floor(997,000 x 100,000 / (100,000 x 1,000 + 997,000)) = floor(99,700,000,000 / 100,997,000) | 987 B |
| | new reserves | 101,000 A, 99,013 B |
| Value check | before: 100,000 x 100,000 / 100,000^2 = 1.0 | |
| | after: 101,000 x 99,013 / 100,000^2 = 1.00003 | rises: the fee stays in the pool |

Without the fee the swap would pay floor(100,000,000 / 101,000) = 990 B, and with the 0.3% fee the trader gets 3
less.

## The invariants

| Invariant | Formula | Catches |
| --- | --- | --- |
| Reserves match balances | `reserve_a == token_a.balance(pool)` and the same for B | Transfers that do not match the books |
| Shares sum to total | sum over users of `shares(u) == total_shares` | Minting or burning shares without bookkeeping |
| Share value never decreases | `Ra' x Rb' x S^2 >= Ra x Rb x S'^2` between consecutive checks | Rounding in the caller's favour, fee bugs |
| SEP-41 pack on token A, pool included as holder | sum of balances == `total_supply` | Tokens created or destroyed |

The value invariant compares `Ra x Rb / S^2` before and after a step without division, by cross-multiplying. With
each user starting at 10,000,000 of each token, every factor stays below about 7 x 10^7, so the products stay below
2.5 x 10^31, well inside `i128` (about 1.7 x 10^38).

## The planted bug

`planted_bug.rs` registers a copy of the pool whose `withdraw` rounds payouts up:
`(shares x reserve + S - 1) / S` instead of `shares x reserve / S`.

Example: after some swaps the pool holds 1,010 A and 993 B against 1,001 shares (value 1.000927). Withdrawing
1 share pays ceil(1,010 / 1,001) = 2 A instead of 1, and ceil(993 / 1,001) = 1 B instead of 0. The pool loses more
than one share's worth: 1,008 x 992 / 1,000^2 = 0.999936, so `Ra x Rb / S^2` falls and the value invariant fails. Havoc finds this with seed 1 and
shrinks the report to a short deposit-then-withdraw sequence; the test asserts at most four steps ending in
`withdraw`.
