//! `src/systems/online/strandedCopy.js`: a save set aside on this device (`src/systems/realmSaves.js`' stranded copy) and its keys.
//! The copy to offline itself needs `src/systems/realmSaves.js`, `src/systems/offlineCopy.js` and `src/systems/characterId.js`, which this crate does not
//! port; the slot it writes is `save::slots::save_slot`.

use crate::save::slots::Storage;

/// `src/systems/realmSaves.js REALM_STRANDED_PREFIX`.
pub const REALM_STRANDED_PREFIX: &str = "dagger.realm.stranded.";

/// The set-aside copy's text key.
pub fn stranded_text_key(id: &str) -> String {
    format!("{REALM_STRANDED_PREFIX}{id}")
}
/// The set-aside copy's record key, beside its text.
pub fn stranded_record_key(id: &str) -> String {
    format!("{REALM_STRANDED_PREFIX}{id}.at")
}

/// `hasStranded`: whether this device holds a save set aside for realm character `id`.
pub fn has_stranded(storage: &dyn Storage, id: &str) -> bool {
    storage.get_item(&stranded_record_key(id)).is_some()
}
