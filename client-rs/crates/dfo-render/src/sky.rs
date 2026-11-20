//! The sky's picture (src/render/skyRenderer.js): a panorama strip from the horizon up, wrapped round the
//! horizon, with a fill colour above it.

/// skyRenderer.js SKY_ANGLE_PER_PIXEL: one panorama row is this much elevation.
pub const SKY_ANGLE_PER_PIXEL: f32 = std::f32::consts::PI / 512.0;

/// RGBA8 rows bottom-up (row 0 is the horizon), as the JS builds them.
#[derive(Clone, Debug, PartialEq)]
pub struct SkyPanorama {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// The frame's clear: the horizon end (DFU's west[0] role).
    pub clear_color: [f32; 3],
    /// Above the strip (SKY_FS uClear).
    pub fill_color: [f32; 3],
}

impl SkyPanorama {
    /// skyRenderer.js buildFallbackSkyPanorama: the gradient drawn when SKY??.DAT is missing, horizon-light to
    /// zenith-blue.
    pub fn fallback() -> SkyPanorama {
        let (w, h) = (512u32, 220u32);
        let (top, bot) = ([86.0f32, 116.0, 170.0], [196.0f32, 205.0, 224.0]);
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let t = y as f32 / (h - 1) as f32;
            // A Uint8ClampedArray store rounds half to even; these values never land on a half.
            let px = [0, 1, 2].map(|i| (bot[i] + (top[i] - bot[i]) * t).round() as u8);
            for _ in 0..w {
                rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
        SkyPanorama {
            width: w,
            height: h,
            rgba,
            clear_color: bot.map(|v| v / 255.0),
            fill_color: top.map(|v| v / 255.0),
        }
    }

    /// The elevation the strip covers (skyRenderer.js vSpan = height * SKY_ANGLE_PER_PIXEL).
    pub fn v_span(&self) -> f32 {
        self.height as f32 * SKY_ANGLE_PER_PIXEL
    }
}
