//! Real-authorization checks: contracts that forget `require_auth()` are flagged as
//! `FailureKind::MissingAuth`, while properly authorized contracts pass.

use havoc::prelude::*;
use havoc::{FailureKind, Param};
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, panic_with_error};

#[contracttype]
#[derive(Clone)]
enum Key {
    Balance(Address),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
enum AuthVaultError {
    Insufficient = 1,
}

fn bal(env: &Env, who: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&Key::Balance(who.clone()))
        .unwrap_or(0)
}

fn set_bal(env: &Env, who: &Address, v: i128) {
    env.storage()
        .persistent()
        .set(&Key::Balance(who.clone()), &v);
}

#[contract]
struct BuggyVault;

#[contractimpl]
impl BuggyVault {
    pub fn deposit(env: Env, who: Address, amount: i128) {
        who.require_auth();
        set_bal(&env, &who, bal(&env, &who) + amount);
    }

    /// Bug: forgets `from.require_auth()`.
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        let fb = bal(&env, &from);
        if fb < amount {
            panic_with_error!(&env, AuthVaultError::Insufficient);
        }
        set_bal(&env, &from, fb - amount);
        set_bal(&env, &to, bal(&env, &to) + amount);
    }
}

#[contract]
struct SafeVault;

#[contractimpl]
impl SafeVault {
    pub fn deposit(env: Env, who: Address, amount: i128) {
        who.require_auth();
        set_bal(&env, &who, bal(&env, &who) + amount);
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let fb = bal(&env, &from);
        if fb < amount {
            panic_with_error!(&env, AuthVaultError::Insufficient);
        }
        set_bal(&env, &from, fb - amount);
        set_bal(&env, &to, bal(&env, &to) + amount);
    }
}

struct BuggySystem {
    vault: BuggyVaultClient<'static>,
    users: Vec<Address>,
}

impl Harness for BuggySystem {
    fn setup(env: &Env) -> Self {
        env.mock_all_auths();
        let id = env.register(BuggyVault, ());
        BuggySystem {
            vault: BuggyVaultClient::new(env, &id),
            users: (0..Self::ACTORS).map(|_| Address::generate(env)).collect(),
        }
    }

    fn actions() -> Vec<Action<Self>> {
        vec![
            action!("deposit", |s: Self, who: Actor, amt: Amount<1, 500>| {
                s.vault.try_deposit(&s.users[who.index()], &amt.0)
            })
            .signed_by(|s, args| vec![s.users[Actor::from_arg(&args[0]).index()].clone()]),
            action!(
                "transfer",
                |s: Self, from: Actor, to: Actor, amt: Amount<1, 500>| {
                    s.vault
                        .try_transfer(&s.users[from.index()], &s.users[to.index()], &amt.0)
                }
            )
            .signed_by(|s, args| vec![s.users[Actor::from_arg(&args[0]).index()].clone()])
            .expect_errors(&[AuthVaultError::Insufficient as u32]),
        ]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        Vec::new()
    }
}

struct SafeSystem {
    vault: SafeVaultClient<'static>,
    users: Vec<Address>,
}

impl Harness for SafeSystem {
    fn setup(env: &Env) -> Self {
        env.mock_all_auths();
        let id = env.register(SafeVault, ());
        SafeSystem {
            vault: SafeVaultClient::new(env, &id),
            users: (0..Self::ACTORS).map(|_| Address::generate(env)).collect(),
        }
    }

    fn actions() -> Vec<Action<Self>> {
        vec![
            action!("deposit", |s: Self, who: Actor, amt: Amount<1, 500>| {
                s.vault.try_deposit(&s.users[who.index()], &amt.0)
            })
            .signed_by(|s, args| vec![s.users[Actor::from_arg(&args[0]).index()].clone()]),
            action!(
                "transfer",
                |s: Self, from: Actor, to: Actor, amt: Amount<1, 500>| {
                    s.vault
                        .try_transfer(&s.users[from.index()], &s.users[to.index()], &amt.0)
                }
            )
            .signed_by(|s, args| vec![s.users[Actor::from_arg(&args[0]).index()].clone()])
            .expect_errors(&[AuthVaultError::Insufficient as u32]),
        ]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        Vec::new()
    }
}

#[test]
fn detects_missing_require_auth_in_transfer() {
    let cfg = Config {
        runs: 100,
        depth: 16,
        seed: Some(7),
        check_auth: true,
        ..Config::default()
    };
    let failure = havoc::check::<BuggySystem>(cfg).expect_err("missing require_auth");
    assert_eq!(
        failure.kind,
        FailureKind::MissingAuth {
            action: "transfer".into()
        },
        "{failure}"
    );
}

#[test]
fn properly_authorized_contract_passes_100_runs() {
    let cfg = Config {
        runs: 100,
        depth: 16,
        seed: Some(7),
        check_auth: true,
        ..Config::default()
    };
    let stats = havoc::run::<SafeSystem>(cfg);
    assert_eq!(stats.runs, 100);
}
