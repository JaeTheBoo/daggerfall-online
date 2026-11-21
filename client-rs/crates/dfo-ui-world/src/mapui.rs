//! The map doors' shared pieces, ported from `src/ui/map` (src/ui/map/mapScale.js, src/ui/map/mapSkin.js, src/ui/map/mapStrip.js) and the table they
//! read, `src/systems/map/mapTabs.js`: the held map's interface scale, which map a door opens, the sheets each place
//! offers, and the tab strip across the paper's top with its grab law.
//!
//! The strip letters its tabs in the classic bitmap font where the JS letters them in the hand face, so a tab's
//! width comes from the caller's `measure`; everything else (order, spacing, the nearest-box hit) is the JS's.

use std::collections::HashMap;

use dfo_ui::native::Metrics;
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::ink::pen;

/// The height the map's interface was drawn for, CSS pixels.
pub const MAP_SCALE_BASE_H: f64 = 1080.0;
pub const MAP_SCALE_MIN: f64 = 0.75;
pub const MAP_SCALE_MAX: f64 = 2.0;

/// One step of the Maps row: auto, or a fixed scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MapScale {
    Auto,
    Fixed(f64),
}

/// The Maps row's steps, in order.
pub const MAP_SCALE_CHOICES: [MapScale; 7] = [
    MapScale::Auto,
    MapScale::Fixed(0.75),
    MapScale::Fixed(1.0),
    MapScale::Fixed(1.25),
    MapScale::Fixed(1.5),
    MapScale::Fixed(1.75),
    MapScale::Fixed(2.0),
];

/// `mapUiScale`: the held map's interface scale at a viewport `height` (CSS px). Auto is the height over 1080 to the
/// nearest twentieth, 1 to 2; a fixed scale is its own, clamped.
pub fn map_ui_scale(height: f64, pref: MapScale) -> f64 {
    if let MapScale::Fixed(n) = pref {
        if n.is_finite() && n > 0.0 {
            return n.clamp(MAP_SCALE_MIN, MAP_SCALE_MAX);
        }
    }
    if !height.is_finite() || height <= MAP_SCALE_BASE_H {
        return 1.0;
    }
    MAP_SCALE_MAX.min((height / MAP_SCALE_BASE_H * 20.0).round() / 20.0)
}

/// `mapScaleLabel`: the Maps row's word for a choice.
pub fn map_scale_label(pref: MapScale, height: f64) -> String {
    match pref {
        MapScale::Auto => format!("Auto ({:.2}×)", map_ui_scale(height, MapScale::Auto)),
        MapScale::Fixed(_) => format!("{:.2}×", map_ui_scale(height, pref)),
    }
}

/// `nextMapScale`: the next choice by `dir`, held at the ends.
pub fn next_map_scale(pref: MapScale, dir: i32) -> MapScale {
    let i = MAP_SCALE_CHOICES.iter().position(|c| *c == pref).unwrap_or(0) as i64;
    MAP_SCALE_CHOICES[(i + dir.signum() as i64).clamp(0, MAP_SCALE_CHOICES.len() as i64 - 1) as usize]
}

/// The player's map switches (src/ui/map/mapSkin.js reads them off the prefs and the page's query).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapPrefs {
    /// The Enhanced skin is on.
    pub enhanced: bool,
    /// The Features row `enhanced-map` (prefs `heldMap`).
    pub held_map: bool,
    /// `dungeonMap3d`, on by default; `?dungeonmap=flat` turns it off.
    pub dungeon_map_3d: bool,
    /// `tamrielMap`, on by default; `?tamriel=off` turns it off.
    pub tamriel_map: bool,
}

impl MapPrefs {
    /// `heldMapChosen`: the held sheet is what the map doors open (the classic windows otherwise).
    pub fn held_map_chosen(self) -> bool {
        self.enhanced && self.held_map
    }

    /// `pastBayOnMap`: the map the player opens shows the land past the Bay.
    pub fn past_bay_on_map(self) -> bool {
        self.held_map_chosen() && self.tamriel_map
    }
}

/// src/systems/map/mapTabs.js MAP_SHEETS: every sheet the one map can ink, in strip order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sheet {
    Automap,
    Town,
    World,
}

/// src/systems/map/mapTabs.js MAP_CONTEXTS: where the map is opened from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapContext {
    Dungeon,
    Building,
    Town,
    Wilderness,
}

/// `mapContextOf`: a building inside a dungeon is the dungeon's; a building in a town is not the town's.
pub fn map_context_of(inside_dungeon: bool, inside_building: bool, in_location: bool) -> MapContext {
    if inside_dungeon {
        MapContext::Dungeon
    } else if inside_building {
        MapContext::Building
    } else if in_location {
        MapContext::Town
    } else {
        MapContext::Wilderness
    }
}

/// `sheetsFor`: what a context offers, in strip order.
pub fn sheets_for(c: MapContext) -> &'static [Sheet] {
    match c {
        MapContext::Dungeon | MapContext::Building => &[Sheet::Automap],
        MapContext::Town => &[Sheet::Town, Sheet::World],
        MapContext::Wilderness => &[Sheet::World],
    }
}

/// `openOn`: the wanted sheet where the place offers it, else the first it offers.
pub fn open_on(c: MapContext, wanted: Option<Sheet>) -> Sheet {
    wanted.filter(|w| sheets_for(c).contains(w)).unwrap_or(sheets_for(c)[0])
}

/// `sheetTitle`: the world sheet is Tamriel's where it shows the continent, the Bay's where it stops at its edge.
pub fn sheet_title(sheet: Sheet, c: MapContext, continent: bool) -> &'static str {
    match sheet {
        Sheet::Automap if c == MapContext::Building => "Interior",
        Sheet::Automap => "Dungeon",
        Sheet::Town => "Town",
        Sheet::World if continent => "Tamriel",
        Sheet::World => "The Bay",
    }
}

/// src/ui/map/mapStrip.js STRIP, paper pixels at `REF_PAPER` wide.
pub const REF_PAPER: f64 = 520.0;
pub const STRIP_SCALE_MIN: f64 = 0.72;
pub const STRIP_SCALE_MAX: f64 = 1.45;
pub const STRIP_FONT: f64 = 19.0;
pub const STRIP_PAD_X: f64 = 12.0;
pub const STRIP_PAD_Y: f64 = 8.0;
pub const STRIP_GAP: f64 = 20.0;
pub const STRIP_GRAB: f64 = 6.0;
pub const STRIP_RULE: f64 = 1.4;

/// `stripScale`: the strip's share of its reference size, bounded both ways.
pub fn strip_scale(paper_w: f64) -> f64 {
    let w = if paper_w > 0.0 { paper_w } else { REF_PAPER };
    (w / REF_PAPER).clamp(STRIP_SCALE_MIN, STRIP_SCALE_MAX)
}

/// A box in paper pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaperBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tab {
    pub sheet: Sheet,
    pub title: &'static str,
    pub at: PaperBox,
    pub live: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StripLayout {
    pub scale: f64,
    pub font_px: f64,
    /// The strip's height from the paper's top.
    pub h: f64,
    pub tabs: Vec<Tab>,
}

/// A face's width of `text` at `font_px`.
pub type Measure<'a> = &'a dyn Fn(&str, f64) -> f64;

/// `stripLayout`: where the tabs sit. `measure(text, font_px)` is the face's width; `None` is the JS's fallback of
/// 0.52 of the size per character.
pub fn strip_layout(slot: &SheetSlot, paper_w: f64, measure: Option<Measure>, continent: bool) -> StripLayout {
    let scale = strip_scale(paper_w);
    let font_px = STRIP_FONT * scale;
    let (pad_x, pad_y, gap) = (STRIP_PAD_X * scale, STRIP_PAD_Y * scale, STRIP_GAP * scale);
    let h = font_px * 1.25;
    let mut x = pad_x;
    let mut tabs = Vec::new();
    for &sheet in slot.ids() {
        let title = sheet_title(sheet, slot.context, continent);
        let w = measure.map_or(title.chars().count() as f64 * font_px * 0.52, |m| m(title, font_px));
        tabs.push(Tab { sheet, title, at: PaperBox { x, y: pad_y, w, h }, live: Some(sheet) == slot.live });
        x += w + gap;
    }
    StripLayout { scale, font_px, h: pad_y + h, tabs }
}

/// `grabHit`: boxes grown by `g`; where grown boxes overlap the point goes to the nearest.
pub fn grab_hit(boxes: &[PaperBox], px: f64, py: f64, g: f64) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (i, b) in boxes.iter().enumerate() {
        if px < b.x - g || px > b.x + b.w + g || py < b.y - g || py > b.y + b.h + g {
            continue;
        }
        let dx = (b.x - px).max(0.0).max(px - (b.x + b.w));
        let dy = (b.y - py).max(0.0).max(py - (b.y + b.h));
        let d = dx * dx + dy * dy;
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((i, d));
        }
    }
    best.map(|(i, _)| i)
}

/// `stripHit`: the tab under a paper point.
pub fn strip_hit(layout: &StripLayout, px: f64, py: f64) -> Option<Sheet> {
    let boxes: Vec<PaperBox> = layout.tabs.iter().map(|t| t.at).collect();
    grab_hit(&boxes, px, py, STRIP_GRAB * layout.scale).map(|i| layout.tabs[i].sheet)
}

/// `paintStrip`: the tabs as text quads at paper-to-window `m` (paper pixel `p` at `m.ox + p * m.s`), lettered at the
/// strip's font size, the live one with its rule under it.
pub fn draw_strip(out: &mut Quads, font: &Font, layout: &StripLayout, m: Metrics) {
    let scale = font_scale(font, layout.font_px);
    for t in &layout.tabs {
        let l =
            Label { color: if t.live { pen::NAME } else { pen::SOFT }, shadow_offset: 0.0, scale, ..Label::default() };
        shadow_text(out, font, t.title, m, t.at.x, t.at.y, l);
        if t.live {
            dfo_ui::native::draw_rect(out, m, t.at.x, t.at.y + t.at.h, t.at.w, STRIP_RULE * layout.scale, pen::LINE);
        }
    }
}

/// The classic font's scale for a hand-face size in pixels.
pub fn font_scale(font: &Font, font_px: f64) -> f64 {
    font_px / f64::from(font.fnt.fixed_height.max(1)) * 0.8
}

/// A [`strip_layout`] measure in the classic font at the strip's size.
pub fn font_measure(font: &Font) -> impl Fn(&str, f64) -> f64 + '_ {
    move |t, px| dfo_ui::text::measure_text(&font.fnt, t) * font_scale(font, px)
}

/// `createSheetSlot`: which sheet is live and what each remembers, while a window is open. `V` is a sheet's view.
#[derive(Debug, Clone)]
pub struct SheetSlot<V = ()> {
    pub context: MapContext,
    ids: Vec<Sheet>,
    live: Option<Sheet>,
    views: HashMap<Sheet, V>,
}

impl<V: Clone> SheetSlot<V> {
    /// The context's offer narrowed to the sheets this window can ink (`has`; `None` is all of them).
    pub fn new(context: MapContext, wanted: Option<Sheet>, has: Option<&[Sheet]>) -> SheetSlot<V> {
        let ids: Vec<Sheet> =
            sheets_for(context).iter().copied().filter(|s| has.is_none_or(|h| h.contains(s))).collect();
        let open = open_on(context, wanted);
        let live = if ids.contains(&open) { Some(open) } else { ids.first().copied() };
        SheetSlot { context, ids, live, views: HashMap::new() }
    }

    pub fn ids(&self) -> &[Sheet] {
        &self.ids
    }

    pub fn live(&self) -> Option<Sheet> {
        self.live
    }

    /// More than one sheet is reachable: the toggle key does something.
    pub fn toggles(&self) -> bool {
        self.ids.len() > 1
    }

    /// Nothing here can be inked; the host asks before it opens the map.
    pub fn empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// Put a sheet up, keeping the outgoing sheet's view; refused where the place does not offer it.
    pub fn select(&mut self, sheet: Sheet, current: Option<V>) -> bool {
        if !self.ids.contains(&sheet) || Some(sheet) == self.live {
            return false;
        }
        if let (Some(v), Some(live)) = (current, self.live) {
            self.views.insert(live, v);
        }
        self.live = Some(sheet);
        true
    }

    /// The next sheet, wrapping: the toggle key.
    pub fn cycle(&mut self, step: i32, current: Option<V>) -> bool {
        if self.ids.len() < 2 {
            return false;
        }
        let n = self.ids.len() as i32;
        let i = self.live.and_then(|l| self.ids.iter().position(|s| *s == l)).map_or(-1, |i| i as i32);
        let next = self.ids[((i + step) % n + n) as usize % n as usize];
        self.select(next, current)
    }

    pub fn view_of(&self, sheet: Sheet) -> Option<&V> {
        self.views.get(&sheet)
    }

    pub fn remember(&mut self, sheet: Sheet, view: V) {
        self.views.insert(sheet, view);
    }

    pub fn forget(&mut self, sheet: Sheet) {
        self.views.remove(&sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_auto_rounds_to_twentieths_and_fixed_clamps() {
        assert_eq!(map_ui_scale(900.0, MapScale::Auto), 1.0);
        assert_eq!(map_ui_scale(1440.0, MapScale::Auto), 1.35);
        assert_eq!(map_ui_scale(4320.0, MapScale::Auto), 2.0);
        assert_eq!(map_ui_scale(900.0, MapScale::Fixed(3.0)), 2.0);
        assert_eq!(map_scale_label(MapScale::Auto, 1440.0), "Auto (1.35×)");
        assert_eq!(next_map_scale(MapScale::Fixed(2.0), 1), MapScale::Fixed(2.0));
        assert_eq!(next_map_scale(MapScale::Auto, -1), MapScale::Auto);
        assert_eq!(next_map_scale(MapScale::Auto, 1), MapScale::Fixed(0.75));
    }

    #[test]
    fn the_slot_offers_only_what_it_can_ink() {
        let mut s: SheetSlot<u32> = SheetSlot::new(MapContext::Town, Some(Sheet::World), None);
        assert_eq!(s.live(), Some(Sheet::World));
        assert!(s.cycle(1, Some(7)));
        assert_eq!(s.live(), Some(Sheet::Town));
        assert_eq!(s.view_of(Sheet::World), Some(&7));
        let only: SheetSlot = SheetSlot::new(MapContext::Town, None, Some(&[Sheet::World]));
        assert_eq!(only.ids(), &[Sheet::World]);
        assert!(!only.toggles());
        assert!(SheetSlot::<()>::new(MapContext::Dungeon, None, Some(&[Sheet::World])).empty());
    }

    #[test]
    fn grab_goes_to_the_nearest_box() {
        let b = [PaperBox { x: 0.0, y: 0.0, w: 10.0, h: 10.0 }, PaperBox { x: 0.0, y: 12.0, w: 10.0, h: 10.0 }];
        assert_eq!(grab_hit(&b, 5.0, 11.5, 6.0), Some(1));
        assert_eq!(grab_hit(&b, 5.0, 10.5, 6.0), Some(0));
        assert_eq!(grab_hit(&b, 50.0, 10.5, 6.0), None);
    }
}
