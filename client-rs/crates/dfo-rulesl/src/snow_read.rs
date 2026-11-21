//! A snow window point's lines read off its pack (src/scenes/snowCoverHost.js createSnowCover `readNow`): `target`, the
//! pack now's snowline (the blend of its two step packs), and `build`, the pack's at the last step of the grid - each the
//! pack's line with the peak's cap a floor under it (`mergeCapLine`) and lifted bare by Red Mountain's ash
//! (`bareLine`), kept as a Float32Array keeps it. The shown line eases toward `target`: `dfo_hosts::land::snow_cover`
//! (`SnowCover::read` takes these two and the cap).
//!
//! The lattice itself (SnowpackLattice: its points, `advance` and `packNow`) is `dfo_travel::snowpack`; the cap and the
//! ash are `dfo_terrain::snowcap` (`cap_line_at`, `ash_share_at`). The frame budget (`budgetFor`, `at`) is the host's
//! clock, not a rule.

use dfo_terrain::snowcap::{bare_line, merge_cap_line};
use dfo_travel::snowpack::{snowline_of, PackPoint, SnowpackLattice, LEVEL_COUNT, LEVEL_FROM, LEVEL_STEP};

/// BARE_LINE's height: bare ground's snowline, the highest level's top.
pub const BARE_HEIGHT: f64 = LEVEL_FROM + LEVEL_STEP * LEVEL_COUNT as f64;

fn line_of(pack: &[f32], n: usize, cap: f64, ash: f64) -> [f32; 3] {
    let swe: Vec<f64> = pack.iter().map(|&v| f64::from(v)).collect();
    let mut line = snowline_of(&swe, n);
    merge_cap_line(&mut line, cap);
    bare_line(&mut line, ash, BARE_HEIGHT);
    line.map(|v| v as f32)
}

/// `readNow(pt, t)`: the point's (`target`, `build`) lines at event minute `t`, under its corner's cap line and ash share.
pub fn read_now(pt: &PackPoint, t: f64, cap: f64, ash: f64) -> ([f32; 3], [f32; 3]) {
    let target = line_of(&SnowpackLattice::pack_now(pt, t), pt.n, cap, ash);
    let build = line_of(if t >= pt.step { &pt.swe } else { &pt.prev }, pt.n, cap, ash);
    (target, build)
}
