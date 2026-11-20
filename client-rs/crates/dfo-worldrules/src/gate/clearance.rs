//! src/world/gate/gateClearance.js: the clearing the Oblivion Gate keeps from World of Daggerfall's pieces, and the clearings
//! an Elite Breach's arch, a fallen star and a Brass Fissure keep beside it. The gate does not move (every client rolls
//! the same spot from the day), so the rock yields: a whole site that reaches a clearing is refused at its pick, and a
//! piece whose box reaches one is not stood. Everything is in metres, pixel-local to the pixel the caller names: x east,
//! z north, (0, 0) its south-west corner, the row above it north.
//!
//! Left out: `gateClearMemo` (an identity cache the caller keeps; a Rust caller holds its set while its parts stand).
//! `gateSiteTest`'s returned closure is [`gate_site_check`], asked one site at a time.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use dfo_motor::jsmath;

use super::is_safe_integer;
use super::js_num_str;
use crate::js::hash32;

/// src/net/gate/gateLaw.js `PIXEL_M`: metres across a map pixel.
pub const PIXEL_M: f64 = 819.2;
/// The clearing about the gate's foot, metres: its stone, the way home's landing and room to walk round them.
pub const GATE_CLEAR_M: f64 = 24.0;
/// A flat's base is a point; it stands this much further off.
pub const WOD_FLAT_GATE_CLEAR_M: f64 = 2.0;
/// The faithful's circle keeps its own clearing about its centre, metres.
pub const RITE_CLEAR_M: f64 = 20.0;
/// An Elite Breach's arch keeps this about its foot, metres.
pub const EG_ARCH_ROCK_M: f64 = 14.0;
/// A fallen star keeps this about its heart, metres.
pub const STAR_ROCK_M: f64 = 28.0;
/// A Brass Fissure keeps this about its heart, metres.
pub const FISSURE_ROCK_M: f64 = 26.0;
/// The join between a set's members' keys.
pub const CLEAR_KEY_JOIN: &str = "|";
/// The reach's stride: each stood thing as [x0, z0, x1, z1, margin].
pub const GATE_REACH_STRIDE: usize = 5;
/// src/world/road/roadClearance.js `WOD_SITE_OBJECT_RADIUS_M`: a whole site's objects stand within this of their position.
pub const WOD_SITE_OBJECT_RADIUS_M: f64 = 8.0;

/// A box asks only the members on the pixels it reaches, this many metres past it (for the sums' rounding)...
const CELL_PAD: f64 = 1.0;
/// ...and a box or a member past this many pixels across asks or is asked by them all.
const CELL_SPAN: f64 = 8.0;

/// The faithful's circle's ring about the gate, metres (src/net/gate/gateRite.js).
const RITE_MIN_M: f64 = 90.0;
const RITE_MAX_M: f64 = 180.0;
const RITE_OFF_APPROACH_DEG: f64 = 50.0;
/// src/net/gate/gateLaw.js: the gate's roll salt and how far from its pixel's centre it may stand.
const GATE_SALT: f64 = 27_262.0;
const GATE_SPOT_SPREAD_M: f64 = 200.0;

/// src/net/gate/gateLaw.js `unit(day, k)`: roll `k` of a gate's day, in [0, 1).
fn gate_unit(day: f64, k: f64) -> f64 {
    f64::from(hash32(&[GATE_SALT, day, k])) / 4_294_967_296.0
}
/// src/net/gate/gateLaw.js `gateSpotLocal`: the gate's spot in its pixel, [east, north] metres.
fn gate_spot_local(day: f64) -> [f64; 2] {
    let a = gate_unit(day, 3.0) * 2.0 * std::f64::consts::PI;
    let r = jsmath::sqrt(gate_unit(day, 4.0)) * GATE_SPOT_SPREAD_M;
    [PIXEL_M / 2.0 + jsmath::cos(a) * r, PIXEL_M / 2.0 + jsmath::sin(a) * r]
}
/// src/net/gate/gateLaw.js `gateYaw`.
fn gate_yaw(day: f64) -> f64 {
    gate_unit(day, 8.0) * 2.0 * std::f64::consts::PI
}
/// src/net/gate/gateRite.js `riteLocalOf`: the faithful's circle, [east, north] metres in the gate's pixel. A copy of
/// dfo-events' `gate::rite::rite_local_of` (this crate does not depend on dfo-events).
pub fn rite_local_of(day: f64) -> [f64; 2] {
    let a = gate_unit(day, 16.0) * (90.0 - RITE_OFF_APPROACH_DEG) * (std::f64::consts::PI / 180.0);
    let d = RITE_MIN_M + gate_unit(day, 10.0) * (RITE_MAX_M - RITE_MIN_M);
    let [sx, sz] = gate_spot_local(day);
    let yaw = gate_yaw(day);
    let (c, s) = (jsmath::cos(yaw), jsmath::sin(yaw));
    let (ux, uz) = (PIXEL_M / 2.0 - sx, PIXEL_M / 2.0 - sz);
    let across = if c * ux - s * uz >= 0.0 { 1.0 } else { -1.0 };
    let through = if s * ux + c * uz >= 0.0 { 1.0 } else { -1.0 };
    let (lx, lz) = (across * d * jsmath::cos(a), through * d * jsmath::sin(a));
    [sx + c * lx + s * lz, sz - s * lx + c * lz]
}

/// What a clearing keeps about its heart.
#[derive(Clone, Debug, PartialEq)]
pub enum Reach {
    /// The gate's: GATE_CLEAR_M about its foot, and RITE_CLEAR_M about the faithful's circle (`rx`, `rz` in the gate's
    /// pixel; NaN when the day names none). `day` is the day it stands for.
    Gate { day: f64, rx: f64, rz: f64 },
    /// An arch's, a star's or a fissure's: its own reach about its heart, metres.
    Own(f64),
}

/// One clearing: its key (a built pixel remembers the key it was built against), its pixel and its heart there.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub key: String,
    pub px: f64,
    pub py: f64,
    pub x: f64,
    pub z: f64,
    pub reach: Reach,
}

/// The members indexed by the map pixels their clearings reach.
#[derive(Clone, Debug, Default)]
struct Cells {
    cells: HashMap<u64, Vec<usize>>,
    wide: Vec<usize>,
}

/// Several clearings at once: the members' keys joined, the members, and their index (made when first asked).
#[derive(Clone, Debug)]
pub struct ClearSet {
    pub key: String,
    pub list: Vec<Member>,
    cells: OnceLock<Cells>,
}

impl ClearSet {
    /// A set of `list`, keyed `key`.
    pub fn new(key: String, list: Vec<Member>) -> Self {
        ClearSet { key, list, cells: OnceLock::new() }
    }
}

/// A clearing: the gate's alone, or a set of them.
#[derive(Clone, Debug)]
pub enum Clear {
    One(Member),
    Set(ClearSet),
}

impl Clear {
    /// The key a built pixel is built against.
    pub fn key(&self) -> &str {
        match self {
            Clear::One(m) => &m.key,
            Clear::Set(s) => &s.key,
        }
    }
    /// Its members (a set's list, or the one).
    pub fn members(&self) -> &[Member] {
        match self {
            Clear::One(m) => std::slice::from_ref(m),
            Clear::Set(s) => &s.list,
        }
    }
}

/// The gate's site as src/systems/gate/gateSite.js answers it: the day, its pixel and its spot in it ([east, north]).
#[derive(Clone, Debug, PartialEq)]
pub struct GateSite {
    pub day: f64,
    pub px: f64,
    pub py: f64,
    pub spot: Option<Vec<f64>>,
}

/// `gateClearFor`: the clearing a gate site keeps, or None for no site or a malformed one. Its key names the day and
/// the pixel; the faithful's circle is the day's (NaN for a day that is no whole number).
pub fn gate_clear_for(site: Option<&GateSite>) -> Option<Member> {
    let site = site?;
    if !is_safe_integer(site.px) || !is_safe_integer(site.py) {
        return None;
    }
    let spot = site.spot.as_ref()?;
    let x = spot.first().copied().unwrap_or(f64::NAN);
    let z = spot.get(1).copied().unwrap_or(f64::NAN);
    if !x.is_finite() || !z.is_finite() {
        return None;
    }
    let [rx, rz] = if is_safe_integer(site.day) { rite_local_of(site.day) } else { [f64::NAN, f64::NAN] };
    Some(Member {
        key: format!("{}:{},{}", js_num_str(site.day), js_num_str(site.px), js_num_str(site.py)),
        px: site.px,
        py: site.py,
        x,
        z,
        reach: Reach::Gate { day: site.day, rx, rz },
    })
}

/// `gatePointIn`: a member's heart in pixel (px, py)'s own frame.
pub fn gate_point_in(c: &Member, px: f64, py: f64) -> [f64; 2] {
    [(c.px - px) * PIXEL_M + c.x, (py - c.py) * PIXEL_M + c.z]
}
/// `ritePointIn`: the faithful's circle in pixel (px, py)'s own frame (NaN for a member with none).
pub fn rite_point_in(c: &Member, px: f64, py: f64) -> [f64; 2] {
    let (rx, rz) = match c.reach {
        Reach::Gate { rx, rz, .. } => (rx, rz),
        Reach::Own(_) => (f64::NAN, f64::NAN),
    };
    [(c.px - px) * PIXEL_M + rx, (py - c.py) * PIXEL_M + rz]
}

/// Does the box come within `r` of (cx, cz)? Its nearest point, measured on the ground.
#[allow(clippy::too_many_arguments)]
fn box_near(cx: f64, cz: f64, x0: f64, z0: f64, x1: f64, z1: f64, r: f64) -> bool {
    let dx = jsmath::max(jsmath::max(x0 - cx, 0.0), cx - x1);
    let dz = jsmath::max(jsmath::max(z0 - cz, 0.0), cz - z1);
    dx * dx + dz * dz <= r * r
}

/// One member's question (boxNearGate on a gate's record or an arch's).
#[allow(clippy::too_many_arguments)]
fn member_near(c: &Member, px: f64, py: f64, x0: f64, z0: f64, x1: f64, z1: f64, margin: f64) -> bool {
    let [gx, gz] = gate_point_in(c, px, py);
    match c.reach {
        Reach::Own(r) if r.is_finite() => box_near(gx, gz, x0, z0, x1, z1, r + margin),
        _ => {
            if box_near(gx, gz, x0, z0, x1, z1, GATE_CLEAR_M + margin) {
                return true;
            }
            let Reach::Gate { rx, rz, .. } = c.reach else { return false };
            if !rx.is_finite() || !rz.is_finite() {
                return false;
            }
            let [cx, cz] = rite_point_in(c, px, py);
            box_near(cx, cz, x0, z0, x1, z1, RITE_CLEAR_M + margin)
        }
    }
}

/// A member's points and their reach: the gate's foot and its circle, or the one heart.
fn reach_of(c: &Member) -> Vec<[f64; 3]> {
    match c.reach {
        Reach::Own(r) if r.is_finite() => vec![[c.x, c.z, r]],
        Reach::Gate { rx, rz, .. } if rx.is_finite() && rz.is_finite() => {
            vec![[c.x, c.z, GATE_CLEAR_M], [rx, rz, RITE_CLEAR_M]]
        }
        _ => vec![[c.x, c.z, GATE_CLEAR_M]],
    }
}

/// A pixel cell's key (`cx * 1_000_003 + cy`, -0 and +0 one key as a JS Map has them).
fn cell_key(cx: f64, cy: f64) -> u64 {
    (cx * 1_000_003.0 + cy + 0.0).to_bits()
}

/// Each whole step from `a` to `b`, inclusive (none when `b < a`).
fn steps(a: f64, b: f64) -> impl Iterator<Item = f64> {
    let n = if b >= a { (b - a).floor() as i64 } else { -1 };
    (0..=n).map(move |k| a + k as f64)
}

fn cells_of(set: &ClearSet) -> &Cells {
    set.cells.get_or_init(|| {
        let mut idx = Cells::default();
        for (i, c) in set.list.iter().enumerate() {
            let mut keys = Vec::new();
            let mut wide = false;
            for [x, z, r] in reach_of(c) {
                let c0 = c.px + jsmath::floor((x - r - CELL_PAD) / PIXEL_M);
                let c1 = c.px + jsmath::floor((x + r + CELL_PAD) / PIXEL_M);
                let r0 = c.py - jsmath::floor((z + r + CELL_PAD) / PIXEL_M);
                let r1 = c.py - jsmath::floor((z - r - CELL_PAD) / PIXEL_M);
                if !(c1 - c0 <= CELL_SPAN && r1 - r0 <= CELL_SPAN) {
                    wide = true;
                    break;
                }
                for cx in steps(c0, c1) {
                    for cy in steps(r0, r1) {
                        keys.push(cell_key(cx, cy));
                    }
                }
            }
            if wide {
                idx.wide.push(i);
                continue;
            }
            keys.sort_unstable();
            keys.dedup();
            for k in keys {
                idx.cells.entry(k).or_default().push(i);
            }
        }
        idx
    })
}

/// A set's question, asked of the members on the pixels the box reaches, its margin and CELL_PAD past it.
#[allow(clippy::too_many_arguments)]
fn set_near(set: &ClearSet, px: f64, py: f64, x0: f64, z0: f64, x1: f64, z1: f64, margin: f64) -> bool {
    let near = |c: &Member| member_near(c, px, py, x0, z0, x1, z1, margin);
    let idx = cells_of(set);
    if idx.wide.iter().any(|&i| near(&set.list[i])) {
        return true;
    }
    let pad = margin + CELL_PAD;
    let c0 = px + jsmath::floor((jsmath::min(x0, x1) - pad) / PIXEL_M);
    let c1 = px + jsmath::floor((jsmath::max(x0, x1) + pad) / PIXEL_M);
    let r0 = py - jsmath::floor((jsmath::max(z0, z1) + pad) / PIXEL_M);
    let r1 = py - jsmath::floor((jsmath::min(z0, z1) - pad) / PIXEL_M);
    if !(c1 - c0 <= CELL_SPAN && r1 - r0 <= CELL_SPAN) {
        return set.list.iter().any(near);
    }
    for cx in steps(c0, c1) {
        for cy in steps(r0, r1) {
            if let Some(at) = idx.cells.get(&cell_key(cx, cy)) {
                if at.iter().any(|&i| near(&set.list[i])) {
                    return true;
                }
            }
        }
    }
    false
}

/// `boxNearGate`: does the box [x0,x1] x [z0,z1] (pixel-local to (px, py), free to reach past its edges) come within
/// the clearing, and `margin` more? None answers false: no gate to keep off.
#[allow(clippy::too_many_arguments)]
pub fn box_near_gate(clear: Option<&Clear>, px: f64, py: f64, x0: f64, z0: f64, x1: f64, z1: f64, margin: f64) -> bool {
    match clear {
        None => false,
        Some(Clear::Set(s)) => set_near(s, px, py, x0, z0, x1, z1, margin),
        Some(Clear::One(c)) => member_near(c, px, py, x0, z0, x1, z1, margin),
    }
}

/// `pointNearGate`: a point with a margin.
pub fn point_near_gate(clear: Option<&Clear>, px: f64, py: f64, x: f64, z: f64, margin: f64) -> bool {
    box_near_gate(clear, px, py, x, z, x, z, margin)
}

/// One standing thing a clearing may come from: its id, its pixel and its heart there.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub id: String,
    pub px: f64,
    pub py: f64,
    pub x: f64,
    pub z: f64,
}

/// JS string order (by UTF-16 code units).
fn js_str_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// One kind of member's clearings in their ids' order; a malformed or repeated one is left out.
fn members_from(items: &[Placed], prefix: &str, r: f64) -> Vec<Member> {
    let mut sorted: Vec<&Placed> = items.iter().collect();
    sorted.sort_by(|p, q| js_str_cmp(&p.id, &q.id));
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for a in sorted {
        if seen.contains(&a.id)
            || !is_safe_integer(a.px)
            || !is_safe_integer(a.py)
            || !a.x.is_finite()
            || !a.z.is_finite()
        {
            continue;
        }
        seen.insert(a.id.clone());
        out.push(Member { key: format!("{prefix}{}", a.id), px: a.px, py: a.py, x: a.x, z: a.z, reach: Reach::Own(r) });
    }
    out
}

/// `gateClearSet`: the clearings now, as one. None for none; the gate's own record for the gate alone; else a set
/// keyed by its members' keys joined (the gate's first, then the arches', the stars' and the fissures', each by id).
pub fn gate_clear_set(
    gate: Option<&Member>,
    arches: &[Placed],
    stars: &[Placed],
    fissures: &[Placed],
) -> Option<Clear> {
    let mut list: Vec<Member> = gate.cloned().into_iter().collect();
    list.extend(members_from(arches, "eg:", EG_ARCH_ROCK_M));
    list.extend(members_from(stars, "star:", STAR_ROCK_M));
    list.extend(members_from(fissures, "brass:", FISSURE_ROCK_M));
    if list.is_empty() {
        return None;
    }
    if list.len() == 1 && gate.is_some() {
        return list.pop().map(Clear::One);
    }
    let key = list.iter().map(|c| c.key.as_str()).collect::<Vec<_>>().join(CLEAR_KEY_JOIN);
    Some(Clear::Set(ClearSet::new(key, list)))
}

/// src/world/road/roadClearance.js `wodPiecewise`: a rock field or a mountain (not a cave's rocks) answers piece by piece, with its
/// meshes, at placement - not whole at its pick.
pub fn wod_piecewise(prefab_name: Option<&str>) -> bool {
    let n = prefab_name.unwrap_or("");
    n.starts_with("WOD_Mountain_") || n.strip_prefix("WOD_Rocks_").is_some_and(|rest| !rest.starts_with("Cave"))
}

/// `wodSiteOffGate`: is a whole World of Daggerfall site (its objects' offsets [x, z] from its rect's corner, the rect
/// at `rect` [x, y] in terrain tiles) clear of the clearing? Each object at its own position, grown by the site margin.
#[allow(clippy::too_many_arguments)]
pub fn wod_site_off_gate(
    clear: Option<&Clear>,
    px: f64,
    py: f64,
    prefab_name: Option<&str>,
    objs: &[[f64; 2]],
    rect: [f64; 2],
    tile_m: f64,
) -> bool {
    if clear.is_none() || wod_piecewise(prefab_name) {
        return true;
    }
    !objs.iter().any(|o| {
        point_near_gate(clear, px, py, rect[0] * tile_m + o[0], rect[1] * tile_m + o[1], WOD_SITE_OBJECT_RADIUS_M)
    })
}

/// A pixel build's ledger: whether a clearing cost it a site, and the reach of what it stands (GATE_REACH_STRIDE a
/// thing).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GateLedger {
    pub refused: bool,
    pub reach: Vec<f64>,
}

/// `gateSiteTest`'s question for one site: refused (and the ledger says the clearing cost the pixel something), or let
/// stand (a whole site's objects go into the ledger's reach, for the sweep to ask of the next clearing).
#[allow(clippy::too_many_arguments)]
pub fn gate_site_check(
    clear: Option<&Clear>,
    px: f64,
    py: f64,
    ledger: &mut GateLedger,
    prefab_name: Option<&str>,
    objs: &[[f64; 2]],
    rect: [f64; 2],
    tile_m: f64,
) -> bool {
    if !wod_site_off_gate(clear, px, py, prefab_name, objs, rect, tile_m) {
        ledger.refused = true;
        return false;
    }
    if !wod_piecewise(prefab_name) {
        for o in objs {
            let (x, z) = (rect[0] * tile_m + o[0], rect[1] * tile_m + o[1]);
            ledger.reach.extend_from_slice(&[x, z, x, z, WOD_SITE_OBJECT_RADIUS_M]);
        }
    }
    true
}

/// `reachNearGate`: does anything a built pixel stands (its reach) come within the clearing?
pub fn reach_near_gate(reach: &[f64], clear: Option<&Clear>, px: f64, py: f64) -> bool {
    clear.is_some()
        && reach.chunks_exact(GATE_REACH_STRIDE).any(|r| box_near_gate(clear, px, py, r[0], r[1], r[2], r[3], r[4]))
}

/// A built pixel as the sweep asks it: its key, its pixel, the clearing's key it was built against, whether a clearing
/// cost it a site or a piece, and the reach of what it stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltPixel {
    pub key: String,
    pub px: f64,
    pub py: f64,
    pub gate_clear_key: Option<String>,
    pub gate_refused: bool,
    pub wod_reach: Vec<f64>,
}

/// `createGateClearSweep`: which built pixels are built again when the clearing turns. A pixel built against another
/// clearing is built again if a clearing gone had cost it something, or if what it stands reaches one come; else it is
/// marked current.
#[derive(Clone, Debug, Default)]
pub struct GateClearSweep {
    swept: Option<String>,
    due: Vec<String>,
}

impl GateClearSweep {
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&mut self, k: &str) {
        if !self.due.iter().any(|d| d == k) {
            self.due.push(k.to_string());
        }
    }

    /// A pixel `k` published, built against `key`: asked again if the sweep has moved on since its build began.
    pub fn published(&mut self, k: &str, key: Option<&str>) {
        if key != self.swept.as_deref() {
            self.add(k);
        }
    }

    /// One sweep: `clear` the clearing now, `built` the built pixels in their order. Answers the keys of the pixels to
    /// build again; the others asked are marked current.
    pub fn step(&mut self, clear: Option<&Clear>, built: &mut [BuiltPixel]) -> Vec<String> {
        let key = clear.map(|c| c.key().to_string());
        if key != self.swept {
            self.swept = key.clone();
            for p in built.iter() {
                let k = p.key.clone();
                self.add(&k);
            }
        }
        let mut again = Vec::new();
        let now: &[Member] = clear.map(Clear::members).unwrap_or(&[]);
        let now_keys: HashSet<&str> = now.iter().map(|c| c.key.as_str()).collect();
        let mut come_of: HashMap<String, (Option<Clear>, bool)> = HashMap::new();
        for k in std::mem::take(&mut self.due) {
            let Some(p) = built.iter_mut().find(|p| p.key == k) else { continue };
            if p.gate_clear_key == key {
                continue;
            }
            let was = p.gate_clear_key.clone().unwrap_or_default();
            let (come, gone) = come_of.entry(was.clone()).or_insert_with(|| {
                let had: HashSet<&str> = was.split(CLEAR_KEY_JOIN).filter(|s| !s.is_empty()).collect();
                let list: Vec<Member> = now.iter().filter(|c| !had.contains(c.key.as_str())).cloned().collect();
                let gone = had.iter().any(|x| !now_keys.contains(x));
                (Some(Clear::Set(ClearSet::new(String::new(), list))), gone)
            });
            if (*gone && p.gate_refused) || reach_near_gate(&p.wod_reach, come.as_ref(), p.px, p.py) {
                again.push(p.key.clone());
            } else {
                p.gate_clear_key = key.clone();
            }
        }
        again
    }

    /// The key last swept to, and how many pixels wait to be asked.
    pub fn state(&self) -> (Option<&str>, usize) {
        (self.swept.as_deref(), self.due.len())
    }
}
