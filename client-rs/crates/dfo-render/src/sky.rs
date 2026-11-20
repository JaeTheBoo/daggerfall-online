//! The sky's picture (src/render/skyRenderer.js): a panorama strip from the horizon up, wrapped round the
//! horizon, with a fill colour above it. The panorama is picked as the JS hosts pick it: the climate's sky base, the
//! season or the weather, the frame by the minute of the day, the night IMG with its stars.
//! The classic sky program draws no sun or moon of its own: the day frames carry the sun painted in.

use dfo_assets::sky::{SkyFile, SKY_FRAME_HEIGHT, SKY_FRAME_WIDTH};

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

impl SkyPanorama {
    /// skyRenderer.js buildDaySkyPanorama: the 1024-wide panorama for a day frame 0..63. Morning (n < 32) is
    /// [east | west] of frame n; afternoon is [mirror(west) | mirror(east)] of frame 63 - n, so the sun side moves
    /// east to west. The clear colour is DFU's `colors.west[0]` (the horizon), the fill the west half's zenith texel.
    /// `None` when the frame is out of 0..63.
    pub fn day(sky: &SkyFile, frame: i32) -> Option<SkyPanorama> {
        if !(0..64).contains(&frame) {
            return None;
        }
        let mirror = frame >= 32;
        let target = if mirror { 63 - frame } else { frame };
        let east = sky.color32(0, target)?;
        let west = sky.color32(1, target)?;
        let (w, h) = (SKY_FRAME_WIDTH, SKY_FRAME_HEIGHT);
        let halves = if mirror {
            [&west, &east]
        } else {
            [&east, &west]
        };
        let mut rgba = vec![0u8; w * 2 * h * 4];
        for (half, src) in halves.iter().enumerate() {
            for y in 0..h {
                for x in 0..w {
                    let sx = if mirror { w - 1 - x } else { x };
                    let s = (y * w + sx) * 4;
                    let d = (y * w * 2 + half * w + x) * 4;
                    rgba[d..d + 3].copy_from_slice(&src[s..s + 3]);
                    rgba[d + 3] = 255;
                }
            }
        }
        let top = (h - 1) * w * 4;
        Some(SkyPanorama {
            width: (w * 2) as u32,
            height: h as u32,
            rgba,
            clear_color: rgb01(&west[0..3]),
            fill_color: rgb01(&west[top..top + 3]),
        })
    }

    /// skyRenderer.js buildNightSkyPanorama: a night IMG (NITE??I0.IMG through its palette, rows bottom-up, after
    /// [`apply_night_stars`]) across both halves, its last column taking its neighbour's (LoadVanillaNightSky's seam
    /// fix).
    pub fn night(width: u32, height: u32, rgba: &[u8]) -> SkyPanorama {
        let (w, h) = (width as usize, height as usize);
        let mut out = vec![0u8; w * 2 * h * 4];
        for y in 0..h {
            for x in 0..w * 2 {
                let col = x % w;
                let s = (y * w
                    + if col == w - 1 {
                        w.saturating_sub(2)
                    } else {
                        col
                    })
                    * 4;
                let d = (y * w * 2 + x) * 4;
                out[d..d + 3].copy_from_slice(&rgba[s..s + 3]);
                out[d + 3] = 255;
            }
        }
        let top = (h.saturating_sub(1)) * w * 4;
        SkyPanorama {
            width: width * 2,
            height,
            rgba: out,
            clear_color: rgb01(&rgba[0..3]),
            fill_color: rgb01(&rgba[top..top + 3]),
        }
    }
}

fn rgb01(c: &[u8]) -> [f32; 3] {
    [
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
    ]
}

/// DFU's WeatherStyle as the sky reads it (world/weather.js skyOffsetForWeather): Normal 0, Rain1 4, Rain2 5,
/// Snow1 6, Snow2 7.
pub type WeatherStyle = i32;

/// The SKY##.DAT index (world.js / exterior.js `sky.use`): the climate's sky base (dfo-assets' climate settings,
/// `sky_base`) plus the calendar season (Fall 0, Spring 1, Summer 2, Winter 3) in normal weather, else the weather
/// style.
pub fn sky_index(sky_base: i32, style: WeatherStyle, season: i32) -> i32 {
    sky_base + if style == 0 { season } else { style }
}

/// skyRenderer.js nightSkyImageName (LoadVanillaNightSky): NITE??I0.IMG for a sky index.
pub fn night_sky_image_name(sky_index: i32) -> String {
    let n = match sky_index {
        0..=7 => 3,
        8..=15 => 1,
        16..=23 => 2,
        _ => 0,
    };
    format!("NITE{n:02}I0.IMG")
}

/// worldClock.js skyFrameForTime and shared.js skyFrameForWeatherTime: the day frame 0..63 for a minute of the day
/// (dawn 06:00 to dusk 18:00 mapped onto 0..63), or `None` for the night sky. Bad weather (`style` != 0) has no clear
/// night sky: DFU then draws day frame 0.
pub fn sky_frame_for_time(minute_of_day: i32, style: WeatherStyle) -> Option<i32> {
    let m = minute_of_day.rem_euclid(1440);
    let hour = m / 60;
    if !(6..18).contains(&hour) {
        return if style == 0 { None } else { Some(0) };
    }
    let fraction = (m - 360) as f64 / 720.0;
    // Math.round: a half rounds up.
    Some(((fraction * 63.0 + 0.5).floor() as i32).clamp(0, 63))
}

/// shared.js STAR_CHANCE and STAR_COLOR_INDICES (DaggerfallSky.cs's star pass).
pub const STAR_CHANCE: f64 = 0.004;
pub const STAR_COLOR_INDICES: [u8; 6] = [16, 32, 74, 105, 112, 120];

/// shared.js applyNightStars (LoadVanillaNightSky :586-603): on the palette-index bitmap, before the palette, each
/// index 17..31 becomes a star at STAR_CHANCE. The game keeps one `NetRandom::new(0)` for the sky's life, so a
/// second night continues the same sequence.
pub fn apply_night_stars(indices: &mut [u8], random: &mut NetRandom) {
    for d in indices {
        if *d > 16 && *d < 32 && random.next_double() < STAR_CHANCE {
            *d = STAR_COLOR_INDICES[random.next(0, STAR_COLOR_INDICES.len() as i32) as usize];
        }
    }
}

/// .NET's System.Random (formats/netRuntime.js NetRandom): DFU's stars come from its sequence.
#[derive(Clone, Debug)]
pub struct NetRandom {
    seed: [i32; 56],
    inext: usize,
    inextp: usize,
}

const MBIG: i32 = i32::MAX;
const MSEED: i32 = 161_803_398;

impl NetRandom {
    pub fn new(seed: i32) -> NetRandom {
        let mut a = [0i32; 56];
        let sub = if seed == i32::MIN { MBIG } else { seed.abs() };
        let mut mj = MSEED - sub;
        a[55] = mj;
        let mut mk = 1i32;
        for i in 1..55 {
            let ii = (21 * i) % 55;
            a[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 {
                mk = mk.wrapping_add(MBIG);
            }
            mj = a[ii];
        }
        for _ in 1..5 {
            for i in 1..56 {
                a[i] = a[i].wrapping_sub(a[1 + (i + 30) % 55]);
                if a[i] < 0 {
                    a[i] = a[i].wrapping_add(MBIG);
                }
            }
        }
        NetRandom {
            seed: a,
            inext: 0,
            inextp: 21,
        }
    }

    fn sample(&mut self) -> i32 {
        self.inext = if self.inext + 1 >= 56 {
            1
        } else {
            self.inext + 1
        };
        self.inextp = if self.inextp + 1 >= 56 {
            1
        } else {
            self.inextp + 1
        };
        let mut r = self.seed[self.inext].wrapping_sub(self.seed[self.inextp]);
        if r == MBIG {
            r -= 1;
        }
        if r < 0 {
            r = r.wrapping_add(MBIG);
        }
        self.seed[self.inext] = r;
        r
    }

    /// Random.NextDouble.
    pub fn next_double(&mut self) -> f64 {
        self.sample() as f64 * (1.0 / MBIG as f64)
    }

    /// Random.Next(min, max), the small-range arm.
    pub fn next(&mut self, min: i32, max: i32) -> i32 {
        (self.next_double() * (max - min) as f64).trunc() as i32 + min
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_and_indices() {
        assert_eq!(sky_frame_for_time(5 * 60 + 59, 0), None);
        assert_eq!(
            sky_frame_for_time(23 * 60, 4),
            Some(0),
            "a rainy night draws day frame 0"
        );
        assert_eq!(sky_frame_for_time(6 * 60, 0), Some(0));
        assert_eq!(sky_frame_for_time(12 * 60, 0), Some(32), "31.5 rounds up");
        assert_eq!(sky_frame_for_time(17 * 60 + 59, 0), Some(63));
        assert_eq!(sky_index(24, 0, 3), 27);
        assert_eq!(sky_index(24, 6, 3), 30);
        assert_eq!(night_sky_image_name(9), "NITE01I0.IMG");
        assert_eq!(night_sky_image_name(30), "NITE00I0.IMG");
    }

    #[test]
    fn night_seam_and_colours() {
        // 3 x 2: rows bottom-up; the last column takes column 1's colour
        let px = |v: u8| [v, v, v, 255];
        let rgba: Vec<u8> = [1, 2, 3, 4, 5, 6].iter().flat_map(|&v| px(v)).collect();
        let p = SkyPanorama::night(3, 2, &rgba);
        assert_eq!(p.width, 6);
        let row0: Vec<u8> = p.rgba[..24].chunks(4).map(|c| c[0]).collect();
        assert_eq!(row0, [1, 2, 2, 1, 2, 2]);
        assert_eq!(p.clear_color, [1.0 / 255.0; 3]);
        assert_eq!(p.fill_color, [4.0 / 255.0; 3]);
    }
}
