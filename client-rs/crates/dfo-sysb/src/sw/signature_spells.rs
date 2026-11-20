//! The signature spells' records: src/systems/signatureSpells.js (`signatureSpell`, `signatureOffers`).
//!
//! Each arcane path's signature spell is the spell maker's own record (src/systems/spell/spellMaker.js buildCustomSpell over the path's
//! slots) with the path it belongs to. The records are fixed, so they are kept as data written from the JS by
//! conformance/sysb/sw_sig.mjs (data/signature-spells.json); each call hands out a fresh copy.

use std::sync::OnceLock;

use dfo_magic::power::Path;
use serde_json::Value;

/// The records, in PATHS order: (path id, record).
fn records() -> &'static [(String, Value)] {
    static R: OnceLock<Vec<(String, Value)>> = OnceLock::new();
    R.get_or_init(|| serde_json::from_str(include_str!("../../data/signature-spells.json")).unwrap_or_default())
}

/// `signatureSpell`: the signature spell's record for path `id`, or None for no such path.
pub fn signature_spell(id: &str) -> Option<Value> {
    records().iter().find(|(p, _)| p == id).map(|(_, r)| r.clone())
}

/// `signatureOffers`: the Buy Spells shelf's offer, the held path's signature spell, or nothing. `held` is
/// `dfo_magic::power::path_held` for the buyer.
pub fn signature_offers(held: Option<&Path>) -> Vec<Value> {
    held.and_then(|p| signature_spell(&p.0)).into_iter().collect()
}
