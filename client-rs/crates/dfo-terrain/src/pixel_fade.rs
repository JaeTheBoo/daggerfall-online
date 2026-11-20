//! Port of src/render/pixelFade.js: a pixel the stream has just built eases out of its tint, so a far pixel that
//! arrives late does not pop in. The ground pass reads [`pixel_fade_share`] of a stamped pixel each frame.

/// `PIXEL_FADE_MS`: how long a just-built pixel takes to lose its tint.
pub const PIXEL_FADE_MS: f64 = 1200.0;
/// `PIXEL_FADE_RING`: the Chebyshev distance in pixels from the traveller's own pixel where the fade starts.
pub const PIXEL_FADE_RING: i32 = 2;

/// What `stampPixelFade` writes on a pixel's terrain surface (`_fadeFrom`, `_fadeTint`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelFade {
    /// The arrival time, in the caller's milliseconds.
    pub from: f64,
    /// The tint, each channel 0..1.
    pub tint: [f64; 3],
}

/// `pixelFadeShare`: the tint's share left of a pixel that arrived at `from`, at `now`: 1 at its arrival, eased to 0
/// over [`PIXEL_FADE_MS`] by a smoothstep.
pub fn pixel_fade_share(from: f64, now: f64) -> f64 {
    let t = ((now - from) / PIXEL_FADE_MS).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// `stampPixelFade`: the stamp for a just-built pixel `(px, py)` with tint 0..255, or `None` where it stands nearer
/// than [`PIXEL_FADE_RING`] to the traveller's pixel `cur` (or there is no traveller).
pub fn stamp_pixel_fade(px: i32, py: i32, cur: Option<(i32, i32)>, tint: [u8; 3], now: f64) -> Option<PixelFade> {
    let (cx, cy) = cur?;
    if (px - cx).abs().max((py - cy).abs()) < PIXEL_FADE_RING {
        return None;
    }
    Some(PixelFade { from: now, tint: tint.map(|c| f64::from(c) / 255.0) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_matches_js() {
        // node: [0,300,600,900,1200,1500,-5].map(t => pixelFadeShare(0, t))
        let want = [1.0, 0.84375, 0.5, 0.15625, 0.0, 0.0, 1.0];
        for (t, w) in [0.0, 300.0, 600.0, 900.0, 1200.0, 1500.0, -5.0].iter().zip(want) {
            assert_eq!(pixel_fade_share(0.0, *t), w);
        }
    }

    #[test]
    fn stamp_skips_the_near_ring() {
        assert_eq!(stamp_pixel_fade(5, 5, Some((4, 4)), [255, 128, 0], 10.0), None);
        assert_eq!(stamp_pixel_fade(5, 5, None, [255, 128, 0], 10.0), None);
        let s = stamp_pixel_fade(5, 5, Some((3, 5)), [255, 128, 0], 10.0).unwrap();
        assert_eq!(s, PixelFade { from: 10.0, tint: [1.0, 0.5019607843137255, 0.0] });
    }
}
