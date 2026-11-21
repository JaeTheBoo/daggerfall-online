//! src/world/superDungeon/sdDungeon.js's Rift placement: where an Abyss Dungeon's end stands the Rift (its candidates, its ring sized to its
//! hall and swept clear, its face square to the hall's long line), the Return beside it, the landing back from the
//! Hour, the Way Through ahead of a player, the walk-in test, and the Rift's look by its record. The collider's
//! answers come in as closures; every client asks the same rays in the same order and stands the same.

use super::rift::rift_centre_y;
use crate::dungeon::RDB_SIDE;
use crate::dungeon_dress::DressBlock;
use crate::makers::js::{cos, hypot, sin, PI};
use crate::GLOBAL_SCALE;

pub type V3 = [f64; 3];

pub const SD_RIFT_SIZE_M: f64 = 7.0;
pub const SD_RIFT_MIN_M: f64 = 2.6;
pub const SD_RIFT_AIR_M: f64 = 0.3;
pub const SD_RIFT_PROBE_M: f64 = 12.0;
pub const SD_RIFT_SHIFT_M: f64 = 1.5;
pub const SD_CHEST_M: f64 = 1.2;
pub const SD_STEP_M: f64 = 0.6;
pub const SD_RIFT_REACH_M: f64 = 1.2;
pub const SD_RETURN_REACH_M: f64 = 0.7;
/// The Return's size (w, h).
pub const SD_RETURN_SIZE: (f64, f64) = (1.3, 2.3);
pub const SD_RETURN_GAP_M: f64 = 1.2;
pub const SD_SWEEP_HALVINGS: usize = 8;
pub const SD_RIFT_FACE_M: f64 = 2.0 * SD_RIFT_PROBE_M;
pub const SD_LANDING_PAST_M: f64 = 1.5;
pub const SD_LANDING_CLEAR_M: f64 = 0.4;
pub const SD_THROUGH_SIZE_M: f64 = SD_RIFT_MIN_M;
pub const SD_THROUGH_AHEAD_M: f64 = 3.0;
pub const SD_THROUGH_NEAR_RIFT_M: f64 = 12.0;
pub const SD_THROUGH_PASS_M: f64 = 0.8;
/// src/net/superDungeon/sdLaw.js SD_COLLAPSE_MS: how long the Hollow stands after the kill.
pub const SD_COLLAPSE_MS: f64 = 3.0 * 60.0 * 1000.0;

/// SD_RIFT_TOP: the ring's top over its foot, as a share of its size (it hovers).
pub fn sd_rift_top() -> f64 {
    rift_centre_y(1.0) + 0.5
}

/// The collider's answers: `floor` the floor's height under a point (None: none near), `ray` the clear distance along
/// a unit direction (None: nothing within `max`), `water` the block's surface at (x, z) where the probe knows one.
pub struct SdProbe<'a> {
    pub floor: &'a dyn Fn(V3) -> Option<f64>,
    pub ray: &'a dyn Fn(V3, V3, f64) -> Option<f64>,
    pub water: Option<&'a dyn Fn(f64, f64) -> Option<f64>>,
}

/// An enemy marker in the dungeon's frame, and whether it is a list's Elite copy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyMark {
    pub at: V3,
    pub elite_copy: bool,
}

fn is_border_name(name: &str) -> bool {
    name.starts_with(['b', 'B'])
}

/// sdEndMarks: the end's candidates: the enemy markers (no Elite copies) of interior blocks, else every enemy
/// marker, else every block's start markers; the dry ones first where any is dry (`floor_of` the floor under one,
/// else its own height).
pub fn sd_end_marks(enemies: &[EnemyMark], blocks: &[DressBlock], floor_of: Option<&dyn Fn(V3) -> f64>) -> Vec<V3> {
    let marks: Vec<V3> =
        enemies.iter().filter(|e| !e.elite_copy && e.at[0].is_finite() && e.at[2].is_finite()).map(|e| e.at).collect();
    let block_of = |m: &V3| {
        blocks.iter().find(|b| {
            m[0] >= b.origin_x && m[0] < b.origin_x + RDB_SIDE && m[2] >= b.origin_z && m[2] < b.origin_z + RDB_SIDE
        })
    };
    let wet = |m: &V3| match block_of(m).and_then(|b| b.layout.as_ref()?.water_level) {
        Some(level) => floor_of.map_or(m[1], |f| f(*m)) < -level * GLOBAL_SCALE,
        None => false,
    };
    let dry_first = |list: Vec<V3>| {
        let dry: Vec<V3> = list.iter().copied().filter(|m| !wet(m)).collect();
        if dry.is_empty() {
            list
        } else {
            dry
        }
    };
    let inner: Vec<V3> =
        marks.iter().copied().filter(|m| !is_border_name(block_of(m).map_or("", |b| &b.name))).collect();
    if !inner.is_empty() {
        return dry_first(inner);
    }
    if !marks.is_empty() {
        return dry_first(marks);
    }
    let mut out = Vec::new();
    for b in blocks {
        for m in b.layout.as_ref().map_or(&[][..], |l| &l.start_markers[..]) {
            if m[0].is_finite() && m[2].is_finite() {
                out.push([m[0] + b.origin_x, m[1], m[2] + b.origin_z]);
            }
        }
    }
    dry_first(out)
}

/// sdRiftFit: the ring's size in a hall `headroom` high whose nearest wall is `clear` off its axis (an unmeasured
/// side, not finite, asks nothing).
pub fn sd_rift_fit(headroom: f64, clear: f64) -> f64 {
    let h = if headroom.is_finite() { (headroom - SD_RIFT_AIR_M) / sd_rift_top() } else { SD_RIFT_SIZE_M };
    let w = if clear.is_finite() { 2.0 * (clear - SD_RIFT_AIR_M) } else { SD_RIFT_SIZE_M };
    SD_RIFT_MIN_M.max(SD_RIFT_SIZE_M.min(h).min(w))
}

fn bearings() -> [V3; 8] {
    std::array::from_fn(|k| [cos((k as f64 * PI) / 4.0), 0.0, sin((k as f64 * PI) / 4.0)])
}

fn fit_at(at: V3, probe: &SdProbe) -> f64 {
    let up = (probe.ray)([at[0], at[1] + 0.1, at[2]], [0.0, 1.0, 0.0], SD_RIFT_PROBE_M);
    let mut clear = f64::INFINITY;
    for dir in bearings() {
        if let Some(d) = (probe.ray)([at[0], at[1] + SD_CHEST_M, at[2]], dir, SD_RIFT_PROBE_M) {
            clear = clear.min(d);
        }
    }
    sd_rift_fit(up.map_or(f64::INFINITY, |u| u + 0.1), clear)
}

/// A spot `r` along `dir` from `from` on its own floor (or, `lower`, any floor below), with a clear line to it.
fn beside_on(from: V3, dir: V3, r: f64, probe: &SdProbe, lower: bool) -> Option<V3> {
    if (probe.ray)([from[0], from[1] + SD_CHEST_M, from[2]], dir, r + SD_RIFT_AIR_M).is_some() {
        return None;
    }
    let (x, z) = (from[0] + dir[0] * r, from[2] + dir[2] * r);
    let y = (probe.floor)([x, from[1], z])?;
    let step = if lower { y - from[1] } else { (y - from[1]).abs() };
    (step <= SD_STEP_M).then_some([x, y, z])
}

/// A placed ring: its foot, size and face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub at: V3,
    pub size: f64,
    pub face: V3,
}

fn ring_at(at: V3, probe: &SdProbe, floor: f64) -> Option<Ring> {
    let fit = fit_at(at, probe);
    if fit <= floor {
        return None;
    }
    let face = sd_rift_face(at, fit, probe);
    Some(Ring { at, size: sd_rift_sweep(at, fit, face, probe), face })
}

/// sdRiftPlace: about the end's `foot`, the spot whose hall stands the widest ring (the end, then eight bearings at
/// SD_RIFT_SHIFT_M and twice it, on its own floor; the first of a tie).
pub fn sd_rift_place(foot: V3, probe: &SdProbe) -> Ring {
    let mut best = ring_at(foot, probe, f64::NEG_INFINITY).expect("any ring beats -inf");
    for r in [SD_RIFT_SHIFT_M, 2.0 * SD_RIFT_SHIFT_M] {
        for dir in bearings() {
            if best.size >= SD_RIFT_SIZE_M {
                return best;
            }
            let Some(at) = beside_on(foot, dir, r, probe, false) else { continue };
            if let Some(ring) = ring_at(at, probe, best.size).filter(|g| g.size > best.size) {
                best = ring;
            }
        }
    }
    best
}

/// Whether the ring's disc at `size` stands clear in its face's plane (the upper half, from its hovering centre).
fn disc_clear(at: V3, size: f64, face: V3, probe: &SdProbe) -> bool {
    let r = size / 2.0;
    let c = [at[0], at[1] + rift_centre_y(size), at[2]];
    [0.0, 1.0, 2.0, 3.0, 5.0, 6.0, 7.0, 8.0].iter().all(|&k| {
        let a = (k * PI) / 8.0;
        let across = cos(a);
        (probe.ray)(c, [-face[2] * across, sin(a), face[0] * across], r + SD_RIFT_AIR_M).is_none()
    })
}

/// sdRiftSweep: the largest size up to `size` whose disc stands clear, by halving, never under SD_RIFT_MIN_M.
pub fn sd_rift_sweep(at: V3, size: f64, face: V3, probe: &SdProbe) -> f64 {
    if disc_clear(at, size, face, probe) {
        return size;
    }
    let (mut lo, mut hi) = (SD_RIFT_MIN_M, size);
    for _ in 0..SD_SWEEP_HALVINGS {
        let mid = (lo + hi) / 2.0;
        if disc_clear(at, mid, face, probe) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// sdRiftFace: square to the hall's long line (the opposite pair of chest rays reaching farthest together, the first
/// of a tie), unless the ring's own plane is short at half its height, when the next pair is taken.
pub fn sd_rift_face(at: V3, size: f64, probe: &SdProbe) -> V3 {
    let b = bearings();
    let reach: Vec<f64> = b
        .iter()
        .map(|&dir| (probe.ray)([at[0], at[1] + SD_CHEST_M, at[2]], dir, SD_RIFT_FACE_M).unwrap_or(SD_RIFT_FACE_M))
        .collect();
    let mut pairs = [0usize, 1, 2, 3];
    dfo_js::sort_by(&mut pairs, |&a, &c| {
        let d = reach[c] + reach[c + 4] - (reach[a] + reach[a + 4]);
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            a as f64 - c as f64
        }
    });
    for &k in &pairs {
        let (along, back) = (b[(k + 2) % 8], b[(k + 6) % 8]);
        let half = [at[0], at[1] + size / 2.0, at[2]];
        let room = (probe.ray)(half, along, size)
            .unwrap_or(f64::INFINITY)
            .min((probe.ray)(half, back, size).unwrap_or(f64::INFINITY));
        if room >= size / 2.0 + SD_RIFT_AIR_M {
            return b[k];
        }
    }
    b[pairs[0]]
}

/// sdReturnPlace: beside the Rift, SD_RETURN_GAP_M past its rim on the first clear bearing on its floor, else 1.5 m
/// out, else the same onto a lower floor, else on the ring's own foot.
pub fn sd_return_place(rift: &Ring, probe: &SdProbe) -> V3 {
    for lower in [false, true] {
        for r in [rift.size / 2.0 + SD_RETURN_GAP_M, 1.5] {
            for dir in bearings() {
                if let Some(at) = beside_on(rift.at, dir, r, probe, lower) {
                    return at;
                }
            }
        }
    }
    rift.at
}

/// sdLandingPlace: where one back from the Hour stands: past the Return away from the Rift, else clear of both
/// portals' reach on the Return's floor, else the Return's foot.
pub fn sd_landing_place(rift: &Ring, ret: V3, probe: &SdProbe) -> V3 {
    let (dx, dz) = (ret[0] - rift.at[0], ret[2] - rift.at[2]);
    let len = hypot(&[dx, dz]);
    if len > 1e-6 {
        if let Some(at) = beside_on(ret, [dx / len, 0.0, dz / len], SD_LANDING_PAST_M, probe, false) {
            return at;
        }
    }
    let off = |at: V3| hypot(&[at[0] - rift.at[0], at[2] - rift.at[2]]);
    for dir in bearings() {
        if let Some(at) = beside_on(ret, dir, SD_LANDING_PAST_M, probe, false).filter(|&a| off(a) > len) {
            return at;
        }
    }
    let rift_clear = SD_RIFT_REACH_M.min(rift.size / 4.0) + SD_LANDING_CLEAR_M;
    for r in [SD_LANDING_PAST_M, SD_RETURN_REACH_M + SD_LANDING_CLEAR_M] {
        for dir in bearings() {
            if let Some(at) = beside_on(ret, dir, r, probe, false).filter(|&a| off(a) >= rift_clear) {
                return at;
            }
        }
    }
    ret
}

/// sdThroughPlace: the Way Through about the floor under `feet` by the heading `yaw` (forward [sin, 0, cos]): the
/// first spot ahead or beside on my own floor where its ring stands whole, its face to me; None with my feet off
/// their floor or no such spot.
pub fn sd_through_place(feet: V3, yaw: f64, probe: &SdProbe) -> Option<Ring> {
    let size = SD_THROUGH_SIZE_M;
    let a0 = if yaw.is_finite() { yaw } else { 0.0 };
    let ground = (probe.floor)(feet)?;
    if (ground - feet[1]).abs() > SD_STEP_M {
        return None;
    }
    let foot = [feet[0], ground, feet[2]];
    for r in [SD_THROUGH_AHEAD_M, SD_THROUGH_AHEAD_M / 2.0] {
        for k in [1.0, -1.0, 0.0, 2.0, -2.0, 3.0, -3.0, 4.0] {
            let da = (k * PI) / 4.0;
            let dir = [sin(a0 + da), 0.0, cos(a0 + da)];
            let Some(at) = beside_on(foot, dir, r, probe, false) else { continue };
            let face = [-dir[0], 0.0, -dir[2]];
            if stands_whole(at, size, face, probe) {
                return Some(Ring { at, size, face });
            }
        }
    }
    None
}

fn stands_whole(at: V3, size: f64, face: V3, probe: &SdProbe) -> bool {
    if !disc_clear(at, size, face, probe) {
        return false;
    }
    let r = size / 2.0;
    let cy = at[1] + rift_centre_y(size);
    if (probe.ray)([at[0], cy, at[2]], [0.0, 1.0, 0.0], r + SD_RIFT_AIR_M).is_some() {
        return false;
    }
    let chest = [at[0], at[1] + SD_CHEST_M, at[2]];
    let past = r + SD_RIFT_AIR_M + SD_THROUGH_PASS_M;
    if (probe.ray)(chest, [-face[2], 0.0, face[0]], past).is_some()
        && (probe.ray)(chest, [face[2], 0.0, -face[0]], past).is_some()
    {
        return false;
    }
    match probe.water.and_then(|w| w(at[0], at[2])) {
        Some(water) => at[1] >= water,
        None => true,
    }
}

/// inSdPortal: whether `feet` stand within `reach` of the portal's axis, between its foot (less a step) and its top.
pub fn in_sd_portal(feet: V3, at: V3, reach: f64, height: f64) -> bool {
    let (dx, dz) = (feet[0] - at[0], feet[2] - at[2]);
    dx * dx + dz * dz <= reach * reach && feet[1] >= at[1] - SD_STEP_M && feet[1] <= at[1] + height
}

/// A Hollow's record as the look reads it (src/net/superDungeon/sdLaw.js SdRecord): its slot, phase word, fade time and kill time (ms).
#[derive(Clone, Debug, PartialEq)]
pub struct SdRec {
    pub s: u32,
    pub ph: String,
    pub until: f64,
    pub fell_at: Option<f64>,
}

/// src/net/superDungeon/sdLaw.js sdPhase: the record's phase at `now` ('gone' once faded or collapsed).
fn sd_phase(rec: &SdRec, now: f64) -> &str {
    if rec.s == 0 || rec.ph == "gone" {
        return "gone";
    }
    if let Some(f) = rec.fell_at {
        return if now < f + SD_COLLAPSE_MS { "fell" } else { "gone" };
    }
    if now < rec.until {
        &rec.ph
    } else {
        "gone"
    }
}

/// The Rift's look: its state, the iris's aperture, the gear's ticks a second, the studs lit and embers going, the
/// brass's tone and its light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiftLook {
    pub state: &'static str,
    pub aperture: f64,
    pub tick_hz: f64,
    pub studs: u32,
    pub ember: u32,
    pub tone: &'static str,
    pub light: f64,
}

pub const SD_RIFT_OPEN_LOOK: RiftLook =
    RiftLook { state: "open", aperture: 1.0, tick_hz: 1.0, studs: 24, ember: 0, tone: "gold", light: 1.0 };
pub const SD_RIFT_NOT_YET: RiftLook =
    RiftLook { state: "notyet", aperture: 0.07, tick_hz: 0.0, studs: 0, ember: 0, tone: "gold", light: 0.3 };
pub const SD_RIFT_CLOSED: RiftLook =
    RiftLook { state: "closed", aperture: 0.0, tick_hz: 0.0, studs: 0, ember: 0, tone: "cold", light: 0.0 };
pub const SD_RIFT_REFUSED: RiftLook =
    RiftLook { state: "refused", aperture: 0.0, tick_hz: 0.0, studs: 0, ember: 0, tone: "red", light: 0.3 };

/// riftLook: what the Rift shows for the Hollow `s` at `now`, by the hub's record (None: not heard).
pub fn rift_look(rec: Option<&SdRec>, s: u32, now: f64, entered: bool, fallen: bool) -> RiftLook {
    let Some(rec) = rec else { return SD_RIFT_NOT_YET };
    if rec.s != s {
        return SD_RIFT_CLOSED;
    }
    if fallen {
        return SD_RIFT_REFUSED;
    }
    match sd_phase(rec, now) {
        "found" => {
            let studs = ((rec.until - now) / 3600000.0).ceil().clamp(1.0, 24.0) as u32;
            RiftLook { studs, ..SD_RIFT_OPEN_LOOK }
        }
        "risen" => SD_RIFT_NOT_YET,
        "fell" => {
            let fell_at = rec.fell_at.expect("fell has a kill time");
            let left = ((fell_at + SD_COLLAPSE_MS - now) / SD_COLLAPSE_MS).clamp(0.0, 1.0);
            let lit = (left * 24.0).ceil() as u32;
            RiftLook {
                state: "collapse",
                aperture: if entered { 1.0 / 3.0 + (2.0 / 3.0) * left } else { 0.0 },
                tick_hz: 2.0,
                studs: lit,
                ember: 24 - lit,
                tone: if entered { "gold" } else { "ember" },
                light: if entered { 0.5 + 0.5 * left } else { 0.3 },
            }
        }
        _ => SD_RIFT_CLOSED,
    }
}
