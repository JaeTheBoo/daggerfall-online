//! A seat's battlefield in its town, ported from `src/systems/siegeField.js`: a building type's keys, the castle's
//! entrance, a door's face, the field's banners, Throne and camps, and the field and ring as a pass carries them.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use super::referee::SIEGE_UNITS_PER_M;

/// One laid-out block: its place in the town and its records' building types (`sub_records`: how many records it
/// lays, None as many as it lists).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownBlock {
    pub x: f64,
    pub y: f64,
    pub building_types: Vec<f64>,
    pub sub_records: Option<usize>,
}
/// The building keys of a town's records of one type.
pub fn building_keys_of_type<K>(blocks: &[TownBlock], make_key: impl Fn(f64, f64, usize) -> K, ty: f64) -> Vec<K> {
    let mut out = Vec::new();
    for b in blocks {
        let count = b.building_types.len().min(b.sub_records.unwrap_or(b.building_types.len()));
        for i in 0..count {
            if b.building_types[i] == ty {
                out.push(make_key(b.x, b.y, i));
            }
        }
    }
    out
}

/// The field's paces, metres.
pub struct SiegeFieldPaces {
    pub throne_pace_m: f64,
    pub defend_camp_m: f64,
    pub gate_in_m: f64,
    pub attack_camp_m: f64,
    pub open_gate_m: f64,
    pub open_camp_m: f64,
    pub square_m: f64,
    pub temple_pace_m: f64,
}
pub const SIEGE_FIELD: SiegeFieldPaces = SiegeFieldPaces {
    throne_pace_m: 1.5,
    defend_camp_m: 12.0,
    gate_in_m: 6.0,
    attack_camp_m: 14.0,
    open_gate_m: 40.0,
    open_camp_m: 60.0,
    square_m: 20.0,
    temple_pace_m: 2.0,
};

/// A door's two corners, pixel-local metres.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Door {
    pub a: Vec<f64>,
    pub b: Vec<f64>,
}
/// A building's frame: its door, the box of the model it stands in, the door's outward normal, and whether it is the
/// arena's undercroft door.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DoorFrame {
    pub door: Option<Door>,
    #[serde(rename = "box")]
    pub bx: Vec<f64>,
    pub normal: Option<Vec<f64>>,
    #[serde(skip)]
    pub arena: bool,
}
fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}
/// A door's middle and its face.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DoorFace {
    pub at: [f64; 2],
    pub out: [f64; 2],
}
/// A door's face `[ox, oz]` turned to agree with the frame's outward normal, else away from the box's middle.
pub fn door_face_sign(ox: f64, oz: f64, cx: f64, cz: f64, bx: &[f64], normal: Option<&[f64]>) -> [f64; 2] {
    let dn = normal.map_or(f64::NAN, |n| ox * at(n, 0) + oz * at(n, 2));
    if dn.is_finite() && dn.abs() >= 0.5 {
        return if dn < 0.0 { [-ox, -oz] } else { [ox, oz] };
    }
    let mx = (at(bx, 0) + at(bx, 3)) / 2.0;
    let mz = (at(bx, 2) + at(bx, 5)) / 2.0;
    if (cx - mx) * ox + (cz - mz) * oz < 0.0 {
        [-ox, -oz]
    } else {
        [ox, oz]
    }
}
/// A door's middle and its face, or None.
pub fn door_face(frame: Option<&DoorFrame>) -> Option<DoorFace> {
    let frame = frame?;
    let d = frame.door.as_ref()?;
    if frame.bx.len() < 6 {
        return None;
    }
    let rx = at(&d.b, 0) - at(&d.a, 0);
    let rz = at(&d.b, 2) - at(&d.a, 2);
    let w = dfo_motor::jsmath::hypot2(rx, rz);
    if w.is_nan() || w < 0.3 {
        return None;
    }
    let cx = (at(&d.a, 0) + at(&d.b, 0)) / 2.0;
    let cz = (at(&d.a, 2) + at(&d.b, 2)) / 2.0;
    Some(DoorFace { at: [cx, cz], out: door_face_sign(-rz / w, rx / w, cx, cz, &frame.bx, frame.normal.as_deref()) })
}
/// A crown city's castle entrance: of a pixel's dungeon-entrance doors, the lowest a face can be taken from (the
/// arena's undercroft passed over).
pub fn castle_entrance_of(doors: &[DoorFrame]) -> Option<DoorFrame> {
    let mut best = None;
    let mut low = f64::INFINITY;
    for d in doors {
        if d.arena || d.bx.len() < 6 {
            continue;
        }
        let Some(door) = d.door.as_ref() else { continue };
        let y = (at(&door.a, 1) + at(&door.b, 1)) / 2.0;
        if door_face(Some(d)).is_none() {
            continue;
        }
        if y.is_finite() && y < low - 1e-6 {
            low = y;
            best = Some(DoorFrame { arena: false, ..d.clone() });
        }
    }
    best
}

fn box_mid(bx: &[f64]) -> [f64; 2] {
    [(at(bx, 0) + at(bx, 3)) / 2.0, (at(bx, 2) + at(bx, 5)) / 2.0]
}
fn unit(x: f64, z: f64) -> [f64; 2] {
    let l = dfo_motor::jsmath::hypot2(x, z);
    if l > 1e-9 {
        [x / l, z / l]
    } else {
        [1.0, 0.0]
    }
}
fn step(p: [f64; 2], d: [f64; 2], m: f64) -> [f64; 2] {
    [p[0] + d[0] * m, p[1] + d[1] * m]
}
/// systems/bounty/bountyBoard.js `noticeBoardIndex`: the rumour board nearest `centre`, past the bounty boards, its
/// tie broken by the boards' position. -1 for none.
pub fn notice_board_index(boards: &[Option<Vec<f64>>], bounty: &HashSet<usize>, centre: Option<[f64; 2]>) -> i64 {
    let mut order: Vec<(&Vec<f64>, usize)> =
        boards.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (b, i))).collect();
    let key = |v: f64| if v.is_nan() { 0.0 } else { v };
    order.sort_by(|(a, _), (b, _)| {
        let c = [0usize, 2, 1].iter().map(|&k| key(at(a, k) - at(b, k))).find(|&d| d != 0.0).unwrap_or(0.0);
        c.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    let (mut best, mut near) = (-1i64, f64::INFINITY);
    for (bx, i) in order {
        if bounty.contains(&i) {
            continue;
        }
        let d = centre.map_or(0.0, |c| {
            dfo_motor::jsmath::hypot2((at(bx, 0) + at(bx, 3)) / 2.0 - c[0], (at(bx, 2) + at(bx, 5)) / 2.0 - c[1])
        });
        if d < near {
            near = d;
            best = i as i64;
        }
    }
    best
}

/// The town a field is laid in: its building frames by key, the palaces', temples' and halls' keys, its gates' and
/// boards' boxes, the boards a bounty took, its middle, the seat's tier and a crown's castle entrance.
#[derive(Clone, Debug, Default)]
pub struct FieldTown {
    pub frames: HashMap<String, DoorFrame>,
    pub palace_keys: Vec<String>,
    pub temple_keys: Vec<String>,
    pub hall_keys: Vec<String>,
    pub gates: Vec<Option<Vec<f64>>>,
    pub boards: Vec<Option<Vec<f64>>>,
    pub bounty: HashSet<usize>,
    pub centre: [f64; 2],
    pub tier: String,
    pub castle: Option<DoorFrame>,
}
/// The field in the pixel's own metres: banners, the Throne, the two camps.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FieldPoints {
    pub banners: Vec<[f64; 2]>,
    pub throne: [f64; 2],
    pub camps: super::referee::Camps,
}
/// The field, or None for a town whose palace has no door.
pub fn siege_field_of(t: &FieldTown) -> Option<FieldPoints> {
    let face_of = |k: &String| door_face(t.frames.get(k));
    let palace = t.palace_keys.iter().find_map(face_of);
    let castle = if t.tier == "crown" { door_face(t.castle.as_ref()) } else { None };
    let face = castle.or(palace)?;
    let throne = step(face.at, face.out, SIEGE_FIELD.throne_pace_m);
    let defend = step(face.at, face.out, SIEGE_FIELD.defend_camp_m);
    let mut gate = None;
    let mut far = -1.0;
    for g in t.gates.iter().flatten() {
        if g.len() < 6 {
            continue;
        }
        let m = box_mid(g);
        let d = dfo_motor::jsmath::hypot2(m[0] - throne[0], m[1] - throne[1]);
        if d > far {
            far = d;
            gate = Some(m);
        }
    }
    let (gate_banner, attack) = match gate {
        Some(g) => {
            let inward = unit(t.centre[0] - g[0], t.centre[1] - g[1]);
            (step(g, inward, SIEGE_FIELD.gate_in_m), step(g, inward, -SIEGE_FIELD.attack_camp_m))
        }
        None => {
            let away = unit(t.centre[0] - throne[0], t.centre[1] - throne[1]);
            (step(t.centre, away, SIEGE_FIELD.open_gate_m), step(t.centre, away, SIEGE_FIELD.open_camp_m))
        }
    };
    let i = notice_board_index(&t.boards, &t.bounty, Some(t.centre));
    let market = match t.boards.get(i.max(0) as usize).and_then(|b| b.as_ref()) {
        Some(b) if i >= 0 && b.len() >= 6 => box_mid(b),
        _ => t.centre,
    };
    let mut temple = t.temple_keys.iter().find_map(face_of).map(|f| step(f.at, f.out, SIEGE_FIELD.temple_pace_m));
    if temple.is_none() {
        let mut big = -1.0;
        for k in &t.hall_keys {
            let Some(fr) = t.frames.get(k) else { continue };
            let Some(f) = door_face(Some(fr)) else { continue };
            let area = (at(&fr.bx, 3) - at(&fr.bx, 0)) * (at(&fr.bx, 5) - at(&fr.bx, 2));
            if area > big {
                big = area;
                temple = Some(step(f.at, f.out, SIEGE_FIELD.temple_pace_m));
            }
        }
    }
    let mut banners = vec![gate_banner, market, temple.unwrap_or(t.centre)];
    if t.tier == "crown" {
        banners.push(step(face.at, face.out, SIEGE_FIELD.square_m));
    }
    Some(FieldPoints { banners, throne, camps: super::referee::Camps { attack, defend } })
}
/// A pixel-local point (metres) as the wire's world point: whole natives.
pub fn siege_world_point(px: f64, py: f64, p: [f64; 2]) -> [f64; 2] {
    [
        crate::js::round(px * 32768.0 + p[0] * SIEGE_UNITS_PER_M),
        crate::js::round((499.0 - py) * 32768.0 + p[1] * SIEGE_UNITS_PER_M),
    ]
}
/// The field as a pass carries it: the banners, the Throne, the attackers' camp, the defenders'.
pub fn siege_field_wire(px: f64, py: f64, f: Option<&FieldPoints>) -> Option<Vec<[f64; 2]>> {
    let f = f?;
    let mut pts = f.banners.clone();
    pts.extend([f.throne, f.camps.attack, f.camps.defend]);
    Some(pts.into_iter().map(|p| siege_world_point(px, py, p)).collect())
}
/// A Royal Tourney's ring: the crown's Palace square, one world point; None for a field with no square.
pub fn royal_ring_wire(px: f64, py: f64, f: Option<&FieldPoints>) -> Option<Vec<[f64; 2]>> {
    let f = f.filter(|f| f.banners.len() >= 4)?;
    Some(vec![siege_world_point(px, py, f.banners[3])])
}
