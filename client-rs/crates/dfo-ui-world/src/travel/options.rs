//! What Travel Options adds to the travel map, ported from `src/ui/travel/travelMapOptions.js`: the ports filter's
//! and the page arrows' anchors, the region page drawn with its paths, the location info rows, and the resume and
//! teleport prompts. The teleport's price is the caller's: [`teleport_cost_prompt`] only words the number it is given.

use super::paths::{
    draw_location, draw_path, is_location_large, pack_color, DOT_SCALE, PATH_RIVERS, PATH_ROADS, PATH_STREAMS,
    PATH_TRACKS, RIVER_COLOR, ROAD_COLOR, STREAM_COLOR, TRACK_COLOR,
};
use super::{format, TEXT};

pub const PORTS_SIZE: [f64; 2] = [45.0, 11.0];
pub const PORT_FILTER_POS: [f64; 2] = [231.0, 180.0];
pub const PORT_FILTER_MOVED: [f64; 2] = [231.0, 173.0];
pub const HORIZ_ARROW_POS: [f64; 2] = [231.0, 176.0];
pub const HORIZ_ARROW_MOVED: [f64; 2] = [231.0, 184.0];
pub const VERT_ARROW_POS: [f64; 2] = [254.0, 176.0];
pub const VERT_ARROW_MOVED: [f64; 2] = [254.0, 184.0];

/// The location info window's column stops.
pub const INFO_TABS: [f64; 3] = [60.0, 140.0, 200.0];
/// Location types that never show the info window (dungeons, graveyards, covens ...).
pub const INFO_REFUSED_TYPES: [u32; 6] = [13, 7, 4, 10, 12, 0xffff];
/// BuildingTypes.GuildHall.
pub const BUILDING_GUILD_HALL: u32 = 11;

/// Where the ports filter and the two arrows stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortsBar {
    pub ports: [f64; 2],
    pub horizontal_arrow: [f64; 2],
    pub vertical_arrow: [f64; 2],
}

/// `portsBarAnchors`: moved up when the region page has page arrows.
pub fn ports_bar_anchors(paging: bool) -> PortsBar {
    if paging {
        PortsBar { ports: PORT_FILTER_MOVED, horizontal_arrow: HORIZ_ARROW_MOVED, vertical_arrow: VERT_ARROW_MOVED }
    } else {
        PortsBar { ports: PORT_FILTER_POS, horizontal_arrow: HORIZ_ARROW_POS, vertical_arrow: VERT_ARROW_POS }
    }
}

/// A place on the region page, as the caller summarises it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageDot {
    pub location_type: u32,
    pub map_id: i64,
    /// The dot draws large (`IsLocationLarge`, or Immersive Travel's own answer).
    pub large: Option<bool>,
}

/// What the region page reads. Pixels are world pixels.
pub trait PageSource {
    fn paths_at(&self, x: i64, y: i64, kind: usize) -> u8;
    /// A discovered place shown on the page (the caller applies discovery and the ports filter).
    fn dot_at(&self, x: i64, y: i64) -> Option<PageDot>;
    /// The dot's colour index (`getPixelColorIndex`), `None` for no dot.
    fn color_index(&self, location_type: u32) -> Option<usize>;
}

/// The region page's frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionPage {
    pub origin_x: i64,
    pub origin_y: i64,
    pub width: i64,
    pub height: i64,
    pub scale: f64,
    pub show_paths: [bool; 4],
    pub only_large_dots: bool,
    pub marked_map_id: i64,
    pub mark_color: Option<[u8; 4]>,
    /// The outline buffer's colour, when the outline is on.
    pub outline: Option<u32>,
}

/// `drawRegionPageWithPaths`: the page's dots and paths into `dots` (5x) and the outline pixels into `outline` (1x).
pub fn draw_region_page_with_paths(
    dots: &mut [u32],
    outline: &mut [u32],
    p: &RegionPage,
    colors: &[u32],
    src: &dyn PageSource,
) {
    dots.fill(0);
    outline.fill(0);
    let width5 = p.width * DOT_SCALE;
    let mut px = [0u32; 4];
    px[PATH_STREAMS] = pack_color(STREAM_COLOR);
    px[PATH_TRACKS] = pack_color(TRACK_COLOR);
    px[PATH_RIVERS] = pack_color(RIVER_COLOR);
    px[PATH_ROADS] = pack_color(ROAD_COLOR);
    let mark = p.mark_color.map(pack_color);
    for y in 0..p.height {
        for x in 0..p.width {
            let offset = (((p.height - y - 1) * p.width + x) as f64 * p.scale).trunc() as i64;
            if offset >= p.width * p.height {
                continue;
            }
            let offset5 = (((p.height - y - 1) * DOT_SCALE * width5 + x * DOT_SCALE) as f64 * p.scale).trunc() as i64;
            let (mx, my) = (p.origin_x + x, p.origin_y + y);
            for kind in [PATH_STREAMS, PATH_TRACKS, PATH_RIVERS, PATH_ROADS] {
                if p.show_paths[kind] {
                    draw_path(dots, offset5, width5, src.paths_at(mx, my, kind), px[kind]);
                }
            }
            let Some(dot) = src.dot_at(mx, my) else { continue };
            let Some(index) = src.color_index(dot.location_type) else { continue };
            if let (Some(c), Ok(o)) = (p.outline, usize::try_from(offset)) {
                if let Some(v) = outline.get_mut(o) {
                    *v = c;
                }
            }
            let color = colors.get(index).copied().unwrap_or(0);
            let large = dot.large.unwrap_or_else(|| is_location_large(dot.location_type, p.only_large_dots));
            let highlight = (dot.map_id == p.marked_map_id).then(|| mark.unwrap_or(color));
            draw_location(dots, offset5, width5, color, large, highlight);
        }
    }
}

/// A named building of the place, as the caller lists them.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoBuilding {
    pub building_type: u32,
    pub display_name: String,
    /// `isNamedBuildingType`.
    pub named: bool,
}

/// The location info window's text.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoRows {
    /// "Guild Halls:    " and the halls' names, or empty.
    pub guilds: String,
    /// Each building type with its name and how many the place has, by type.
    pub rows: Vec<(u32, String, usize)>,
}

/// `locationInfoRows`: `None` when the place shows no info.
pub fn location_info_rows(
    location_type: u32,
    buildings: &[InfoBuilding],
    type_name: &dyn Fn(u32) -> String,
) -> Option<InfoRows> {
    if INFO_REFUSED_TYPES.contains(&location_type) || buildings.is_empty() {
        return None;
    }
    let mut counts: std::collections::BTreeMap<u32, usize> = Default::default();
    let mut guilds: Vec<String> = Vec::new();
    for b in buildings.iter().filter(|b| b.named) {
        let name = b.display_name.strip_prefix("The ").unwrap_or(&b.display_name).to_string();
        if b.building_type == BUILDING_GUILD_HALL {
            if !guilds.contains(&name) {
                guilds.push(name);
            }
            continue;
        }
        *counts.entry(b.building_type).or_default() += 1;
    }
    if counts.is_empty() && guilds.is_empty() {
        return None;
    }
    guilds.sort();
    Some(InfoRows {
        guilds: if guilds.is_empty() {
            String::new()
        } else {
            format!("{}{}", TEXT.msg_guild_halls, guilds.join(", "))
        },
        rows: counts.into_iter().map(|(t, n)| (t, type_name(t), n)).collect(),
    })
}

/// "Resume your journey to {0}?"
pub fn resume_prompt(destination: &str) -> String {
    format(TEXT.msg_resume, &[destination])
}

/// The teleport question for a price the caller worked out.
pub fn teleport_cost_prompt(cost: i64) -> String {
    format(TEXT.msg_teleport_cost, &[&cost.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_counts_named_buildings_and_names_the_halls() {
        let b = |t, n: &str| InfoBuilding { building_type: t, display_name: n.into(), named: true };
        let r = location_info_rows(
            0,
            &[b(11, "The Mages Guild"), b(11, "The Fighters Guild"), b(14, "Smith"), b(14, "Smith 2")],
            &|t| format!("type {t}"),
        )
        .unwrap();
        assert_eq!(r.guilds, "Guild Halls:    Fighters Guild, Mages Guild");
        assert_eq!(r.rows, vec![(14, "type 14".into(), 2)]);
        assert!(location_info_rows(13, &[b(14, "x")], &|_| String::new()).is_none());
    }
}
