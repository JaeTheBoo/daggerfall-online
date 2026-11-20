//! The Oblivion gate's screens, ported from `src/ui/gate/`: the street banner (gateBanner.js), the boss's bar
//! (gateBossBar.js), the damage chart after his fall (gateDamageChart.js), his ground and peril felt at the screen's
//! edge (gateGroundView.js), the gate's ring on the maps (gateMapMark.js), the night's marks card
//! (gateMarksView.js), the fight's title card (gateTitleCard.js) and the label over the veil (gateVeil.js's page
//! layer; the veil itself is a render pass).
//!
//! The JS builds each overlay from a *Model function, then writes DOM nodes. The models that only read their
//! arguments are ported here as pure functions ([`damage_chart_model`], [`title_card_model`],
//! [`ground_view_model`], [`marks_card_alpha`], [`gate_ring_texels`]). `bossBarModel` reads the gate's rule tables
//! (gateBrain.js's attacks and profiles), so the gate's rules crate builds its output, a [`BossBar`], and this
//! module only draws it; [`half_state`], [`boss_bar_alpha`] and the words are here for that crate to use.
//!
//! The overlays are drawn in window pixels with the classic fonts. One classic font pixel is [`Hud::u`] window
//! pixels; the JS's CSS sizes are halved into font pixels. Departures: no CSS animation (the pulse, the callout's
//! slide, the ghost segment); the marks' SVG icons are drawn as a ring with the mark's first letter.

// The models keep the JS's `!(a >= b)` tests: they read NaN (a missing time) the way the JS does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

use crate::canvas::hex;

// ── The shared overlay kit ───────────────────────────────────────────────────────────────────────────────────

/// The overlays' frame: the window's size and the window pixels one classic font pixel takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hud {
    pub w: f64,
    pub h: f64,
    pub u: f64,
}

impl Hud {
    /// The window's own frame: 2 window pixels a font pixel at 600 high (the JS's 13px face on a desktop).
    pub fn new(w: f64, h: f64) -> Hud {
        Hud { w, h, u: (h / 300.0).floor().max(1.0) }
    }

    /// A CSS length of the JS as window pixels.
    pub fn css(&self, px: f64) -> f64 {
        px / 2.0 * self.u
    }

    pub fn rect(&self, out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
        if w > 0.0 && h > 0.0 && color[3] > 0.0 {
            out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
        }
    }

    /// A one-pixel outline inside `[x, y, w, h]`.
    pub fn frame(&self, out: &mut Quads, [x, y, w, h]: [f64; 4], t: f64, color: [f64; 4]) {
        self.rect(out, x, y, w, t, color);
        self.rect(out, x, y + h - t, w, t, color);
        self.rect(out, x, y + t, t, h - 2.0 * t, color);
        self.rect(out, x + w - t, y + t, t, h - 2.0 * t, color);
    }

    /// Text width in window pixels at `scale` font pixels.
    pub fn text_w(&self, font: &Font, text: &str, scale: f64) -> f64 {
        measure_text(&font.fnt, text) * self.u * scale
    }

    /// Text height in window pixels at `scale`.
    pub fn line_h(&self, font: &Font, scale: f64) -> f64 {
        font.fnt.fixed_height as f64 * self.u * scale
    }

    /// Shadowed text with its top-left at window `(x, y)`; answers its width.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, out: &mut Quads, font: &Font, text: &str, x: f64, y: f64, scale: f64, color: [f64; 4]) -> f64 {
        let s = self.u * scale;
        let shadow = [0.0, 0.0, 0.0, color[3]];
        draw_text(out, font, text, x + s, y + s, s, shadow);
        draw_text(out, font, text, x, y, s, color)
    }

    /// Text centred on window `cx`.
    #[allow(clippy::too_many_arguments)]
    pub fn text_c(&self, out: &mut Quads, font: &Font, text: &str, cx: f64, y: f64, scale: f64, color: [f64; 4]) {
        let w = self.text_w(font, text, scale);
        self.text(out, font, text, cx - w / 2.0, y, scale, color);
    }

    /// Text cut with "..." to `max` window pixels.
    pub fn fit(&self, font: &Font, text: &str, scale: f64, max: f64) -> String {
        if self.text_w(font, text, scale) <= max {
            return text.into();
        }
        let mut s: String = text.into();
        while !s.is_empty() && self.text_w(font, &format!("{s}..."), scale) > max {
            s.pop();
        }
        format!("{}...", s.trim_end())
    }
}

/// `color` with its alpha multiplied by `a`.
pub fn fade(color: [f64; 4], a: f64) -> [f64; 4] {
    [color[0], color[1], color[2], color[3] * a]
}

/// An RGB triple (0..1) as an opaque colour.
pub fn rgb(c: [f64; 3]) -> [f64; 4] {
    [c[0], c[1], c[2], 1.0]
}

/// JS `Math.round`: halves go up.
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

// ── The map ring (gateMapMark.js) ────────────────────────────────────────────────────────────────────────────

pub const GATE_RING_CSS: u32 = 0xff5a2a;
/// `rgba(255, 70, 30, 0.13)`.
pub const GATE_FILL: [f64; 4] = [1.0, 70.0 / 255.0, 30.0 / 255.0, 0.13];
pub const GATE_DOT_RGB: [u8; 3] = [255, 82, 36];
pub const GATE_LEGEND_TEXT: &str = "Dagon's Breach";
pub const GATE_MARKS_MAX: usize = 9;
pub const GATE_RING_BAND: f64 = 1.0;

/// A gate's ring on a map: its centre and radius in map pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateRing {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
}

/// `gateRingTexels`: the texels of a map page (origin and size in map pixels) the ring's band covers, each relative
/// to the page's origin.
pub fn gate_ring_texels(m: &GateRing, origin_x: i32, origin_y: i32, width: i32, height: i32) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let x0 = origin_x.max((m.cx - m.r - 1.0).floor() as i32);
    let x1 = (origin_x + width - 1).min((m.cx + m.r + 1.0).ceil() as i32);
    let y0 = origin_y.max((m.cy - m.r - 1.0).floor() as i32);
    let y1 = (origin_y + height - 1).min((m.cy + m.r + 1.0).ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = (x as f64 + 0.5 - m.cx).hypot(y as f64 + 0.5 - m.cy);
            if d <= m.r && d >= m.r - GATE_RING_BAND {
                out.push((x - origin_x, y - origin_y));
            }
        }
    }
    out
}

// ── The banner (gateBanner.js) ───────────────────────────────────────────────────────────────────────────────

/// Where it stands, CSS pixels from the top.
pub const GATE_BANNER_TOP: f64 = 64.0;
pub const SD_BANNER_BRASS: u32 = 0xe8c060;

/// `drawGateBanner`: the countdown words under the compass, wrapped inside the screen; `brass` for an Abyss
/// Dungeon's door. Nothing when `text` is empty.
pub fn draw_gate_banner(out: &mut Quads, font: &Font, hud: Hud, text: &str, brass: bool) {
    if text.is_empty() {
        return;
    }
    let color = hex(if brass { SD_BANNER_BRASS } else { GATE_RING_CSS }, 1.0);
    let text = text.to_uppercase();
    let lines = dfo_ui::text::wrap_text(&font.fnt, &text, (hud.w - hud.css(32.0)) / hud.u / 1.2);
    let mut y = hud.css(GATE_BANNER_TOP);
    for l in lines {
        hud.text_c(out, font, &l, hud.w / 2.0, y, 1.2, color);
        y += hud.line_h(font, 1.2) * 1.3;
    }
}

// ── The boss's bar (gateBossBar.js) ──────────────────────────────────────────────────────────────────────────

pub const BOSS_BAR_TOP: f64 = 58.0;
pub const BOSS_BAR_WIDTH: f64 = 460.0;
pub const WRATH_WARN_MS: f64 = 5.0 * 60.0 * 1000.0;
pub const WRATH_NEAR_MS: f64 = 60.0 * 1000.0;
pub const FELL_HOLD_MS: f64 = 1200.0;
pub const FELL_FADE_MS: f64 = 500.0;
pub const CALLOUT_OUT_MS: f64 = 160.0;
pub const INTRO_MS: f64 = 800.0;
/// gateBoss.js LOW_HEALTH: the bar pulses under this share.
pub const LOW_HEALTH: f64 = 0.1;

/// BOSS_BAR_TEXT.
pub mod boss_text {
    pub const WARDED: &str = "Warded";
    pub const FALLEN: &str = "Felled";
    pub const MOVE: &str = "Move";
    pub fn wrath_in(left: &str) -> String {
        format!("Dagon's Wrath in {left}")
    }
    pub fn fighters(n: i64) -> String {
        if n == 1 {
            "1 in the court".into()
        } else {
            format!("{n} in the court")
        }
    }
    pub fn reckon(name: &str, left: i64, n: i64, secs: i64) -> String {
        format!("{name} - {left} of {n} {} - {secs}s", if n == 1 { "crystal" } else { "crystals" })
    }
    pub fn stunned(secs: i64) -> String {
        format!("Stunned - {secs}s")
    }
    pub fn reckon_in(left: &str) -> String {
        format!("Reckoning in {left}")
    }
    pub fn bearers(left: i64, n: i64) -> String {
        let count = if n > left { format!("{left} of {n}") } else { left.to_string() };
        format!("Ward-Bearers - {count} {}", if left == 1 { "stands" } else { "stand" })
    }
    pub fn host(n: i64) -> String {
        format!("His host: {n}")
    }
    pub fn vanguard(stage: &str, w: i64, of: i64) -> String {
        format!("The Vanguard - {stage}, wave {w} of {of}")
    }
    pub fn vanguard_holds(stage: &str) -> String {
        format!("The Vanguard - {stage}")
    }
    pub const STAGES: [&str; 2] = ["Bridgehead", "Muster"];
    pub fn kneels(secs: i64) -> String {
        format!("Kneels - {secs}s")
    }
    pub const HALF_WARDED: &str = "Warded";
    pub const ALONE: &str = "Alone";
    pub fn gaolers(n: i64) -> String {
        format!("Gaolers: {n}")
    }
    pub const WARD: &str = "The Covenant's ward";
}

/// gateLaw.js countdownText: `m:ss`, the seconds rounded up.
pub fn countdown_text(ms: f64) -> String {
    let s = (if ms.is_finite() { ms } else { 0.0 } / 1000.0).ceil().max(0.0) as i64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// What [`half_state`] reads of one half of a sundered boss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HalfIn {
    /// The half's kneel count (`sd.kn[b]`).
    pub kneels: i64,
    /// Its stun's and its ward's end, on the relay's clock.
    pub stun_until: f64,
    pub shield_until: f64,
    /// It stands alone (`sd.lo[b]`).
    pub alone: bool,
}

/// `halfState`: a sundered half's line at `now` - its kneel's seconds, its ward, its being alone - or "".
pub fn half_state(h: &HalfIn, now: f64) -> String {
    if h.kneels > 0 && now < h.stun_until {
        return boss_text::kneels(((h.stun_until - now) / 1000.0).ceil().max(0.0) as i64);
    }
    if now < h.shield_until {
        return boss_text::HALF_WARDED.into();
    }
    if h.alone {
        boss_text::ALONE.into()
    } else {
        String::new()
    }
}

/// The bar's fade after his fall: whole for FELL_HOLD_MS, then gone over FELL_FADE_MS, in steps of 0.05.
pub fn boss_bar_alpha(fell_since: Option<f64>) -> f64 {
    let Some(since) = fell_since else { return 1.0 };
    let a = (1.0 - (since - FELL_HOLD_MS) / FELL_FADE_MS).clamp(0.0, 1.0);
    js_round(a * 20.0) / 20.0
}

/// The attack being wound up, as the bar calls it out.
#[derive(Debug, Clone, PartialEq)]
pub struct Callout {
    pub text: String,
    pub color: [f64; 3],
    /// The wind-up's share (its line's reach); `None` for a stun or his bearers.
    pub t: Option<f64>,
    /// Dagon's own, on a plate.
    pub dagon: bool,
    /// The blow named is aimed where I stand.
    pub aimed: bool,
}

/// One half of a sundered boss, side by side under his health.
#[derive(Debug, Clone, PartialEq)]
pub struct BarHalf {
    pub name: String,
    pub frac: f64,
    pub state: String,
    pub kneels: bool,
    pub warded: bool,
    /// The Flame's ember colour; `None` keeps the bar's own.
    pub color: Option<[f64; 3]>,
}

/// A chip of the marks row under his health: a mark's name in its colour.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkChip {
    pub name: String,
    pub color: [f64; 3],
}

/// The bar's look: the gate's red, the Hour's brass, a fallen star's violet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarTheme {
    #[default]
    Gate,
    Brass,
    Star,
}

/// `bossBarModel`'s answer: what the bar says now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BossBar {
    pub name: String,
    pub title: String,
    /// The epithet his aspect gives, in its colour, on the line under his name ("" for the Warden unmarked).
    pub epithet: String,
    pub epithet_color: Option<[f64; 3]>,
    pub frac: f64,
    /// The phase marks along the track, shares of his health, and which he has passed.
    pub marks: Vec<f64>,
    pub spent: Vec<bool>,
    pub halves: Option<Vec<BarHalf>>,
    pub chips: Vec<MarkChip>,
    pub warded: bool,
    pub fallen: bool,
    pub callout: Option<Callout>,
    pub wrath: Option<String>,
    pub wrath_near: bool,
    pub fighters: i64,
    pub reckon_in: Option<String>,
    pub host: Option<String>,
    pub alpha: f64,
    pub low: bool,
    pub theme: BarTheme,
}

const BAR_NAME: u32 = GATE_RING_CSS;
const BAR_SUB: u32 = 0xd9b9a0;
const BAR_TEXT: u32 = 0xf3d9c4;
const BAR_FILL_TOP: u32 = 0xff7a3a;
const BAR_FILL_LOW: u32 = 0xc81e0c;
const BAR_TRACK: [f64; 4] = [20.0 / 255.0, 4.0 / 255.0, 2.0 / 255.0, 0.72];
const BAR_EDGE: [f64; 4] = [1.0, 120.0 / 255.0, 60.0 / 255.0, 0.55];
/// gateBoss.js WARD_COLOR's gold, as the bar's ward frame draws it.
const WARD_FRAME: [f64; 4] = [1.0, 220.0 / 255.0, 130.0 / 255.0, 0.95];

/// `drawGateBossBar`: the bar under the compass strip: his name, the line under it, the track with its marks and
/// ward, the marks row, the callout, the foot's chips and the halves. Answers the bar's bottom (window pixels).
pub fn draw_boss_bar(out: &mut Quads, font: &Font, hud: Hud, bar: &BossBar) -> f64 {
    let a = bar.alpha;
    let (name_c, sub_c, fill_top, fill_low) = match bar.theme {
        BarTheme::Gate => (BAR_NAME, BAR_SUB, BAR_FILL_TOP, BAR_FILL_LOW),
        BarTheme::Brass => (0xe8c060, 0xd8c49a, 0xe8c060, 0x8a6418),
        BarTheme::Star => (0xc9b6ff, 0xb7a9d8, 0xc7b0ff, 0x7a52e0),
    };
    let w = hud.css(BOSS_BAR_WIDTH).min(hud.w * 0.88);
    let x = (hud.w - w) / 2.0;
    let mut y = hud.css(BOSS_BAR_TOP);
    let name = hud.fit(font, &bar.name.to_uppercase(), 1.2, w);
    hud.text_c(out, font, &name, hud.w / 2.0, y, 1.2, hex(name_c, a));
    y += hud.line_h(font, 1.2) + hud.u;
    let (sub, sub_color) = if bar.epithet.is_empty() {
        (bar.title.clone(), hex(sub_c, a))
    } else {
        (bar.epithet.clone(), bar.epithet_color.map_or(hex(sub_c, a), |c| fade(rgb(c), a)))
    };
    if !sub.is_empty() {
        hud.text_c(out, font, &hud.fit(font, &sub, 0.9, w), hud.w / 2.0, y, 0.9, sub_color);
        y += hud.line_h(font, 0.9) + hud.u;
    }
    // the track
    let th = hud.css(12.0);
    hud.rect(out, x, y, w, th, fade(BAR_TRACK, a));
    let fw = (w - 2.0) * bar.frac.clamp(0.0, 1.0);
    let (mut top, mut low) = (hex(fill_top, a), hex(fill_low, a));
    if bar.warded {
        top = [top[0] * 0.8, top[1] * 0.75, top[2] * 0.75, top[3]];
        low = [low[0] * 0.7, low[1] * 0.6, low[2] * 0.6, low[3]];
    }
    hud.rect(out, x + 1.0, y + 1.0, fw, (th - 2.0) / 2.0, top);
    hud.rect(out, x + 1.0, y + 1.0 + (th - 2.0) / 2.0, fw, (th - 2.0) / 2.0, low);
    for (i, m) in bar.marks.iter().enumerate() {
        let spent = bar.spent.get(i).copied().unwrap_or(false);
        let c = [1.0, 230.0 / 255.0, 200.0 / 255.0, if spent { 0.35 } else { 0.75 } * a];
        hud.rect(out, x + w * m - 1.0, y - 2.0, 2.0, th + 4.0, c);
    }
    hud.frame(out, [x, y, w, th], 1.0, fade(BAR_EDGE, a));
    if bar.warded {
        hud.frame(out, [x - 2.0, y - 2.0, w + 4.0, th + 4.0], 2.0, fade(WARD_FRAME, a));
    }
    y += th + hud.css(6.0);
    // the marks row
    if !bar.chips.is_empty() {
        let gap = hud.css(14.0);
        let widths: Vec<f64> =
            bar.chips.iter().map(|c| hud.text_w(font, &c.name.to_uppercase(), 0.8) + hud.css(17.0)).collect();
        let mut cx = hud.w / 2.0 - (widths.iter().sum::<f64>() + gap * (widths.len() - 1) as f64) / 2.0;
        for (c, cw) in bar.chips.iter().zip(&widths) {
            mark_icon(out, font, hud, cx, y, &c.name, fade(rgb(c.color), a));
            hud.text(out, font, &c.name.to_uppercase(), cx + hud.css(17.0), y, 0.8, fade(rgb(c.color), a));
            cx += cw + gap;
        }
        y += hud.line_h(font, 0.8) + hud.css(4.0);
    }
    // the callout
    if let Some(c) = &bar.callout {
        let text = c.text.to_uppercase();
        let tw = hud.text_w(font, &text, 1.2);
        let mut cx = hud.w / 2.0 - tw / 2.0;
        let move_w = hud.text_w(font, boss_text::MOVE, 1.0) + hud.css(12.0);
        if c.aimed {
            cx -= (move_w + hud.css(8.0)) / 2.0;
        }
        if c.dagon {
            hud.rect(
                out,
                cx - hud.css(10.0),
                y - hud.u,
                tw + hud.css(20.0),
                hud.line_h(font, 1.2) + 2.0 * hud.u,
                [0.55, 0.04, 0.04, 0.9 * a],
            );
        }
        let color = if c.dagon { hex(0xf6ead2, a) } else { fade(rgb(c.color), a) };
        hud.text(out, font, &text, cx, y, 1.2, color);
        if c.aimed {
            let mx = cx + tw + hud.css(8.0);
            hud.rect(
                out,
                mx,
                y,
                move_w,
                hud.line_h(font, 1.0) + hud.u,
                [214.0 / 255.0, 58.0 / 255.0, 12.0 / 255.0, 0.92 * a],
            );
            hud.text(out, font, boss_text::MOVE, mx + hud.css(6.0), y + hud.u * 0.5, 1.0, hex(0xfff4e6, a));
        }
        y += hud.line_h(font, 1.2) + hud.u;
        if let Some(t) = c.t {
            hud.rect(out, cx, y, tw * t.clamp(0.0, 1.0), 2.0, fade(rgb(c.color), 0.85 * a));
        }
        y += hud.css(4.0);
    }
    // the foot's chips: fighters, his host, the next Reckoning, the Wrath
    let tags: Vec<(String, [f64; 4])> = [
        (bar.fighters > 0).then(|| (boss_text::fighters(bar.fighters), hex(BAR_TEXT, a))),
        bar.host.clone().map(|h| (h, hex(BAR_TEXT, a))),
        bar.reckon_in.clone().map(|r| (r, hex(BAR_TEXT, a))),
        bar.wrath.clone().map(|r| (r, hex(if bar.wrath_near { 0xfff0e8 } else { 0xff9a7a }, a))),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !tags.is_empty() {
        let pad = hud.css(6.0);
        let widths: Vec<f64> = tags.iter().map(|(t, _)| hud.text_w(font, t, 0.9) + 2.0 * pad).collect();
        let mut tx = hud.w / 2.0 - (widths.iter().sum::<f64>() + pad * (widths.len() - 1) as f64) / 2.0;
        let th = hud.line_h(font, 0.9) + 2.0 * hud.u;
        for ((t, c), tw) in tags.iter().zip(&widths) {
            let near = bar.wrath_near && bar.wrath.as_deref() == Some(t.as_str());
            hud.rect(
                out,
                tx,
                y,
                *tw,
                th,
                if near { [150.0 / 255.0, 14.0 / 255.0, 8.0 / 255.0, 0.85 * a] } else { fade(BAR_TRACK, 0.75) },
            );
            hud.frame(out, [tx, y, *tw, th], 1.0, [1.0, 120.0 / 255.0, 60.0 / 255.0, 0.22 * a]);
            hud.text(out, font, t, tx + pad, y + hud.u, 0.9, *c);
            tx += tw + pad;
        }
        y += th + hud.css(4.0);
    }
    // the halves, side by side
    if let Some(halves) = &bar.halves {
        let gap = hud.css(12.0);
        let hw = (w - gap) / 2.0;
        for (i, h) in halves.iter().enumerate().take(2) {
            let hx = x + i as f64 * (hw + gap);
            let flame = i == 1;
            let nm = hud.fit(font, &h.name.to_uppercase(), 0.8, hw);
            let nx = if flame { hx + hw - hud.text_w(font, &nm, 0.8) } else { hx };
            hud.text(out, font, &nm, nx, y, 0.8, hex(BAR_TEXT, a));
            let ty = y + hud.line_h(font, 0.8) + hud.u;
            let tr = hud.css(7.0);
            hud.rect(out, hx, ty, hw, tr, fade(BAR_TRACK, a));
            let fw = (hw - 2.0) * h.frac.clamp(0.0, 1.0);
            let fx = if flame { hx + hw - 1.0 - fw } else { hx + 1.0 };
            hud.rect(out, fx, ty + 1.0, fw, tr - 2.0, h.color.map_or(hex(fill_top, a), |c| fade(rgb(c), a)));
            let edge = if h.kneels {
                [160.0 / 255.0, 180.0 / 255.0, 1.0, 0.8 * a]
            } else if h.warded {
                fade(WARD_FRAME, a)
            } else {
                [1.0, 120.0 / 255.0, 60.0 / 255.0, 0.45 * a]
            };
            hud.frame(out, [hx, ty, hw, tr], 1.0, edge);
            if !h.state.is_empty() {
                let sy = ty + tr + hud.u;
                let sx = if flame { hx + hw - hud.text_w(font, &h.state, 0.8) } else { hx };
                hud.text(out, font, &h.state, sx, sy, 0.8, hex(BAR_SUB, a));
            }
        }
        y += hud.line_h(font, 0.8) * 2.0 + hud.css(7.0) + 3.0 * hud.u;
    }
    if bar.fallen {
        hud.text_c(out, font, &boss_text::FALLEN.to_uppercase(), hud.w / 2.0, y, 1.0, hex(BAR_SUB, a));
        y += hud.line_h(font, 1.0);
    }
    y
}

/// A mark's sign: a ring with its name's first letter (the JS draws an SVG path).
fn mark_icon(out: &mut Quads, font: &Font, hud: Hud, x: f64, y: f64, name: &str, color: [f64; 4]) {
    let s = hud.css(13.0);
    hud.frame(out, [x, y - hud.u * 0.5, s, s], hud.u.max(1.0) * 0.5, color);
    let letter: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    hud.text_c(out, font, &letter, x + s / 2.0, y + (s - hud.line_h(font, 0.6)) / 2.0 - hud.u * 0.5, 0.6, color);
}

// ── The damage chart (gateDamageChart.js) ────────────────────────────────────────────────────────────────────

pub const DAMAGE_CHART_DELAY_MS: f64 = 1500.0;
pub const DAMAGE_CHART_MS: f64 = 60_000.0;
pub const DAMAGE_CHART_FADE_MS: f64 = 1000.0;
pub const DAMAGE_CHART_ROWS: usize = 10;
pub const CHART_ROW_STEP_MS: f64 = 40.0;
pub const CHART_FILL_MS: f64 = 600.0;
pub const CHART_IN_MS: f64 = (DAMAGE_CHART_ROWS as f64 + 3.0) * CHART_ROW_STEP_MS + CHART_FILL_MS;

/// DAMAGE_CHART_TEXT.
pub mod chart_text {
    pub const TITLE: &str = "Damage Dealt";
    pub fn sub(boss: &str, n: i64) -> String {
        format!("{boss} has fallen - {n} {}", if n == 1 { "challenger" } else { "challengers" })
    }
    pub const HEAD: [&str; 8] = ["#", "Challenger", "Damage", "Share", "Blows", "Best", "Crystals", "Falls"];
    pub const HOST: &str = "Host";
    pub const HEAL: &str = "Healed";
    pub fn level(lv: i64) -> String {
        format!("Lv {lv}")
    }
    pub const YOU: &str = "(you)";
    pub fn more(k: i64) -> String {
        format!("and {k} more")
    }
}

/// `chartNumber`: a whole number at least 0 with thousands commas.
pub fn chart_number(v: f64) -> String {
    let n = if v.is_finite() { js_round(v).max(0.0) } else { 0.0 } as u64;
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `chartShare`: a part's share of the whole as a percentage, "<1%" under one.
pub fn chart_share(part: f64, whole: f64) -> String {
    if !(whole > 0.0) || !(part > 0.0) {
        return "0%".into();
    }
    let p = part / whole * 100.0;
    if p < 1.0 {
        "<1%".into()
    } else {
        format!("{}%", js_round(p))
    }
}

/// One challenger's line of the fight's tally (`fell.dm[i]`), as the relay hands it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DmRow {
    pub n: String,
    pub l: i64,
    pub d: f64,
    pub h: f64,
    pub b: f64,
    pub x: f64,
    pub f: f64,
    /// His host's share, on a Legion-Lord's night.
    pub a: Option<f64>,
    /// What they healed in others.
    pub hl: Option<f64>,
}

/// One drawn row of the chart.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartRow {
    pub rank: usize,
    pub name: String,
    pub level: String,
    pub damage: String,
    pub frac: f64,
    pub share: String,
    pub blows: String,
    pub best: String,
    pub crystals: String,
    pub falls: String,
    pub mine: bool,
    pub host: Option<String>,
    pub heal: Option<String>,
}

/// `damageChartModel`'s answer.
#[derive(Debug, Clone, PartialEq)]
pub struct DamageChart {
    pub alpha: f64,
    pub entering: bool,
    pub title: String,
    pub sub: String,
    pub hosted: bool,
    pub healed: bool,
    pub head: Vec<String>,
    pub rows: Vec<ChartRow>,
    pub mine: Option<ChartRow>,
    pub more: String,
}

fn same_name(a: &str, b: Option<&str>) -> bool {
    b.is_some_and(|b| a.trim().to_lowercase() == b.trim().to_lowercase() && !a.trim().is_empty())
}

/// `damageChartModel`: the chart while it shows - from DAMAGE_CHART_DELAY_MS after his fall for DAMAGE_CHART_MS
/// - or `None`. `n` is the fight's challenger count (`fell.n`), `since` the fall's time.
pub fn damage_chart_model(
    dm: &[DmRow],
    n: Option<i64>,
    boss: &str,
    me: Option<&str>,
    since: f64,
    now: f64,
    crystals: &str,
) -> Option<DamageChart> {
    if dm.is_empty() {
        return None;
    }
    let age = now - since;
    if !(age >= DAMAGE_CHART_DELAY_MS) || age >= DAMAGE_CHART_DELAY_MS + DAMAGE_CHART_MS {
        return None;
    }
    let shown = age - DAMAGE_CHART_DELAY_MS;
    let alpha = (shown / 250.0).min(1.0).min((DAMAGE_CHART_MS - shown) / DAMAGE_CHART_FADE_MS);
    let whole: f64 = dm.iter().map(|r| if r.d > 0.0 { r.d } else { 0.0 }).sum();
    let most = if dm[0].d > 0.0 { dm[0].d } else { 0.0 };
    let hosted = dm.iter().any(|r| r.a.is_some());
    let healed = dm.iter().any(|r| r.hl.is_some());
    let row = |r: &DmRow, i: usize| ChartRow {
        rank: i + 1,
        name: r.n.clone(),
        level: chart_text::level(r.l),
        damage: chart_number(r.d),
        frac: if most > 0.0 { (r.d / most).clamp(0.0, 1.0) } else { 0.0 },
        share: chart_share(r.d, whole),
        blows: chart_number(r.h),
        best: chart_number(r.b),
        crystals: chart_number(r.x),
        falls: chart_number(r.f),
        mine: same_name(&r.n, me),
        host: hosted.then(|| chart_number(r.a.unwrap_or(0.0))),
        heal: healed.then(|| chart_number(r.hl.unwrap_or(0.0))),
    };
    let rows: Vec<ChartRow> = dm.iter().take(DAMAGE_CHART_ROWS).enumerate().map(|(i, r)| row(r, i)).collect();
    let at = dm.iter().position(|r| same_name(&r.n, me));
    let mine = at.filter(|&i| i >= DAMAGE_CHART_ROWS).map(|i| row(&dm[i], i));
    let n = n.unwrap_or(0).max(dm.len() as i64);
    let more = n - rows.len() as i64 - mine.is_some() as i64;
    let mut head: Vec<String> = chart_text::HEAD.iter().map(|s| s.to_string()).collect();
    head[6] = crystals.into();
    if healed {
        head.push(if hosted { chart_text::HOST.into() } else { String::new() });
        head.push(chart_text::HEAL.into());
    } else if hosted {
        head.push(chart_text::HOST.into());
    }
    Some(DamageChart {
        alpha: js_round(alpha * 100.0) / 100.0,
        entering: shown < CHART_IN_MS,
        title: chart_text::TITLE.into(),
        sub: chart_text::sub(boss, n),
        hosted,
        healed,
        head,
        rows,
        mine,
        more: if more > 0 { chart_text::more(more) } else { String::new() },
    })
}

/// The chart's column widths in CSS pixels, as the desk's grid sets them (the last two only on a hosted or
/// healed night).
const CHART_COLS: [f64; 8] = [22.0, 0.0, 64.0, 48.0, 50.0, 54.0, 76.0, 42.0];

/// `drawGateDamageChart`: the ranked table on the right of the screen.
pub fn draw_damage_chart(out: &mut Quads, font: &Font, hud: Hud, m: &DamageChart) {
    let a = m.alpha;
    let extra = m.hosted as usize + m.healed as usize;
    let fixed: f64 = CHART_COLS.iter().sum::<f64>() + 52.0 * extra as f64;
    let w = hud.css(fixed + 150.0).min(hud.w - hud.css(24.0));
    let rows = m.rows.len() + m.mine.is_some() as usize + (!m.more.is_empty()) as usize;
    let rh = hud.line_h(font, 0.85) + 2.0 * hud.u;
    let h = hud.line_h(font, 1.2) + hud.line_h(font, 0.85) + rh * (rows + 1) as f64 + hud.css(24.0);
    let x = hud.w - w - hud.css(14.0);
    let y = (hud.h - h) / 2.0;
    hud.rect(out, x, y, w, h, [12.0 / 255.0, 6.0 / 255.0, 4.0 / 255.0, 0.88 * a]);
    hud.frame(out, [x, y, w, h], 1.0, [1.0, 120.0 / 255.0, 60.0 / 255.0, 0.45 * a]);
    let mut cy = y + hud.css(8.0);
    hud.text_c(out, font, &m.title.to_uppercase(), x + w / 2.0, cy, 1.2, hex(GATE_RING_CSS, a));
    cy += hud.line_h(font, 1.2) + hud.u;
    hud.text_c(out, font, &hud.fit(font, &m.sub, 0.85, w - 8.0), x + w / 2.0, cy, 0.85, hex(BAR_SUB, a));
    cy += hud.line_h(font, 0.85) + hud.css(6.0);
    // columns: rank, name (the rest of the width), then the fixed ones
    let mut widths: Vec<f64> = CHART_COLS.iter().map(|c| hud.css(*c)).collect();
    widths.extend(std::iter::repeat_n(hud.css(52.0), extra));
    widths[1] = w - hud.css(8.0) - widths.iter().sum::<f64>();
    let cells = |r: &ChartRow| -> Vec<String> {
        let mut v = vec![
            r.rank.to_string(),
            if r.mine { format!("{} {}", r.name, chart_text::YOU) } else { r.name.clone() },
            r.damage.clone(),
            r.share.clone(),
            r.blows.clone(),
            r.best.clone(),
            r.crystals.clone(),
            r.falls.clone(),
        ];
        if m.healed {
            v.push(r.host.clone().unwrap_or_default());
            v.push(r.heal.clone().unwrap_or_default());
        } else if m.hosted {
            v.push(r.host.clone().unwrap_or_default());
        }
        v
    };
    let line = |out: &mut Quads, y: f64, cols: &[String], color: [f64; 4]| {
        let mut cx = x + hud.css(4.0);
        for (i, (c, cw)) in cols.iter().zip(&widths).enumerate() {
            let t = hud.fit(font, c, 0.85, cw - hud.u);
            let tx = if i >= 2 { cx + cw - hud.u - hud.text_w(font, &t, 0.85) } else { cx };
            hud.text(out, font, &t, tx, y + hud.u, 0.85, color);
            cx += cw;
        }
    };
    let head: Vec<String> = m.head.clone();
    line(out, cy, &head, hex(BAR_SUB, a));
    cy += rh;
    let draw_row = |out: &mut Quads, cy: &mut f64, r: &ChartRow| {
        let bar_x = x + hud.css(4.0) + widths[0];
        hud.rect(
            out,
            bar_x,
            *cy,
            widths[1] * r.frac,
            rh - hud.u,
            [200.0 / 255.0, 30.0 / 255.0, 12.0 / 255.0, 0.35 * a],
        );
        if r.mine {
            hud.frame(out, [x + 2.0, *cy, w - 4.0, rh - hud.u], 1.0, [1.0, 0.85, 0.5, 0.7 * a]);
        }
        line(out, *cy, &cells(r), hex(if r.mine { 0xfff0c8 } else { BAR_TEXT }, a));
        *cy += rh;
    };
    for r in &m.rows {
        draw_row(out, &mut cy, r);
    }
    if let Some(r) = &m.mine {
        draw_row(out, &mut cy, r);
    }
    if !m.more.is_empty() {
        hud.text_c(out, font, &m.more, x + w / 2.0, cy + hud.u, 0.85, hex(BAR_SUB, a));
    }
}

// ── His ground and his peril (gateGroundView.js) ─────────────────────────────────────────────────────────────

pub const GROUND_BITE_MS: f64 = 650.0;
pub const GROUND_BREATH_HZ: f64 = 1.6;
pub const GROUND_EDGE_IN: [f64; 2] = [0.28, 0.46];
pub const GROUND_EDGE_BITE: f64 = 0.62;
pub const GROUND_EDGE_STEP: f64 = 0.02;
pub const PERIL_EDGE: [f64; 2] = [0.25, 0.7];
pub const PERIL_EDGE_NOW: f64 = 0.9;
pub const PERIL_ARROW_R: f64 = 72.0;
pub const PERIL_ARROW_R_LOW: f64 = 36.0;
pub const PERIL_ARROW_STEP: f64 = 3.0;
pub const BLIND_PEAK: f64 = 0.92;
pub const BLIND_STEP: f64 = 0.04;
/// gateBrain.js GAZE_BLIND_MS: how long the Gaze blinds.
pub const GAZE_BLIND_MS: f64 = 2000.0;

pub fn ground_warn(ground: &str) -> String {
    format!("{} - step out!", if ground.is_empty() { "Burning ground" } else { ground })
}

pub fn peril_words(name: &str) -> String {
    format!("{name} - move!")
}

/// A blow aimed at my feet.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Peril {
    pub name: String,
    /// A marked blow's own order, said in place of "<name> - move!".
    pub order: Option<String>,
    /// Its wind-up's share.
    pub t: f64,
    /// It lands now.
    pub now: bool,
    pub color: Option<[f64; 3]>,
    /// Its bearing on the screen, degrees.
    pub arrow: Option<f64>,
}

/// What `groundViewModel` reads.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundIn {
    pub inside: bool,
    pub ground: String,
    pub color: Option<[f64; 3]>,
    pub bite_at: f64,
    pub bite_color: Option<[f64; 3]>,
    pub now: f64,
    pub peril: Option<Peril>,
    pub blind_at: f64,
}

impl Default for GroundIn {
    fn default() -> Self {
        GroundIn {
            inside: false,
            ground: String::new(),
            color: None,
            bite_at: f64::NEG_INFINITY,
            bite_color: None,
            now: 0.0,
            peril: None,
            blind_at: f64::NEG_INFINITY,
        }
    }
}

/// `groundViewModel`'s answer: the edge's strength, its colour, the warning, the arrow and the Gaze's white.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundView {
    pub edge: f64,
    pub rgb: [u8; 3],
    pub warn: Option<String>,
    pub arrow: Option<f64>,
    pub blind: f64,
}

/// `groundViewModel`, or `None` when nothing shows.
pub fn ground_view_model(g: &GroundIn) -> Option<GroundView> {
    let since = g.now - g.bite_at;
    let bite = if (0.0..GROUND_BITE_MS).contains(&since) { 1.0 - since / GROUND_BITE_MS } else { 0.0 };
    let dazzle = g.now - g.blind_at;
    let blind_k = if (0.0..GAZE_BLIND_MS).contains(&dazzle) { 1.0 - dazzle / GAZE_BLIND_MS } else { 0.0 };
    let blind = js_round(BLIND_PEAK * blind_k.sqrt() / BLIND_STEP) * BLIND_STEP;
    if !g.inside && !(bite > 0.0) && g.peril.is_none() && !(blind > 0.0) {
        return None;
    }
    let breath = if g.inside {
        GROUND_EDGE_IN[0]
            + (GROUND_EDGE_IN[1] - GROUND_EDGE_IN[0])
                * (0.5 + 0.5 * (g.now / 1000.0 * GROUND_BREATH_HZ * std::f64::consts::PI * 2.0).sin())
    } else {
        0.0
    };
    let t = g.peril.as_ref().map_or(0.0, |p| p.t.clamp(0.0, 1.0));
    let rise = g.peril.as_ref().map_or(0.0, |p| {
        if p.now {
            PERIL_EDGE_NOW
        } else {
            PERIL_EDGE[0] + (PERIL_EDGE[1] - PERIL_EDGE[0]) * t * t
        }
    });
    let edge = breath.max(rise).max(breath + bite * bite * GROUND_EDGE_BITE).clamp(0.0, 1.0);
    let c = (if bite > 0.0 { g.bite_color } else { None })
        .or(g.peril.as_ref().and_then(|p| p.color))
        .or(g.color)
        .or(g.bite_color)
        .unwrap_or([1.0, 0.4, 0.1]);
    let arrow = g
        .peril
        .as_ref()
        .and_then(|p| p.arrow.filter(|a| a.is_finite()))
        .map(|a| js_round(a / PERIL_ARROW_STEP) * PERIL_ARROW_STEP);
    let warn = match (&g.peril, g.inside) {
        (Some(p), _) => Some(p.order.clone().unwrap_or_else(|| peril_words(&p.name))),
        (None, true) => Some(ground_warn(&g.ground)),
        _ => None,
    };
    Some(GroundView {
        edge: js_round(edge / GROUND_EDGE_STEP) * GROUND_EDGE_STEP,
        rgb: c.map(|v| js_round(v.clamp(0.0, 1.0) * 255.0) as u8),
        warn,
        arrow,
        blind,
    })
}

/// `drawGateGround`: the edge's glow, the Gaze's white, the warning at the screen's middle and the arrow toward
/// the blow.
pub fn draw_ground_view(out: &mut Quads, font: &Font, hud: Hud, v: &GroundView) {
    let c = [v.rgb[0] as f64 / 255.0, v.rgb[1] as f64 / 255.0, v.rgb[2] as f64 / 255.0];
    // the vignette as bands that fade inward
    let band = hud.w.min(hud.h) * 0.16;
    // one band per HUD unit so the steps do not show
    let steps = (band / hud.u).ceil().max(1.0) as usize;
    for i in 0..steps {
        let k = 1.0 - i as f64 / steps as f64;
        let col = [c[0], c[1], c[2], v.edge * 0.55 * k * k];
        let d = band * i as f64 / steps as f64;
        let s = band / steps as f64;
        hud.rect(out, d, d, hud.w - 2.0 * d, s, col);
        hud.rect(out, d, hud.h - d - s, hud.w - 2.0 * d, s, col);
        hud.rect(out, d, d + s, s, hud.h - 2.0 * d - 2.0 * s, col);
        hud.rect(out, hud.w - d - s, d + s, s, hud.h - 2.0 * d - 2.0 * s, col);
    }
    if v.blind > 0.0 {
        hud.rect(out, 0.0, 0.0, hud.w, hud.h, [1.0, 1.0, 0.96, v.blind]);
    }
    if let Some(w) = &v.warn {
        hud.text_c(out, font, &w.to_uppercase(), hud.w / 2.0, hud.h * 0.62, 1.2, rgb(c));
    }
    if let Some(deg) = v.arrow {
        let r = hud.css(PERIL_ARROW_R) * 2.0;
        let (s, co) = deg.to_radians().sin_cos();
        let (ax, ay) = (hud.w / 2.0 + r * s, hud.h / 2.0 - r * co);
        // a head of squares that shrink back toward the middle, so it reads as pointing out
        for j in 0..4 {
            let k = hud.css(12.0 - 3.0 * j as f64);
            let back = hud.css(7.0) * j as f64;
            let (px, py) = (ax - back * s, ay + back * co);
            hud.rect(out, px - k / 2.0, py - k / 2.0, k, k, rgb(c));
        }
    }
}

// ── The night's marks card (gateMarksView.js) ────────────────────────────────────────────────────────────────

pub const ASPECT_ELEMENT: [(&str, &str); 4] =
    [("burning", "Fire"), ("rime", "Frost"), ("storm", "Lightning"), ("venom", "Poison")];
pub const MARK_TIPS: [(&str, &str); 13] = [
    ("burning", "Resist fire to blunt his flames and burning ground."),
    ("rime", "Resist frost to blunt his frost and rime."),
    ("storm", "Resist shock to blunt his lightning and scorched ground."),
    ("venom", "Resist poison to blunt his venom and poisoned ground."),
    ("colossal", "Give his Ground Slam a wider berth."),
    ("unyielding", "Save your heaviest blows for when his ward falls."),
    ("vengeful", "Heal before you run low."),
    ("scarring", "Fight clear of the scarred floor."),
    ("grudge", "If you hit hardest, expect him."),
    ("soulhungry", "Keep each other standing."),
    ("favoured", "Keep moving from the first phase."),
    ("echoing", "Move as each meteor lands."),
    ("legion", "Stop the Atronachs. Break the Ward-Bearers."),
];

/// MARK_TIPS[id], "" when it has none.
pub fn mark_tip(id: &str) -> &'static str {
    MARK_TIPS.iter().find(|(k, _)| *k == id).map_or("", |(_, t)| t)
}

/// ASPECT_ELEMENT[id], Fire when unknown.
pub fn aspect_element(id: &str) -> &'static str {
    ASPECT_ELEMENT.iter().find(|(k, _)| *k == id).map_or("Fire", |(_, e)| e)
}

pub const MARKS_CARD_TITLE: &str = "The Warden's Marks";
pub fn marks_card_sub(boss: &str, epithet: &str) -> String {
    format!("{boss} comes {epithet} tonight")
}
pub fn marks_card_element(el: &str) -> String {
    format!("His blows carry {}", el.to_lowercase())
}
pub const MARKS_CARD_ARRIVE_MS: f64 = 9000.0;
pub const MARKS_CARD_FADE_MS: f64 = 700.0;
/// PORTENT_CSS.
pub const PORTENT_RGB: u32 = 0xff5a4a;

/// The card's alpha: whole near the gate (`arrive` false); on arrival, in over 250 ms and out over
/// MARKS_CARD_FADE_MS before MARKS_CARD_ARRIVE_MS, `None` outside it.
pub fn marks_card_alpha(arrive: bool, since: f64, now: f64) -> Option<f64> {
    if !arrive {
        return Some(1.0);
    }
    let age = now - since;
    if !(age >= 0.0) || age >= MARKS_CARD_ARRIVE_MS {
        return None;
    }
    let a = (age / 250.0).min(1.0).min((MARKS_CARD_ARRIVE_MS - age) / MARKS_CARD_FADE_MS);
    Some(js_round(a * 100.0) / 100.0)
}

/// A mark on the card: its sign's name, its line and its tip.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarkRow {
    pub id: String,
    pub name: String,
    pub text: String,
    pub tip: String,
    pub color: Option<[f64; 3]>,
}

/// `marksCardModel`'s answer: the aspect first, then the trials and the night's portents.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarksCard {
    pub alpha: f64,
    pub sub: String,
    pub aspect: MarkRow,
    /// The aspect's element, as its line says it.
    pub element: String,
    pub trials: Vec<MarkRow>,
    pub portents: Vec<MarkRow>,
}

/// `drawGateMarksCard`: the card over the upper middle of the screen.
pub fn draw_marks_card(out: &mut Quads, font: &Font, hud: Hud, m: &MarksCard) {
    let a = m.alpha;
    let w = hud.css(420.0).min(hud.w - hud.css(24.0));
    let x = (hud.w - w) / 2.0;
    let wrap_w = (w - hud.css(40.0)) / hud.u / 0.85;
    let mut lines: Vec<(String, f64, [f64; 4], bool)> = Vec::new();
    let mut add = |row: &MarkRow, color: [f64; 4], extra: Option<String>| {
        lines.push((row.name.to_uppercase(), 0.9, color, true));
        for t in [Some(row.text.clone()), extra, Some(row.tip.clone())].into_iter().flatten().filter(|t| !t.is_empty())
        {
            for l in dfo_ui::text::wrap_text(&font.fnt, &t, wrap_w) {
                lines.push((l, 0.85, hex(BAR_SUB, a), false));
            }
        }
    };
    let aspect_c = m.aspect.color.map_or(hex(GATE_RING_CSS, a), |c| fade(rgb(c), a));
    add(&m.aspect, aspect_c, Some(marks_card_element(&m.element)));
    for t in &m.trials {
        add(t, hex(BAR_TEXT, a), None);
    }
    for p in &m.portents {
        add(p, hex(PORTENT_RGB, a), None);
    }
    let lh = |s: f64| hud.line_h(font, s) + hud.u;
    let h = hud.css(16.0) + lh(1.2) + lh(0.85) + hud.css(6.0) + lines.iter().map(|l| lh(l.1)).sum::<f64>();
    let mut y = hud.h * 0.16;
    hud.rect(out, x, y, w, h, [16.0 / 255.0, 6.0 / 255.0, 4.0 / 255.0, 0.9 * a]);
    hud.frame(out, [x, y, w, h], 1.0, [1.0, 120.0 / 255.0, 60.0 / 255.0, 0.5 * a]);
    y += hud.css(8.0);
    hud.text_c(out, font, &MARKS_CARD_TITLE.to_uppercase(), hud.w / 2.0, y, 1.2, hex(GATE_RING_CSS, a));
    y += lh(1.2);
    hud.text_c(out, font, &hud.fit(font, &m.sub, 0.85, w - 8.0), hud.w / 2.0, y, 0.85, hex(BAR_SUB, a));
    y += lh(0.85) + hud.css(6.0);
    for (t, s, c, head) in lines {
        let lx = x + hud.css(14.0);
        if head {
            mark_icon(out, font, hud, lx, y, &t, c);
            hud.text(out, font, &t, lx + hud.css(17.0), y, s, c);
        } else {
            hud.text(out, font, &t, lx + hud.css(17.0), y, s, c);
        }
        y += lh(s);
    }
}

// ── The title card (gateTitleCard.js) ────────────────────────────────────────────────────────────────────────

pub const TITLE_IN_MS: f64 = 300.0;
pub const TITLE_OUT_MS: f64 = 600.0;
pub const TITLE_HOLD_MS: f64 = 2600.0;

/// A fight's beat: when it shows, until when, and its three lines.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Beat {
    pub kind: String,
    pub at: f64,
    pub until: f64,
    pub kicker: String,
    pub main: String,
    pub sub: String,
    pub color: Option<[f64; 3]>,
}

/// `titleCardModel`'s answer.
#[derive(Debug, Clone, PartialEq)]
pub struct TitleCard {
    pub key: String,
    pub kicker: String,
    pub main: String,
    pub sub: String,
    pub color: Option<[f64; 3]>,
    pub alpha: f64,
    pub fresh: bool,
}

/// `titleCardModel`: the card while `now` is inside its beat, fading in and out, or `None`.
pub fn title_card_model(beat: &Beat, now: f64) -> Option<TitleCard> {
    if !(now >= beat.at) || !(now < beat.until) || beat.main.is_empty() {
        return None;
    }
    let a = ((now - beat.at) / TITLE_IN_MS).min((beat.until - now) / TITLE_OUT_MS).clamp(0.0, 1.0);
    Some(TitleCard {
        key: format!("{}@{}:{}", beat.kind, beat.at, beat.main),
        kicker: beat.kicker.clone(),
        main: beat.main.clone(),
        sub: beat.sub.clone(),
        color: beat.color,
        alpha: js_round(a * 20.0) / 20.0,
        fresh: now - beat.at < 450.0,
    })
}

/// `drawGateTitleCard`: kicker, main line, a rule and the sub over the upper middle.
pub fn draw_title_card(out: &mut Quads, font: &Font, hud: Hud, c: &TitleCard) {
    let a = c.alpha;
    let mut y = hud.h * 0.22;
    if !c.kicker.is_empty() {
        hud.text_c(out, font, &c.kicker.to_uppercase(), hud.w / 2.0, y, 1.0, hex(BAR_SUB, a));
        y += hud.line_h(font, 1.0) + hud.u * 2.0;
    }
    let main_c = c.color.map_or(hex(0xf6ead2, a), |col| fade(rgb(col), a));
    let main = hud.fit(font, &c.main.to_uppercase(), 2.4, hud.w - 16.0);
    hud.text_c(out, font, &main, hud.w / 2.0, y, 2.4, main_c);
    y += hud.line_h(font, 2.4) + hud.u * 2.0;
    let rw = hud.text_w(font, &main, 2.4).min(hud.w * 0.5);
    hud.rect(out, (hud.w - rw) / 2.0, y, rw, hud.u, hex(GATE_RING_CSS, 0.8 * a));
    y += hud.u * 3.0;
    if !c.sub.is_empty() {
        hud.text_c(out, font, &hud.fit(font, &c.sub, 1.0, hud.w - 16.0), hud.w / 2.0, y, 1.0, hex(BAR_TEXT, a));
    }
}

// ── The veil's label (gateVeil.js's page layer) ──────────────────────────────────────────────────────────────

/// VEIL_EG_LABEL_CSS's colour.
pub const VEIL_LABEL_RGB: u32 = 0xe8c473;
/// The veil's cover share past which the hall's label shows ([`draw_veil_label`]).
pub const VEIL_CENTRE_MAX: f64 = 0.6;

/// `labelShow`: an Elite Breach's hall name centred over the veil at the veil's cover `k` (0 hides it). The veil
/// itself is the render crate's pass; this is only its page text.
pub fn draw_veil_label(out: &mut Quads, font: &Font, hud: Hud, label: &str, k: f64) {
    if !(k > 0.0) || label.is_empty() {
        return;
    }
    let a = js_round(k.min(1.0) * 100.0) / 100.0;
    let s = 2.0;
    let y = hud.h / 2.0 - hud.line_h(font, s) * 0.6;
    hud.text_c(out, font, &label.to_uppercase(), hud.w / 2.0, y, s, hex(VEIL_LABEL_RGB, a));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_take_commas_and_shares_round() {
        assert_eq!(chart_number(1234567.4), "1,234,567");
        assert_eq!(chart_number(-5.0), "0");
        assert_eq!(chart_number(999.5), "1,000");
        assert_eq!(chart_share(1.0, 200.0), "<1%");
        assert_eq!(chart_share(50.0, 200.0), "25%");
        assert_eq!(chart_share(0.0, 200.0), "0%");
    }

    #[test]
    fn the_chart_waits_then_shows_then_goes() {
        let dm = vec![DmRow { n: "A".into(), d: 10.0, ..DmRow::default() }];
        assert!(damage_chart_model(&dm, None, "W", None, 0.0, 1000.0, "Crystals").is_none());
        assert!(damage_chart_model(&dm, None, "W", None, 0.0, 2000.0, "Crystals").is_some());
        assert!(damage_chart_model(&dm, None, "W", None, 0.0, 61_500.0, "Crystals").is_none());
    }

    #[test]
    fn a_ring_band_is_one_texel_wide() {
        let t = gate_ring_texels(&GateRing { cx: 10.0, cy: 10.0, r: 4.0 }, 0, 0, 20, 20);
        assert!(t.contains(&(13, 9)));
        assert!(!t.contains(&(10, 10)));
    }

    #[test]
    fn a_half_kneels_before_its_ward() {
        let h = HalfIn { kneels: 1, stun_until: 2500.0, shield_until: 5000.0, alone: true };
        assert_eq!(half_state(&h, 0.0), "Kneels - 3s");
        assert_eq!(half_state(&h, 3000.0), "Warded");
        assert_eq!(half_state(&h, 6000.0), "Alone");
    }
}
