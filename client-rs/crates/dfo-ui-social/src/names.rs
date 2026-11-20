//! The names over the other players and the lines they say (`src/ui/nameLayer.js`, with the classic face of
//! `src/net/remotePlayers.js` `drawNamePoints`): one centred run a peer, "[12] Name <TAG> marks", the title above it
//! in its own paint, a Season's ribbon and the house line under it, a flagged player's PvP bar over the title, and a
//! chat bubble standing over all of it for [`BUBBLE_MS`].
//!
//! The caller projects: each [`NamePoint`] is a head already on the screen in window pixels, with the depth scale
//! `namePoints` answered, already culled for walls and range. Where a name sits is not decided here. The chat lines
//! come in through [`NameLayer::hear`]; the bubble store and its fade are ported whole.
//!
//! Departures: the DOM face's Pixelify text, the heraldry frame round a guild tag and the PvP skull picture are not
//! drawn (the skull is a red mark over the bar); a bubble is cut at [`BUBBLE_CHARS`] characters rather than UTF-16
//! units, and wraps at the bitmap font's widths.

use std::collections::{HashMap, VecDeque};

use dfo_ui::text::{draw_text, measure_text, wrap_text, Font};
use dfo_ui::{Quad, Quads, FULL_UV};

use crate::badge::{bitmap_text, draw_title, glyph_marks, title_badge};

/// How long a bubble stands, ms.
pub const BUBBLE_MS: f64 = 6000.0;
/// The share of that window a bubble holds full strength before it fades.
pub const BUBBLE_HOLD: f64 = 0.75;
/// The most bubbles standing at once, and the size of the store.
pub const BUBBLE_MAX: usize = 4;
/// The most characters a bubble shows.
pub const BUBBLE_CHARS: usize = 100;
pub const BUBBLE_ELLIPSIS: &str = "...";
/// The screen-pixel clearance between a head and its label (`src/net/remotePlayers.js` NAME_GAP_PX).
pub const NAME_GAP_PX: f64 = 5.0;
/// A flagged player's bar flashes under this share of health, never at 0.
pub const PVP_BAR_LOW: f64 = 20.0;
/// The crosshair cone a tag is full inside (`src/ui/nameCone.js` NAME_CONE): degrees, the fade band, and the ease.
pub const NAME_CONE_DEG: f64 = 20.0;
pub const NAME_CONE_BAND: f64 = 6.0;
pub const NAME_CONE_FADE_MS: f64 = 250.0;

const BONE: [f64; 4] = [0.914, 0.894, 0.851, 1.0];
const HOUSE: [f64; 4] = [0.847, 0.78, 0.604, 1.0];
const GUILD: [f64; 4] = [0.663, 0.769, 0.867, 1.0];
const BUBBLE_BG: [f64; 4] = [0.055, 0.063, 0.075, 0.86];
const BUBBLE_EDGE: [f64; 4] = [0.169, 0.196, 0.231, 1.0];
const BAR_BG: [f64; 4] = [0.227, 0.051, 0.039, 1.0];
const BAR_HEALTH: [f64; 4] = [0.831, 0.165, 0.118, 1.0];
const BAR_LOW: [f64; 4] = [0.478, 0.102, 0.071, 1.0];
const BAR_SHIELD: [f64; 4] = [0.239, 0.482, 0.878, 1.0];

/// `bubbleAlpha`: a line's strength at `age` ms.
pub fn bubble_alpha(age: f64, life: f64) -> f64 {
    if age.is_nan() || age < 0.0 || age >= life {
        return 0.0;
    }
    let hold = life * BUBBLE_HOLD;
    if age < hold {
        1.0
    } else {
        (1.0 - (age - hold) / (life - hold)).max(0.0)
    }
}

/// `bubbleText`: the line cut at [`BUBBLE_CHARS`] with a mark that says so.
pub fn bubble_text(text: &str) -> String {
    if text.chars().count() <= BUBBLE_CHARS {
        return text.into();
    }
    let cut: String = text.chars().take(BUBBLE_CHARS).collect();
    format!("{}{BUBBLE_ELLIPSIS}", cut.trim_end())
}

/// `bubbleSaid`: the bubble's words, or empty when nothing but space is left.
pub fn bubble_said(text: &str) -> String {
    let said = bubble_text(text);
    if said.trim().is_empty() {
        String::new()
    } else {
        said
    }
}

/// A chat line as the bubble law reads it (`src/net/chat.js` ChatLog's record).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HeardLine {
    /// The speaker's peer id.
    pub id: String,
    pub text: String,
    /// The game's own line, or mine.
    pub system: bool,
    pub mine: bool,
    /// `ooc`, `roll`, `me` or empty.
    pub kind: String,
    /// The line's local stamp, ms.
    pub at: f64,
}

/// `bubbleLineOk`: from somebody else, in character, said rather than rolled or acted.
pub fn bubble_line_ok(l: &HeardLine) -> bool {
    !(l.system || l.mine || matches!(l.kind.as_str(), "ooc" | "roll" | "me")) && !l.id.is_empty() && !l.text.is_empty()
}

/// `pvpBarLow`.
pub fn pvp_bar_low(b: &PvpBar) -> bool {
    b.health > 0.0 && b.health < PVP_BAR_LOW
}

/// `nameConeTarget`: a tag's wanted strength from its angle off the crosshair (`None` or `near` is full).
pub fn name_cone_target(off_deg: Option<f64>, near: bool) -> f64 {
    match off_deg {
        Some(off) if !near && off.is_finite() => {
            let lo = NAME_CONE_DEG - NAME_CONE_BAND / 2.0;
            (1.0 - (off - lo) / NAME_CONE_BAND).clamp(0.0, 1.0)
        }
        _ => 1.0,
    }
}

/// `nameConeStep`: one frame's ease toward `want`.
pub fn name_cone_step(was: Option<f64>, want: f64, dt: f64) -> f64 {
    match was {
        Some(w) => {
            let most = dt.max(0.0) / NAME_CONE_FADE_MS;
            w + (want - w).clamp(-most, most)
        }
        None => want,
    }
}

/// A flagged player's health and Shield, per cent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PvpBar {
    pub health: f64,
    pub shield: f64,
}

/// One head on the screen (`namePoints`' record with its token's words).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NamePoint {
    pub id: String,
    pub name: String,
    /// The head in window pixels.
    pub x: f64,
    pub y: f64,
    /// The depth scale `namePoints` answered.
    pub scale: f64,
    /// Renown, shown boxed left of the name.
    pub renown: Option<u32>,
    /// The guild's tag, shown as `<TAG>`.
    pub guild_tag: Option<String>,
    /// The title key, and a seat title's words off its claim.
    pub title: Option<String>,
    pub title_words: Option<String>,
    pub glyphs: Vec<String>,
    /// `houseLine`'s words, already said.
    pub house: Option<String>,
    /// A Season's ribbon: its field and border colours.
    pub ribbon: Option<([f64; 4], [f64; 4])>,
    pub bar: Option<PvpBar>,
    /// A flagged player (the skull).
    pub skull: bool,
    /// Degrees off the crosshair, and whether the cone is waived (my party, my foe).
    pub off: Option<f64>,
    pub near: bool,
}

/// The run on the name's line: "[12] Name <TAG> marks".
pub fn name_run(p: &NamePoint) -> String {
    let named = match &p.guild_tag {
        Some(t) if !t.is_empty() => format!("{} <{t}>", p.name),
        _ => p.name.clone(),
    };
    let marks = glyph_marks(&p.glyphs);
    let run = if marks.is_empty() { named } else { format!("{named} {marks}") };
    match p.renown {
        Some(lv) if lv >= 1 => format!("[{lv}] {run}"),
        _ => run,
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Bubble {
    id: String,
    text: String,
    at: f64,
}

/// The layer's own state: the bubble store and each tag's eased strength.
#[derive(Debug, Default)]
pub struct NameLayer {
    bubbles: VecDeque<Bubble>,
    cones: HashMap<String, (f64, f64)>,
}

impl NameLayer {
    /// `say`: a line over a peer's head; the newest replaces theirs, and past [`BUBBLE_MAX`] the oldest goes.
    pub fn say(&mut self, id: &str, text: &str, at: f64) -> bool {
        let body = bubble_said(text);
        if id.is_empty() || body.is_empty() || !at.is_finite() {
            return false;
        }
        self.bubbles.retain(|b| b.id != id);
        self.bubbles.push_back(Bubble { id: id.into(), text: body, at });
        while self.bubbles.len() > BUBBLE_MAX {
            self.bubbles.pop_front();
        }
        true
    }

    /// A chat line heard: a bubble where the law allows one.
    pub fn hear(&mut self, l: &HeardLine) -> bool {
        bubble_line_ok(l) && self.say(&l.id, &l.text, l.at)
    }

    /// How many lines the store holds.
    pub fn stored(&self) -> usize {
        self.bubbles.len()
    }

    /// The frame's names. `hud_scale` carries a font pixel into window pixels (the 320x200 fit), `now` is ms,
    /// `color_of` my party's colour for a name. Answers how many bubbles were drawn.
    pub fn draw(
        &mut self,
        out: &mut Quads,
        font: &Font,
        points: &[NamePoint],
        now: f64,
        hud_scale: f64,
        color_of: &dyn Fn(&str) -> Option<[f64; 4]>,
    ) -> usize {
        self.bubbles.retain(|b| now - b.at < BUBBLE_MS);
        self.cones.retain(|id, _| points.iter().any(|p| &p.id == id));
        let fh = font.fnt.fixed_height as f64;
        let mut bubbles = 0;
        for p in points.iter().filter(|p| p.x.is_finite() && p.y.is_finite()) {
            let was = self.cones.get(&p.id).map(|c| c.0);
            let dt = self.cones.get(&p.id).map_or(0.0, |c| now - c.1);
            let cone = name_cone_step(was, name_cone_target(p.off, p.near), dt);
            self.cones.insert(p.id.clone(), (cone, now));
            if cone <= 0.0 {
                continue;
            }
            let fade = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * cone];
            let s = hud_scale * if p.scale.is_finite() && p.scale > 0.0 { p.scale } else { 1.0 };
            let run = bitmap_text(&name_run(p));
            let tw = measure_text(&font.fnt, &run) * s;
            let top = p.y - NAME_GAP_PX * hud_scale - fh * s;
            let x0 = (p.x - tw / 2.0).round();
            let ink = color_of(&p.id).unwrap_or([1.0; 4]);
            let mut q = Quads::new();
            draw_text(&mut q, font, &run, x0 + s, top.round() + s, s, [0.0, 0.0, 0.0, 1.0]);
            self.draw_run(&mut q, font, p, &run, x0, top.round(), s, ink);
            let mut under = top + fh * s + s;
            if let Some((field, border)) = p.ribbon {
                let (bh, eh) = ((2.0 * s).round().max(2.0), s.round().max(1.0));
                rect(&mut q, x0, under.round(), tw.round(), bh, field);
                rect(&mut q, x0, under.round() + bh, tw.round(), eh, border);
                under += bh + eh + s;
            }
            if let Some(h) = p.house.as_deref().map(bitmap_text).filter(|h| !h.is_empty()) {
                let hs = s * 0.72;
                let hw = measure_text(&font.fnt, &h) * hs;
                draw_text(&mut q, font, &h, (p.x - hw / 2.0).round(), under.round(), hs, HOUSE);
            }
            let mut above = top;
            if let Some(badge) = p.title.as_deref().and_then(|k| title_badge(k, p.title_words.as_deref())) {
                let ts = s * 0.78;
                let w = measure_text(&font.fnt, &bitmap_text(&badge.text)) * ts;
                above -= fh * ts + s;
                draw_title(&mut q, font, &badge, (p.x - w / 2.0).round(), above.round(), ts);
            }
            if let Some(b) = p.bar {
                let (bw, sh, hh) = ((3.4 * fh * s).round(), (0.14 * fh * s).max(1.0), (0.32 * fh * s).max(2.0));
                above -= sh + hh + 2.0 + s;
                let bx = (p.x - bw / 2.0).round();
                rect(&mut q, bx - 1.0, above - 1.0, bw + 2.0, sh + hh + 2.0, [0.0, 0.0, 0.0, 1.0]);
                rect(&mut q, bx, above, bw, sh + hh, BAR_BG);
                rect(&mut q, bx, above, bw * b.shield.clamp(0.0, 100.0) / 100.0, sh, BAR_SHIELD);
                let flash = pvp_bar_low(&b) && (now / 250.0).floor() as i64 % 2 == 1;
                let hc = if flash { BAR_LOW } else { BAR_HEALTH };
                rect(&mut q, bx, above + sh, bw * b.health.clamp(0.0, 100.0) / 100.0, hh, hc);
            }
            if p.skull {
                let k = (1.2 * fh * s).round();
                above -= k + s;
                rect(&mut q, (p.x - k / 2.0).round(), above, k, k, BAR_HEALTH);
            }
            if let Some(b) = self.bubbles.iter().find(|b| b.id == p.id) {
                let a = bubble_alpha(now - b.at, BUBBLE_MS);
                if a > 0.0 {
                    bubbles += 1;
                    draw_bubble(&mut q, font, &b.text, p.x, above - 0.45 * fh * s, s * 0.92, a);
                }
            }
            out.extend(q.into_iter().map(|mut quad| {
                quad.color = fade(quad.color);
                quad
            }));
        }
        bubbles
    }

    /// The name's line: the renown and the name in the party's colour, the tag in steel, the marks in their colours.
    #[allow(clippy::too_many_arguments)]
    fn draw_run(&self, q: &mut Quads, font: &Font, p: &NamePoint, run: &str, x: f64, y: f64, s: f64, ink: [f64; 4]) {
        let lead = match p.renown {
            Some(lv) if lv >= 1 => format!("[{lv}] "),
            _ => String::new(),
        };
        let mut cx = x;
        if !lead.is_empty() {
            cx += draw_text(q, font, &lead, cx, y, s, [0.949, 0.769, 0.42, 1.0]);
        }
        cx += draw_text(q, font, &bitmap_text(&p.name), cx, y, s, ink);
        if let Some(t) = p.guild_tag.as_ref().filter(|t| !t.is_empty()) {
            cx += draw_text(q, font, &format!(" <{t}>"), cx, y, s, GUILD);
        }
        let marks = crate::badge::glyph_badges(&p.glyphs);
        if !marks.is_empty() {
            cx += draw_text(q, font, " ", cx, y, s, ink);
            for g in marks {
                cx += draw_text(q, font, g.mark, cx, y, s, g.rgba.unwrap_or(ink));
            }
        }
        debug_assert!(cx - x <= measure_text(&font.fnt, run) * s + 1e-6);
    }
}

fn rect(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
    if w > 0.0 && h > 0.0 {
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
    }
}

/// The bubble: bone words wrapped at 15 of its own ems on a dark box with an iron edge, its bottom at `bottom`.
fn draw_bubble(out: &mut Quads, font: &Font, text: &str, cx: f64, bottom: f64, s: f64, alpha: f64) {
    let fh = font.fnt.fixed_height as f64;
    let text = bitmap_text(text);
    let lines = wrap_text(&font.fnt, &text, 15.0 * fh);
    let w = lines.iter().map(|l| measure_text(&font.fnt, l)).fold(0.0, f64::max) * s;
    let (px, py, lh) = (0.55 * fh * s, 0.3 * fh * s, 1.3 * fh * s);
    let h = lines.len() as f64 * lh + 2.0 * py;
    let (x, y) = ((cx - w / 2.0 - px).round(), (bottom - h).round());
    let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * alpha];
    rect(out, x - 1.0, y - 1.0, w + 2.0 * px + 2.0, h + 2.0, a(BUBBLE_EDGE));
    rect(out, x, y, w + 2.0 * px, h, a(BUBBLE_BG));
    let tail = (0.35 * fh * s).max(2.0);
    rect(out, (cx - tail / 2.0).round(), y + h, tail, tail, a(BUBBLE_BG));
    for (i, l) in lines.iter().enumerate() {
        let lw = measure_text(&font.fnt, l) * s;
        let ly = y + py + i as f64 * lh + (lh - fh * s) / 2.0;
        draw_text(out, font, l, (cx - lw / 2.0).round(), ly.round(), s, a(BONE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_law() {
        assert_eq!(bubble_alpha(0.0, BUBBLE_MS), 1.0);
        assert_eq!(bubble_alpha(4500.0, BUBBLE_MS), 1.0);
        assert!((bubble_alpha(5250.0, BUBBLE_MS) - 0.5).abs() < 1e-9);
        assert_eq!(bubble_alpha(6000.0, BUBBLE_MS), 0.0);
        assert_eq!(bubble_alpha(-1.0, BUBBLE_MS), 0.0);
        let long = "a ".repeat(80);
        let cut = bubble_text(&long);
        assert!(cut.ends_with("a...") && cut.chars().count() <= BUBBLE_CHARS + 3);
        assert_eq!(bubble_said("   "), "");
        let mut l = HeardLine { id: "p1".into(), text: "hi".into(), ..HeardLine::default() };
        assert!(bubble_line_ok(&l));
        l.kind = "ooc".into();
        assert!(!bubble_line_ok(&l));
    }

    #[test]
    fn store_keeps_one_a_peer_and_four_at_most() {
        let mut n = NameLayer::default();
        for i in 0..6 {
            assert!(n.say(&format!("p{i}"), "hello", 0.0));
        }
        assert!(n.say("p5", "again", 1.0));
        assert_eq!(n.stored(), BUBBLE_MAX);
        assert_eq!(n.bubbles.back().unwrap().text, "again");
        assert!(!n.say("p1", "  ", 0.0));
        assert!(!n.say("p1", "x", f64::NAN));
    }

    #[test]
    fn runs_and_cone() {
        let p = NamePoint {
            name: "Mack".into(),
            renown: Some(12),
            guild_tag: Some("HND".into()),
            glyphs: vec!["mod".into(), "sprout".into()],
            ..NamePoint::default()
        };
        assert_eq!(name_run(&p), "[12] Mack <HND> +#");
        assert_eq!(name_cone_target(None, false), 1.0);
        assert_eq!(name_cone_target(Some(17.0), false), 1.0);
        assert_eq!(name_cone_target(Some(20.0), false), 0.5);
        assert_eq!(name_cone_target(Some(40.0), true), 1.0);
        assert_eq!(name_cone_step(Some(1.0), 0.0, 125.0), 0.5);
        assert_eq!(name_cone_step(None, 0.3, 0.0), 0.3);
        assert!(pvp_bar_low(&PvpBar { health: 10.0, shield: 0.0 }));
        assert!(!pvp_bar_low(&PvpBar { health: 0.0, shield: 0.0 }));
    }
}
