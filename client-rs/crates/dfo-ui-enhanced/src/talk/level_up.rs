//! The Ascension, ported from `src/ui/enhanced/enhancedLevelUp.js` (layout from ENHANCED_CSS's `.lv-*` rules): the
//! level-up as a whole screen. Six bands down the view: the crown (name, level, race), the plate (points left, the
//! refusal, the hint), the star figure (one star per attribute, joined by lines), the choice (the focused
//! attribute, its arrows and presses, its blurb), the skill ribbon, and the foot (three bars and Ascend).
//!
//! The reading is `src/ui/levelUp/levelUpView.js`'s and the law is the rollout screen's: the app fills `LevelUpFrame`
//! from them, and every press goes out as a request. Departures: the sky is the kit's backdrop, not
//! `src/ui/pixelGround.js`'s animated night; the star press effects (ring, rising +1, shake) are not drawn; the `✦` gem is a
//! drawn diamond; the ribbon shows the skills that fit around the focused one instead of scrolling.

use crate::kit::Rect;
use crate::sheet::{Align, Face, Sheet, View};
use crate::talk::common::{diamond, ink_of, scroll_window, stroke, GOLD, QUIET};
use crate::tones::{c, tokens};

/// `STAT_KEYS_ORDER`, DFCareer's attribute order.
pub const STAT_KEYS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// `STAR_FIGURE`: the box the stars stand in.
pub const FIGURE_BOX: (f64, f64) = (100.0, 62.0);
/// `STAR_FIGURE.stars`, in `STAT_KEYS` order.
pub const STARS: [(f64, f64); 8] =
    [(10.0, 35.0), (20.0, 16.0), (36.0, 31.0), (52.0, 11.0), (27.0, 54.0), (84.0, 15.0), (92.0, 37.0), (64.0, 51.0)];
/// `STAR_FIGURE.edges`, as `STAT_KEYS` indices.
pub const EDGES: [(usize, usize); 9] = [(0, 1), (1, 3), (3, 5), (5, 6), (6, 7), (7, 4), (4, 0), (1, 2), (2, 7)];
/// `MAX_STAT_VALUE`.
pub const MAX_STAT_VALUE: f64 = 100.0;

/// `LANE_OGHMA`: the Oghma Infinium's arm.
pub const LANE_OGHMA: &str = "oghma";

/// `askOne`.
pub const ASK_ONE: &str = "Spend your points";
/// `starHowto`.
pub const STAR_HOWTO: &str = "Click a star to choose it, click again to add a point, right-click to take one back";
/// `askDone`.
pub const ASK_DONE: &str = "All points spent";
/// `askView`.
pub const ASK_VIEW: &str = "Your attributes";

/// `starBrightness`: the live value against the ceiling.
pub fn star_brightness(value: f64) -> f64 {
    (value / MAX_STAT_VALUE).clamp(0.0, 1.0)
}

/// `levelUpCrown`'s reading.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Crown {
    pub name: String,
    pub race: String,
    pub career: String,
    pub lane: String,
    pub from: u32,
    pub to: u32,
    pub health: Option<i32>,
    pub view_only: bool,
}

/// `crownTitle`: the head of the window, per lane.
pub fn crown_title(c: &Crown) -> String {
    if c.lane == LANE_OGHMA {
        return "The Oghma Infinium".into();
    }
    if c.to == c.from {
        return format!("Level {}", c.from);
    }
    match c.health {
        Some(h) => format!("Level {} → {}, health +{h}", c.from, c.to),
        None => format!("Level {} → {}", c.from, c.to),
    }
}

/// `levelProgress`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Progress {
    pub label: String,
    pub now: f64,
    pub max: f64,
    pub cap: bool,
    pub carried: u32,
}

/// The line under the level bar (`paint`'s `levelNote`).
pub fn progress_note(p: &Progress) -> String {
    if p.cap {
        return p.label.clone();
    }
    let mut s = format!("{}: {}/{}", p.label, p.now, p.max);
    if p.carried > 0 {
        s += &format!(" · {} carried over", p.carried);
    }
    s
}

/// `liveTint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tint {
    #[default]
    None,
    Boosted,
    Lowered,
}

/// One attribute row (`rolloutRows`), with its live line already worded (`liveNote`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatRow {
    pub label: String,
    pub base: i32,
    pub value: i32,
    pub live: i32,
    pub delta: i32,
    pub cost: i32,
    pub can_raise: bool,
    pub can_lower: bool,
    pub tint: Tint,
    pub live_note: String,
    pub blurb: String,
}

/// One skill on the ribbon (`riseRibbon`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RibbonSkill {
    pub name: String,
    pub value: i32,
    pub risen: bool,
    pub group: String,
    pub note: String,
}

/// One bar along the foot (`levelUpVitals`): fill is "blood", "" or "verdigris".
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Vital {
    pub label: String,
    pub now: f64,
    pub max: f64,
    pub fill: String,
}

/// `levelUpModel`, with the window's own latches folded in by the app.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LevelUpFrame {
    pub lane: String,
    pub crown: Crown,
    pub progress: Progress,
    pub pool: i32,
    pub pool_label: String,
    /// In `STAT_KEYS` order.
    pub rows: Vec<StatRow>,
    /// The focused attribute, an index into `STAT_KEYS`.
    pub focus: usize,
    pub can_ascend: bool,
    pub refusal: Option<String>,
    pub answered: bool,
    pub cornered: Option<String>,
    pub ribbon: Vec<RibbonSkill>,
    pub ribbon_at: usize,
    pub vitals: Vec<Vital>,
    /// The realm is answering (`screen.asking`): the presses are held.
    pub asking: bool,
    /// Ascend's word while the realm answers (`actAskingText`), or None.
    pub waiting_text: Option<String>,
    /// Drawn in the Growth tab: no Ascend on a view.
    pub embed: bool,
    /// The blurb's scroll, in pixels (the app's, from the wheel: `ScrollBlurb`).
    pub blurb_scroll: f64,
}

/// What the screen asks: `askOne`, `askDone` or `askView`.
pub fn ask_text(f: &LevelUpFrame) -> &'static str {
    if f.crown.view_only {
        ASK_VIEW
    } else if f.pool > 0 {
        ASK_ONE
    } else {
        ASK_DONE
    }
}

/// Ascend's word.
pub fn ok_text(f: &LevelUpFrame) -> String {
    if let Some(w) = &f.waiting_text {
        return w.clone();
    }
    if f.crown.view_only {
        "Close".into()
    } else if f.lane == LANE_OGHMA || f.answered {
        "Continue".into()
    } else {
        "Ascend".into()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LevelUpRequest {
    /// Choose an attribute (`focusAt`).
    Focus(usize),
    /// Add a point to an attribute (`raiseAt`).
    Raise(usize),
    /// Take a point back (`lowerAt`).
    Lower(usize),
    /// The arrows: the previous or next attribute.
    Step(i32),
    /// Show a skill on the ribbon.
    Ribbon(usize),
    /// Ascend (`confirm`).
    Ascend,
    /// Escape or Tab: leave if the level may stay owed, else confirm.
    Back,
    /// The wheel over the blurb, which scrolls up to this many pixels.
    ScrollBlurb(f64),
}

/// A right press on a star takes a point back from it.
pub fn right_press(req: &LevelUpRequest) -> Option<LevelUpRequest> {
    match req {
        LevelUpRequest::Focus(i) | LevelUpRequest::Raise(i) => Some(LevelUpRequest::Lower(*i)),
        _ => None,
    }
}

/// The window's keys.
pub fn key(code: &str, f: &LevelUpFrame) -> Option<LevelUpRequest> {
    use LevelUpRequest::*;
    Some(match code {
        "ArrowLeft" => Step(-1),
        "ArrowRight" => Step(1),
        "ArrowUp" => Ribbon(f.ribbon_at.saturating_sub(1)),
        "ArrowDown" => Ribbon((f.ribbon_at + 1).min(f.ribbon.len().saturating_sub(1))),
        "Equal" | "NumpadAdd" => Raise(f.focus),
        "Minus" | "NumpadSubtract" => Lower(f.focus),
        "Enter" | "NumpadEnter" => Ascend,
        "Escape" | "Tab" if !f.embed => Back,
        _ => return None,
    })
}

fn rule(s: &mut Sheet<LevelUpRequest>, x: f64, y: f64, w: f64) {
    s.fill(Rect::new(x, y, w, 2.0), c("rgba(125,116,96,0.45)"));
}

/// A `.px-meter` with its `.px-fill`.
fn meter(s: &mut Sheet<LevelUpRequest>, r: Rect, frac: f64, fill: &str) {
    s.fill(r, c("rgba(0,0,0,0.4)"));
    let edge = c("rgba(125,116,96,0.55)");
    for e in [
        Rect::new(r.x, r.y, r.w, 2.0),
        Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0),
        Rect::new(r.x, r.y, 2.0, r.h),
        Rect::new(r.right() - 2.0, r.y, 2.0, r.h),
    ] {
        s.fill(e, edge);
    }
    let color = match fill {
        "blood" => tokens::BLOOD,
        "verdigris" => tokens::VERDIGRIS,
        "thin" => "rgba(216,207,174,0.75)",
        _ => "#d8cfae",
    };
    s.meter(r.inset(2.0), frac, c(color));
}

/// A square word press (`.lv-arrow`, `.lv-press`): a 2px edge, no ground.
fn square(v: &View, s: &mut Sheet<LevelUpRequest>, r: Rect, word: &str, enabled: bool, req: LevelUpRequest) {
    let over = enabled && r.contains(v.pointer.x, v.pointer.y);
    let edge = c(if !enabled {
        "rgba(125,116,96,0.25)"
    } else if over {
        tokens::BRASS
    } else {
        "rgba(125,116,96,0.55)"
    });
    for e in [
        Rect::new(r.x, r.y, r.w, 2.0),
        Rect::new(r.x, r.bottom() - 2.0, r.w, 2.0),
        Rect::new(r.x, r.y, 2.0, r.h),
        Rect::new(r.right() - 2.0, r.y, 2.0, r.h),
    ] {
        s.fill(e, edge);
    }
    let ink = if !enabled {
        ink_of(v, "#4a463d")
    } else if over {
        v.kit().gold()
    } else {
        ink_of(v, "#d8cfae")
    };
    s.label(v, r, word, Face::Title, ink);
    if enabled {
        s.hit(r, req);
    }
}

pub fn sheet(v: &View, f: &LevelUpFrame) -> Sheet<LevelUpRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let scr = v.screen();
    s.backdrop(scr);
    let gold = k.gold();
    let quiet = ink_of(v, QUIET);
    let body = ink_of(v, "#d8cfae");
    let (lh_s, lh_b, lh_t) =
        (v.measure.line_h(Face::Small), v.measure.line_h(Face::Body), v.measure.line_h(Face::Title));
    let short = v.h <= 620.0;

    // ── the crown
    let crown_h = if short { 14.0 } else { 26.0 } + lh_s + lh_b + 2.0;
    let crown = Rect::new(0.0, 0.0, v.w, crown_h);
    let pad = if v.w <= 720.0 { 16.0 } else { 26.0 };
    let top = if short { 8.0 } else { 14.0 };
    s.text(pad, top, "NAME", Face::Small, quiet, Align::Left);
    s.text(pad, top + lh_s + 2.0, f.crown.name.clone(), Face::Body, body, Align::Left);
    s.text(v.w - pad, top, "RACE", Face::Small, quiet, Align::Right);
    let race =
        [f.crown.race.as_str(), f.crown.career.as_str()].iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>();
    s.text(v.w - pad, top + lh_s + 2.0, race.join(" "), Face::Body, body, Align::Right);
    let lvl_w = 360f64.min(v.w * 0.46);
    let lvl = Rect::new((v.w - lvl_w) / 2.0, top - 4.0, lvl_w, crown_h);
    s.text(v.w / 2.0, lvl.y, crown_title(&f.crown), Face::Body, gold, Align::Centre);
    let p = &f.progress;
    let frac = if p.max > 0.0 { p.now / p.max } else { 0.0 };
    meter(&mut s, Rect::new(lvl.x, lvl.y + lh_b + 2.0, lvl.w, 10.0), frac, "thin");
    s.text(v.w / 2.0, lvl.y + lh_b + 16.0, progress_note(p).to_uppercase(), Face::Small, quiet, Align::Centre);
    rule(&mut s, 0.0, crown.bottom(), v.w);

    // ── the plate
    let mut y = crown.bottom() + if short { 6.0 } else { 12.0 };
    if !f.crown.view_only {
        let count_ink = if f.pool == 0 { body } else { gold };
        s.text(v.w / 2.0, y, f.pool.to_string(), Face::Title, count_ink, Align::Centre);
        y += lh_t + 2.0;
        s.text(v.w / 2.0, y, f.pool_label.to_uppercase(), Face::Small, quiet, Align::Centre);
        y += lh_s + 2.0;
        if let Some(r) = &f.refusal {
            s.text(v.w / 2.0, y, r.clone(), Face::Body, ink_of(v, tokens::RUBY), Align::Centre);
            y += lh_b;
        }
        if let Some(h) = &f.cornered {
            s.text(v.w / 2.0, y, h.clone(), Face::Body, body, Align::Centre);
            y += lh_b;
        }
        if !short {
            s.text(v.w / 2.0, y, STAR_HOWTO, Face::Small, quiet, Align::Centre);
            y += lh_s;
        }
    }

    // ── the foot, the ribbon and the choice, from the bottom up
    let foot_h = 10.0 + lh_s + 2.0 + 10.0 + 16.0 + 4.0;
    let foot_h = foot_h.max(48.0 + 26.0);
    let foot = Rect::new(0.0, v.h - foot_h, v.w, foot_h);
    rule(&mut s, 0.0, foot.y, v.w);
    let ok_word = ok_text(f).to_uppercase();
    let ok_w = v.measure.width(Face::Body, &ok_word) + 52.0;
    let ok_r = Rect::new(v.w - pad - ok_w, foot.bottom() - 16.0 - 48.0, ok_w, 48.0);
    if !(f.embed && f.crown.view_only) {
        let over = ok_r.contains(v.pointer.x, v.pointer.y);
        let edge = c(if f.can_ascend { GOLD } else { "rgba(125,116,96,0.5)" });
        if over {
            s.fill(ok_r, c(if f.can_ascend { "rgba(243,239,44,0.14)" } else { "rgba(0,0,0,0.3)" }));
        }
        for e in [
            Rect::new(ok_r.x, ok_r.y, ok_r.w, 2.0),
            Rect::new(ok_r.x, ok_r.bottom() - 2.0, ok_r.w, 2.0),
            Rect::new(ok_r.x, ok_r.y, 2.0, ok_r.h),
            Rect::new(ok_r.right() - 2.0, ok_r.y, 2.0, ok_r.h),
        ] {
            s.fill(e, edge);
        }
        let ink = if f.can_ascend {
            gold
        } else if over {
            body
        } else {
            quiet
        };
        s.label(v, ok_r, &ok_word, Face::Body, ink);
        // a refusal stays reachable: NOT YET is a look, never a disabled press
        s.hit(ok_r, LevelUpRequest::Ascend);
    }
    let vit = Rect::new(pad, foot.y + 10.0, (ok_r.x - 22.0 - pad).max(0.0), foot_h - 26.0);
    let n = f.vitals.len().max(1);
    for (cell, m) in vit.columns(n, 22.0).iter().zip(&f.vitals) {
        s.text(cell.x, cell.y, m.label.to_uppercase(), Face::Small, quiet, Align::Left);
        s.text(cell.right(), cell.y, format!("{} / {}", m.now, m.max), Face::Small, body, Align::Right);
        let frac = if m.max > 0.0 { m.now / m.max } else { 0.0 };
        meter(&mut s, Rect::new(cell.x, cell.y + lh_s + 4.0, cell.w, 10.0), frac, &m.fill);
    }

    let ribbon_h = 44.0 + lh_b + 12.0;
    let ribbon = Rect::new(0.0, foot.y - ribbon_h, v.w, ribbon_h);
    rule(&mut s, 0.0, ribbon.y, v.w);
    if !f.ribbon.is_empty() {
        let at = f.ribbon_at.min(f.ribbon.len() - 1);
        let sk_w = |i: usize| {
            let sk = &f.ribbon[i];
            let face = if i == at { Face::Title } else { Face::Body };
            28.0 + v.measure.width(face, &sk.name.to_uppercase()) + 8.0 + v.measure.width(face, &sk.value.to_string())
        };
        // the focused skill in the middle, its neighbours either side while they fit
        let (mut lo, mut hi) = (at, at);
        let mut used = sk_w(at);
        loop {
            let mut grew = false;
            if hi + 1 < f.ribbon.len() && used + sk_w(hi + 1) <= v.w - 40.0 {
                hi += 1;
                used += sk_w(hi);
                grew = true;
            }
            if lo > 0 && used + sk_w(lo - 1) <= v.w - 40.0 {
                lo -= 1;
                used += sk_w(lo);
                grew = true;
            }
            if !grew {
                break;
            }
        }
        let mut x = ((v.w - used) / 2.0).floor();
        for i in lo..=hi {
            let sk = &f.ribbon[i];
            let w = sk_w(i);
            let r = Rect::new(x, ribbon.y + 8.0, w, 44.0);
            let on = i == at;
            let face = if on { Face::Title } else { Face::Body };
            let over = r.contains(v.pointer.x, v.pointer.y);
            let nink = if on {
                gold
            } else if over {
                body
            } else {
                quiet
            };
            let ty = (r.y + (44.0 - v.measure.line_h(face)) / 2.0).floor();
            let name = sk.name.to_uppercase();
            s.text(r.x + 14.0, ty, name.clone(), face, nink, Align::Left);
            let vx = r.x + 14.0 + v.measure.width(face, &name) + 8.0;
            s.text(vx, ty, sk.value.to_string(), face, if on { gold } else { body }, Align::Left);
            if sk.risen {
                diamond(&mut s, r.right() - 6.0, ty + 4.0, 6.0, c(GOLD));
            }
            s.hit(r, LevelUpRequest::Ribbon(i));
            x += w;
        }
        let sk = &f.ribbon[at];
        let role = if sk.note.is_empty() {
            sk.group.to_uppercase()
        } else {
            format!("{} · {}", sk.group.to_uppercase(), sk.note)
        };
        s.text(v.w / 2.0, ribbon.y + 54.0, role, Face::Small, quiet, Align::Centre);
    }

    let row = f.rows.get(f.focus).cloned().unwrap_or_default();
    let blurb_lines = if short { 1.0 } else { 2.0 };
    let choice_h = lh_s + 6.0 + 48.0 + 6.0 + lh_s + blurb_lines * lh_b + 10.0;
    let choice = Rect::new(0.0, ribbon.y - choice_h, v.w, choice_h);
    let mut cy = choice.y;
    s.text(v.w / 2.0, cy, ask_text(f).to_uppercase(), Face::Small, quiet, Align::Centre);
    cy += lh_s + 6.0;
    let name_w = 320f64.min(v.w * 0.6);
    let total = 48.0 * 4.0 + 40.0 + name_w;
    let mut x = ((v.w - total) / 2.0).floor();
    let held = !f.asking;
    let pick = |s: &mut Sheet<LevelUpRequest>, x: f64, w: &str, en: bool, req| {
        square(v, s, Rect::new(x, cy + 2.0, 48.0, 44.0), w, en, req);
    };
    pick(&mut s, x, "<", true, LevelUpRequest::Step(-1));
    x += 58.0;
    pick(&mut s, x, "\u{2212}", row.can_lower && held, LevelUpRequest::Lower(f.focus));
    x += 58.0;
    let nr = Rect::new(x, cy, name_w, 48.0);
    s.text(nr.x + nr.w / 2.0, nr.y, row.label.to_uppercase(), Face::Body, gold, Align::Centre);
    let fig = if row.delta > 0 { format!("{} → {}", row.base, row.value) } else { row.value.to_string() };
    s.text(nr.x + nr.w / 2.0, nr.y + lh_b, fig, Face::Body, body, Align::Centre);
    if row.cost > 1 {
        let cost = format!("Costs {} per point", row.cost).to_uppercase();
        s.text(nr.x + nr.w / 2.0, nr.y + 2.0 * lh_b, cost, Face::Small, quiet, Align::Centre);
    }
    x += name_w + 10.0;
    pick(&mut s, x, "+", row.can_raise && held, LevelUpRequest::Raise(f.focus));
    x += 58.0;
    pick(&mut s, x, ">", true, LevelUpRequest::Step(1));
    cy += 54.0;
    if !row.live_note.is_empty() {
        let tint = if row.tint == Tint::Lowered { "rgb(190,85,24)" } else { "rgb(178,207,255)" };
        s.text(v.w / 2.0, cy, row.live_note.clone(), Face::Small, ink_of(v, tint), Align::Centre);
    }
    cy += lh_s;
    let bw = (v.w - 40.0).min(62.0 * v.measure.width(Face::Body, "n"));
    let lines = v.measure.wrap(Face::Body, &row.blurb, bw);
    let well = Rect::new(((v.w - bw) / 2.0).floor(), cy, bw, blurb_lines * lh_b);
    cy -= scroll_window(&mut s, well, lines.len() as f64 * lh_b, f.blurb_scroll, LevelUpRequest::ScrollBlurb);
    for l in &lines {
        s.text(v.w / 2.0, cy, l.clone(), Face::Body, ink_of(v, "#c5bda2"), Align::Centre);
        cy += lh_b;
    }
    s.unclip();

    // ── the stage: the figure in what is left, keeping its aspect
    let stage = Rect::new(20.0, y + 6.0, v.w - 40.0, (choice.y - y - 12.0).max(0.0));
    let fw = 880f64.min(v.w * 0.92).min(stage.w).min(stage.h * FIGURE_BOX.0 / FIGURE_BOX.1);
    let fh = fw * FIGURE_BOX.1 / FIGURE_BOX.0;
    // room under the lowest star for its name and value
    let label_h = lh_s + lh_b + 4.0;
    let fh2 = (fh - label_h).max(0.0);
    let fig = Rect::new((v.w - fw) / 2.0, stage.y + 15.0, fw, fh2);
    let at = |i: usize| {
        let (px, py) = STARS[i];
        (fig.x + px / FIGURE_BOX.0 * fig.w, fig.y + py / FIGURE_BOX.1 * fig.h)
    };
    for &(a, b) in &EDGES {
        let lit = f.rows.get(a).is_some_and(|r| r.delta > 0) && f.rows.get(b).is_some_and(|r| r.delta > 0);
        let ((x0, y0), (x1, y1)) = (at(a), at(b));
        let color = c(if lit { GOLD } else { "rgba(125,116,96,0.55)" });
        stroke(&mut s, x0, y0, x1, y1, if lit { 3.0 } else { 2.0 }, color);
    }
    for (i, r) in f.rows.iter().enumerate().take(8) {
        let (sx, sy) = at(i);
        let box_w = (v.measure.width(Face::Small, &r.label.to_uppercase()) + 16.0).max(68.0);
        let hit = Rect::new(sx - box_w / 2.0, sy - 15.0, box_w, 15.0 + label_h + 4.0);
        let on = i == f.focus;
        let over = hit.contains(v.pointer.x, v.pointer.y);
        let full = !r.can_raise && r.delta == 0 && f.pool > 0;
        let lit = on || over || r.delta > 0;
        let bright = 0.45 + 0.55 * star_brightness(r.live as f64);
        let mut g = c(if lit { GOLD } else { "#d8cfae" });
        g[3] *= bright;
        diamond(&mut s, sx, sy, 18.0, g);
        let name_ink = if on || over { gold } else { quiet };
        s.text(sx, sy + 11.0, r.label.to_uppercase(), Face::Small, name_ink, Align::Centre);
        let val_ink = if full {
            quiet
        } else {
            match r.tint {
                Tint::Boosted => ink_of(v, "rgb(178,207,255)"),
                Tint::Lowered => ink_of(v, "rgb(190,85,24)"),
                Tint::None if lit => gold,
                Tint::None => body,
            }
        };
        let val = if r.delta > 0 { format!("{} +{}", r.live, r.delta) } else { r.live.to_string() };
        s.text(sx, sy + 13.0 + lh_s, val, Face::Body, val_ink, Align::Centre);
        let req = if on { LevelUpRequest::Raise(i) } else { LevelUpRequest::Focus(i) };
        s.hit(hit, req);
    }
    s
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    pub fn sample() -> LevelUpFrame {
        let rows = STAT_KEYS
            .iter()
            .enumerate()
            .map(|(i, k)| StatRow {
                label: format!("{}{}", k[..1].to_uppercase(), &k[1..]),
                base: 50,
                value: 50 + (i == 0) as i32 * 2,
                live: 50 + (i == 0) as i32 * 2,
                delta: (i == 0) as i32 * 2,
                cost: 1,
                can_raise: true,
                can_lower: i == 0,
                blurb: "Raises the damage of every hit you land and how much you can carry.".into(),
                ..StatRow::default()
            })
            .collect();
        LevelUpFrame {
            lane: "classic".into(),
            crown: Crown {
                name: "Ysolde".into(),
                race: "Breton".into(),
                career: "Spellsword".into(),
                lane: "classic".into(),
                from: 4,
                to: 5,
                health: Some(9),
                view_only: false,
            },
            progress: Progress { label: "Next level".into(), now: 3.0, max: 15.0, cap: false, carried: 1 },
            pool: 3,
            pool_label: "Points to spend".into(),
            rows,
            focus: 0,
            can_ascend: false,
            ribbon: (0..12)
                .map(|i| RibbonSkill {
                    name: format!("Skill {i}"),
                    value: 20 + i,
                    risen: i % 3 == 0,
                    group: "Primary".into(),
                    note: "Rose by 2".into(),
                })
                .collect(),
            ribbon_at: 4,
            vitals: ["Health", "Fatigue", "Magicka"]
                .iter()
                .zip(["blood", "", "verdigris"])
                .map(|(l, f)| Vital { label: l.to_string(), now: 40.0, max: 60.0, fill: f.into() })
                .collect(),
            ..LevelUpFrame::default()
        }
    }

    #[test]
    fn crown_titles() {
        let mut c = sample().crown;
        assert_eq!(crown_title(&c), "Level 4 → 5, health +9");
        c.health = None;
        assert_eq!(crown_title(&c), "Level 4 → 5");
        c.to = 4;
        assert_eq!(crown_title(&c), "Level 4");
        c.lane = LANE_OGHMA.into();
        assert_eq!(crown_title(&c), "The Oghma Infinium");
    }

    #[test]
    fn stars_and_presses() {
        let f = sample();
        for v in views() {
            let s = sheet(&v, &f);
            assert!(inside(&v, &s), "{}x{}", v.w, v.h);
            let hits = s.hits();
            assert!(hits.iter().any(|(_, r)| *r == LevelUpRequest::Raise(0)), "the focused star raises");
            assert!(hits.iter().any(|(_, r)| *r == LevelUpRequest::Focus(3)), "another star focuses");
            assert!(hits.iter().any(|(_, r)| *r == LevelUpRequest::Ascend), "Ascend stays reachable");
        }
        let s = sheet(&views()[0], &LevelUpFrame { asking: true, ..f.clone() });
        assert!(!s.hits().iter().any(|(_, r)| *r == LevelUpRequest::Lower(0)), "held while the realm answers");
        assert_eq!(right_press(&LevelUpRequest::Focus(2)), Some(LevelUpRequest::Lower(2)));
        assert_eq!(key("Equal", &f), Some(LevelUpRequest::Raise(0)));
        assert_eq!(key("ArrowDown", &f), Some(LevelUpRequest::Ribbon(5)));
    }
}
