//! `src/systems/crownHall.js`: a crown's castle as its holder's hall. The throne room's banners, roster board and Stores
//! chest are placed about the ruler, measured in the dungeon's own collider; a castle where no ruler stands, or no floor
//! stands under them, stands none of it.

use crate::js::jsmath;

/// Daggerfall's chest model.
pub const CROWN_HALL_CHEST_MODEL: f64 = 41811.0;
/// The roster board: Daggerfall's notice board (`src/world/rmbLayout.js` BULLETIN_BOARD_MODEL_ID).
pub const CROWN_HALL_BOARD_MODEL: f64 = 41739.0;
/// `src/render/bannerPass.js` BANNER_H_M: a banner's cloth, metres.
pub const BANNER_H_M: f64 = 2.7;
pub const CROWN_HALL_EYE_M: f64 = 1.2;
pub const CROWN_HALL_WALL_EYE_M: f64 = 2.4;
pub const CROWN_HALL_LOOK_M: f64 = 12.0;
pub const CROWN_HALL_WALL_M: f64 = 6.0;
pub const CROWN_HALL_BANNER_SIDE_M: f64 = 1.5;
pub const CROWN_HALL_BANNER_CEIL_M: f64 = 0.1;
pub const CROWN_HALL_BANNER_TOP_M: f64 = 3.2;
pub const CROWN_HALL_BANNER_OUT_M: f64 = 0.15;
/// The spots a piece is tried at: paces into the room and to the side, in order.
pub const CROWN_HALL_SPOTS: [[f64; 2]; 6] = [[2.5, 2.0], [2.5, 1.5], [2.0, 1.5], [3.0, 2.0], [2.0, 1.0], [1.5, 1.0]];
pub const CROWN_HALL_CLEAR_M: f64 = 0.6;
pub const CROWN_HALL_STEP_M: f64 = 0.6;
/// `FACTION_TYPES.Province` and `.Individual`.
pub const FACTION_PROVINCE: f64 = 7.0;
pub const FACTION_INDIVIDUAL: f64 = 4.0;
/// `src/world/capitalCastles.js` CASTLE_SEATS.ruler.faction: the castle copy's throne seat.
pub const CASTLE_SEAT_RULER_FACTION: f64 = 852.0;

/// A faction record as the ruler's search reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Faction {
    pub id: f64,
    pub kind: f64,
    pub region: f64,
    pub children: Vec<f64>,
}

/// `crownRulerFactionId(factionDict, region)`: the region's Province faction's first child when it is an Individual.
/// `dict` in the dictionary's order; `region` `None` where it is not an integer.
pub fn crown_ruler_faction_id(dict: &[Faction], region: Option<f64>) -> Option<f64> {
    let region = region?;
    let f = dict.iter().find(|f| f.kind == FACTION_PROVINCE && f.region == region)?;
    let first = dict.iter().find(|x| Some(x.id) == f.children.first().copied())?;
    (first.kind == FACTION_INDIVIDUAL).then_some(first.id)
}

/// A banner: its cloth's top, its right and the way it faces.
#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub top: [f64; 3],
    pub right: [f64; 3],
    pub out: [f64; 3],
}

/// A piece stood on the floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub pos: [f64; 3],
    pub yaw_deg: f64,
    pub model: f64,
}

/// The throne room's plan.
#[derive(Clone, Debug, PartialEq)]
pub struct HallPlan {
    pub floor: f64,
    pub banners: Vec<Banner>,
    pub board: Option<Piece>,
    pub chest: Option<Piece>,
}

/// `crownHallPlan(at, ray)`: `ray(origin, dir, max)` is the collider's distance to the first surface, or Infinity.
pub fn crown_hall_plan(at: [f64; 3], ray: &dyn Fn([f64; 3], [f64; 3], f64) -> f64) -> Option<HallPlan> {
    if !at.iter().all(|v| v.is_finite()) {
        return None;
    }
    let ways: Vec<[f64; 2]> = (0..8)
        .map(|i| {
            let a = (f64::from(i) * std::f64::consts::PI) / 4.0;
            [jsmath::sin(a), jsmath::cos(a)]
        })
        .collect();
    let drop = ray([at[0], at[1] + 0.5, at[2]], [0.0, -1.0, 0.0], 8.0);
    if !drop.is_finite() {
        return None;
    }
    let floor = at[1] + 0.5 - drop;
    let eye = floor + CROWN_HALL_EYE_M;
    let look = |x: f64, z: f64, w: [f64; 2], max: f64| {
        let d = ray([x, eye, z], [w[0], 0.0, w[1]], max);
        if d.is_finite() {
            d
        } else {
            max
        }
    };
    let high = floor + CROWN_HALL_WALL_EYE_M;
    let mut back = ways[4];
    let mut wall = f64::INFINITY;
    for w in &ways {
        let d = ray([at[0], high, at[2]], [w[0], 0.0, w[1]], CROWN_HALL_LOOK_M);
        if d.is_finite() && d < wall - 1e-6 {
            wall = d;
            back = *w;
        }
    }
    let open = [-back[0], -back[1]];
    let side = [open[1], -open[0]];
    let mut banners = Vec::new();
    if wall <= CROWN_HALL_WALL_M {
        let up = ray([at[0], eye, at[2]], [0.0, 1.0, 0.0], 8.0);
        let ceiling =
            if up.is_finite() { eye + up } else { floor + CROWN_HALL_BANNER_TOP_M + CROWN_HALL_BANNER_CEIL_M };
        let top = jsmath::min(floor + CROWN_HALL_BANNER_TOP_M, ceiling - CROWN_HALL_BANNER_CEIL_M);
        if top - BANNER_H_M >= floor {
            let d = wall - CROWN_HALL_BANNER_OUT_M;
            let out = [open[0], 0.0, open[1]];
            let right = [-out[2], 0.0, out[0]];
            for s in [-1.0, 1.0] {
                let x = at[0] + back[0] * d + side[0] * s * CROWN_HALL_BANNER_SIDE_M;
                let z = at[2] + back[1] * d + side[1] * s * CROWN_HALL_BANNER_SIDE_M;
                banners.push(Banner { top: [x, top, z], right, out });
            }
        }
    }
    let stand = |s: f64, model: f64| -> Option<Piece> {
        for [fwd, lat] in CROWN_HALL_SPOTS {
            let x = at[0] + open[0] * fwd + side[0] * s * lat;
            let z = at[2] + open[1] * fwd + side[1] * s * lat;
            let (dx, dz) = (x - at[0], z - at[2]);
            let len = jsmath::hypot2(dx, dz);
            if look(at[0], at[2], [dx / len, dz / len], len + CROWN_HALL_CLEAR_M) < len + CROWN_HALL_CLEAR_M {
                continue;
            }
            let under = ray([x, eye, z], [0.0, -1.0, 0.0], CROWN_HALL_EYE_M + CROWN_HALL_STEP_M);
            if !under.is_finite() || (eye - under - floor).abs() > CROWN_HALL_STEP_M {
                continue;
            }
            let face = [-side[0] * s, -side[1] * s];
            return Some(Piece {
                pos: [x, eye - under, z],
                yaw_deg: (jsmath::atan2(face[0], face[1]) * 180.0) / std::f64::consts::PI,
                model,
            });
        }
        None
    };
    Some(HallPlan {
        floor,
        banners,
        board: stand(1.0, CROWN_HALL_BOARD_MODEL),
        chest: stand(-1.0, CROWN_HALL_CHEST_MODEL),
    })
}

/// `crownRulerHere(people, rulerId)`: the index of the first person carrying the ruler's faction id; for a province's
/// ruler, the castle copy's throne seat. `factions` the people's `factionID`s in order.
pub fn crown_ruler_here(
    factions: &[Option<f64>],
    ruler: Option<f64>,
    is_province: &dyn Fn(f64) -> bool,
) -> Option<usize> {
    let ruler = ruler?;
    factions.iter().position(|f| *f == Some(ruler)).or_else(|| {
        if is_province(ruler) {
            factions.iter().position(|f| *f == Some(CASTLE_SEAT_RULER_FACTION))
        } else {
            None
        }
    })
}

/// `CROWN_HALL_TEXT`.
pub const CROWN_HALL_TEXT_BOARD: &str = "Roster board";
pub const CROWN_HALL_TEXT_CHEST: &str = "Stores chest";
/// `CROWN_HALL_TEXT.chestShut(name)`.
pub fn crown_chest_shut(name: &str) -> String {
    let who = if name.is_empty() { "the crown's guild" } else { name };
    format!("This chest is {who}'s. Its Stores are for its members.")
}
