//! src/render/iliacCardFaces.js: the faces of Iliac Hand. The frame in its tier's colour, the frame's window in its
//! kind's shape, the emblem large in the window, the cost in a magicka gem, the power in a shield, the name in a
//! banner, the rules beneath. Every measure is in u = h / 100, so one painter serves the grid's tile, the large view
//! and a card held up to read. A card h <= [`ILIAC_TILE_MAX_H`] is a tile: no rules, no flavor, a larger picture.
//!
//! The tier colours are the loot's (dfo_loot::rarity), read, never copied.

use super::glyph::{play, Step};
use super::glyphs::GLYPHS;
use super::house::STOCK;
use crate::gambit_draw::canvas::Ctx;
use crate::makers::js::{cos, sin, PI};
use dfo_loot::rarity::rarity;

/// The card's shape, width over height.
pub const ILIAC_CARD_ASPECT: f64 = 0.7;
/// The magicka gem's blue and the power shield's war-red.
pub const COST_GEM: &str = "#2456c8";
const COST_GEM_LIGHT: &str = "#7da6f2";
pub const POWER_SHIELD: &str = "#8e2a1c";
const FRAME_DARK: &str = "#2a2118";
/// A picture's rim: the house stock's warm bronze, no tier's colour (a unit of The King's Gambit has no rarity).
const PICTURE_RIM: &str = "#8a7454";
const GOLD: &str = "#c9a24a";
const GOLD_DARK: &str = "#8a6a24";
const TEXT_INK: &str = "#2a2018";
const FLAVOR_INK: &str = "#6a5a40";
const TEXT_BOX: &str = "#fbf6e6";
const GLOW_CORE: &str = "#ffffff";
const BACK_FIELD: &str = "#16384a";
const TAU: f64 = PI * 2.0;
const FACE: &str = "px Georgia, serif";

/// A card's art window by kind: its shape, its ground, its emblem's ink, whether it has a cost gem and a power shield.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KindArt {
    pub window: &'static str,
    pub ground: &'static str,
    pub ink: &'static str,
    pub cost: bool,
    pub power: bool,
}

/// KIND_ART.
pub fn kind_art(kind: &str) -> Option<&'static KindArt> {
    const U: KindArt = KindArt { window: "square", ground: "#d6c79f", ink: "#3b2a18", cost: true, power: true };
    const S: KindArt = KindArt { window: "rounded", ground: "#c6d4ea", ink: "#1f2d58", cost: true, power: false };
    const P: KindArt = KindArt { window: "arch", ground: "#3a1d42", ink: "#e6c66a", cost: true, power: true };
    const L: KindArt = KindArt { window: "landscape", ground: "#bccfa6", ink: "#2c3a22", cost: false, power: false };
    match kind {
        "unit" => Some(&U),
        "spell" => Some(&S),
        "prince" => Some(&P),
        "location" => Some(&L),
        _ => None,
    }
}

/// The frame by tier: the rim's width in u, the studs set in it, a second rule, the inner glow line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TierFrame {
    pub band: f64,
    pub studs: usize,
    pub double: bool,
    pub glow: bool,
}

/// TIER_FRAMES.
pub fn tier_frame(tier: &str) -> Option<TierFrame> {
    let f = |band, studs, double, glow| Some(TierFrame { band, studs, double, glow });
    match tier {
        "common" => f(1.4, 0, false, false),
        "magic" => f(1.8, 0, false, false),
        "rare" => f(2.2, 4, false, false),
        "legendary" => f(2.6, 8, true, false),
        "aetheric" => f(2.8, 8, true, true),
        "artifact" => f(3.0, 8, true, true),
        "gilded" => f(3.2, 8, true, true),
        _ => None,
    }
}

/// EMBLEM_KEYS in their order.
pub fn emblem_keys() -> impl Iterator<Item = &'static str> {
    GLYPHS.iter().map(|g| g.0)
}

fn glyph(key: &str) -> Option<&'static [Step]> {
    GLYPHS.iter().find(|g| g.0 == key).map(|g| g.1)
}

/// EMBLEM_PAINTERS[key]: the emblem `size` across, centred on (cx, cy), in `ink`. False for an unknown key.
pub fn paint_emblem(ctx: &mut Ctx, key: &str, cx: f64, cy: f64, size: f64, ink: &str) -> bool {
    let Some(steps) = glyph(key) else { return false };
    ctx.save();
    ctx.translate(cx, cy);
    ctx.scale(size, size);
    ctx.fill_style(ink);
    ctx.stroke_style(ink);
    ctx.line_cap("round");
    ctx.line_join("round");
    ctx.begin_path();
    play(ctx, steps);
    ctx.restore();
    true
}

/// The emblem a card without a known one is drawn with, by kind.
fn kind_emblem(kind: &str) -> &'static str {
    match kind {
        "spell" => "shock",
        "prince" => "daedric",
        "location" => "city",
        _ => "warrior",
    }
}

/// CARD_BREAK: white space, but never a no-break space (U+00A0, U+2007, U+202F).
fn is_break(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

/// wrapCardText: `text` in lines no wider than `limit(line index)` by the context's measure at its font. Words go whole
/// where they fit, a word wider than the line is broken by letters, a newline always breaks.
pub fn wrap_card_text(ctx: &Ctx, text: &str, limit: &dyn Fn(usize) -> f64) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for para in text.split('\n') {
        let words: Vec<&str> = para.split(is_break).filter(|w| !w.is_empty()).collect();
        let mut cur = String::new();
        for word in &words {
            let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
            if ctx.measure_text(&next) <= limit(lines.len()) {
                cur = next;
                continue;
            }
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
            }
            if ctx.measure_text(word) <= limit(lines.len()) {
                cur = word.to_string();
                continue;
            }
            let mut piece = String::new();
            for ch in word.chars() {
                if !piece.is_empty() && ctx.measure_text(&format!("{piece}{ch}")) > limit(lines.len()) {
                    lines.push(std::mem::take(&mut piece));
                }
                piece.push(ch);
            }
            cur = piece;
        }
        if !cur.is_empty() || words.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

/// Shrink a font from `px` until `text` fits `max_w`, down to `min_px`; the size set.
fn fit_font(ctx: &mut Ctx, text: &str, max_w: f64, px: f64, min_px: f64, style: &str) -> f64 {
    let mut p = px;
    ctx.font(&format!("{style}{p}{FACE}"));
    while p > min_px && ctx.measure_text(text) > max_w {
        p = min_px.max(p * 0.9);
        ctx.font(&format!("{style}{p}{FACE}"));
    }
    p
}

/// The name's lines at the font now set: one line, or the two that split its words most evenly.
fn name_split(ctx: &Ctx, text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut best: Option<(f64, Vec<String>)> = None;
    for k in 1..words.len() {
        let pair = vec![words[..k].join(" "), words[k..].join(" ")];
        let m = ctx.measure_text(&pair[0]).max(ctx.measure_text(&pair[1]));
        if best.as_ref().is_none_or(|b| m < b.0) {
            best = Some((m, pair));
        }
    }
    best.map_or_else(|| vec![text.to_string()], |b| b.1)
}

/// A box: x, y, w, h.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The name's sizes: one line from `one` down to `one_min`, two from `two` down to `two_min`, by `step`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NameFont {
    pub one: f64,
    pub one_min: f64,
    pub two: f64,
    pub two_min: f64,
    pub step: f64,
    pub lh: f64,
}

/// The gem's centre and radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gem {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

/// The shield's centre and half sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shield {
    pub x: f64,
    pub y: f64,
    pub hw: f64,
    pub hh: f64,
}

/// The rim's middle, width and inner edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rim {
    pub mid: f64,
    pub width: f64,
    pub inner: f64,
}

/// The emblem's centre and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emblem {
    pub cx: f64,
    pub cy: f64,
    pub size: f64,
}

/// iliacLayout: where a card's parts sit at w x h.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub u: f64,
    pub p: f64,
    pub tile: bool,
    pub frame: TierFrame,
    pub art: &'static KindArt,
    pub rim: Rim,
    pub studs: Vec<[f64; 2]>,
    pub stud_r: f64,
    pub win: Rect,
    pub emblem: Emblem,
    pub banner: Option<Rect>,
    pub notch: f64,
    pub name_box: Option<Rect>,
    pub name_font: NameFont,
    pub text_box: Option<Rect>,
    pub gem: Option<Gem>,
    pub shield: Option<Shield>,
    pub shape: &'static str,
}

/// TILE MODE: a card this tall or less paints no rules and no flavor.
pub const ILIAC_TILE_MAX_H: f64 = 140.0;
/// The dark keyline between every rim and the panel, in u.
const KEYLINE: f64 = 1.3;

/// iliacLayout. `picture`: the art window alone in the panel (The King's Gambit's units).
pub fn iliac_layout(kind: &str, tier: &str, w: f64, h: f64, picture: bool) -> Layout {
    let u = h / 100.0;
    let art = kind_art(kind).unwrap_or_else(|| kind_art("unit").unwrap());
    let frame = tier_frame(tier).unwrap_or_else(|| tier_frame("common").unwrap());
    let tile = h <= ILIAC_TILE_MAX_H;
    let rim_in = (1.0 + frame.band) * u;
    let p = rim_in + KEYLINE * u;
    let inner_w = w - 2.0 * p;
    let mid = (1.0 + frame.band / 2.0) * u;
    let rim = Rim { mid, width: frame.band * u, inner: rim_in };
    let stud_r = (frame.band * 0.7 + 0.8) * u;
    let studs: Vec<[f64; 2]> = [
        [mid, mid],
        [w - mid, mid],
        [mid, h - mid],
        [w - mid, h - mid],
        [w / 2.0, mid],
        [w / 2.0, h - mid],
        [mid, h / 2.0],
        [w - mid, h / 2.0],
    ][..frame.studs]
        .to_vec();
    let landscape = art.window == "landscape";
    let banner;
    let win;
    let mut text_box = None;
    let mut gem = None;
    let mut shield = None;
    if tile {
        let bh = 18.0 * u;
        let b = Rect {
            x: p + 0.8 * u,
            y: if landscape { p + 1.2 * u } else { h - p - 1.2 * u - bh },
            w: inner_w - 1.6 * u,
            h: bh,
        };
        let wy = if landscape { b.y + bh + 1.4 * u } else { p + 1.2 * u };
        let bottom = if landscape { h - p - 1.2 * u } else { b.y - 1.4 * u };
        win = Rect { x: p + 1.2 * u, y: wy, w: inner_w - 2.4 * u, h: bottom - wy };
        if art.cost {
            let r = 8.0 * u;
            gem = Some(Gem { x: p + 0.87 * r + 0.6 * u, y: p + r + 0.6 * u, r });
        }
        if art.power {
            let (hw, hh) = (7.0 * u, 8.0 * u);
            shield = Some(Shield { x: w - p - 1.2 * u - hw, y: b.y - 0.8 * u - hh, hw, hh });
        }
        banner = b;
    } else {
        let b = if landscape {
            Rect { x: p + 1.0 * u, y: p + 1.2 * u, w: inner_w - 2.0 * u, h: 10.0 * u }
        } else {
            Rect { x: p + 1.0 * u, y: 57.5 * u, w: inner_w - 2.0 * u, h: 10.0 * u }
        };
        win = if landscape {
            Rect { x: p + 1.5 * u, y: b.y + b.h + 2.5 * u, w: inner_w - 3.0 * u, h: 36.0 * u }
        } else if art.window == "square" {
            let s = (43.0 * u).min(inner_w - 4.0 * u);
            Rect { x: (w - s) / 2.0, y: 13.0 * u, w: s, h: s }
        } else {
            Rect { x: p + 2.0 * u, y: 13.0 * u, w: inner_w - 4.0 * u, h: 43.0 * u }
        };
        let by = if landscape { win.y + win.h + 3.0 * u } else { 68.5 * u };
        text_box = Some(Rect { x: p + 2.0 * u, y: by, w: inner_w - 4.0 * u, h: h - p - 1.6 * u - by });
        if art.cost {
            let r = 6.2 * u;
            gem = Some(Gem { x: p + 0.87 * r + 1.2 * u, y: p + r + 1.0 * u, r });
        }
        if art.power {
            let (hw, hh) = (5.5 * u, 6.5 * u);
            shield = Some(Shield { x: w - p - 1.8 * u - hw, y: h - p - 1.6 * u - hh, hw, hh });
        }
        banner = b;
    }
    let (notch, name_margin) = (2.2 * u, 1.0 * u);
    let name_box = Rect {
        x: banner.x + notch + name_margin,
        y: banner.y,
        w: banner.w - 2.0 * notch - 2.0 * name_margin,
        h: banner.h,
    };
    let name_font = if tile {
        NameFont { one: 8.6 * u, one_min: 7.6 * u, two: 7.6 * u, two_min: 7.2 * u, step: 0.2 * u, lh: 1.02 }
    } else {
        NameFont { one: 5.8 * u, one_min: 4.6 * u, two: 4.2 * u, two_min: 3.4 * u, step: 0.2 * u, lh: 1.05 }
    };
    let mut emblem = Emblem {
        cx: win.x + win.w / 2.0,
        cy: win.y + win.h / 2.0 + if art.window == "arch" { win.h * 0.06 } else { 0.0 },
        size: win.w.min(win.h)
            * if landscape {
                0.86
            } else if tile {
                0.8
            } else {
                0.78
            },
    };
    if tile && art.window == "arch" {
        emblem.cy = win.y + win.h * 0.56;
    }
    let mut l = Layout {
        u,
        p,
        tile,
        frame,
        art,
        rim,
        studs,
        stud_r,
        win,
        emblem,
        banner: Some(banner),
        notch,
        name_box: Some(name_box),
        name_font,
        text_box,
        gem,
        shield,
        shape: art.window,
    };
    if picture {
        let pw = Rect { x: p + 1.2 * u, y: p + 1.2 * u, w: inner_w - 2.4 * u, h: h - 2.0 * p - 2.4 * u };
        l.win = pw;
        l.emblem = Emblem { cx: pw.x + pw.w / 2.0, cy: pw.y + pw.h / 2.0, size: pw.w.min(pw.h) * 0.8 };
        l.banner = None;
        l.name_box = None;
        l.text_box = None;
        l.gem = None;
        l.shield = None;
    }
    l
}

fn poly(ctx: &mut Ctx, pts: &[[f64; 2]]) {
    ctx.move_to(pts[0][0], pts[0][1]);
    for p in &pts[1..] {
        ctx.line_to(p[0], p[1]);
    }
    ctx.close_path();
}

/// A rectangle with its corners rounded `r`, as one sub-path.
fn round_rect(ctx: &mut Ctx, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let k = r.min(w / 2.0).min(h / 2.0);
    ctx.move_to(x + k, y);
    ctx.line_to(x + w - k, y);
    ctx.quad_to(x + w, y, x + w, y + k);
    ctx.line_to(x + w, y + h - k);
    ctx.quad_to(x + w, y + h, x + w - k, y + h);
    ctx.line_to(x + k, y + h);
    ctx.quad_to(x, y + h, x, y + h - k);
    ctx.line_to(x, y + k);
    ctx.quad_to(x, y, x + k, y);
    ctx.close_path();
}

fn window_path(ctx: &mut Ctx, l: &Layout) {
    let Rect { x, y, w, h } = l.win;
    let u = l.u;
    match l.shape {
        "rounded" => round_rect(ctx, x, y, w, h, 7.0 * u),
        "arch" => {
            let shoulder = y + (h * 0.4).min(w * 0.55);
            ctx.move_to(x, y + h);
            ctx.line_to(x, shoulder);
            ctx.quad_to(x, y + (shoulder - y) * 0.25, x + w / 2.0, y);
            ctx.quad_to(x + w, y + (shoulder - y) * 0.25, x + w, shoulder);
            ctx.line_to(x + w, y + h);
            ctx.close_path();
        }
        _ => round_rect(ctx, x, y, w, h, 0.8 * u),
    }
}

fn stud(ctx: &mut Ctx, x: f64, y: f64, r: f64, colour: &str, u: f64) {
    ctx.fill_style(colour);
    ctx.stroke_style(FRAME_DARK);
    ctx.line_width(0.4 * u);
    ctx.begin_path();
    poly(ctx, &[[x, y - r], [x + r, y], [x, y + r], [x - r, y]]);
    ctx.fill();
    ctx.stroke();
}

fn paint_frame(ctx: &mut Ctx, l: &Layout, colour: &str, w: f64, h: f64) {
    let (u, p, frame, rim) = (l.u, l.p, l.frame, l.rim);
    let r = 4.0 * u;
    ctx.fill_style(FRAME_DARK);
    ctx.begin_path();
    round_rect(ctx, 0.0, 0.0, w, h, r);
    ctx.fill();
    ctx.stroke_style(colour);
    ctx.line_width(rim.width);
    ctx.begin_path();
    round_rect(ctx, rim.mid, rim.mid, w - 2.0 * rim.mid, h - 2.0 * rim.mid, r - rim.mid / 2.0);
    ctx.stroke();
    if frame.glow {
        ctx.stroke_style(GLOW_CORE);
        ctx.line_width(0.35 * u);
        ctx.stroke();
    }
    ctx.fill_style(STOCK);
    ctx.begin_path();
    round_rect(ctx, p, p, w - 2.0 * p, h - 2.0 * p, 2.5 * u);
    ctx.fill();
    if frame.glow {
        ctx.save();
        ctx.global_alpha(0.55);
        ctx.stroke_style(colour);
        ctx.line_width(2.4 * u);
        ctx.begin_path();
        round_rect(ctx, p, p, w - 2.0 * p, h - 2.0 * p, 2.5 * u);
        ctx.stroke();
        ctx.restore();
    }
    if frame.double {
        ctx.begin_path();
        round_rect(ctx, p + 1.1 * u, p + 1.1 * u, w - 2.0 * p - 2.2 * u, h - 2.0 * p - 2.2 * u, 2.0 * u);
        ctx.stroke_style(FRAME_DARK);
        ctx.line_width(0.9 * u);
        ctx.stroke();
        ctx.stroke_style(colour);
        ctx.line_width(0.5 * u);
        ctx.stroke();
    }
    for &[x, y] in &l.studs {
        stud(ctx, x, y, l.stud_r, colour, u);
    }
}

fn paint_art(ctx: &mut Ctx, l: &Layout, emblem: &str, colour: &str) {
    let (u, win, art) = (l.u, l.win, l.art);
    let Emblem { cx, cy, size } = l.emblem;
    ctx.save();
    ctx.begin_path();
    window_path(ctx, l);
    ctx.clip();
    ctx.fill_style(art.ground);
    ctx.fill_rect(win.x, win.y, win.w, win.h);
    if l.shape == "landscape" {
        ctx.fill_style("rgba(0,0,0,0.08)");
        ctx.fill_rect(win.x, win.y + win.h * 0.68, win.w, win.h * 0.32);
    }
    ctx.fill_style(if l.shape == "arch" { "rgba(230,198,106,0.16)" } else { "rgba(255,255,255,0.24)" });
    ctx.begin_path();
    ctx.arc(cx, cy, size * 0.6, 0.0, TAU);
    ctx.fill();
    paint_emblem(ctx, emblem, cx, cy, size, art.ink);
    ctx.restore();
    ctx.stroke_style(FRAME_DARK);
    ctx.line_width(1.1 * u);
    ctx.begin_path();
    window_path(ctx, l);
    ctx.stroke();
    ctx.stroke_style(colour);
    ctx.line_width(0.5 * u);
    ctx.stroke();
    if l.frame.glow {
        ctx.stroke_style(GLOW_CORE);
        ctx.line_width(0.25 * u);
        ctx.stroke();
    }
}

/// fitName: one line from the largest size down, then the most even two lines; at the floor a line still too wide is
/// drawn condensed to the banner's inner width.
fn fit_name(ctx: &mut Ctx, text: &str, l: &Layout) -> (f64, Vec<String>) {
    let (nb, f) = (l.name_box.expect("a banner"), l.name_font);
    let set = |ctx: &mut Ctx, px: f64| ctx.font(&format!("bold {px}{FACE}"));
    let mut px = f.one;
    while px >= f.one_min - 1e-9 {
        set(ctx, px);
        if ctx.measure_text(text) <= nb.w {
            return (px, vec![text.to_string()]);
        }
        px -= f.step;
    }
    let mut px = f.two;
    while px >= f.two_min - 1e-9 {
        set(ctx, px);
        let lines = name_split(ctx, text);
        if lines.iter().all(|t| ctx.measure_text(t) <= nb.w) {
            return (px, lines);
        }
        px -= f.step;
    }
    set(ctx, f.two_min);
    (f.two_min, name_split(ctx, text))
}

fn paint_banner(ctx: &mut Ctx, l: &Layout, name: &str, colour: &str) {
    let (u, b, n, nb) = (l.u, l.banner.expect("a banner"), l.notch, l.name_box.expect("a banner"));
    ctx.fill_style(colour);
    ctx.stroke_style(FRAME_DARK);
    ctx.line_width(0.6 * u);
    ctx.begin_path();
    poly(
        ctx,
        &[
            [b.x, b.y],
            [b.x + b.w, b.y],
            [b.x + b.w - n, b.y + b.h / 2.0],
            [b.x + b.w, b.y + b.h],
            [b.x, b.y + b.h],
            [b.x + n, b.y + b.h / 2.0],
        ],
    );
    ctx.fill();
    ctx.stroke();
    let (px, lines) = fit_name(ctx, name, l);
    ctx.fill_style(TEXT_INK);
    ctx.text_align("center");
    ctx.text_baseline("middle");
    let lh = px * l.name_font.lh;
    let y0 = b.y + b.h / 2.0 + 0.03 * px - ((lines.len() as f64 - 1.0) * lh) / 2.0;
    for (i, t) in lines.iter().enumerate() {
        let y = y0 + i as f64 * lh;
        if ctx.measure_text(t) > nb.w {
            ctx.fill_text_max(t, nb.x + nb.w / 2.0, y, nb.w);
        } else {
            ctx.fill_text(t, nb.x + nb.w / 2.0, y);
        }
    }
}

/// Where a text line at `y` (`lh` tall) may run: the box's width, or left of the power shield beside it.
fn text_span(l: &Layout, y: f64, lh: f64) -> (f64, f64) {
    let (u, bx) = (l.u, l.text_box.expect("a text box"));
    let pad = 1.4 * u;
    let (left, right) = (bx.x + pad, bx.x + bx.w - pad);
    if let Some(s) = l.shield {
        if y + lh > s.y - s.hh - 0.6 * u {
            return (left, right.min(s.x - s.hw - 0.8 * u));
        }
    }
    (left, right)
}

fn wrap_at(ctx: &Ctx, l: &Layout, text: &str, y0: f64, lh: f64) -> Vec<String> {
    wrap_card_text(ctx, text, &|i| {
        let (a, b) = text_span(l, y0 + i as f64 * lh, lh);
        b - a
    })
}

struct Flavor {
    fpx: f64,
    flh: f64,
    lines: Vec<String>,
    y0: f64,
}

fn paint_text(ctx: &mut Ctx, l: &Layout, text: &str, flavor: &str) {
    let (u, bx) = (l.u, l.text_box.expect("a text box"));
    ctx.fill_style(TEXT_BOX);
    ctx.stroke_style(FRAME_DARK);
    ctx.line_width(0.4 * u);
    ctx.begin_path();
    round_rect(ctx, bx.x, bx.y, bx.w, bx.h, 1.5 * u);
    ctx.fill();
    ctx.stroke();
    let pad = 1.4 * u;
    let (top, bottom, gap) = (bx.y + pad, bx.y + bx.h - pad * 0.6, 0.8 * u);
    let rules_at = |ctx: &mut Ctx, px: f64| {
        ctx.font(&format!("{px}{FACE}"));
        wrap_at(ctx, l, text, top, px * 1.15)
    };
    let flavor_at = |ctx: &mut Ctx, fpx: f64, above: f64| -> Option<Flavor> {
        ctx.font(&format!("italic {fpx}{FACE}"));
        let flh = fpx * 1.15;
        for k in 1..=8 {
            let y0 = bottom - k as f64 * flh;
            if y0 < above + gap {
                return None;
            }
            let fl = wrap_at(ctx, l, flavor, y0, flh);
            if fl.len() <= k {
                return Some(Flavor { fpx, flh, lines: fl, y0 });
            }
        }
        None
    };
    let mut pick: Option<(f64, Vec<String>, Option<Flavor>)> = None;
    let mut alone: Option<(f64, Vec<String>)> = None;
    let mut px = 5.2 * u;
    while px >= 3.6 * u - 1e-9 {
        let lines = rules_at(ctx, px);
        let end = top + lines.len() as f64 * px * 1.15;
        if end > bottom {
            px -= 0.2 * u;
            continue;
        }
        if alone.is_none() {
            alone = Some((px, lines.clone()));
        }
        if flavor.is_empty() || px < 3.8 * u - 1e-9 {
            break;
        }
        let mut fpx = (px * 0.9).min(4.6 * u);
        while fpx >= 3.0 * u - 1e-9 {
            if let Some(f) = flavor_at(ctx, fpx, end) {
                pick = Some((px, lines.clone(), Some(f)));
                break;
            }
            fpx -= 0.2 * u;
        }
        if pick.is_some() {
            break;
        }
        px -= 0.2 * u;
    }
    let (px, lines, f) = match (pick, alone) {
        (Some(p), _) => p,
        (None, Some((px, lines))) => (px, lines, None),
        (None, None) => {
            // the rules will not fit at their least: as many lines as there is room for, the last cut short
            let px = 3.6 * u;
            let lh = px * 1.15;
            let room = 0f64.max(((bottom - top) / lh).floor()) as usize;
            let mut lines = rules_at(ctx, px);
            if lines.len() > room {
                lines.truncate(room);
                if room > 0 {
                    let (a, b) = text_span(l, top + (room as f64 - 1.0) * lh, lh);
                    let mut last: Vec<u16> = lines[room - 1].encode_utf16().collect();
                    while !last.is_empty() && ctx.measure_text(&format!("{}…", String::from_utf16_lossy(&last))) > b - a
                    {
                        last.pop();
                    }
                    lines[room - 1] = format!("{}…", String::from_utf16_lossy(&last));
                }
            }
            (px, lines, None)
        }
    };
    ctx.text_align("center");
    ctx.text_baseline("top");
    ctx.font(&format!("{px}{FACE}"));
    ctx.fill_style(TEXT_INK);
    let lh = px * 1.15;
    for (i, t) in lines.iter().enumerate() {
        let y = top + i as f64 * lh;
        let (a, b) = text_span(l, y, lh);
        ctx.fill_text(t, (a + b) / 2.0, y);
    }
    let Some(f) = f else { return };
    ctx.font(&format!("italic {}{FACE}", f.fpx));
    ctx.fill_style(FLAVOR_INK);
    for (i, t) in f.lines.iter().enumerate() {
        let y = f.y0 + i as f64 * f.flh;
        let (a, b) = text_span(l, y, f.flh);
        ctx.fill_text(t, (a + b) / 2.0, y);
    }
}

fn paint_gem(ctx: &mut Ctx, l: &Layout, cost: i64) {
    let (u, g) = (l.u, l.gem.expect("a gem"));
    let pts: Vec<[f64; 2]> = (0..6)
        .map(|k| {
            let a = -PI / 2.0 + (k as f64 * PI) / 3.0;
            [g.x + cos(a) * g.r, g.y + sin(a) * g.r]
        })
        .collect();
    ctx.fill_style(COST_GEM);
    ctx.begin_path();
    poly(ctx, &pts);
    ctx.fill();
    ctx.fill_style(COST_GEM_LIGHT);
    ctx.begin_path();
    poly(ctx, &[pts[5], pts[0], pts[1], [g.x, g.y - g.r * 0.62]]);
    ctx.fill();
    ctx.stroke_style(FRAME_DARK);
    ctx.line_width(0.6 * u);
    ctx.begin_path();
    poly(ctx, &pts);
    ctx.stroke();
    let t = cost.to_string();
    ctx.fill_style(GLOW_CORE);
    ctx.text_align("center");
    ctx.text_baseline("middle");
    fit_font(ctx, &t, g.r * 1.3, g.r * 1.05, g.r * 0.6, "bold ");
    ctx.fill_text(&t, g.x, g.y + g.r * 0.16);
}

fn paint_shield(ctx: &mut Ctx, l: &Layout, power: i64) {
    let (u, s) = (l.u, l.shield.expect("a shield"));
    let top = s.y - s.hh;
    ctx.fill_style(POWER_SHIELD);
    ctx.stroke_style(GOLD);
    ctx.line_width(0.7 * u);
    ctx.begin_path();
    ctx.move_to(s.x - s.hw, top);
    ctx.line_to(s.x + s.hw, top);
    ctx.line_to(s.x + s.hw, s.y);
    ctx.quad_to(s.x + s.hw, s.y + s.hh * 0.7, s.x, s.y + s.hh);
    ctx.quad_to(s.x - s.hw, s.y + s.hh * 0.7, s.x - s.hw, s.y);
    ctx.close_path();
    ctx.fill();
    ctx.stroke();
    let t = power.to_string();
    ctx.fill_style(GLOW_CORE);
    ctx.text_align("center");
    ctx.text_baseline("middle");
    fit_font(ctx, &t, s.hw * 1.5, s.hh * 1.05, s.hh * 0.5, "bold ");
    ctx.fill_text(&t, s.x, s.y - s.hh * 0.12);
}

/// A card as the face painter reads it (net/iliac/iliacCards.js's fields).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IliacCard<'a> {
    pub name: &'a str,
    pub kind: &'a str,
    pub cost: i64,
    /// None paints 0, as the JS's `power ?? 0`.
    pub power: Option<i64>,
    pub tier: &'a str,
    pub emblem: &'a str,
}

impl<'a> From<&'a dfo_realm::iliac::cards::Card> for IliacCard<'a> {
    fn from(c: &'a dfo_realm::iliac::cards::Card) -> Self {
        IliacCard { name: &c.name, kind: &c.kind, cost: c.cost, power: Some(c.power), tier: &c.tier, emblem: &c.emblem }
    }
}

/// paintIliacCard, filling (0, 0)-(w, h). `words` are the rules and the flavor the full face writes (the JS's default
/// is iliacCardWords.js cardWords, not ported: a caller hands the words, or a tile, which writes none). `picture`: the
/// card's picture alone, in a frame with no tier's colour.
pub fn paint_iliac_card(ctx: &mut Ctx, card: &IliacCard, w: f64, h: f64, words: (&str, &str), picture: bool) {
    let kind = if kind_art(card.kind).is_some() { card.kind } else { "unit" };
    let tier_colour = if picture { None } else { rarity(card.tier) };
    let tier = if tier_colour.is_some() { card.tier } else { "common" };
    let colour = match (picture, tier_colour) {
        (true, _) => PICTURE_RIM,
        (false, Some(r)) => r.colour,
        (false, None) => rarity("common").map_or("#e9e4d9", |r| r.colour),
    };
    let l = iliac_layout(kind, tier, w, h, picture);
    let emblem = if glyph(card.emblem).is_some() { card.emblem } else { kind_emblem(kind) };
    ctx.save();
    paint_frame(ctx, &l, colour, w, h);
    paint_art(ctx, &l, emblem, colour);
    if l.banner.is_some() {
        paint_banner(ctx, &l, card.name, colour);
    }
    if l.text_box.is_some() {
        paint_text(ctx, &l, words.0, words.1);
    }
    if l.gem.is_some() {
        paint_gem(ctx, &l, card.cost);
    }
    if l.shield.is_some() {
        paint_shield(ctx, &l, card.power.unwrap_or(0));
    }
    ctx.restore();
}

/// paintIliacBack: the Bay's deep water swelling in gold, the compass rose that sails it, a wave in each corner.
pub fn paint_iliac_back(ctx: &mut Ctx, w: f64, h: f64) {
    let u = h / 100.0;
    let (edge, r) = (3.0 * u, 4.0 * u);
    ctx.save();
    ctx.fill_style(FRAME_DARK);
    ctx.begin_path();
    round_rect(ctx, 0.0, 0.0, w, h, r);
    ctx.fill();
    ctx.fill_style(BACK_FIELD);
    ctx.begin_path();
    round_rect(ctx, edge, edge, w - 2.0 * edge, h - 2.0 * edge, r - edge / 2.0);
    ctx.fill();
    ctx.save();
    ctx.begin_path();
    round_rect(ctx, edge, edge, w - 2.0 * edge, h - 2.0 * edge, r - edge / 2.0);
    ctx.clip();
    ctx.stroke_style("rgba(201,162,74,0.28)");
    ctx.line_width(0.6 * u);
    let (mut y, mut row) = (edge + 4.0 * u, 0);
    while y < h {
        let x0 = -6.0 * u + (row % 2) as f64 * 3.0 * u;
        ctx.begin_path();
        ctx.move_to(x0, y);
        let mut x = x0;
        while x < w + 6.0 * u {
            ctx.quad_to(x + 3.0 * u, y - 2.0 * u, x + 6.0 * u, y);
            x += 6.0 * u;
        }
        ctx.stroke();
        y += 6.0 * u;
        row += 1;
    }
    ctx.restore();
    ctx.stroke_style(GOLD);
    ctx.line_width(1.2 * u);
    ctx.begin_path();
    round_rect(ctx, edge + 2.5 * u, edge + 2.5 * u, w - 2.0 * edge - 5.0 * u, h - 2.0 * edge - 5.0 * u, 2.0 * u);
    ctx.stroke();
    for [x, y] in [
        [edge + 8.0 * u, edge + 8.0 * u],
        [w - edge - 8.0 * u, edge + 8.0 * u],
        [edge + 8.0 * u, h - edge - 8.0 * u],
        [w - edge - 8.0 * u, h - edge - 8.0 * u],
    ] {
        ctx.save();
        ctx.global_alpha(0.8);
        paint_emblem(ctx, "sea", x, y, 8.0 * u, GOLD);
        ctx.restore();
    }
    let (cx, cy, rr) = (w / 2.0, h / 2.0, w.min(h) * 0.36);
    ctx.translate(cx, cy);
    ctx.fill_style(BACK_FIELD);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, rr, 0.0, TAU);
    ctx.fill();
    ctx.stroke_style(GOLD);
    ctx.line_width(1.4 * u);
    ctx.stroke();
    ctx.line_width(0.6 * u);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, rr * 0.86, 0.0, TAU);
    ctx.stroke();
    ctx.begin_path();
    for k in 0..32 {
        let a = (k as f64 * TAU) / 32.0;
        let r0 = if k % 4 != 0 { rr * 0.92 } else { rr * 0.86 };
        ctx.move_to(cos(a) * r0, sin(a) * r0);
        ctx.line_to(cos(a) * rr, sin(a) * rr);
    }
    ctx.stroke();
    // the rose: the short points first, the four quarters over them, each lit on one side and shadowed on the other
    for (len, base, from) in [(rr * 0.6, rr * 0.12, PI / 4.0), (rr * 0.98, rr * 0.16, 0.0)] {
        for k in 0..4 {
            let a = from + (k as f64 * PI) / 2.0 - PI / 2.0;
            let tip = [cos(a) * len, sin(a) * len];
            let lt = [cos(a - PI / 2.0) * base, sin(a - PI / 2.0) * base];
            let rgt = [cos(a + PI / 2.0) * base, sin(a + PI / 2.0) * base];
            ctx.fill_style(GOLD);
            ctx.begin_path();
            poly(ctx, &[[0.0, 0.0], lt, tip]);
            ctx.fill();
            ctx.fill_style(GOLD_DARK);
            ctx.begin_path();
            poly(ctx, &[[0.0, 0.0], tip, rgt]);
            ctx.fill();
        }
    }
    ctx.fill_style(BACK_FIELD);
    ctx.begin_path();
    ctx.arc(0.0, 0.0, rr * 0.09, 0.0, TAU);
    ctx.fill();
    ctx.stroke_style(GOLD);
    ctx.line_width(0.8 * u);
    ctx.stroke();
    ctx.fill_style(GOLD);
    ctx.text_align("center");
    ctx.text_baseline("middle");
    ctx.font(&format!("bold {}px Georgia, serif", 5.0 * u));
    ctx.fill_text("N", 0.0, -rr - 4.0 * u);
    ctx.restore();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_wider_than_the_line_breaks_by_letters_and_a_no_break_space_holds() {
        let ctx = Ctx::with_measure(crate::gambit_draw::canvas::half_em); // 10px: 5 a letter
        assert_eq!(wrap_card_text(&ctx, "ab cd\nabcdefg", &|_| 20.0), vec!["ab", "cd", "abcd", "efg"]);
        assert_eq!(wrap_card_text(&ctx, "a\u{a0}b c", &|_| 15.0), vec!["a\u{a0}b", "c"]);
        assert_eq!(wrap_card_text(&ctx, "", &|_| 15.0), vec![""]);
    }

    #[test]
    fn a_tile_has_no_text_box_and_a_picture_only_its_window() {
        let t = iliac_layout("unit", "rare", 100.0, 140.0, false);
        assert!(t.tile && t.text_box.is_none() && t.gem.is_some() && t.shield.is_some() && t.studs.len() == 4);
        let p = iliac_layout("prince", "gilded", 100.0, 140.0, true);
        assert!(p.banner.is_none() && p.gem.is_none());
        assert_eq!(emblem_keys().count(), 59);
    }
}
