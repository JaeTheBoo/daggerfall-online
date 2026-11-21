//! The classic travel map, ported from `src/ui/travel/travelMapWindow.js` (DaggerfallTravelMapWindow.cs): TRAV0I00
//! with its clickable provinces (the TRAV0I01 picker), the region pages (FMAP*.IMG) with their location dots, the
//! identify flash, the four filters, the page arrows, the 2x zoom, and the Find box over DFU's weighted edit
//! distance ([`crate::finder`]).
//!
//! The map's pages are the Iliac Bay's own art: every map pixel this window reads is a Bay pixel on MAPS.BSA's
//! 1000x500 grid, and a place past the Bay is never on it ([`can_find_place`]). The caller answers what is at a
//! pixel through [`TravelMapState`] and is told what the player picked as a [`TravelIntent`]; the travel popup, the
//! list picker and the find field are the caller's windows. Departures: the dots' outline draws opaque (the UI
//! pipeline cuts textures at half alpha); no travel-options mod (ports, carriage, paths), no party marks, no
//! teleport mode, no coordinates popup.
//!
//! Pages past the Bay: a departure. The JS's classic window keeps to the Bay's pages (travelMapWindow.js canFindPlace,
//! mapSkin.js pastBayOnMap) and shows the land past it on the held map's continent (heldMap.js, tamrielInk.js). Here a
//! province past the Bay (regions 62..70) and the Veil's charted isles each get a page with no art: its places as
//! dots over the box they span ([`FarPage`]), found and picked as a Bay page's are. Enter opens the player's own
//! page; Tab turns through the pages past the Bay.

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::maps::REGION_NAMES;
use dfo_assets::text_rsc::Row;

use crate::finder::{cutoff_threshold, DaggerfallDistance};
use crate::hud::Art;
use crate::image::UiImage;
use crate::msgbox::{draw_message_box, layout_message_box, message_box_hit, BoxLayout, BoxRow, MbButton, MsgBoxArt};
use crate::native::{draw_img_crop, Metrics, NATIVE_W};
use crate::text::{shadow_text, Font, Label};
use crate::{Quad, Quads, TexId, WHITE};

pub const BETONY_INDEX: i32 = 19;
pub const CYBIADES_INDEX: i32 = 61;
pub const REGION_PANEL_OFFSET: f64 = 12.0;
pub const REGION_W: usize = 320;
pub const REGION_H: usize = 160;
pub const IDENTIFY_FLASH_COUNT: u32 = 4;
pub const IDENTIFY_FLASH_COUNT_SELECTED: u32 = 2;
pub const IDENTIFY_FLASH_INTERVAL: f64 = 0.5;
pub const ZOOM_FACTOR: f64 = 2.0;
pub const MAX_MATCHING_RESULTS: usize = 1000;
/// outlineDisplacements, in screen pixels.
pub const OUTLINE_DISPLACEMENTS: [(f64, f64); 4] = [(-0.5, 0.0), (0.0, -0.5), (0.0, 0.5), (0.5, 0.0)];
/// locationPixelColors' FMAP_PAL.COL indices, and the identify flash's.
pub const LOCATION_PIXEL_COLOR_INDICES: [u8; 14] = [237, 240, 243, 246, 0, 53, 51, 55, 96, 101, 39, 33, 35, 37];
pub const IDENTIFY_FLASH_COLOR_INDEX: u8 = 244;

/// The bottom bar (x, y, w, h).
pub mod rects {
    pub const EXIT: [f64; 4] = [278.0, 175.0, 39.0, 22.0];
    pub const FIND: [f64; 4] = [3.0, 175.0, 45.0, 11.0];
    pub const AT: [f64; 4] = [3.0, 186.0, 45.0, 11.0];
    pub const DUNGEONS: [f64; 4] = [50.0, 175.0, 99.0, 11.0];
    pub const TEMPLES: [f64; 4] = [50.0, 186.0, 99.0, 11.0];
    pub const HOMES: [f64; 4] = [149.0, 175.0, 80.0, 11.0];
    pub const TOWNS: [f64; 4] = [149.0, 186.0, 80.0, 11.0];
    pub const HORIZONTAL_ARROW: [f64; 4] = [231.0, 176.0, 22.0, 20.0];
    pub const VERTICAL_ARROW: [f64; 4] = [254.0, 176.0, 22.0, 20.0];
    /// The filter sheets' source rects (TRAV01I0/TRAV01I1) and the find/at cut-outs (TRAV0I03).
    pub const FILTER_SRC: [[f64; 4]; 4] =
        [[0.0, 0.0, 99.0, 11.0], [0.0, 11.0, 99.0, 11.0], [99.0, 0.0, 80.0, 11.0], [99.0, 11.0, 80.0, 11.0]];
    pub const FIND_SRC: [f64; 4] = [0.0, 0.0, 45.0, 11.0];
    pub const AT_SRC: [f64; 4] = [0.0, 11.0, 45.0, 11.0];
}

fn in_rect(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

/// `OFFSET_LOOKUP`: the map pixel each region page's top-left sits on. BAY-OWN: the Bay's page art.
pub fn page_origin(name: &str) -> Option<(i32, i32)> {
    Some(match name {
        "FMAPAI00.IMG" => (212, 340),
        "FMAPBI00.IMG" => (322, 340),
        "FMAPAI01.IMG" => (583, 279),
        "FMAPBI01.IMG" => (680, 279),
        "FMAPCI01.IMG" => (583, 340),
        "FMAPDI01.IMG" => (680, 340),
        "FMAP0I05.IMG" => (381, 4),
        "FMAP0I09.IMG" => (525, 114),
        "FMAP0I11.IMG" => (437, 340),
        "FMAPAI16.IMG" => (578, 0),
        "FMAPBI16.IMG" => (680, 0),
        "FMAPCI16.IMG" => (578, 52),
        "FMAPDI16.IMG" => (680, 52),
        "FMAP0I17.IMG" => (39, 106),
        "FMAP0I18.IMG" => (20, 29),
        "FMAP0I19.IMG" => (80, 123),
        "FMAP0I20.IMG" => (217, 293),
        "FMAP0I21.IMG" => (263, 79),
        "FMAP0I22.IMG" => (548, 219),
        "FMAP0I23.IMG" => (680, 146),
        "FMAP0I26.IMG" => (680, 80),
        "FMAP0I32.IMG" => (41, 0),
        "FMAP0I33.IMG" => (660, 101),
        "FMAP0I34.IMG" => (578, 40),
        "FMAP0I35.IMG" => (525, 3),
        "FMAP0I36.IMG" => (440, 40),
        "FMAP0I37.IMG" => (448, 0),
        "FMAP0I38.IMG" => (366, 0),
        "FMAP0I39.IMG" => (300, 8),
        "FMAP0I40.IMG" => (202, 0),
        "FMAP0I41.IMG" => (223, 6),
        "FMAP0I42.IMG" => (148, 76),
        "FMAP0I43.IMG" => (15, 340),
        "FMAP0I44.IMG" => (61, 340),
        "FMAP0I45.IMG" => (86, 338),
        "FMAP0I46.IMG" => (132, 340),
        "FMAP0I47.IMG" => (344, 309),
        "FMAP0I48.IMG" => (381, 251),
        "FMAP0I49.IMG" => (553, 255),
        "FMAP0I50.IMG" => (661, 217),
        "FMAP0I51.IMG" => (672, 275),
        "FMAP0I52.IMG" => (680, 256),
        "FMAP0I53.IMG" => (680, 340),
        "FMAP0I54.IMG" => (491, 340),
        "FMAP0I55.IMG" => (293, 340),
        "FMAP0I56.IMG" => (263, 340),
        "FMAP0I57.IMG" => (680, 157),
        "FMAP0I58.IMG" => (17, 53),
        "FMAP0I59.IMG" => (0, 0),
        "FMAP0I60.IMG" => (107, 11),
        "FMAP0I61.IMG" => (255, 275),
        _ => return None,
    })
}

/// `getRegionMapNames`: three regions page across two or four screens.
pub fn region_map_names(region: i32) -> Vec<String> {
    match region {
        0 => vec!["FMAPAI00.IMG".into(), "FMAPBI00.IMG".into()],
        1 | 16 => ["A", "B", "C", "D"].iter().map(|c| format!("FMAP{c}I{region:02}.IMG")).collect(),
        _ => vec![format!("FMAP0I{region:02}.IMG")],
    }
}

/// `hasRegionPage`: the wildernesses, the generic villages and the coast strips have no page.
pub fn has_region_page(region: i32) -> bool {
    region_map_names(region).iter().all(|n| page_origin(n).is_some())
}

/// `getRegionMapScale`: Betony's page is drawn at 4x.
pub fn region_map_scale(region: i32) -> f64 {
    if region == BETONY_INDEX {
        4.0
    } else {
        1.0
    }
}

/// The four filters; `true` hides that kind of place.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Filters {
    pub dungeons: bool,
    pub temples: bool,
    pub homes: bool,
    pub towns: bool,
}

/// `getPixelColorIndex`: a LocationTypes value's dot colour (0..13), or none when it has none or a filter hides it.
pub fn pixel_color_index(location_type: u32, f: Filters) -> Option<usize> {
    let index = match location_type {
        4 => 0,  // DungeonLabyrinth
        7 => 1,  // DungeonKeep
        10 => 2, // DungeonRuin
        12 => 3, // Graveyard
        13 => 4, // Coven
        3 => 5,  // HomeFarms
        8 => 6,  // HomeWealthy
        11 => 7, // HomePoor
        5 => 8,  // ReligionTemple
        9 => 9,  // ReligionCult
        6 => 10, // Tavern
        0 => 11, // TownCity
        1 => 12, // TownHamlet
        2 => 13, // TownVillage
        _ => return None,
    };
    let hidden = match index {
        0..=4 => f.dungeons,
        5..=7 => f.homes,
        8..=9 => f.temples,
        _ => f.towns,
    };
    (!hidden).then_some(index)
}

/// A location as the map sees it at one Bay pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The row in its region's map table.
    pub map_index: usize,
    pub location_type: u32,
    /// checkLocationDiscovered: the runtime store, the baked flag or the reveal cheat, as the caller keeps them.
    pub discovered: bool,
    /// The name as shown.
    pub name: String,
}

/// A page past the Bay: the world pixel at its top-left and its page pixels per world pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FarPage {
    pub origin: (i32, i32),
    pub scale: f64,
}

/// What the map reads from the world.
pub trait TravelMapState {
    /// MAPS.BSA's politic index at a Bay pixel (region + 128 on land).
    fn politic(&self, x: i32, y: i32) -> i32;
    /// The place at a Bay pixel, if any.
    fn place_at(&self, x: i32, y: i32) -> Option<Place>;
    /// The player's Bay pixel, or none past the Bay.
    fn player_pixel(&self) -> Option<(i32, i32)>;
    /// A region's places as shown, each with its Bay pixel (for the Find box).
    fn region_places(&self, region: i32) -> Vec<(String, (i32, i32))>;
    /// The region's name as shown.
    fn region_name(&self, region: i32) -> String {
        REGION_NAMES.get(region as usize).copied().unwrap_or("").to_string()
    }
    /// The page past the Bay of a region with no Bay page, if it has places.
    fn far_page(&self, _region: i32) -> Option<FarPage> {
        None
    }
    /// The region whose page past the Bay holds a world pixel, else -1.
    fn far_region_at(&self, _x: i32, _y: i32) -> i32 {
        -1
    }
    /// The regions with a page past the Bay, in the order Tab turns them.
    fn far_regions(&self) -> Vec<i32> {
        Vec::new()
    }
    /// The circles the region page draws under its dots (src/ui/bounty/bountyMapMark.js): the held bounties', the lairs'.
    fn marks(&self) -> Vec<MapMark> {
        Vec::new()
    }
}

/// A circle on the region page, in Bay map pixels: its centre, radius and texel colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapMark {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub rgb: [u8; 3],
}

/// `BOUNTY_DOT_RGB`: a hunt's circle, near-black (never the party's green).
pub const BOUNTY_DOT_RGB: [u8; 3] = [12, 12, 12];
/// `REVENANT_DOT_RGB`: a lair heard of, blood red.
pub const REVENANT_DOT_RGB: [u8; 3] = [122, 10, 10];
/// `BOUNTY_RING_R`: the target pixel with a ring of its neighbours as the band.
pub const BOUNTY_RING_R: f64 = 1.5;
/// `BOUNTY_MARKS_MAX`: the cap on each kind (bounties, lairs); the world applies it per kind.
pub const BOUNTY_MARKS_MAX: usize = 8;
/// `GATE_RING_BAND`, map pixels.
const RING_BAND: f64 = 1.0;

/// `bountyRingTexels`: a circle's band (`gateRingTexels`) and its target pixel, page pixels from `origin`.
pub fn ring_texels(m: &MapMark, origin: (i32, i32), w: usize, h: usize) -> Vec<(usize, usize)> {
    let (ox, oy) = origin;
    let x0 = ox.max((m.cx - m.r - 1.0).floor() as i32);
    let x1 = (ox + w as i32 - 1).min((m.cx + m.r + 1.0).ceil() as i32);
    let y0 = oy.max((m.cy - m.r - 1.0).floor() as i32);
    let y1 = (oy + h as i32 - 1).min((m.cy + m.r + 1.0).ceil() as i32);
    let mut out = Vec::new();
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = (x as f64 + 0.5 - m.cx).hypot(y as f64 + 0.5 - m.cy);
            if d <= m.r && d >= m.r - RING_BAND {
                out.push(((x - ox) as usize, (y - oy) as usize));
            }
        }
    }
    let (tx, ty) = (m.cx.floor() as i32 - ox, m.cy.floor() as i32 - oy);
    if tx >= 0 && ty >= 0 && (tx as usize) < w && (ty as usize) < h {
        out.push((tx as usize, ty as usize));
    }
    out
}

/// CanFindPlace: a quest place the classic map can show. A site past the Bay is never on these pages (the held map
/// shows the land past the Bay); a Bay place must be on the map table and discovered.
pub fn can_find_place(past_bay: bool, place: Option<&Place>) -> bool {
    !past_bay && place.is_some_and(|p| p.discovered)
}

/// The region page's location dots (`UpdateMapLocationDotsTexture`), top row first. DFU's `offset * scale` indexing
/// is kept: it is what makes the 4x Betony page plot. `colors` are the 14 dot colours (FMAP_PAL.COL).
pub fn region_dots(
    s: &dyn TravelMapState,
    region: i32,
    origin: (i32, i32),
    f: Filters,
    colors: &[[u8; 3]; 14],
) -> (UiImage, UiImage) {
    let (w, h) = (REGION_W, REGION_H);
    let scale = region_map_scale(region);
    let mut dots = vec![0u8; w * h * 4];
    let mut outline = vec![0u8; w * h * 4];
    if let Some(page) = s.far_page(region).filter(|_| !has_region_page(region)) {
        // shortcut: no circles on a page past the Bay; add them when the world's marks reach past it.
        for (_, (px, py)) in s.region_places(region) {
            let Some((x, y)) = far_texel(page, (px, py)) else { continue };
            let Some(p) = s.place_at(px, py).filter(|p| p.discovered) else { continue };
            let Some(i) = pixel_color_index(p.location_type, f) else { continue };
            let o = (y * w + x) * 4;
            let c = colors[i];
            dots[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            outline[o..o + 4].copy_from_slice(&[0, 0, 0, 128]);
        }
        let img = |rgba| UiImage { width: w as u32, height: h as u32, rgba };
        return (img(dots), img(outline));
    }
    for y in 0..h {
        for x in 0..w {
            let offset = ((((h - y - 1) * w + x) as f64) * scale) as usize;
            if offset >= w * h {
                continue;
            }
            // BAY-OWN: a page pixel is a Bay pixel on MAPS.BSA's grid.
            let (px, py) = (origin.0 + x as i32, origin.1 + y as i32);
            if s.politic(px, py) - 128 != region {
                continue;
            }
            let Some(p) = s.place_at(px, py).filter(|p| p.discovered) else { continue };
            let Some(i) = pixel_color_index(p.location_type, f) else { continue };
            // the buffer is DFU's bottom-up one; flip its row into the picture's
            let o = ((h - 1 - offset / w) * w + offset % w) * 4;
            let c = colors[i];
            dots[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
            outline[o..o + 4].copy_from_slice(&[0, 0, 0, 128]);
        }
    }
    // The marks' circles, on the open province's pixels alone (`_drawPartyMarks`'s plot).
    for m in &s.marks() {
        for (x, y) in ring_texels(m, origin, w, h) {
            let offset = ((((h - y - 1) * w + x) as f64) * scale) as usize;
            if offset >= w * h || s.politic(origin.0 + x as i32, origin.1 + y as i32) - 128 != region {
                continue;
            }
            let o = ((h - 1 - offset / w) * w + offset % w) * 4;
            dots[o..o + 4].copy_from_slice(&[m.rgb[0], m.rgb[1], m.rgb[2], 255]);
            outline[o..o + 4].copy_from_slice(&[0, 0, 0, 128]);
        }
    }
    let img = |rgba| UiImage { width: w as u32, height: h as u32, rgba };
    (img(dots), img(outline))
}

/// The province shape the identify flash fills on the overview (`UpdateIdentifyTextureForPlayerRegion`).
pub fn region_shape(picker: &DfBitmap, region: i32, flash: [u8; 3]) -> UiImage {
    let mut rgba = vec![0u8; REGION_W * REGION_H * 4];
    let w = picker.width.max(0) as usize;
    for (i, &v) in picker.data.iter().enumerate() {
        let (x, y) = (i % w.max(1), i / w.max(1));
        let row = y as i64 - REGION_PANEL_OFFSET as i64;
        if x < REGION_W && (0..REGION_H as i64).contains(&row) && v as i32 - 128 == region {
            let o = (row as usize * REGION_W + x) * 4;
            rgba[o..o + 4].copy_from_slice(&[flash[0], flash[1], flash[2], 255]);
        }
    }
    UiImage { width: REGION_W as u32, height: REGION_H as u32, rgba }
}

/// A world pixel's texel on a page past the Bay, top row first; None off the page.
pub fn far_texel(page: FarPage, (px, py): (i32, i32)) -> Option<(usize, usize)> {
    let x = (f64::from(px - page.origin.0) * page.scale).floor();
    let y = (f64::from(py - page.origin.1) * page.scale).floor();
    let inside = (0.0..REGION_W as f64).contains(&x) && (0.0..REGION_H as f64).contains(&y);
    inside.then_some((x as usize, y as usize))
}

/// The identify crosshair through a Bay pixel on a region page (`UpdateIdentifyTextureForPosition`).
pub fn crosshair(pixel: (i32, i32), origin: (i32, i32), region: i32, flash: [u8; 3]) -> UiImage {
    let y_adjust = if region == BETONY_INDEX { -477 } else { 0 };
    crosshair_at(pixel, origin, region_map_scale(region), y_adjust, flash)
}

fn crosshair_at(pixel: (i32, i32), origin: (i32, i32), scale: f64, y_adjust: i64, flash: [u8; 3]) -> UiImage {
    let sx = ((pixel.0 - origin.0) as f64 * scale).trunc() as i64;
    let sy = ((pixel.1 - origin.1) as f64 * scale).trunc() as i64 + REGION_PANEL_OFFSET as i64 + y_adjust;
    let mut rgba = vec![0u8; REGION_W * REGION_H * 4];
    for y in 0..REGION_H {
        for x in 0..REGION_W {
            if x as i64 == sx || y as i64 + REGION_PANEL_OFFSET as i64 == sy {
                let o = (y * REGION_W + x) * 4;
                rgba[o..o + 4].copy_from_slice(&[flash[0], flash[1], flash[2], 255]);
            }
        }
    }
    UiImage { width: REGION_W as u32, height: REGION_H as u32, rgba }
}

/// The window's art: TRAV0I00, TRAV0I03 (find/at), TRAV01I0/TRAV01I1 (filters on/off), the four arrows
/// (TRAVAI05 down, TRAVBI05 up, TRAVCI05 right, TRAVDI05 left) and MBRD00I0; the TRAV0I01 picker bitmap; the dot
/// and flash colours out of FMAP_PAL.COL; the box texts out of TEXT.RSC.
pub struct TravelMapArt {
    pub overworld: Art,
    pub find_at: Art,
    pub filter_on: Art,
    pub filter_off: Art,
    pub down: Art,
    pub up: Art,
    pub right: Art,
    pub left: Art,
    pub border: Art,
    pub picker: DfBitmap,
    pub dot_colors: [[u8; 3]; 14],
    pub flash: [u8; 3],
    /// TEXT.RSC 31 (the travel question, `%tcn` the place) and 13 (no such place); empty takes the English line.
    pub confirm_rows: Vec<Row>,
    pub not_found_rows: Vec<Row>,
}

/// What a press asks of the caller. The JS plays ButtonClick on Exit, Find, a region opening and a box's answer.
#[derive(Debug, Clone, PartialEq)]
pub enum TravelIntent {
    None,
    Close,
    /// Open the find field ("Enter name of place : ", 32 characters) and hand the text to [`TravelMap::find`].
    FindPrompt,
    /// Show the list picker over these names; a pick goes to [`TravelMap::find`].
    List(Vec<String>),
    /// Open the travel popup for this place of the open region.
    Travel {
        region: i32,
        map_index: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
enum Top {
    NotFound,
    Confirm,
}

/// `TravelMapWindow`.
pub struct TravelMap {
    pub selected_region: i32,
    pub mouse_over_region: i32,
    pub map_index: usize,
    pub zoom: bool,
    pub zoom_offset: (f64, f64),
    pub filters: Filters,
    pub location: Option<Place>,
    pub location_selected: bool,
    pub finding: bool,
    found_pixel: Option<(i32, i32)>,
    identifying: bool,
    identify_state: bool,
    identify_changes: u32,
    identify_last: f64,
    clock: f64,
    mouse: (f64, f64),
    top: Option<Top>,
    boxed: Option<BoxLayout>,
    textures: Option<(TexId, TexId, Option<TexId>)>,
    identify_tex: Option<TexId>,
    dirty: bool,
    /// The open page past the Bay, if the open region is one.
    far: Option<FarPage>,
}

impl TravelMap {
    /// Opens on the province map; `filters` are the player's kept ones.
    pub fn new(filters: Filters) -> TravelMap {
        let mut t = TravelMap {
            selected_region: -1,
            mouse_over_region: -1,
            map_index: 0,
            zoom: false,
            zoom_offset: (0.0, 0.0),
            filters,
            location: None,
            location_selected: false,
            finding: false,
            found_pixel: None,
            identifying: false,
            identify_state: false,
            identify_changes: 0,
            identify_last: 0.0,
            clock: 0.0,
            mouse: (0.0, 0.0),
            top: None,
            boxed: None,
            textures: None,
            identify_tex: None,
            dirty: true,
            far: None,
        };
        t.start_identify();
        t
    }

    pub fn region_selected(&self) -> bool {
        self.selected_region != -1
    }

    fn page_names(&self) -> Vec<String> {
        if self.far.is_some() {
            return Vec::new();
        }
        region_map_names(self.selected_region)
    }

    /// The open page's file name, for the caller's FMAP art cache.
    pub fn page_name(&self) -> Option<String> {
        self.region_selected().then(|| self.page_names().get(self.map_index).cloned()).flatten()
    }

    fn origin(&self) -> (i32, i32) {
        if let Some(f) = self.far {
            return f.origin;
        }
        self.page_name().and_then(|n| page_origin(&n)).unwrap_or((0, 0))
    }

    /// GetPlayerRegion: the raw politic read at the player's Bay pixel.
    pub fn player_region(s: &dyn TravelMapState) -> i32 {
        let Some((x, y)) = s.player_pixel() else { return -1 };
        // BAY-OWN: the classic map's politic read; a player past the Bay has no Bay pixel.
        let r = s.politic(x, y) - 128;
        if (0..REGION_NAMES.len() as i32).contains(&r) {
            r
        } else {
            s.far_region_at(x, y)
        }
    }

    fn start_identify(&mut self) {
        self.identifying = true;
        self.identify_state = false;
        self.identify_changes = 0;
        self.identify_last = self.clock - IDENTIFY_FLASH_INTERVAL;
        self.identify_tex = None;
    }

    fn stop_identify(&mut self, popup: bool) {
        if popup && self.finding_active() {
            self.top = Some(Top::Confirm);
        }
        self.identifying = false;
        self.identify_state = false;
        self.identify_changes = 0;
    }

    fn finding_active(&self) -> bool {
        self.identifying && self.finding && self.region_selected()
    }

    fn open_region(&mut self, s: &dyn TravelMapState, region: i32) {
        self.far = None;
        if !has_region_page(region) {
            let Some(page) = s.far_page(region) else { return };
            self.far = Some(page);
            self.zoom = false;
            // no picker under a page past the Bay: the label names its region from the start
            self.mouse_over_region = region;
        }
        self.map_index = 0;
        self.selected_region = region;
        self.finding = false;
        self.dirty = true;
        self.start_identify();
    }

    fn close_region(&mut self) {
        self.far = None;
        self.selected_region = -1;
        self.mouse_over_region = -1;
        self.location_selected = false;
        self.map_index = 0;
        self.zoom = false;
        self.start_identify();
    }

    /// GetCoordinates: the Bay pixel under the pointer on the open page.
    fn coordinates(&self) -> (i32, i32) {
        let o = self.origin();
        let (px, py) = (self.mouse.0, self.mouse.1 - REGION_PANEL_OFFSET);
        if self.zoom {
            let x = (px / ZOOM_FACTOR + self.zoom_offset.0 + o.0 as f64).floor();
            let diffy = REGION_H as f64 / ZOOM_FACTOR - py;
            let y = (REGION_H as f64 - py / ZOOM_FACTOR - self.zoom_offset.1 - diffy + o.1 as f64).floor();
            return (x as i32, y as i32);
        }
        ((o.0 as f64 + px).floor() as i32, (o.1 as f64 + py).floor() as i32)
    }

    fn update_mouse_over_location(&mut self, s: &dyn TravelMapState) {
        if !self.region_selected() || self.finding_active() {
            return;
        }
        self.location_selected = false;
        self.mouse_over_region = self.selected_region;
        let (mx, my) = self.mouse;
        if mx < 0.0 || mx > REGION_W as f64 || my < REGION_PANEL_OFFSET || my > REGION_H as f64 + REGION_PANEL_OFFSET {
            return;
        }
        if let Some(page) = self.far {
            // the nearest place within a texel and a half of the pointer
            let (c, o) = (self.coordinates(), self.origin());
            let at = (f64::from(c.0 - o.0) + 0.5, f64::from(c.1 - o.1) + 0.5);
            let near = s
                .region_places(self.selected_region)
                .into_iter()
                .map(|(_, w)| {
                    let q = (f64::from(w.0 - o.0) * page.scale, f64::from(w.1 - o.1) * page.scale);
                    ((q.0 - at.0).abs().max((q.1 - at.1).abs()), w)
                })
                .filter(|(d, _)| *d <= 1.5)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some(p) = near.and_then(|(_, w)| s.place_at(w.0, w.1)) {
                let ok = pixel_color_index(p.location_type, self.filters).is_some() && p.discovered;
                self.location = Some(p);
                self.location_selected = ok;
            }
            return;
        }
        let scale = region_map_scale(self.selected_region);
        // BAY-OWN: the pointer becomes a pixel on MAPS.BSA's Bay grid (the page art is the Bay's).
        let c = self.coordinates();
        let (mut x, mut y) = ((c.0 as f64 / scale).trunc() as i32, (c.1 as f64 / scale).trunc() as i32);
        if self.selected_region == BETONY_INDEX {
            x += 60;
            y += 212;
        }
        if self.selected_region == CYBIADES_INDEX {
            x = 440 + (x - 440) / 4;
            y = 340 + (y - 340) / 4;
        }
        let sample = s.politic(x, y) - 128;
        if sample != self.selected_region && (0..REGION_NAMES.len() as i32).contains(&sample) {
            self.mouse_over_region = sample;
            return;
        }
        if let Some(p) = s.place_at(x, y) {
            let ok = pixel_color_index(p.location_type, self.filters).is_some() && p.discovered;
            self.location = Some(p);
            self.location_selected = ok;
        }
    }

    fn update_mouse_over_region(&mut self, picker: &DfBitmap) {
        self.mouse_over_region = -1;
        let (x, y) = if self.zoom { self.coordinates() } else { (self.mouse.0 as i32, self.mouse.1 as i32) };
        let off = y as i64 * picker.width as i64 + x as i64;
        if off < 0 || off as usize >= picker.data.len() {
            return;
        }
        let r = picker.data[off as usize] as i32 - 128;
        if (0..REGION_NAMES.len() as i32).contains(&r) {
            self.mouse_over_region = r;
        }
    }

    /// `regionLabelText`: the region under the pointer, ": place" over a dot, or "Switch To: ... Region".
    pub fn label(&self, s: &dyn TravelMapState) -> String {
        if self.mouse_over_region < 0 {
            return String::new();
        }
        let r = s.region_name(self.mouse_over_region);
        if !self.region_selected() {
            return r;
        }
        if self.location_selected {
            return format!("{r} : {}", self.location.as_ref().map_or("", |p| &p.name));
        }
        if self.mouse_over_region != self.selected_region {
            return format!("Switch To: {r} Region");
        }
        r
    }

    /// `hover(vx, vy)`; `shift` pans the zoomed page.
    pub fn hover(&mut self, s: &dyn TravelMapState, art: &TravelMapArt, vx: f64, vy: f64, shift: bool) {
        if self.top.is_some() || (vx, vy) == self.mouse {
            return;
        }
        self.mouse = (vx, vy);
        if self.region_selected() {
            self.update_mouse_over_location(s);
        } else {
            self.update_mouse_over_region(&art.picker);
        }
        if self.region_selected() && self.zoom && shift && vx >= 0.0 && vy >= 0.0 {
            self.zoom_at(vx, vy);
        }
    }

    /// ZoomMapTextures: the 2x crop centred on `(vx, vy)`, clamped to the page.
    fn zoom_at(&mut self, vx: f64, vy: f64) {
        let (w, h) = (REGION_W as f64, REGION_H as f64);
        let (zw, zh) = (w / (ZOOM_FACTOR * 2.0), h / (ZOOM_FACTOR * 2.0));
        let mut sx = (vx - zw).trunc();
        let mut sy = (h + (-vy - zh)).trunc() + REGION_PANEL_OFFSET;
        if sx < 0.0 {
            sx = 0.0;
        } else if sx + w / ZOOM_FACTOR >= w {
            sx = w - w / ZOOM_FACTOR;
        }
        if sy < 0.0 {
            sy = 0.0;
        } else if sy + h / ZOOM_FACTOR >= h {
            sy = h - h / ZOOM_FACTOR;
        }
        self.zoom_offset = (sx, sy);
    }

    fn answer(&mut self, yes: bool) -> TravelIntent {
        match self.top.take() {
            Some(Top::Confirm) if yes => self.travel(),
            Some(Top::Confirm) => {
                self.stop_identify(false);
                TravelIntent::None
            }
            _ => TravelIntent::None,
        }
    }

    fn travel(&self) -> TravelIntent {
        self.location.as_ref().map_or(TravelIntent::None, |p| TravelIntent::Travel {
            region: self.selected_region,
            map_index: p.map_index,
        })
    }

    /// `click(vx, vy, right)` in virtual pixels.
    pub fn click(&mut self, s: &dyn TravelMapState, art: &TravelMapArt, vx: f64, vy: f64, right: bool) -> TravelIntent {
        match &self.top {
            Some(Top::Confirm) => {
                return match self.boxed.as_ref().and_then(|b| message_box_hit(b, vx, vy)) {
                    Some(MbButton::Yes) => self.answer(true),
                    Some(MbButton::No) => self.answer(false),
                    _ => TravelIntent::None,
                };
            }
            Some(Top::NotFound) => {
                self.top = None;
                return TravelIntent::None;
            }
            None => {}
        }
        if right {
            if self.region_selected() {
                self.zoom = !self.zoom;
                if self.zoom {
                    self.zoom_at(vx, vy);
                }
            }
            return TravelIntent::None;
        }
        if in_rect(rects::EXIT, vx, vy) {
            return self.close();
        }
        if self.region_selected() && in_rect(rects::FIND, vx, vy) {
            return TravelIntent::FindPrompt;
        }
        if in_rect(rects::AT, vx, vy) {
            self.finding = false;
            self.found_pixel = None;
            self.start_identify();
            return TravelIntent::None;
        }
        for (r, flag) in [
            (rects::DUNGEONS, &mut self.filters.dungeons),
            (rects::TEMPLES, &mut self.filters.temples),
            (rects::HOMES, &mut self.filters.homes),
            (rects::TOWNS, &mut self.filters.towns),
        ] {
            if in_rect(r, vx, vy) {
                *flag = !*flag;
                self.dirty = true;
                return TravelIntent::None;
            }
        }
        let pages = self.page_names().len();
        if self.region_selected() && pages > 1 && in_rect(rects::HORIZONTAL_ARROW, vx, vy) {
            self.map_index = if self.map_index.is_multiple_of(2) { self.map_index + 1 } else { self.map_index - 1 };
            self.dirty = true;
            return TravelIntent::None;
        }
        if self.region_selected() && pages > 2 && in_rect(rects::VERTICAL_ARROW, vx, vy) {
            self.map_index = if self.map_index > 1 { self.map_index - 2 } else { self.map_index + 2 };
            self.dirty = true;
            return TravelIntent::None;
        }
        self.mouse = (vx, vy);
        if self.region_selected() {
            self.update_mouse_over_location(s);
        } else {
            self.update_mouse_over_region(&art.picker);
        }
        let y = vy - REGION_PANEL_OFFSET;
        if vx < 0.0 || vx > REGION_W as f64 || y < 0.0 || y > REGION_H as f64 {
            return TravelIntent::None;
        }
        if !self.region_selected() {
            if self.mouse_over_region != -1 {
                self.open_region(s, self.mouse_over_region);
            }
        } else if self.location_selected {
            if self.finding_active() {
                self.stop_identify(true);
            } else {
                return self.travel();
            }
        } else if self.mouse_over_region != self.selected_region && self.mouse_over_region != -1 {
            self.open_region(s, self.mouse_over_region);
        }
        TravelIntent::None
    }

    /// CloseTravelWindows: the region page first, then the window.
    fn close(&mut self) -> TravelIntent {
        if self.region_selected() {
            self.close_region();
            TravelIntent::None
        } else {
            TravelIntent::Close
        }
    }

    /// `input(code)` with the browser's key codes; `travel_map_key` is the player's TravelMap binding.
    pub fn key(&mut self, s: &dyn TravelMapState, code: &str, travel_map_key: bool) -> TravelIntent {
        match &self.top {
            Some(Top::NotFound) => {
                self.top = None;
                return TravelIntent::None;
            }
            Some(Top::Confirm) => {
                return match code {
                    "KeyY" => self.answer(true),
                    "KeyN" | "Escape" => self.answer(false),
                    _ => TravelIntent::None,
                };
            }
            None => {}
        }
        if code == "Escape" || travel_map_key {
            return self.close();
        }
        if code == "Tab" {
            let far = s.far_regions();
            let next = far.iter().position(|r| *r == self.selected_region).map_or(0, |i| i + 1);
            match far.get(next) {
                Some(&r) => self.open_region(s, r),
                None if self.region_selected() => self.close_region(),
                None => {}
            }
            return TravelIntent::None;
        }
        if self.region_selected() {
            return match code {
                "KeyL" => {
                    let mut names: Vec<String> = s
                        .region_places(self.selected_region)
                        .into_iter()
                        .filter(|(_, (x, y))| {
                            s.place_at(*x, *y)
                                .is_some_and(|p| pixel_color_index(p.location_type, self.filters).is_some())
                        })
                        .map(|(n, _)| n)
                        .collect();
                    names.sort();
                    names.dedup();
                    TravelIntent::List(names)
                }
                "KeyF" => TravelIntent::FindPrompt,
                _ => TravelIntent::None,
            };
        }
        if (code == "Enter" || code == "NumpadEnter") && self.identifying {
            self.open_region(s, Self::player_region(s));
        }
        TravelIntent::None
    }

    /// FindLocation + HandleLocationFindEvent over the open region: one match flashes and then asks to travel; several
    /// answer the list picker; none shows "That place does not exist."
    pub fn find(&mut self, s: &dyn TravelMapState, name: &str) -> TravelIntent {
        if !self.region_selected() || name.is_empty() {
            return TravelIntent::None;
        }
        let places = s.region_places(self.selected_region);
        let names: Vec<&str> = places.iter().map(|(n, _)| n.as_str()).collect();
        let d = DaggerfallDistance::new(&names);
        let mut matching = Vec::new();
        let mut cut: Option<f64> = None;
        for m in d.find_best_matches(name, MAX_MATCHING_RESULTS) {
            // BAY-OWN: region_places hands Bay pixels; the find runs on the classic page only.
            let Some((_, px)) = places.iter().find(|(n, _)| *n == m.text) else { continue };
            let Some(p) = s.place_at(px.0, px.1).filter(|p| p.discovered) else { continue };
            match cut {
                None => {
                    cut = Some(cutoff_threshold(m.relevance));
                    self.location = Some(p);
                    self.found_pixel = Some(*px);
                }
                Some(t) if m.relevance < t => break,
                _ => {}
            }
            matching.push(m.text);
        }
        match matching.len() {
            0 => {
                self.top = Some(Top::NotFound);
                TravelIntent::None
            }
            1 => {
                self.location_selected = true;
                self.finding = true;
                self.start_identify();
                TravelIntent::None
            }
            _ => TravelIntent::List(matching),
        }
    }

    /// The flash clock; the end of a find's flash raises the travel confirmation. The JS freezes it while the find
    /// field or the list picker is open: the caller does not call `tick` while one of its windows is up.
    pub fn tick(&mut self, dt: f64) {
        if self.top.is_some() || !self.identifying {
            return;
        }
        self.clock += dt;
        let last = self.identify_state;
        if self.clock > self.identify_last + IDENTIFY_FLASH_INTERVAL {
            self.identify_state = !self.identify_state;
            self.identify_last = self.clock;
        }
        if !last && self.identify_state {
            let count = if self.location_selected { IDENTIFY_FLASH_COUNT_SELECTED } else { IDENTIFY_FLASH_COUNT };
            self.identify_changes += 1;
            if self.identify_changes > count {
                self.stop_identify(true);
            }
        }
    }

    /// `_cropRect` as UVs for a page texture `tw` x `th` drawn at offset `(dx, dy)`.
    fn page_uv(&self, tw: f64, th: f64, dx: f64, dy: f64) -> [f64; 4] {
        if !self.zoom {
            return crate::FULL_UV;
        }
        let (rx, ry) = (tw / REGION_W as f64, th / REGION_H as f64);
        let (sw, sh) = (REGION_W as f64 / ZOOM_FACTOR * rx, REGION_H as f64 / ZOOM_FACTOR * ry);
        let sx = (self.zoom_offset.0 + dx) * rx;
        let sy = th - ((self.zoom_offset.1 + dy) * ry + sh);
        [sx / tw, sy / th, (sx + sw) / tw, (sy + sh) / th]
    }

    fn page(&self, out: &mut Quads, m: Metrics, tex: TexId, (tw, th): (f64, f64), (dx, dy): (f64, f64)) {
        out.push(Quad {
            tex: Some(tex),
            x: m.ox + dx * m.s,
            y: m.oy + (REGION_PANEL_OFFSET + dy) * m.s,
            w: REGION_W as f64 * m.s,
            h: REGION_H as f64 * m.s,
            uv: self.page_uv(tw, th, dx, dy),
            color: WHITE,
        });
    }

    /// The map. `page_art` is the open page's FMAP picture (FMAP_PAL.COL), `outline` the TravelMapLocationsOutline
    /// setting; `upload` hands the dots and the flash to the GPU when they change.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn TravelMapState,
        art: &TravelMapArt,
        page_art: Option<Art>,
        outline: bool,
        font: &Font,
        boxes: Option<&MsgBoxArt>,
        m: Metrics,
        upload: &mut dyn FnMut(&UiImage) -> TexId,
    ) {
        crate::native::draw_img(out, art.overworld, m, 0.0, 0.0);
        if self.region_selected() {
            if self.dirty || self.textures.is_none() {
                let (dots, line) = region_dots(s, self.selected_region, self.origin(), self.filters, &art.dot_colors);
                self.textures = Some((upload(&dots), upload(&line), None));
                self.identify_tex = None;
                self.dirty = false;
            }
            if let Some(a) = page_art {
                self.page(out, m, a.tex, (a.w, a.h), (0.0, 0.0));
            }
            let (dots, line, _) = self.textures.expect("built above");
            if outline {
                for (dx, dy) in OUTLINE_DISPLACEMENTS {
                    self.page(out, m, line, (REGION_W as f64, REGION_H as f64), (dx / m.s, dy / m.s));
                }
            }
            self.page(out, m, dots, (REGION_W as f64, REGION_H as f64), (0.0, 0.0));
        }
        if self.identifying && self.identify_state {
            if self.identify_tex.is_none() {
                let img = if self.region_selected() {
                    let (px, region) = match (self.finding_active(), self.found_pixel) {
                        (true, Some(p)) => (Some(p), self.selected_region),
                        _ => (s.player_pixel(), self.selected_region),
                    };
                    px.map(|p| match self.far {
                        Some(f) => crosshair_at(p, f.origin, f.scale, 0, art.flash),
                        None => crosshair(p, self.origin(), region, art.flash),
                    })
                } else {
                    let r = Self::player_region(s);
                    (r != -1).then(|| region_shape(&art.picker, r, art.flash))
                };
                self.identify_tex = img.map(|i| upload(&i));
            }
            if let Some(t) = self.identify_tex {
                self.page(out, m, t, (REGION_W as f64, REGION_H as f64), (0.0, 0.0));
            }
        }
        if self.region_selected() && !self.zoom {
            let b = art.border;
            draw_img_crop(
                out,
                b,
                m,
                [0.0, 0.0, b.w, b.h],
                [0.0, REGION_PANEL_OFFSET, REGION_W as f64, REGION_H as f64],
            );
        }
        if self.region_selected() {
            draw_img_crop(out, art.find_at, m, rects::FIND_SRC, rects::FIND);
        }
        draw_img_crop(out, art.find_at, m, rects::AT_SRC, rects::AT);
        let f = self.filters;
        for (i, (dst, off)) in [
            (rects::DUNGEONS, f.dungeons),
            (rects::TEMPLES, f.temples),
            (rects::HOMES, f.homes),
            (rects::TOWNS, f.towns),
        ]
        .into_iter()
        .enumerate()
        {
            draw_img_crop(out, if off { art.filter_off } else { art.filter_on }, m, rects::FILTER_SRC[i], dst);
        }
        let pages = if self.region_selected() { self.page_names().len() } else { 0 };
        let whole = |a: Art| [0.0, 0.0, a.w, a.h];
        if pages > 1 {
            let a = if self.map_index.is_multiple_of(2) { art.right } else { art.left };
            draw_img_crop(out, a, m, whole(a), rects::HORIZONTAL_ARROW);
        }
        if pages > 2 {
            let a = if self.map_index > 1 { art.up } else { art.down };
            draw_img_crop(out, a, m, whole(a), rects::VERTICAL_ARROW);
        }
        let label = self.label(s);
        if !label.is_empty() {
            shadow_text(out, font, &label, m, 0.0, 2.0, Label { center_in: Some(NATIVE_W), ..Label::default() });
        }
        let or = |rows: &[Row], fallback: &str| {
            if rows.is_empty() {
                vec![BoxRow::centred(fallback)]
            } else {
                rows.iter().map(|r| BoxRow { text: r.text.clone(), center: r.center, highlight: false }).collect()
            }
        };
        let rows: Option<(Vec<BoxRow>, &[MbButton])> = match &self.top {
            Some(Top::NotFound) => Some((or(&art.not_found_rows, "That place does not exist."), &[])),
            Some(Top::Confirm) => {
                let name = self.location.as_ref().map_or("", |p| p.name.as_str());
                let mut rows = or(&art.confirm_rows, "Do you wish to travel to %tcn?");
                rows.iter_mut().for_each(|r| r.text = r.text.replacen("%tcn", name, 1));
                Some((rows, &[MbButton::Yes, MbButton::No]))
            }
            None => None,
        };
        self.boxed = match (rows, boxes) {
            (Some((rows, buttons)), Some(b)) => {
                let l = layout_message_box(font, rows, buttons);
                draw_message_box(out, b, m, font, &l, None, crate::msgbox::DEFAULT_HIGHLIGHT_COLOR);
                Some(l)
            }
            _ => None,
        };
    }
}
