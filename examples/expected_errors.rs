//! Demonstrates the difference between expected contract errors (`expect_errors`),
//! unexpected contract errors (`FailureKind::UnexpectedError`), and host traps
//! (`tolerate_traps`) in Havoc.
//!
//! Run with: `cargo run --example expected_errors`

use havoc::prelude::*;
use havoc::{FailureKind, Outcome};

/// Toy contract error codes.
const ERR_INSUFFICIENT_BALANCE: u32 = 1;
const ERR_LIMIT_EXCEEDED: u32 = 2;

/// Minimal harness that returns contract errors and an optional trap.
struct CounterHarness {
    balance: i128,
}

impl Harness for CounterHarness {
    fn setup(_env: &Env) -> Self {
        CounterHarness { balance: 100 }
    }

    fn actions() -> Vec<Action<Self>> {
        vec![
            action!("withdraw", |s: Self, amt: Amount<1, 200>| {
                if amt.0 > 150 {
                    Outcome::Rejected(Some(ERR_LIMIT_EXCEEDED))
                } else if amt.0 > s.balance {
                    Outcome::Rejected(Some(ERR_INSUFFICIENT_BALANCE))
                } else {
                    s.balance -= amt.0;
                    Outcome::Ok
                }
            })
            .expect_errors(&[ERR_INSUFFICIENT_BALANCE, ERR_LIMIT_EXCEEDED]),
            action!("flaky_helper", |_s: Self, flag: bool| {
                if flag {
                    Outcome::Trap("simulated host panic".into())
                } else {
                    Outcome::Ok
                }
            })
            .tolerate_traps(),
        ]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        vec![invariant!("non_negative_balance", |s: Self| s.balance >= 0)]
    }
}

/// Same action, but `ERR_LIMIT_EXCEEDED` (code 2) is omitted from `expect_errors`,
/// turning it into an unexpected-error finding.
struct StrictHarness;

impl Harness for StrictHarness {
    fn setup(_env: &Env) -> Self {
        StrictHarness
    }

    fn actions() -> Vec<Action<Self>> {
        vec![action!("withdraw", |_s: Self, amt: Amount<1, 200>| {
            if amt.0 > 150 {
                Outcome::Rejected(Some(ERR_LIMIT_EXCEEDED))
            } else {
                Outcome::Rejected(Some(ERR_INSUFFICIENT_BALANCE))
            }
        })
        // Only ERR_INSUFFICIENT_BALANCE (1) is expected; ERR_LIMIT_EXCEEDED (2) fails.
        .expect_errors(&[ERR_INSUFFICIENT_BALANCE])]
    }

    fn invariants() -> Vec<Invariant<Self>> {
        Vec::new()
    }
}

fn main() {
    let cfg = Config {
        runs: 20,
        depth: 10,
        seed: Some(7),
        ..Config::default()
    };

    let stats = havoc::check::<CounterHarness>(cfg.clone())
        .expect("campaign with all expected error codes and tolerate_traps passes");
    println!(
        "PASS campaign (CounterHarness): {} runs, {} steps, {} expected rejections (codes {}, {})",
        stats.runs, stats.steps, stats.rejected, ERR_INSUFFICIENT_BALANCE, ERR_LIMIT_EXCEEDED
    );

    let failure = havoc::check::<StrictHarness>(cfg)
        .expect_err("campaign missing ERR_LIMIT_EXCEEDED in expect_errors fails");
    match &failure.kind {
        FailureKind::UnexpectedError { action, code } => {
            println!(
                "FAIL campaign (StrictHarness): action `{action}` returned unexpected error code {code:?} (ERR_LIMIT_EXCEEDED = {ERR_LIMIT_EXCEEDED})"
            );
        }
        other => panic!("expected FailureKind::UnexpectedError, got {other:?}"),
    }
    println!("{failure}");
}
