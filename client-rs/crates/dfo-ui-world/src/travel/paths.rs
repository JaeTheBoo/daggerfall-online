//! The travel map's path and dot pixels, ported from `src/ui/travel/travelPathsOverlay.js` (Travel Options'
//! DrawPath, DrawLocation and DrawMapSection) and the junction mini-map of `src/ui/travel/travelJunctionMap.js`.
//!
//! Buffers hold packed RGBA (`r | g << 8 | b << 16 | a << 24`, the JS's `packRGBA`), bottom row first as the mod
//! writes them. A write outside the buffer is dropped, as a JS typed array drops it. Map pixels are the world's
//! (negative west and north of the Bay); [`in_world_grid`] bounds them, never a 0..999 test.

use dfo_intent::world_pixel_ok;
use dfo_ui::image::UiImage;

pub const ROAD_COLOR: [u8; 4] = [60, 60, 60, 255];
pub const TRACK_COLOR: [u8; 4] = [160, 118, 74, 255];
pub const RIVER_COLOR: [u8; 4] = [48, 79, 250, 255];
pub const STREAM_COLOR: [u8; 4] = [48, 120, 230, 255];

/// The four path kinds, in the mod's own index order (`src/world/road/pathData.js`).
pub const PATH_ROADS: usize = 0;
pub const PATH_TRACKS: usize = 1;
pub const PATH_RIVERS: usize = 2;
pub const PATH_STREAMS: usize = 3;

/// Each map pixel is this many buffer pixels a side.
pub const DOT_SCALE: i64 = 5;

pub const JUNCTION_MAP_WIDTH: i64 = 20;
pub const JUNCTION_MAP_HEIGHT: i64 = 20;
pub const JUNCTION_MAP_W2: i64 = JUNCTION_MAP_WIDTH / 2;
pub const JUNCTION_MAP_H2: i64 = JUNCTION_MAP_HEIGHT / 2;
pub const JUNCTION_MAP_W5: i64 = JUNCTION_MAP_WIDTH * DOT_SCALE;
/// The player's own buffer pixel on the junction map.
pub const JUNCTION_HERE_PT: i64 =
    JUNCTION_MAP_H2 * JUNCTION_MAP_WIDTH * 25 - 3 * JUNCTION_MAP_WIDTH * 5 + JUNCTION_MAP_W2 * 5 + 2;
pub const JUNCTION_TEX_W: i64 = JUNCTION_MAP_WIDTH * DOT_SCALE;
pub const JUNCTION_TEX_H: i64 = JUNCTION_MAP_HEIGHT * DOT_SCALE;

/// MapsFile's TownCity and TownHamlet location types.
const TOWN_CITY: u32 = 0;
const TOWN_HAMLET: u32 = 1;

pub fn pack_rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    (a as u32) << 24 | (b as u32) << 16 | (g as u32) << 8 | r as u32
}

pub fn pack_color(c: [u8; 4]) -> u32 {
    pack_rgba(c[0], c[1], c[2], c[3])
}

/// src/world/worldWide/worldGrid.js inWorldGrid: a pixel of the world's grid.
pub fn in_world_grid(px: i64, py: i64) -> bool {
    i32::try_from(px).is_ok_and(world_pixel_ok) && i32::try_from(py).is_ok_and(world_pixel_ok)
}

fn put(buf: &mut [u32], i: i64, px: u32) {
    if let Some(p) = usize::try_from(i).ok().and_then(|i| buf.get_mut(i)) {
        *p = px;
    }
}

/// `drawPath`: one map pixel's path byte (bit 1 NW .. bit 128 N) as strokes from its centre, `offset` its 5x5 cell.
pub fn draw_path(buf: &mut [u32], offset: i64, width: i64, path_data: u8, px: u32) {
    if path_data == 0 {
        return;
    }
    let w = width;
    put(buf, offset + w * 2 + 2, px);
    let arms: [(u8, [i64; 2]); 8] = [
        (8, [2, w + 2]),               // S
        (16, [4, w + 3]),              // SE
        (32, [w * 2 + 3, w * 2 + 4]),  // E
        (64, [w * 3 + 3, w * 4 + 4]),  // NE
        (128, [w * 3 + 2, w * 4 + 2]), // N
        (1, [w * 3 + 1, w * 4]),       // NW
        (2, [w * 2, w * 2 + 1]),       // W
        (4, [0, w + 1]),               // SW
    ];
    for (bit, at) in arms {
        if path_data & bit != 0 {
            for a in at {
                put(buf, offset + a, px);
            }
        }
    }
}

/// `drawLocation`: a place's dot (5x5 large, 3x3 small) and, when highlighted, the mark's square round it.
pub fn draw_location(buf: &mut [u32], offset: i64, width: i64, px: u32, large: bool, highlight: Option<u32>) {
    let (st, en) = if large { (0, 5) } else { (1, 4) };
    for y in st..en {
        for x in st..en {
            put(buf, offset + y * width + x, px);
        }
    }
    let Some(mark) = highlight else { return };
    for y in [-2, 6] {
        for x in -2..7 {
            put(buf, offset + y * width + x, mark);
        }
    }
    for x in [-2, 6] {
        for y in -2..7 {
            put(buf, offset + y * width + x, mark);
        }
    }
}

/// `isLocationLarge`: towns and hamlets draw large, or every place when the setting asks.
pub fn is_location_large(location_type: u32, only_large_dots: bool) -> bool {
    location_type == TOWN_CITY || location_type == TOWN_HAMLET || only_large_dots
}

/// `junctionDirectionIndex`: the pip one step from the player toward a direction bit; 0 for none.
pub fn junction_direction_index(direction: u8) -> i64 {
    let (here, w5) = (JUNCTION_HERE_PT, JUNCTION_MAP_W5);
    match direction {
        128 => here + w5,
        64 => here + w5 + 1,
        32 => here + 1,
        16 => here - w5 + 1,
        8 => here - w5,
        4 => here - w5 - 1,
        2 => here - 1,
        1 => here + w5 - 1,
        _ => 0,
    }
}

/// A discovered place on a map pixel, as the section draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DotPlace {
    pub discovered: bool,
    pub location_type: u32,
    pub map_id: i64,
}

/// What a map section reads of the world. The caller answers by world pixel.
pub trait SectionSource {
    /// The path byte of `kind` ([`PATH_ROADS`] ..) at a world pixel.
    fn paths_at(&self, x: i64, y: i64, kind: usize) -> u8;
    fn location_at(&self, x: i64, y: i64) -> Option<DotPlace>;
    /// A location type's dot colour (packed), or `None` for no dot.
    fn color_of(&self, location_type: u32) -> Option<u32>;
}

/// A section's place and options.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Section {
    pub origin_x: i64,
    pub origin_y: i64,
    pub width: i64,
    pub height: i64,
    pub circular: bool,
    pub only_large_dots: bool,
    pub marked_map_id: i64,
    pub mark_color: Option<u32>,
    pub show_paths: [bool; 4],
}

/// `drawMapSection`: a `width x height` window of map pixels into `buf` (cleared first).
pub fn draw_map_section(buf: &mut [u32], s: &Section, src: &dyn SectionSource) {
    buf.fill(0);
    let width5 = s.width * DOT_SCALE;
    let (track, road) = (pack_color(TRACK_COLOR), pack_color(ROAD_COLOR));
    for y in 0..s.height {
        let mp_y = s.origin_y + y;
        for x in 0..s.width {
            let mp_x = s.origin_x + x;
            if !in_world_grid(mp_x, mp_y) {
                continue;
            }
            if s.circular && s.height == s.width {
                let dx = (x - s.width / 2) as f64 + 0.5;
                let dy = (y - s.height / 2) as f64 + 0.5;
                if (dx.abs().powi(2) + dy.abs().powi(2)).sqrt() >= (s.height as f64 + 1.5) / 2.0 {
                    continue;
                }
            }
            let offset = (s.height - y - 1) * s.width + x;
            if offset >= s.width * s.height {
                continue;
            }
            let offset5 = (s.height - y - 1) * DOT_SCALE * width5 + x * DOT_SCALE;
            if s.show_paths[PATH_TRACKS] {
                draw_path(buf, offset5, width5, src.paths_at(mp_x, mp_y, PATH_TRACKS), track);
            }
            if s.show_paths[PATH_ROADS] {
                draw_path(buf, offset5, width5, src.paths_at(mp_x, mp_y, PATH_ROADS), road);
            }
            let Some(loc) = src.location_at(mp_x, mp_y).filter(|l| l.discovered) else { continue };
            if let Some(color) = src.color_of(loc.location_type) {
                let large = is_location_large(loc.location_type, s.only_large_dots);
                let mark = (loc.map_id == s.marked_map_id).then(|| s.mark_color.unwrap_or(color));
                draw_location(buf, offset5, width5, color, large, mark);
            }
        }
    }
}

/// The junction map's own settings (Travel Options' junction map options).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JunctionSettings {
    /// `[x, y, size]` in virtual pixels.
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub circular: bool,
    pub variable_size_dots: bool,
    pub mark_color: Option<[u8; 4]>,
    pub player_color: Option<[u8; 4]>,
    /// The square under the map, when it is opaque.
    pub background: Option<[u8; 4]>,
}

impl Default for JunctionSettings {
    fn default() -> Self {
        JunctionSettings {
            x: 235.0,
            y: 10.0,
            size: 75.0,
            circular: true,
            variable_size_dots: false,
            mark_color: None,
            player_color: None,
            background: None,
        }
    }
}

/// `TravelJunctionMap`: the mini-map a followed path shows at a fork, redrawn only when the pixel or the
/// direction changes.
#[derive(Debug, Clone, PartialEq)]
pub struct JunctionMap {
    pub enabled: bool,
    pub buf: Vec<u32>,
    pub last_drawn: Option<(i64, i64, u8)>,
}

impl Default for JunctionMap {
    fn default() -> Self {
        JunctionMap { enabled: false, buf: vec![0; (JUNCTION_TEX_W * JUNCTION_TEX_H) as usize], last_drawn: None }
    }
}

impl JunctionMap {
    /// `[x, y, w, h]` in virtual pixels.
    pub fn rect(s: &JunctionSettings) -> [f64; 4] {
        [s.x, s.y, s.size, s.size]
    }

    pub fn draw(
        &mut self,
        at: (i64, i64),
        direction: u8,
        s: &JunctionSettings,
        marked_map_id: i64,
        src: &dyn SectionSource,
    ) {
        let section = Section {
            origin_x: at.0 - JUNCTION_MAP_W2,
            origin_y: at.1 - JUNCTION_MAP_H2,
            width: JUNCTION_MAP_WIDTH,
            height: JUNCTION_MAP_HEIGHT,
            circular: s.circular,
            only_large_dots: !s.variable_size_dots,
            marked_map_id,
            mark_color: s.mark_color.map(pack_color),
            show_paths: [true, true, false, false],
        };
        draw_map_section(&mut self.buf, &section, src);
        let player = pack_color(s.player_color.unwrap_or([255, 0, 0, 255]));
        put(&mut self.buf, JUNCTION_HERE_PT, player);
        let pip = junction_direction_index(direction);
        if pip > 0 {
            put(&mut self.buf, pip, player);
        }
        self.last_drawn = Some((at.0, at.1, direction));
    }

    /// `update`: draws when the pixel or direction changed; answers whether it drew.
    pub fn update(
        &mut self,
        at: (i64, i64),
        direction: u8,
        s: &JunctionSettings,
        marked: i64,
        src: &dyn SectionSource,
    ) -> bool {
        if self.last_drawn == Some((at.0, at.1, direction)) {
            return false;
        }
        self.draw(at, direction, s, marked, src);
        true
    }

    /// The buffer as a picture, top row first (the buffer is bottom row first).
    pub fn image(&self) -> UiImage {
        buffer_image(&self.buf, JUNCTION_TEX_W as u32, JUNCTION_TEX_H as u32)
    }
}

/// A packed bottom-row-first buffer as a top-row-first picture.
pub fn buffer_image(buf: &[u32], w: u32, h: u32) -> UiImage {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for row in (0..h as usize).rev() {
        for &p in &buf[row * w as usize..(row + 1) * w as usize] {
            rgba.extend_from_slice(&p.to_le_bytes());
        }
    }
    UiImage { width: w, height: h, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Cross;
    impl SectionSource for Cross {
        fn paths_at(&self, x: i64, y: i64, kind: usize) -> u8 {
            if kind == PATH_ROADS && (x == -1205 || y == -340) {
                0xff
            } else {
                0
            }
        }
        fn location_at(&self, x: i64, y: i64) -> Option<DotPlace> {
            (x == -1205 && y == -340).then_some(DotPlace { discovered: true, location_type: 0, map_id: 7 })
        }
        fn color_of(&self, _: u32) -> Option<u32> {
            Some(pack_rgba(1, 2, 3, 255))
        }
    }

    #[test]
    fn a_junction_past_the_bay_draws_its_roads_and_the_player() {
        let mut j = JunctionMap::default();
        let s = JunctionSettings::default();
        assert!(j.update((-1205, -340), 32, &s, 7, &Cross));
        assert!(!j.update((-1205, -340), 32, &s, 7, &Cross));
        assert_eq!(j.buf[JUNCTION_HERE_PT as usize], pack_rgba(255, 0, 0, 255));
        assert_eq!(j.buf[(JUNCTION_HERE_PT + 1) as usize], pack_rgba(255, 0, 0, 255));
        assert!(j.buf.iter().any(|&p| p == pack_color(ROAD_COLOR)));
    }

    #[test]
    fn a_section_off_the_world_draws_nothing() {
        let mut buf = vec![0; 100 * 100];
        let s = Section {
            origin_x: 9000,
            origin_y: 0,
            width: 20,
            height: 20,
            circular: false,
            only_large_dots: true,
            marked_map_id: -1,
            mark_color: None,
            show_paths: [true; 4],
        };
        draw_map_section(&mut buf, &s, &Cross);
        assert!(buf.iter().all(|&p| p == 0));
    }
}
