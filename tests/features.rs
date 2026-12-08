//! Budget limits, built-in ledger actions and the SEP-41 pack against the real Stellar
//! Asset Contract.

use havoc::prelude::*;
use havoc::sep41::{self, TokenView};
use havoc::FailureKind;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::token::{StellarAssetClient, TokenClient};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// Real Stellar Asset Contract (`soroban-env-host` `ContractError`) codes:
/// - `9`: `AllowanceError` (insufficient or expired allowance)
/// - `10`: `BalanceError` (insufficient balance)
/// - `13`: `AllowanceLiveUntilLedgerError` (`expiration_ledger < current_ledger` when `amount > 0`)
const SAC_ALLOWANCE_ERROR: u32 = 9;
const SAC_BALANCE_ERROR: u32 = 10;
const SAC_ALLOWANCE_LIVE_UNTIL_ERROR: u32 = 13;

static EXPIRED_ALLOWANCE_REJECTIONS: AtomicU64 = AtomicU64::new(0);

/// A Stellar Asset Contract with the supply tracked by the harness (SEP-41 has no
/// `total_supply`).
struct Sac {
    env: Env,
    token: Address,
    users: Vec<Address>,
    supply: Cell<i128>,
    /// Tracks `(from_idx, spender_idx) -> (approved_amount, expiration_ledger)` so the test
    /// can verify that at least one rejection came from a previously granted allowance that
    /// expired after `advance_ledger`.
    allowances: RefCell<HashMap<(usize, usize), (i128, u32)>>,
}

fn view(s: &Sac) -> TokenView {
    TokenView {
        env: s.env.clone(),
        token: s.token.clone(),
        holders: s.users.clone(),
        total_supply: Some(s.supply.get()),
        closed_world: true,
    }
}

impl Sac {
    fn record_if_expired_allowance(&self, from: usize, spender: usize, amt: i128) {
        let current_ledger = self.env.ledger().sequence();
        if let Some(&(granted, exp_ledger)) = self.allowances.borrow().get(&(from, spender)) {
            if granted >= amt && current_ledger > exp_ledger {
                EXPIRED_ALLOWANCE_REJECTIONS.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    fn consume_allowance(&self, from: usize, spender: usize, amt: i128) {
        if let Some((granted, _)) = self.allowances.borrow_mut().get_mut(&(from, spender)) {
            *granted = (*granted - amt).max(0);
        }
    }
}

impl Harness for Sac {
    fn setup(env: &Env) -> Self {
        env.mock_all_auths();
        let admin = Address::generate(env);
        let token = env.register_stellar_asset_contract_v2(admin).address();
        Sac {
            env: env.clone(),
            token,
            users: (0..Self::ACTORS).map(|_| Address::generate(env)).collect(),
            supply: Cell::new(0),
            allowances: RefCell::new(HashMap::new()),
        }
    }

    fn actions() -> Vec<Action<Self>> {
        vec![
            action!("mint", |s: Self, to: Actor, amt: Amount<1, 1_000>| {
                let result = StellarAssetClient::new(&s.env, &s.token)
                    .try_mint(&s.users[to.index()], &amt.0);
                if matches!(result, Ok(Ok(()))) {
                    s.supply.set(s.supply.get() + amt.0);
                }
                result
            }),
            action!("burn", |s: Self, from: Actor, amt: Amount<1, 1_000>| {
                let result =
                    TokenClient::new(&s.env, &s.token).try_burn(&s.users[from.index()], &amt.0);
                if matches!(result, Ok(Ok(()))) {
                    s.supply.set(s.supply.get() - amt.0);
                }
                result
            })
            .expect_errors(&[SAC_BALANCE_ERROR]),
            action!(
                "approve",
                |s: Self,
                 from: Actor,
                 spender: Actor,
                 amt: Amount<0, 1_000>,
                 ttl_offset: Amount<0, 1_000>| {
                    let expiration_ledger = s
                        .env
                        .ledger()
                        .sequence()
                        .saturating_add(ttl_offset.0 as u32);
                    let result = TokenClient::new(&s.env, &s.token).try_approve(
                        &s.users[from.index()],
                        &s.users[spender.index()],
                        &amt.0,
                        &expiration_ledger,
                    );
                    if matches!(result, Ok(Ok(()))) {
                        s.allowances
                            .borrow_mut()
                            .insert((from.index(), spender.index()), (amt.0, expiration_ledger));
                    }
                    result
                }
            )
            .expect_errors(&[SAC_ALLOWANCE_LIVE_UNTIL_ERROR]),
            action!(
                "transfer_from",
                |s: Self, spender: Actor, from: Actor, to: Actor, amt: Amount<1, 1_000>| {
                    let result = TokenClient::new(&s.env, &s.token).try_transfer_from(
                        &s.users[spender.index()],
                        &s.users[from.index()],
                        &s.users[to.index()],
                        &amt.0,
                    );
                    if matches!(result, Ok(Ok(()))) {
                        s.consume_allowance(from.index(), spender.index(), amt.0);
                    } else if result.is_err() {
                        s.record_if_expired_allowance(from.index(), spender.index(), amt.0);
                    }
                    result
                }
            )
            .expect_errors(&[SAC_ALLOWANCE_ERROR, SAC_BALANCE_ERROR]),
            action!(
                "burn_from",
                |s: Self, spender: Actor, from: Actor, amt: Amount<1, 1_000>| {
                    let result = TokenClient::new(&s.env, &s.token).try_burn_from(
                        &s.users[spender.index()],
                        &s.users[from.index()],
                        &amt.0,
                    );
                    if matches!(result, Ok(Ok(()))) {
                        s.supply.set(s.supply.get() - amt.0);
                        s.consume_allowance(from.index(), spender.index(), amt.0);
                    } else if result.is_err() {
                        s.record_if_expired_allowance(from.index(), spender.index(), amt.0);
                    }
                    result
                }
            )
            .expect_errors(&[SAC_ALLOWANCE_ERROR, SAC_BALANCE_ERROR]),
            havoc::advance_ledger(|s: &Self| &s.env),
            havoc::advance_time(|s: &Self| &s.env),
        ]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        sep41::invariants(view)
    }
}

fn config() -> Config {
    Config {
        runs: 100,
        depth: 20,
        seed: Some(3),
        ..Config::default()
    }
}

#[test]
fn stellar_asset_contract_satisfies_the_sep41_pack() {
    EXPIRED_ALLOWANCE_REJECTIONS.store(0, Ordering::Relaxed);
    let stats = havoc::run::<Sac>(config());
    assert!(stats.rejected > 0, "burning more than held is rejected");
    assert!(
        EXPIRED_ALLOWANCE_REJECTIONS.load(Ordering::Relaxed) > 0,
        "campaign with seed 3 must observe at least one expired-allowance rejection"
    );
}

#[test]
fn reports_a_local_budget_limit() {
    let limited = Config {
        max_cpu_instructions: Some(1),
        ..config()
    };
    let failure = havoc::check::<Sac>(limited).expect_err("the cost exceeds the test budget");
    assert!(matches!(failure.kind, FailureKind::Budget { .. }));
    assert!(failure.step_index.is_some());
}
