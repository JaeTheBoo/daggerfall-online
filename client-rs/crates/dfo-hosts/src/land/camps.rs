//! The camps' look (src/scenes/camps.js): which fires light the scene, where a tent stands drawn, the eye's boxes on a
//! fire and a tent, and what the plaque calls them. A fire's fuel, a rest, cooking and packing are the camp law's
//! (dfo-travel::camp) and the server's.

use dfo_motor::jsmath;
use dfo_scene::mat::{trs, Mat4};

/// The light hangs this far over the flame's base.
pub const FIRE_LIGHT_UP: f64 = 0.6;
/// The eye's box over a fire (half its width).
pub const FIRE_HALF: f64 = 0.5;
/// The fires whose light the host is handed: the nearest CAMP_LIGHTS_MAX within CAMP_LIGHT_REACH of the eye.
pub const CAMP_LIGHT_REACH: f64 = 64.0;
pub const CAMP_LIGHTS_MAX: usize = 4;
/// A deck camp whose boat is gone this long (s) is packed back.
pub const DECK_GONE_S: f64 = 2.0;
/// src/systems/survival/camp.js FIRE_LIGHT_RANGE.
pub const FIRE_LIGHT_RANGE: f64 = 12.0;
/// src/systems/survival/camp.js TENT_BEHIND: a tent stands this far behind its fire.
pub const TENT_BEHIND: f64 = 2.2;

/// A seen camp's fire: its spot and whether it burns now (src/systems/survival/camp.js fireLit).
#[derive(Clone, Copy, Debug)]
pub struct Fire {
    pub pos: [f64; 3],
    pub lit: bool,
}

/// One fire's light, as the host prepends it to the scene's lamps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireLight {
    /// The fire's index in the list given.
    pub index: usize,
    pub at: [f64; 3],
    pub range: f64,
}

/// `lights`: the lit fires nearest the feet within CAMP_LIGHT_REACH, at most CAMP_LIGHTS_MAX; with no feet, the first
/// CAMP_LIGHTS_MAX lit fires.
pub fn camp_lights(fires: &[Fire], feet: Option<[f64; 3]>) -> Vec<FireLight> {
    let mut lit: Vec<(usize, f64)> = fires.iter().enumerate().filter(|(_, f)| f.lit).map(|(i, _)| (i, 0.0)).collect();
    if let Some(feet) = feet {
        lit = lit
            .into_iter()
            .map(|(i, _)| {
                let p = fires[i].pos;
                (i, jsmath::hypot3(p[0] - feet[0], p[1] - feet[1], p[2] - feet[2]))
            })
            .filter(|(_, d)| *d <= CAMP_LIGHT_REACH)
            .collect();
        dfo_js::sort_by(&mut lit, |a, b| a.1 - b.1);
    }
    lit.into_iter()
        .take(CAMP_LIGHTS_MAX)
        .map(|(index, _)| {
            let p = fires[index].pos;
            FireLight { index, at: [p[0], p[1] + FIRE_LIGHT_UP, p[2]], range: FIRE_LIGHT_RANGE }
        })
        .collect()
}

/// src/systems/survival/camp.js tentPos: the tent's spot behind its fire (`yaw` radians).
pub fn tent_pos(fire: [f64; 3], yaw: f64) -> [f64; 3] {
    [fire[0] - jsmath::sin(yaw) * TENT_BEHIND, fire[1], fire[2] - jsmath::cos(yaw) * TENT_BEHIND]
}

/// `tentMatrix` on the ground: the tent at its spot, turned by the camp's heading (`yaw` radians). A deck camp's tent
/// rides its boat's frame: the host multiplies the deck's rotation in.
pub fn tent_matrix(fire: [f64; 3], yaw: f64) -> Mat4 {
    let p = tent_pos(fire, yaw);
    trs(p, 0.0, yaw * 180.0 / std::f64::consts::PI, 0.0, [1.0; 3])
}

/// `targets`: a fire's box for the eye's ray (`[minX, minY, minZ, maxX, maxY, maxZ]`).
pub fn fire_box(pos: [f64; 3]) -> [f64; 6] {
    [pos[0] - FIRE_HALF, pos[1], pos[2] - FIRE_HALF, pos[0] + FIRE_HALF, pos[1] + 1.0, pos[2] + FIRE_HALF]
}

/// `targets`: a tent's box where its model's own is not loaded yet.
pub fn tent_box_guess(fire: [f64; 3], yaw: f64) -> [f64; 6] {
    let t = tent_pos(fire, yaw);
    [t[0] - 1.5, t[1], t[2] - 1.5, t[0] + 1.5, t[1] + 2.0, t[2] + 1.5]
}

/// The camp's kind, as the plaque names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampKind {
    Fire,
    Tent,
}

/// `hoverName`'s title: a tent is a Camp; an Ember Jar's fire is no Campfire.
pub fn camp_title(kind: CampKind, jar: bool, mine: bool) -> &'static str {
    match (kind, jar, mine) {
        (CampKind::Tent, _, _) => "Camp",
        (CampKind::Fire, true, true) => "Your Ember Jar fire",
        (CampKind::Fire, true, false) => "Ember Jar fire",
        (CampKind::Fire, false, true) => "Your Campfire",
        (CampKind::Fire, false, false) => "Campfire",
    }
}

/// `hoverName` on a world fire (`hearth:<i>`): a dungeon's placed fire is a Campfire, any other a Fire.
pub fn hearth_title(placed: bool) -> &'static str {
    if placed {
        "Campfire"
    } else {
        "Fire"
    }
}

/// A world fire's rows (nobody's to pack or stoke): rest and cook, as (row key, words).
pub const HEARTH_ROWS: [(&str, &str); 2] = [("rest", "Rest here"), ("cook", "Cook food")];
