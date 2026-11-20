//! The page's half of the watched words (`src/systems/livingWorld/watchedOrigin.js`): a caravan escort's pay claimed
//! as `escort` with its trip's id, and a caravan counter's pieces and purse told as `counter` with its trip's id, so
//! the home takes them on the page's word and logs each by its own name.
//!
//! CLIENT-DECIDES: the escort's pay and the counter's pieces are claimed on the page's word (watchedOrigin.js
//! `escortGold`, `counterTold`); the home logs them under their names.
//!
//! The proofs and the coin's claim are kept by proofTold.js and coinOrigin.js, which are not this group's: here is
//! what to tell them.

/// The longest claim key (net/realm/claimBook.js `CLAIM_KEY_MAX`).
pub const CLAIM_KEY_MAX: usize = 64;

/// `s.slice(0, n)` on UTF-16 units (a pair cut in two keeps its half as U+FFFD).
fn slice_units(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// A trip's key: its id cut to 128 units, or `None` for no id.
fn trip_key(id: Option<&str>) -> Option<String> {
    id.filter(|s| !s.is_empty()).map(|s| slice_units(s, 128))
}

/// What a source of gold is claimed by.
#[derive(Clone, Debug, PartialEq)]
pub enum ClaimSource {
    /// The old keyless contract, where no trip is known.
    Contract,
    /// A trip's: its kind (`escort` or `counter`), its claim key, and its proof's trip id.
    Trip { kind: &'static str, key: String, trip: String },
}

/// `escortGold(id)`: the source an escort's pay on trip `id` is claimed by.
pub fn escort_gold(id: Option<&str>) -> ClaimSource {
    match trip_key(id) {
        Some(t) => ClaimSource::Trip { kind: "escort", key: slice_units(&t, CLAIM_KEY_MAX), trip: t },
        None => ClaimSource::Contract,
    }
}

/// A piece off a counter: its group and stack count.
#[derive(Clone, Debug, PartialEq)]
pub struct CounterPiece {
    pub group: String,
    pub stack_count: Option<f64>,
}

/// What to tell for a counter's pieces: each piece's index with its count (`proofTold(it, 'counter', { t, n })`),
/// and the source the gold among them is claimed by (`coinMarked`).
#[derive(Clone, Debug, PartialEq)]
pub struct CounterTold {
    pub trip: String,
    pub proofs: Vec<(usize, f64)>,
    pub coin: ClaimSource,
}

/// `counterTold(items, id)`: the pieces off trip `id`'s counter told as the counter's, a stack by its count; `None`
/// with no trip (nothing is told).
pub fn counter_told(items: &[CounterPiece], id: Option<&str>) -> Option<CounterTold> {
    let t = trip_key(id)?;
    let proofs = items
        .iter()
        .enumerate()
        .filter(|(_, it)| it.group != "Currency")
        .map(|(i, it)| {
            let n = it.stack_count.filter(|c| c.fract() == 0.0 && *c > 1.0).unwrap_or(1.0);
            (i, n)
        })
        .collect();
    let coin = ClaimSource::Trip { kind: "counter", key: slice_units(&t, CLAIM_KEY_MAX), trip: t.clone() };
    Some(CounterTold { trip: t, proofs, coin })
}
