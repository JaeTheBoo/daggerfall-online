//! `src/systems/comeSailAway/csaPixel.js`: the map pixel a boat floats over. A boat that knows its pixel keeps it; else
//! the terrain tile under the player (outdoors) places her, and indoors the player's own pixel stands in.

/// The tile the player stands on: its map pixel and its world position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub map_pixel_x: f64,
    pub map_pixel_y: f64,
    pub position: [f64; 3],
}

/// The pixel under a world point on tile `t0`'s grid (`pixelUnderOn`): east is +X, north is -Y.
pub fn pixel_under_on(t0: &Tile, p: [f64; 3], edge: f64) -> (f64, f64) {
    use crate::js::jsmath::floor;
    (t0.map_pixel_x + floor((p[0] - t0.position[0]) / edge), t0.map_pixel_y - floor((p[2] - t0.position[2]) / edge))
}

/// A boat's pixel (`boatPixel`): her own; else under her on the player's tile when neither she nor the player is
/// inside (and kept on her); else the player's current pixel.
pub fn boat_pixel(
    own: &mut Option<(f64, f64)>,
    boat_inside: bool,
    player_inside: bool,
    tile: Option<Tile>,
    boat_pos: [f64; 3],
    current: (f64, f64),
    edge: f64,
) -> (f64, f64) {
    if let Some(p) = *own {
        return p;
    }
    let t0 = if boat_inside || player_inside { None } else { tile };
    let Some(t0) = t0 else { return current };
    let p = pixel_under_on(&t0, boat_pos, edge);
    *own = Some(p);
    p
}
