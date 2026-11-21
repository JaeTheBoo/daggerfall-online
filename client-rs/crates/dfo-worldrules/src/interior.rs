//! src/world/interior/interiorShared.js and src/world/interior/interiorRoomLoot.js: a building's room key, its containers' keys, which pieces
//! of the room's word land in the reader's view, and the cupboard law's own small decisions (who judges, whose word is
//! the room's state, how a long verdict list is cut into words).
//!
//! Left out: the wiring bag, the composition and landing of the room's memory, and the cupboard state machine
//! (`createInteriorRoomLoot`). They are the host's network glue over src/systems/roomLoot.js, src/systems/loot/claimLedger.js,
//! src/systems/peerWord.js and src/systems/stolenGoods.js, which this crate does not port.
//!
//! CLIENT-DECIDES: src/world/interior/interiorRoomLoot.js:120 `isSeat` and :296 `judge`: the room's seat (a client)
//! judges every cupboard take and put. Server: judge claims itself, or the relay checks verdicts.

/// The layout mods whose towns get rooms of their own, by bit (a building key is under 2^19).
pub const LAYOUT_ROOM_MODS: [&str; 2] = ["beautiful-villages", "beautiful-cities"];

/// The most items a container's word may carry (src/systems/loot/loot.js LOOT_LIST_MAX).
pub const LOOT_LIST_MAX: usize = 64;

/// A building's room key in its town's layout: the building key, with the layout mods serving the town in the high
/// bits. Daggerfall's own town is the bare key. `layout` is the mods' list, "a@1+b@2".
pub fn layout_room_key(building_key: f64, layout: Option<&str>) -> f64 {
    let mut tag = 0u32;
    if let Some(l) = layout {
        for (i, m) in LAYOUT_ROOM_MODS.iter().enumerate() {
            if l.split('+').any(|p| p.split('@').next() == Some(*m)) {
                tag |= 1 << i;
            }
        }
    }
    building_key + f64::from(tag) * 16_777_216.0
}

/// The room's own key for a building, "interior:m<map>.<room key>" (the map id unsigned), or none for a map id or
/// building key of 0 or not a number.
pub fn interior_location_key(map_id: f64, building_key: f64, layout: Option<&str>) -> Option<String> {
    let id = if map_id.is_finite() { crate::js::to_u32(map_id) } else { 0 };
    let key = if building_key.is_finite() { crate::js::to_u32(building_key) } else { 0 };
    if id == 0 || key == 0 {
        return None;
    }
    Some(format!("interior:m{id}.{}", layout_room_key(f64::from(key), layout) as u64))
}

/// A container key as the building shares it, "shelf:<i>" or "container:<i>" with `i` 0 to 99999 and no leading zero.
pub fn interior_loot_key_of(key: &str) -> Option<String> {
    let (kind, n) = key.split_once(':')?;
    if kind != "shelf" && kind != "container" {
        return None;
    }
    let digits = !n.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit());
    if !digits || (n.len() > 1 && n.starts_with('0')) {
        return None;
    }
    Some(key.to_string())
}

/// The ledger keys the reader already carries, and the rule that keys a piece.
pub struct Carried<'a, T> {
    pub keys: Vec<String>,
    /// The pieces stowed (a ship's hold), skipped only on a shop's shelf.
    pub stowed: Vec<String>,
    /// A piece's ledger key; none or empty for a piece the ledger does not follow.
    pub key_of: &'a dyn Fn(&T) -> Option<String>,
}

/// `items` without a piece the reader already carries (or, on a shelf, has stowed), and without a second copy of one
/// already kept. No `carried`: the items as they came.
pub fn without_carried<T: Clone>(items: &[T], carried: Option<&Carried<T>>, stowed: bool) -> Vec<T> {
    let Some(c) = carried else { return items.to_vec() };
    let mut keys: Vec<String> = c.keys.clone();
    if stowed {
        keys.extend(c.stowed.iter().cloned());
    }
    items
        .iter()
        .filter(|it| match (c.key_of)(it) {
            Some(k) if !k.is_empty() => {
                if keys.contains(&k) {
                    false
                } else {
                    keys.push(k);
                    true
                }
            }
            _ => true,
        })
        .cloned()
        .collect()
}

/// Whether a container's list may ride the room's word: no more than [`LOOT_LIST_MAX`] items; a longer one stays the
/// player's own.
pub fn loot_list_fits(len: usize) -> bool {
    len <= LOOT_LIST_MAX
}

/// The day a container's record carries: its stocked day where that is a number, else 0.
pub fn record_day(stocked_date: Option<f64>) -> f64 {
    stocked_date.filter(|d| d.is_finite()).unwrap_or(0.0)
}

/// Whether a shelf's record off the wire lands: its day a number, not negative, and no later than tomorrow (`today`
/// the world's day, none where unknown). A record that fails is refused whole.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // a NaN today lets the day land, as in the JS
pub fn record_day_lands(day: Option<f64>, today: Option<f64>) -> bool {
    match day {
        Some(d) if d.is_finite() && d >= 0.0 => today.is_none_or(|t| !(d > t + 1.0)),
        _ => false,
    }
}

/// The container's stocked day after a record lands: the later of its own (0 where none) and the record's, floored.
/// The day only moves forward.
pub fn landed_stocked_date(own: Option<f64>, day: f64) -> f64 {
    dfo_motor::jsmath::max(record_day(own), dfo_motor::jsmath::floor(day))
}

/// How often a minter says its birth again while no seat answers (once every [`ROOM_PUT_RESAY_MS`]).
pub const BIRTH_SAYS_MAX: f64 = 40.0;
/// How long a put (and a birth) waits before it is said again (src/systems/roomLoot.js).
pub const ROOM_PUT_RESAY_MS: f64 = 1500.0;
/// The most claims in one word (src/systems/roomLoot.js).
pub const ROOM_CLAIMS_MAX: usize = 32;
/// The most verdicts in one word (src/systems/roomLoot.js).
pub const ROOM_ANSWERS_KEPT: usize = 32;

/// How long an honest earlier birth can still reach the seat after its mint: its minter says it again every 1.5 s, 40
/// times. A lost tie-break gives back what the seat took from the losing roll only inside this.
pub fn birth_cross_ms() -> f64 {
    BIRTH_SAYS_MAX * ROOM_PUT_RESAY_MS
}

/// Whether this client judges the cupboards: it holds the relay's seat, or no other holds it that it knows of.
pub fn is_seat(seat: Option<&str>, self_id: Option<&str>) -> bool {
    match seat {
        None => true,
        Some(s) => self_id == Some(s),
    }
}

/// Whether a word is the room's state: the memory's (no sender) or the seat's.
pub fn host_word(from: Option<&str>, seat: Option<&str>) -> bool {
    match from {
        None => true,
        Some(f) => seat == Some(f),
    }
}

/// How many words the seat's state goes out in: one, or one per [`ROOM_ANSWERS_KEPT`] verdicts so none is pushed out.
pub fn state_word_count(verdicts: usize) -> usize {
    verdicts.div_ceil(ROOM_ANSWERS_KEPT).max(1)
}

/// How many words a claimer's claims and puts go out in: one per [`ROOM_CLAIMS_MAX`] of the longer list, none for none.
pub fn claim_word_count(claims: usize, puts: usize) -> usize {
    claims.max(puts).div_ceil(ROOM_CLAIMS_MAX)
}
