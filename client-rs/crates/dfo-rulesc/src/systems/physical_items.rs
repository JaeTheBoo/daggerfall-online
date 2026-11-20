//! `src/systems/physicalItems.js`: Physical Items' law. An item's category and size, the mod's settings, the scatter and
//! the throw of a body's items, the shift-drop's spiral, the fixed-step body the proxies fly on, the wall-constrained
//! move, and the look key a proxy is drawn by.
//!
//! Left out: the picture's texel work (`visibleBox`, `hasVisible`, `cropTo`, `bleedEdges`: drawing), the rarity rim's
//! colour (`rarityRim` reads the glow's palette: drawing; [`PI_RIM`] is its strength), `isRareOrBetter` (dfo-loot's
//! rarity ranks), and `shiftDrop` (the item transfer's plan, which belongs to the item rules). `presentItem` and
//! `markDeath` keep object sets; the host keeps them by its ids, and [`died_recently`] is the rule.

use serde_json::Value;

use crate::js::jsmath;
use dfo_worldrules::fish::{inside_unit_circle, range_float, Roll};

/// The settings' vendor key.
pub const PHYSICAL_ITEMS_VENDOR: &str = "physical-items";

/// The sixteen categories, each item in exactly one.
pub const PI_CATEGORIES: [&str; 16] = [
    "Weapons",
    "Arrows",
    "Armor",
    "Clothing",
    "Ingredients",
    "Gold",
    "Potions",
    "Books",
    "Gems",
    "Jewellery",
    "Maps",
    "Magic Items",
    "Religious Items",
    "Quest Items",
    "Transportation",
    "Other Items",
];

/// An item group's category (`PI_GROUP_CATEGORY`).
pub fn group_category(group: &str) -> Option<&'static str> {
    Some(match group {
        "Armor" => "Armor",
        "Weapons" => "Weapons",
        "MagicItems" | "Artifacts" => "Magic Items",
        "MensClothing" | "WomensClothing" => "Clothing",
        "Books" => "Books",
        "ReligiousItems" => "Religious Items",
        "Maps" => "Maps",
        "Gems" => "Gems",
        "PlantIngredients1"
        | "PlantIngredients2"
        | "CreatureIngredients1"
        | "CreatureIngredients2"
        | "CreatureIngredients3"
        | "MiscellaneousIngredients1"
        | "MetalIngredients"
        | "MiscellaneousIngredients2" => "Ingredients",
        "Transportation" => "Transportation",
        "Jewellery" => "Jewellery",
        "QuestItems" => "Quest Items",
        "Currency" => "Gold",
        _ => return None,
    })
}

const ARROW: f64 = 131.0;
const MAP: f64 = 287.0;
const GLASS_BOTTLE: f64 = 83.0;

fn group(item: &Value) -> &str {
    item.get("group").and_then(Value::as_str).unwrap_or("")
}

fn template(item: &Value) -> Option<f64> {
    item.get("templateIndex").and_then(Value::as_f64)
}

fn present(item: Option<&Value>) -> Option<&Value> {
    item.filter(|v| crate::js::truthy(Some(v)))
}

/// An item's category (`itemCategory`).
pub fn item_category(item: Option<&Value>) -> &'static str {
    let Some(item) = present(item) else { return "Other Items" };
    let g = group(item);
    if g == "UselessItems1" && template(item) == Some(GLASS_BOTTLE) {
        return "Potions";
    }
    if g == "Weapons" {
        return if template(item) == Some(ARROW) { "Arrows" } else { "Weapons" };
    }
    if g == "MiscItems" {
        return if template(item) == Some(MAP) { "Maps" } else { "Other Items" };
    }
    group_category(g).unwrap_or("Other Items")
}

/// A category's default world height (`PI_DEFAULT_HEIGHT`, `defaultWorldHeight`).
pub fn default_world_height(item: Option<&Value>) -> f64 {
    match item_category(item) {
        "Weapons" => 0.8,
        "Arrows" => 0.32,
        "Armor" => 0.65,
        "Clothing" => 0.52,
        _ => 0.4,
    }
}

/// A weapon template's size key (`PI_WEAPON_SIZE_KEYS`).
pub fn weapon_size_key(t: f64) -> Option<&'static str> {
    const K: [&str; 19] = [
        "Dagger",
        "Tanto",
        "Staff",
        "Shortsword",
        "Wakazashi",
        "Broadsword",
        "Saber",
        "Longsword",
        "Katana",
        "Claymore",
        "Dai Katana",
        "Mace",
        "Flail",
        "Warhammer",
        "Battle Axe",
        "War Axe",
        "Short Bow",
        "Long Bow",
        "Arrow",
    ];
    (t.fract() == 0.0 && (113.0..=131.0).contains(&t)).then(|| K[(t - 113.0) as usize])
}

/// An armour template's size key (`PI_ARMOR_SIZE_KEYS`).
pub fn armor_size_key(t: f64) -> Option<&'static str> {
    const K: [&str; 11] = [
        "Cuirass",
        "Gauntlets",
        "Greaves",
        "Pauldrons",
        "Pauldrons",
        "Helm",
        "Boots",
        "Buckler",
        "Round Shield",
        "Kite Shield",
        "Tower Shield",
    ];
    (t.fract() == 0.0 && (102.0..=112.0).contains(&t)).then(|| K[(t - 102.0) as usize])
}

/// The size settings' bounds and the impulse's.
pub const PI_SIZE_MIN: f64 = 0.1;
pub const PI_SIZE_MAX: f64 = 1.5;
pub const PI_IMPULSE_MAX_PCT: f64 = 400.0;
pub const PI_IMPULSE_DEFAULT: f64 = 2.0;

fn finite(v: Option<f64>) -> Option<f64> {
    v.filter(|x| x.is_finite())
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    jsmath::min(hi, jsmath::max(lo, v))
}

/// The mod's settings as the law reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PiSettings {
    /// Whether a corpse's items show as themselves.
    pub enemy_drops: bool,
    /// The throw's scale.
    pub impulse: f64,
    /// The categories a corpse does not show.
    pub disabled: Vec<String>,
    /// A category's own height.
    pub heights: Vec<(String, f64)>,
    /// A weapon's or armour piece's own height, keyed `group:name`.
    pub overrides: Vec<(String, f64)>,
}

/// Reads the settings through `read` (a setting's value; Null when unset): `readPhysicalItemsSettings`.
pub fn read_settings(read: &dyn Fn(&str) -> Value) -> PiSettings {
    let pct = read("Enemy Loot.Impulse Strength").as_f64();
    let impulse = match pct {
        Some(p) if !p.is_nan() => clamp(p, 0.0, PI_IMPULSE_MAX_PCT) / 100.0,
        _ => PI_IMPULSE_DEFAULT,
    };
    let mut s = PiSettings { impulse, ..Default::default() };
    for c in PI_CATEGORIES {
        if read(&format!("Enemy Categories.{c}")) == Value::Bool(false) {
            s.disabled.push(c.to_string());
        }
        if let Some(h) = finite(read(&format!("Item Sizes.{c}")).as_f64()) {
            s.heights.push((c.to_string(), clamp(h, PI_SIZE_MIN, PI_SIZE_MAX)));
        }
    }
    for (section, grp, range, key) in [
        ("Weapon Sizes", "Weapons", 113..=131, weapon_size_key as fn(f64) -> Option<&'static str>),
        ("Armor Sizes", "Armor", 102..=112, armor_size_key),
    ] {
        let mut seen: Vec<&str> = Vec::new();
        for t in range {
            let Some(name) = key(f64::from(t)) else { continue };
            if seen.contains(&name) {
                continue;
            }
            seen.push(name);
            if let Some(v) = finite(read(&format!("{section}.{name}")).as_f64()).filter(|v| *v > 0.0) {
                s.overrides.push((format!("{grp}:{name}"), clamp(v, PI_SIZE_MIN, PI_SIZE_MAX)));
            }
        }
    }
    s.enemy_drops = read("Enemy Loot.Physical Enemy Drops") != Value::Bool(false);
    s
}

fn lookup(list: &[(String, f64)], k: &str) -> Option<f64> {
    list.iter().find(|x| x.0 == k).map(|x| x.1)
}

/// An item's world height: its own override, its category's setting, else the default (`worldHeight`).
pub fn world_height(item: Option<&Value>, settings: Option<&PiSettings>) -> f64 {
    if let Some(it) = present(item) {
        let g = group(it);
        if g == "Weapons" || g == "Armor" {
            let name = template(it).and_then(if g == "Weapons" { weapon_size_key } else { armor_size_key });
            if let Some(o) = name.and_then(|n| settings.and_then(|s| lookup(&s.overrides, &format!("{g}:{n}")))) {
                if o.is_finite() {
                    return o;
                }
            }
        }
    }
    match finite(settings.and_then(|s| lookup(&s.heights, item_category(item)))) {
        Some(h) => h,
        None => default_world_height(item),
    }
}

/// Whether a corpse shows an item as itself (`showsOnCorpse`).
pub fn shows_on_corpse(item: Option<&Value>, settings: Option<&PiSettings>) -> bool {
    present(item).is_some()
        && settings.is_none_or(|s| s.enemy_drops)
        && !settings.is_some_and(|s| s.disabled.iter().any(|d| d == item_category(item)))
}

/// A picture's size in metres: its longest visible side is the world height (`artworkSize`).
pub fn artwork_size(vis_w: f64, vis_h: f64, world_h: f64) -> (f64, f64) {
    let k = world_h / jsmath::max(vis_w, vis_h);
    (vis_w * k, vis_h * k)
}

/// The collider's depth (`colliderDepth`).
pub fn collider_depth(w: f64, h: f64) -> f64 {
    jsmath::max(w, h * 0.4)
}

/// A body's item's start offset, 0.45 to 0.85 m round it and 0.65 m up (`scatterOffset`).
pub fn scatter_offset(roll: Roll) -> [f64; 3] {
    let [mut x, mut y] = inside_unit_circle(roll);
    if x * x + y * y < 1e-4 {
        x = 1.0;
        y = 0.0;
    }
    let l = jsmath::hypot2(x, y);
    let r = range_float(0.45, 0.85, roll);
    [x / l * r, 0.65, y / l * r]
}

/// The throw at a death or a nudge (`proxyLaunch`): `rel` the item's offset from the body.
pub fn proxy_launch(rel: [f64; 3], fresh: bool, impulse: f64, roll: Roll) -> [f64; 3] {
    let r = if fresh { 0.85 } else { 0.08 };
    let (mut dx, mut dz) = (rel[0], rel[2]);
    if dx * dx + dz * dz < 1e-4 {
        [dx, dz] = inside_unit_circle(roll);
    }
    let l = jsmath::hypot2(dx, dz);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    dx /= l;
    dz /= l;
    let (mut hx, mut hz) = (dx * r, dz * r);
    if fresh {
        let s = range_float(r * 0.75, r, roll);
        let [wx, wz] = inside_unit_circle(roll);
        hx = dx * s + wx * 0.1;
        hz = dz * s + wz * 0.1;
    }
    let up = if fresh { range_float(0.7, 1.1, roll) } else { 0.08 };
    let k = if fresh { impulse } else { 1.0 };
    [hx * k, up * k, hz * k]
}

/// The shift-drop's spiral (`PI_SPIRAL`).
pub const SPIRAL_AHEAD: f64 = 1.1;
pub const SPIRAL_RING: f64 = 0.78;
pub const SPIRAL_GOLDEN: f64 = 2.399963140487671;
pub const SPIRAL_TRIES: usize = 256;
pub const SPIRAL_LIFT: f64 = 0.025;
pub const SPIRAL_OVERLAP: f64 = 0.1;
/// The floor probe and the path (`PI_FLOOR_PROBE`, `PI_PATH`).
pub const FLOOR_PROBE_UP: f64 = 2.0;
pub const FLOOR_PROBE_LEN: f64 = 5.0;
pub const FLOOR_NORMAL_Y: f64 = 0.5;
pub const PATH_LIFT: f64 = 0.2;
pub const PATH_SKIN: f64 = 0.05;
/// A proxy's pick reach (`PI_REACH`).
pub const PI_REACH: f64 = 3.0;
/// How long a death is fresh (`PI_FRESH_MS`).
pub const PI_FRESH_MS: f64 = 4000.0;

/// A dropped item's footprint (`dropRadius`).
pub fn drop_radius(world_h: f64) -> f64 {
    jsmath::max(0.2, world_h * 0.6)
}

/// The floor hit nearest `ref_y` among hits `(y, normal y)` facing up enough (`nearestFloor`).
pub fn nearest_floor(hits: &[(f64, f64)], ref_y: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for &(y, ny) in hits {
        if !(ny >= FLOOR_NORMAL_Y) {
            continue;
        }
        if best.is_none_or(|b| (y - ref_y).abs() < (b - ref_y).abs()) {
            best = Some(y);
        }
    }
    best
}

/// The spiral's i-th point about `centre` (`spiralPoint`).
pub fn spiral_point(centre: [f64; 3], i: f64) -> [f64; 3] {
    let r = if i != 0.0 { SPIRAL_RING * jsmath::sqrt(i) } else { 0.0 };
    let a = i * SPIRAL_GOLDEN;
    [centre[0] + jsmath::cos(a) * r, centre[1], centre[2] + jsmath::sin(a) * r]
}

/// Where the next shift-dropped item lands (`spiralDrop`): the first spiral point with a floor, a clear path from the
/// anchor and room from the items `placed` `(pos, r)`; else the anchor. `next` is the spiral's counter.
pub fn spiral_drop(
    anchor: [f64; 3],
    centre: [f64; 3],
    radius: f64,
    next: &mut f64,
    placed: &[([f64; 3], f64)],
    floor_at: &mut dyn FnMut([f64; 3]) -> Option<f64>,
    clear: &mut dyn FnMut([f64; 3], [f64; 3]) -> bool,
) -> [f64; 3] {
    for _ in 0..SPIRAL_TRIES {
        let p = spiral_point(centre, *next);
        *next += 1.0;
        let Some(y) = finite(floor_at(p)) else { continue };
        let at = [p[0], y, p[2]];
        if !clear(anchor, at) {
            continue;
        }
        if placed.iter().any(|(pos, r)| jsmath::hypot2(at[0] - pos[0], at[2] - pos[2]) < radius + r + SPIRAL_OVERLAP) {
            continue;
        }
        return at;
    }
    anchor
}

/// The body's constants (`PI_BODY`).
pub mod body {
    pub const GRAVITY: f64 = 9.81;
    pub const DT: f64 = 0.02;
    pub const DRAG: f64 = 0.9;
    pub const BOUNCE: f64 = 0.35;
    pub const BOUNCE_THRESHOLD: f64 = 2.0;
    pub const DYNAMIC_GRIP: f64 = (0.45 + 0.6) / 2.0;
    pub const STATIC_GRIP: f64 = (0.55 + 0.6) / 2.0;
    pub const SETTLE_SQ: f64 = 25e-4;
    pub const SETTLE_S: f64 = 0.5;
    pub const REACH: f64 = 0.1;
    pub const FLIGHT_MAX_S: f64 = 8.0;
}

/// The neighbours' shouldering (`PI_SEPARATION`).
pub mod separation {
    pub const MAX_ACROSS: f64 = 0.65;
    pub const MAX_UP_DOWN: f64 = 0.5;
    pub const PAD: f64 = 0.04;
    pub const QUERY: f64 = 0.08;
    pub const GROUND: f64 = 0.15;
    pub const SPEED: f64 = 0.45;
    pub const EASE: f64 = 1.5;
}

/// The ground probe's lift (`PI_PROBE_LIFT`).
pub const PI_PROBE_LIFT: f64 = 0.05;

/// A proxy's body (`makeBody`).
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub half: [f64; 2],
    pub h: f64,
    pub settled: bool,
    pub quiet_for: f64,
    pub t: f64,
    pub acc: f64,
    pub grounded: bool,
    pub near_ground: bool,
}

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Fly,
    Bounce,
    Rest,
}

impl Step {
    /// The JS's word.
    pub fn word(self) -> &'static str {
        match self {
            Step::Fly => "fly",
            Step::Bounce => "bounce",
            Step::Rest => "rest",
        }
    }
}

/// The ground under a point (`ground(x, y, z)`), None when none.
pub type Ground<'a> = &'a mut dyn FnMut(f64, f64, f64) -> Option<f64>;
/// The wall ray (`wall(origin, dir, len)`): the hit's distance, None when clear.
pub type Wall<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> Option<f64>;

impl Body {
    /// A body at `pos` (`makeBody`).
    pub fn new(pos: [f64; 3], vel: [f64; 3], half: [f64; 2], h: f64) -> Self {
        Body {
            pos,
            vel,
            half,
            h,
            settled: false,
            quiet_for: 0.0,
            t: 0.0,
            acc: 0.0,
            grounded: false,
            near_ground: false,
        }
    }

    /// Stops it (`settleBody`).
    pub fn settle(&mut self) {
        self.vel = [0.0; 3];
        self.settled = true;
        self.quiet_for = 0.0;
    }

    /// One fixed step (`stepBody`).
    pub fn step(&mut self, ground: Ground, mut wall: Option<Wall>) -> Step {
        use body::*;
        if self.settled {
            return Step::Rest;
        }
        let dt = DT;
        self.t += dt;
        self.vel[1] -= GRAVITY * dt;
        let damp = 1.0 / (1.0 + DRAG * dt);
        for v in &mut self.vel {
            *v *= damp;
        }
        let mut what = Step::Fly;
        let (sx, sz) = (self.vel[0] * dt, self.vel[2] * dt);
        let run = jsmath::hypot2(sx, sz);
        if run > 1e-9 {
            let dir = [sx / run, 0.0, sz / run];
            let reach = run + jsmath::max(self.half[0], self.half[1]);
            let hit = wall.as_mut().and_then(|w| w([self.pos[0], self.pos[1] + 0.1, self.pos[2]], dir, reach));
            if finite(hit).is_some() {
                let vn = self.vel[0] * dir[0] + self.vel[2] * dir[2];
                let back = if vn >= BOUNCE_THRESHOLD { BOUNCE * vn } else { 0.0 };
                self.vel[0] -= dir[0] * (vn + back);
                self.vel[2] -= dir[2] * (vn + back);
                what = Step::Bounce;
            } else {
                self.pos[0] += sx;
                self.pos[2] += sz;
            }
        }
        if self.vel[1] > 0.0 {
            if let Some(w) = wall.as_mut() {
                let up = w([self.pos[0], self.pos[1] + self.h, self.pos[2]], [0.0, 1.0, 0.0], self.vel[1] * dt);
                if finite(up).is_some() {
                    let vn = self.vel[1];
                    self.vel[1] = if vn >= BOUNCE_THRESHOLD { -BOUNCE * vn } else { 0.0 };
                    what = Step::Bounce;
                }
            }
        }
        let floor = finite(ground(self.pos[0], self.pos[1] + PI_PROBE_LIFT, self.pos[2]));
        let ny = self.pos[1] + self.vel[1] * dt;
        self.grounded = false;
        match floor {
            Some(f) if ny <= f => {
                let vn = -self.vel[1];
                self.pos[1] = f;
                let back = if vn >= BOUNCE_THRESHOLD { BOUNCE * vn } else { 0.0 };
                self.vel[1] = back;
                let across = jsmath::hypot2(self.vel[0], self.vel[2]);
                if across > 0.0 {
                    let cut = jsmath::min(across, DYNAMIC_GRIP * (vn + back));
                    self.vel[0] *= (across - cut) / across;
                    self.vel[2] *= (across - cut) / across;
                }
                if back > 0.0 {
                    what = Step::Bounce;
                }
                self.grounded = back == 0.0;
            }
            _ => self.pos[1] = ny,
        }
        if self.grounded && jsmath::hypot2(self.vel[0], self.vel[2]) <= STATIC_GRIP * GRAVITY * dt {
            self.vel[0] = 0.0;
            self.vel[2] = 0.0;
        }
        let near = floor.is_some_and(|f| self.pos[1] - f <= REACH);
        self.near_ground = floor.is_some_and(|f| self.pos[1] - f <= separation::GROUND);
        let sq = self.vel[0] * self.vel[0] + self.vel[1] * self.vel[1] + self.vel[2] * self.vel[2];
        if near && sq <= SETTLE_SQ {
            self.quiet_for += dt;
            if self.quiet_for >= SETTLE_S {
                self.settle();
                return Step::Rest;
            }
        } else {
            self.quiet_for = 0.0;
        }
        if self.t >= FLIGHT_MAX_S {
            self.settle();
            return Step::Rest;
        }
        what
    }

    /// A frame's flight: as many fixed steps as `dt` (at most a quarter second) holds (`flyBody`).
    pub fn fly(&mut self, dt: f64, ground: Ground, mut wall: Option<Wall>) -> Step {
        let mut what = Step::Fly;
        self.acc += jsmath::max(0.0, jsmath::min(0.25, dt));
        while self.acc >= body::DT && !self.settled {
            self.acc -= body::DT;
            let r = match wall.as_mut() {
                Some(w) => self.step(&mut *ground, Some(&mut **w)),
                None => self.step(&mut *ground, None),
            };
            if r == Step::Rest {
                what = Step::Rest;
            } else if r == Step::Bounce && what != Step::Rest {
                what = Step::Bounce;
            }
        }
        what
    }
}

fn cell_key(x: f64, z: f64) -> String {
    format!("{},{}", crate::js::number_to_string(jsmath::floor(x)), crate::js::number_to_string(jsmath::floor(z)))
}

/// Slow neighbours near the ground ease apart (`shoulder`).
pub fn shoulder(bodies: &mut [Body], dt: f64) {
    use separation::*;
    let mut grid: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, o) in bodies.iter().enumerate() {
        let k = cell_key(o.pos[0], o.pos[2]);
        match grid.iter_mut().find(|g| g.0 == k) {
            Some(g) => g.1.push(i),
            None => grid.push((k, vec![i])),
        }
    }
    for bi in 0..bodies.len() {
        let b = &bodies[bi];
        if b.settled || !b.near_ground {
            continue;
        }
        if jsmath::hypot2(b.vel[0], b.vel[2]) > MAX_ACROSS || b.vel[1].abs() > MAX_UP_DOWN {
            continue;
        }
        let (mut px, mut pz) = (0.0, 0.0);
        let (cx, cz) = (jsmath::floor(b.pos[0]), jsmath::floor(b.pos[2]));
        let mut gx = cx - 1.0;
        while gx <= cx + 1.0 {
            let mut gz = cz - 1.0;
            while gz <= cz + 1.0 {
                let k = cell_key(gx, gz);
                for &oi in grid.iter().find(|g| g.0 == k).map(|g| g.1.as_slice()).unwrap_or(&[]) {
                    if oi == bi {
                        continue;
                    }
                    let o = &bodies[oi];
                    if (b.pos[1] + b.h / 2.0 - (o.pos[1] + o.h / 2.0)).abs() >= (b.h + o.h) / 2.0 + QUERY {
                        continue;
                    }
                    let (mut dx, mut dz) = (b.pos[0] - o.pos[0], b.pos[2] - o.pos[2]);
                    if dx.abs() >= b.half[0] + o.half[0] + PAD || dz.abs() >= b.half[1] + o.half[1] + PAD {
                        continue;
                    }
                    if dx * dx + dz * dz < 1e-4 {
                        dx = if bi < oi { -1.0 } else { 1.0 };
                        dz = 0.0;
                    }
                    let l2 = jsmath::hypot2(dx, dz);
                    px += dx / l2;
                    pz += dz / l2;
                }
                gz += 1.0;
            }
            gx += 1.0;
        }
        if px * px + pz * pz < 1e-4 {
            continue;
        }
        let l = jsmath::hypot2(px, pz);
        let (tx, tz) = (px / l * SPEED, pz / l * SPEED);
        let b = &mut bodies[bi];
        let (ex, ez) = (tx - b.vel[0], tz - b.vel[2]);
        let el = jsmath::hypot2(ex, ez);
        let step = EASE * dt;
        if el <= step {
            b.vel[0] = tx;
            b.vel[2] = tz;
        } else {
            b.vel[0] += ex / el * step;
            b.vel[2] += ez / el * step;
        }
    }
}

/// A ray's hit for [`constrain_move`]: its distance and the surface's normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RayHit {
    pub dist: f64,
    pub normal: Option<[f64; 3]>,
}

/// The collider's ray for [`constrain_move`] (`rayHit(origin, dir, len)`).
pub type RayFn<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> Option<RayHit>;

/// A move from `from` to `to` held off the walls, sliding along them up to three times (`constrainMove`).
pub fn constrain_move(from: [f64; 3], to: [f64; 3], half_w: f64, h: f64, ray_hit: Option<RayFn>) -> [f64; 3] {
    let Some(ray_hit) = ray_hit else { return to };
    let mut at = from;
    let mut rem = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let skin = half_w * 0.98;
    for _ in 0..3 {
        let len = jsmath::hypot3(rem[0], rem[1], rem[2]);
        if !(len * len > 1e-6) {
            break;
        }
        let dir = [rem[0] / len, rem[1] / len, rem[2] / len];
        let hit = ray_hit([at[0], at[1] + h / 2.0, at[2]], dir, len + skin);
        let n = hit.and_then(|x| x.normal);
        let facing = hit
            .filter(|x| x.dist.is_finite() && n.is_none_or(|n| n[0] * dir[0] + n[1] * dir[1] + n[2] * dir[2] < -1e-3));
        let Some(hit) = facing else {
            for k in 0..3 {
                at[k] += rem[k];
            }
            break;
        };
        let go = jsmath::max(0.0, hit.dist - skin - 0.01);
        for k in 0..3 {
            at[k] += dir[k] * go;
        }
        let Some(n) = n else { break };
        let left = [to[0] - at[0], to[1] - at[1], to[2] - at[2]];
        let d = left[0] * n[0] + left[1] * n[1] + left[2] * n[2];
        rem = [left[0] - d * n[0], left[1] - d * n[1], left[2] - d * n[2]];
    }
    at
}

/// The rarity rim's strength by tier (`PI_RIM`); None for a tier without one.
pub fn rim_strength(tier: &str) -> Option<f64> {
    Some(match tier {
        "magic" => 0.3,
        "rare" => 0.45,
        "legendary" => 0.6,
        "aetheric" | "artifact" => 0.7,
        "gilded" => 0.8,
        _ => return None,
    })
}

/// The key a proxy's picture is kept by (`itemLook`).
pub fn item_look(item: Option<&Value>) -> String {
    let Some(it) = item.filter(|v| v.is_object() || v.is_array()) else { return String::new() };
    let part = |k: &str, d: &str| match it.get(k) {
        None | Some(Value::Null) => d.to_string(),
        Some(v) => join_part(v),
    };
    let artifact = if crate::js::truthy(it.get("artifact")) { "1" } else { "0" };
    [
        part("group", ""),
        part("templateIndex", ""),
        part("stackCount", "1"),
        part("nativeMaterialValue", ""),
        part("dyeColor", ""),
        part("rarity", ""),
        artifact.to_string(),
        part("name", ""),
    ]
    .join("|")
}

/// `Array.prototype.join`'s reading of one value.
fn join_part(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        _ => crate::js::value_to_string(v),
    }
}

/// Whether a death at `death_at` is still fresh at `at` (`diedRecently`).
pub fn died_recently(death_at: Option<f64>, at: f64) -> bool {
    death_at.is_some_and(|t| at - t <= PI_FRESH_MS)
}
