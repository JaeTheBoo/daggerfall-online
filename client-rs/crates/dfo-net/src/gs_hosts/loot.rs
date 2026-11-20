//! `src/scenes/gsLootHost.js` and its lane (`src/net/gsLootLane.js`): a server that runs a dungeon's foes judges its
//! loot. Its welcome names the dungeon; from then the room's loot says its claims up the server's socket, and the
//! server's `loot` frames bring the room's words, this player's bonus, the ids of the pieces it granted, why claims
//! were refused and each container's own list as the server rolled it. The room's loot shows them.

use dfo_wire::gs::down::read_down;
use dfo_wire::gs::other::LOOT_LIST_MAX;
use dfo_wire::gs::room::{room_id, ItemLaw, ItemVerdict};
use dfo_wire::gs::{GS_LOOT_BASES_A_FRAME, GS_LOOT_WORDS_MAX};
use indexmap::{IndexMap, IndexSet};
use serde_json::Value;

/// `GS_LOOT_UIDS_KEPT`: the most granted ids, and refusals, the lane holds; the oldest goes first.
pub const GS_LOOT_UIDS_KEPT: usize = 256;
/// `GS_BONUS_ASK_MS`: the least time between two asks for one container's bonus.
pub const GS_BONUS_ASK_MS: f64 = 2000.0;
/// `GS_BONUS_ASKS_MAX`: the most asks one generation of a bonus gets.
pub const GS_BONUS_ASKS_MAX: u32 = 8;

/// What a player reads when the server refused a take, by the server's reason.
pub fn refused_text(why: &str) -> Option<&'static str> {
    Some(match why {
        "far" => "You are too far away...",
        "wall" => "You cannot reach that from here.",
        "placed" | "unread" => "Wait a moment, then take it again.",
        "dead" => "You cannot take that now.",
        "stale" | "skew" => "This has changed. Close it and open it again.",
        "bonus" => "That piece is no longer here for you.",
        "unborn" => "There is nothing left to take here.",
        _ => return None,
    })
}

/// One container's list: its generation, pieces and the signature it was rolled with.
#[derive(Debug, Clone, PartialEq)]
pub struct LootRow {
    /// The container (`loot:`, `corpse:`, `enc:`).
    pub k: String,
    /// The generation.
    pub g: f64,
    /// The pieces.
    pub pieces: Vec<Value>,
    /// The signature, where the row carries one.
    pub h: Option<String>,
}

/// The server's list of one container, kept once a generation.
#[derive(Debug, Clone, PartialEq)]
pub struct LootBase {
    /// The generation.
    pub g: f64,
    /// The signature.
    pub h: String,
    /// The pieces by place.
    pub items: Vec<Value>,
    /// Their counts as rolled.
    pub full: Vec<Option<f64>>,
}

/// The lane a judging server keeps open (`GsLootLane`).
#[derive(Debug, Clone, PartialEq)]
pub struct LootLane {
    /// The dungeon's key.
    pub key: String,
    /// The server rolls this player a bonus.
    pub served: bool,
    /// This player's bonus by container.
    pub bonus: IndexMap<String, LootRow>,
    /// Each container's bonus ask: generation, when, how often then.
    pub asked: IndexMap<String, (f64, f64, u32)>,
    /// The id of each granted claim's piece.
    pub uids: IndexMap<String, String>,
    /// Why each refused claim was.
    pub whys: IndexMap<String, String>,
    /// The containers to compose again.
    pub fresh: IndexSet<String>,
    /// Each container's own list.
    pub bases: IndexMap<String, LootBase>,
}

impl LootLane {
    fn new(key: &str, served: bool) -> Self {
        Self {
            key: key.into(),
            served,
            bonus: IndexMap::new(),
            asked: IndexMap::new(),
            uids: IndexMap::new(),
            whys: IndexMap::new(),
            fresh: IndexSet::new(),
            bases: IndexMap::new(),
        }
    }
    /// `refusedText`: what the player reads for a refused claim, or None.
    pub fn refused_text(&self, id: &str) -> Option<&'static str> {
        refused_text(self.whys.get(id).map_or("", String::as_str))
    }
    /// `gsBonusAskDue`: container `canon`'s bonus at generation `g` may be asked now.
    pub fn ask_due(&self, canon: &str, g: f64, now: f64) -> bool {
        self.asked.get(canon).is_none_or(|&(wg, at, n)| {
            wg != g || (n < GS_BONUS_ASKS_MAX && now - at >= GS_BONUS_ASK_MS)
        })
    }
    /// `gsBonusAsked`: an ask went.
    pub fn ask_went(&mut self, canon: &str, g: f64, now: f64) {
        let n = match self.asked.get(canon) {
            Some(&(wg, _, n)) if wg == g => n + 1,
            _ => 1,
        };
        self.asked.insert(canon.into(), (g, now, n));
    }
    fn held_base(&mut self, row: &LootRow) {
        if self.bases.get(&row.k).is_some_and(|b| b.g == row.g) {
            return;
        }
        let full = row
            .pieces
            .iter()
            .map(|p| {
                p.get("stackCount")
                    .and_then(Value::as_f64)
                    .filter(|n| n.fract() == 0.0)
            })
            .collect();
        let base = LootBase {
            g: row.g,
            h: row.h.clone().unwrap_or_default(),
            items: row.pieces.clone(),
            full,
        };
        self.bases.insert(row.k.clone(), base);
        self.fresh.insert(row.k.clone());
    }
}

fn kept(map: &mut IndexMap<String, String>, k: String, v: String) {
    // a set of a held key keeps its place, as a JS Map's does
    map.insert(k, v);
    while map.len() > GS_LOOT_UIDS_KEPT {
        map.shift_remove_index(0);
    }
}

fn loot_key(k: &str) -> bool {
    let Some((kind, n)) = k.split_once(':') else {
        return false;
    };
    matches!(kind, "loot" | "corpse" | "enc")
        && (n == "0"
            || (n.len() <= 5
                && !n.starts_with('0')
                && n.bytes().all(|b| b.is_ascii_digit())
                && !n.is_empty()))
}

fn js_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn signature(s: &str) -> bool {
    (1..=16).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase())
}

/// `bonusRowOf`: one bonus list or container list, its pieces held to `law`; None for a malformed one.
fn row_of(row: &Value, law: &dyn ItemLaw) -> Option<LootRow> {
    let a = row.as_array().filter(|a| a.len() == 3 || a.len() == 4)?;
    let k = js_key(&a[0]);
    if !loot_key(&k) || !dfo_wire::gs::js::count(Some(&a[1])) {
        return None;
    }
    let h = match a.get(3) {
        Some(Value::String(s)) if signature(s) => Some(s.clone()),
        Some(_) => return None,
        None => None,
    };
    let pieces = a[2]
        .as_array()
        .filter(|p| p.len() as f64 <= LOOT_LIST_MAX)?;
    // validLootList keeps the pieces its law takes: a list it cut is no list the server rolled
    let all = pieces
        .iter()
        .all(|p| p.is_object() && law.judge(p) == ItemVerdict::Item);
    all.then(|| LootRow {
        k,
        g: a[1].as_f64().unwrap_or(0.0),
        pieces: pieces.clone(),
        h,
    })
}

/// `readGsLoot` as the host reads it: `(l, b, u, s, n)`, or None.
#[allow(clippy::type_complexity)]
pub fn read_loot(
    f: &Value,
    law: &dyn ItemLaw,
) -> Option<(
    Vec<Value>,
    Vec<LootRow>,
    Vec<(String, String)>,
    Vec<LootRow>,
    Vec<(String, String)>,
)> {
    if read_down(f) != Some(true) {
        return None;
    }
    let list = |k: &str, most: usize| -> Option<Vec<Value>> {
        match f.get(k) {
            None | Some(Value::Null) => Some(Vec::new()),
            Some(Value::Array(a)) if a.len() <= most => Some(a.clone()),
            _ => None,
        }
    };
    let l = list("l", GS_LOOT_WORDS_MAX)?;
    let (rows, uids, lists, whys) = (
        list("b", GS_LOOT_WORDS_MAX)?,
        list("u", GS_LOOT_WORDS_MAX)?,
        list("s", GS_LOOT_BASES_A_FRAME)?,
        list("n", GS_LOOT_WORDS_MAX)?,
    );
    let words = l
        .into_iter()
        .filter(|r| r.is_object() && r.get("k").is_some_and(|k| loot_key(&js_key(k))))
        .collect();
    let bonus = rows.iter().filter_map(|r| row_of(r, law)).collect();
    let pair = |p: &Value, ok: &dyn Fn(&str) -> bool| -> Option<(String, String)> {
        let a = p.as_array().filter(|a| a.len() == 2)?;
        let v = a[1].as_str().filter(|s| ok(s))?;
        room_id(Some(&a[0])).then(|| (a[0].as_str().unwrap_or_default().to_string(), v.to_string()))
    };
    let uid = |s: &str| {
        s.len() == 16
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    };
    let why = |s: &str| (2..=12).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase());
    let ids = uids.iter().filter_map(|p| pair(p, &uid)).collect();
    let bases = lists
        .iter()
        .filter(|r| r.as_array().is_some_and(|a| a.len() == 4))
        .filter_map(|r| row_of(r, law))
        .filter(|r| r.h.is_some())
        .collect();
    let said = whys.iter().filter_map(|p| pair(p, &why)).collect();
    Some((words, bonus, ids, bases, said))
}

/// What the loot host tells the game.
#[derive(Debug, Clone, PartialEq)]
pub enum LootEvent {
    /// The room's words, landed as the room host's are (`applyDungeonActions(GS_FOE_OWNER, { k, l })`).
    Words {
        /// The dungeon's key.
        k: String,
        /// The words.
        l: Vec<Value>,
    },
}

/// The loot host for one socket.
#[derive(Debug, Clone, Default)]
pub struct LootHost {
    lane: Option<LootLane>,
}

impl LootHost {
    /// A host with no lane.
    pub fn new() -> Self {
        Self::default()
    }
    /// The lane, while a server judges this dungeon's loot.
    pub fn lane(&self) -> Option<&LootLane> {
        self.lane.as_ref()
    }
    /// The lane, for the room's loot to ask through and compose from.
    pub fn lane_mut(&mut self) -> Option<&mut LootLane> {
        self.lane.as_mut()
    }
    /// A lane is open.
    pub fn live(&self) -> bool {
        self.lane.is_some()
    }

    /// The welcome's word: the dungeon whose loot the server judges, or nothing; and whether it rolls this player a
    /// bonus there.
    pub fn welcome(&mut self, key: Option<&Value>, served: bool) {
        self.lane = key
            .and_then(Value::as_str)
            .filter(|k| !k.is_empty())
            .map(|k| LootLane::new(k, served));
    }

    /// One `loot` frame: ids, refusals, lists and bonus kept, then the room's words landed. Whether a lane read it.
    pub fn apply(&mut self, frame: &Value, law: &dyn ItemLaw) -> (bool, Option<LootEvent>) {
        let Some(lane) = self.lane.as_mut() else {
            return (false, None);
        };
        let Some((l, b, u, s, n)) = read_loot(frame, law) else {
            return (false, None);
        };
        for (id, uid) in u {
            kept(&mut lane.uids, id, uid);
        }
        for (id, why) in n {
            kept(&mut lane.whys, id, why);
        }
        for row in &s {
            lane.held_base(row);
        }
        for row in b {
            lane.fresh.insert(row.k.clone());
            lane.bonus.insert(row.k.clone(), row);
        }
        (
            true,
            (!l.is_empty()).then(|| LootEvent::Words {
                k: lane.key.clone(),
                l,
            }),
        )
    }

    /// The socket closed or left the room.
    pub fn stop(&mut self) {
        self.lane = None;
    }
}
