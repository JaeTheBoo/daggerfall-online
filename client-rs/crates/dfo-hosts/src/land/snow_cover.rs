//! The snow on the ground about the player, as it is drawn (src/scenes/snowCoverHost.js, with the CPU half of
//! src/render/snowCoverGlsl.js). The snow lane's pack (dfo-travel `snowpack`) says where the snowlines lie; this module
//! holds the window of lines about the player, eases the shown lines toward the pack's, packs them into the frame's
//! texture, and answers what the ground, a flat, the grass and the feet show. It decides no outcome.
//!
//! Left to the rule side (dfo-travel / dfo-scenerules): the lattice's integration and its budget (`at`, `budgetFor`,
//! SnowpackLattice), reading a point's lines off its pack (`readNow`: snowlineOf, the cap and the ash), and the cover's
//! law (`coverAtHeight`), which the calls here take as `cover_at`.

use std::collections::HashMap;

use dfo_js::{imul, round};
use dfo_terrain::snowcap::CAP_NONE;

/// SNOW_COVER: the lattice's spacing (map pixels), its points either side of the player, the shown line's ease (s) and
/// the cover from which a pixel's buildings wear winter.
pub const SPACING: i32 = 2;
pub const RADIUS: i32 = 5;
pub const SIDE: i32 = 2 * RADIUS + 1;
pub const EASE_S: f64 = 0.6;
pub const WINTER: f64 = 0.5;
/// A map pixel's side in metres (src/world/terrain/terrainSampler.js TERRAIN_SIZE).
pub const PIXEL_M: f64 = 819.2;
/// src/render/snowCoverGlsl.js SNOW_TILE_ROW0: the ecotone's frame, a pixel's first tile north is (row0 - py) x 128.
pub const SNOW_TILE_ROW0: i32 = 512;
/// A world tile (m): the patches' lattice.
pub const SNOW_TILE_M: f64 = 6.4;
/// BARE_LINE: bare ground's snowline, never under the pack's highest level (-600 + 200 x 45).
pub const BARE_LINE: [f64; 3] = [8400.0; 3];

/// twinKey: the place cache's key of a ground set's twin (its summer records, then its winter ones).
pub fn twin_key(summer: &str) -> String {
    format!("twin:{summer}")
}

/// flatDraw: a flat's own draw against the cover at its foot (0.15..0.85), a hash of its place, so a tree is snowy
/// alike on every client and the trees across a snowline whiten in a scatter.
pub fn flat_draw(px: i32, py: i32, x: f64, z: f64) -> f64 {
    let mut h = (imul(px as f64, 0x27d4eb2d as f64)
        ^ imul(py as f64, 0x165667b1 as f64)
        ^ imul(round(x * 8.0), 0x9e3779b1u32 as f64)
        ^ imul(round(z * 8.0), 0x85ebca6bu32 as f64)) as u32;
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^= h >> 16;
    0.15 + 0.7 * ((h >> 8) as f64 / 16777216.0)
}

/// One layer of a ground set: RGBA texels.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub width: u32,
    pub height: u32,
    pub colors: Vec<u8>,
}

/// twinLayers: two ground sets as one twin's layers, `summer`'s then `winter`'s, each at the larger set's size (the
/// smaller's texels repeated, nearest). Both sets must hold at least one layer.
pub fn twin_layers(summer: &[Layer], winter: &[Layer]) -> Vec<Layer> {
    let w = summer[0].width.max(winter[0].width);
    let h = summer[0].height.max(winter[0].height);
    let fit = |l: &Layer| {
        if l.width == w && l.height == h {
            return l.clone();
        }
        let mut colors = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            let sy = (y * l.height) / h;
            for x in 0..w {
                let sx = (x * l.width) / w;
                let (o, i) = (((y * w + x) * 4) as usize, ((sy * l.width + sx) * 4) as usize);
                colors[o..o + 4].copy_from_slice(&l.colors[i..i + 4]);
            }
        }
        Layer { width: w, height: h, colors }
    };
    summer.iter().chain(winter).map(fit).collect()
}

// ---- the ground's cover as drawn, on the CPU (src/render/snowCoverGlsl.js) ----

const PATCH: [(f64, f64); 3] = [(1.0, 0.35), (4.0, 0.4), (16.0, 0.25)];
const EDGE: f64 = 0.07;
const SALT: u32 = 0x534e4f57;

fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// snowHash, in 32-bit integers as the shader takes them.
pub fn snow_hash(cx: i64, cy: i64, salt: u32) -> f64 {
    let mut h = (imul(cx as f64, 0x8da6b343u32 as f64) ^ imul(cy as f64, 0xd8163841u32 as f64)) as u32
        ^ salt.wrapping_mul(0xcb1ab31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^= h >> 16;
    (h >> 8) as f64 / 16777216.0
}

fn snow_noise(ltx: f64, ltz: f64, ox: f64, oz: f64, cell: f64, salt: u32) -> f64 {
    let (qx, qz) = (ltx / cell, ltz / cell);
    let (flx, flz) = (qx.floor(), qz.floor());
    let ix = (ox / cell).trunc() as i64 + flx as i64;
    let iz = (oz / cell).trunc() as i64 + flz as i64;
    let (fx, fz) = (qx - flx, qz - flz);
    let (ux, uz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let a = snow_hash(ix, iz, salt);
    let b = snow_hash(ix + 1, iz, salt);
    let c = snow_hash(ix, iz + 1, salt);
    let d = snow_hash(ix + 1, iz + 1, salt);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uz
}

/// snowCoverAt: the ground's cover as drawn at pixel-local metres (lx, lz) of the pixel whose first world tile is
/// (ox, oz), off its height's cover `cover`, with the patches a thin cover breaks into. 0 bare, 1 white.
pub fn snow_cover_at(cover: f64, lx: f64, lz: f64, ox: f64, oz: f64) -> f64 {
    if cover <= 0.0 || cover >= 1.0 {
        return cover.clamp(0.0, 1.0);
    }
    let (ltx, ltz) = (lx / SNOW_TILE_M, lz / SNOW_TILE_M);
    let mut p = 0.0;
    for (k, (cell, weight)) in PATCH.iter().enumerate() {
        p += weight * snow_noise(ltx, ltz, ox, oz, *cell, SALT.wrapping_add(k as u32));
    }
    p = ((p - 0.5) * 2.2 + 0.5).clamp(0.0, 1.0);
    smooth(-EDGE, EDGE, -EDGE + (1.0 + 2.0 * EDGE) * cover - p)
}

/// src/world/ecotone.js ecoOrigin: a pixel's first world tile on each axis.
pub fn eco_origin(px: i32, py: i32) -> [f64; 2] {
    [px as f64 * 128.0, (SNOW_TILE_ROW0 - py) as f64 * 128.0]
}

// ---- the window of lines ----

/// Which of a point's lines to read: the frames' (eased), the pack's now, or the pack's at the grid's last step
/// (the builds').
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Shown,
    Target,
    Build,
}

/// A lattice point's snowlines [h10, h50, h90] (m above the sea) and its perennial cap line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lines {
    pub target: [f64; 3],
    pub shown: [f64; 3],
    pub build: [f64; 3],
    pub cap: f64,
}

/// The frame's snow for the renderer (src/render/renderer.js setSnowFrame): the window's shown lines as one RGBA float texture
/// (rows south, alpha the cap line), its first point's world tile, and the map pixel whose translation anchors it.
#[derive(Clone, Debug, PartialEq)]
pub struct SnowFrame {
    pub lines: Vec<f32>,
    pub side: i32,
    pub origin: [i32; 2],
    /// The map pixel (i0 S, j0 S): its south-west corner's scene point plus a pixel north is the frame's anchor.
    pub anchor_pixel: [i32; 2],
    /// The lattice's spacing in world tiles.
    pub spacing: i32,
}

/// The window of snowlines about the player (createSnowCoverHost's `lines`, `centre`, the ease and the frame).
#[derive(Clone, Debug)]
pub struct SnowCover {
    /// The map's height in pixels (the field's z runs north from its south edge).
    pub map_height: f64,
    lines: HashMap<(i32, i32), Lines>,
    centre: Option<(i32, i32)>,
}

impl SnowCover {
    pub fn new(map_height: f64) -> Self {
        Self { map_height, lines: HashMap::new(), centre: None }
    }

    /// The lattice index nearest map pixel (px, py) (SnowpackLattice.indexOf).
    pub fn index_of(px: i32, py: i32) -> (i32, i32) {
        let s = SPACING as f64;
        (round((px as f64 + 0.5) / s) as i32, round((py as f64 + 0.5) / s) as i32)
    }

    /// windowAbout: moves the window to centre (ci, cj), letting go of every point outside it. Answers whether it moved.
    pub fn set_centre(&mut self, ci: i32, cj: i32) -> bool {
        if self.centre == Some((ci, cj)) {
            return false;
        }
        self.centre = Some((ci, cj));
        self.lines.retain(|&(i, j), _| (i - ci).abs() <= RADIUS && (j - cj).abs() <= RADIUS);
        true
    }

    /// The window's centre, if it stands anywhere.
    pub fn centre(&self) -> Option<(i32, i32)> {
        self.centre
    }

    /// readNow's result handed in by the pack's owner: a point's lines now and at the grid's last step. A point read
    /// for the first time shows its own.
    pub fn read(&mut self, i: i32, j: i32, target: [f64; 3], build: [f64; 3], cap: f64) {
        let l = self.lines.entry((i, j)).or_insert(Lines { target, shown: target, build, cap });
        l.target = target;
        l.build = build;
        l.cap = cap;
    }

    /// A point's lines, if it was read.
    pub fn lines(&self, i: i32, j: i32) -> Option<&Lines> {
        self.lines.get(&(i, j))
    }

    /// The tick's ease: each shown line walks toward its target over `dt` seconds (a gap under half a metre snaps).
    /// Answers whether any moved.
    pub fn ease(&mut self, dt: f64) -> bool {
        let k = (dt / EASE_S).min(1.0);
        let mut moved = false;
        for l in self.lines.values_mut() {
            for q in 0..3 {
                let d = l.target[q] - l.shown[q];
                if d.abs() < 0.5 {
                    if d != 0.0 {
                        l.shown[q] = l.target[q];
                        moved = true;
                    }
                    continue;
                }
                l.shown[q] += d * k;
                moved = true;
            }
        }
        moved
    }

    fn line_of(&self, i: i32, j: i32, which: Which) -> [f64; 3] {
        self.lines.get(&(i, j)).map_or(BARE_LINE, |l| match which {
            Which::Shown => l.shown,
            Which::Target => l.target,
            Which::Build => l.build,
        })
    }

    /// lineAt: the line at field metres (x, z), bilinear between the four points about it (the shader's snowLine).
    /// A point not read is bare ground.
    pub fn line_at(&self, x: f64, z: f64, which: Which) -> [f64; 3] {
        let s = SPACING as f64;
        let fi = x / PIXEL_M / s;
        let fj = (self.map_height - z / PIXEL_M) / s;
        let (i0, j0) = (fi.floor(), fj.floor());
        let (u, v) = (fi - i0, fj - j0);
        let (i0, j0) = (i0 as i32, j0 as i32);
        let a = self.line_of(i0, j0, which);
        let b = self.line_of(i0 + 1, j0, which);
        let c = self.line_of(i0, j0 + 1, which);
        let d = self.line_of(i0 + 1, j0 + 1, which);
        std::array::from_fn(|k| (a[k] * (1.0 - u) + b[k] * u) * (1.0 - v) + (c[k] * (1.0 - u) + d[k] * u) * v)
    }

    /// fieldOf: field metres of pixel (px, py)'s local point (lx, lz).
    pub fn field_of(&self, px: i32, py: i32, lx: f64, lz: f64) -> [f64; 2] {
        [px as f64 * PIXEL_M + lx, (self.map_height - 1.0 - py as f64) * PIXEL_M + lz]
    }

    /// seasonFor: whether a pixel's buildings wear winter, off the snow at its middle on the build lines, `altitude`
    /// m above the sea.
    pub fn pixel_winter(&self, px: i32, py: i32, altitude: f64, cover_at: fn([f64; 3], f64) -> f64) -> bool {
        let half = PIXEL_M / 2.0;
        let [x, z] = self.field_of(px, py, half, half);
        cover_at(self.line_at(x, z, Which::Build), altitude) >= WINTER
    }

    /// flatFor: whether a flat at pixel-local (lx, lz) wears winter: the snow at its foot against its own draw.
    pub fn flat_winter(
        &self,
        px: i32,
        py: i32,
        lx: f64,
        lz: f64,
        altitude: f64,
        cover_at: fn([f64; 3], f64) -> f64,
    ) -> bool {
        let [x, z] = self.field_of(px, py, lx, lz);
        cover_at(self.line_at(x, z, Which::Build), altitude) >= flat_draw(px, py, lx, lz)
    }

    /// drawnCover: the ground's cover as drawn at pixel (px, py)'s local (lx, lz), `altitude` m above the sea.
    pub fn drawn_cover(
        &self,
        px: i32,
        py: i32,
        lx: f64,
        lz: f64,
        altitude: f64,
        cover_at: fn([f64; 3], f64) -> f64,
    ) -> f64 {
        let [x, z] = self.field_of(px, py, lx, lz);
        let [ox, oz] = eco_origin(px, py);
        snow_cover_at(cover_at(self.line_at(x, z, Which::Shown), altitude), lx, lz, ox, oz)
    }

    /// buries: whether the drawn snow covers a grass blade's root (its own draw against the cover there).
    pub fn buries(
        &self,
        px: i32,
        py: i32,
        lx: f64,
        lz: f64,
        altitude: f64,
        cover_at: fn([f64; 3], f64) -> f64,
    ) -> bool {
        let c = self.drawn_cover(px, py, lx, lz, altitude, cover_at);
        c > 0.0 && c >= flat_draw(px, py, lx, lz)
    }

    /// winterAt's answer once the caller found the pixel and its local point: snow lies past a half.
    pub fn winter_at(
        &self,
        px: i32,
        py: i32,
        lx: f64,
        lz: f64,
        altitude: f64,
        cover_at: fn([f64; 3], f64) -> f64,
    ) -> bool {
        self.drawn_cover(px, py, lx, lz, altitude, cover_at) >= 0.5
    }

    /// winterNear: whether snow lies on any ground the window holds. `ceils` lists each window point (i, j) with its
    /// cell's highest drawn ground (SnowpackLattice's `ceil`). `None` before the window stands (the calendar answers).
    pub fn winter_near(&self, ceils: &[(i32, i32, f64)]) -> Option<bool> {
        if self.centre.is_none() || self.lines.is_empty() {
            return None;
        }
        Some(ceils.iter().any(|&(i, j, ceil)| {
            self.lines.get(&(i, j)).is_some_and(|l| l.shown[0] - 0.25 * (l.shown[1] - l.shown[0]).max(1.0) < ceil)
        }))
    }

    /// frame: the window's shown lines as texels (alpha the cap's line), or `None` before any point is read.
    pub fn frame(&self) -> Option<SnowFrame> {
        let (ci, cj) = self.centre?;
        if self.lines.is_empty() {
            return None;
        }
        let (i0, j0) = (ci - RADIUS, cj - RADIUS);
        let mut lines = Vec::with_capacity((SIDE * SIDE * 4) as usize);
        for j in 0..SIDE {
            for i in 0..SIDE {
                let l = self.line_of(i0 + i, j0 + j, Which::Shown);
                let cap = self.lines.get(&(i0 + i, j0 + j)).map_or(CAP_NONE, |l| l.cap);
                lines.extend([l[0] as f32, l[1] as f32, l[2] as f32, cap as f32]);
            }
        }
        Some(SnowFrame {
            lines,
            side: SIDE,
            origin: [i0 * SPACING * 128, (SNOW_TILE_ROW0 + 1 - j0 * SPACING) * 128],
            anchor_pixel: [i0 * SPACING, j0 * SPACING],
            spacing: SPACING * 128,
        })
    }
}

/// footSeason's pick: the feet tread winter where snow lies under them, else the host's season with its winter taken
/// off. Off the lane the caller keeps the host's season and does not ask.
pub fn foot_winter(snow_under: bool, host_winter: bool) -> FootSeason {
    match (snow_under, host_winter) {
        (true, _) => FootSeason::Winter,
        (false, true) => FootSeason::Summer,
        (false, false) => FootSeason::Host,
    }
}

/// What the footsteps tread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootSeason {
    Winter,
    Summer,
    /// The host's own season (not winter).
    Host,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover(line: [f64; 3], h: f64) -> f64 {
        // src/systems/weather/snowpack.js coverAtHeight, restated for the tests only.
        let [h10, h50, h90] = line;
        let (lo, hi) = ((h50 - h10).max(1.0), (h90 - h50).max(1.0));
        if h <= h10 {
            (0.1 + 0.1 * (h - h10) / (0.25 * lo)).max(0.0)
        } else if h <= h50 {
            0.1 + 0.4 * (h - h10) / lo
        } else if h <= h90 {
            0.5 + 0.4 * (h - h50) / hi
        } else {
            (0.9 + 0.1 * (h - h90) / (0.25 * hi)).min(1.0)
        }
    }

    #[test]
    fn flat_draw_matches_js() {
        assert_eq!(flat_draw(100, 200, 3.3, -12.7), 0.24298714995384216);
        assert_eq!(flat_draw(3000, -5, 0.0625, 409.6), 0.15443313717842103);
        assert_eq!(flat_draw(0, 0, 0.0, 0.0), 0.15);
    }

    #[test]
    fn snow_hash_and_cover_match_js() {
        assert_eq!(snow_hash(5, -7, 0x534e4f57), 0.8330078721046448);
        assert_eq!(snow_hash(-100000, 3, 1), 0.850052535533905);
        let pins = [
            (0.38, 138.4, 711.2, 179200.0, 38400.0, 0.7079747921992764),
            (0.4, 173.0, 689.0, 89600.0, -76800.0, 0.11158027545202832),
            (0.51, 363.3, 566.9, 0.0, -38400.0, 0.34345259915034476),
        ];
        for (c, lx, lz, ox, oz, want) in pins {
            assert!((snow_cover_at(c, lx, lz, ox, oz) - want).abs() < 1e-12, "{c}");
        }
        assert_eq!(snow_cover_at(0.3, 10.1, 20.2, 12800.0, 40960.0), 0.0);
        assert_eq!(snow_cover_at(1.2, 1.0, 1.0, 0.0, 0.0), 1.0);
    }

    #[test]
    fn twin_layers_fit_the_larger() {
        let s = [Layer { width: 1, height: 1, colors: vec![1, 2, 3, 4] }];
        let w = [Layer { width: 2, height: 1, colors: vec![5, 6, 7, 8, 9, 10, 11, 12] }];
        let t = twin_layers(&s, &w);
        assert_eq!(t[0].colors, vec![1, 2, 3, 4, 1, 2, 3, 4]);
        assert_eq!(t[1], w[0]);
        assert_eq!(twin_key("302"), "twin:302");
    }

    #[test]
    fn window_eases_and_frames_past_the_bay() {
        // A window over Skyrim's mountains, well past the Bay's 1000 x 500 pixels.
        let mut s = SnowCover::new(3000.0);
        let (ci, cj) = SnowCover::index_of(1700, 220);
        assert_eq!((ci, cj), (850, 110));
        assert!(s.set_centre(ci, cj));
        s.read(ci, cj, [500.0, 900.0, 1300.0], [400.0, 800.0, 1200.0], 2500.0);
        s.read(ci + 6, cj, [0.0; 3], [0.0; 3], CAP_NONE); // outside the window once it moves
                                                          // a fresh point shows its own target
        assert_eq!(s.lines(ci, cj).unwrap().shown, [500.0, 900.0, 1300.0]);
        s.read(ci, cj, [600.0, 900.2, 1300.0], [400.0, 800.0, 1200.0], 2500.0);
        assert!(s.ease(0.3));
        assert_eq!(s.lines(ci, cj).unwrap().shown, [550.0, 900.2, 1300.0]);
        let f = s.frame().unwrap();
        assert_eq!(f.lines.len(), (SIDE * SIDE * 4) as usize);
        let o = ((RADIUS * SIDE + RADIUS) * 4) as usize;
        assert_eq!(&f.lines[o..o + 4], &[550.0, 900.2, 1300.0, 2500.0]);
        assert_eq!(&f.lines[0..4], &[8400.0, 8400.0, 8400.0, CAP_NONE as f32]);
        assert_eq!(f.origin, [845 * 2 * 128, (513 - 105 * 2) * 128]);
        assert!(s.set_centre(ci + 1, cj));
        assert!(s.lines(ci + 6, cj).is_some());
        assert!(!s.set_centre(ci + 1, cj));
        // the lattice point's own field spot reads its lines unblended
        let x = ci as f64 * 2.0 * PIXEL_M;
        let z = (3000.0 - cj as f64 * 2.0) * PIXEL_M;
        assert_eq!(s.line_at(x, z, Which::Build), [400.0, 800.0, 1200.0]);
        assert!(s.winter_near(&[(ci, cj, 700.0)]).unwrap());
        assert!(!s.winter_near(&[(ci, cj, 100.0)]).unwrap());
        // high on the peak the buildings wear winter; low they do not (the pixel's middle blends four points)
        for (i, j) in [(ci + 1, cj), (ci, cj + 1), (ci + 1, cj + 1)] {
            s.read(i, j, [500.0, 900.0, 1300.0], [400.0, 800.0, 1200.0], 2500.0);
        }
        let (px, py) = (ci * 2, cj * 2);
        let mid = |s: &SnowCover| {
            let [x, z] = s.field_of(px, py, PIXEL_M / 2.0, PIXEL_M / 2.0);
            s.line_at(x, z, Which::Build)
        };
        assert!(cover(mid(&s), 3000.0) >= WINTER);
        assert!(s.pixel_winter(px, py, 3000.0, cover));
        assert!(!s.pixel_winter(px, py, 0.0, cover));
        assert!(s.winter_at(px, py, 10.0, 10.0, 3000.0, cover));
        assert!(!s.buries(px, py, 10.0, 10.0, -500.0, cover));
    }

    #[test]
    fn foot_season_follows_the_snow() {
        assert_eq!(foot_winter(true, false), FootSeason::Winter);
        assert_eq!(foot_winter(false, true), FootSeason::Summer);
        assert_eq!(foot_winter(false, false), FootSeason::Host);
    }
}
