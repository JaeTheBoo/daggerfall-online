//! The bow's accuracy ring, ported from `src/ui/bowBloomRing.js`: a thin ring around the reticle the size of the
//! bow's bloom, hidden once it closes. The bloom's rules (`bowBloomNow`, `bowBloomShot`) are dfo-combat's
//! `gun::bloom`; the app passes its degrees each frame.

use dfo_ui::Quads;

use crate::kit::fill;

/// `bloomRingPx`: the ring's diameter (px) for a bloom of `deg` on a view `height` tall at vertical field of view
/// `fov` (radians).
pub fn bloom_ring_px(deg: f64, height: f64, fov: f64) -> f64 {
    (2.0 * (height / 2.0) * deg.to_radians().tan() / (fov / 2.0).tan()).round()
}

/// `paintBowBloomRing`: the 2 px ring in the middle of `view`, drawn only when it is at least 4 px across.
pub fn draw_bow_bloom_ring(out: &mut Quads, view: (f64, f64), deg: f64, fov: f64) {
    let px = if deg > 0.05 { bloom_ring_px(deg, view.1, fov) } else { 0.0 };
    if px < 4.0 {
        return;
    }
    let (cx, cy, r) = (view.0 / 2.0, view.1 / 2.0, px / 2.0 - 1.0);
    let steps = (px * 3.2).ceil().max(16.0) as usize;
    for i in 0..steps {
        let a = i as f64 / steps as f64 * std::f64::consts::TAU;
        let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
        fill(out, [x - 1.5, y - 1.5, 3.0, 3.0], [0.0, 0.0, 0.0, 0.25]);
        fill(out, [x - 1.0, y - 1.0, 2.0, 2.0], [240.0 / 255.0, 230.0 / 255.0, 210.0 / 255.0, 0.75]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_grows_with_the_bloom() {
        let fov = 65f64.to_radians();
        assert_eq!(bloom_ring_px(0.0, 600.0, fov), 0.0);
        assert_eq!(bloom_ring_px(2.0, 600.0, fov), 33.0);
    }
}
