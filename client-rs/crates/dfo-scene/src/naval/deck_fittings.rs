//! A ship's deck fittings (src/systems/naval/deckFittings.js): the house crates and chests a captain stands on her
//! open deck, each at a place of her own frame turned in sixteenths of a turn - their door and their four numbers a
//! fitting on the boats' word.

use crate::mesh::js_hypot;

/// The fittings' models and kinds, in the word's order (new ones go at the end).
pub const DECK_FITTINGS: [(u32, &str); 23] = [
    (41815, "crate"),
    (41816, "crate"),
    (41817, "crate"),
    (41818, "crate"),
    (41819, "crate"),
    (41820, "crate"),
    (41821, "crate"),
    (41822, "crate"),
    (41823, "crate"),
    (41824, "crate"),
    (41825, "crate"),
    (41826, "crate"),
    (41827, "crate"),
    (41828, "crate"),
    (41829, "crate"),
    (41830, "crate"),
    (41831, "crate"),
    (41832, "crate"),
    (41833, "crate"),
    (41834, "crate"),
    (41811, "chest"),
    (41812, "chest"),
    (41813, "chest"),
];
/// The most fittings a ship carries.
pub const DECK_FITTINGS_MAX: usize = 24;
/// The least room between two fittings' places (metres).
pub const FITTING_GAP: f64 = 0.6;
/// The farthest a fitting stands from her middle (metres).
pub const FITTING_REACH: f64 = 40.0;
/// A fitting's turn, in sixteenths of a turn.
pub const YAW_STEPS: i64 = 16;

fn place(m: u32) -> Option<usize> {
    DECK_FITTINGS.iter().position(|(x, _)| *x == m)
}

/// isFitting.
pub fn is_fitting(m: u32) -> bool {
    place(m).is_some()
}

/// fittingKind: "crate" or "chest".
pub fn fitting_kind(m: u32) -> Option<&'static str> {
    place(m).map(|i| DECK_FITTINGS[i].1)
}

/// yawDegrees: a fitting's turn in degrees about up.
pub fn yaw_degrees(yaw: i64) -> f64 {
    ((yaw % YAW_STEPS) as f64 / YAW_STEPS as f64) * 360.0
}

/// One fitting: its model, its place on her deck (metres, her frame) and its turn (0-15).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitting {
    pub m: u32,
    pub x: f64,
    pub z: f64,
    pub yaw: i64,
}

/// A fitting as given: any model, a place, and a turn when it is a whole number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawFitting {
    pub m: Option<u32>,
    pub x: f64,
    pub z: f64,
    pub yaw: Option<i64>,
}

fn dm(v: f64) -> f64 {
    // Math.round(v * 10) / 10
    (v * 10.0 + 0.5).floor() / 10.0
}

/// fittingsOf: each a known model at a finite place within FITTING_REACH, its turn 0-15; one nearer one before it
/// than FITTING_GAP left out; the first DECK_FITTINGS_MAX kept. Places to the decimetre.
pub fn fittings_of(raw: &[RawFitting]) -> Vec<Fitting> {
    let mut out: Vec<Fitting> = Vec::new();
    for f in raw {
        if out.len() >= DECK_FITTINGS_MAX {
            break;
        }
        let Some(m) = f.m.filter(|m| is_fitting(*m)) else { continue };
        if !f.x.is_finite() || !f.z.is_finite() {
            continue;
        }
        let (x, z) = (dm(f.x), dm(f.z));
        if js_hypot(&[x, z]) > FITTING_REACH {
            continue;
        }
        if out.iter().any(|o| js_hypot(&[o.x - x, o.z - z]) < FITTING_GAP) {
            continue;
        }
        let yaw = f.yaw.map_or(0, |y| y.rem_euclid(YAW_STEPS));
        out.push(Fitting { m, x, z, yaw });
    }
    out
}

/// fittingsCode: four numbers each - the model's place, x and z in decimetres, the turn.
pub fn fittings_code(list: &[RawFitting]) -> Vec<i64> {
    let mut out = Vec::new();
    for f in fittings_of(list) {
        out.extend_from_slice(&[
            place(f.m).unwrap_or(0) as i64,
            (f.x * 10.0 + 0.5).floor() as i64,
            (f.z * 10.0 + 0.5).floor() as i64,
            f.yaw,
        ]);
    }
    out
}

/// fittingsOfCode: the word's numbers as fittings; none for numbers that are not four a fitting.
pub fn fittings_of_code(code: &[i64]) -> Vec<Fitting> {
    if !code.len().is_multiple_of(4) || code.len() > DECK_FITTINGS_MAX * 4 {
        return Vec::new();
    }
    let raw: Vec<RawFitting> = code
        .chunks_exact(4)
        .map(|c| RawFitting {
            m: usize::try_from(c[0]).ok().and_then(|i| DECK_FITTINGS.get(i)).map(|f| f.0),
            x: c[1] as f64 / 10.0,
            z: c[2] as f64 / 10.0,
            yaw: Some(c[3]),
        })
        .collect();
    fittings_of(&raw)
}

/// fittingsKey: two lists alike are one key.
pub fn fittings_key(list: &[RawFitting]) -> String {
    fittings_code(list).iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")
}
