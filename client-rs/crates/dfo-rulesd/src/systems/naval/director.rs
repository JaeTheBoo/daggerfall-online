//! `src/systems/naval/navalDirector.js`: the sea's traffic - which ships come over the horizon, where they stand and
//! when they sail out of the world. Pure: the host hands where the players are, what is water (a closure) and what the
//! sea already holds, and gets back a ship to launch and the ships to let go.
//!
//! The client decides here: every spawn's class, faction, hold tier (by `deep`), pair and relief is rolled on the
//! page off its own seed and `random`. Listed under CLIENT-DECIDES; the server would need the waters, the players'
//! places and the open-water test to roll them itself.

use dfo_motor::jsmath::{atan2, cos, floor, hypot2, max, min, sin};
use dfo_rulesc::systems::naval::ether_ships::{ether_faction_weights, LEGEND_CHANCE, LEGEND_SALT};
use dfo_sea::captain::{class_power, odds, ShipClass, SHIP_CLASSES, WARY_ODDS};
use dfo_sea::js::Mulberry32;
use dfo_sea::tables::HULL_VARIANT_COUNTS;
use dfo_worldrules::js::hash32;
use serde::Serialize;
use serde_json::Value;

use crate::js::to_int32;

const PI: f64 = std::f64::consts::PI;

/// How many ships the density keeps at sea near a player (`DENSITY`), in key order.
pub const DENSITY: [(&str, f64); 4] = [("off", 0.0), ("few", 1.0), ("some", 2.0), ("many", 4.0)];
pub const SPAWN_RING: [f64; 2] = [650.0, 1000.0];
pub const SPAWN_CLEAR: f64 = 450.0;
pub const DESPAWN_BEYOND: f64 = 1900.0;
pub const SPAWN_EVERY: [f64; 2] = [60.0, 140.0];
pub const FIRST_ROLL_S: f64 = 30.0;
pub const SHIP_SPAWN_CHANCE: f64 = 0.8;
/// The open bay's faction weights, in key order.
pub const FACTION_WEIGHTS: [(&str, f64); 3] = [("pirate", 30.0), ("merchant", 45.0), ("navy", 25.0)];
pub const PORT_PIXELS: f64 = 3.0;
pub const PORT_MERCHANT: f64 = 30.0;
pub const PORT_NAVY: f64 = 15.0;
pub const PORT_PIRATE_K: f64 = 0.5;
pub const RELIEF_WAIT_S: f64 = 20.0;
pub const RELIEF_CHANCE: f64 = 0.7;
pub const HUNTER_AT: f64 = 50.0;
pub const HUNTER_WEIGHT: f64 = 45.0;
pub const SPAWN_TRIES: usize = 10;
pub const ENCOUNTER_CHANCE: f64 = 0.3;
pub const ENCOUNTERS: [(&str, f64); 2] = [("plunder", 60.0), ("patrol", 40.0)];
pub const ENCOUNTER_GAP: [f64; 2] = [140.0, 220.0];
pub const ENCOUNTER_SALT: u32 = 0x3ea7_f1a5;
pub const RELIEF_SALT: u32 = 0x2e_11ef;
pub const DEEP_PX: f64 = 12.0;
pub const DEEP_PIRATE_K: f64 = 1.8;
pub const DEEP_TRADE_K: f64 = 0.5;
pub const DEEP_LEVEL: f64 = 3.0;
pub const DEEP_BOLD: f64 = 0.5;
pub const DEEP_TIER: f64 = 2.0;
pub const SEED_SALT: u32 = 0x5ea;
/// `navalShips.js` HULL.LargeBoat: the one hull with variants drawn.
const LARGE_BOAT: i64 = 1;

/// Each class's `minLevel` and `weight` (`navalShips.js` SHIP_CLASSES), in dfo-sea's SHIP_CLASSES order.
pub const CLASS_DRAW: [(f64, f64); 17] = [
    (1.0, 5.0),
    (4.0, 4.0),
    (7.0, 2.0),
    (9.0, 1.0),
    (1.0, 5.0),
    (3.0, 3.0),
    (5.0, 2.0),
    (1.0, 3.0),
    (6.0, 2.0),
    (999.0, 0.0),
    (999.0, 0.0),
    (999.0, 0.0),
    (999.0, 0.0),
    (999.0, 0.0),
    (999.0, 0.0),
    (999.0, 0.0),
    (999.0, 0.0),
];

/// Whether a class is a fishing boat (`fisher`): the two skiffs at the table's end.
pub fn is_fisher(id: &str) -> bool {
    id == "fishingSkiff" || id == "fishingSmack"
}

fn classes() -> impl Iterator<Item = (&'static ShipClass, f64, f64)> {
    SHIP_CLASSES.iter().zip(CLASS_DRAW).map(|(c, (lv, w))| (c, lv, w))
}

/// `encounterRng(seed)`: the pair's stream off a spawn's seed.
pub fn encounter_rng(seed: f64) -> Mulberry32 {
    Mulberry32::new(crate::js::to_uint32(seed) ^ ENCOUNTER_SALT)
}

/// `classFor(faction, level, r)`: the class a spawn sails - every class of the faction the level has reached, by
/// weight; a level below every class's gets the faction's first. None for a faction no class sails.
pub fn class_for(faction: &str, level: f64, r: f64) -> Option<&'static ShipClass> {
    let lv = max(1.0, f64::from(to_int32(level)));
    let mut list: Vec<(&ShipClass, f64)> =
        classes().filter(|(c, m, _)| c.faction == faction && *m <= lv).map(|(c, _, w)| (c, w)).collect();
    if list.is_empty() {
        list = classes().filter(|(c, _, _)| c.faction == faction).take(1).map(|(c, _, w)| (c, w)).collect();
    }
    let total: f64 = list.iter().fold(0.0, |s, (_, w)| s + w);
    let mut x = max(0.0, min(0.999_999, r)) * total;
    for (c, w) in &list {
        x -= w;
        if x < 0.0 {
            return Some(c);
        }
    }
    list.last().map(|(c, _)| *c)
}

/// An encounter's two ships.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pair {
    pub hunter: &'static ShipClass,
    pub quarry: &'static ShipClass,
}

/// `encounterClasses(kind, level, r)`: `plunder` a pirate (never the flagship) on a merchantman she outguns WARY_ODDS
/// to one; `patrol` a navy ship on a pirate. None where the level offers no such pair.
pub fn encounter_classes(kind: &str, level: f64, r: &mut dyn FnMut() -> f64) -> Option<Pair> {
    let lv = max(1.0, f64::from(to_int32(level)));
    let pirates: Vec<(&ShipClass, f64)> = classes()
        .filter(|(c, m, _)| c.faction == "pirate" && !c.flagship && *m <= lv)
        .map(|(c, _, w)| (c, w))
        .collect();
    fn pick(list: &[(&'static ShipClass, f64)], r: &mut dyn FnMut() -> f64) -> Option<&'static ShipClass> {
        let total: f64 = list.iter().fold(0.0, |s, (_, w)| s + w);
        let mut x = r() * total;
        for (c, w) in list {
            x -= w;
            if x < 0.0 {
                return Some(*c);
            }
        }
        list.last().map(|(c, _)| *c)
    }
    if kind == "patrol" {
        let navy = class_for("navy", lv, r());
        let pirate = if pirates.is_empty() { None } else { pick(&pirates, r) };
        return Some(Pair { hunter: navy?, quarry: pirate? });
    }
    let pirate = if pirates.is_empty() { None } else { pick(&pirates, r) }?;
    let power = class_power(pirate);
    let prey: Vec<(&ShipClass, f64)> = classes()
        .filter(|(c, m, _)| c.faction == "merchant" && *m <= lv && odds(&power, &class_power(c)) >= WARY_ODDS)
        .map(|(c, _, w)| (c, w))
        .collect();
    let merchant = if prey.is_empty() { None } else { pick(&prey, r) }?;
    Some(Pair { hunter: pirate, quarry: merchant })
}

/// `weightedPick(weights, r)`: a weighted pick of a key (weights in key order) with a draw in [0, 1).
pub fn weighted_pick<'a>(weights: &[(&'a str, f64)], r: f64) -> Option<&'a str> {
    let keys: Vec<&(&str, f64)> = weights.iter().filter(|(_, w)| *w > 0.0).collect();
    let total: f64 = keys.iter().fold(0.0, |s, (_, w)| s + w);
    let mut x = max(0.0, min(0.999_999, r)) * total;
    for (k, w) in &keys {
        x -= w;
        if x < 0.0 {
            return Some(k);
        }
    }
    keys.last().map(|(k, _)| *k)
}

/// `factionWeights({ nearPort, notoriety, deep })`: pirate, merchant and navy, in that order.
pub fn faction_weights(near_port: bool, notoriety: f64, deep: bool) -> [(&'static str, f64); 3] {
    let [(_, mut p), (_, mut m), (_, mut n)] = FACTION_WEIGHTS;
    if near_port {
        m += PORT_MERCHANT;
        n += PORT_NAVY;
        p *= PORT_PIRATE_K;
    } else if deep {
        p *= DEEP_PIRATE_K;
        m *= DEEP_TRADE_K;
        n *= DEEP_TRADE_K;
    }
    if notoriety >= HUNTER_AT {
        n += HUNTER_WEIGHT;
    }
    [("pirate", p), ("merchant", m), ("navy", n)]
}

/// A ship of the host's, as the director reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct SeaShip {
    pub id: Value,
    pub pos: [f64; 3],
    pub class_id: String,
    pub engaged: bool,
    /// Only `Some(false)` fills no berth (a prize, a hulk, a ship going down).
    pub afloat: Option<bool>,
    pub theirs: bool,
    pub berthed: bool,
}

/// The sea's entry for a ship, the parts `directorShips` reads.
#[derive(Debug, Clone, PartialEq)]
pub struct SeaEntry {
    /// Her class is a fishing boat's.
    pub fisher_class: bool,
    /// She is a port's fleet's boat (`fisher`).
    pub fisher: bool,
    /// Her target's id.
    pub target: Option<Value>,
}

/// `directorShips(ships, entryOf)`: a port's boats berthed (and kept while mine); a ship an engaged ship of mine
/// targets is in a fight.
pub fn director_ships(ships: &mut [SeaShip], entry_of: &dyn Fn(&Value) -> Option<SeaEntry>) {
    for x in ships.iter_mut() {
        if let Some(f) = entry_of(&x.id).filter(|f| f.fisher_class) {
            x.berthed = true;
            x.engaged = x.engaged || (f.fisher && !x.theirs);
        }
    }
    let chased: Vec<Option<Value>> = ships
        .iter()
        .filter(|y| y.engaged && !y.theirs && !entry_of(&y.id).is_some_and(|e| e.fisher_class))
        .map(|y| entry_of(&y.id).and_then(|e| e.target))
        .collect();
    for x in ships.iter_mut() {
        if !x.theirs && chased.iter().any(|c| c.as_ref() == Some(&x.id)) {
            x.engaged = true;
        }
    }
}

/// `trafficSeconds(dt, real, lastReal)`: the seconds a roll's wait spends - the real clock's when it is handed (NaN
/// for none), else the step's own `dt`. Never negative.
pub fn traffic_seconds(dt: f64, real: f64, last_real: f64) -> f64 {
    if !real.is_finite() {
        let d = if dt.is_nan() { 0.0 } else { dt };
        return max(0.0, d);
    }
    if last_real.is_finite() {
        max(0.0, real - last_real)
    } else {
        0.0
    }
}

/// `watersOf({ nearPort, portPx })`: 'coastal' near a port, 'deep' DEEP_PX and more from every port (NaN: none
/// known), else 'open'.
pub fn waters_of(near_port: bool, port_px: f64) -> &'static str {
    if near_port {
        "coastal"
    } else if port_px.is_finite() && port_px >= DEEP_PX {
        "deep"
    } else {
        "open"
    }
}

/// `seedBaseOf(px, py, day, salt)`: the seed base of a pixel on a day.
pub fn seed_base_of(px: f64, py: f64, day: f64, salt: f64) -> u32 {
    let i = |v: f64| f64::from(to_int32(v));
    hash32(&[i(px), i(py), i(day), salt])
}

/// The waters past the Veil: the band (its id, level and pirate scale) and the legend whose haunt they are.
#[derive(Debug, Clone, PartialEq)]
pub struct Ether {
    pub band_id: String,
    pub band_level: Option<f64>,
    pub band_pirate: Option<f64>,
    /// The legend's id and class id.
    pub legend: Option<(String, String)>,
}

/// What a step reads (`ctx`).
pub struct DirectorCtx<'a> {
    /// The density's count (NaN or absent: 0).
    pub density: f64,
    pub player: [f64; 3],
    /// Every player the host places (itself included); empty: the player alone.
    pub players: Vec<[f64; 3]>,
    pub level: Option<f64>,
    pub ships: Vec<SeaShip>,
    pub is_open_water: &'a dyn Fn(f64, f64, i64) -> bool,
    pub near_port: bool,
    pub deep: bool,
    pub notoriety: f64,
    pub seed_base: f64,
    pub sea_y: Option<f64>,
    pub distress: Option<[f64; 3]>,
    pub relieving: bool,
    pub relief_sure: bool,
    pub ether: Option<Ether>,
    /// The legends at sea (any range, any stander's).
    pub legends: Vec<String>,
    /// The host's real clock (s), NaN for none.
    pub real: f64,
}

/// A ship to launch.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipSpec {
    pub seed: u32,
    pub class_id: &'static str,
    pub variant: f64,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub hunter: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encounter: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<Box<ShipSpec>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relief: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deep: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ether: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legend: Option<String>,
}

impl ShipSpec {
    fn new(seed: u32, cls: &ShipClass, variant: f64, pos: [f64; 3], yaw: f64) -> Self {
        ShipSpec {
            seed,
            class_id: cls.id,
            variant,
            pos,
            yaw,
            hunter: false,
            encounter: None,
            company: None,
            relief: None,
            deep: None,
            ether: None,
            legend: None,
        }
    }
}

/// A step's answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    pub spawn: Option<ShipSpec>,
    pub despawn: Vec<Value>,
}

/// `createNavalDirector`: the roll's wait, the spawn count and the real clock's last reading.
#[derive(Debug, Clone, PartialEq)]
pub struct NavalDirector {
    wait: f64,
    count: f64,
    last_real: f64,
}

impl Default for NavalDirector {
    fn default() -> Self {
        NavalDirector { wait: FIRST_ROLL_S, count: 0.0, last_real: f64::NAN }
    }
}

fn variant_of(cls: &ShipClass, r: &mut dyn FnMut() -> f64) -> f64 {
    let n = usize::try_from(cls.hull).ok().and_then(|h| HULL_VARIANT_COUNTS.get(h)).copied().unwrap_or(0);
    if cls.hull == LARGE_BOAT && n > 0 {
        floor(r() * f64::from(n))
    } else {
        0.0
    }
}

fn ring_pos(at: [f64; 3], y: f64, r: &mut dyn FnMut() -> f64) -> [f64; 3] {
    let a = r() * PI * 2.0;
    let d = SPAWN_RING[0] + r() * (SPAWN_RING[1] - SPAWN_RING[0]);
    [at[0] + sin(a) * d, y, at[2] + cos(a) * d]
}

impl NavalDirector {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn count(&self) -> f64 {
        self.count
    }
    /// `count = n`: never negative, a whole number.
    pub fn set_count(&mut self, n: f64) {
        self.count = max(0.0, f64::from(to_int32(n)));
    }
    /// The water was left, or a transition: the next roll waits its first wait again.
    pub fn reset(&mut self) {
        self.wait = FIRST_ROLL_S;
        self.last_real = f64::NAN;
    }
    fn next_seed(&mut self, seed_base: f64) -> u32 {
        let s = hash32(&[f64::from(crate::js::to_uint32(seed_base)), self.count]);
        self.count += 1.0;
        s
    }

    fn encounter_spawn(
        &mut self,
        seed: u32,
        ctx: &DirectorCtx,
        nearest: &dyn Fn([f64; 3]) -> f64,
    ) -> Option<ShipSpec> {
        let mut rng = encounter_rng(f64::from(seed));
        let mut r = move || rng.next_f64();
        if !(r() < ENCOUNTER_CHANCE) {
            return None;
        }
        let drawn = weighted_pick(&ENCOUNTERS, r());
        let kind = if ctx.ether.is_some() { Some("plunder") } else { drawn };
        let deep = ctx.ether.is_none() && !ctx.near_port && ctx.deep;
        let lv = ctx.level.unwrap_or(1.0)
            + if deep { DEEP_LEVEL } else { 0.0 }
            + ctx.ether.as_ref().and_then(|e| e.band_level).unwrap_or(0.0);
        let kind = kind.unwrap_or("");
        let pair = encounter_classes(kind, lv, &mut r)?;
        let kind: &'static str = if kind == "patrol" { "patrol" } else { "plunder" };
        for _ in 0..SPAWN_TRIES {
            let player = ctx.player;
            let mid = ring_pos(player, ctx.sea_y.unwrap_or(player[1]), &mut r);
            let to_player = atan2(player[0] - mid[0], player[2] - mid[2]);
            let yaw = to_player + (if r() < 0.5 { 1.0 } else { -1.0 }) * (0.6 + r() * 0.9);
            let gap = ENCOUNTER_GAP[0] + r() * (ENCOUNTER_GAP[1] - ENCOUNTER_GAP[0]);
            let along = |k: f64| [mid[0] + sin(yaw) * gap * k, mid[1], mid[2] + cos(yaw) * gap * k];
            let (hunter_pos, quarry_pos) = (along(-0.5), along(0.5));
            if nearest(hunter_pos) < SPAWN_CLEAR || nearest(quarry_pos) < SPAWN_CLEAR {
                continue;
            }
            if !(ctx.is_open_water)(hunter_pos[0], hunter_pos[2], pair.hunter.hull)
                || !(ctx.is_open_water)(quarry_pos[0], quarry_pos[2], pair.quarry.hull)
            {
                continue;
            }
            let mut company = ShipSpec::new(
                self.next_seed(ctx.seed_base),
                pair.quarry,
                variant_of(pair.quarry, &mut r),
                quarry_pos,
                yaw,
            );
            let mut spec = ShipSpec::new(seed, pair.hunter, variant_of(pair.hunter, &mut r), hunter_pos, yaw);
            for s in [&mut company, &mut spec] {
                if let Some(e) = &ctx.ether {
                    s.ether = Some(e.band_id.clone());
                } else if deep {
                    s.deep = Some(true);
                }
            }
            spec.encounter = Some(kind);
            spec.company = Some(Box::new(company));
            return Some(spec);
        }
        None
    }

    fn relief_spawn(
        &self,
        seed: u32,
        ctx: &DirectorCtx,
        nearest: &dyn Fn([f64; 3]) -> f64,
        at: [f64; 3],
    ) -> Option<ShipSpec> {
        let mut rng = Mulberry32::new(seed ^ RELIEF_SALT);
        let mut r = move || rng.next_f64();
        let roll = r();
        if !ctx.relief_sure && !(roll < RELIEF_CHANCE) {
            return None;
        }
        let cls = class_for("navy", ctx.level.unwrap_or(1.0), r())?;
        for _ in 0..SPAWN_TRIES {
            let pos = ring_pos(at, ctx.sea_y.unwrap_or(at[1]), &mut r);
            if nearest(pos) < SPAWN_CLEAR || !(ctx.is_open_water)(pos[0], pos[2], cls.hull) {
                continue;
            }
            let variant = variant_of(cls, &mut r);
            let mut spec = ShipSpec::new(seed, cls, variant, pos, atan2(at[0] - pos[0], at[2] - pos[2]));
            spec.relief = Some(true);
            return Some(spec);
        }
        None
    }

    fn legend_spawn(&self, seed: u32, ctx: &DirectorCtx, nearest: &dyn Fn([f64; 3]) -> f64) -> Option<ShipSpec> {
        let ether = ctx.ether.as_ref()?;
        let (legend_id, class_id) = ether.legend.as_ref()?;
        if class_id.is_empty()
            || ctx.near_port
            || !ctx.legends.is_empty()
            || ctx.ships.iter().any(|s| &s.class_id == class_id)
        {
            return None;
        }
        let mut rng = Mulberry32::new(seed ^ LEGEND_SALT as u32);
        let mut r = move || rng.next_f64();
        if !(r() < LEGEND_CHANCE) {
            return None;
        }
        let cls = SHIP_CLASSES.iter().find(|c| c.id == class_id)?;
        let player = ctx.player;
        for _ in 0..SPAWN_TRIES {
            let pos = ring_pos(player, ctx.sea_y.unwrap_or(player[1]), &mut r);
            if nearest(pos) < SPAWN_CLEAR || !(ctx.is_open_water)(pos[0], pos[2], cls.hull) {
                continue;
            }
            let mut spec = ShipSpec::new(seed, cls, 0.0, pos, atan2(player[0] - pos[0], player[2] - pos[2]));
            spec.ether = Some(ether.band_id.clone());
            spec.legend = Some(legend_id.clone());
            return Some(spec);
        }
        None
    }

    /// `step(dt, ctx)`: the ships to let go, and a ship to launch when the roll's wait is spent. `random` is the
    /// director's own die (the roll's wait and its chance).
    pub fn step(&mut self, dt: f64, ctx: &DirectorCtx, random: &mut dyn FnMut() -> f64) -> Step {
        let mut out = Step { spawn: None, despawn: Vec::new() };
        let spent = traffic_seconds(dt, ctx.real, self.last_real);
        self.last_real = if ctx.real.is_finite() { ctx.real } else { f64::NAN };
        let players: Vec<[f64; 3]> = if ctx.players.is_empty() { vec![ctx.player] } else { ctx.players.clone() };
        let nearest = move |p: [f64; 3]| {
            players.iter().fold(f64::INFINITY, |m, q| min(m, hypot2(p[0] - q[0], p[2] - q[2])))
        };
        for s in &ctx.ships {
            if !s.engaged && !s.theirs && nearest(s.pos) > DESPAWN_BEYOND {
                out.despawn.push(s.id.clone());
            }
        }
        let density = if ctx.density.is_nan() { 0.0 } else { ctx.density };
        if !(density > 0.0) {
            return out;
        }
        let distress = if !ctx.relieving && ctx.ether.is_none() { ctx.distress } else { None };
        if distress.is_some() {
            self.wait = min(self.wait, RELIEF_WAIT_S);
        }
        self.wait -= spent;
        if self.wait > 0.0 {
            return out;
        }
        self.wait = SPAWN_EVERY[0] + random() * (SPAWN_EVERY[1] - SPAWN_EVERY[0]);
        let alive = ctx
            .ships
            .iter()
            .filter(|s| !out.despawn.contains(&s.id) && s.afloat != Some(false) && !s.berthed)
            .count() as f64;
        if alive >= density + if distress.is_some() { 1.0 } else { 0.0 } || random() >= SHIP_SPAWN_CHANCE {
            return out;
        }
        let seed = self.next_seed(ctx.seed_base);
        if let Some(at) = distress {
            out.spawn = self.relief_spawn(seed, ctx, &nearest, at);
            return out;
        }
        if ctx.ether.is_some() {
            if let Some(legend) = self.legend_spawn(seed, ctx, &nearest) {
                out.spawn = Some(legend);
                return out;
            }
        }
        if alive + 2.0 <= density {
            if let Some(pair) = self.encounter_spawn(seed, ctx, &nearest) {
                out.spawn = Some(pair);
                return out;
            }
        }
        let mut rng = Mulberry32::new(seed);
        let mut r = move || rng.next_f64();
        let ether = ctx.ether.as_ref();
        let deep = ether.is_none() && !ctx.near_port && ctx.deep;
        let faction = match ether {
            Some(e) => {
                let (p, m) = ether_faction_weights(e.band_pirate, ctx.near_port);
                weighted_pick(&[("pirate", p), ("merchant", m)], r())
            }
            None => weighted_pick(&faction_weights(ctx.near_port, ctx.notoriety, deep), r()),
        };
        let faction = faction.unwrap_or("");
        let lv = ctx.level.unwrap_or(1.0)
            + if deep { DEEP_LEVEL } else { 0.0 }
            + ether.and_then(|e| e.band_level).unwrap_or(0.0);
        let mut cls = class_for(faction, lv, r());
        if cls.is_some_and(|c| c.flagship && ctx.ships.iter().any(|s| s.class_id == c.id)) {
            cls = class_for(faction, 1.0, r());
        }
        let Some(cls) = cls else { return out };
        let player = ctx.player;
        for _ in 0..SPAWN_TRIES {
            let pos = ring_pos(player, ctx.sea_y.unwrap_or(player[1]), &mut r);
            if nearest(pos) < SPAWN_CLEAR || !(ctx.is_open_water)(pos[0], pos[2], cls.hull) {
                continue;
            }
            let hunter = ether.is_none() && faction == "navy" && ctx.notoriety >= HUNTER_AT;
            let to_player = atan2(player[0] - pos[0], player[2] - pos[2]);
            let yaw = if hunter { to_player } else { to_player + (if r() < 0.5 { 1.0 } else { -1.0 }) * (0.6 + r() * 0.9) };
            let variant = variant_of(cls, &mut r);
            let mut spec = ShipSpec::new(seed, cls, variant, pos, yaw);
            spec.hunter = hunter;
            if deep {
                spec.deep = Some(true);
            }
            if let Some(e) = ether {
                spec.ether = Some(e.band_id.clone());
            }
            out.spawn = Some(spec);
            break;
        }
        out
    }
}
