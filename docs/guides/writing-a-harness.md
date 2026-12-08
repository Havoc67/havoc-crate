# Contract developers: writing a harness

## The system struct

Your struct is the state Havoc passes to every action and invariant. Keep in it:

- client handles (`MyClient<'static>`), built from the `Env` given to `setup`;
- the actor addresses, created with `Address::generate`;
- the `Env` itself if you use ledger actions or the SEP-41 pack;
- optional "ghost state" in a `Cell` to compare the present with the previous step (see the AMM harness in
  havoc-target, which stores the previous pool in `Cell<Pool>`).

`setup` runs once per run with a new `Env`, so it must be deterministic: no clock, no randomness of its own.

## Actions

```rust,ignore
action!("swap", |s: Self, who: Actor, a_to_b: bool, amt: Amount<1, 10_000>| {
    s.amm.try_swap(&s.users[who.index()], &a_to_b, &amt.0)
})
.expect_errors(&[AmmError::ZeroOutput as u32, AmmError::EmptyPool as u32])
```

- The first closure parameter is the system (`s: Self`); the rest are generated.
- Return the `try_*` result. Contract errors then become rejections, and anything else becomes a finding.
- `expect_errors(&[..])` turns every other error code into a finding. `expect_errors(&[])` means "this call must
  always succeed".
- Without `expect_errors`, every contract error is accepted.
- `tolerate_traps()` is for actions that are expected to panic (rarely right; prefer fixing the contract).
- Action names must be unique; Havoc panics on duplicates.

### Choosing amounts

Plain random amounts rarely match real balances, so most calls are rejected and the campaign explores little.
Derive amounts from state where it matters, as the AMM harness does for withdrawals:

```rust,ignore
action!("withdraw", |s: Self, who: Actor, percent: Amount<1, 100>| {
    let user = &s.users[who.index()];
    let shares = s.amm.shares(user) * percent.0 / 100;
    s.amm.try_withdraw(user, &shares)
})
```

## Invariants

- Prefer conservation laws: sums of balances, reserves against token balances, shares against total shares.
- Use `Invariant::with_message` to say what the values were; a bare `false` is hard to debug.
- Invariants may call contract view functions. Keep those free of side effects such as `extend_ttl`, or they will
  hide lifecycle bugs.
- Watch for `i128` overflow in your own arithmetic: bound the starting balances so products fit.

## Authorization

`env.mock_all_auths()` in `setup` approves every `require_auth`. It is the simplest choice and it means
authorization is **not** tested. To test it, do not mock all auths; call `env.mock_auths(&[..])` inside actions for
the signers you intend, and expect auth failures (they arrive as `Rejected(None)`).

## Time

`havoc::advance_ledger` moves the ledger sequence by 1 to 1,000 and the timestamp by 5 seconds per ledger.
`havoc::advance_time` moves only the timestamp, by 1 second to 30 days. Add either as an ordinary action.

## Checking `require_auth` enforcement

Attach `.signed_by(|s, args| vec![...])` to any action that should require authorization, then set `Config { check_auth: true, ..Config::default() }`.
Havoc probes each signed action with no mocked authorizations (`env.mock_auths(&[])`) first and verifies that an unsigned call cannot succeed, then verifies that the declared signers were authorized on a succeeding call. A contract that omits `require_auth()` is reported as `FailureKind::MissingAuth`.
