//! A dungeon's Aurum coffer (`src/scenes/aurumCacheHost.js`): which dungeons hold one, where it stands beside a treasure pile
//! (the same on every client), which way it faces, this device's note of the caches an account emptied this week,
//! and a press's flow from the ask to what is said. The service's claim is the answer; the note is a hint.

use dfo_netrest::side::aurum_cache::{aurum_cache_aurum_of, aurum_cache_dungeon_key, aurum_cache_id_ok};
use serde_json::{json, Map, Value};

use crate::js::{is_safe_integer, jsmath, number_to_string, t, to_uint32, truthy};

/// The coffer's activation key.
pub const AURUM_CACHE_KEY: &str = "aurum:cache";
/// The gap the coffer's box keeps from its pile's (half that from every other box), metres.
pub const AURUM_CACHE_GAP_M: f64 = 0.15;
/// The clear way to the coffer past its foot, at knee height.
pub const AURUM_CACHE_CLEAR_M: f64 = 0.6;
/// No wall within this of the coffer, any eighth round.
pub const AURUM_CACHE_SIDE_M: f64 = 0.45;
pub const AURUM_CACHE_SHIN_M: f64 = 0.15;
pub const AURUM_CACHE_KNEE_M: f64 = 0.5;
/// The coffer's foot within this of its pile's floor.
pub const AURUM_CACHE_STEP_M: f64 = 0.3;
/// Where the device keeps the caches each account emptied this week.
pub const AURUM_CACHE_STORE: &str = "dagger:aurumCaches";
const GLOBAL_SCALE: f64 = 0.025;
/// src/world/aurumCofferArt.js `AURUM_COFFER_SIZE.shut`: 33 x 24 pixels.
const COFFER_HW: f64 = (33.0 * GLOBAL_SCALE) / 2.0;
const COFFER_H: f64 = 24.0 * GLOBAL_SCALE;
const DOWN: [f64; 3] = [0.0, -1.0, 0.0];
const UP: [f64; 3] = [0.0, 1.0, 0.0];
/// src/net/wire.js `WDUN_WORLD_LANE`: a zone hall's ids' top four bits.
const WDUN_WORLD_LANE: u32 = 0xf;
/// src/world/arena/arenaCity.js `UNDERCROFT_LOCATION_ID`.
const UNDERCROFT_LOCATION_ID: f64 = 55398.0;

/// `AURUM_CACHE_TEXT.name`.
pub fn aurum_name_text() -> String {
    t("aurumCache.name", "Aurum Coffer", &Value::Null)
}
/// `AURUM_CACHE_TEXT.emptyName`.
pub fn aurum_empty_name_text() -> String {
    t("aurumCache.emptyName", "Aurum Coffer (empty)", &Value::Null)
}
/// `AURUM_CACHE_TEXT.here`.
pub fn aurum_here_text() -> String {
    t("aurumCache.here", "An Aurum coffer is hidden in this dungeon.", &Value::Null)
}
/// `AURUM_CACHE_TEXT.found(n)`.
pub fn aurum_found_text(n: f64) -> String {
    t("aurumCache.found", "+{n, number} Aurum", &json!({ "n": n }))
}
/// `AURUM_CACHE_TEXT.empty`.
pub fn aurum_empty_text() -> String {
    t("aurumCache.empty", "The coffer is empty. It fills again on Monday.", &Value::Null)
}

/// src/net/wire.js `isHallMapId`: a zone hall's id.
fn is_hall_map_id(id: f64) -> bool {
    is_safe_integer(id) && (0.0..=f64::from(u32::MAX)).contains(&id) && to_uint32(id) >> 28 == WDUN_WORLD_LANE
}

/// src/world/arena/arenaCity.js `isArenaUndercroft`.
fn is_arena_undercroft(loc: &Value) -> bool {
    truthy(loc.get("arenaUndercroft"))
        && loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_f64)
            == Some(UNDERCROFT_LOCATION_ID)
}

/// `aurumCachePlaceOf(loc)`: the place key `d<id>` a dungeon's cache is kept by, or None for a dungeon that holds
/// none. `made_level` is madeLevelOf(loc) !== null (the court, the Hour, the Spire, the ketch), the host's to read.
pub fn aurum_cache_place_of(loc: Option<&Value>, made_level: bool) -> Option<String> {
    let l = loc?;
    let map_id = l.get("mapTableData").and_then(|m| m.get("mapId")).and_then(Value::as_f64)?;
    if !is_safe_integer(map_id) || map_id < 0.0 || is_hall_map_id(map_id) {
        return None;
    }
    let super_tier = truthy(l.get("hasDungeon")) && l.get("superTier") == Some(&Value::Bool(true));
    if made_level || super_tier || dfo_worldrules::arena::is_arena_floor(l) || is_arena_undercroft(l) {
        return None;
    }
    aurum_cache_dungeon_key(super::dungeon_identity::dungeon_id_of(map_id))
}

/// A box `{ min, max }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

fn meets(a: &Aabb, b: &Aabb, gap: f64) -> bool {
    (0..3).all(|k| a.min[k] < b.max[k] + gap && b.min[k] < a.max[k] + gap)
}

/// `aurumCofferBox(foot)`: the coffer's press box on its foot.
pub fn aurum_coffer_box(f: [f64; 3]) -> Aabb {
    Aabb { min: [f[0] - COFFER_HW, f[1], f[2] - COFFER_HW], max: [f[0] + COFFER_HW, f[1] + COFFER_H, f[2] + COFFER_HW] }
}

/// A treasure pile as the coffer reads it: where it stands, its half-size from the archive, and whether it is fixed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AurumPile {
    pub pos: [f64; 3],
    pub law_half: [f64; 2],
    pub is_fixed: bool,
}

/// `aurumPileBox(p)`: a pile's press box by its size from the archive.
pub fn aurum_pile_box(p: &AurumPile) -> Aabb {
    let [hx, hy] = p.law_half;
    Aabb { min: [p.pos[0] - hx, p.pos[1], p.pos[2] - hx], max: [p.pos[0] + hx, p.pos[1] + hy * 2.0, p.pos[2] + hx] }
}

/// The collider reads the coffer's foot takes (src/player/collider.js).
pub trait AurumCollider {
    /// `bucketBoxes({ skip: ['dungeon'] })`: the doors' and movers' boxes.
    fn other_boxes(&mut self) -> Vec<Aabb>;
    /// `raycastHit(from, dir, max)`: the hit's mesh key and distance, or None.
    fn raycast_hit(&mut self, from: [f64; 3], dir: [f64; 3], max: f64) -> Option<(String, f64)>;
    /// `raycast(from, dir, max, { only: ['dungeon'] })`: the distance to the dungeon's own mesh (Infinity for none).
    fn raycast_mesh(&mut self, from: [f64; 3], dir: [f64; 3], max: f64) -> f64;
}

fn walled(c: &mut dyn AurumCollider, f: [f64; 3]) -> bool {
    if c.raycast_mesh([f[0], f[1] + 0.02, f[2]], UP, COFFER_H).is_finite() {
        return true;
    }
    [AURUM_CACHE_SHIN_M, AURUM_CACHE_KNEE_M].iter().any(|h| {
        (0..8).any(|k| {
            let a = (f64::from(k) * std::f64::consts::PI) / 4.0;
            let d = [jsmath::sin(a), 0.0, jsmath::cos(a)];
            c.raycast_mesh([f[0], f[1] + h, f[2]], d, AURUM_CACHE_SIDE_M).is_finite()
        })
    })
}

fn foot_beside(
    pile: &AurumPile,
    bearing: f64,
    c: &mut dyn AurumCollider,
    clear: &mut dyn FnMut(&mut dyn AurumCollider, [f64; 3]) -> bool,
) -> Option<[f64; 3]> {
    let g = pile.pos;
    let (key, dist) =
        c.raycast_hit([g[0], g[1] + AURUM_CACHE_KNEE_M, g[2]], DOWN, AURUM_CACHE_KNEE_M + AURUM_CACHE_STEP_M)?;
    if key != "dungeon" {
        return None;
    }
    let floor = g[1] + AURUM_CACHE_KNEE_M - dist;
    let reach = pile.law_half[0] + COFFER_HW + AURUM_CACHE_GAP_M;
    for k in 0..8 {
        let a = bearing + (f64::from(k) * std::f64::consts::PI) / 4.0;
        let dir = [jsmath::sin(a), 0.0, jsmath::cos(a)];
        let off = reach / dir[0].abs().max(dir[2].abs());
        let from = [g[0], floor + AURUM_CACHE_KNEE_M, g[2]];
        if c.raycast_mesh(from, dir, off + AURUM_CACHE_CLEAR_M).is_finite() {
            continue;
        }
        let at = [from[0] + dir[0] * off, from[1], from[2] + dir[2] * off];
        let down = c.raycast_mesh(at, DOWN, AURUM_CACHE_KNEE_M + AURUM_CACHE_STEP_M);
        // JS `Math.abs(..) > STEP`: a NaN difference passes
        if !down.is_finite() || (at[1] - down - floor).abs() > AURUM_CACHE_STEP_M {
            continue;
        }
        let foot = [at[0], at[1] - down, at[2]];
        if !walled(c, foot) && clear(c, foot) {
            return Some(foot);
        }
    }
    None
}

/// `aurumCacheFoot(piles, spot, collider)`: where the coffer stands beside the pile `spot.0` picks among the random
/// piles (every pile where none is random), else the next with room; None where no pile has room.
pub fn aurum_cache_foot(piles: &[AurumPile], spot: (f64, f64), c: &mut dyn AurumCollider) -> Option<[f64; 3]> {
    let random: Vec<&AurumPile> = piles.iter().filter(|p| !p.is_fixed).collect();
    let list: Vec<&AurumPile> = if random.is_empty() { piles.iter().collect() } else { random };
    if list.is_empty() {
        return None;
    }
    let boxes: Vec<Aabb> = piles.iter().map(aurum_pile_box).collect();
    let mut others: Option<Vec<Aabb>> = None;
    let mut clear = |c: &mut dyn AurumCollider, foot: [f64; 3]| {
        let b = aurum_coffer_box(foot);
        let o = others.get_or_insert_with(|| c.other_boxes());
        !boxes.iter().any(|x| meets(&b, x, AURUM_CACHE_GAP_M / 2.0))
            && !o.iter().any(|x| meets(&b, x, AURUM_CACHE_GAP_M / 2.0))
    };
    let n = list.len();
    let first = ((n - 1) as f64).min((spot.0 * n as f64).floor());
    // a NaN or negative pick reads list[NaN] in the JS: no pile, and footBeside throws; here none stands
    if !(first >= 0.0) {
        return None;
    }
    let first = first as usize;
    (0..n).find_map(|k| foot_beside(list[(first + k) % n], spot.1, c, &mut clear))
}

/// `aurumCofferYaw(piles, foot)`: degrees about up, the front away from the nearest pile (0 with none).
pub fn aurum_coffer_yaw(piles: &[[f64; 3]], foot: [f64; 3]) -> f64 {
    let mut near: Option<&[f64; 3]> = None;
    let mut nd = f64::INFINITY;
    for p in piles {
        let d = (p[0] - foot[0]).powi(2) + (p[2] - foot[2]).powi(2);
        if d < nd {
            nd = d;
            near = Some(p);
        }
    }
    near.map_or(0.0, |p| (jsmath::atan2(foot[0] - p[0], foot[2] - p[2]) * 180.0) / std::f64::consts::PI)
}

/// `keptThisWeek(entry, week)`: a kept entry's id where it is `<id>:<week>` for this week, else None.
pub fn kept_this_week(entry: &Value, week: f64) -> Option<String> {
    let s = entry.as_str()?;
    let at = s.rfind(':')?;
    let id = &s[..at];
    (at > 0 && s[at + 1..] == number_to_string(week) && aurum_cache_id_ok(Some(&json!(id)))).then(|| id.to_string())
}

/// `noteOf(storage)`: the device's note as a plain object; anything else starts again empty.
pub fn note_of(text: Option<&str>) -> Map<String, Value> {
    match serde_json::from_str::<Value>(text.unwrap_or("{}")) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

/// `keptIds(storage, account, week)`: the ids an account emptied this week, as the device keeps them.
pub fn kept_ids(text: Option<&str>, account: &str, week: f64) -> Vec<String> {
    match note_of(text).get(account) {
        Some(Value::Array(a)) => a.iter().filter_map(|e| kept_this_week(e, week)).collect(),
        _ => Vec::new(),
    }
}

/// `keepId(storage, account, id, week)`: the note to write, every entry not this week's dropped.
pub fn keep_id(text: Option<&str>, account: &str, id: &str, week: f64) -> String {
    let mut all = note_of(text);
    let entry = format!("{id}:{}", number_to_string(week));
    for v in all.values_mut() {
        let kept: Vec<Value> = match v {
            Value::Array(a) => a.iter().filter(|e| kept_this_week(e, week).is_some()).cloned().collect(),
            _ => Vec::new(),
        };
        *v = Value::Array(kept);
    }
    let list = all.entry(account.to_string()).or_insert_with(|| Value::Array(Vec::new()));
    if let Value::Array(a) = list {
        if !a.iter().any(|e| e.as_str() == Some(&entry)) {
            a.push(Value::String(entry));
        }
    }
    crate::js::stringify(&Value::Object(all))
}

/// What a press on the coffer does now.
#[derive(Clone, Debug, PartialEq)]
pub enum AurumPress {
    /// Not the coffer's key, or the coffer is gone: the press is someone else's.
    NotMine,
    /// An open coffer: say this (it is empty).
    Say(String),
    /// The ask is already out: the same ask.
    Waiting,
    /// Ask the service to claim `id` (with cacheProofFor(id) and the account).
    Ask,
}

/// What the service's answer does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AurumAnswer {
    /// Keep the id in the device's note for this week (keepId).
    pub keep: bool,
    /// The coffer opens (its open picture stands).
    pub open: bool,
    /// The line said in the dungeon.
    pub say: Option<String>,
    /// The line said after the level is gone.
    pub late_say: Option<String>,
    /// The coin sound plays at the coffer.
    pub chime: bool,
    /// No coffer stands again this session.
    pub closed: bool,
    /// The coffer goes (the service does not know it).
    pub take_away: bool,
}

/// A stood coffer's state (`standAurumCache`'s `coffer` and its press flow).
#[derive(Clone, Debug, PartialEq)]
pub struct AurumCoffer {
    pub id: String,
    pub foot: [f64; 3],
    pub open: bool,
    pub yaw: f64,
    asking: bool,
    away: bool,
    gone: bool,
}

impl AurumCoffer {
    /// The coffer `standAurumCache` stands: open where this week's note holds its id.
    pub fn new(id: String, foot: [f64; 3], kept: &[String], yaw: f64) -> Self {
        let open = kept.contains(&id);
        Self { id, foot, open, yaw, asking: false, away: false, gone: false }
    }

    /// The line said as it stands: only a shut coffer is announced.
    pub fn stood_line(&self) -> Option<String> {
        (!self.open).then(aurum_here_text)
    }

    /// The activation namer's title for `key`, or None.
    pub fn title(&self, key: &str) -> Option<String> {
        (key == AURUM_CACHE_KEY && !self.away)
            .then(|| if self.open { aurum_empty_name_text() } else { aurum_name_text() })
    }

    /// Whether the coffer still stands as a target.
    pub fn targeted(&self) -> bool {
        !self.away
    }

    /// The level is torn down: an answer after it says its line late.
    pub fn teardown(&mut self) {
        self.gone = true;
    }

    /// `press(key)`.
    pub fn press(&mut self, key: &str) -> AurumPress {
        if key != AURUM_CACHE_KEY || self.away {
            return AurumPress::NotMine;
        }
        if self.open {
            return AurumPress::Say(aurum_empty_text());
        }
        if self.asking {
            return AurumPress::Waiting;
        }
        self.asking = true;
        AurumPress::Ask
    }

    /// The service's answer `r` (`{ ok, data: { aurum }, error }`; a failed ask is `{ ok: false, error: 'server' }`).
    /// `refusal` is src/net/accountClient.js `accountRefusalText`.
    /// CLIENT-DECIDES: none - the service claims the cache and pays the Aurum; the client only shows the answer.
    pub fn answer(&mut self, r: &Value, refusal: &dyn Fn(Option<&str>) -> String) -> AurumAnswer {
        self.asking = false;
        let ok = truthy(r.get("ok"));
        let error = r.get("error").and_then(Value::as_str);
        let mut out = AurumAnswer { keep: ok || error == Some("cache-taken"), ..AurumAnswer::default() };
        let found = || {
            let n = r.pointer("/data/aurum").and_then(Value::as_f64).filter(|n| is_safe_integer(*n));
            aurum_found_text(n.unwrap_or_else(|| aurum_cache_aurum_of(&self.id)))
        };
        if self.gone {
            if ok {
                out.late_say = Some(found());
            }
            return out;
        }
        if ok {
            out.say = Some(found());
            out.chime = true;
            out.open = true;
            self.open = true;
            return out;
        }
        match error {
            Some("cache-taken") => {
                out.open = true;
                self.open = true;
            }
            Some("cache-closed") => out.closed = true,
            Some("cache-id") => {
                out.take_away = true;
                self.away = true;
            }
            _ => {}
        }
        out.say = Some(refusal(error));
        out
    }
}
