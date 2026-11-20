//! A dungeon's and a graveyard's searchable objects: `src/systems/searchables.js` - the reach (searchBodyDistance,
//! searchReachFor), the kinds (searchableKind, isTombstoneModel, searchName), the roll (rollSearchOutcome,
//! pickSearchUndead, pickRosterFoe, rollSearchElite, rollSearchLoot), the locks (searchLockValue), the ledger of
//! cooldowns and picked locks with its save (searchKey .. restoreSearchLedger) and the message's rows (searchMessage).
//!
//! The party lens (searchKinOf, searchWhoOf, searchToldBy, searchSelfAcct) is dfo-scenerules
//! `scenes::top::search_room`'s `SearchHost`. The goods' minters (searchMinters, mintSearchFind's rarity ladder) are
//! the loot crate's item generators: the host hands them in as `mint`, and the gold stack as `gold`. The save's
//! registration and the clock setter are wiring. On a realm page the server's word (`served`) is acted out and nothing
//! is rolled; offline the page still rolls its own outcome, foe and find (CLIENT-DECIDES).

use dfo_motor::jsmath;
use serde_json::{json, Value};

/// src/player/activate.js `DOOR_ACTIVATION_DISTANCE` (128 classic units) and `RAY_DISTANCE` (3072), in metres.
const DOOR_ACTIVATION_DISTANCE: f64 = 128.0 * 0.025;
const RAY_DISTANCE: f64 = 3072.0 * 0.025;
/// `SEARCH_REACH`: half a door's reach, from the body.
pub const SEARCH_REACH: f64 = DOOR_ACTIVATION_DISTANCE / 2.0;
/// `SEARCH_COOLDOWN_MINUTES`: five game hours between two searches of one object.
pub const SEARCH_COOLDOWN_MINUTES: f64 = 5.0 * 60.0;

/// An axis-aligned box: `{ min, max }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// The low corner.
    pub min: [f64; 3],
    /// The high corner.
    pub max: [f64; 3],
}

/// `searchBodyDistance(aabb, feet, top)`: metres from the upright segment the player stands as (the feet to `top`)
/// to the nearest point of the box.
pub fn search_body_distance(aabb: &Aabb, feet: [f64; 3], top: f64) -> f64 {
    let gap = |v: f64, lo: f64, hi: f64| {
        if v < lo {
            lo - v
        } else if v > hi {
            v - hi
        } else {
            0.0
        }
    };
    let dx = gap(feet[0], aabb.min[0], aabb.max[0]);
    let dz = gap(feet[2], aabb.min[2], aabb.max[2]);
    let lo = jsmath::min(feet[1], top);
    let hi = jsmath::max(feet[1], top);
    let dy = if hi < aabb.min[1] {
        aabb.min[1] - hi
    } else if lo > aabb.max[1] {
        lo - aabb.max[1]
    } else {
        0.0
    };
    jsmath::hypot3(dx, dy, dz)
}

/// `searchReachFor(aabb, feet, top)`: the hit distance a searchable answers - the ray's own when the body is within
/// SEARCH_REACH of the box, else SEARCH_REACH. No box or no finite feet: SEARCH_REACH; a non-finite `top` is the feet.
pub fn search_reach_for(aabb: Option<&Aabb>, feet: Option<[f64; 3]>, top: Option<f64>) -> f64 {
    let (Some(aabb), Some(feet)) = (aabb, feet.filter(|f| f.iter().all(|v| v.is_finite()))) else {
        return SEARCH_REACH;
    };
    let top = top.filter(|t| t.is_finite()).unwrap_or(feet[1]);
    if search_body_distance(aabb, feet, top) <= SEARCH_REACH {
        RAY_DISTANCE
    } else {
        SEARCH_REACH
    }
}

/// A searchable's kind (`SEARCH_KINDS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Coffin,
    Sarcophagus,
    Shelf,
    Tombstone,
    Chest,
    Crate,
}

impl SearchKind {
    /// Every kind, in SEARCH_KINDS order.
    pub const ALL: [SearchKind; 6] = [
        SearchKind::Coffin,
        SearchKind::Sarcophagus,
        SearchKind::Shelf,
        SearchKind::Tombstone,
        SearchKind::Chest,
        SearchKind::Crate,
    ];

    /// The kind's key ('coffin', ...).
    pub fn key(self) -> &'static str {
        match self {
            SearchKind::Coffin => "coffin",
            SearchKind::Sarcophagus => "sarcophagus",
            SearchKind::Shelf => "shelf",
            SearchKind::Tombstone => "tombstone",
            SearchKind::Chest => "chest",
            SearchKind::Crate => "crate",
        }
    }

    /// The kind by its key, or None.
    pub fn of(key: &str) -> Option<SearchKind> {
        SearchKind::ALL.into_iter().find(|k| k.key() == key)
    }

    /// Its plaque name.
    pub fn name(self) -> &'static str {
        match self {
            SearchKind::Coffin => "Coffin",
            SearchKind::Sarcophagus => "Sarcophagus",
            SearchKind::Shelf => "Shelf",
            SearchKind::Tombstone => "Grave",
            SearchKind::Chest => "Chest",
            SearchKind::Crate => "Crate",
        }
    }

    /// Whether its foe is the grave's (undead), not the place's roster.
    pub fn grave(self) -> bool {
        !self.lockable()
    }

    /// Whether it may be locked (a chest, a crate).
    pub fn lockable(self) -> bool {
        matches!(self, SearchKind::Chest | SearchKind::Crate)
    }

    /// `SEARCH_GOODS[kind]`: the goods its find is drawn from, the minters' names.
    pub fn goods(self) -> &'static [&'static str] {
        match self {
            SearchKind::Coffin => &["jewellery", "religious", "gem", "weapon"],
            SearchKind::Sarcophagus => &["jewellery", "religious", "gem", "armor", "weapon"],
            SearchKind::Tombstone => &["jewellery", "religious", "gem"],
            SearchKind::Shelf => &["book", "potion", "potion", "gem"],
            SearchKind::Chest => &["weapon", "armor", "clothing", "gem", "potion", "jewellery"],
            SearchKind::Crate => &["clothing", "potion", "weapon", "armor"],
        }
    }
}

const COFFINS: [f64; 4] = [41315.0, 41316.0, 41317.0, 41318.0];
const SARCOPHAGI: [f64; 9] = [41319.0, 41320.0, 41321.0, 41322.0, 41323.0, 41324.0, 41325.0, 41326.0, 41327.0];
const EXTRA_SHELVES: [f64; 7] = [41010.0, 41025.0, 41027.0, 41043.0, 41045.0, 41807.0, 41809.0];
const CHESTS: [f64; 6] = [41811.0, 41812.0, 41816.0, 41817.0, 41826.0, 41829.0];
const CRATES: [f64; 12] =
    [41815.0, 41818.0, 41822.0, 41824.0, 41825.0, 41827.0, 41828.0, 41830.0, 41831.0, 41832.0, 41833.0, 41834.0];
const TOMBSTONE_RANGES: [(f64, f64); 4] =
    [(43011.0, 43082.0), (43101.0, 43104.0), (43117.0, 43136.0), (43142.0, 43145.0)];

/// `isTombstoneModel(id)`: a headstone's model.
pub fn is_tombstone_model(id: f64) -> bool {
    TOMBSTONE_RANGES.iter().any(|&(a, b)| id >= a && id <= b)
}

/// `searchableKind(modelIdNum)` of a model id as `Number()` read it: what it is to a searcher, or None.
pub fn searchable_kind(id: f64) -> Option<SearchKind> {
    if !(id.is_finite() && id.fract() == 0.0) {
        return None;
    }
    if COFFINS.contains(&id) {
        Some(SearchKind::Coffin)
    } else if SARCOPHAGI.contains(&id) {
        Some(SearchKind::Sarcophagus)
    } else if CHESTS.contains(&id) {
        Some(SearchKind::Chest)
    } else if CRATES.contains(&id) {
        Some(SearchKind::Crate)
    } else if dfo_tail::decor::catalogue::is_shop_shelf_model(Some(&json!(id))) || EXTRA_SHELVES.contains(&id) {
        Some(SearchKind::Shelf)
    } else if is_tombstone_model(id) {
        Some(SearchKind::Tombstone)
    } else {
        None
    }
}

/// `searchName(kind, locked)`: the plaque's words ("Locked Chest"); an unknown kind is an "Object".
pub fn search_name(kind: Option<SearchKind>, locked: bool) -> String {
    format!("{}{}", if locked { "Locked " } else { "" }, kind.map_or("Object", SearchKind::name))
}

/// A search's outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchOutcome {
    Foe,
    Loot,
    Nothing,
}

impl SearchOutcome {
    /// Its key ('foe', 'loot', 'nothing').
    pub fn key(self) -> &'static str {
        match self {
            SearchOutcome::Foe => "foe",
            SearchOutcome::Loot => "loot",
            SearchOutcome::Nothing => "nothing",
        }
    }

    /// The outcome by its key, or None. The JS acts out whatever word the server serves; the host reads the word
    /// with this and treats any other as no word served.
    pub fn of(key: &str) -> Option<SearchOutcome> {
        match key {
            "foe" => Some(SearchOutcome::Foe),
            "loot" => Some(SearchOutcome::Loot),
            "nothing" => Some(SearchOutcome::Nothing),
            _ => None,
        }
    }
}

/// `rollSearchOutcome({ graveyard, rolls, served })`: the server's word when it gave one (none is rolled), else a
/// third each in a dungeon; a graveyard's headstone two in three nothing, the last third split evenly. The JS
/// returns the served word unchecked; here it is one of the three (see [`SearchOutcome::of`]).
pub fn roll_search_outcome(
    graveyard: bool,
    rolls: &mut dyn FnMut() -> f64,
    served: Option<SearchOutcome>,
) -> SearchOutcome {
    if let Some(o) = served {
        return o;
    }
    let r = rolls();
    if graveyard {
        if r < 2.0 / 3.0 {
            SearchOutcome::Nothing
        } else if r < 5.0 / 6.0 {
            SearchOutcome::Loot
        } else {
            SearchOutcome::Foe
        }
    } else if r < 1.0 / 3.0 {
        SearchOutcome::Foe
    } else if r < 2.0 / 3.0 {
        SearchOutcome::Loot
    } else {
        SearchOutcome::Nothing
    }
}

/// `SEARCH_UNDEAD`: the undead a grave gives up, (mobile type, level).
pub const SEARCH_UNDEAD: [(i64, f64); 9] =
    [(15, 9.0), (17, 10.0), (18, 11.0), (19, 11.0), (23, 15.0), (28, 19.0), (30, 20.0), (32, 20.0), (33, 21.0)];
/// `SEARCH_UNDEAD_LEVEL_SLACK`.
pub const SEARCH_UNDEAD_LEVEL_SLACK: f64 = 3.0;
/// `SEARCH_UNDEAD_FLOOR_LEVEL`.
pub const SEARCH_UNDEAD_FLOOR_LEVEL: f64 = 11.0;
/// src/characters/dungeonEnemies.js `WATER_SPECIES`: Slaughterfish, Dreugh, Lamia.
const WATER_SPECIES: [i64; 3] = [11, 41, 42];

fn pick_index(len: usize, r: f64) -> usize {
    (len - 1).min((r * len as f64).floor() as usize)
}

/// `pickSearchUndead(level, rolls)`: one undead for a player of `level`, evenly among those that may stand.
pub fn pick_search_undead(level: f64, rolls: &mut dyn FnMut() -> f64) -> i64 {
    let top = jsmath::max(SEARCH_UNDEAD_FLOOR_LEVEL, f64::from(dfo_js::to_int32(level)) + SEARCH_UNDEAD_LEVEL_SLACK);
    let pool: Vec<i64> = SEARCH_UNDEAD.iter().filter(|u| u.1 <= top).map(|u| u.0).collect();
    pool[pick_index(pool.len(), rolls())]
}

/// `pickRosterFoe(roster, level, rolls)`: one of the kinds this dungeon stands (whole, not negative, never a water
/// species, each once), else an undead. A roster entry is the number as the layout holds it.
pub fn pick_roster_foe(roster: &[Value], level: f64, rolls: &mut dyn FnMut() -> f64) -> i64 {
    let mut pool: Vec<i64> = Vec::new();
    for t in roster {
        let Some(x) = t.as_f64().filter(|x| x.is_finite() && x.fract() == 0.0 && *x >= 0.0) else {
            continue;
        };
        let x = x as i64;
        if !WATER_SPECIES.contains(&x) && !pool.contains(&x) {
            pool.push(x);
        }
    }
    if pool.is_empty() {
        return pick_search_undead(level, rolls);
    }
    pool[pick_index(pool.len(), rolls())]
}

/// `SEARCH_ELITE_CHANCE`.
pub const SEARCH_ELITE_CHANCE: f64 = 0.5;
/// `SEARCH_FOES_PER_PLAYER`.
pub const SEARCH_FOES_PER_PLAYER: f64 = 2.0;
/// `SEARCH_FOE_SPACING` and `SEARCH_DOOR_REACH_M`, metres.
pub const SEARCH_FOE_SPACING: f64 = 0.9;
pub const SEARCH_DOOR_REACH_M: f64 = 30.0;

/// `rollSearchElite(rolls)`: the die drawn first, then where elites stand (`elites_allowed`, src/systems/eliteFoes.js
/// elitesAllowed) and the searcher's Renown (`renown_open`, eliteRenownOpen), as the host answers them.
pub fn roll_search_elite(rolls: &mut dyn FnMut() -> f64, elites_allowed: bool, renown_open: bool) -> bool {
    rolls() < SEARCH_ELITE_CHANCE && elites_allowed && renown_open
}

/// `SEARCH_LOOT_MIN`, `SEARCH_LOOT_MAX`: the find's pieces.
pub const SEARCH_LOOT_MIN: f64 = 1.0;
pub const SEARCH_LOOT_MAX: f64 = 4.0;
/// `SEARCH_GOLD_PER_LEVEL`: the gold's range per player level.
pub const SEARCH_GOLD_PER_LEVEL: [f64; 2] = [6.0, 18.0];

/// The host's minter: `(good, level, rolls)` to a piece, or none when the good mints nothing.
pub type SearchMint<'a> = dyn FnMut(&str, f64, &mut dyn FnMut() -> f64) -> Option<Value> + 'a;

/// `rollSearchLoot(kind, level, mint, rolls)`: one to four pieces, the first gold (`gold(amount)` is src/systems/inventory.js
/// goldStack). Each other piece draws a good of the kind (a chest's for none) and asks `mint(good, level, rolls)`;
/// a good that mints nothing is drawn again, four tries.
pub fn roll_search_loot(
    kind: Option<SearchKind>,
    level: f64,
    mint: &mut SearchMint<'_>,
    gold: &dyn Fn(f64) -> Value,
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<Value> {
    let lv = jsmath::max(1.0, f64::from(dfo_js::to_int32(level)));
    let count = SEARCH_LOOT_MIN + (rolls() * (SEARCH_LOOT_MAX - SEARCH_LOOT_MIN + 1.0)).floor();
    let [lo, hi] = SEARCH_GOLD_PER_LEVEL;
    let mut items = vec![gold(jsmath::max(1.0, dfo_js::round(lv * (lo + rolls() * (hi - lo)))))];
    let goods = kind.unwrap_or(SearchKind::Chest).goods();
    let mut n = 1.0;
    while n < count {
        for _ in 0..4 {
            // a draw past the list's end (a die of 1) names no good and mints nothing
            let Some(good) = goods.get((rolls() * goods.len() as f64).floor() as usize) else { continue };
            if let Some(it) = mint(good, lv, rolls) {
                items.push(it);
                break;
            }
        }
        n += 1.0;
    }
    items
}

/// `SEARCH_LOCKED_SHARE`, `SEARCH_LOCK_MAX`.
pub const SEARCH_LOCKED_SHARE: f64 = 1.0 / 3.0;
pub const SEARCH_LOCK_MAX: f64 = 15.0;

/// `searchLockValue(kind, locationKey, objectKey)`: a chest's or crate's lock (1..15) for one in three, else 0 - the
/// same on every client, a hash of where it stands.
pub fn search_lock_value(kind: Option<SearchKind>, location_key: &str, object_key: &str) -> f64 {
    if !kind.is_some_and(SearchKind::lockable) {
        return 0.0;
    }
    let mut r = dfo_events::elite::foes::elite_rng(dfo_events::elite::foes::elite_hash(&[
        "search-lock",
        location_key,
        object_key,
    ]));
    if r() < SEARCH_LOCKED_SHARE {
        1.0 + (r() * SEARCH_LOCK_MAX).floor()
    } else {
        0.0
    }
}

/// `searchKey(locationKey, objectKey)`.
pub fn search_key(location_key: &str, object_key: &str) -> String {
    format!("{location_key}|{object_key}")
}

/// `SEARCH_WHO_MAX`: the longest name a search is told by.
pub const SEARCH_WHO_MAX: usize = 32;
/// `SEARCHED_TEXT`.
pub const SEARCHED_TEXT: &str = "You have already searched here.";
/// `SEARCH_LEDGER_MAX`: the save's rows at most.
pub const SEARCH_LEDGER_MAX: usize = 4000;
/// `SEARCH_SAVE_VENDOR`: the save's mod key.
pub const SEARCH_SAVE_VENDOR: &str = "Searchables";

/// `s.slice(0, n)` in UTF-16 units.
fn slice16(s: &str, n: usize) -> String {
    let u: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&u)
}

/// One object's row: when it was searched (-Infinity for never), whether its lock was picked, and who searched it (a
/// partymate's name; None for mine).
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    t: f64,
    u: bool,
    w: Option<String>,
}

/// The ledger of cooldowns and picked locks, in the order its rows were first set (a JS Map).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchLedger {
    rows: Vec<(String, Entry)>,
}

impl SearchLedger {
    fn get(&self, key: &str) -> Option<&Entry> {
        self.rows.iter().find(|(k, _)| k == key).map(|(_, e)| e)
    }

    fn set(&mut self, key: &str, e: Entry) {
        match self.rows.iter_mut().find(|(k, _)| k == key) {
            Some(row) => row.1 = e,
            None => self.rows.push((key.to_string(), e)),
        }
    }

    /// `searchCooldownLeft(key, nowMinutes)`: minutes until it may be searched again (0: now).
    pub fn cooldown_left(&self, key: &str, now: f64) -> f64 {
        match self.get(key) {
            Some(e) if e.t.is_finite() => jsmath::max(0.0, SEARCH_COOLDOWN_MINUTES - (now - e.t)),
            _ => 0.0,
        }
    }

    /// `markSearched(key, nowMinutes, who)`: a search now, mine (`who` None or empty) or a partymate's. A word about
    /// an earlier search never shortens one already marked.
    pub fn mark_searched(&mut self, key: &str, now: f64, who: Option<&str>) {
        let e = self.get(key).cloned();
        if e.as_ref().is_some_and(|e| e.t.is_finite() && e.t > now) {
            return;
        }
        let u = e.is_some_and(|e| e.u);
        let w = who.filter(|w| !w.is_empty()).map(|w| slice16(w, SEARCH_WHO_MAX));
        self.set(key, Entry { t: now, u, w });
    }

    /// `isPicked(key)`.
    pub fn is_picked(&self, key: &str) -> bool {
        self.get(key).is_some_and(|e| e.u)
    }

    /// `markPicked(key)`.
    pub fn mark_picked(&mut self, key: &str) {
        let e = self.get(key).cloned().unwrap_or(Entry { t: f64::NEG_INFINITY, u: false, w: None });
        self.set(key, Entry { u: true, ..e });
    }

    /// `searchedBy(key)`: the partymate who searched it, or None.
    pub fn searched_by(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(|e| e.w.as_deref())
    }

    /// `searchedText(key)`: what a searched object answers inside its hours.
    pub fn searched_text(&self, key: &str) -> String {
        match self.searched_by(key) {
            Some(w) => format!("Already searched by {w}."),
            None => SEARCHED_TEXT.into(),
        }
    }

    /// `searchLedgerRecord(nowMinutes)`: every picked lock and every cooldown still running (`now` None: every
    /// searched row), newest first, SEARCH_LEDGER_MAX at most: `{ rows: [[key, t|null, picked 0|1, who?]] }`.
    pub fn record(&self, now: Option<f64>) -> Value {
        let now = now.unwrap_or(f64::INFINITY);
        let mut rows: Vec<(f64, Value)> = Vec::new();
        for (k, e) in &self.rows {
            let live = e.t.is_finite() && (!now.is_finite() || now - e.t < SEARCH_COOLDOWN_MINUTES);
            if live || e.u {
                let t = if e.t.is_finite() { json!(e.t) } else { Value::Null };
                let mut row = vec![json!(k), t, json!(u8::from(e.u))];
                if let Some(w) = &e.w {
                    row.push(json!(w));
                }
                rows.push((if e.t.is_finite() { e.t } else { f64::NEG_INFINITY }, Value::Array(row)));
            }
        }
        dfo_js::sort_by(&mut rows, |a, b| b.0 - a.0);
        rows.truncate(SEARCH_LEDGER_MAX);
        json!({ "rows": rows.into_iter().map(|r| r.1).collect::<Vec<_>>() })
    }

    /// `restoreSearchLedger(record)`: the ledger from a save's record; a malformed row is skipped.
    pub fn restore(&mut self, record: &Value) {
        self.rows.clear();
        let list = record.get("rows").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
        for r in list.iter().take(SEARCH_LEDGER_MAX) {
            let Some(a) = r.as_array() else { continue };
            let Some(k) = a.first().and_then(Value::as_str).filter(|k| dfo_js::utf16_len(k) <= 200) else {
                continue;
            };
            let t = a.get(1).and_then(Value::as_f64).filter(|t| t.is_finite()).unwrap_or(f64::NEG_INFINITY);
            let u = a.get(2).and_then(Value::as_f64) == Some(1.0);
            let w = a.get(3).and_then(Value::as_str).filter(|w| !w.is_empty()).map(|w| slice16(w, SEARCH_WHO_MAX));
            self.set(k, Entry { t, u, w });
        }
    }
}

type Rows = &'static [&'static [&'static str]];

fn foe_rows(kind: SearchKind) -> Rows {
    match kind {
        SearchKind::Coffin => &[
            &[
                "You pry the warped lid aside.",
                "The stench of the grave rolls out,",
                "and something within draws breath",
                "it has no right to.",
                "",
                "A %s rises to meet you!",
            ],
            &[
                "The coffin is not empty.",
                "Bony fingers close about your wrist",
                "before you can pull it back.",
                "",
                "A %s stirs from its rest!",
            ],
        ],
        SearchKind::Sarcophagus => &[
            &[
                "Stone grinds on stone as the lid gives.",
                "Within, the wrappings shift and tear,",
                "and dead eyes open in the dark.",
                "",
                "A %s wakes, and it is not pleased.",
            ],
            &[
                "Old wards crumble beneath your hands.",
                "Whatever they kept in has been",
                "waiting a long time for this.",
                "",
                "A %s claws its way out!",
            ],
        ],
        SearchKind::Shelf => &[
            &[
                "Behind the moldering tomes your hand",
                "finds a skull - and the skull turns",
                "to look at you.",
                "",
                "A %s answers the disturbance!",
            ],
            &[
                "A brittle scroll crumbles at your touch.",
                "The words upon it were a binding,",
                "and you have just broken it.",
                "",
                "A %s is loosed upon you!",
            ],
        ],
        SearchKind::Tombstone => &[
            &[
                "The earth before the stone is soft.",
                "Too soft. It heaves, and a hand",
                "breaks through the sod.",
                "",
                "A %s rises from the grave!",
            ],
            &[
                "As you brush the moss from the name,",
                "the ground beneath you groans.",
                "The dead do not care to be read.",
                "",
                "A %s claws free of its grave!",
            ],
        ],
        SearchKind::Chest => &[
            &[
                "The hinges shriek like a dying man.",
                "Somewhere in the dark, footsteps",
                "quicken toward the sound.",
                "",
                "A %s has heard you!",
            ],
            &[
                "You have barely raised the lid when",
                "you hear it - the scrape of claws",
                "and the breathing behind you.",
                "",
                "A %s comes to guard its hoard!",
            ],
        ],
        SearchKind::Crate => &[
            &[
                "The boards split with a crack that",
                "echoes down every passage.",
                "You are no longer alone.",
                "",
                "A %s comes looking!",
            ],
            &[
                "Splinters fly as the crate gives way.",
                "The din carries far, and something",
                "that lairs here answers it.",
                "",
                "A %s is upon you!",
            ],
        ],
    }
}

fn loot_rows(kind: SearchKind) -> Rows {
    match kind {
        SearchKind::Coffin => &[
            &["Beneath the rotted shroud, the dead", "still clutch what they could not", "take with them."],
            &["The departed were buried with", "more than their names. You do not", "think they will miss it."],
        ],
        SearchKind::Sarcophagus => &[
            &["Grave goods glint amid the wrappings -", "offerings for a journey", "their owner never took."],
            &["The noble dead keep their wealth", "close. Not close enough."],
        ],
        SearchKind::Shelf => &[
            &["Among the dust and the cobwebs,", "a few things of worth have", "escaped the years."],
            &["Someone hid their valuables", "behind these old books, and", "never came back for them."],
        ],
        SearchKind::Tombstone => &[
            &["Something is buried at the foot of", "the stone - a mourner's offering,", "or a thief's cache."],
            &["The earth here was disturbed once", "before. Whoever dug it left", "something behind."],
        ],
        SearchKind::Chest => &[
            &["The chest yields its contents.", "Whoever stocked it will not", "be pleased."],
            &["Inside, wrapped in oilcloth,", "lies a small fortune."],
        ],
        SearchKind::Crate => &[
            &["Amid straw and splinters you", "find more than provisions."],
            &["The crate holds a few things", "worth the carrying."],
        ],
    }
}

fn nothing_rows(kind: SearchKind) -> Rows {
    match kind {
        SearchKind::Coffin => &[
            &["Nothing but bones and dust.", "The grave-robbers came before you."],
            &["The coffin holds only the dead,", "and the dead hold nothing of value."],
        ],
        SearchKind::Sarcophagus => &[
            &["The sarcophagus was plundered long ago.", "Only scraps of linen remain."],
            &["Dust, bone and silence.", "Nothing worth the taking."],
        ],
        SearchKind::Shelf => &[
            &["Rotten parchment and empty jars.", "Nothing of value."],
            &["The books crumble at your touch.", "Whatever was here is long gone."],
        ],
        SearchKind::Tombstone => &[
            &["The grave keeps its own counsel.", "You find nothing of value."],
            &["Only moss, earth and a name", "time has nearly taken."],
            &["The stone is cold, the ground undisturbed.", "There is nothing here for you."],
            &["Here lies one who took", "everything with them."],
        ],
        SearchKind::Chest => &[
            &["The chest is empty.", "Someone was here before you."],
            &["Nothing but cobwebs", "and the smell of old rope."],
        ],
        SearchKind::Crate => &[
            &["Rotten straw and broken pottery.", "Nothing of value."],
            &["The crate holds nothing", "worth carrying."],
        ],
    }
}

/// `s.replace(pat, with)` for a string pattern: the first match only, with GetSubstitution's `$$`, `$&`, `` $` `` and
/// `$'` (a `$` that names nothing stays as written).
fn replace_first(s: &str, pat: &str, with: &str) -> String {
    let Some(at) = s.find(pat) else { return s.to_string() };
    let (before, after) = (&s[..at], &s[at + pat.len()..]);
    let mut out = String::from(before);
    let mut it = with.chars().peekable();
    while let Some(c) = it.next() {
        let sub = match (c, it.peek()) {
            ('$', Some('$')) => "$",
            ('$', Some('&')) => pat,
            ('$', Some('`')) => before,
            ('$', Some('\'')) => after,
            _ => {
                out.push(c);
                continue;
            }
        };
        out.push_str(sub);
        it.next();
    }
    out.push_str(after);
    out
}

fn pick_rows(pool: Rows, rolls: &mut dyn FnMut() -> f64) -> Vec<String> {
    pool[pick_index(pool.len(), rolls())].iter().map(|s| s.to_string()).collect()
}

/// `searchMessage(kind, outcome, { foeName, elite, count, rolls })`: the rows of the message clicked away before
/// anything happens. An unknown kind reads as a chest. A foe's rows name it, add the elite's row and the company's.
pub fn search_message(
    kind: Option<SearchKind>,
    outcome: &str,
    foe_name: &str,
    elite: bool,
    count: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<String> {
    let k = kind.unwrap_or(SearchKind::Chest);
    match outcome {
        "foe" => {
            let grave = k.grave();
            let mut rows: Vec<String> =
                pick_rows(foe_rows(k), rolls).into_iter().map(|r| replace_first(&r, "%s", foe_name)).collect();
            if elite {
                rows.push(
                    if grave { "It burns with a cold, unholy light..." } else { "It moves with a terrible purpose..." }
                        .into(),
                );
            }
            if count > 1.0 {
                rows.push(if grave { "And it does not rise alone." } else { "And it has brought company." }.into());
            }
            rows
        }
        "loot" => pick_rows(loot_rows(k), rolls),
        _ => pick_rows(nothing_rows(k), rolls),
    }
}
