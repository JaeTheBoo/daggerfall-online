//! The hang and the Works on the page (src/scenes/superDungeon/sdHang.js): what hangs under the Hour's islands, stood
//! once, and each frame the chains swung on the escapement's tick, the Works turned a tooth a tick and the far islands
//! turned once a sky period. The meshes are dfo-scene::sd's (island.rs, works.rs); this is their frame.

use dfo_scene::sd::island::{chain_matrix, chain_swing, far_islands_matrix, Axle};
use dfo_scene::sd::look::sd_tick;
use dfo_scene::sd::works::{works_matrix, TrainGear, SD_HANG_NOW_FAR, SD_HANG_NOW_SWING, SD_HANG_NOW_TICKS};

/// The far set's turns a sky period (a whole number, backwards: time runs back inside the Hour).
pub const SD_FAR_TURNS: f64 = -1.0;
/// The sky's period (s; src/render/superDungeon/sdSky.js SD_SKY_PERIOD) and its clock.
pub const SD_SKY_PERIOD: f64 = 720.0;
pub fn sd_sky_clock(seconds: f64) -> f64 {
    ((seconds % SD_SKY_PERIOD) + SD_SKY_PERIOD) % SD_SKY_PERIOD
}

/// sdHang's frame moment (SD_HANG_NOW): the ticks, the chains' swing, the far set's turn, at the realm's seconds `t`.
pub fn hang_now(t: f64) -> [f64; 3] {
    let mut now = [0.0; 3];
    now[SD_HANG_NOW_TICKS] = sd_tick(t);
    now[SD_HANG_NOW_SWING] = chain_swing(now[SD_HANG_NOW_TICKS]);
    now[SD_HANG_NOW_FAR] = (SD_FAR_TURNS * 2.0 * std::f64::consts::PI * sd_sky_clock(t)) / SD_SKY_PERIOD;
    now
}

/// The moving draws' matrices: the chains', the Works gears', the far set's.
pub type HangFrame = (Vec<[f32; 16]>, Vec<[f32; 16]>, Option<[f32; 16]>);

/// The moving draws' matrices at `t`: each swinging chain's (the phones' tier stands them still and passes none),
/// each Works gear's, and the far set's (None on the phones' tier).
pub fn hang_frame(t: f64, chains: &[Axle], works: &[TrainGear], far: bool) -> HangFrame {
    let now = hang_now(t);
    (
        chains.iter().map(|a| chain_matrix(a, &now)).collect(),
        works.iter().map(|g| works_matrix(g, &now)).collect(),
        far.then(|| far_islands_matrix(&now)),
    )
}

/// Which Works gears stand on a tier: all of them, or on the phones' only the `lite` ones.
pub fn works_on_tier(works: &[TrainGear], lite: bool) -> Vec<&TrainGear> {
    works.iter().filter(|g| !lite || g.lite).collect()
}
