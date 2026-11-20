//! The words a crafted thing is told with (`src/systems/madeWords.js`): the service's word for what it made, kept as
//! the thing's proof of kind 'made' until the home sees it, and a crafted piece's record held until the piece shows
//! in the lists.
//!
//! Minting the pieces, potions and materials an answer names (src/systems/smithItems.js, src/systems/alchemyItems.js, src/systems/professions/profItems.js) and the
//! proof store itself (src/systems/proofTold.js) are the host's; these are the words and the waiting records.

use serde_json::{json, Value};

/// The proved kind the service's goods are asked under.
pub const MADE_KIND: &str = "made";
/// How long a crafted piece's record waits for the piece to be seen.
pub const MADE_KEPT_MS: f64 = 10.0 * 60_000.0;
/// How many records wait at once.
pub const MADE_HELD_MAX: usize = 64;
/// `MADE_PER_ENTRY` (src/net/realm/madeGrant.js): the most words one proof carries.
pub const MADE_PER_ENTRY: usize = 4;
/// `PROOF_CHARS_MAX` (src/net/realm/proofBook.js): a proof's most characters, as JSON.
pub const PROOF_CHARS_MAX: usize = 2048;

/// `told(it, word)`'s words: those told of the thing before (its proof `was`, when of kind made), with `word` last,
/// each once, at most [`MADE_PER_ENTRY`], the oldest dropped while the proof is too long. Two brews of one potion
/// rise as one stack, so they share one proof.
pub fn made_words(was: Option<&Value>, word: &str) -> Vec<String> {
    let mg = was
        .filter(|w| w.get("k").and_then(Value::as_str) == Some(MADE_KIND))
        .and_then(|w| w.get("pf")?.get("mg")?.as_array());
    let mut words: Vec<String> = Vec::new();
    // JS `new Set([...mg, word])`: insertion order, each once; non-strings are kept as their JSON.
    for w in mg
        .into_iter()
        .flatten()
        .map(|v| v.as_str().map_or_else(|| v.to_string(), String::from))
        .chain([word.to_string()])
    {
        if !words.contains(&w) {
            words.push(w);
        }
    }
    let skip = words.len().saturating_sub(MADE_PER_ENTRY);
    let mut words = words.split_off(skip);
    while words.len() > 1 && proof_len(&words) > PROOF_CHARS_MAX {
        words.remove(0);
    }
    words
}

/// `JSON.stringify({ mg: words }).length`, in UTF-16 units.
fn proof_len(words: &[String]) -> usize {
    serde_json::to_string(&json!({ "mg": words })).map_or(usize::MAX, |s| s.encode_utf16().count())
}

/// The proof `madeGiven(it, data)` tells a harvest's trophy: the answer's word alone.
pub fn given_proof(data: &Value) -> Option<Value> {
    let mw = data.get("mw")?.as_str()?;
    Some(json!({ "mg": [mw] }))
}

/// The proof `madeTempered` tells a tempered piece (when the temper took): the word, then the piece's new record.
pub fn tempered_proof(data: &Value) -> Option<Value> {
    let mw = data.get("mw")?.as_str()?;
    let mut mg = vec![mw];
    if let Some(r) = data.get("record").and_then(Value::as_str) {
        mg.push(r);
    }
    Some(json!({ "mg": mg }))
}

/// The proof `madeReforged` tells a reforged piece (when a line came): the word and the line's index.
pub fn reforged_proof(data: &Value, index: f64) -> Option<Value> {
    let mw = data.get("mw")?.as_str()?;
    Some(json!({ "mg": [mw], "x": index }))
}

/// The goods an answer's word is told for by kind (`madeAnswered`'s last loop): its material, its gem and its extra
/// when the bag does not store it (`extra_stored`, src/net/bagLaw.js `extraStored`), each once.
pub fn answered_goods(data: &Value, extra_stored: bool) -> Vec<String> {
    let s = |k: &str| data.get(k).and_then(Value::as_str);
    let extra = if data.get("extra").is_some_and(crate::js::truthy) && !extra_stored { s("extra") } else { None };
    let mut out: Vec<String> = Vec::new();
    for m in [s("material"), s("gem"), extra].into_iter().flatten() {
        if !out.iter().any(|x| x == m) {
            out.push(m.into());
        }
    }
    out
}

/// The crafted pieces' records waiting for their pieces, by provenance, oldest first.
#[derive(Clone, Debug, Default)]
pub struct MadePieces {
    held: Vec<(String, String, f64)>,
}

impl MadePieces {
    /// Records older than [`MADE_KEPT_MS`] let go (as an answer is heard).
    pub fn lapse(&mut self, now: f64) {
        self.held.retain(|(_, _, at)| now - at < MADE_KEPT_MS || (now - at).is_nan());
    }

    /// A piece that does not stack waits for its record; a provenance held again keeps its place.
    pub fn hold(&mut self, provenance: &str, word: &str, now: f64) {
        match self.held.iter_mut().find(|(p, _, _)| p == provenance) {
            Some(e) => {
                e.1 = word.into();
                e.2 = now;
            }
            None => self.held.push((provenance.into(), word.into(), now)),
        }
    }

    /// At most [`MADE_HELD_MAX`] wait: the oldest go first.
    pub fn cap(&mut self) {
        let over = self.held.len().saturating_sub(MADE_HELD_MAX);
        self.held.drain(..over);
    }

    /// `madeSeen(it)`: the proof a piece first seen is told, its record let go.
    pub fn seen(&mut self, provenance: Option<&str>) -> Option<Value> {
        let p = provenance?;
        let i = self.held.iter().position(|(q, _, _)| q == p)?;
        let (_, word, _) = self.held.remove(i);
        Some(json!({ "mg": [word] }))
    }

    /// How many records wait.
    pub fn len(&self) -> usize {
        self.held.len()
    }

    /// Whether none wait.
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_wait_lapse_and_cap() {
        let mut m = MadePieces::default();
        for i in 0..70 {
            m.hold(&format!("p{i}"), "w", f64::from(i));
        }
        m.hold("p69", "again", 70.0);
        m.cap();
        assert_eq!(m.len(), MADE_HELD_MAX);
        assert_eq!(m.seen(Some("p0")), None);
        assert_eq!(m.seen(Some("p69")), Some(json!({ "mg": ["again"] })));
        assert_eq!(m.seen(Some("p69")), None);
        m.lapse(6.0 + MADE_KEPT_MS);
        assert_eq!(m.len(), 62);
        assert_eq!(
            answered_goods(&json!({"material": "iron", "gem": "iron", "extra": "silk"}), false),
            ["iron", "silk"]
        );
        assert_eq!(answered_goods(&json!({"material": "iron", "extra": "silk"}), true), ["iron"]);
        assert_eq!(tempered_proof(&json!({"mw": "a", "record": "r"})), Some(json!({ "mg": ["a", "r"] })));
        assert_eq!(reforged_proof(&json!({"mw": "a"}), 2.0), Some(json!({ "mg": ["a"], "x": 2.0 })));
        assert_eq!(given_proof(&json!({"mw": 3})), None);
    }
}
