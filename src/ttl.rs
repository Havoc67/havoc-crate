//! Non-restoring TTL expiry inspection against the host's ledger snapshot.

use crate::FailureKind;
use soroban_sdk::xdr::{ContractDataDurability, LedgerEntryData};
use soroban_sdk::Env;

/// Scans the host's storage snapshot without triggering Soroban's automatic
/// archival restoration (unlike `get_ttl`, which restores archived entries).
///
/// Returns `Some(FailureKind::ExpiredEntry { .. })` for the first persistent or
/// instance contract-data entry whose `live_until` ledger is below the current
/// ledger sequence.
pub(crate) fn find_expired_entry(env: &Env) -> Option<FailureKind> {
    let snapshot = env.to_snapshot();
    let current_ledger = snapshot.ledger.sequence_number;
    for (_key, (entry, live_until)) in &snapshot.ledger.ledger_entries {
        let Some(live_until) = *live_until else {
            continue;
        };
        if live_until >= current_ledger {
            continue;
        }
        if let LedgerEntryData::ContractData(cd) = &entry.data {
            if cd.durability == ContractDataDurability::Persistent {
                return Some(FailureKind::ExpiredEntry {
                    contract: format!("{:?}", cd.contract),
                    key: format!("{:?}", cd.key),
                    live_until,
                });
            }
        }
    }
    None
}
