//! The entities a blow on the gate's bodies is computed against (`src/world/gate/gateBoss.js` stand-ins), as the law
//! they set: the whole a stand-in stands at, its armour, what one blow of mine can land on it, and where a swing meets
//! his skin. Making the entity itself (`makeEnemyEntity`) is the combat port's; the host lays [`StandIn`] over it.

use dfo_events::elite::vestige::EG_BUCKET_X_MAX;
use dfo_events::gate::brain::{dps_ref, HIT_CAP_X, LV_MAX};
use dfo_netrest::laws::might::{MIGHT_MOST, MIGHT_NONE};

use crate::js::{jsmath, max, min};

/// `BOSS_ARMOR`: his armour, every slot.
pub const BOSS_ARMOR: f64 = 60.0;
/// `CRYSTAL_ARMOR`: a crystal's - DFU's unarmoured 100.
pub const CRYSTAL_ARMOR: f64 = 100.0;
/// `CRYSTAL_NAME`.
pub const CRYSTAL_NAME: &str = "Crystal of Oblivion";

/// `STAND_IN_WHOLE`: the most one blow lands at any relay, the whole every stand-in stands at.
pub fn stand_in_whole() -> f64 {
    HIT_CAP_X * dps_ref(LV_MAX) * EG_BUCKET_X_MAX
}
/// `EG_STAND_IN_WHOLE`: an Elite Breach's stand-in's whole, grown by the most a kit's might grows it.
pub fn eg_stand_in_whole() -> f64 {
    stand_in_whole() * (MIGHT_MOST / MIGHT_NONE)
}

/// `standInBlowCap(e, lv)`: what one blow of mine at level `lv` can land on a stand-in - the relay's one-blow cap,
/// grown by the factor its owner says (`blow_x`; None or no number: 1), at most a breach's bucket and might.
pub fn stand_in_blow_cap(blow_x: Option<f64>, lv: f64) -> f64 {
    let most = EG_BUCKET_X_MAX * (MIGHT_MOST / MIGHT_NONE);
    let bx = blow_x.filter(|b| b.is_finite()).map_or(1.0, |b| b.min(most).max(1.0));
    HIT_CAP_X * dps_ref(lv) * bx
}

/// What a stand-in sets over its mobile's entity.
#[derive(Clone, Debug, PartialEq)]
pub struct StandIn {
    pub name: String,
    pub armor: f64,
    pub whole: f64,
    /// Every skill nothing (a crystal: nothing dodges).
    pub skills_none: bool,
    pub crystal: Option<Option<f64>>,
    pub host_i: Option<f64>,
}

/// `bossStandIn(look, name)`: every metal bites, his armour, the whole the wire carries, never swayed.
pub fn boss_stand_in(name: &str) -> StandIn {
    StandIn {
        name: name.into(),
        armor: BOSS_ARMOR,
        whole: stand_in_whole(),
        skills_none: false,
        crystal: None,
        host_i: None,
    }
}
/// `crystalStandIn(look, c)`: his law, glass's armour, no skill; `c` the crystal it stands for.
pub fn crystal_stand_in(c: Option<f64>) -> StandIn {
    StandIn { armor: CRYSTAL_ARMOR, skills_none: true, crystal: Some(c), ..boss_stand_in(CRYSTAL_NAME) }
}
/// `hostStandIn(look, i)`: his law over a host body's mobile, named for it; `i` its number.
pub fn host_stand_in(name: &str, i: Option<f64>) -> StandIn {
    StandIn { host_i: i, ..boss_stand_in(name) }
}
/// `breachStandIn(e)`: a stand-in of the Spire's, at the breach's whole.
pub fn breach_stand_in(e: StandIn) -> StandIn {
    StandIn { whole: eg_stand_in_whole(), ..e }
}

/// `bossReach(eye, body)`: the nearest point of his body's surface to an eye, and the eye's distance to it.
pub fn boss_reach(eye: [f64; 3], feet: [f64; 3], height: f64, radius: f64) -> ([f64; 3], f64) {
    let y = min(max(eye[1], feet[1] + radius), feet[1] + height - radius);
    let (dx, dz) = (feet[0] - eye[0], feet[2] - eye[2]);
    let flat = match jsmath::hypot2(dx, dz) {
        0.0 => 1.0,
        h if h.is_nan() => 1.0,
        h => h,
    };
    let point = [feet[0] - (dx / flat) * radius, y, feet[2] - (dz / flat) * radius];
    let dist = max(0.0, jsmath::hypot3(dx, y - eye[1], dz) - radius);
    (point, dist)
}
