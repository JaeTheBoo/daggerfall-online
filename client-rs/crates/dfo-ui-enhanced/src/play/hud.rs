//! The gameplay HUD (`src/ui/enhanced/enhancedHud.js`, its sheet in `src/ui/enhanced/enhancedStyle.js` `.hud-*`, Plus's dressed vitals
//! in `src/ui/enhanced/enhancedPlusStyle.js` `VITALS_CSS`, the status widget's numbers in `src/ui/hud/hudStatus.js`): the compass strip
//! and its marks, the foe's bar with its loss readout and poise track, the three vitals with their lost chunk and the
//! low-health frame, the breath and grip bars, the Renown row and its two advance tiles, the status widget's tiles, the
//! quickslot diamond and its caption (the temperature plate, the mode word, the spell chip, the readied spell), and
//! the reticle.
//!
//! Departures, each named:
//! - The HUD scale (`--hud-scale`) scales the geometry; the words keep their face (the FNT faces have whole scales).
//! - The falling chunk's animation is the app's: the state gives each bar's ghost (`step_ghost`), not the pieces.
//! - The foe's blade face is drawn as its bar's shape in flat fills: its two pictures are not ARENA2 data.
//! - Glyph pictures (status tiles, the temperature glyph, a cell's item art) are the app's: the state names them and
//!   the sheet leaves their box; a cell with no picture shows its initials, as the JS's fallback does.
//! - The ghost-cell grayscale filter is drawn as the initials in the dim ink.

use std::ops::Range;

use crate::kit::Rect;
use crate::sheet::{Align, Face, Sheet, View};
use crate::skin::Skin;
use crate::tones::{alpha, c, Rgba};

use super::paint::{border, fit, frame, gold, ink, ink_rgba, plate, shift, upper, width};
use dfo_js::round as js_round;

pub const HUD_SCALE_MIN: f64 = 0.5;
pub const HUD_SCALE_MAX: f64 = 2.0;
/// The strip's eight points, in the order a turning player meets them.
pub const COMPASS_POINTS: [(&str, f64); 8] =
    [("N", 0.0), ("NE", 0.125), ("E", 0.25), ("SE", 0.375), ("S", 0.5), ("SW", 0.625), ("W", 0.75), ("NW", 0.875)];
/// How much of the circle the strip shows at once.
pub const COMPASS_SPAN: f64 = 0.25;
/// At or below this percentage the health bar's frame warns.
pub const LOW_HEALTH_PCT: f64 = 25.0;
/// The smallest loss in one frame (percent of the bar) that breaks a piece off: the player's bars, a foe's.
pub const CHUNK_MIN_LOSS: f64 = 1.5;
pub const FOE_CHUNK_MIN_LOSS: f64 = 0.5;
/// The lost chunk's hold (s), its drain (percent a second) and the longest it stands however the losses keep coming.
pub const GHOST_HOLD: f64 = 0.55;
pub const GHOST_RATE: f64 = 70.0;
pub const GHOST_HOLD_MAX: f64 = 1.2;
/// Below this the durability gauge takes the health bar's red.
pub const QUICK_WORN_PCT: f64 = 40.0;
/// How long the vitals stand full and untouched before they rest (s).
pub const VITALS_REST_S: f64 = 4.0;
/// A spell tile's hover, where it can be ended.
pub const END_SPELL_HINT: &str = "Right-click to end this spell";
/// The "+N" tile's card line (`statusTip`).
pub const MORE_TIP: &str =
    "Not every effect fits on the screen. Make room or open your character sheet to see them all.";

/// The card's kind word over its title (`TIP_KIND_WORDS`).
pub fn tip_kind_word(kind: TileKind) -> &'static str {
    match kind {
        TileKind::Buff => "Buff",
        TileKind::Debuff => "Debuff",
        TileKind::Set => "Set power",
        TileKind::Warn | TileKind::Danger => "Need",
        TileKind::More => "More effects",
        TileKind::Plain => "",
    }
}

/// A tile's side, its picture's box, the gap between rows and between columns (`STAT_METRICS`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatMetrics {
    pub tile: f64,
    pub pic: f64,
    pub gap: f64,
    pub col_gap: f64,
}
pub const STAT_FULL: StatMetrics = StatMetrics { tile: 36.0, pic: 32.0, gap: 8.0, col_gap: 14.0 };
pub const STAT_SHORT: StatMetrics = StatMetrics { tile: 28.0, pic: 24.0, gap: 6.0, col_gap: 10.0 };
pub const STAT_AIR: f64 = 8.0;
pub const STAT_LIFT: f64 = 8.0;
pub const STAT_TIGHT_ROWS: usize = 3;
pub const STAT_WIDE_COLUMNS: usize = 2;
pub const STAT_MIDDLE_CLEAR: f64 = 24.0;
pub const STAT_NAME_MAX: f64 = 120.0;
pub const STAT_NAME_GAP: f64 = 8.0;

/// The HUD scale setting, clamped (a typo never hides the game).
pub fn hud_scale(pref: f64) -> f64 {
    if !pref.is_finite() || pref <= 0.0 {
        1.0
    } else {
        pref.clamp(HUD_SCALE_MIN, HUD_SCALE_MAX)
    }
}

/// Where a heading sits on the strip, 0..1 across it, or None off the visible span (the shortest way round).
pub fn compass_place(point01: f64, heading01: f64, span: f64) -> Option<f64> {
    let mut d = point01 - heading01;
    d -= js_round(d);
    let half = span / 2.0;
    if d < -half || d > half {
        return None;
    }
    Some((d + half) / span)
}

/// How far the blade's fill is clipped in from each tip, as a percentage of its width, for a health percentage.
pub fn blade_inset(pct: f64) -> f64 {
    (100.0 - pct.clamp(0.0, 100.0)) / 2.0
}

/// The lost chunk behind a bar: where it stands (`at`), the bar now, its hold left, how long it has stood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ghost {
    pub at: f64,
    pub pct: f64,
    pub hold: f64,
    pub stood: f64,
}

/// One frame of the lost chunk. A gain (or the first frame) snaps it to the bar; a fresh loss restarts the hold,
/// but it stands no longer than `GHOST_HOLD_MAX` in all before it drains.
pub fn step_ghost(g: Option<Ghost>, pct: f64, dt: f64) -> Ghost {
    let p = pct.clamp(0.0, 100.0);
    let g = match g {
        Some(g) if p < g.at => g,
        _ => return Ghost { at: p, pct: p, hold: GHOST_HOLD, stood: 0.0 },
    };
    let stood = g.stood + dt;
    if stood < GHOST_HOLD_MAX {
        if p < g.pct {
            return Ghost { at: g.at, pct: p, hold: GHOST_HOLD, stood };
        }
        if g.hold > 0.0 {
            return Ghost { at: g.at, pct: p, hold: g.hold - dt, stood };
        }
    }
    Ghost { at: p.max(g.at - GHOST_RATE * dt), pct: p, hold: 0.0, stood }
}

/// Which of a bar's two chunk pieces the n-th loss uses, and which of the two animations (`false` fa, `true` fb).
pub fn chunk_frame(n: u32) -> (u32, bool) {
    (n % 2, (n / 2) % 2 == 1)
}

/// A vital's number as the bar says it: rounded, never 0% while anything is left, never past 100.
pub fn vital_shown(now: f64, max: f64) -> u32 {
    let pct = now / if max > 0.0 { max } else { 1.0 } * 100.0;
    if now > 0.0 {
        js_round(pct).clamp(1.0, 100.0) as u32
    } else {
        0
    }
}

/// Whether the vitals are all full: short of no whole point (a magicka of none counts full).
pub fn vitals_full(vitals: &[Vital; 3], has_magicka: bool) -> bool {
    vitals.iter().enumerate().all(|(i, b)| (i == 0 && !has_magicka) || b.now > b.max - 1.0)
}

/// One frame of the calm clock: how long the vitals have been calm, and whether they rest now.
pub fn calm_step(calm_for: f64, calm: bool, dt: f64) -> (f64, bool) {
    let t = if calm { calm_for + dt.max(0.0) } else { 0.0 };
    (t, calm && t >= VITALS_REST_S)
}

/// Where the status widget stands: beside the diamond or above the caption, its rows and columns, whether its names
/// go, and whether there is no room at all (`statPlace`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatPlace {
    pub side: bool,
    pub rows: usize,
    pub columns: usize,
    pub tight: bool,
    pub none: bool,
}

fn stat_rows(room: f64, m: StatMetrics) -> usize {
    (((room + m.gap) / (m.tile + m.gap)).floor() as i64).max(1) as usize
}

fn stat_columns(width: f64, m: StatMetrics) -> usize {
    (((width + m.col_gap) / (m.tile + m.col_gap)).floor() as i64).max(1) as usize
}

/// `statPlace`: `room` the band above the caption, `side_room` beside the diamond, `count` tiles, the widths to the
/// screen's middle (infinite where unmeasured).
pub fn stat_place(room: f64, side_room: f64, count: usize, m: StatMetrics, above_w: f64, side_w: f64) -> StatPlace {
    let n = count.max(1);
    let above = if room >= m.tile { stat_rows(room, m) } else { 0 };
    let beside = if side_room >= m.tile { stat_rows(side_room, m) } else { 0 };
    if above == 0 && beside == 0 {
        return StatPlace { side: false, rows: 1, columns: 1, tight: true, none: true };
    }
    let side = beside > above && above < n.min(2);
    let rows = if side { beside } else { above };
    let w = if side { side_w } else { above_w };
    let cols = n.div_ceil(rows);
    let columns = if w.is_finite() { stat_columns(w, m) } else { cols };
    let named = cols as f64 * (m.tile + STAT_NAME_GAP + STAT_NAME_MAX) + (cols as f64 - 1.0) * m.col_gap;
    let tight = side || rows < STAT_TIGHT_ROWS || cols > STAT_WIDE_COLUMNS || (w.is_finite() && named > w);
    StatPlace { side, rows, columns, tight, none: false }
}

/// The tiles that fit `rows` x `columns`: all, or all but the last few folded into one "+N" tile.
pub fn stat_overflow(tiles: &[StatusTile], rows: usize, columns: usize) -> Vec<StatusTile> {
    let room = rows.max(1) * columns.max(1);
    if tiles.len() <= room {
        return tiles.to_vec();
    }
    let mut shown: Vec<StatusTile> = tiles[..room - 1].to_vec();
    let more = tiles.len() - shown.len();
    shown.push(StatusTile {
        key: "more".into(),
        kind: TileKind::More,
        name: format!("{more} more"),
        foot: Some(format!("+{more}")),
        ..StatusTile::default()
    });
    shown
}

/// One vital: now and its ceiling, and where its lost chunk stands (percent, the app's `step_ghost`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vital {
    pub now: f64,
    pub max: f64,
    pub ghost: Option<f64>,
}

impl Vital {
    pub fn pct(&self) -> f64 {
        self.now / if self.max > 0.0 { self.max } else { 1.0 } * 100.0
    }
}

/// The foe's poise track's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoiseState {
    Windup,
    Iron,
    Staggered,
    Open,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Poise {
    pub state: PoiseState,
    pub fill: f64,
    pub word: String,
}

/// The struck foe's bar.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Foe {
    pub name: String,
    pub traits: Vec<String>,
    pub health: f64,
    pub max_health: f64,
    pub ward: f64,
    /// 0..1, the bar fading out.
    pub fade: f64,
    pub ghost: Option<f64>,
    /// `foeBarStyle` 'blade'.
    pub blade: bool,
    pub poise: Option<Poise>,
}

/// A status tile's frame (`.hst-cell` kinds).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TileKind {
    #[default]
    Plain,
    Buff,
    Debuff,
    Warn,
    Danger,
    Set,
    More,
}

/// One tile of the status widget (`statusTiles`): its kind, its name, its foot (a count, a time).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatusTile {
    pub key: String,
    pub kind: TileKind,
    pub name: String,
    pub foot: Option<String>,
    pub blink: bool,
    pub item: bool,
    pub recovering: bool,
    pub cost: bool,
    /// A set power's colour (its frame), when it has one.
    pub set_colour: Option<Rgba>,
    /// The bundle a right-click ends, while it is the player's to end.
    pub endable: Option<u32>,
    /// The hover card's lines (`statusTip`, the app's words for this tile's entity).
    pub tip: Vec<String>,
}

/// The temperature plate.
#[derive(Debug, Clone, PartialEq)]
pub struct Temp {
    pub text: String,
    pub label: String,
    /// "ok" | "warn" | "danger".
    pub level: String,
    /// "cold" | "hot" | "mild".
    pub side: String,
    /// 0..1 along the scale.
    pub at: f64,
}

/// One of the diamond's cells.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QuickCell {
    /// Empty: a socket.
    pub name: Option<String>,
    pub count: Option<u32>,
    /// Condition, 0..100, for a hand.
    pub wear: Option<f64>,
    pub ghost: bool,
    pub sheathed: bool,
    pub cycling: bool,
    /// The key or pad button that presses it; none, no tag.
    pub key: Option<String>,
}

/// The caption's spell chip.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpellChip {
    pub name: Option<String>,
    pub key: Option<String>,
    pub readied: bool,
    pub ghost: bool,
    pub cycling: bool,
}

/// My Renown row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Renown {
    pub level: u32,
    pub bar: bool,
    pub frac: f64,
    pub ghost: f64,
    pub text: String,
}

/// A mark on the compass strip: its bearing (0..1, the heading's units) and its colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompassMark {
    pub bearing: f64,
    pub color: Rgba,
    /// A Detect's wedge (pointing down) rather than a dot.
    pub wedge: bool,
}

/// The cells, in the JS's `{ c1, off, main, c2 }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickSlot {
    C1,
    Off,
    Main,
    C2,
    Spell,
}

/// Everything one frame of the HUD shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HudData {
    pub scale: f64,
    pub heading: f64,
    pub marks: Vec<CompassMark>,
    pub foe: Option<Foe>,
    /// Magicka, health, fatigue.
    pub vitals: [Vital; 3],
    /// The bars rest (UI-CALM: full, no foe, a while).
    pub rest: bool,
    /// The game's clock (s), for the stepped blinks.
    pub clock: f64,
    /// `currentBreath` held: its share and whether it is short.
    pub breath: Option<(f64, bool)>,
    /// The grip (or the ridden horse's breath): share, low, word ("Grip" | "Horse").
    pub grip: Option<(f64, bool, String)>,
    pub renown: Option<Renown>,
    /// Skills ready and Firmament stars (the two tiles beside the Renown row).
    pub advance: (u32, u32),
    pub temp: Option<Temp>,
    pub corner_word: Option<String>,
    pub centre_word: Option<String>,
    pub cross: bool,
    pub readied: Option<String>,
    pub spell: Option<SpellChip>,
    /// The diamond's four (c1, off, main, c2); None, switched off (or the hotbar up).
    pub quick: Option<[QuickCell; 4]>,
    pub status: Vec<StatusTile>,
    /// The mouse is freed: tiles take the pointer, a right-click ends a spell.
    pub ending: bool,
    /// A finger: the cells take a tap.
    pub touch: bool,
    /// The diamond hotbar stands where the diamond stood (`.hud-gemdock`): its place is kept, empty.
    pub gem_dock: bool,
}

impl HudData {
    pub fn low_health(&self) -> bool {
        let h = self.vitals[1];
        h.now > 0.0 && h.pct() <= LOW_HEALTH_PCT
    }
}

/// What a press on the HUD asks. The cells take one only on a touch screen; a hold over a cell or the spell chip is
/// the app's (`QUICK_HOLD_MS`) and turns into `Cycle`.
#[derive(Debug, Clone, PartialEq)]
pub enum HudRequest {
    /// A tap on a consumable (1, 2), the spell chip, the off hand (a swap where it offers one) or the main hand.
    Quick(QuickSlot),
    /// A held cell: the next thing in it.
    Cycle(QuickSlot),
    /// Right-click on a spell tile with the mouse freed.
    EndSpell(u32),
    /// The Firmament's stars tile.
    Firmament,
}

/// The five tones a vital's Plus fill is banded in, and its ground (`VITALS_CSS`), and the plain flat fill.
struct Tones {
    hi: &'static str,
    lite: &'static str,
    body: &'static str,
    lo: &'static str,
    deep: &'static str,
    ground: &'static str,
    flat: &'static str,
}

const HEALTH: Tones = Tones {
    hi: "#f2a597",
    lite: "#d8685a",
    body: "#b53a2e",
    lo: "#8a2820",
    deep: "#5c1812",
    ground: "#1e0d0b",
    flat: "#d98074",
};
const MAGICKA: Tones = Tones {
    hi: "#b7c8ff",
    lite: "#6f8fe6",
    body: "#3f5fc4",
    lo: "#2c4394",
    deep: "#1b2a62",
    ground: "#0c1122",
    flat: "#6f8fd9",
};
const FATIGUE: Tones = Tones {
    hi: "#b9f0c4",
    lite: "#5fc27c",
    body: "#2f9152",
    lo: "#216b3b",
    deep: "#134526",
    ground: "#0a1a10",
    flat: "#74d9a0",
};
const VITAL_NAMES: [&str; 3] = ["Magicka", "Health", "Fatigue"];

const TRACK_EDGE: &str = "rgba(125,116,96,0.55)";
const TRACK_GROUND: &str = "rgba(10,12,17,0.75)";
const BONE_WORD: &str = "#d8cfae";

/// Is the dress Plus.
fn plus(v: &View) -> bool {
    v.dress.skin == Skin::EnhancedPlus
}

/// The phone's column (`max-width: 640px`).
fn phone(v: &View) -> bool {
    v.w <= 640.0
}

/// The HUD.
pub fn sheet(v: &View, d: &HudData) -> Sheet<HudRequest> {
    sheet_pieces(v, d).0
}

/// The movable pieces the sheet drew (src/ui/hud/hudLayout.js `HUD_PIECES` ids), each the run of its items. A bar's run lies
/// inside the three bars' (`vitals`), as its element lies inside theirs.
pub type Marks = Vec<(&'static str, Range<usize>)>;

/// Records the items `s` gained since `from` as piece `id` (nothing drawn, no piece).
fn mark(m: &mut Marks, id: &'static str, s: &Sheet<HudRequest>, from: usize) {
    if s.items.len() > from {
        m.push((id, from..s.items.len()));
    }
}

/// The HUD and its movable pieces.
pub fn sheet_pieces(v: &View, d: &HudData) -> (Sheet<HudRequest>, Marks) {
    let mut s = Sheet::new();
    let mut m = Marks::new();
    let k = hud_scale(if d.scale == 0.0 { 1.0 } else { d.scale });
    let top_bottom = top(v, &mut s, &mut m, d, k);
    let (bars_top, _) = bottom(v, &mut s, &mut m, d, k);
    quick_block(v, &mut s, &mut m, d, k, top_bottom, bars_top);
    reticle(v, &mut s, d);
    (s, m)
}

/// The compass strip and the foe under it; answers the top block's foot.
fn top(v: &View, s: &mut Sheet<HudRequest>, m: &mut Marks, d: &HudData, k: f64) -> f64 {
    let narrow = v.w <= 640.0;
    let y0 = if narrow { 10.0 } else { 18.0 };
    let cw = (520.0f64).min(v.w * 0.6) * k;
    let strip = Rect::new(((v.w - cw) / 2.0).floor(), y0, cw, 26.0 * k);
    s.fill(Rect::new(strip.x, strip.bottom() - 2.0 * k, strip.w, 2.0 * k), c(TRACK_EDGE));
    for (label, at) in COMPASS_POINTS {
        let Some(x) = compass_place(at, d.heading, COMPASS_SPAN) else { continue };
        let cardinal = label.len() == 1;
        let (face, color) = if cardinal { (Face::Body, BONE_WORD) } else { (Face::Small, "#a89f88") };
        s.text(strip.x + x * strip.w, strip.y + 2.0 * k, label, face, ink(v, color), Align::Centre);
    }
    for m in &d.marks {
        let Some(x) = compass_place(m.bearing, d.heading, COMPASS_SPAN) else { continue };
        let x = (strip.x + x * strip.w).round();
        if m.wedge {
            // a 6x4 wedge on the strip's foot, as three shrinking rows
            for (i, w) in [6.0, 4.0, 2.0].iter().enumerate() {
                s.fill(Rect::new(x - w / 2.0, strip.bottom() - 4.0 + i as f64 + 1.0, *w, 1.0), m.color);
            }
        } else {
            s.fill(Rect::new(x - 3.0, strip.bottom() - 8.0, 6.0, 6.0), m.color);
        }
    }
    s.fill(Rect::new(strip.x + strip.w / 2.0 - k, strip.bottom() - 6.0 * k, 2.0 * k, 8.0 * k), c("#c08a3e"));
    mark(m, "compass", s, 0);
    let mut y = strip.bottom() + 10.0 * k;
    if let Some(f) = &d.foe {
        let from = s.items.len();
        y = foe(v, s, f, y, k, d.clock);
        mark(m, "foe", s, from);
    }
    y
}

fn foe(v: &View, s: &mut Sheet<HudRequest>, f: &Foe, y: f64, k: f64, clock: f64) -> f64 {
    let _ = clock;
    let fade = if f.fade > 0.0 && f.fade < 1.0 { f.fade } else { 1.0 };
    let name_ink = ink_rgba(v, alpha(c(BONE_WORD), fade));
    let mut y = y;
    s.text(v.w / 2.0, y, upper(&f.name), Face::Small, name_ink, Align::Centre);
    y += v.measure.line_h(Face::Small) + 4.0 * k;
    if !f.traits.is_empty() {
        s.text(
            v.w / 2.0,
            y - 3.0 * k,
            upper(&f.traits.join(" \u{b7} ")),
            Face::Small,
            ink(v, "#a9c8ff"),
            Align::Centre,
        );
        y += v.measure.line_h(Face::Small) + 1.0 * k;
    }
    let pct = f.health / if f.max_health > 0.0 { f.max_health } else { 1.0 } * 100.0;
    if f.blade {
        let bw = (360.0f64).min(v.w * 0.54) * k;
        let bh = (bw * 130.0 / 981.0).round();
        let r = Rect::new(((v.w - bw) / 2.0).floor(), y, bw, bh);
        // the drained blade, the red one clipped in from both tips toward the hub
        let mid = r.inset(bh * 0.3);
        s.fill(mid, alpha(c("#1a1210"), 0.72 * fade));
        s.fill(Rect::new(r.x + r.w / 2.0 - bh / 2.0, r.y, bh, bh), alpha(c("#2a1c18"), 0.72 * fade));
        let inset = blade_inset(pct) / 100.0 * mid.w;
        s.fill(Rect::new(mid.x + inset, mid.y, (mid.w - 2.0 * inset).max(0.0), mid.h), alpha(c("#b53a2e"), fade));
        y = r.bottom();
    } else {
        let tw = (280.0f64).min(v.w * 0.4) * k;
        let r = Rect::new(((v.w - tw) / 2.0).floor(), y, tw, 8.0 * k);
        s.fill(r, alpha(c(TRACK_GROUND), 0.75 * fade));
        let inner = r.inset(2.0 * k);
        if let Some(g) = f.ghost {
            let col = if plus(v) { alpha(c(HEALTH.hi), 0.6 * fade) } else { alpha(c("#f2a597"), 0.5 * fade) };
            s.fill(Rect::new(inner.x, inner.y, inner.w * g.clamp(0.0, 100.0) / 100.0, inner.h), col);
        }
        s.fill(
            Rect::new(inner.x, inner.y, (inner.w * pct.clamp(0.0, 100.0) / 100.0).round(), inner.h),
            alpha(c("#d98074"), fade),
        );
        let ward = (f.ward / if f.max_health > 0.0 { f.max_health } else { 1.0 }).clamp(0.0, 1.0);
        if ward > 0.0 {
            s.fill(Rect::new(inner.x, inner.y, (inner.w * ward).round(), inner.h), c("rgba(120,170,255,0.6)"));
        }
        frame(s, r, 2.0 * k, alpha(c(TRACK_EDGE), fade));
        y = r.bottom();
    }
    if let Some(p) = &f.poise {
        let tw = (280.0f64).min(v.w * 0.4) * k;
        let r = Rect::new(((v.w - tw) / 2.0).floor(), y + 4.0 * k, tw, 8.0 * k);
        s.fill(r, c("rgba(10,12,17,0.6)"));
        let edge = if p.state == PoiseState::Open { "rgba(241,192,79,0.9)" } else { "rgba(125,116,96,0.45)" };
        frame(s, r, 1.0, c(edge));
        let inner = r.inset(1.0);
        let fw = (inner.w * p.fill.clamp(0.0, 1.0)).round();
        match p.state {
            PoiseState::Windup => s.fill(Rect::new(inner.x, inner.y, fw, inner.h), c("#e0a43a")),
            PoiseState::Iron => {
                // the hatch: 4px of red, 2px of dark, never colour alone
                let mut x = inner.x;
                while x < inner.x + fw {
                    s.fill(Rect::new(x, inner.y, 4.0f64.min(inner.x + fw - x), inner.h), c("#d8342c"));
                    s.fill(
                        Rect::new(x + 4.0, inner.y, 2.0f64.min((inner.x + fw - x - 4.0).max(0.0)), inner.h),
                        c("#7a1410"),
                    );
                    x += 6.0;
                }
            }
            PoiseState::Staggered => s.fill(Rect::new(inner.x, inner.y, fw, inner.h), c("#fff")),
            PoiseState::Open => {}
        }
        let word = match p.state {
            PoiseState::Iron => "#ff6a5a",
            PoiseState::Staggered => "#fff",
            PoiseState::Open => "#f1c04f",
            PoiseState::Windup => BONE_WORD,
        };
        s.text(v.w / 2.0, r.bottom() + 3.0 * k, upper(&p.word), Face::Small, ink(v, word), Align::Centre);
        y = r.bottom() + 3.0 * k + v.measure.line_h(Face::Small);
    }
    y
}

/// The bottom column: the hotbar's place, the breath, the grip, the vitals and the Renown row. Answers the vitals'
/// top edge (the quickslot block stands on it).
fn bottom(v: &View, s: &mut Sheet<HudRequest>, m: &mut Marks, d: &HudData, k: f64) -> (f64, f64) {
    let narrow = v.w <= 640.0;
    let foot = if narrow { 12.0 } else { 22.0 };
    let gap = if narrow { 8.0 } else { 10.0 } * k;
    let tw = if narrow { v.w * 0.26 } else { (190.0f64).min(v.w * 0.23) } * k;
    let bar_gap = if narrow {
        10.0
    } else if plus(v) {
        16.0
    } else {
        14.0
    } * k;
    let row_w = 3.0 * tw + 2.0 * bar_gap;
    let mut y = v.h - foot;
    // the Renown row; offline it stands, unseen, for its two advance tiles alone
    let adv = d.advance.0 > 0 || d.advance.1 > 0;
    if d.renown.is_some() || adv {
        if narrow {
            // a phone lifts the row clear of the screen's foot (46px less the row's 30)
            y -= 16.0;
        }
        let rr = Rect::new(((v.w - row_w) / 2.0).floor(), y - 22.0 * k, row_w, 22.0 * k);
        if let Some(r) = &d.renown {
            let from = s.items.len();
            renown(v, s, r, rr, k);
            mark(m, "renown", s, from);
        }
        if adv {
            advance(v, s, m, d.advance, rr, k);
        }
        y = rr.y - gap;
    }
    let bars_top = y - 20.0 * k;
    if !d.rest {
        let x0 = ((v.w - row_w) / 2.0).floor();
        let all = s.items.len();
        for (i, (b, t)) in d.vitals.iter().zip([&MAGICKA, &HEALTH, &FATIGUE]).enumerate() {
            let r = Rect::new(x0 + i as f64 * (tw + bar_gap), bars_top, tw, 20.0 * k);
            let low = i == 1 && d.low_health() && (d.clock % 0.9) < 0.45;
            let from = s.items.len();
            vital(v, s, b, t, VITAL_NAMES[i], r, low, k);
            mark(m, ["magicka", "health", "fatigue"][i], s, from);
        }
        mark(m, "vitals", s, all);
    }
    let mut y = bars_top - gap;
    if let Some((share, low, word)) = &d.grip {
        y = small_bar(v, s, word, *share, if *low { "#8a1f1f" } else { "#c9b98a" }, y, k) - gap;
    }
    if let Some((share, short)) = d.breath {
        let from = s.items.len();
        y = small_bar(v, s, "Breath", share, if short { "#8a1f1f" } else { "#f7ef29" }, y, k) - gap;
        mark(m, "breath", s, from);
    }
    (bars_top, y)
}

/// A breath-like bar: its word and a thin track, centred, its foot at `foot`. Answers its top.
fn small_bar(v: &View, s: &mut Sheet<HudRequest>, word: &str, share: f64, fill: &str, foot: f64, k: f64) -> f64 {
    let tw = (140.0f64).min(v.w * 0.18) * k;
    let word = upper(word);
    let ww = width(v, Face::Small, &word);
    let total = ww + 8.0 * k + tw;
    let x = ((v.w - total) / 2.0).floor();
    let lh = v.measure.line_h(Face::Small).max(8.0 * k);
    let top = foot - lh;
    s.text(x, top, word, Face::Small, ink(v, "#9c937d"), Align::Left);
    let r = Rect::new(x + ww + 8.0 * k, top + (lh - 8.0 * k) / 2.0, tw, 8.0 * k);
    s.fill(r, c(TRACK_GROUND));
    let inner = r.inset(2.0 * k);
    s.fill(Rect::new(inner.x, inner.y, (inner.w * share.clamp(0.0, 1.0)).round(), inner.h), c(fill));
    frame(s, r, 2.0 * k, c(TRACK_EDGE));
    top
}

#[allow(clippy::too_many_arguments)]
fn vital(v: &View, s: &mut Sheet<HudRequest>, b: &Vital, t: &Tones, name: &str, r: Rect, low: bool, k: f64) {
    let pct = b.pct().clamp(0.0, 100.0);
    let inner = r.inset(2.0 * k);
    let fw = (inner.w * pct / 100.0).round();
    if plus(v) {
        // the stone bevel lit from the top left, its ground, the banded fill, the lit leading edge, the clasps
        s.fill(r.grow(1.0).shift(3.0, 3.0), c("rgba(0,0,0,0.45)"));
        s.fill(r.grow(1.0), c("#050608"));
        s.fill(inner, c(t.ground));
        s.fill(Rect::new(inner.x, inner.y, inner.w, 2.0 * k), c("rgba(0,0,0,0.6)"));
        if let Some(g) = b.ghost {
            s.fill(
                Rect::new(inner.x, inner.y, (inner.w * g.clamp(0.0, 100.0) / 100.0).round(), inner.h),
                alpha(c(t.body), 0.35),
            );
        }
        if fw > 0.0 {
            let bands =
                [(t.hi, 0.0, 2.0), (t.lite, 2.0, 6.0), (t.body, 6.0, 13.0), (t.lo, 13.0, 17.0), (t.deep, 17.0, 100.0)];
            for (col, a, z) in bands {
                let (a, z) = (a * k, (z * k).min(inner.h));
                if z > a {
                    s.fill(Rect::new(inner.x, inner.y + a, fw, z - a), c(col));
                }
            }
            s.fill(Rect::new(inner.x + fw - 2.0f64.min(fw), inner.y, 2.0f64.min(fw), inner.h), alpha(c(t.hi), 0.85));
        }
        let edges = if low {
            ["#e0584a", "#7a1d16", "#5a130f", "#b83a2e"]
        } else {
            ["#9a9079", "#3a352a", "#25221b", "#6e6755"]
        };
        border(s, r, 2.0 * k, edges.map(c));
        for x in [r.x - 4.0, r.right() - 2.0] {
            let clasp = Rect::new(x, r.y, 6.0, r.h);
            s.fill(clasp.grow(1.0), c("#050608"));
            s.fill(Rect::new(clasp.x, clasp.y, 2.0, clasp.h), c("#e2b064"));
            s.fill(Rect::new(clasp.x + 2.0, clasp.y, 2.0, clasp.h), c("#c08a3e"));
            s.fill(Rect::new(clasp.x + 4.0, clasp.y, 2.0, clasp.h), c("#7a5424"));
            s.fill(Rect::new(clasp.x, clasp.y, 6.0, 2.0), c("#f3cf86"));
            s.fill(Rect::new(clasp.x, clasp.y + 10.0 * k, 6.0, 4.0 * k), c("#3d2a12"));
        }
    } else {
        s.fill(r, c(TRACK_GROUND));
        if let Some(g) = b.ghost {
            s.fill(
                Rect::new(inner.x, inner.y, (inner.w * g.clamp(0.0, 100.0) / 100.0).round(), inner.h),
                alpha(c(t.flat), 0.35),
            );
        }
        s.fill(Rect::new(inner.x, inner.y, fw, inner.h), c(t.flat));
        frame(s, r, 2.0 * k, c(TRACK_EDGE));
    }
    let (word, num) = if plus(v) { ("#efe8d6", "#fffaf0") } else { (BONE_WORD, BONE_WORD) };
    let ty = (r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0 + 1.0).floor();
    let shown = format!("{}%", vital_shown(b.now, b.max));
    let pad = if plus(v) { 10.0 } else { 8.0 } * k;
    if phone(v) {
        s.text(r.x + r.w / 2.0, ty, shown, Face::Small, ink(v, num), Align::Centre);
    } else {
        s.text(r.x + pad, ty, upper(name), Face::Small, ink(v, word), Align::Left);
        s.text(r.right() - pad, ty, shown, Face::Small, ink(v, num), Align::Right);
    }
}

fn renown(v: &View, s: &mut Sheet<HudRequest>, r: &Renown, row: Rect, k: f64) {
    let (boxr, rest) = row.cut_left(36.0 * k);
    plate(s, boxr, "rgba(14,16,19,0.78)", "rgba(242,196,107,0.8)", 2.0 * k);
    s.label(v, boxr, &r.level.to_string(), Face::Small, ink(v, "#f2c46b"));
    if !r.bar {
        return;
    }
    let (_, track) = rest.cut_left(8.0 * k);
    let (_, track) = track.cut_right(44.0 * k);
    let track = Rect::new(track.x, track.y + 1.0 * k, track.w, 20.0 * k);
    s.fill(track, c(TRACK_GROUND));
    let inner = track.inset(2.0 * k);
    let fw = (inner.w * r.frac.clamp(0.0, 1.0)).round();
    s.fill(Rect::new(inner.x, inner.y, fw, inner.h), c("#f2c46b"));
    let gw = (inner.w * r.ghost.clamp(0.0, 1.0)).round().min(inner.w - fw);
    s.fill(Rect::new(inner.x + fw, inner.y, gw, inner.h), c("rgba(242,196,107,0.35)"));
    frame(s, track, 2.0 * k, c(TRACK_EDGE));
    let text = fit(v, Face::Small, &r.text, inner.w - 16.0 * k);
    s.label(v, inner, &text, Face::Small, ink(v, BONE_WORD));
}

/// The skills-ready and Firmament tiles, outside the Renown row's two ends.
fn advance(v: &View, s: &mut Sheet<HudRequest>, m: &mut Marks, (skills, stars): (u32, u32), row: Rect, k: f64) {
    let t = STAT_FULL.tile * k;
    let y = row.y + (row.h - t) / 2.0;
    if skills > 0 {
        let r = Rect::new(row.x - t - 8.0 * k, y, t, t);
        let from = s.items.len();
        tile_frame(s, r, "rgb(243,239,44)", "rgb(93,77,12)", false, k);
        foot(v, s, r, &skills.to_string(), k);
        mark(m, "skillsReady", s, from);
    }
    if stars > 0 {
        let r = Rect::new(row.right() + 8.0 * k, y, t, t);
        let from = s.items.len();
        tile_frame(s, r, "#cfe0ff", "#2f4a8a", false, k);
        foot(v, s, r, &stars.to_string(), k);
        s.hit(r, HudRequest::Firmament);
        mark(m, "starsUnspent", s, from);
    }
}

/// A status tile's square: its kind's bevel over the dark ground, the outline and the drop.
fn tile_frame(s: &mut Sheet<HudRequest>, r: Rect, hi: &str, lo: &str, dashed: bool, k: f64) {
    s.fill(r.grow(1.0).shift(2.0, 2.0), c("rgba(0,0,0,0.45)"));
    s.fill(r.grow(1.0), c("#050608"));
    s.fill(r, c("rgba(10,12,17,0.82)"));
    let (h, l) = (c(hi), c(lo));
    if dashed {
        // a dashed border: 4px on, 2px off along each side
        let w = 2.0 * k;
        let mut i = 0.0;
        while i < r.w {
            let n = 4.0f64.min(r.w - i);
            s.fill(Rect::new(r.x + i, r.y, n, w), h);
            s.fill(Rect::new(r.x + i, r.bottom() - w, n, w), l);
            s.fill(Rect::new(r.x, r.y + i, w, 4.0f64.min(r.h - i)), h);
            s.fill(Rect::new(r.right() - w, r.y + i, w, 4.0f64.min(r.h - i)), l);
            i += 6.0;
        }
    } else {
        border(s, r, 2.0 * k, [h, l, l, h]);
    }
}

/// A tile's foot: its count on a dark plate, hanging half under it.
fn foot(v: &View, s: &mut Sheet<HudRequest>, r: Rect, text: &str, k: f64) {
    let w = width(v, Face::Small, text) + 6.0 * k;
    let h = v.measure.line_h(Face::Small).min(14.0 * k);
    let plate_r = Rect::new((r.x + (r.w - w) / 2.0).floor(), r.bottom() - h + 6.0 * k, w, h);
    s.fill(plate_r, c("rgba(5,6,8,0.9)"));
    s.label(v, plate_r, text, Face::Small, ink(v, "#fffaf0"));
}

/// The quickslot block's foot: the vitals' top line and two pixels of air (22 + 32 x scale; 32 more under Renown),
/// less its own 22px of padding.
fn block_foot(v: &View, d: &HudData, k: f64, bars_top: f64) -> f64 {
    let lift = if d.renown.is_some() { 64.0 } else { 32.0 };
    (v.h - 22.0 - lift * k - 22.0 * k).min(bars_top - 2.0 * k - 22.0 * k)
}

/// Where the hotbar stands in play: the foot of its row (the top of the bottom column, over the breath and the
/// vitals), and the diamond's box in the corner (the Diamond shape's place).
pub fn docks(v: &View, d: &HudData) -> (f64, Rect) {
    let k = hud_scale(if d.scale == 0.0 { 1.0 } else { d.scale });
    let (bars_top, foot) = bottom(v, &mut Sheet::new(), &mut Marks::new(), d, k);
    let (boxw, pad) = if v.w <= 860.0 { (124.0, 24.0) } else { (172.0, 30.0) };
    let b = block_foot(v, d, k, bars_top);
    (foot, Rect::new(24.0 + pad * k, b - boxw * k, boxw * k, boxw * k))
}

/// The quickslot block in the bottom-left corner: the status widget, the caption, the diamond.
fn quick_block(v: &View, s: &mut Sheet<HudRequest>, m: &mut Marks, d: &HudData, k: f64, top_foot: f64, bars_top: f64) {
    let from = s.items.len();
    let narrow = v.w <= 860.0;
    let (cell, boxw, pad) = if narrow { (60.0, 124.0, 24.0) } else { (84.0, 172.0, 30.0) };
    let (cell, boxw) = (cell * k, boxw * k);
    let left = 24.0 + pad * k;
    let block_bottom = block_foot(v, d, k, bars_top);
    let mut cap_bottom = block_bottom;
    let mut diamond: Option<Rect> = None;
    if d.quick.is_some() || d.gem_dock {
        let dr = Rect::new(left, block_bottom - boxw, boxw, boxw);
        diamond = Some(dr);
        cap_bottom = dr.y - 18.0 * k;
        if let (Some(cells), false) = (&d.quick, d.gem_dock) {
            quick_cells(v, s, d, cells, dr, cell, k);
        }
    }
    // shortcut: the temperature plate rides in the caption, so it moves with the quick block and not on its own.
    let cap = caption(v, s, d, Rect::new(left, cap_bottom, boxw, 0.0), diamond.is_some(), k);
    mark(m, "quick", s, from);
    let from = s.items.len();
    status(v, s, d, cap, diamond, top_foot, k);
    mark(m, "status", s, from);
}

fn quick_cells(v: &View, s: &mut Sheet<HudRequest>, d: &HudData, cells: &[QuickCell; 4], dr: Rect, cell: f64, k: f64) {
    let mid = (dr.w - cell) / 2.0;
    let places = [
        (QuickSlot::C1, Rect::new(dr.x + mid, dr.y, cell, cell)),
        (QuickSlot::Off, Rect::new(dr.x, dr.y + mid, cell, cell)),
        (QuickSlot::Main, Rect::new(dr.right() - cell, dr.y + mid, cell, cell)),
        (QuickSlot::C2, Rect::new(dr.x + mid, dr.bottom() - cell, cell, cell)),
    ];
    for ((slot, r), q) in places.iter().zip(cells) {
        let socket = q.name.is_none();
        let a = if q.sheathed { 0.5 } else { 1.0 };
        let edge = if q.cycling {
            c("rgb(243,239,44)")
        } else if socket {
            c("rgba(125,116,96,0.35)")
        } else {
            alpha(c(TRACK_EDGE), 0.55 * a)
        };
        rhombus(s, *r, edge);
        rhombus(s, r.inset(2.0 * k), alpha(c(TRACK_GROUND), 0.75 * a));
        if let Some(name) = &q.name {
            let init: String =
                name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase();
            let col = if q.ghost { "#6a6353" } else { "#a89f88" };
            s.label(v, *r, &init, Face::Small, ink(v, col));
            if let Some(n) = q.count {
                let col = if q.ghost { gold(v) } else { ink(v, BONE_WORD) };
                s.text(
                    r.right() - 26.0 * k * cell / (84.0 * k),
                    r.bottom() - 18.0 * k * cell / (84.0 * k) - v.measure.line_h(Face::Small),
                    n.to_string(),
                    Face::Small,
                    col,
                    Align::Right,
                );
            }
            if let Some(w) = q.wear {
                wear_gauge(s, *r, w, k);
            }
        }
        if let Some(key) = &q.key {
            let (tw, th) = (width(v, Face::Small, key) + 12.0 * k, 16.0 * k);
            let t = match slot {
                QuickSlot::C1 => Rect::new(r.x + (r.w - tw) / 2.0, dr.y - th - 4.0 * k, tw, th),
                QuickSlot::C2 => Rect::new(r.x + (r.w - tw) / 2.0, dr.bottom() + 4.0 * k, tw, th),
                QuickSlot::Off => Rect::new(dr.x - tw - 4.0 * k, r.y + (r.h - th) / 2.0, tw, th),
                _ => Rect::new(dr.right() + 4.0 * k, r.y + (r.h - th) / 2.0, tw, th),
            };
            plate(s, t, TRACK_GROUND, TRACK_EDGE, 2.0 * k);
            s.label(v, t, &upper(key), Face::Small, ink(v, BONE_WORD));
        }
        if d.touch {
            // the clip-path is the hit test: the rhombus's inner square stands for it
            s.hit(r.inset(r.w / 4.0), HudRequest::Quick(*slot));
        }
    }
}

/// A rhombus with its corners at `r`'s edge midpoints, as horizontal runs.
fn rhombus(s: &mut Sheet<HudRequest>, r: Rect, color: Rgba) {
    let half = (r.h / 2.0).floor();
    let step = 2.0;
    let mut y = 0.0;
    while y < r.h {
        let dy = (y + step / 2.0 - r.h / 2.0).abs();
        let w = (r.w * (1.0 - dy / (half.max(1.0)))).max(0.0).round();
        s.fill(Rect::new((r.x + (r.w - w) / 2.0).round(), r.y + y, w, step.min(r.h - y)), color);
        y += step;
    }
}

/// The wear gauge: the cell's lower two edges, drained from the bottom point outward.
fn wear_gauge(s: &mut Sheet<HudRequest>, r: Rect, condition: f64, k: f64) {
    let pct = condition.clamp(0.0, 100.0);
    let col = if pct < QUICK_WORN_PCT { "#d98074" } else { "#c08a3e" };
    let steps = 22;
    let lit = (steps as f64 * pct / 100.0).round() as i32;
    for side in [-1.0, 1.0] {
        for i in 0..steps {
            // from the bottom point (50, 94) out to (6 or 94, 50) in the cell's 100-box
            let t = i as f64 / steps as f64;
            let x = r.x + r.w * (50.0 + side * 44.0 * t) / 100.0;
            let y = r.y + r.h * (94.0 - 44.0 * t) / 100.0;
            let color = if i < lit { c(col) } else { c("rgba(10,12,17,0.85)") };
            s.fill(Rect::new(x.round() - 2.0 * k, y.round() - 2.0 * k, 4.0 * k, 4.0 * k), color);
        }
    }
}

/// The caption: the temperature plate, the mode word, the spell chip, the readied spell; a flex row that wraps.
/// Laid out from `cap.y` (its foot) upward: its rows wrap down from its top as flex does, and the whole stands on the
/// diamond. Answers its box.
fn caption(v: &View, out: &mut Sheet<HudRequest>, d: &HudData, cap: Rect, diamond: bool, k: f64) -> Rect {
    let gap = 8.0 * k;
    let h = 20.0 * k;
    let (mut x, mut y, mut any) = (cap.x, 0.0, false);
    let mut place = |w: f64| -> Rect {
        if x > cap.x && x + w > cap.right() {
            x = cap.x;
            y += h + gap;
        }
        any = true;
        let r = Rect::new(x, y, w, h);
        x += w + gap;
        r
    };
    let mut sub = Sheet::new();
    let s = &mut sub;
    if let Some(t) = &d.temp {
        let felt = t.level != "ok";
        let mut w = 4.0 * k + 16.0 * k + 6.0 * k + width(v, Face::Small, &t.text).max(24.0) + 8.0 * k;
        if felt {
            w += 6.0 * k + width(v, Face::Small, &upper(&t.label)) + 6.0 * k + 60.0 * k;
        }
        let r = place(w);
        let edges = match t.level.as_str() {
            "warn" => ["#f3cf86", "#7a5424", "#7a5424", "#f3cf86"],
            "danger" => ["#ff9a7a", "#b53a2e", "#b53a2e", "#ff9a7a"],
            _ => ["#c2b79a", "#3a352a", "#3a352a", "#c2b79a"],
        };
        s.fill(r.grow(1.0), c("#050608"));
        s.fill(r, c(TRACK_GROUND));
        border(s, r, 2.0 * k, edges.map(c));
        let mut tx = r.x + 4.0 * k + 16.0 * k + 6.0 * k;
        let ty = (r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0 + 1.0).floor();
        s.text(tx, ty, t.text.clone(), Face::Small, ink(v, "#efe6cf"), Align::Left);
        if felt {
            tx += width(v, Face::Small, &t.text).max(24.0) + 6.0 * k;
            let word = match (t.level.as_str(), t.side.as_str()) {
                ("danger", _) => "#ff9a7a",
                (_, "cold") => "#9ec3ff",
                (_, "hot") => "#ffc35a",
                _ => BONE_WORD,
            };
            s.text(tx, ty, upper(&t.label), Face::Small, ink(v, word), Align::Left);
            tx += width(v, Face::Small, &upper(&t.label)) + 6.0 * k;
            let sc = Rect::new(tx, r.y + (r.h - 6.0 * k) / 2.0, 60.0 * k, 6.0 * k);
            let bands = [
                ("#3a5fb0", 0.0, 8.333),
                ("#5d8fe0", 8.333, 25.0),
                ("#9ec3ff", 25.0, 41.667),
                ("#d8cfae", 41.667, 58.333),
                ("#ffd27a", 58.333, 75.0),
                ("#ffb02a", 75.0, 91.667),
                ("#e0584a", 91.667, 100.0),
            ];
            for (col, a, z) in bands {
                let x0 = (sc.x + sc.w * a / 100.0).round();
                let x1 = (sc.x + sc.w * z / 100.0).round();
                s.fill(Rect::new(x0, sc.y, x1 - x0, sc.h), c(col));
            }
            frame(s, sc.grow(1.0), 1.0, c("#050608"));
            let mx = (sc.x + sc.w * t.at.clamp(0.0, 1.0)).round();
            s.fill(Rect::new(mx - 2.0, sc.y - 5.0, 4.0, sc.h + 10.0), c("#050608"));
            s.fill(Rect::new(mx - 1.0, sc.y - 4.0, 2.0, sc.h + 8.0), c("#fff8e8"));
        }
    }
    if let Some(word) = &d.corner_word {
        let w = width(v, Face::Small, &upper(word));
        let r = place(w);
        s.label(v, r, &upper(word), Face::Small, gold(v));
    }
    if let (Some(chip), true) = (&d.spell, diamond) {
        let name = chip.name.clone().unwrap_or_default();
        let key = chip.key.clone().map(|k| upper(&k)).unwrap_or_default();
        let inner_w =
            width(v, Face::Small, &key) + if key.is_empty() { 0.0 } else { 6.0 * k } + width(v, Face::Small, &name);
        let r = place((inner_w + 24.0 * k).min(cap.w));
        let empty = chip.name.is_none();
        let edge = if chip.cycling {
            "rgb(243,239,44)"
        } else if chip.readied {
            "#c08a3e"
        } else {
            TRACK_EDGE
        };
        let a = if empty { 0.55 } else { 1.0 };
        s.fill(r, alpha(c("rgba(10,12,17,0.6)"), 0.6 * a));
        frame(s, r, 2.0 * k, alpha(c(edge), a));
        let ty = (r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0 + 1.0).floor();
        let mut tx = r.x + 10.0 * k;
        if !key.is_empty() {
            s.text(tx, ty, key.clone(), Face::Small, ink(v, "#9c937d"), Align::Left);
            tx += width(v, Face::Small, &key) + 6.0 * k;
        }
        let name_ink = if chip.ghost {
            ink(v, "#6a6353")
        } else if chip.readied {
            gold(v)
        } else {
            ink(v, BONE_WORD)
        };
        let name = fit(v, Face::Small, &name, r.right() - 10.0 * k - tx);
        s.text(tx, ty, name, Face::Small, name_ink, Align::Left);
        if d.touch {
            s.hit(r, HudRequest::Quick(QuickSlot::Spell));
        }
    }
    if let Some(name) = &d.readied {
        let kind = "READY";
        let w = width(v, Face::Small, kind) + 8.0 * k + width(v, Face::Small, name) + 20.0 * k;
        let r = place(w.min(cap.w));
        s.fill(r, c("rgba(10,12,17,0.6)"));
        frame(s, r, 2.0 * k, c("#c08a3e"));
        let ty = (r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0 + 1.0).floor();
        s.text(r.x + 10.0 * k, ty, kind, Face::Small, ink(v, "#9c937d"), Align::Left);
        let nx = r.x + 10.0 * k + width(v, Face::Small, kind) + 8.0 * k;
        let name = fit(v, Face::Small, name, r.right() - 10.0 * k - nx);
        s.text(nx, ty, name, Face::Small, gold(v), Align::Left);
    }
    // min-height 20: an empty caption still holds its row
    let ch = if any { y + h } else { h };
    let top = cap.y - ch;
    out.extend(shift(sub, 0.0, top));
    Rect::new(cap.x, top, cap.w, ch)
}

/// The status widget, standing on the caption (or beside the diamond), its tiles in columns of `rows`.
fn status(v: &View, s: &mut Sheet<HudRequest>, d: &HudData, cap: Rect, diamond: Option<Rect>, top_foot: f64, k: f64) {
    if d.status.is_empty() {
        return;
    }
    let m = if v.h <= 500.0 { STAT_SHORT } else { STAT_FULL };
    let room = ((cap.y - top_foot - STAT_AIR) / k - STAT_LIFT).floor();
    let side_room = diamond.map(|dr| ((dr.bottom() - cap.y.max(top_foot + STAT_AIR)) / k).floor()).unwrap_or(0.0);
    let middle = v.w / 2.0 - STAT_MIDDLE_CLEAR;
    let above_w = if middle > 0.0 { (middle - cap.x) / k } else { f64::INFINITY };
    let side_w = match diamond {
        Some(dr) if middle > 0.0 => (middle - dr.right() - 30.0 * k) / k - 8.0,
        _ => f64::INFINITY,
    };
    let place = stat_place(room, side_room, d.status.len(), m, above_w, side_w);
    if place.none {
        return;
    }
    let tiles = stat_overflow(&d.status, place.rows, place.columns);
    let rows = place.rows.min(tiles.len()).max(1);
    let names = !place.tight && v.w > 640.0 && v.h > 500.0;
    let t = m.tile * k;
    let col_w = if names { t + STAT_NAME_GAP * k + STAT_NAME_MAX * k } else { t };
    let band_h = rows as f64 * t + (rows as f64 - 1.0) * m.gap * k;
    let (x0, y0) = match (place.side, diamond) {
        (true, Some(dr)) => (dr.right() + 30.0 * k + 8.0 * k, cap.y),
        _ => (cap.x, cap.y - STAT_LIFT * k - band_h),
    };
    for (i, tile) in tiles.iter().enumerate() {
        let (col, row) = (i / rows, i % rows);
        let r = Rect::new(x0 + col as f64 * (col_w + m.col_gap * k), y0 + row as f64 * (t + m.gap * k), t, t);
        let (hi, lo) = match tile.kind {
            TileKind::Buff => ("#b9f0c4", "#216b3b"),
            TileKind::Debuff => ("#f2a597", "#8a2820"),
            TileKind::Warn => ("#f3cf86", "#7a5424"),
            TileKind::Danger => ("#ff9a7a", "#b53a2e"),
            _ => ("#c2b79a", "#3a352a"),
        };
        let ending_lit = d.ending && tile.endable.is_some() && v.look_at(r).hover;
        let blink_lit = tile.blink && (d.clock % 0.5) >= 0.25;
        let (hi, lo) = if ending_lit || blink_lit { ("rgb(243,239,44)", "rgb(93,77,12)") } else { (hi, lo) };
        tile_frame(s, r, hi, lo, tile.item || tile.recovering, k);
        if let (TileKind::Set, Some(col)) = (tile.kind, tile.set_colour) {
            border(s, r, 2.0 * k, [col, alpha(col, 0.5), alpha(col, 0.5), col]);
        }
        if let Some(f) = &tile.foot {
            if tile.kind == TileKind::More {
                s.label(v, r, f, Face::Small, ink(v, "#fffaf0"));
            } else {
                foot(v, s, r, f, k);
            }
        }
        if tile.cost {
            let mark = Rect::new(r.right() - 4.0 * k, r.y - 7.0 * k, 11.0 * k, 13.0 * k);
            s.fill(mark, c("rgba(5,6,8,0.92)"));
            frame(s, mark, 1.0, c("#ff9a7a"));
            s.label(v, mark, "!", Face::Small, gold(v));
        }
        if names {
            let name = fit(v, Face::Small, &tile.name, STAT_NAME_MAX * k);
            let col = match tile.kind {
                TileKind::Danger => gold(v),
                TileKind::Set => ink_rgba(v, tile.set_colour.unwrap_or(c("#e6dccb"))),
                _ => ink(v, BONE_WORD),
            };
            let ty = (r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0 + 1.0).floor();
            s.text(r.right() + STAT_NAME_GAP * k, ty, name, Face::Small, col, Align::Left);
        }
        if d.ending {
            if let Some(b) = tile.endable {
                s.hit(r, HudRequest::EndSpell(b));
            }
        }
    }
    // the hover card, while the mouse is freed (`bindStatTips`): what a tight band leaves unnamed
    if d.ending {
        let hovered = tiles.iter().enumerate().find(|(i, _)| {
            let (col, row) = (i / rows, i % rows);
            let r = Rect::new(x0 + col as f64 * (col_w + m.col_gap * k), y0 + row as f64 * (t + m.gap * k), t, t);
            v.look_at(r).hover
        });
        if let Some((i, tile)) = hovered {
            let (col, row) = (i / rows, i % rows);
            let at = Rect::new(x0 + col as f64 * (col_w + m.col_gap * k), y0 + row as f64 * (t + m.gap * k), t, t);
            status_tip(v, s, tile, at);
        }
    }
}

/// One tile's hover card (`.inv-tip.hud-tip`): min(260px, 80vw), right of the tile, kept on the screen.
fn status_tip(v: &View, s: &mut Sheet<HudRequest>, tile: &StatusTile, at: Rect) {
    let w = 260.0f64.min(v.w * 0.8);
    let pad = 10.0;
    let inner = w - 2.0 * pad;
    let mut lines: Vec<&str> = tile.tip.iter().map(String::as_str).collect();
    if tile.kind == TileKind::More {
        lines = vec![MORE_TIP];
    }
    if tile.endable.is_some() {
        lines.push(END_SPELL_HINT);
    }
    let meta = tip_kind_word(tile.kind);
    let (sh, bh) = (v.measure.line_h(Face::Small), v.measure.line_h(Face::Body));
    let wrapped: Vec<Vec<String>> = lines.iter().map(|l| v.measure.wrap(Face::Small, l, inner)).collect();
    let h = 2.0 * pad
        + bh
        + if meta.is_empty() { 0.0 } else { sh }
        + dfo_js::sum(wrapped.iter().map(|l| l.len() as f64 * sh + 4.0));
    let x = (at.right() + 8.0).min(v.w - w - 4.0).max(4.0);
    let y = at.y.min(v.h - h - 4.0).max(4.0);
    let card = Rect::new(x, y, w, h);
    s.boxed(card, crate::kit::Role::Panel, crate::kit::Look::REST);
    let mut ty = y + pad;
    if !meta.is_empty() {
        s.text(x + pad, ty, upper(meta), Face::Small, ink(v, "#a89f88"), Align::Left);
        ty += sh;
    }
    s.text(x + pad, ty, fit(v, Face::Body, &tile.name, inner), Face::Body, ink(v, "#efe8d6"), Align::Left);
    ty += bh;
    for l in wrapped {
        ty += 4.0;
        for line in l {
            s.text(x + pad, ty, line, Face::Small, ink(v, "#efe8d6"), Align::Left);
            ty += sh;
        }
    }
}

/// The reticle at the screen's centre: the cross, or the mode's word in its place.
fn reticle(v: &View, s: &mut Sheet<HudRequest>, d: &HudData) {
    let (cx, cy) = ((v.w / 2.0).floor(), (v.h / 2.0).floor());
    if d.cross {
        let shadow = c("rgba(0,0,0,0.85)");
        let bone = c(BONE_WORD);
        s.fill(Rect::new(cx - 9.0 + 2.0, cy - 1.0 + 2.0, 18.0, 2.0), shadow);
        s.fill(Rect::new(cx - 1.0 + 2.0, cy - 9.0 + 2.0, 2.0, 18.0), shadow);
        s.fill(Rect::new(cx - 9.0, cy - 1.0, 18.0, 2.0), bone);
        s.fill(Rect::new(cx - 1.0, cy - 9.0, 2.0, 18.0), bone);
    }
    if let Some(word) = &d.centre_word {
        let y = cy - (v.measure.line_h(Face::Small) / 2.0).floor();
        s.text(cx, y, upper(word), Face::Small, gold(v), Align::Centre);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};

    pub fn sample() -> HudData {
        let cell = |name: Option<&str>, count: Option<u32>, wear: Option<f64>, key: &str| QuickCell {
            name: name.map(String::from),
            count,
            wear,
            key: Some(key.into()),
            ..QuickCell::default()
        };
        HudData {
            scale: 1.0,
            heading: 0.05,
            marks: vec![CompassMark { bearing: 0.1, color: c("rgb(154,24,8)"), wedge: true }],
            foe: Some(Foe {
                name: "Orc Warlord".into(),
                traits: vec!["Warded".into()],
                health: 40.0,
                max_health: 100.0,
                ward: 10.0,
                fade: 1.0,
                ghost: Some(55.0),
                blade: false,
                poise: Some(Poise { state: PoiseState::Iron, fill: 0.6, word: "Iron".into() }),
            }),
            vitals: [
                Vital { now: 50.0, max: 80.0, ghost: None },
                Vital { now: 20.0, max: 100.0, ghost: Some(30.0) },
                Vital { now: 900.0, max: 1000.0, ghost: None },
            ],
            breath: Some((0.4, false)),
            renown: Some(Renown { level: 12, bar: true, frac: 0.4, ghost: 0.1, text: "5,420 / 13,800 XP".into() }),
            advance: (2, 1),
            temp: Some(Temp {
                text: "-12".into(),
                label: "Cold".into(),
                level: "warn".into(),
                side: "cold".into(),
                at: 0.3,
            }),
            corner_word: Some("Steal".into()),
            cross: true,
            readied: Some("Fireball".into()),
            spell: Some(SpellChip { name: Some("Heal".into()), key: Some("Q".into()), ..SpellChip::default() }),
            quick: Some([
                cell(Some("Potion of Healing"), Some(3), None, "1"),
                cell(Some("Leather Shield"), None, Some(80.0), "R"),
                cell(Some("Steel Longsword"), None, Some(30.0), "H"),
                cell(None, None, None, "2"),
            ]),
            status: (0..5)
                .map(|i| StatusTile {
                    key: format!("t{i}"),
                    kind: TileKind::Buff,
                    name: format!("Spell {i}"),
                    foot: Some(format!("{}", i * 3)),
                    endable: Some(i),
                    ..StatusTile::default()
                })
                .collect(),
            ending: true,
            touch: true,
            ..HudData::default()
        }
    }

    #[test]
    fn compass_and_vital_laws() {
        assert!((compass_place(0.98, 0.02, COMPASS_SPAN).unwrap() - 0.34).abs() < 1e-9);
        assert_eq!(compass_place(0.5, 0.0, COMPASS_SPAN), None);
        assert_eq!(vital_shown(0.1, 100.0), 1);
        assert_eq!(vital_shown(0.0, 100.0), 0);
        assert_eq!(vital_shown(150.0, 100.0), 100);
        assert_eq!(blade_inset(50.0), 25.0);
        assert!(calm_step(3.9, true, 0.2).1);
        assert_eq!(calm_step(3.9, false, 0.2), (0.0, false));
    }

    #[test]
    fn layouts_stay_inside_and_hits_land() {
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                let v = view(w, h, skin);
                let s = sheet(&v, &sample());
                assert_inside(&v, &s);
                let hits = s.hits();
                assert!(hits.iter().any(|(_, r)| *r == HudRequest::Quick(QuickSlot::C1)));
                assert!(hits.iter().any(|(_, r)| *r == HudRequest::EndSpell(0)));
                for (r, req) in hits {
                    assert_eq!(s.hit_at(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(req));
                }
            }
        }
    }

    #[test]
    fn a_mouse_takes_no_cell_and_a_held_look_ends_nothing() {
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let d = HudData { touch: false, ending: false, ..sample() };
        let s = sheet(&v, &d);
        assert!(s.hits().iter().all(|(_, r)| *r == HudRequest::Firmament));
    }

    #[test]
    fn the_words_are_the_js_words() {
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let s = sheet(&v, &sample());
        let w = s.words();
        for want in
            ["MAGICKA", "HEALTH", "FATIGUE", "20%", "63%", "90%", "N", "READY", "Fireball", "ORC WARLORD", "IRON"]
        {
            assert!(w.contains(&want), "{want} in {w:?}");
        }
    }

    #[test]
    fn a_freed_mouse_over_a_tile_shows_its_card() {
        let mut v = view(960.0, 600.0, Skin::EnhancedPlus);
        let mut d = HudData { ending: true, ..sample() };
        d.status[0].endable = Some(7);
        d.status[0].tip = vec!["It wards you.".into()];
        let (r, _) = sheet(&v, &d).hits().into_iter().find(|(_, q)| *q == HudRequest::EndSpell(7)).unwrap();
        v.pointer.x = r.x + r.w / 2.0;
        v.pointer.y = r.y + r.h / 2.0;
        let s = sheet(&v, &d);
        let name = d.status[0].name.as_str();
        for want in [name, "It wards you.", END_SPELL_HINT] {
            assert!(s.words().contains(&want), "{want}");
        }
        assert_inside(&v, &s);
    }
}
