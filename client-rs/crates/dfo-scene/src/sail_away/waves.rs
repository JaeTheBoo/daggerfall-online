//! Come Sail Away's waves (src/systems/comeSailAway/comeSailAwayWaves.js): the breakers' strip laid along every coast
//! within the mod's wave distance, its frames' mip chain, its frame clock and its material. ComeSailAway.cs's
//! UpdateWaveMesh is kept bug for bug, as the JS keeps it: the current neighbours are the last water pixel's, and the
//! neighbour rays rise from 500 over the world's origin, not over the compensation.

/// `Math.fround`.
fn f(v: f64) -> f64 {
    v as f32 as f64
}

/// TryImportTexture(112395, 2, i): the archive and record of the wave frames, and the loop's limit.
pub const WAVE_ARCHIVE: u32 = 112395;
pub const WAVE_RECORD: u32 = 2;
pub const WAVE_FRAME_LIMIT: u32 = 99;
/// The mod's thirty-two frames.
pub const WAVE_FRAME_COUNT: u32 = 32;
/// The metre over the water level at which a ray's hit is land.
pub const LAND_MARGIN: i64 = 1;
/// The WOODS.WLD height at or under which a pixel may be water (World of Daggerfall's 6).
pub const WATER_HEIGHT_MAP_VALUE: i32 = 2;
pub const WOD_WATER_HEIGHT_MAP_VALUE: i32 = 6;
/// The wave object's lift over the water (f32 0.1).
pub const WAVE_LIFT: f64 = 0.10000000149011612;
/// A map pixel to a unit (f32 819.2).
pub const WAVE_SCALE: f64 = 819.2000122070312;
const HALF: f64 = 409.6000061035156;
const QUARTER: f64 = 204.8000030517578;
const THREE_QUARTERS: f64 = 614.4000244140625;
const RAY_RISE: f64 = 500.0;
const RAY_REACH: f64 = 1000.0;
const DOWN: [f64; 3] = [0.0, -1.0, 0.0];

/// CurrentMaterial.mat: the frames tiled ten times each way, tinted, cut at a half, dithered out over the length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaveMaterial {
    pub tile: [f64; 2],
    pub color: [f64; 4],
    pub cutoff: f64,
    pub dither_start: f64,
    pub dither_end: f64,
}
pub const WAVE_MATERIAL: WaveMaterial =
    WaveMaterial { tile: [10.0, 10.0], color: [0.5, 0.75, 1.0, 1.0], cutoff: 0.5, dither_start: 0.5, dither_end: 1.0 };

/// The material's _DitherPattern (BayerDither8x8's red channel, row 0 the texture's first).
pub const BAYER_8X8: [u8; 64] = [
    3, 192, 50, 239, 16, 204, 63, 251, 129, 66, 177, 114, 141, 78, 188, 126, 34, 224, 20, 208, 47, 235, 30, 220, 161,
    98, 145, 82, 173, 110, 157, 94, 12, 200, 59, 247, 8, 196, 55, 243, 137, 75, 184, 122, 133, 71, 180, 118, 43, 231,
    27, 216, 39, 228, 24, 212, 169, 106, 153, 90, 165, 102, 149, 86,
];

/// One mip level: `channels` bytes a texel, rows in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// boxLevels: level 0 to 1 x 1, each texel the mean of the level-0 texels whose centres fall in it (texel
/// `floor((c + 0.5) * size_L / size_0)` of level L holds level-0 texel `c`), rounded to bytes. A level that halves
/// level 0 exactly is the mean of its four children; any other sums the deepest exact level whose texels fall whole
/// in one of its own.
pub fn box_levels(width: usize, height: usize, channels: usize, data: &[u8]) -> Vec<Level> {
    let bytes = |v: &[f32]| v.iter().map(|&x| (x as f64 + 0.5) as u8).collect::<Vec<u8>>();
    let mut levels = vec![Level { width, height, data: data.to_vec() }];
    // the levels that halve level 0 exactly, as means (level 0 its bytes)
    let mut exact: Vec<(Vec<f32>, usize, usize)> = vec![(data.iter().map(|&b| b as f32).collect(), width, height)];
    let mut l = 1usize;
    while width >> (l - 1) > 1 || height >> (l - 1) > 1 {
        let (w, h) = ((width >> l).max(1), (height >> l).max(1));
        let mut out = vec![0f32; w * h * channels];
        if w << l == width && h << l == height && exact.len() == l {
            let src = &exact[l - 1].0;
            let row = 2 * w * channels;
            for y in 0..h {
                for x in 0..w {
                    let a = 2 * y * row + 2 * x * channels;
                    let b = a + row;
                    let o = (y * w + x) * channels;
                    for c in 0..channels {
                        out[o + c] = ((src[a + c] as f64
                            + src[a + channels + c] as f64
                            + src[b + c] as f64
                            + src[b + channels + c] as f64)
                            * 0.25) as f32;
                    }
                }
            }
            exact.push((out.clone(), w, h));
        } else {
            let to = |c: usize, size: usize, n: usize| (((c as f64 + 0.5) * n as f64) / size as f64).floor() as usize;
            let whole = |e: usize| {
                let span = 1usize << e;
                let (_, ew, eh) = &exact[e];
                (0..*ew).all(|i| to(i * span, width, w) == to((i + 1) * span - 1, width, w))
                    && (0..*eh).all(|i| to(i * span, height, h) == to((i + 1) * span - 1, height, h))
            };
            let mut e = exact.len() - 1;
            while e > 0 && !whole(e) {
                e -= 1;
            }
            let (src, ew, eh) = (&exact[e].0, exact[e].1, exact[e].2);
            let span = 1usize << e;
            let mx: Vec<usize> = (0..ew).map(|x| to(x * span, width, w)).collect();
            let mut n = vec![0u32; w * h];
            for y in 0..eh {
                let base = to(y * span, height, h) * w;
                let mut s = y * ew * channels;
                for &m in &mx {
                    let t = base + m;
                    let o = t * channels;
                    n[t] += 1;
                    for c in 0..channels {
                        out[o + c] = (out[o + c] as f64 + src[s + c] as f64) as f32;
                    }
                    s += channels;
                }
            }
            for t in 0..w * h {
                for c in 0..channels {
                    out[t * channels + c] = (out[t * channels + c] as f64 / n[t] as f64) as f32;
                }
            }
        }
        levels.push(Level { width: w, height: h, data: bytes(&out) });
        l += 1;
    }
    levels
}

/// wavePaintLevels: a paint's chain as the wave pass samples it. Level 0 is the paint itself (its key colour kept);
/// past it each level is the mean of the frame the paint composes, premultiplied, the key's texels standing for the
/// snow record at its mean colour. `key` is rrggbbaa.
pub fn wave_paint_levels(paint: &Level, snow_mean: [u8; 3], key: &str) -> Vec<Level> {
    let k: Vec<u8> = (0..4).map(|i| u8::from_str_radix(&key[i * 2..i * 2 + 2], 16).unwrap_or(0)).collect();
    let n = paint.width * paint.height;
    let d = &paint.data;
    let mut frame = vec![0u8; n * 4];
    let round = |v: f64| (v + 0.5).floor() as u8;
    for i in 0..n {
        let o = i * 4;
        if d[o..o + 4] == k[..] {
            frame[o..o + 3].copy_from_slice(&snow_mean);
            frame[o + 3] = 255;
            continue;
        }
        let a = d[o + 3] as f64;
        for c in 0..3 {
            frame[o + c] = round((d[o + c] as f64 * a) / 255.0);
        }
        frame[o + 3] = d[o + 3];
    }
    let mut levels = box_levels(paint.width, paint.height, 4, &frame);
    levels[0] = paint.clone();
    levels
}

/// wavePictureMean: a picture's mean colour, rgb 0-255.
pub fn wave_picture_mean(pic: &Level) -> [u8; 3] {
    let n = pic.width * pic.height;
    let mut sum = [0f64; 3];
    for i in 0..n {
        for (c, s) in sum.iter_mut().enumerate() {
            *s += pic.data[i * 4 + c] as f64;
        }
    }
    sum.map(|v| (v / n as f64 + 0.5).floor() as u8)
}

/// LoadSettings: `(2f - (float)(Speed / 100)) * 0.125f`, the integer division kept.
pub fn wave_frame_time_of(speed: f64) -> f64 {
    f(f(2.0 - (speed / 100.0).trunc()) * 0.125)
}

/// LoadSettings: the dither's end is half the length, its start the fade's share of that. `(start, end)`.
pub fn wave_dither_of(length: f64, fade: f64) -> (f64, f64) {
    let wave_length = f(f(length) * 0.5);
    (f(f(fade) * wave_length), wave_length)
}

/// DaggerfallDateTime.IsDay: dawn 6 to dusk 18.
pub fn is_day_hour(hour: f64) -> bool {
    (6.0..18.0).contains(&hour)
}

/// Update's wave arm, one frame: `(index, timer, changed)`. The timer runs to the frame time, then the frame steps
/// forward by day and back by night, round the ends.
pub fn step_wave_frame(index: u32, timer: f64, frame_time: f64, dt: f64, count: u32, day: bool) -> (u32, f64, bool) {
    if timer < frame_time {
        return (index, f(timer + dt), false);
    }
    let i = if day {
        if index + 1 < count {
            index + 1
        } else {
            0
        }
    } else if index > 0 {
        index - 1
    } else {
        count - 1
    };
    (i, 0.0, true)
}

/// The wave strip's mesh: vertices (y nought), uvs, triangles and Unity's recalculated normals.
#[derive(Clone, Debug, PartialEq)]
pub struct WaveMesh {
    pub vertices: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub normals: Vec<f32>,
}

/// What UpdateWaveMesh answers: the wave object's position, the last water pixel's neighbours (land true), and the
/// mesh (none when no piece was laid).
#[derive(Clone, Debug, PartialEq)]
pub struct Waves {
    pub position: [f64; 3],
    pub neighbors: Option<[[bool; 3]; 3]>,
    pub mesh: Option<WaveMesh>,
}

/// The world the waves read: WOODS.WLD's height map value at a map pixel, and a downward ray past the player's
/// layers (`Some(hit point)` on a collider).
pub struct WaveWorld<'a> {
    pub height_map_value: &'a dyn Fn(i32, i32) -> i32,
    pub raycast: &'a dyn Fn([f64; 3], [f64; 3], f64) -> Option<[f64; 3]>,
    /// PlayerGPS.CurrentMapPixel (X, Y), any pixel of Tamriel.
    pub map_pixel: [i32; 2],
    pub world_compensation: [f64; 3],
    pub wave_distance: i32,
    pub water_level: f64,
    pub wod_terrain: bool,
}

#[derive(Default)]
struct Strip {
    last: Option<[[bool; 3]; 3]>,
    verts: Vec<[f64; 2]>,
    uvs: Vec<[f64; 2]>,
    tris: Vec<u32>,
}

/// UpdateWaveMesh past its gate (buildWaveMesh).
pub fn build_wave_mesh(w: &WaveWorld) -> Waves {
    let hmv = w.height_map_value;
    let wcy = f(w.world_compensation[1]);
    let position = [HALF, f(f(f(w.water_level) + WAVE_LIFT) + wcy), HALF];
    let [px, py] = w.map_pixel;
    let num = if w.wod_terrain { WOD_WATER_HEIGHT_MAP_VALUE } else { WATER_HEIGHT_MAP_VALUE };
    let num2 = w.water_level.trunc() + LAND_MARGIN as f64;
    let land_above = f(wcy + num2);
    let hits_land = |o: [f64; 3]| (w.raycast)(o, DOWN, RAY_REACH).is_some_and(|p| f(p[1]) > land_above);
    let mut list: Vec<[i32; 2]> = Vec::new();
    for i in -w.wave_distance..w.wave_distance + 1 {
        for j in -w.wave_distance..w.wave_distance + 1 {
            if hmv(px + i, py + j) > num {
                continue;
            }
            let vx = f(WAVE_SCALE * i as f64);
            let vz = f(WAVE_SCALE * -j as f64);
            let top = f(wcy + RAY_RISE);
            let mut flag = true;
            for (dx, dz) in [
                (QUARTER, QUARTER),
                (THREE_QUARTERS, QUARTER),
                (QUARTER, THREE_QUARTERS),
                (THREE_QUARTERS, THREE_QUARTERS),
            ] {
                if hits_land([f(dx + vx), top, f(dz + vz)]) {
                    flag = false;
                }
            }
            if flag {
                list.push([px + i, py + j]);
            }
        }
    }
    if list.is_empty() {
        return Waves { position, neighbors: None, mesh: None };
    }
    let mut st = Strip::default();
    for item in &list {
        let val8 = [f((item[0] - px) as f64), f((py - item[1]) as f64)];
        let piece = |st: &mut Strip, verts: &[[f64; 2]], uvs: &[[f64; 2]], tris: &[u32]| {
            let count = st.verts.len() as u32;
            st.verts.extend(verts.iter().map(|&[x, z]| [f(val8[0] + x), f(val8[1] + z)]));
            st.uvs.extend(uvs.iter().copied());
            st.tris.extend(tris.iter().map(|t| count + t));
        };
        let mut a = [[false; 3]; 3];
        for k in -1i32..2 {
            for l in -1i32..2 {
                let (ki, li) = ((k + 1) as usize, (l + 1) as usize);
                if hmv(item[0] + k, item[1] + l) > num {
                    a[ki][li] = true;
                } else {
                    // the neighbour's centre, from the corner of the player's pixel; its rays from 500 over it (kept)
                    let cx = f(f(HALF + f(val8[0] * WAVE_SCALE)) + f(k as f64 * WAVE_SCALE));
                    let cz = f(f(HALF + f(val8[1] * WAVE_SCALE)) + f(-l as f64 * WAVE_SCALE));
                    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                        if hits_land([f(cx + sx * QUARTER), RAY_RISE, f(cz + sz * QUARTER)]) {
                            a[ki][li] = true;
                        }
                    }
                }
            }
        }
        // currentNeighbors is taken for every water pixel's own middle (kept): the last water pixel's stands
        st.last = Some(a);
        if a[1][0] {
            piece(
                &mut st,
                &[[0.25, 0.25], [-0.25, 0.25], [-0.5, 0.5], [0.0, 1.0], [0.5, 0.5]],
                &[[0.25, 1.0], [0.75, 1.0], [1.0, 0.75], [0.5, 0.25], [0.0, 0.75]],
                &[0, 1, 4, 1, 2, 4, 2, 3, 4],
            );
            if a[0][0] {
                if a[0][1] {
                    piece(
                        &mut st,
                        &[[-0.5, 0.5], [-1.0, 1.0], [0.0, 1.0]],
                        &[[1.0, 0.75], [1.5, 0.25], [0.5, 0.25]],
                        &[0, 1, 2],
                    );
                } else {
                    piece(
                        &mut st,
                        &[[-0.5, 0.5], [-0.5, 1.0], [0.0, 1.0]],
                        &[[1.0, 0.75], [1.0, 0.25], [0.5, 0.25]],
                        &[0, 1, 2],
                    );
                    piece(
                        &mut st,
                        &[[-0.25, 0.25], [-0.5, 0.25], [-0.5, 0.5]],
                        &[[0.75, 1.0], [1.0, 1.0], [1.0, 0.75]],
                        &[0, 1, 2],
                    );
                }
            } else if !a[0][1] {
                piece(
                    &mut st,
                    &[[-0.25, 0.25], [-0.75, 0.25], [-0.5, 0.5]],
                    &[[0.75, 1.0], [1.25, 1.0], [1.0, 0.75]],
                    &[0, 1, 2],
                );
            }
            if a[2][0] {
                if a[2][1] {
                    piece(
                        &mut st,
                        &[[0.5, 0.5], [0.0, 1.0], [1.0, 1.0]],
                        &[[0.0, 0.75], [0.5, 0.25], [-0.5, 0.25]],
                        &[0, 1, 2],
                    );
                } else {
                    piece(
                        &mut st,
                        &[[0.5, 0.5], [0.0, 1.0], [0.5, 1.0]],
                        &[[0.0, 0.75], [0.5, 0.25], [0.0, 0.25]],
                        &[0, 1, 2],
                    );
                    piece(
                        &mut st,
                        &[[0.5, 0.25], [0.25, 0.25], [0.5, 0.5]],
                        &[[0.0, 1.0], [0.25, 1.0], [0.0, 0.75]],
                        &[0, 1, 2],
                    );
                }
            } else if !a[2][1] {
                piece(
                    &mut st,
                    &[[0.75, 0.25], [0.25, 0.25], [0.5, 0.5]],
                    &[[-0.25, 1.0], [0.25, 1.0], [0.0, 0.75]],
                    &[0, 1, 2],
                );
            }
        }
        if a[0][1] {
            piece(
                &mut st,
                &[[-0.25, 0.25], [-0.25, -0.25], [-0.5, -0.5], [-1.0, 0.0], [-0.5, 0.5]],
                &[[0.25, 1.0], [0.75, 1.0], [1.0, 0.75], [0.5, 0.25], [0.0, 0.75]],
                &[0, 1, 4, 1, 2, 4, 2, 3, 4],
            );
            if a[0][2] {
                if a[1][2] {
                    piece(
                        &mut st,
                        &[[-0.5, -0.5], [-1.0, -1.0], [-1.0, 0.0]],
                        &[[1.0, 0.75], [1.5, 0.25], [0.5, 0.25]],
                        &[0, 1, 2],
                    );
                } else {
                    piece(
                        &mut st,
                        &[[-0.5, -0.5], [-1.0, -0.5], [-1.0, 0.0]],
                        &[[1.0, 0.75], [1.0, 0.25], [0.5, 0.25]],
                        &[0, 1, 2],
                    );
                    piece(
                        &mut st,
                        &[[-0.25, -0.25], [-0.25, -0.5], [-0.5, -0.5]],
                        &[[0.75, 1.0], [1.0, 1.0], [1.0, 0.75]],
                        &[0, 1, 2],
                    );
                }
            } else if !a[1][2] {
                piece(
                    &mut st,
                    &[[-0.25, -0.25], [-0.25, -0.75], [-0.5, -0.5]],
                    &[[0.75, 1.0], [1.25, 1.0], [1.0, 0.75]],
                    &[0, 1, 2],
                );
            }
            if a[0][0] {
                if a[1][0] {
                    piece(
                        &mut st,
                        &[[-0.5, 0.5], [-1.0, 0.0], [-1.0, 1.0]],
                        &[[0.0, 0.75], [0.5, 0.25], [-0.5, 0.25]],
                        &[0, 1, 2],
                    );
                } else {
                    piece(
                        &mut st,
                        &[[-0.5, 0.5], [-1.0, 0.0], [-1.0, 0.5]],
                        &[[0.0, 0.75], [0.5, 0.25], [0.0, 0.25]],
                        &[0, 1, 2],
                    );
                    piece(
                        &mut st,
                        &[[-0.25, 0.5], [-0.25, 0.25], [-0.5, 0.5]],
                        &[[0.0, 1.0], [0.25, 1.0], [0.0, 0.75]],
                        &[0, 1, 2],
                    );
                }
            } else if !a[1][0] {
                piece(
                    &mut st,
                    &[[-0.25, 0.75], [-0.25, 0.25], [-0.5, 0.5]],
                    &[[-0.25, 1.0], [0.25, 1.0], [0.0, 0.75]],
                    &[0, 1, 2],
                );
            }
        }
        if a[1][2] {
            piece(
                &mut st,
                &[[-0.25, -0.25], [0.25, -0.25], [0.5, -0.5], [0.0, -1.0], [-0.5, -0.5]],
                &[[0.25, 1.0], [0.75, 1.0], [1.0, 0.75], [0.5, 0.25], [0.0, 0.75]],
                &[0, 1, 4, 1, 2, 4, 2, 3, 4],
            );
            if a[2][2] {
                if a[2][1] {
                    piece(
                        &mut st,
                        &[[0.5, -0.5], [1.0, -1.0], [0.0, -1.0]],
                        &[[1.0, 0.75], [1.5, 0.25], [0.5, 0.25]],
                        &[0, 1, 2],
                    );
                } else {
                    piece(
                        &mut st,
                        &[[0.5, -0.5], [0.5, -1.0], [0.0, -1.0]],
                        &[[1.0, 0.75], [1.0, 0.25], [0.5, 0.25]],
                        &[0, 1, 2],
                    );
                    piece(
                        &mut st,
                        &[[0.25, -0.25], [0.5, -0.25], [0.5, -0.5]],
                        &[[0.75, 1.0], [1.0, 1.0], [1.0, 0.75]],
                        &[0, 1, 2],
                    );
                }
            } else if !a[2][1] {
                piece(
                    &mut st,
                    &[[0.25, -0.25], [0.75, -0.25], [0.5, -0.5]],
                    &[[0.75, 1.0], [1.25, 1.0], [1.0, 0.75]],
                    &[0, 1, 2],
                );
            }
            if a[0][2] {
                if a[0][1] {
                    piece(
                        &mut st,
                        &[[-0.5, -0.5], [0.0, -1.0], [-1.0, -1.0]],
                        &[[0.0, 0.75], [0.5, 0.25], [-0.5, 0.25]],
                        &[0, 1, 2],
                    );
                } else {
                    piece(
                        &mut st,
                        &[[-0.5, -0.5], [0.0, -1.0], [-0.5, -1.0]],
                        &[[0.0, 0.75], [0.5, 0.25], [0.0, 0.25]],
                        &[0, 1, 2],
                    );
                    piece(
                        &mut st,
                        &[[-0.5, -0.25], [0.25, -0.25], [-0.5, -0.5]],
                        &[[0.0, 1.0], [0.25, 1.0], [0.0, 0.75]],
                        &[0, 1, 2],
                    );
                }
            } else if !a[0][1] {
                piece(
                    &mut st,
                    &[[-0.75, -0.25], [0.25, -0.25], [-0.5, -0.5]],
                    &[[-0.25, 1.0], [0.25, 1.0], [0.0, 0.75]],
                    &[0, 1, 2],
                );
            }
        }
        if !a[2][1] {
            continue;
        }
        piece(
            &mut st,
            &[[0.25, -0.25], [0.25, 0.25], [0.5, 0.5], [1.0, 0.0], [0.5, -0.5]],
            &[[0.25, 1.0], [0.75, 1.0], [1.0, 0.75], [0.5, 0.25], [0.0, 0.75]],
            &[0, 1, 4, 1, 2, 4, 2, 3, 4],
        );
        if a[2][0] {
            if a[1][0] {
                piece(
                    &mut st,
                    &[[0.5, 0.5], [1.0, 1.0], [1.0, 0.0]],
                    &[[1.0, 0.75], [1.5, 0.25], [0.5, 0.25]],
                    &[0, 1, 2],
                );
            } else {
                piece(
                    &mut st,
                    &[[0.5, 0.5], [1.0, 0.5], [1.0, 0.0]],
                    &[[1.0, 0.75], [1.0, 0.25], [0.5, 0.25]],
                    &[0, 1, 2],
                );
                piece(
                    &mut st,
                    &[[0.25, 0.25], [0.25, 0.5], [0.5, 0.5]],
                    &[[0.75, 1.0], [1.0, 1.0], [1.0, 0.75]],
                    &[0, 1, 2],
                );
            }
        } else if !a[1][0] {
            piece(
                &mut st,
                &[[0.25, 0.25], [0.25, 0.75], [0.5, 0.5]],
                &[[0.75, 1.0], [1.25, 1.0], [1.0, 0.75]],
                &[0, 1, 2],
            );
        }
        if a[2][2] {
            if a[1][2] {
                piece(
                    &mut st,
                    &[[0.5, -0.5], [1.0, 0.0], [1.0, -1.0]],
                    &[[0.0, 0.75], [0.5, 0.25], [-0.5, 0.25]],
                    &[0, 1, 2],
                );
                continue;
            }
            piece(
                &mut st,
                &[[0.5, -0.5], [1.0, 0.0], [1.0, -0.5]],
                &[[0.0, 0.75], [0.5, 0.25], [0.0, 0.25]],
                &[0, 1, 2],
            );
            piece(
                &mut st,
                &[[0.25, -0.5], [0.25, -0.25], [0.5, -0.5]],
                &[[0.0, 1.0], [0.25, 1.0], [0.0, 0.75]],
                &[0, 1, 2],
            );
        } else if !a[1][2] {
            piece(
                &mut st,
                &[[0.25, -0.75], [0.25, -0.25], [0.5, -0.5]],
                &[[-0.25, 1.0], [0.25, 1.0], [0.0, 0.75]],
                &[0, 1, 2],
            );
        }
    }
    let neighbors = st.last;
    if st.verts.is_empty() {
        return Waves { position, neighbors, mesh: None };
    }
    let n = st.verts.len();
    let mut vertices = vec![0f32; n * 3];
    for (v, p) in st.verts.iter().enumerate() {
        vertices[v * 3] = p[0] as f32;
        vertices[v * 3 + 2] = p[1] as f32;
    }
    let uvs: Vec<f32> = st.uvs.iter().flat_map(|p| [p[0] as f32, p[1] as f32]).collect();
    let normals = recalculate_normals(&vertices, &st.tris);
    Waves { position, neighbors, mesh: Some(WaveMesh { vertices, uvs, indices: st.tris, normals }) }
}

/// src/world/skinnedBake.js recalculateNormals over one sub-mesh: each vertex the normalised sum of its faces' cross products.
pub fn recalculate_normals(positions: &[f32], indices: &[u32]) -> Vec<f32> {
    let mut acc = vec![0f64; positions.len()];
    let p = |i: usize, k: usize| positions[i * 3 + k] as f64;
    for t in indices.chunks_exact(3) {
        let (i0, i1, i2) = (t[0] as usize, t[1] as usize, t[2] as usize);
        let (ux, uy, uz) = (p(i1, 0) - p(i0, 0), p(i1, 1) - p(i0, 1), p(i1, 2) - p(i0, 2));
        let (vx, vy, vz) = (p(i2, 0) - p(i0, 0), p(i2, 1) - p(i0, 1), p(i2, 2) - p(i0, 2));
        let n = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        for i in [i0, i1, i2] {
            for k in 0..3 {
                acc[i * 3 + k] += n[k];
            }
        }
    }
    let mut out = vec![0f32; positions.len()];
    for v in (0..positions.len()).step_by(3) {
        let l = crate::mesh::js_hypot(&acc[v..v + 3]);
        if l > 0.0 {
            for k in 0..3 {
                out[v + k] = (acc[v + k] / l) as f32;
            }
        }
    }
    out
}
