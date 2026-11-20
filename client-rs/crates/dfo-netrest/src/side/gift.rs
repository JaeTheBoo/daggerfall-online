//! `src/net/giftLaw.js`: what a gift gives, and which an account holds.

use serde_json::Value;

/// One gift: its Aurum and the Aura Armory pieces it gives (src/net/giftLaw.js `GIFTS` row).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gift {
    /// The gift's key.
    pub key: &'static str,
    /// The Aurum it gives.
    pub aurum: u32,
    /// The Aura Armory pieces it gives.
    pub armory: &'static [&'static str],
}

/// src/net/giftLaw.js `GIFTS`, in the JS's key order.
pub const GIFTS: [Gift; 5] = [
    Gift { key: "thanks", aurum: 500, armory: &["crystalspurs"] },
    Gift { key: "maintenance", aurum: 500, armory: &[] },
    Gift { key: "maintenanceplus", aurum: 1000, armory: &[] },
    Gift { key: "outage", aurum: 200, armory: &[] },
    Gift { key: "ddos", aurum: 500, armory: &[] },
];

/// src/net/giftLaw.js `giftOf`: a gift by its key, or None.
pub fn gift_of(key: Option<&Value>) -> Option<&'static Gift> {
    let k = key?.as_str()?;
    GIFTS.iter().find(|g| g.key == k)
}

/// src/net/giftLaw.js `giftsOf`: the gift keys a row's `gifts` holds (space-separated), known ones alone, each once, in order.
pub fn gifts_of(row: Option<&Value>) -> Vec<&'static str> {
    let raw = crate::peer::util::get(row, "gifts").and_then(Value::as_str).unwrap_or("");
    let mut out: Vec<&'static str> = Vec::new();
    for k in raw.split(' ') {
        // GIFT_RE /^[a-z]{3,24}$/: every known key passes it
        if let Some(g) = GIFTS.iter().find(|g| g.key == k) {
            if !out.contains(&g.key) {
                out.push(g.key);
            }
        }
    }
    out
}

/// src/net/giftLaw.js `giftPiecesOf`: the Aura Armory pieces a row's gifts give.
pub fn gift_pieces_of(row: Option<&Value>) -> Vec<&'static str> {
    gifts_of(row)
        .iter()
        .filter_map(|k| GIFTS.iter().find(|g| g.key == *k))
        .flat_map(|g| g.armory.iter().copied())
        .collect()
}
