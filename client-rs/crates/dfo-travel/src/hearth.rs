//! The world's own fires (src/systems/survival/hearth.js): which of the lights archive's flats are a fire you can cook
//! over, the eye's box over one, and the nearest within reach.

pub const HEARTH_ARCHIVE: f64 = 210.0;
/// How far a world fire can matter, per horizontal axis.
pub const HEARTH_NEAR: f64 = 16.0;
/// The bowl of fire, the flame, the brazier.
pub const HEARTH_RECORDS: [f64; 3] = [0.0, 1.0, 20.0];

pub fn is_hearth_flat(archive: f64, record: Option<f64>) -> bool {
    archive == HEARTH_ARCHIVE && record.is_some_and(|r| HEARTH_RECORDS.contains(&r))
}

/// A host's flat or light: its archive (210 when none) and record, its flame, and its sprite where measured.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flat {
    pub archive: Option<f64>,
    pub record: Option<f64>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub foot: Option<f64>,
    pub w: Option<f64>,
    pub h: Option<f64>,
}
/// A hearth: its flame, and the sprite it stands as.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hearth {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub foot: Option<f64>,
    pub w: Option<f64>,
    pub h: Option<f64>,
}
/// The hearths among a host's flats (`collectHearths`); a hole in the list is skipped.
pub fn collect_hearths(flats: &[Option<Flat>]) -> Vec<Hearth> {
    flats
        .iter()
        .flatten()
        .filter(|f| is_hearth_flat(f.archive.unwrap_or(HEARTH_ARCHIVE), f.record))
        .map(|f| Hearth { x: f.x, y: f.y, z: f.z, foot: f.foot, w: f.w, h: f.h })
        .collect()
}
/// The eye's box over a hearth (`hearthAabb`): its sprite, `w` square and `h` tall on its foot; none unmeasured.
pub fn hearth_aabb(h: &Hearth) -> Option<([f64; 3], [f64; 3])> {
    let (foot, w, hh) = (h.foot?, h.w?, h.h?);
    if ![h.x, h.z, foot, w, hh].iter().all(|v| v.is_finite()) || w <= 0.0 || hh <= 0.0 {
        return None;
    }
    let r = w / 2.0;
    Some(([h.x - r, foot, h.z - r], [h.x + r, foot + hh, h.z + r]))
}
/// How much of the list is live: all of it for a negative `n`.
fn live(len: usize, n: f64) -> usize {
    if n < 0.0 {
        len
    } else if n.is_nan() {
        0
    } else {
        n.min(len as f64).ceil() as usize
    }
}
/// The nearest hearth within `reach` of `pos` (`nearestHearth`), by index; `n` how much of the list is live.
pub fn nearest_hearth(hearths: &[Hearth], pos: [f64; 3], reach: f64, n: f64) -> Option<usize> {
    let mut best = None;
    let mut best_d = reach;
    for (i, h) in hearths.iter().enumerate().take(live(hearths.len(), n)) {
        let d = dfo_motor::jsmath::hypot3(h.x - pos[0], h.y - pos[1], h.z - pos[2]);
        if d <= best_d {
            best = Some(i);
            best_d = d;
        }
    }
    best
}
/// Any hearth within `reach` of `pos` (`hearthNear`): the first hit.
pub fn hearth_near(hearths: &[Hearth], pos: [f64; 3], reach: f64, n: f64) -> bool {
    hearths.iter().take(live(hearths.len(), n)).any(|h| {
        let (dx, dy, dz) = (h.x - pos[0], h.y - pos[1], h.z - pos[2]);
        dx * dx + dy * dy + dz * dz <= reach * reach
    })
}
