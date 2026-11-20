//! The waters a map pixel lies in, as the judge reads them (src/systems/naval/seaWaters.js): whether a ship can sail
//! there, and whether it is the coast, the deep, or a band of the Eltheric Ocean. The judge's door (the ports' pixels
//! and a pixel's water off the game's files) and the continent's picture are handed in.

use dfo_arena::wild::ether::{ether_band_index, in_ether};
use dfo_travel::world::in_bay;

/// The deep lies this many map pixels or more off every port (src/systems/naval/navalDirector.js `DEEP_PX`).
pub const DEEP_PX: f64 = 12.0;

/// The continent's picture past the Bay (src/world/tamriel/tamrielFrame.js, src/world/tamriel/tamrielLand.js), while it stands.
pub trait LandPicture {
    /// `tamrielFit().ppu`: picture units a Bay pixel.
    fn ppu(&self) -> f64;
    /// `bayToPicture(x, y)`.
    fn bay_to_picture(&self, x: f64, y: f64) -> (f64, f64);
    /// `coastDepthAt(px, py)`: negative at sea, the sea's distance off the coast.
    fn coast_depth_at(&self, px: f64, py: f64) -> Option<f64>;
}

/// The judge's door (`setSeaWaters`): the ports' map pixels and a pixel's water.
pub struct SeaDoor<'a> {
    pub ports: Vec<(f64, f64)>,
    pub water: &'a dyn Fn(f64, f64) -> bool,
}

/// The waters at a pixel: `sea` whether a ship can sail there; `w` 0 the coast, 1 the deep, 2 and on a band of the
/// Eltheric Ocean.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Waters {
    pub sea: bool,
    pub w: f64,
}

fn ports_far(d: &SeaDoor, x: f64, y: f64) -> bool {
    d.ports.iter().all(|p| (p.0 - x).abs().max((p.1 - y).abs()) >= DEEP_PX)
}

/// The waters of map pixel `x`, `y` (`seaWatersAt`); `None` with no door or a pixel not finite. Past the Bay with no
/// picture standing, the coast's.
pub fn sea_waters_at(door: Option<&SeaDoor>, picture: Option<&dyn LandPicture>, x: f64, y: f64) -> Option<Waters> {
    let d = door?;
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    if in_ether(x, y) {
        return Some(Waters { sea: true, w: 2.0 + ether_band_index(x) as f64 });
    }
    if in_bay(x, y) {
        let sea = (-1..=1).any(|dy| (-1..=1).any(|dx| (d.water)(x + f64::from(dx), y + f64::from(dy))));
        return Some(Waters { sea, w: if sea && ports_far(d, x, y) { 1.0 } else { 0.0 } });
    }
    let Some(pic) = picture else { return Some(Waters { sea: true, w: 0.0 }) };
    let pixel = 1.0 / pic.ppu();
    let (px, py) = pic.bay_to_picture(x + 0.5, y + 0.5);
    let depth = pic.coast_depth_at(px, py).unwrap_or(0.0);
    let sea = depth <= 1.5 * pixel;
    Some(Waters { sea, w: if sea && depth <= -DEEP_PX * pixel && ports_far(d, x, y) { 1.0 } else { 0.0 } })
}
