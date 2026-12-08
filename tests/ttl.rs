//! TTL expiry detection: contracts that forget `extend_ttl` fail when the ledger
//! advances past an entry's live-until ledger, while contracts that extend TTL pass.

use havoc::prelude::*;
use havoc::FailureKind;
use soroban_sdk::testutils::Ledger as _;
use soroban_sdk::{contract, contractimpl, contracttype};

#[contracttype]
#[derive(Clone)]
enum Key {
    Counter,
}

#[contract]
struct UnextendedCounter;

#[contractimpl]
impl UnextendedCounter {
    pub fn write(env: Env, value: u32) {
        env.storage().persistent().set(&Key::Counter, &value);
    }
}

#[contract]
struct ExtendedCounter;

#[contractimpl]
impl ExtendedCounter {
    pub fn write(env: Env, value: u32) {
        env.storage().persistent().set(&Key::Counter, &value);
        env.storage()
            .persistent()
            .extend_ttl(&Key::Counter, 50_000, 50_000);
        env.storage().instance().extend_ttl(50_000, 50_000);
    }
}

struct UnextendedSystem {
    env: Env,
    client: UnextendedCounterClient<'static>,
}

impl Harness for UnextendedSystem {
    fn setup(env: &Env) -> Self {
        env.ledger().with_mut(|l| {
            l.min_persistent_entry_ttl = 100;
            l.max_entry_ttl = 100_000;
        });
        let id = env.register(UnextendedCounter, ());
        UnextendedSystem {
            env: env.clone(),
            client: UnextendedCounterClient::new(env, &id),
        }
    }

    fn actions() -> Vec<Action<Self>> {
        vec![
            action!("write", |s: Self, val: Amount<1, 100>| {
                s.client.try_write(&(val.0 as u32))
            }),
            havoc::advance_ledger(|s: &Self| &s.env),
        ]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        Vec::new()
    }
}

struct ExtendedSystem {
    env: Env,
    client: ExtendedCounterClient<'static>,
}

impl Harness for ExtendedSystem {
    fn setup(env: &Env) -> Self {
        env.ledger().with_mut(|l| {
            l.min_persistent_entry_ttl = 50_000;
            l.max_entry_ttl = 100_000;
        });
        let id = env.register(ExtendedCounter, ());
        let client = ExtendedCounterClient::new(env, &id);
        client.write(&0);
        ExtendedSystem {
            env: env.clone(),
            client,
        }
    }

    fn actions() -> Vec<Action<Self>> {
        vec![
            action!("write", |s: Self, val: Amount<1, 100>| {
                s.client.try_write(&(val.0 as u32))
            }),
            havoc::advance_ledger(|s: &Self| &s.env),
        ]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        Vec::new()
    }
}

#[test]
fn detects_expired_persistent_entry_without_extend_ttl() {
    let cfg = Config {
        runs: 50,
        depth: 16,
        seed: Some(9),
        check_ttl: true,
        ..Config::default()
    };
    let failure = havoc::check::<UnextendedSystem>(cfg).expect_err("entry should expire");
    assert!(
        matches!(failure.kind, FailureKind::ExpiredEntry { .. }),
        "{failure}"
    );
}

#[test]
fn extended_contract_passes_100_runs_with_check_ttl() {
    let cfg = Config {
        runs: 100,
        depth: 20,
        seed: Some(9),
        check_ttl: true,
        ..Config::default()
    };
    let stats = havoc::run::<ExtendedSystem>(cfg);
    assert_eq!(stats.runs, 100);
}
