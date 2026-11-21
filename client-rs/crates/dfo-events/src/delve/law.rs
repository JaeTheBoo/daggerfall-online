//! A delve's law as the page reads it, ported from `src/net/delve/delveLaw.js`: the seven kinds and their families,
//! the party and pace, each kind's clocks and counts, where a site's pieces stand (plates, gates, sources, braziers,
//! weights, seals), the ward, a plan's hash, the phases, a ledger's birth and the kill tag. The word, hit and act
//! folds (`foldDelveWord`, `foldDelveHit`, `foldDelveAct`) and the relay's step are not here yet.

use serde_json::{json, Value};

use crate::js::{round, to_int32, JsMath};
use crate::ketch::brain::KT_CARRY_PACE;
use crate::ketch::kit::hypot;
use crate::starfall::law::{
    gate_hash, STAR_BLOWS_BURST, STAR_BLOW_LIGHT, STAR_BREATH_LIGHT, STAR_KILL_MIN_MS, STAR_LIGHT,
};

/// The kinds by id order: name, id and family.
pub const DELVE_KINDS: [(&str, f64, &str); 7] = [
    ("hold", 1.0, "wave"),
    ("litany", 2.0, "puzzle"),
    ("wellsprings", 3.0, "wave"),
    ("vigil", 4.0, "wave"),
    ("brazier", 5.0, "puzzle"),
    ("weighing", 6.0, "puzzle"),
    ("seals", 7.0, "puzzle"),
];
pub const DELVE_KIND_NAMES: [&str; 7] = ["hold", "litany", "wellsprings", "vigil", "brazier", "weighing", "seals"];
pub const DELVE_FAMILIES: [&str; 2] = ["wave", "puzzle"];
/// A kind's `(id, family)`, or None.
pub fn delve_kind(name: &str) -> Option<(f64, &'static str)> {
    DELVE_KINDS.iter().find(|k| k.0 == name).map(|k| (k.1, k.2))
}
/// A kind's name by its id, or None.
pub fn delve_kind_by_id(id: f64) -> Option<&'static str> {
    DELVE_KINDS.iter().find(|k| k.1 == id).map(|k| k.0)
}
pub fn is_wave_kind(kind: &str) -> bool {
    delve_kind(kind).is_some_and(|k| k.1 == "wave")
}
pub const DELVE_HEART_VAULTS: [&str; 2] = ["litany", "seals"];

pub const DELVE_PARTY_MAX: f64 = 8.0;
/// A party's size for the law: 1..8.
pub fn delve_party(n: f64) -> f64 {
    (if n.is_finite() { n.floor() } else { 1.0 }).clamp(1.0, DELVE_PARTY_MAX)
}
pub const DELVE_PACE_MPS: f64 = ((30.0 + 150.0) / 39.5) * (1.35 + 5.0 / 200.0);
/// An errand's time over a route (ms, to the 10).
pub fn delve_errand_ms(route_m: f64) -> f64 {
    (((route_m.js_max(0.0) / DELVE_PACE_MPS + 1.5) * 1000.0) / 10.0).ceil() * 10.0
}
pub const DELVE_BURDEN: f64 = KT_CARRY_PACE;
pub const DELVE_REACH_M: f64 = 1.2;
pub const DELVE_WEIGHT_HALF_M: f64 = 0.45;
pub const DELVE_PRESS_M: f64 = 3.2 + DELVE_WEIGHT_HALF_M;
pub const DELVE_PRESENT_MS: f64 = 15_000.0;
pub const DELVE_LEAVE_MS: f64 = 30_000.0;
pub const DELVE_LET_GO_MS: f64 = 60_000.0;
pub const DELVE_EARN_MS: f64 = 15_000.0;
pub const DELVE_ORPHAN_MS: f64 = 10_000.0;

pub const HOLD_WAVES: f64 = 3.0;
pub const HOLD_GATHER_MS: f64 = 4_000.0;
pub const HOLD_BREATH_MS: f64 = 5_000.0;
pub const HOLD_WAVE_MAX_MS: f64 = 90_000.0;
pub const HOLD_WAVE_MAX: f64 = 12.0;
/// The Hold's wave `w` for a party of `n`.
pub fn hold_wave_size(w: f64, n: f64) -> f64 {
    HOLD_WAVE_MAX.min(3.0 + 2.0 * (delve_party(n) - 1.0) + (f64::from(to_int32(w)) - 1.0).max(0.0))
}
pub const HOLD_CAPTAIN_MIN_MS: f64 = STAR_KILL_MIN_MS;
pub const HOLD_CAPTAIN_MAX_MS: f64 = 300_000.0;
/// The captain's traits: two at an Elite site.
pub fn hold_captain_traits(tier: &str) -> f64 {
    if tier == "elite" {
        2.0
    } else {
        1.0
    }
}
/// The Litany's plates: five at an Elite site.
pub fn litany_count(tier: &str) -> f64 {
    if tier == "elite" {
        5.0
    } else {
        4.0
    }
}
pub const LITANY_RING_M: f64 = 2.5;
pub const LITANY_STAND_M: f64 = 1.2;
pub const LITANY_SHOW_STEP_MS: f64 = 1_000.0;
pub fn litany_show_ms(k: f64) -> f64 {
    (k + 1.0) * LITANY_SHOW_STEP_MS
}
pub const LITANY_WAKE: f64 = 2.0;
pub const SPRING_MIN: f64 = 2.0;
pub const SPRING_MAX: f64 = 4.0;
const SPRING_SALT: f64 = 21335.0;
/// The Wellsprings' sources at site `i` of a plan seeded `seed`.
pub fn spring_count(seed: f64, i: f64) -> f64 {
    SPRING_MIN + f64::from(gate_hash(&[seed, i, SPRING_SALT]) % 3)
}
pub const SPRING_POUR_MS: f64 = 12_000.0;
pub const SPRING_ALIVE: f64 = 3.0;
pub const SPRING_TEAM_S: f64 = 12.0;
/// `src/net/gate/gateBrain.js dpsRef`: the reference damage a second at a level (1..60).
pub fn dps_ref(lv: f64) -> f64 {
    5.0 + (if lv.is_finite() { lv.floor() } else { 1.0 }).clamp(1.0, 60.0)
}
/// A source's health for the party's levels.
pub fn spring_hp(lvs: &[f64]) -> f64 {
    20f64.max(round(SPRING_TEAM_S * lvs.iter().map(|l| dps_ref(*l)).sum::<f64>()))
}
pub const SPRING_MAX_MS: f64 = 300_000.0;
pub const SPRING_R: f64 = 0.8;
pub const SPRING_H: f64 = 1.6;
pub const VIGIL_LIGHT: f64 = STAR_LIGHT;
pub const VIGIL_BLOW_LIGHT: f64 = STAR_BLOW_LIGHT;
pub const VIGIL_BREATH_LIGHT: f64 = STAR_BREATH_LIGHT;
pub const VIGIL_REST_MS: f64 = 60_000.0;
pub const VIGIL_RELIC_H: f64 = 1.4;
/// The Brazier Rite's braziers: four for a party of four or more.
pub fn braziers_for(n: f64) -> f64 {
    if delve_party(n) >= 4.0 {
        4.0
    } else {
        3.0
    }
}
pub const FLAME_LIFE_MS: f64 = 20_000.0;
pub const FLAME_LIES_MS: f64 = 10_000.0;
/// The flame's states: heart, carried, lying.
pub const FLAME: [(&str, f64); 3] = [("heart", 0.0), ("carried", 1.0), ("lying", 2.0)];
pub const DRIFT_MAX: f64 = 2.0;
pub const DRIFT_EVERY_MS: f64 = 15_000.0;
pub const PUZZLE_RISE_MS: f64 = 3_000.0;
pub const WEIGH_RING_M: f64 = 3.0;
pub const WEIGHTS: f64 = 3.0;
pub const WEIGH_HOLD_MS: f64 = 3_000.0;
pub const WEIGH_FRESH_MS: f64 = 2_500.0;
/// A weight's states: home, carried, plate, floor.
pub const WEIGHT: [(&str, f64); 4] = [("home", 0.0), ("carried", 1.0), ("plate", 2.0), ("floor", 3.0)];
/// The seals for a party of `n`.
pub fn seal_count(n: f64) -> f64 {
    6f64.min(2.0 + (delve_party(n) / 2.0).ceil())
}
pub const SEAL_RING_M: f64 = 3.0;
/// A seal's health: `src/net/gate/gateBrain.js crystalHpFor` over the party's levels and the seals.
pub fn seal_hp(lvs: &[f64], k: f64) -> f64 {
    20f64.max(round((8.0 * lvs.iter().map(|l| dps_ref(*l)).sum::<f64>()) / k.js_max(1.0)))
}
pub const SEAL_WORK_MS: f64 = 40_000.0;
pub const SEAL_SINK_MS: f64 = 10_000.0;
pub const SEAL_R: f64 = 0.7;
pub const SEAL_H: f64 = 1.8;

const R2: f64 = std::f64::consts::FRAC_1_SQRT_2;
const BEARINGS4: [[f64; 2]; 4] = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
const BEARINGS5: [[f64; 2]; 5] =
    [[0.0, 1.0], [0.951057, 0.309017], [0.587785, -0.809017], [-0.587785, -0.809017], [-0.951057, 0.309017]];
const DIAGONALS: [[f64; 2]; 4] = [[R2, R2], [R2, -R2], [-R2, -R2], [-R2, R2]];
const RING8: [[f64; 2]; 8] =
    [[0.0, 1.0], [R2, R2], [1.0, 0.0], [R2, -R2], [0.0, -1.0], [-R2, -R2], [-1.0, 0.0], [-R2, R2]];
fn seal_slots(k: f64) -> &'static [usize] {
    match k {
        4.0 => &[0, 2, 4, 6],
        5.0 => &[0, 2, 3, 5, 6],
        6.0 => &[0, 1, 3, 4, 5, 7],
        _ => &[0, 3, 5],
    }
}
fn spring_gates(k: f64) -> &'static [usize] {
    match k {
        3.0 => &[0, 1, 2],
        4.0 => &[0, 1, 2, 3],
        _ => &[0, 2],
    }
}
fn cm(v: f64) -> f64 {
    round(v * 100.0) / 100.0
}

/// A site as the site law plans it: its index, kind, heart, radius, tier and vault's spot.
#[derive(Debug, Clone, PartialEq)]
pub struct DelveSite {
    pub i: f64,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
    pub tier: String,
    pub vault: Option<[f64; 3]>,
}
/// A spot in the dungeon: `[x, y, z]`.
pub type Spot = [f64; 3];
fn ring(site: &DelveSite, dirs: &[[f64; 2]], m: f64) -> Vec<Spot> {
    dirs.iter().map(|[dx, dz]| [cm(site.x + dx * m), site.y, cm(site.z + dz * m)]).collect()
}

/// The Litany's plates on their ring.
pub fn litany_plates(site: &DelveSite) -> Vec<Spot> {
    let b: &[[f64; 2]] = if litany_count(&site.tier) == 5.0 { &BEARINGS5 } else { &BEARINGS4 };
    ring(site, b, LITANY_RING_M)
}
const LITANY_SALT: f64 = 19540.0;
/// The order the Litany's `k` plates light in at site `i`.
pub fn litany_order(seed: f64, i: f64, k: f64) -> Vec<f64> {
    let n = if k > 0.0 { k.min(1e6) as usize } else { 0 };
    let mut out: Vec<f64> = (0..n).map(|j| j as f64).collect();
    for j in (1..n).rev() {
        let pick = gate_hash(&[seed, i, j as f64, LITANY_SALT]) as usize % (j + 1);
        out.swap(j, pick);
    }
    out
}
/// The Hold's four gates, on its diagonals half a metre inside its disc.
pub fn hold_gates(site: &DelveSite) -> Vec<Spot> {
    ring(site, &DIAGONALS, site.r - 0.5)
}
pub fn site_heart(site: &DelveSite) -> Spot {
    [site.x, site.y, site.z]
}
/// The Wellsprings' `k` sources, at the gates.
pub fn spring_spots(site: &DelveSite, k: f64) -> Vec<Spot> {
    let g = hold_gates(site);
    spring_gates(k).iter().map(|&j| g[j]).collect()
}
/// The Brazier Rite's `k` braziers, at the gates.
pub fn brazier_spots(site: &DelveSite, k: f64) -> Vec<Spot> {
    let mut g = hold_gates(site);
    g.truncate(f64::from(to_int32(k)).clamp(0.0, 4.0) as usize);
    g
}
/// The axis (0..3) the vault stands on from the heart, or -1 at the heart.
pub fn vault_axis(site: &DelveSite) -> f64 {
    let v = site.vault.unwrap_or([site.x, site.y, site.z]);
    let (dx, dz) = (v[0] - site.x, v[2] - site.z);
    if dx * dx + dz * dz < 0.01 {
        return -1.0;
    }
    let dot = |j: usize| BEARINGS4[j][0] * dx + BEARINGS4[j][1] * dz;
    let mut best = 0;
    for j in 1..4 {
        if dot(j) > dot(best) {
            best = j;
        }
    }
    best as f64
}
fn off_axis(site: &DelveSite) -> Vec<[f64; 2]> {
    let v = vault_axis(site);
    BEARINGS4.iter().enumerate().filter(|(j, _)| *j as f64 != v).map(|(_, d)| *d).collect()
}
/// The Weighing's three plates, off the vault's axis.
pub fn weigh_plates(site: &DelveSite) -> Vec<Spot> {
    let mut d = off_axis(site);
    d.truncate(3);
    ring(site, &d, WEIGH_RING_M)
}
/// Where the Brazier Rite's foes drift in: the rim off the vault's axis.
pub fn drift_spots(site: &DelveSite) -> Vec<Spot> {
    ring(site, &off_axis(site), site.r - 0.5)
}
/// Where the Weighing's weights lie: the first three gates.
pub fn weight_spots(site: &DelveSite) -> Vec<Spot> {
    let mut g = hold_gates(site);
    g.truncate(WEIGHTS as usize);
    g
}
/// The `k` seals on their ring.
pub fn seal_spots(site: &DelveSite, k: f64) -> Vec<Spot> {
    seal_slots(k)
        .iter()
        .map(|&j| [cm(site.x + RING8[j][0] * SEAL_RING_M), site.y, cm(site.z + RING8[j][1] * SEAL_RING_M)])
        .collect()
}
/// The seals' route: in from the rim, then seal to seal.
pub fn seal_route_m(k: f64) -> f64 {
    let site = DelveSite {
        i: 0.0,
        kind: "seals".into(),
        x: 0.0,
        y: 0.0,
        z: 0.0,
        r: 4.0,
        tier: "regular".into(),
        vault: Some([0.0; 3]),
    };
    let p = seal_spots(&site, k);
    let mut d = SEAL_RING_M;
    for j in 1..p.len() {
        d += hypot(p[j][0] - p[j - 1][0], p[j][2] - p[j - 1][2]);
    }
    d
}
/// The seals' window: the work and the route walked.
pub fn seal_window_ms(k: f64) -> f64 {
    SEAL_WORK_MS + delve_errand_ms(seal_route_m(k))
}
pub const DELVE_WARD_PAD_M: f64 = 2.0;
/// Does the ward (its disc and the pad, 3 m either way up) hold a point?
pub fn in_ward(site: &DelveSite, x: f64, y: f64, z: f64) -> bool {
    let (dx, dz, r) = (x - site.x, z - site.z, site.r + DELVE_WARD_PAD_M);
    dx * dx + dz * dz <= r * r && (y - site.y).abs() <= 3.0
}
/// The plate a point stands on, or -1.
pub fn plate_at(plates: &[Spot], x: f64, y: f64, z: f64) -> f64 {
    for (j, [px, py, pz]) in plates.iter().enumerate() {
        let (dx, dz) = (x - px, z - pz);
        if dx * dx + dz * dz <= LITANY_STAND_M * LITANY_STAND_M && (y - py).abs() <= 3.0 {
            return j as f64;
        }
    }
    -1.0
}
/// A site's plates: the Litany's or the Weighing's, none for another kind.
pub fn delve_plates(site: &DelveSite) -> Vec<Spot> {
    match site.kind.as_str() {
        "litany" => litany_plates(site),
        "weighing" => weigh_plates(site),
        _ => Vec::new(),
    }
}
/// The pieces a blow can break: the sources, the seals.
pub fn break_spots(site: &DelveSite, k: f64) -> Vec<Spot> {
    match site.kind.as_str() {
        "wellsprings" => spring_spots(site, k),
        "seals" => seal_spots(site, k),
        _ => Vec::new(),
    }
}

/// One number for a whole plan.
pub fn delve_plan_hash(sites: &[DelveSite]) -> u32 {
    let mut h = gate_hash(&[f64::from(0x44_4c_56), sites.len() as f64]);
    for s in sites {
        let v = s.vault.unwrap_or([0.0; 3]);
        let c = |x: f64| round(x * 100.0);
        h = gate_hash(&[
            f64::from(h),
            s.i,
            delve_kind(&s.kind).map_or(0.0, |k| k.0),
            c(s.x),
            c(s.y),
            c(s.z),
            c(s.r),
            c(v[0]),
            c(v[1]),
            c(v[2]),
            if s.tier == "elite" { 1.0 } else { 0.0 },
        ]);
    }
    h
}

/// The phases.
pub const DP: [(&str, f64); 10] = [
    ("idle", 0.0),
    ("gather", 1.0),
    ("wave", 2.0),
    ("breath", 3.0),
    ("captain", 4.0),
    ("show", 5.0),
    ("work", 6.0),
    ("won", 7.0),
    ("spring", 8.0),
    ("sunk", 9.0),
];
/// The gathering's length for a kind.
pub fn gather_ms(kind: &str) -> f64 {
    if kind == "brazier" || kind == "seals" {
        PUZZLE_RISE_MS
    } else {
        HOLD_GATHER_MS
    }
}

/// A site's ledger, new (`newDelveLedger`): owned by `own`, the plan's `seed`, at `now_ms`. JSON, the wire's shape.
pub fn new_delve_ledger(site: &DelveSite, own: &str, seed: f64, now_ms: f64) -> Value {
    let seed = f64::from(crate::js::to_uint32(seed));
    let k = match site.kind.as_str() {
        "litany" => litany_count(&site.tier),
        "wellsprings" => spring_count(seed, site.i),
        _ => 0.0,
    };
    let order = if site.kind == "litany" { litany_order(seed, site.i, k) } else { Vec::new() };
    let home = json!({ "s": 0, "by": "", "p": -1, "x": 0, "y": 0, "z": 0, "ta": 0, "tp": [0, 0] });
    let wt: Vec<Value> = if site.kind == "weighing" { vec![home; WEIGHTS as usize] } else { Vec::new() };
    let mut led = json!({
        "s": site.i, "kind": site.kind, "tier": site.tier, "seed": seed, "own": own, "p": 0, "ec": 0, "stepAt": now_ms,
        "nearAt": null, "inAt": null, "bornAt": now_ms, "n": 1, "w": 0, "wz": 0, "sw": 0, "kn": 0, "gs": 0, "ws": 0,
        "bs": 0, "cs": 0, "fo": "", "foAt": 0, "k": k, "order": order, "next": 0, "sh": 0,
    });
    let rest = json!({
        "shows": 0, "wonAt": 0, "earned": [], "a": {}, "ss": 0, "hp": [], "hx": 0, "lt": VIGIL_LIGHT, "hb": 0,
        "bt": STAR_BLOWS_BURST, "btAt": now_ms, "lb": 0, "fl": 0, "fc": "", "ft": 0, "fw": 0, "fp": [0, 0],
        "fx": [0, 0, 0], "wt": wt, "hs": -1, "su": 0,
    });
    if let (Some(m), Value::Object(r)) = (led.as_object_mut(), rest) {
        m.extend(r);
    }
    led
}

/// A site's foe's kill tag: `dv.<plan>.<site>.<wave>.<layer>`.
pub fn delve_kill_tag(h: f64, i: f64, w: f64, ly: f64) -> String {
    use crate::js::num_str;
    let z = |x: f64| num_str(f64::from(to_int32(x)).max(0.0));
    format!("dv.{}.{}.{}.{}", num_str(h), num_str(i), z(w), z(ly))
}
/// `DELVE_KILL_TAG_RE`'s parts of a tag `(h, i, w, ly)`, or None.
pub fn delve_of_kill_tag(tag: &str) -> Option<[f64; 4]> {
    let parts: Vec<&str> = tag.strip_prefix("dv.")?.split('.').collect();
    let widths = [(1, 10), (1, 4), (1, 3), (1, 1)];
    if parts.len() != 4 {
        return None;
    }
    let mut out = [0.0; 4];
    for (i, p) in parts.iter().enumerate() {
        if p.len() < widths[i].0 || p.len() > widths[i].1 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        out[i] = p.parse().ok()?;
    }
    Some(out)
}
