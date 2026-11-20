//! A copy of an online character stays offline (src/systems/realmCopyMark.js): Copy to offline marks the save, and
//! the Online door offers no Bring online on such a copy.

use serde_json::Value;
use std::collections::BTreeSet;

/// The save name Copy to offline gives the slot it writes.
pub const REALM_COPY_SAVE_NAME: &str = "Copied from the realm";

/// `markRealmCopy(snap)`: the save marked as an offline copy, in place.
pub fn mark_realm_copy(snap: &mut serde_json::Map<String, Value>) {
    snap.insert("realmCopy".into(), Value::Bool(true));
}

/// One slot's card, as `realmCopyIds` reads it.
#[derive(Clone, Debug, Default)]
pub struct SlotCard {
    pub character_id: Option<String>,
    pub save_name: String,
    pub realm_copy: bool,
}

/// `realmCopyIds(saves)`: the ids of the offline characters that are copies of realm characters.
pub fn realm_copy_ids(saves: &[SlotCard]) -> BTreeSet<String> {
    saves
        .iter()
        .filter(|s| s.realm_copy || s.save_name == REALM_COPY_SAVE_NAME)
        .filter_map(|s| s.character_id.clone().filter(|id| !id.is_empty()))
        .collect()
}
