//! The King's Gambit's law (`src/net/kingsGambit.js`): the board built from a seeded source, the units and the roster,
//! the armies, the deployment, a command's refusal and its step, and the turn's end. Pure and plain data; the same
//! seeded source gives the same game as the JS, draw for draw, every float32 step rounded where the JS rounds it.

use super::enemy_rows::ROWS;
use super::js::{self, round_to_int};
use dfo_motor::jsmath::{fround as f32, sqrt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

/// `KG_COLS`: the board's columns.
pub const KG_COLS: i64 = 15;
/// `KG_ROWS`: the board's rows.
pub const KG_ROWS: i64 = 13;
/// `KG_ZONE_TOP`: the first row a wall, a pillar, water or a hazard may stand in.
pub const KG_ZONE_TOP: i64 = 3;
/// `KG_ZONE_BOTTOM`: the last such row.
pub const KG_ZONE_BOTTOM: i64 = 9;
/// `KG_TILE.floor`.
pub const TILE_FLOOR: i64 = 0;
/// `KG_TILE.wall`.
pub const TILE_WALL: i64 = 1;
/// `KG_TILE.pillar`.
pub const TILE_PILLAR: i64 = 2;
/// `KG_TILE.water`.
pub const TILE_WATER: i64 = 3;
/// `KG_KING_CELL`: the host's king's cell.
pub const KG_KING_CELL: [i64; 2] = [7, 12];
/// `KG_HAZARD_KINDS`, in the mod's order.
pub const KG_HAZARD_KINDS: [&str; 3] = ["fire", "spikes", "poison"];
/// `KG_HAZARD_PAIRS_AT_START`.
pub const KG_HAZARD_PAIRS_AT_START: i64 = 3;
/// `KG_HAZARD_SPAWN_EVERY`.
pub const KG_HAZARD_SPAWN_EVERY: i64 = 2;
/// `KG_MAX_HAZARDS`.
pub const KG_MAX_HAZARDS: usize = 14;
/// `KG_HAZARD_TRIES`.
pub const KG_HAZARD_TRIES: i64 = 40;
/// `KG_MAP_TRIES`.
pub const KG_MAP_TRIES: i64 = 30;
/// `KG_PLAYABLE_SHARE`.
pub const KG_PLAYABLE_SHARE: f64 = 0.97;
/// `KG_UNREACHABLE`.
pub const KG_UNREACHABLE: i64 = 9999;
/// `KG_POINT_BUDGET`.
pub const KG_POINT_BUDGET: i64 = 300;
/// `KG_MAX_UNITS`.
pub const KG_MAX_UNITS: usize = 12;
/// `KG_MIN_COST`.
pub const KG_MIN_COST: f64 = 6.0;
/// `KG_COST_SCALE`.
pub const KG_COST_SCALE: f64 = 1.0;
/// `KG_RANGED_COST_FACTOR`.
pub const KG_RANGED_COST_FACTOR: f64 = 1.35;
/// `KG_DAMAGE_PER_LEVEL`.
pub const KG_DAMAGE_PER_LEVEL: f64 = 2.0;
/// `KG_RANGED_DAMAGE_FACTOR`.
pub const KG_RANGED_DAMAGE_FACTOR: f64 = 0.75;
/// `KG_KING_LEVEL`.
pub const KG_KING_LEVEL: i64 = 8;
/// `KG_KING_HP`.
pub const KG_KING_HP: i64 = 70;
/// `KG_CLASS_LEVEL`.
pub const KG_CLASS_LEVEL: i64 = 6;
/// `KG_CLASS_HP`.
pub const KG_CLASS_HP: i64 = 30;
/// `KG_RANGED_CLASSES`: the callings the roster recruits.
pub const KG_RANGED_CLASSES: [i64; 4] = [128, 131, 141, 142];
/// `KG_KING_CLASSES`: the host's king, the guest's.
pub const KG_KING_CLASSES: [i64; 2] = [145, 143];
/// `KG_ACTIONS_PER_TURN`.
pub const KG_ACTIONS_PER_TURN: i64 = 2;
/// `KG_POTIONS_PER_SIDE`.
pub const KG_POTIONS_PER_SIDE: i64 = 3;
/// `KG_POTION_HEAL`.
pub const KG_POTION_HEAL: i64 = 30;
/// `KG_POTIONS_MAX`.
pub const KG_POTIONS_MAX: i64 = 9;
/// `KG_BUDGET_MAX`.
pub const KG_BUDGET_MAX: i64 = 10_000;
/// `KG_MOVE_RANGE`.
pub const KG_MOVE_RANGE: i64 = 3;
/// `KG_RANGED_RANGE`.
pub const KG_RANGED_RANGE: i64 = 4;
/// `KG_SIGHT_SAMPLES`.
pub const KG_SIGHT_SAMPLES: i64 = 4;
/// `KG_BLOW_LOW`.
pub const KG_BLOW_LOW: f64 = 0.8;
/// `KG_BLOW_SPREAD`.
pub const KG_BLOW_SPREAD: f64 = 0.4;
/// `KG_AUTOFILL_ROUNDS`.
pub const KG_AUTOFILL_ROUNDS: i64 = 200;
/// `KG_AUTOFILL_RANGED`.
pub const KG_AUTOFILL_RANGED: usize = 2;
/// `KG_AUTOFILL_LEAN`.
pub const KG_AUTOFILL_LEAN: f64 = 0.5;
/// `KG_RAND_DRAWS_MAX`.
pub const KG_RAND_DRAWS_MAX: u32 = 100_000;
/// `KG_COMMANDS`, in the mod's order.
pub const KG_COMMANDS: [&str; 4] = ["move", "attack", "potion", "end"];

/// A layout (`KG_LAYOUTS`' rows, `KG_OPEN_FIELD`): its key and its two floor tones (RGB).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// The key the law keeps and sends.
    pub key: &'static str,
    /// floorA, floorB.
    pub floor: [[f64; 3]; 2],
}
/// `KG_LAYOUTS`: BuildMap's four, by Rand(0, 4).
pub const KG_LAYOUTS: [Layout; 4] = [
    Layout { key: "pillared-hall", floor: [[0.27, 0.27, 0.3], [0.36, 0.36, 0.4]] },
    Layout { key: "guard-rooms", floor: [[0.3, 0.23, 0.17], [0.4, 0.31, 0.22]] },
    Layout { key: "ruined-keep", floor: [[0.24, 0.29, 0.2], [0.32, 0.38, 0.26]] },
    Layout { key: "moat-and-bridges", floor: [[0.4, 0.35, 0.24], [0.49, 0.43, 0.3]] },
];
/// `KG_OPEN_FIELD`: BuildMap's thirtieth failure.
pub const KG_OPEN_FIELD: Layout = Layout { key: "open-field", floor: [[0.24, 0.29, 0.2], [0.32, 0.38, 0.26]] };

/// `KG_HAZARD_DAMAGE`: a hazard kind's bite (0 for a kind the law does not know).
pub fn hazard_damage(kind: &str) -> i64 {
    match kind {
        "fire" => 8,
        "spikes" => 6,
        "poison" => 5,
        _ => 0,
    }
}

// ── THE SOURCE ───────────────────────────────────────────────────────────────────────────────────────────────────

/// A source that is no 32-bit draw, or one that drew past `KG_RAND_DRAWS_MAX` (`checkedRand32`'s throw).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RandError;

/// `checkedRand32`: a 32-bit draw from `source` (a stand-in for the JS's `rand32`), at most `KG_RAND_DRAWS_MAX`.
pub struct Checked<'a> {
    source: &'a mut dyn FnMut() -> f64,
    draws: u32,
}

impl<'a> Checked<'a> {
    /// `checkedRand32(source)`.
    pub fn new(source: &'a mut dyn FnMut() -> f64) -> Self {
        Checked { source, draws: 0 }
    }
    /// One draw, or the source refused.
    pub fn draw(&mut self) -> Result<u32, RandError> {
        let v = (self.source)();
        if !(v.is_finite() && v.fract() == 0.0 && (0.0..=4_294_967_295.0).contains(&v)) {
            return Err(RandError);
        }
        self.draws += 1;
        if self.draws > KG_RAND_DRAWS_MAX {
            return Err(RandError);
        }
        Ok(v as u32)
    }
}

/// `drawBelow` (`src/net/dice.js`): one unbiased draw in 0..m-1, m in 1..2^32.
// shortcut: private copy of net/dice.js:drawBelow (owned by module card), dedupe at merge.
pub fn draw_below(m: u64, r: &mut Checked) -> Result<u64, RandError> {
    let limit = (1u64 << 32) - ((1u64 << 32) % m.max(1));
    loop {
        let x = u64::from(r.draw()?);
        if x < limit {
            return Ok(x % m.max(1));
        }
    }
}

/// `nextDouble`: a [0, 1) draw, rand32 / 2^32.
pub fn next_double(r: &mut Checked) -> Result<f64, RandError> {
    Ok(f64::from(r.draw()?) / 4_294_967_296.0)
}

/// `rand`: Rand(a, b), a draw in [a, b).
fn rand(r: &mut Checked, a: i64, b: i64) -> Result<i64, RandError> {
    Ok(a + draw_below((b - a) as u64, r)? as i64)
}

// ── THE UNITS AND THE ROSTER ─────────────────────────────────────────────────────────────────────────────────────

/// `GambitUnit`: a unit's numbers (MakeUnit).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct GambitUnit {
    /// The mobile type.
    pub id: i64,
    /// Its display name.
    pub name: &'static str,
    /// Its level.
    pub level: i64,
    /// Its health.
    pub hp: i64,
    /// Its attack.
    pub atk: i64,
    /// Its cost (a king's 0).
    pub cost: i64,
    /// Whether it shoots.
    pub ranged: bool,
    /// Whether it is a king.
    pub king: bool,
}

fn row(id: i64) -> Option<&'static super::enemy_rows::Row> {
    ROWS.iter().find(|r| r.id == id)
}

/// `makeUnit(mobileType, {king, ranged})`: a unit, or None for a row the table does not hold or a monster's row
/// without its numbers.
pub fn make_unit(mobile_type: i64, king: bool, ranged: bool) -> Option<GambitUnit> {
    let row = row(mobile_type)?;
    let calling = mobile_type >= 128;
    let numbers = match (row.level, row.min_health, row.max_health) {
        (Some(l), Some(lo), Some(hi)) => Some((l, lo, hi)),
        _ => None,
    };
    if !king && !calling && numbers.is_none() {
        return None;
    }
    let (level, hp) = if king {
        (KG_KING_LEVEL, KG_KING_HP)
    } else if calling {
        (KG_CLASS_LEVEL, KG_CLASS_HP)
    } else {
        let (l, lo, hi) = numbers?;
        (l, ((lo + hi) / 2).max(1))
    };
    let atk_factor = if ranged { KG_RANGED_DAMAGE_FACTOR } else { 1.0 };
    let atk = round_to_int(f32(f32(f32(level as f64) * KG_DAMAGE_PER_LEVEL) * f32(atk_factor))).max(1.0) as i64;
    let cost_factor = if ranged { KG_RANGED_COST_FACTOR } else { 1.0 };
    let worth = f32(f32(f32(sqrt(f32((hp * atk) as f64))) * KG_COST_SCALE) * f32(cost_factor));
    Some(GambitUnit {
        id: mobile_type,
        name: row.name,
        level,
        hp,
        atk,
        cost: if king { 0 } else { KG_MIN_COST.max(round_to_int(worth)) as i64 },
        ranged,
        king,
    })
}

/// `KG_ROSTER` (BuildRoster): every textured row, a monster ranged by its first ranged attack, a calling only one of
/// `KG_RANGED_CLASSES`; sorted by cost, then name (ordinal), then id.
pub fn kg_roster() -> &'static [GambitUnit] {
    static ROSTER: OnceLock<Vec<GambitUnit>> = OnceLock::new();
    ROSTER.get_or_init(|| {
        let mut out: Vec<GambitUnit> = ROWS
            .iter()
            .filter(|r| r.male_texture > 0)
            .filter_map(|r| {
                let ranged = if r.id < 128 {
                    r.ranged_attack1
                } else if KG_RANGED_CLASSES.contains(&r.id) {
                    true
                } else {
                    return None;
                };
                make_unit(r.id, false, ranged)
            })
            .collect();
        out.sort_by(|a, b| a.cost.cmp(&b.cost).then_with(|| a.name.cmp(b.name)).then_with(|| a.id.cmp(&b.id)));
        out
    })
}

/// `rosterUnit(id)`: a recruitable unit by its mobile type.
pub fn roster_unit(id: i64) -> Option<&'static GambitUnit> {
    kg_roster().iter().find(|u| u.id == id)
}

/// `rosterUnit` for a JSON number: a non-integer is no id.
fn roster_unit_f(id: f64) -> Option<&'static GambitUnit> {
    if id.fract() != 0.0 || !id.is_finite() {
        return None;
    }
    kg_roster().iter().find(|u| u.id as f64 == id)
}

/// `KG_KINGS`: the host's king, then the guest's.
pub fn kg_kings() -> [GambitUnit; 2] {
    KG_KING_CLASSES.map(|id| {
        make_unit(id, true, false).unwrap_or(GambitUnit {
            id,
            name: "",
            level: KG_KING_LEVEL,
            hp: KG_KING_HP,
            atk: 16,
            cost: 0,
            ranged: false,
            king: true,
        })
    })
}

// ── THE ARMIES ───────────────────────────────────────────────────────────────────────────────────────────────────

/// `armyCost(ids)`: the units' costs, an id the roster does not hold costing nothing.
pub fn army_cost(ids: &[i64]) -> i64 {
    ids.iter().map(|&id| roster_unit(id).map_or(0, |u| u.cost)).sum()
}

/// `armyRefusal(ids, budget)` over a JSON value: 'shape', 'empty', 'units', 'unit', 'points' or None.
pub fn army_refusal(ids: &Value, budget: i64) -> Option<&'static str> {
    let Some(list) = ids.as_array() else { return Some("shape") };
    let mut nums = Vec::with_capacity(list.len());
    for x in list {
        match js::int(Some(x)) {
            Some(n) => nums.push(n),
            None => return Some("shape"),
        }
    }
    if nums.is_empty() {
        return Some("empty");
    }
    if nums.len() > KG_MAX_UNITS {
        return Some("units");
    }
    if !nums.iter().all(|&n| roster_unit_f(n).is_some()) {
        return Some("unit");
    }
    let cost: i64 = nums.iter().filter_map(|&n| roster_unit_f(n)).map(|u| u.cost).sum();
    (cost > budget).then_some("points")
}

/// `armyRefusal` for a list of ids.
pub fn army_refusal_ids(ids: &[i64], budget: i64) -> Option<&'static str> {
    army_refusal(&Value::from(ids.to_vec()), budget)
}

/// `canRecruit(army, id, budget)` (TryAdd).
pub fn can_recruit(army: &[i64], id: i64, budget: i64) -> bool {
    roster_unit(id).is_some_and(|u| army.len() < KG_MAX_UNITS && army_cost(army) + u.cost <= budget)
}

/// `autoFill(army, budget, source)`: the army topped up toward `budget`, or None for a source that is not one.
pub fn auto_fill(army: &[i64], budget: i64, source: &mut dyn FnMut() -> f64) -> Option<Vec<i64>> {
    let mut out = army.to_vec();
    let mut r = Checked::new(source);
    let mut money = budget - army_cost(&out);
    let roster = kg_roster();
    let mut round = 0;
    while out.len() < KG_MAX_UNITS && round < KG_AUTOFILL_ROUNDS {
        let mut list: Vec<&GambitUnit> = roster.iter().filter(|u| u.cost <= money).collect();
        if list.is_empty() {
            break;
        }
        let ranged_held = out.iter().filter(|&&id| roster_unit(id).is_some_and(|u| u.ranged)).count();
        if ranged_held < KG_AUTOFILL_RANGED && f32(next_double(&mut r).ok()?) < f32(KG_AUTOFILL_LEAN) {
            let ranged: Vec<&GambitUnit> = list.iter().copied().filter(|u| u.ranged).collect();
            if !ranged.is_empty() {
                list = ranged;
            }
        }
        let mut u = list[draw_below(list.len() as u64, &mut r).ok()? as usize];
        let v = list[draw_below(list.len() as u64, &mut r).ok()? as usize];
        if v.cost > u.cost {
            u = v;
        }
        out.push(u.id);
        money -= u.cost;
        round += 1;
    }
    Some(out)
}

// ── THE BOARD ────────────────────────────────────────────────────────────────────────────────────────────────────

/// `cellIndex(c, r)`: a cell's row-major index.
pub fn cell_index(c: i64, r: i64) -> i64 {
    r * KG_COLS + c
}
/// `inBounds(c, r)`.
pub fn in_bounds(c: i64, r: i64) -> bool {
    (0..KG_COLS).contains(&c) && (0..KG_ROWS).contains(&r)
}
/// `tileAt(tiles, c, r)`: the tile, or -1 off the board.
pub fn tile_at(tiles: &[i64], c: i64, r: i64) -> i64 {
    if in_bounds(c, r) {
        tiles.get(cell_index(c, r) as usize).copied().unwrap_or(-1)
    } else {
        -1
    }
}
/// `isPassable`: floor alone is walked.
pub fn is_passable(tiles: &[i64], c: i64, r: i64) -> bool {
    tile_at(tiles, c, r) == TILE_FLOOR
}
/// `blocksSight`: a wall or a pillar.
pub fn blocks_sight(tiles: &[i64], c: i64, r: i64) -> bool {
    let t = tile_at(tiles, c, r);
    t == TILE_WALL || t == TILE_PILLAR
}

const STEPS: [[i64; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

fn set_tile(tiles: &mut [i64], c: i64, r: i64, t: i64) {
    if (0..KG_COLS).contains(&c) && (KG_ZONE_TOP..=KG_ZONE_BOTTOM).contains(&r) {
        tiles[cell_index(c, r) as usize] = t;
        tiles[cell_index(KG_COLS - 1 - c, KG_ROWS - 1 - r) as usize] = t;
    }
}
fn place_wall_cell(tiles: &mut [i64], c: i64, r: i64) {
    if (1..=KG_COLS - 2).contains(&c)
        && (KG_ZONE_TOP..=KG_ZONE_BOTTOM).contains(&r)
        && tiles[cell_index(c, r) as usize] == TILE_FLOOR
    {
        set_tile(tiles, c, r, TILE_WALL);
    }
}
fn random_chunks(tiles: &mut [i64], count: i64, r: &mut Checked) -> Result<(), RandError> {
    for _ in 0..count {
        let c = rand(r, 1, 14)?;
        let row = rand(r, 3, 7)?;
        let shape = rand(r, 0, 5)?;
        place_wall_cell(tiles, c, row);
        match shape {
            1 => place_wall_cell(tiles, c + 1, row),
            2 => place_wall_cell(tiles, c, row + 1),
            3 => {
                place_wall_cell(tiles, c + 1, row);
                place_wall_cell(tiles, c, row + 1);
            }
            4 => {
                place_wall_cell(tiles, c - 1, row);
                place_wall_cell(tiles, c + 1, row);
            }
            _ => {}
        }
    }
    Ok(())
}

/// `pathMap(tiles, c, r)`: each cell's steps from (c, r) over floor, or `KG_UNREACHABLE`.
pub fn path_map(tiles: &[i64], c: i64, r: i64) -> Vec<i64> {
    let mut dist = vec![KG_UNREACHABLE; (KG_COLS * KG_ROWS) as usize];
    if !in_bounds(c, r) {
        return dist;
    }
    dist[cell_index(c, r) as usize] = 0;
    let mut queue = vec![(c, r)];
    let mut q = 0;
    while q < queue.len() {
        let (x, y) = queue[q];
        q += 1;
        for [dx, dy] in STEPS {
            let (nx, ny) = (x + dx, y + dy);
            if is_passable(tiles, nx, ny) && dist[cell_index(nx, ny) as usize] == KG_UNREACHABLE {
                dist[cell_index(nx, ny) as usize] = dist[cell_index(x, y) as usize] + 1;
                queue.push((nx, ny));
            }
        }
    }
    dist
}

/// `mapIsPlayable(tiles)`: the head's king cell reached from the foot's, and 97% of the floor with it (at float32).
pub fn map_is_playable(tiles: &[i64]) -> bool {
    let [kc, kr] = KG_KING_CELL;
    let dist = path_map(tiles, kc, kr);
    if dist[cell_index(kc, KG_ROWS - 1 - kr) as usize] >= KG_UNREACHABLE {
        return false;
    }
    let (mut floor, mut reached) = (0u32, 0u32);
    for (i, &t) in tiles.iter().enumerate() {
        if t != TILE_FLOOR {
            continue;
        }
        floor += 1;
        if dist.get(i).is_some_and(|&d| d < KG_UNREACHABLE) {
            reached += 1;
        }
    }
    f32(f64::from(reached)) >= f32(f32(f64::from(floor)) * f32(KG_PLAYABLE_SHARE))
}

/// `GambitHazard`: a hazard on the board, armed or a warning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GambitHazard {
    /// Its column.
    pub col: i64,
    /// Its row.
    pub row: i64,
    /// One of `KG_HAZARD_KINDS`.
    pub kind: String,
    /// Armed (bites), else a warning.
    pub active: bool,
}

/// `GambitPiece`: a piece on the board.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GambitPiece {
    /// Its number.
    pub id: i64,
    /// 0 the host's, 1 the guest's.
    pub side: i64,
    /// Its unit's mobile type.
    pub unit: i64,
    /// Whether it is its side's king.
    pub king: bool,
    /// Whether it shoots.
    pub ranged: bool,
    /// Its column.
    pub col: i64,
    /// Its row.
    pub row: i64,
    /// Its level.
    pub level: i64,
    /// Its health now.
    pub hp: i64,
    /// Its full health.
    #[serde(rename = "maxHp")]
    pub max_hp: i64,
    /// Its attack.
    pub atk: i64,
}

/// A game's end: the side that won, the side that fell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GambitOver {
    /// The winner.
    pub winner: i64,
    /// The fallen.
    pub fallen: i64,
}

/// `GambitState`: a game, plain data, as the relay sends it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GambitState {
    /// The layout's key.
    pub layout: String,
    /// The tiles, row-major.
    pub tiles: Vec<i64>,
    /// The hazards, in the order laid.
    pub hazards: Vec<GambitHazard>,
    /// The pieces, in their order.
    pub pieces: Vec<GambitPiece>,
    /// The side to act.
    pub turn: i64,
    /// Its actions left.
    pub actions: i64,
    /// The round.
    pub round: i64,
    /// Each side's potions.
    pub potions: [i64; 2],
    /// Whether the turn is ending (finishTurn due).
    pub ending: bool,
    /// The end, once decided.
    pub over: Option<GambitOver>,
}

/// `hazardAt(board, c, r)`: the first hazard on (c, r).
pub fn hazard_at(hazards: &[GambitHazard], c: i64, r: i64) -> Option<&GambitHazard> {
    hazards.iter().find(|h| h.col == c && h.row == r)
}
/// `warningsArmAt(round)`: the round at whose end the warnings standing in `round` arm.
pub fn warnings_arm_at(round: i64) -> i64 {
    round + ((KG_HAZARD_SPAWN_EVERY - ((round + 1) % KG_HAZARD_SPAWN_EVERY)) % KG_HAZARD_SPAWN_EVERY)
}
/// `pieceAt(board, c, r)`.
pub fn piece_at(pieces: &[GambitPiece], c: i64, r: i64) -> Option<&GambitPiece> {
    pieces.iter().find(|p| p.col == c && p.row == r)
}
/// `pieceById(board, id)`.
pub fn piece_by_id(pieces: &[GambitPiece], id: i64) -> Option<&GambitPiece> {
    pieces.iter().find(|p| p.id == id)
}
fn piece_by_id_f(pieces: &[GambitPiece], id: f64) -> Option<&GambitPiece> {
    pieces.iter().find(|p| p.id as f64 == id)
}

fn free_for_hazard(tiles: &[i64], hazards: &[GambitHazard], pieces: &[GambitPiece], c: i64, r: i64) -> bool {
    is_passable(tiles, c, r) && hazard_at(hazards, c, r).is_none() && piece_at(pieces, c, r).is_none()
}
fn spawn_hazard_pair(
    tiles: &[i64],
    hazards: &mut Vec<GambitHazard>,
    pieces: &[GambitPiece],
    active: bool,
    r: &mut Checked,
) -> Result<bool, RandError> {
    for _ in 0..KG_HAZARD_TRIES {
        let c = rand(r, 0, KG_COLS)?;
        let row = rand(r, KG_ZONE_TOP, KG_ZONE_BOTTOM + 1)?;
        let (mc, mr) = (KG_COLS - 1 - c, KG_ROWS - 1 - row);
        if (c != mc || row != mr)
            && free_for_hazard(tiles, hazards, pieces, c, row)
            && free_for_hazard(tiles, hazards, pieces, mc, mr)
        {
            let kind = KG_HAZARD_KINDS[rand(r, 0, KG_HAZARD_KINDS.len() as i64)? as usize].to_owned();
            hazards.push(GambitHazard { col: c, row, kind: kind.clone(), active });
            hazards.push(GambitHazard { col: mc, row: mr, kind, active });
            return Ok(true);
        }
    }
    Ok(false)
}

/// What `buildMap` answers: the tiles, the hazards, the layout's key.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GambitMap {
    /// The tiles.
    pub tiles: Vec<i64>,
    /// The starting hazards.
    pub hazards: Vec<GambitHazard>,
    /// The layout's key.
    pub layout: &'static str,
}

fn clear_tiles() -> Vec<i64> {
    vec![TILE_FLOOR; (KG_COLS * KG_ROWS) as usize]
}

/// `buildMap(rand32)`: up to `KG_MAP_TRIES` tries of a layout and its pairs, kept when playable; else the Open field.
/// The source is the checked one (`newGambit` hands it checked); a refusal is its throw.
pub fn build_map(r: &mut Checked) -> Result<GambitMap, RandError> {
    for _ in 0..KG_MAP_TRIES {
        let mut tiles = clear_tiles();
        let mut hazards = Vec::new();
        let which = rand(r, 0, KG_LAYOUTS.len() as i64)?;
        match which {
            0 => {
                for row in (3..=9).step_by(2) {
                    for c in (1..14).step_by(3) {
                        set_tile(&mut tiles, c, row, TILE_PILLAR);
                    }
                }
                random_chunks(&mut tiles, 2, r)?;
            }
            1 => {
                let k = rand(r, 1, 4)?;
                for c in 0..KG_COLS {
                    if c != k && c != 7 && c != 14 - k {
                        set_tile(&mut tiles, c, 5, TILE_WALL);
                    }
                }
                set_tile(&mut tiles, 5, 6, TILE_WALL);
                random_chunks(&mut tiles, 2, r)?;
            }
            2 => random_chunks(&mut tiles, 8, r)?,
            _ => {
                let k = rand(r, 2, 6)?;
                for c in 0..KG_COLS {
                    if c != k && c != 7 && c != 14 - k {
                        set_tile(&mut tiles, c, 6, TILE_WATER);
                    }
                }
                random_chunks(&mut tiles, 3, r)?;
            }
        }
        for _ in 0..KG_HAZARD_PAIRS_AT_START {
            spawn_hazard_pair(&tiles, &mut hazards, &[], true, r)?;
        }
        if map_is_playable(&tiles) {
            return Ok(GambitMap { tiles, hazards, layout: KG_LAYOUTS[which as usize].key });
        }
    }
    let tiles = clear_tiles();
    let mut hazards = Vec::new();
    for _ in 0..KG_HAZARD_PAIRS_AT_START {
        spawn_hazard_pair(&tiles, &mut hazards, &[], true, r)?;
    }
    Ok(GambitMap { tiles, hazards, layout: KG_OPEN_FIELD.key })
}

// ── THE DEPLOYMENT ───────────────────────────────────────────────────────────────────────────────────────────────

/// `KG_CENTER_OUT`: the columns from the middle outward, the lower side first.
pub fn kg_center_out() -> Vec<i64> {
    let mid = KG_KING_CELL[0];
    let mut out = vec![mid];
    for i in 1..KG_COLS {
        if mid - i >= 0 {
            out.push(mid - i);
        }
        if mid + i < KG_COLS {
            out.push(mid + i);
        }
    }
    out
}

fn place_army(pieces: &mut Vec<GambitPiece>, ids: &[i64], side: i64, next: &mut i64) {
    let [kc, kr] = KG_KING_CELL;
    let mut add = |pieces: &mut Vec<GambitPiece>, u: &GambitUnit, mut col: i64, mut row: i64| {
        if side == 1 {
            col = KG_COLS - 1 - col;
            row = KG_ROWS - 1 - row;
        }
        pieces.push(GambitPiece {
            id: *next,
            side,
            unit: u.id,
            king: u.king,
            ranged: u.ranged,
            col,
            row,
            level: u.level,
            hp: u.hp,
            max_hp: u.hp,
            atk: u.atk,
        });
        *next += 1;
    };
    add(pieces, &kg_kings()[side as usize], kc, kr);
    let (mut back, mut middle, mut front) = (Vec::new(), Vec::new(), Vec::new());
    for c in kg_center_out() {
        if c != kc {
            back.push((c, kr));
        }
        middle.push((c, kr - 1));
        front.push((c, kr - 2));
    }
    let (mut back, mut middle, mut front) = (back.into_iter(), middle.into_iter(), front.into_iter());
    let mut units: Vec<&GambitUnit> = ids.iter().filter_map(|&id| roster_unit(id)).collect();
    units.sort_by(|a, b| b.cost.cmp(&a.cost).then_with(|| a.id.cmp(&b.id)));
    for u in units {
        let slot = if u.ranged {
            back.next().or_else(|| front.next()).or_else(|| middle.next())
        } else {
            middle.next().or_else(|| front.next()).or_else(|| back.next())
        };
        if let Some((c, r)) = slot {
            add(pieces, u, c, r);
        }
    }
}

// ── A GAME ───────────────────────────────────────────────────────────────────────────────────────────────────────

fn int_list(v: &Value) -> Option<[i64; 2]> {
    let a = v.as_array()?;
    if a.len() != 2 {
        return None;
    }
    let x = js::int(a.first())?;
    let y = js::int(a.get(1))?;
    Some([x as i64, y as i64])
}

/// `newGambit({armies, rand32, potions, budgets})` over JSON values, or None where the law refuses: the board built
/// first, the host's army placed, then the guest's; the host moves first, two actions, round 1. `potions` and
/// `budgets` None stand for the JS's defaults.
pub fn new_gambit(
    armies: &Value,
    source: &mut dyn FnMut() -> f64,
    potions: Option<&Value>,
    budgets: Option<&Value>,
) -> Option<GambitState> {
    let sides = armies.as_array().filter(|a| a.len() == 2)?;
    let budgets = match budgets {
        None => [KG_POINT_BUDGET; 2],
        Some(b) => int_list(b).filter(|b| b.iter().all(|&x| (0..=KG_BUDGET_MAX).contains(&x)))?,
    };
    let potions = match potions {
        None => [KG_POTIONS_PER_SIDE; 2],
        Some(p) => int_list(p).filter(|p| p.iter().all(|&x| (0..=KG_POTIONS_MAX).contains(&x)))?,
    };
    if (0..2).any(|s| army_refusal(&sides[s], budgets[s]).is_some()) {
        return None;
    }
    let ids = |v: &Value| -> Vec<i64> {
        v.as_array().map_or(vec![], |a| a.iter().filter_map(Value::as_f64).map(|x| x as i64).collect())
    };
    let map = build_map(&mut Checked::new(source)).ok()?;
    let mut pieces = Vec::new();
    let mut next = 0;
    place_army(&mut pieces, &ids(&sides[0]), 0, &mut next);
    place_army(&mut pieces, &ids(&sides[1]), 1, &mut next);
    Some(GambitState {
        layout: map.layout.to_owned(),
        tiles: map.tiles,
        hazards: map.hazards,
        pieces,
        turn: 0,
        actions: KG_ACTIONS_PER_TURN,
        round: 1,
        potions,
        ending: false,
        over: None,
    })
}

/// `newGambit` for typed armies (each side's ids, potions and budget).
pub fn new_gambit_with(
    armies: [&[i64]; 2],
    source: &mut dyn FnMut() -> f64,
    potions: [i64; 2],
    budgets: [i64; 2],
) -> Option<GambitState> {
    new_gambit(
        &Value::from(vec![Value::from(armies[0].to_vec()), Value::from(armies[1].to_vec())]),
        source,
        Some(&Value::from(potions.to_vec())),
        Some(&Value::from(budgets.to_vec())),
    )
}

// ── WHAT A PIECE MAY DO ──────────────────────────────────────────────────────────────────────────────────────────

/// `distance`: Manhattan.
pub fn distance(c1: i64, r1: i64, c2: i64, r2: i64) -> i64 {
    (c1 - c2).abs() + (r1 - r2).abs()
}
/// `rangeOf(p)`.
pub fn range_of(p: &GambitPiece) -> i64 {
    if p.ranged {
        KG_RANGED_RANGE
    } else {
        1
    }
}
/// `roundDiv(num, den)`: num / den rounded half away from zero (den > 0).
pub fn round_div(num: i64, den: i64) -> i64 {
    if den == 0 {
        return 0;
    }
    let q = (2 * num.abs() + den) / (2 * den);
    if num >= 0 {
        q
    } else {
        -q
    }
}
/// `hasLineOfSight(tiles, c1, r1, c2, r2)`.
pub fn has_line_of_sight(tiles: &[i64], c1: i64, r1: i64, c2: i64, r2: i64) -> bool {
    let (dc, dr) = (c2 - c1, r2 - r1);
    let n = dc.abs().max(dr.abs()) * KG_SIGHT_SAMPLES;
    for i in 1..n {
        let c = c1 + round_div(dc * i, n);
        let r = r1 + round_div(dr * i, n);
        if (c != c1 || r != r1) && (c != c2 || r != r2) && blocks_sight(tiles, c, r) {
            return false;
        }
    }
    true
}
/// `targetInRange(board, p, col, row, target)` (InRange).
pub fn target_in_range(tiles: &[i64], p: &GambitPiece, col: i64, row: i64, target: &GambitPiece) -> bool {
    let d = distance(col, row, target.col, target.row);
    if d < 1 || d > range_of(p) {
        return false;
    }
    !(p.ranged && d > 1 && !has_line_of_sight(tiles, col, row, target.col, target.row))
}
/// `foesInRange(board, p)`: the other side's pieces `p` reaches, in the pieces' order.
pub fn foes_in_range<'a>(st: &'a GambitState, p: &GambitPiece) -> Vec<&'a GambitPiece> {
    st.pieces.iter().filter(|o| o.side != p.side && target_in_range(&st.tiles, p, p.col, p.row, o)).collect()
}

struct Walk {
    met: Vec<[i64; 2]>,
    from: HashMap<i64, i64>,
}
fn walk_from(st: &GambitState, p: &GambitPiece) -> Walk {
    let mut met = Vec::new();
    let start = cell_index(p.col, p.row);
    let mut steps = HashMap::from([(start, 0)]);
    let mut from = HashMap::from([(start, -1)]);
    let mut queue = vec![(p.col, p.row)];
    let mut q = 0;
    while q < queue.len() {
        let (x, y) = queue[q];
        q += 1;
        let d = steps.get(&cell_index(x, y)).copied().unwrap_or(0);
        if d >= KG_MOVE_RANGE {
            continue;
        }
        for [dx, dy] in STEPS {
            let (nx, ny) = (x + dx, y + dy);
            if is_passable(&st.tiles, nx, ny)
                && !steps.contains_key(&cell_index(nx, ny))
                && piece_at(&st.pieces, nx, ny).is_none()
            {
                steps.insert(cell_index(nx, ny), d + 1);
                from.insert(cell_index(nx, ny), cell_index(x, y));
                queue.push((nx, ny));
                met.push([nx, ny]);
            }
        }
    }
    Walk { met, from }
}

/// `reachable(board, p)` (GetReachable): the cells `p` may move to, in the order the walk meets them.
pub fn reachable(st: &GambitState, p: &GambitPiece) -> Vec<[i64; 2]> {
    walk_from(st, p).met
}

/// `reachPath(board, p, col, row)`: the walk's way from `p`'s cell to (col, row), or None where it does not reach.
pub fn reach_path(st: &GambitState, p: &GambitPiece, col: i64, row: i64) -> Option<Vec<[i64; 2]>> {
    let from = walk_from(st, p).from;
    let end = if in_bounds(col, row) { cell_index(col, row) } else { -1 };
    if end == cell_index(p.col, p.row) || !from.contains_key(&end) {
        return None;
    }
    let mut path = Vec::new();
    let mut i = end;
    while i != -1 {
        path.insert(0, [i % KG_COLS, i / KG_COLS]);
        i = from.get(&i).copied().unwrap_or(-1);
    }
    Some(path)
}

/// `blowRoll(atk, u)`: attack x (0.8 + 0.4 x u) at float32, rounded by RoundToInt, at least 1.
pub fn blow_roll(atk: i64, u: f64) -> i64 {
    let m = f32(f32(KG_BLOW_LOW) + f32(f32(u) * f32(KG_BLOW_SPREAD)));
    round_to_int(f32(f32(atk as f64) * m)).max(1.0) as i64
}

/// A command, as the law reads it (`{type: 'move', piece, col, row}` and the rest).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum GambitCmd {
    /// A move to (col, row).
    Move {
        /// The piece.
        piece: i64,
        /// The column.
        col: i64,
        /// The row.
        row: i64,
    },
    /// A blow at `target`.
    Attack {
        /// The piece.
        piece: i64,
        /// The foe.
        target: i64,
    },
    /// A potion for `piece`.
    Potion {
        /// The piece.
        piece: i64,
    },
    /// End turn.
    End,
}

impl GambitCmd {
    /// The command as the wire and `gambitAct` read it.
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

/// `gambitRefusal(state, side, cmd)` (IsLegal): why side `side` may not give `cmd` now, or None.
pub fn gambit_refusal(state: Option<&GambitState>, side: i64, cmd: &Value) -> Option<&'static str> {
    let st = match state {
        Some(s) if s.over.is_none() => s,
        _ => return Some("over"),
    };
    if side != 0 && side != 1 {
        return Some("side");
    }
    let Some(kind) = js::string(js::get(cmd, "type")).filter(|t| KG_COMMANDS.contains(t)) else {
        return Some("shape");
    };
    if st.ending || st.actions <= 0 {
        return Some("ending");
    }
    if side != st.turn {
        return Some("turn");
    }
    if kind == "end" {
        return None;
    }
    let Some(piece) = js::int(js::get(cmd, "piece")) else { return Some("shape") };
    let p = match piece_by_id_f(&st.pieces, piece) {
        Some(p) if p.side == side => p,
        _ => return Some("piece"),
    };
    if kind == "move" {
        let (Some(col), Some(row)) = (js::int(js::get(cmd, "col")), js::int(js::get(cmd, "row"))) else {
            return Some("shape");
        };
        return if reachable(st, p).iter().any(|&[c, r]| c as f64 == col && r as f64 == row) {
            None
        } else {
            Some("cell")
        };
    }
    if kind == "attack" {
        let Some(target) = js::int(js::get(cmd, "target")) else { return Some("shape") };
        let t = match piece_by_id_f(&st.pieces, target) {
            Some(t) if t.side != side => t,
            _ => return Some("target"),
        };
        return if target_in_range(&st.tiles, p, p.col, p.row, t) { None } else { Some("range") };
    }
    if p.hp >= p.max_hp {
        return Some("full");
    }
    if st.potions[side as usize] > 0 {
        None
    } else {
        Some("potions")
    }
}

/// An event the law made (`{t: 'move', ...}` and the rest).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum GambitEvent {
    /// A piece moved.
    Move {
        /// The side.
        side: i64,
        /// The piece.
        piece: i64,
        /// From.
        from: [i64; 2],
        /// To.
        to: [i64; 2],
    },
    /// A blow (`shot` a ranged blow past 1).
    Attack {
        /// The side.
        side: i64,
        /// The striker.
        piece: i64,
        /// The struck.
        target: i64,
        /// The damage.
        damage: i64,
        /// Whether it fell.
        killed: bool,
        /// Whether it was a bolt.
        shot: bool,
    },
    /// A potion drunk.
    Potion {
        /// The side.
        side: i64,
        /// The piece.
        piece: i64,
        /// The health it gave.
        healed: i64,
    },
    /// End turn.
    End {
        /// The side.
        side: i64,
    },
    /// The game decided.
    Over {
        /// The winner.
        winner: i64,
        /// The fallen.
        fallen: i64,
    },
    /// A hazard's bite.
    Hazard {
        /// The side.
        side: i64,
        /// The piece.
        piece: i64,
        /// The kind.
        kind: String,
        /// The damage.
        damage: i64,
        /// Whether it fell.
        killed: bool,
    },
    /// Warnings armed.
    Armed {
        /// Their cells.
        cells: Vec<[i64; 2]>,
    },
    /// A new warning pair.
    Warning {
        /// Its kind.
        kind: String,
        /// Its two cells.
        cells: Vec<[i64; 2]>,
    },
    /// The next side's turn.
    Turn {
        /// The side.
        side: i64,
        /// The round.
        round: i64,
    },
}

/// What a step answers: a new state and its events, or the refusal word.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// The law refused; nothing changed.
    Refused(&'static str),
    /// The law took it.
    Taken {
        /// The new state.
        state: GambitState,
        /// Its events.
        events: Vec<GambitEvent>,
    },
}

fn check_over(st: &mut GambitState, events: &mut Vec<GambitEvent>) -> bool {
    if st.over.is_some() {
        return true;
    }
    let (mut king, mut any) = ([false; 2], [false; 2]);
    for p in &st.pieces {
        let s = (p.side == 1) as usize;
        any[s] = true;
        if p.king {
            king[s] = true;
        }
    }
    let fallen = if !king[1] || !any[1] {
        1
    } else if !king[0] || !any[0] {
        0
    } else {
        return false;
    };
    st.over = Some(GambitOver { winner: 1 - fallen, fallen });
    st.ending = false;
    events.push(GambitEvent::Over { winner: 1 - fallen, fallen });
    true
}

/// `gambitAct(state, side, cmd, rand32)`: a command applied, or the refusal ('rand' for a source that is not one).
/// An attack draws its blow's one roll from `rand32`.
// CLIENT-DECIDES: offline (a regular's table) the blow's roll and so the game's winner and its stake.
pub fn gambit_act(state: &GambitState, side: i64, cmd: &Value, rand32: &mut dyn FnMut() -> f64) -> Step {
    if let Some(no) = gambit_refusal(Some(state), side, cmd) {
        return Step::Refused(no);
    }
    let kind = js::string(js::get(cmd, "type")).unwrap_or("end");
    let mut events = Vec::new();
    let mut u = 0.0;
    if kind == "attack" {
        match next_double(&mut Checked::new(rand32)) {
            Ok(x) => u = x,
            Err(_) => return Step::Refused("rand"),
        }
    }
    let mut st = state.clone();
    if kind == "end" {
        st.actions = 0;
        st.ending = true;
        events.push(GambitEvent::End { side });
        return Step::Taken { state: st, events };
    }
    let at = |k: &str| js::int(js::get(cmd, k)).unwrap_or(-1.0) as i64;
    let Some(pi) = st.pieces.iter().position(|p| p.id == at("piece")) else {
        return Step::Refused("piece");
    };
    match kind {
        "move" => {
            let p = &mut st.pieces[pi];
            let from = [p.col, p.row];
            p.col = at("col");
            p.row = at("row");
            events.push(GambitEvent::Move { side, piece: p.id, from, to: [p.col, p.row] });
        }
        "attack" => {
            let Some(ti) = st.pieces.iter().position(|p| p.id == at("target")) else {
                return Step::Refused("target");
            };
            let p = st.pieces[pi].clone();
            let damage = blow_roll(p.atk, u);
            let t = &mut st.pieces[ti];
            t.hp -= damage;
            let killed = t.hp <= 0;
            events.push(GambitEvent::Attack {
                side,
                piece: p.id,
                target: t.id,
                damage,
                killed,
                shot: p.ranged && distance(p.col, p.row, t.col, t.row) > 1,
            });
            if killed {
                st.pieces.remove(ti);
            }
            check_over(&mut st, &mut events);
        }
        _ => {
            st.potions[side as usize] -= 1;
            let p = &mut st.pieces[pi];
            let healed = KG_POTION_HEAL.min(p.max_hp - p.hp);
            p.hp += healed;
            events.push(GambitEvent::Potion { side, piece: p.id, healed });
        }
    }
    st.actions -= 1;
    if st.over.is_none() && st.actions <= 0 {
        st.ending = true;
    }
    Step::Taken { state: st, events }
}

/// `finishTurn(state, rand32)` (FinishTurn), only while a turn is ending: the side that moved takes its hazards; after
/// the guest's turn the round counts on and every second round the hazards tick; then the other side's turn.
// CLIENT-DECIDES: offline the hazards' new warnings, and so their bites.
pub fn finish_turn(state: &GambitState, rand32: &mut dyn FnMut() -> f64) -> Step {
    if state.over.is_some() {
        return Step::Refused("over");
    }
    if !state.ending {
        return Step::Refused("ending");
    }
    let mut st = state.clone();
    let mut events = Vec::new();
    st.ending = false;
    let side = st.turn;
    let order: Vec<i64> = st.pieces.iter().filter(|p| p.side == side).map(|p| p.id).collect();
    for id in order {
        let Some(pi) = st.pieces.iter().position(|p| p.id == id) else { continue };
        let (c, r) = (st.pieces[pi].col, st.pieces[pi].row);
        let Some(h) = hazard_at(&st.hazards, c, r).filter(|h| h.active).cloned() else { continue };
        let damage = hazard_damage(&h.kind);
        let p = &mut st.pieces[pi];
        p.hp -= damage;
        let killed = p.hp <= 0;
        events.push(GambitEvent::Hazard { side, piece: p.id, kind: h.kind, damage, killed });
        if killed {
            st.pieces.remove(pi);
        }
        if check_over(&mut st, &mut events) {
            return Step::Taken { state: st, events };
        }
    }
    if side == 1 {
        st.round += 1;
        if st.round % KG_HAZARD_SPAWN_EVERY == 0 {
            let armed: Vec<[i64; 2]> = st.hazards.iter().filter(|h| !h.active).map(|h| [h.col, h.row]).collect();
            for h in &mut st.hazards {
                h.active = true;
            }
            if !armed.is_empty() {
                events.push(GambitEvent::Armed { cells: armed });
            }
            if st.hazards.len() + 2 <= KG_MAX_HAZARDS {
                let laid =
                    match spawn_hazard_pair(&st.tiles, &mut st.hazards, &st.pieces, false, &mut Checked::new(rand32)) {
                        Ok(l) => l,
                        Err(_) => return Step::Refused("rand"),
                    };
                if laid {
                    let n = st.hazards.len();
                    let (a, b) = (&st.hazards[n - 2], &st.hazards[n - 1]);
                    events.push(GambitEvent::Warning {
                        kind: a.kind.clone(),
                        cells: vec![[a.col, a.row], [b.col, b.row]],
                    });
                }
            }
        }
    }
    st.turn = 1 - side;
    st.actions = KG_ACTIONS_PER_TURN;
    events.push(GambitEvent::Turn { side: st.turn, round: st.round });
    Step::Taken { state: st, events }
}
