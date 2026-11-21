//! `src/world/ketch/ketchArt.js`: the skyship ketch's pictures, painted in code on the palette's ramps (src/world/ketch/ketchLook.js
//! KT_PAL), each an albedo, an emission and the albedo's palette indices: the deck's steel plates, the lapped Dwarven
//! hull, brass, riveted iron, the inner walls, copper pipe, grating, the aether and ember glass, the vanes, gilt, stone,
//! the edge line, the gear, the farmland far below (256 x 256), cloud and steam puffs, four arcs, the lamp, chain, net
//! and leaded glass; and resolveKetchArt, a picture recoloured from a loaded palette.

use super::look::{pal, Ramp};
use super::pixel::{
    bevel, image, noise64, noise_field, put_texel, quantize_indexed, ramp, rivet, rng, scale, step, Rgb,
};
use crate::makers::js::sin;
use crate::makers::js::{atan2, hypot, round, PI};
use crate::makers::paint::Picture;

pub const KT_ARCHIVE: u32 = 38311;
/// KT_REC: the ketch's records under KT_ARCHIVE.
pub mod rec {
    pub const DECK: u32 = 0;
    pub const HULL: u32 = 1;
    pub const BRASS: u32 = 2;
    pub const IRON: u32 = 3;
    pub const COPPER: u32 = 4;
    pub const GRATE: u32 = 5;
    pub const AETHER: u32 = 6;
    pub const EMBER: u32 = 7;
    pub const VANE: u32 = 8;
    pub const GILT: u32 = 9;
    pub const STONE: u32 = 10;
    pub const EDGE: u32 = 11;
    pub const GEAR: u32 = 12;
    pub const GROUND: u32 = 13;
    pub const CLOUD: u32 = 14;
    pub const STEAM: u32 = 15;
    pub const ARC0: u32 = 16;
    pub const ARC1: u32 = 17;
    pub const ARC2: u32 = 18;
    pub const ARC3: u32 = 19;
    pub const LAMP: u32 = 20;
    pub const CHAIN: u32 = 21;
    pub const NET: u32 = 22;
    pub const GLASS: u32 = 23;
    pub const INNER: u32 = 24;
}
pub const KT_ART_SIZE: u32 = 64;
pub const KT_GROUND_SIZE: u32 = 256;
pub const KT_PUFF_SIZE: u32 = 64;
/// The rigging net's mesh, metres a tile.
pub const KT_NET_M: f64 = 1.5;
/// KT_GLOW: how much of its own colour each lit thing gives off.
pub mod glow {
    pub const AETHER: f64 = 0.95;
    pub const EMBER: f64 = 0.9;
    pub const LAMP: f64 = 0.85;
    pub const ARC: f64 = 1.0;
    pub const RUBBED: f64 = 0.04;
}
/// The records drawn as puffs (cut out, faced to the eye).
pub const KT_PUFF_RECORDS: [u32; 2] = [rec::CLOUD, rec::STEAM];

/// src/world/superDungeon/sdLook.js SD_RAMP.brass's steps 4 and 5, and src/world/superDungeon/sdRealmArt.js SD_EDGE_GLOW: the Hour's edge line the ketch wears.
const SD_BRASS_4: Rgb = [228.0, 184.0, 100.0];
const SD_BRASS_5: Rgb = [246.0, 206.0, 120.0];
const SD_EDGE_GLOW: f64 = 0.36;

/// A record's pictures and the albedo's palette indices.
pub struct KetchArt {
    pub albedo: Picture,
    pub emission: Picture,
    pub index: Vec<u8>,
}

const S: i64 = KT_ART_SIZE as i64;
const SF: f64 = S as f64;
const DW: &[Rgb] = pal::DWARVEN.fallback;
const ST: &[Rgb] = pal::STEEL.fallback;
const CU: &[Rgb] = pal::COPPER.fallback;
const VG: &[Rgb] = pal::VERDIGRIS.fallback;
const SN: &[Rgb] = pal::STONE.fallback;

fn img64() -> Picture {
    image(KT_ART_SIZE, KT_ART_SIZE)
}
fn put(img: &mut Picture, x: i64, y: i64, c: Rgb) {
    put_texel(img, x as f64, y as f64, c, 255);
}
fn mottle(seed: u32) -> impl Fn(f64, f64) -> f64 {
    noise64(seed, 10)
}
fn done(mut albedo: Picture, emission: Picture, ramps: &[Ramp]) -> KetchArt {
    let index = quantize_indexed(&mut albedo, ramps);
    KetchArt { albedo, emission, index }
}
fn xy(x: i64, y: i64) -> (f64, f64) {
    (x as f64, y as f64)
}

/// ketchDeckArt: the deck's steel plates in two staggered columns, their joints on a Dwarven strip, riveted.
pub fn ketch_deck_art(seed: u32) -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    let (tone, mot) = (noise64(seed, 3), mottle(seed + 1));
    let mut r = rng(seed + 2);
    let (w, l) = (32, 64);
    let shade: Vec<f64> = (0..4).map(|_| 0.24 + 0.12 * r()).collect();
    for y in 0..S {
        for x in 0..S {
            let col = x / w;
            let vv = (y + col * (l / 2)) % l;
            let u = x % w;
            let k = col * 2 + ((y + col * (l / 2)) / l) % 2;
            if u < 2 || vv < 2 {
                put(&mut albedo, x, y, if u == 0 || vv == 0 { step(ST, 0.0) } else { step(DW, 0.0) });
                continue;
            }
            let (xf, yf) = xy(x, y);
            let mut t = shade[k as usize] + 0.12 * (mot(xf, yf) - 0.5) + 0.06 * (tone(xf, yf) - 0.5);
            let (du, dv) = ((u + vv) % 6, (u - vv + 60) % 6);
            if du == 0 || dv == 0 {
                t += 0.02;
            } else if du == 1 || dv == 1 {
                t -= 0.04;
            }
            put(&mut albedo, x, y, ramp(ST, t, x, y));
        }
    }
    for col in 0..2 {
        for s in 0..2 {
            let x0 = col * w;
            let y0 = (((s * l - col * (l / 2)) % S) + S) % S;
            for j in 0..l {
                let y = (y0 + j) % S;
                if j > 2 {
                    put(&mut albedo, x0 + 2, y, step(ST, 3.0));
                    put(&mut albedo, x0 + w - 1, y, step(ST, 1.0));
                }
                if j % 16 == 8 {
                    for xx in [x0 + 5, x0 + w - 4] {
                        rivet(&mut albedo, xx as f64, y as f64, step(DW, 1.0), step(ST, 0.0), step(DW, 2.0));
                    }
                }
            }
            for i in 3..w - 1 {
                put(&mut albedo, x0 + i, (y0 + 2) % S, step(ST, 3.0));
            }
        }
    }
    done(albedo, emission, &[pal::STEEL, pal::DWARVEN])
}

/// ketchHullArt: lapped Dwarven strakes, butt joints staggered, verdigris weeping under the laps, rivet rows.
pub fn ketch_hull_art(seed: u32) -> KetchArt {
    let (mut albedo, mut emission) = (img64(), img64());
    let (tone, mot, run) = (noise64(seed, 3), mottle(seed + 1), noise_field(seed + 2, 32, SF, SF, Some(2)));
    let h = 32;
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = xy(x, y);
            let (course, v) = (y / h, y % h);
            let butt = (x + course * (S / 2)) % S;
            let weep = run(xf, yf) > 0.7 && v > 2 && v < 16;
            let c = if v >= h - 2 {
                step(DW, 0.0)
            } else if v == 0 {
                step(DW, 5.0)
            } else if butt == 0 {
                step(DW, 1.0)
            } else if weep {
                ramp(VG, 0.35 + 0.25 * (mot(xf, yf) - 0.5) + 0.25 * (1.0 - v as f64 / 16.0), x, y)
            } else {
                let lap = if v > h - 6 { 0.08 } else { 0.0 };
                ramp(DW, 0.4 + 0.16 * (mot(xf, yf) - 0.5) + 0.08 * (tone(xf, yf) - 0.5) - lap, x, y)
            };
            put(&mut albedo, x, y, c);
            if v == 0 {
                put(&mut emission, x, y, scale(c, glow::RUBBED));
            }
        }
    }
    for course in 0..2 {
        let mut x = 4;
        while x < S {
            rivet(&mut albedo, x as f64, (course * h + 3) as f64, step(DW, 4.0), step(DW, 0.0), step(DW, 4.0));
            x += 8;
        }
    }
    done(albedo, emission, &[pal::DWARVEN, pal::VERDIGRIS])
}

/// ketchBrassArt: brass banded every 16 texels, its top edge rubbed bright, riveted.
pub fn ketch_brass_art(seed: u32) -> KetchArt {
    let (mut albedo, mut emission) = (img64(), img64());
    let mot = mottle(seed);
    let r1 = pal::RUBBED.fallback;
    for y in 0..S {
        for x in 0..S {
            let band = x % 16 < 2;
            let c = if y < 3 {
                if y == 0 {
                    r1[0]
                } else {
                    step(DW, 4.0)
                }
            } else if y > S - 3 {
                step(DW, 0.0)
            } else if band {
                step(DW, if x % 16 == 0 { 1.0 } else { 3.0 })
            } else {
                let (xf, yf) = xy(x, y);
                ramp(DW, 0.4 + 0.14 * (mot(xf, yf) - 0.5), x, y)
            };
            put(&mut albedo, x, y, c);
            if y == 0 {
                put(&mut emission, x, y, scale(c, glow::RUBBED));
            }
        }
    }
    let mut x = 8;
    while x < S {
        for y in [6, S - 7] {
            rivet(&mut albedo, x as f64, y as f64, step(DW, 3.0), step(DW, 0.0), step(DW, 4.0));
        }
        x += 16;
    }
    done(albedo, emission, &[pal::DWARVEN, pal::RUBBED])
}

/// ketchIronArt: riveted steel plates, oil and rust weeping at their feet.
pub fn ketch_iron_art(seed: u32) -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    let (tone, mot, oil) = (noise64(seed, 3), mottle(seed + 1), noise_field(seed + 2, 16, SF, SF, Some(2)));
    let ru = pal::RUST.fallback;
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = xy(x, y);
            let (u, v) = (x % 32, y % 32);
            let weep = v > 26 && oil(xf, yf) > 0.72;
            let c = if weep {
                ramp(ru, 0.5 + 0.3 * (mot(xf, yf) - 0.5), x, y)
            } else {
                ramp(ST, 0.5 + 0.16 * (mot(xf, yf) - 0.5) + 0.08 * (tone(xf, yf) - 0.5), x, y)
            };
            put(&mut albedo, x, y, c);
            if u == 0 || v == 0 {
                put(&mut albedo, x, y, step(ST, 1.0));
            }
        }
    }
    for py in (0..S).step_by(32) {
        for px in (0..S).step_by(32) {
            bevel(&mut albedo, (px + 1) as f64, (py + 1) as f64, 31.0, 31.0, step(ST, 6.0), step(ST, 2.0));
            for (cx, cy) in [(5, 5), (26, 5), (5, 26), (26, 26), (16, 5), (16, 26)] {
                let (x, y) = ((px + cx) as f64, (py + cy) as f64);
                rivet(&mut albedo, x, y, step(ST, 6.0), step(ST, 1.0), step(ST, 7.0));
            }
        }
    }
    done(albedo, emission, &[pal::STEEL, pal::RUST])
}

/// ketchInnerArt: the rooms' walls, steel under a Dwarven rail, a seam down each panel's middle.
pub fn ketch_inner_art(seed: u32) -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    let (tone, mot) = (noise64(seed, 3), mottle(seed + 1));
    for y in 0..S {
        for x in 0..S {
            let v = y % 32;
            let c = if v < 4 {
                step(
                    DW,
                    if v == 0 {
                        4.0
                    } else if v == 3 {
                        0.0
                    } else {
                        2.0
                    },
                )
            } else if x % 64 == 0 {
                step(ST, 1.0)
            } else {
                let (xf, yf) = xy(x, y);
                let seam = if ((x % 64) - 32).abs() < 1 { 0.12 } else { 0.0 };
                ramp(ST, 0.46 + 0.14 * (mot(xf, yf) - 0.5) + 0.1 * (tone(xf, yf) - 0.5) - seam, x, y)
            };
            put(&mut albedo, x, y, c);
        }
    }
    for py in (0..S).step_by(32) {
        let mut x = 6;
        while x < S {
            rivet(&mut albedo, x as f64, (py + 2) as f64, step(DW, 4.0), step(DW, 0.0), step(DW, 4.0));
            x += 12;
        }
    }
    done(albedo, emission, &[pal::STEEL, pal::DWARVEN])
}

/// ketchCopperArt: copper pipe, its crown lit across v, Dwarven collars every 16 texels with verdigris in them.
pub fn ketch_copper_art(seed: u32) -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    let grain = noise_field(seed, 4, SF, SF, Some(16));
    for y in 0..S {
        for x in 0..S {
            let v = y as f64 / SF;
            let rnd = 0.5 + 0.5 * sin(v * PI * 2.0);
            let (xf, yf) = xy(x, y);
            put(&mut albedo, x, y, ramp(CU, 0.2 + 0.5 * rnd + 0.12 * (grain(xf, yf) - 0.5), x, y));
        }
    }
    for x in (0..S).step_by(16) {
        for y in 0..S {
            put(&mut albedo, x, y, step(DW, 4.0));
            put(&mut albedo, x + 1, y, step(DW, 2.0));
            put(&mut albedo, x + 2, y, if y % 6 < 2 { step(VG, 2.0) } else { step(DW, 0.0) });
        }
    }
    done(albedo, emission, &[pal::COPPER, pal::DWARVEN, pal::VERDIGRIS])
}

/// ketchGrateArt: a steel grating, bars every 8 texels.
pub fn ketch_grate_art() -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    for y in 0..S {
        for x in 0..S {
            let (u, v) = (x % 8, y % 8);
            let bar = u < 3 || v < 3;
            let c = if bar {
                step(
                    ST,
                    if u == 0 || v == 0 {
                        5.0
                    } else if u == 2 || v == 2 {
                        2.0
                    } else {
                        4.0
                    },
                )
            } else {
                step(ST, 0.0)
            };
            put(&mut albedo, x, y, c);
        }
    }
    done(albedo, emission, &[pal::STEEL])
}

/// lightGlassArt: a glass of light, bright at its heart, swirled.
fn light_glass_art(l: Ramp, g: f64, seed: u32) -> KetchArt {
    let (mut albedo, mut emission) = (img64(), img64());
    let swirl = noise64(seed, 6);
    let c_ramp = l.fallback;
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = xy(x, y);
            let (dx, dy) = ((xf - SF / 2.0) / (SF / 2.0), (yf - SF / 2.0) / (SF / 2.0));
            let d = f64::min(1.0, hypot(&[dx, dy]));
            let a = atan2(dy, dx);
            let band = 0.5 + 0.5 * sin(a * 3.0 + d * 9.0 + 6.0 * swirl(xf, yf));
            let t = (1.0 - d * 0.85 + 0.25 * (band - 0.5)).clamp(0.0, 1.0);
            let c = ramp(c_ramp, t, x, y);
            put(&mut albedo, x, y, c);
            put(&mut emission, x, y, scale(c, g * (0.35 + 0.65 * t)));
        }
    }
    done(albedo, emission, &[l])
}
/// ketchAetherArt.
pub fn ketch_aether_art() -> KetchArt {
    light_glass_art(pal::AETHER, glow::AETHER, 0x6b06)
}
/// ketchEmberArt.
pub fn ketch_ember_art() -> KetchArt {
    light_glass_art(pal::EMBER, glow::EMBER, 0x6b07)
}

/// ketchVaneArt: a vane's Dwarven fan, its ribs radiating from its foot, holes punched between them (cut out).
pub fn ketch_vane_art(seed: u32) -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    let mot = mottle(seed);
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = xy(x, y);
            let a = atan2(xf - SF / 2.0, SF - yf);
            let f = ((((a * 8.0) / PI) % 1.0) + 1.0) % 1.0;
            let rib = !(0.12..=0.94).contains(&f);
            let (hx, hy) = ((x % 8) as f64 - 3.5, (y % 8) as f64 - 3.5);
            let hole = !rib && y > 6 && y < S - 4 && hx * hx + hy * hy < 2.6;
            if hole {
                put_texel(&mut albedo, xf, yf, step(DW, 0.0), 0);
                continue;
            }
            let c = if rib {
                step(DW, if y > S - 8 { 4.0 } else { 5.0 })
            } else {
                ramp(DW, 0.38 + 0.18 * (mot(xf, yf) - 0.5), x, y)
            };
            put(&mut albedo, x, y, c);
        }
    }
    for x in 0..S {
        put(&mut albedo, x, 0, step(DW, 6.0));
        put(&mut albedo, x, 1, step(DW, 4.0));
        put(&mut albedo, x, 2, step(DW, 1.0));
    }
    done(albedo, emission, &[pal::DWARVEN])
}

/// ketchGiltArt: gilt worked with a scroll, its top edge catching the light.
pub fn ketch_gilt_art(seed: u32) -> KetchArt {
    let (mut albedo, mut emission) = (img64(), img64());
    let mot = mottle(seed);
    let g = pal::GILT.fallback;
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = xy(x, y);
            let scroll = (sin((xf / 16.0) * PI) * 6.0 - (y % 16) as f64 + 8.0).abs() < 1.0;
            let c = if scroll { step(g, 1.0) } else { ramp(g, 0.55 + 0.3 * (mot(xf, yf) - 0.5), x, y) };
            put(&mut albedo, x, y, c);
        }
    }
    for x in 0..S {
        put(&mut albedo, x, 0, step(g, 5.0));
        put(&mut emission, x, 0, scale(step(g, 5.0), 0.06));
        put(&mut albedo, x, S - 1, step(g, 0.0));
    }
    done(albedo, emission, &[pal::GILT])
}

/// ketchStoneArt: ashlar in staggered courses, bevelled, a brass strip over every other course.
pub fn ketch_stone_art(seed: u32) -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    let mut r = rng(seed);
    let mot = mottle(seed + 1);
    let (w, h, j) = (32, 16, 2);
    let shade: Vec<f64> = (0..16).map(|_| 0.36 + 0.24 * r()).collect();
    for y in 0..S {
        for x in 0..S {
            let row = y / h;
            let xs = x + (row % 2) * (w / 2);
            let bx = ((xs % w) + w) % w;
            let by = y % h;
            let k = row * 2 + (((xs % S) + S) % S) / w;
            if by < j && row % 2 == 0 {
                put(&mut albedo, x, y, step(DW, if by == 0 { 5.0 } else { 2.0 }));
                continue;
            }
            if bx < j || by < j {
                put(&mut albedo, x, y, step(SN, 0.0));
                continue;
            }
            let (xf, yf) = xy(x, y);
            put(&mut albedo, x, y, ramp(SN, shade[(k % 16) as usize] + 0.12 * (mot(xf, yf) - 0.5), x, y));
        }
    }
    for row in 0..S / h {
        for c in 0..3 {
            let x0 = (c * w - (row % 2) * (w / 2) + j) as f64;
            bevel(&mut albedo, x0, (row * h + j) as f64, (w - j) as f64, (h - j) as f64, step(SN, 5.0), step(SN, 1.0));
        }
    }
    done(albedo, emission, &[pal::STONE, pal::DWARVEN])
}

/// ketchEdgeArt: the Hour's edge line (src/world/superDungeon/sdRealmArt.js realmEdgeArt, 8 x 8 rubbed brass, alight), on the lamp's ramp.
pub fn ketch_edge_art() -> KetchArt {
    let (mut albedo, mut emission) = (image(8, 8), image(8, 8));
    for y in 0..8 {
        for x in 0..8 {
            let c = if y < 2 { SD_BRASS_5 } else { SD_BRASS_4 };
            put(&mut albedo, x, y, c);
            put(&mut emission, x, y, scale(c, SD_EDGE_GLOW));
        }
    }
    done(albedo, emission, &[pal::LAMP])
}

/// ketchGearArt: a gear's face, teeth, rim, spokes and hub.
pub fn ketch_gear_art() -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = xy(x, y);
            let (dx, dy) = ((xf + 0.5 - SF / 2.0) / (SF / 2.0), (yf + 0.5 - SF / 2.0) / (SF / 2.0));
            let d = hypot(&[dx, dy]);
            let a = atan2(dy, dx);
            let spoke = sin(a * 3.0).abs() < 0.18;
            let tooth = d > 0.86 && sin(a * 24.0) > 0.0;
            let c = if d > 1.0 {
                step(ST, 0.0)
            } else if tooth {
                step(DW, 4.0)
            } else if d > 0.78 {
                step(DW, 2.0)
            } else if d < 0.2 {
                step(DW, 5.0)
            } else if spoke {
                step(ST, 5.0)
            } else {
                step(ST, 2.0)
            };
            put(&mut albedo, x, y, c);
        }
    }
    done(albedo, emission, &[pal::STEEL, pal::DWARVEN])
}

/// ketchGroundArt: the farmland far below, 256 x 256: hedged plots of field, meadow and furrowed soil, a road, a river.
pub fn ketch_ground_art(seed: u32) -> KetchArt {
    let g = KT_GROUND_SIZE as i64;
    let gf = g as f64;
    let (mut albedo, emission) = (image(g as u32, g as u32), image(g as u32, g as u32));
    let mut r = rng(seed);
    let (fd, md, sl, wt) = (pal::FIELD.fallback, pal::MEADOW.fallback, pal::SOIL.fallback, pal::WATER.fallback);
    let tone = noise_field(seed + 1, 16, gf, gf, None);
    let cell = 32;
    // Each plot: its ramp, its tone, its furrows' way, whether it is soil (the furrowed kind).
    let plots: Vec<(&[Rgb], f64, bool, bool)> = (0..(g / cell) * (g / cell))
        .map(|_| {
            let k = r();
            let l = if k < 0.4 {
                fd
            } else if k < 0.66 {
                md
            } else {
                sl
            };
            let t = 0.3 + 0.45 * r();
            (l, t, r() < 0.5, k >= 0.66)
        })
        .collect();
    for y in 0..g {
        for x in 0..g {
            let p = plots[((y / cell) * (g / cell) + x / cell) as usize];
            let (u, v) = (x % cell, y % cell);
            let hedge = u < 1 || v < 1;
            let furrow = p.3 && (if p.2 { x } else { y }) % 4 == 0;
            let c = if hedge {
                step(fd, 1.0)
            } else {
                let (xf, yf) = xy(x, y);
                ramp(p.0, p.1 + 0.12 * (tone(xf, yf) - 0.5) - if furrow { 0.12 } else { 0.0 }, x, y)
            };
            put(&mut albedo, x, y, c);
        }
    }
    for x in 0..g {
        let xf = x as f64;
        let ry = round(gf * 0.3 + 10.0 * sin((xf / gf) * PI * 2.0));
        let wy = round(gf * 0.72 + 18.0 * sin((xf / gf) * PI * 4.0 + 1.0));
        for k in -1..=1 {
            put_texel(&mut albedo, xf, ry + k as f64, step(sl, 3.0), 255);
        }
        for k in -3i64..=3 {
            let s = if k.abs() > 2 {
                0.0
            } else if k.abs() > 0 {
                2.0
            } else {
                4.0
            };
            put_texel(&mut albedo, xf, wy + k as f64, step(wt, s), 255);
        }
    }
    done(albedo, emission, &[pal::FIELD, pal::MEADOW, pal::SOIL, pal::WATER])
}

/// puffArt: a puff of cloud lit from above, its edge lumpy and half clear; steam bluer in its shade.
fn puff_art(seed: u32, steam: bool) -> KetchArt {
    let n = KT_PUFF_SIZE as i64;
    let nf = n as f64;
    let (mut albedo, emission) = (image(n as u32, n as u32), image(n as u32, n as u32));
    let (lump, fine) = (noise_field(seed, 6, nf, nf, None), noise_field(seed + 1, 10, nf, nf, None));
    let (c_ramp, b_ramp) = (pal::CLOUD.fallback, pal::CLOUD_BLUE.fallback);
    for y in 0..n {
        for x in 0..n {
            let (xf, yf) = xy(x, y);
            let (dx, dy) = ((xf + 0.5 - nf / 2.0) / (nf / 2.0), (yf + 0.5 - nf / 2.0) / (nf / 2.0));
            let d = hypot(&[dx, dy * 1.15]);
            let edge = 0.62 + 0.32 * lump(xf, yf);
            if d > edge {
                put_texel(&mut albedo, xf, yf, step(c_ramp, 0.0), 0);
                continue;
            }
            let t = 0.35 + (0.55 * (1.0 - dy)) / 2.0 + 0.15 * (fine(xf, yf) - 0.5);
            let c = if steam && t < 0.5 { ramp(b_ramp, t * 1.6, x, y) } else { ramp(c_ramp, t, x, y) };
            put_texel(&mut albedo, xf, yf, c, if d > edge - 0.12 { 128 } else { 255 });
        }
    }
    done(albedo, emission, &[pal::CLOUD, pal::CLOUD_BLUE])
}
/// ketchCloudArt.
pub fn ketch_cloud_art() -> KetchArt {
    puff_art(0x6b0e, false)
}
/// ketchSteamArt.
pub fn ketch_steam_art() -> KetchArt {
    puff_art(0x6b0f, true)
}

/// ketchArcArt: arc `k`, a bolt of aether wandering across the picture.
pub fn ketch_arc_art(k: u32) -> KetchArt {
    let (mut albedo, mut emission) = (img64(), img64());
    let mut r = rng(0x6b10 + k);
    let a_ramp = pal::AETHER.fallback;
    let mut yy = SF / 2.0;
    for x in 0..S {
        yy = (yy + (r() - 0.5) * 7.0).clamp(10.0, SF - 10.0);
        for dy in -4i64..=4 {
            let a = dy.abs();
            let c = if a == 0 {
                step(a_ramp, 6.0)
            } else if a < 2 {
                step(a_ramp, 5.0)
            } else {
                step(a_ramp, 2.0)
            };
            if a > 3 && r() < 0.5 {
                continue;
            }
            let k = if a == 0 {
                1.0
            } else if a < 2 {
                0.8
            } else {
                0.4
            };
            put_texel(&mut albedo, x as f64, yy + dy as f64, c, 255);
            put_texel(&mut emission, x as f64, yy + dy as f64, scale(c, glow::ARC * k), 255);
        }
    }
    done(albedo, emission, &[pal::AETHER, pal::STEEL])
}

/// ketchLampArt: a lamp's glass, brightest at its heart.
pub fn ketch_lamp_art() -> KetchArt {
    let l = pal::LAMP.fallback;
    let (mut albedo, mut emission) = (img64(), img64());
    for y in 0..S {
        for x in 0..S {
            let (xf, yf) = xy(x, y);
            let d = f64::min(1.0, hypot(&[xf + 0.5 - SF / 2.0, yf + 0.5 - SF / 2.0]) / (SF / 2.0));
            let c = ramp(l, 1.0 - 0.7 * d, x, y);
            put(&mut albedo, x, y, c);
            put(&mut emission, x, y, scale(c, glow::LAMP * (1.0 - 0.5 * d)));
        }
    }
    done(albedo, emission, &[pal::LAMP])
}

/// ketchChainArt: chain links down the picture, ring and edge-on in turn.
pub fn ketch_chain_art() -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    for y in 0..S {
        for x in 0..S {
            let (v, link) = (y % 16, (y / 16) % 2);
            let u = (x as f64 - SF / 2.0).abs();
            let on = if link == 0 { (hypot(&[u / 1.6, (v - 8) as f64]) - 6.0).abs() < 2.0 } else { u < 4.0 };
            let c = if on { step(ST, if v < 6 { 5.0 } else { 3.0 }) } else { step(ST, 0.0) };
            put(&mut albedo, x, y, c);
        }
    }
    done(albedo, emission, &[pal::STEEL])
}

/// ketchNetArt: a diagonal net of cords, knotted where they cross (between them, clear).
pub fn ketch_net_art() -> KetchArt {
    let (mut albedo, emission) = (img64(), img64());
    for y in 0..S {
        for x in 0..S {
            let (u, v) = ((x + y) % S, (x - y + S) % S);
            let cord = u < 2 || v < 2;
            let knot = !(3..=S - 2).contains(&u) && !(3..=S - 2).contains(&v);
            if !cord && !knot {
                put_texel(&mut albedo, x as f64, y as f64, step(DW, 0.0), 0);
                continue;
            }
            let c = if knot {
                step(DW, 1.0)
            } else if u == 0 || v == 0 {
                step(DW, 3.0)
            } else {
                step(DW, 2.0)
            };
            put(&mut albedo, x, y, c);
        }
    }
    done(albedo, emission, &[pal::DWARVEN])
}

/// ketchGlassArt: leaded lamp-glass in a Dwarven rim.
pub fn ketch_glass_art() -> KetchArt {
    let (mut albedo, mut emission) = (img64(), img64());
    let l = pal::LAMP.fallback;
    for y in 0..S {
        for x in 0..S {
            let lead = x % 16 < 2 || y % 16 < 2;
            let rim = x < 3 || y < 3 || x > S - 4 || y > S - 4;
            let c = if rim {
                step(DW, 3.0)
            } else if lead {
                step(ST, 1.0)
            } else {
                ramp(l, 0.6 + 0.3 * sin((x + y) as f64 * 0.2), x, y)
            };
            put(&mut albedo, x, y, c);
            if !rim && !lead {
                put(&mut emission, x, y, scale(c, glow::LAMP * 0.7));
            }
        }
    }
    done(albedo, emission, &[pal::LAMP, pal::DWARVEN, pal::STEEL])
}

/// ketchArt: every record and its pictures.
pub fn ketch_art() -> Vec<(u32, KetchArt)> {
    vec![
        (rec::DECK, ketch_deck_art(0x6b01)),
        (rec::HULL, ketch_hull_art(0x6b02)),
        (rec::BRASS, ketch_brass_art(0x6b05)),
        (rec::IRON, ketch_iron_art(0x6b03)),
        (rec::COPPER, ketch_copper_art(0x6b04)),
        (rec::GRATE, ketch_grate_art()),
        (rec::AETHER, ketch_aether_art()),
        (rec::EMBER, ketch_ember_art()),
        (rec::VANE, ketch_vane_art(0x6b08)),
        (rec::GILT, ketch_gilt_art(0x6b09)),
        (rec::STONE, ketch_stone_art(0x6b0a)),
        (rec::EDGE, ketch_edge_art()),
        (rec::GEAR, ketch_gear_art()),
        (rec::GROUND, ketch_ground_art(0x6b0d)),
        (rec::CLOUD, ketch_cloud_art()),
        (rec::STEAM, ketch_steam_art()),
        (rec::ARC0, ketch_arc_art(0)),
        (rec::ARC1, ketch_arc_art(1)),
        (rec::ARC2, ketch_arc_art(2)),
        (rec::ARC3, ketch_arc_art(3)),
        (rec::LAMP, ketch_lamp_art()),
        (rec::CHAIN, ketch_chain_art()),
        (rec::NET, ketch_net_art()),
        (rec::GLASS, ketch_glass_art()),
        (rec::INNER, ketch_inner_art(0x6b11)),
    ]
}

/// resolveKetchArt: a picture recoloured from a loaded palette (`rgb`, three bytes an index), its emission scaled by
/// how each texel's colour moved. Without a palette, the picture as painted.
pub fn resolve_ketch_art(art: &KetchArt, rgb: Option<&[u8]>) -> KetchArt {
    let Some(rgb) = rgb else {
        return KetchArt { albedo: art.albedo.clone(), emission: art.emission.clone(), index: art.index.clone() };
    };
    let (a, e) = (&art.albedo.rgba, &art.emission.rgba);
    let mut albedo = image(art.albedo.width, art.albedo.height);
    let mut emission = image(art.emission.width, art.emission.height);
    for (t, &ix) in art.index.iter().enumerate() {
        let (i, j) = (ix as usize * 3, t * 4);
        for k in 0..3 {
            let (was, now) = (a[j + k] as f64, rgb[i + k] as f64);
            albedo.rgba[j + k] = now as u8;
            emission.rgba[j + k] =
                if was > 0.0 { f64::min(255.0, round((e[j + k] as f64 * now) / was)) as u8 } else { 0 };
        }
        albedo.rgba[j + 3] = a[j + 3];
        emission.rgba[j + 3] = e[j + 3];
    }
    KetchArt { albedo, emission, index: art.index.clone() }
}
