//! The loading screen (`src/ui/loadingScreen.js`): the face a load wears under the Enhanced skins - the sky or one
//! of the player's screenshots, the place in large letters, the step under a rule, a running bar, and a tip in the
//! corner. A load is a hold ([`Loading::begin`], [`Loading::end`]); the screen shows once a hold has lasted
//! [`APPEAR_MS`], stands at least [`MIN_SHOWN_MS`], and fades out when the last hold ends. A film or a window over the
//! world sets it aside ([`Loading::set_aside`]) without ending it.
//!
//! The JS runs timers; here the host calls [`Loading::tick`] with its clock each frame. The screenshot gallery
//! (src/systems/shotGallery.js) and the night sky (src/ui/pixelGround.js) are the host's: it hands their textures to the draw.

use dfo_ui::{Quad, Quads, TexId, FULL_UV};
use dfo_ui_enhanced::tones::c;
use dfo_ui_enhanced::webfont::WebFace;

pub const LOADING_MODES: [&str; 3] = ["shots", "art", "off"];
pub const LOADING_Z: u32 = 19;
pub const APPEAR_MS: f64 = 280.0;
pub const MIN_SHOWN_MS: f64 = 650.0;
pub const LOADING_FADE_MS: f64 = 240.0;
pub const HOLD_MAX_MS: f64 = 180_000.0;
pub const BOOT_HOLD_MAX_MS: f64 = 600_000.0;
/// `GALLERY_MAX` (src/systems/shotGallery.js), named in the first tip.
pub const GALLERY_MAX: usize = 120;

/// `LOADING_TIPS`: no tip names a key (keys are the player's to rebind).
pub const LOADING_TIPS: [&str; 4] = [
    "Up to 120 of your screenshots are kept under Screenshots in the menu, and can appear on this screen while the world loads.",
    "Banks keep your gold, write letters of credit for the road and lend to those in good standing.",
    "Members of the Mages Guild can make spells of their own at the guild\u{2019}s spellmaker.",
    "Ask anyone in town where a place is, and they may mark it on your map.",
];

/// `tipAt(now)`: one tip a minute, so two loads in a row do not read the same line.
pub fn tip_at(now_ms: f64) -> &'static str {
    LOADING_TIPS[((now_ms / 60_000.0).floor() as i64).rem_euclid(LOADING_TIPS.len() as i64) as usize]
}

/// `bootLine(step)`: what the boot's steps say on the screen.
pub fn boot_line(step: &str) -> String {
    let s = step.trim();
    match s {
        "" => "Loading".into(),
        "loading data" => "Reading the game data".into(),
        "indexing locations" => "Charting the Iliac Bay".into(),
        "reading the towns of the homes" => "Reading the towns".into(),
        _ if s.starts_with("building player pixel") || s.starts_with("streaming world") => "Raising the land".into(),
        _ => {
            let mut ch = s.chars();
            ch.next().map(|f| f.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or_default()
        }
    }
}

/// `loadingPlaceOf`: where a world move is bound once named; nothing while moving unnamed; here for a door's build.
pub fn loading_place_of(dest: Option<String>, moving: bool, here: &str) -> String {
    match dest {
        Some(d) => d,
        None if moving => String::new(),
        None => here.to_string(),
    }
}

/// A hold's handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HoldId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hold {
    id: HoldId,
    ceiling_at: Option<f64>,
}

/// Why the screen stands aside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aside {
    Film,
    Window,
}

#[derive(Debug, Clone, PartialEq)]
struct Shown {
    at: f64,
    keep_hidden: bool,
    tip: &'static str,
}

/// The screen's state: its holds, its words, and the screen standing or fading.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Loading {
    holds: Vec<Hold>,
    next_id: u32,
    pub place: String,
    pub line: String,
    shown: Option<Shown>,
    appear_at: Option<f64>,
    leave_at: Option<f64>,
    /// The fade-out under way: when it began.
    fading_since: Option<f64>,
    aside: Vec<Aside>,
    reveal_on_sync: bool,
    framed: Option<HoldId>,
    /// The player's Off, or the classic skin.
    pub off: bool,
    /// prefers-reduced-motion: the bar stands full and nothing drifts.
    pub still: bool,
}

impl Loading {
    pub fn new(off: bool) -> Self {
        Loading { off, ..Default::default() }
    }

    /// `beginLoading`: a hold that stands after `delay` ms until ended (or its ceiling, `max_ms`, passes).
    pub fn begin(&mut self, now: f64, place: &str, line: &str, delay: f64, max_ms: f64) -> Option<HoldId> {
        if self.off {
            return None;
        }
        if self.holds.is_empty() {
            self.place = place.into();
            self.line = line.into();
        } else {
            if !place.is_empty() {
                self.place = place.into();
            }
            if !line.is_empty() {
                self.line = line.into();
            }
        }
        self.next_id += 1;
        let id = HoldId(self.next_id);
        let ceiling_at = (max_ms.is_finite() && max_ms > 0.0).then_some(now + max_ms);
        self.holds.push(Hold { id, ceiling_at });
        self.leave_at = None;
        if self.fading_since.take().is_some() {
            // the slot was emptied when the fade began: this hold builds its own screen
            self.shown = None;
        }
        if let Some(s) = self.shown.as_mut() {
            s.keep_hidden = false;
        } else if self.appear_at.is_none() {
            if delay > 0.0 {
                self.appear_at = Some(now + delay);
            } else {
                self.build(now);
            }
        }
        Some(id)
    }

    fn build(&mut self, now: f64) {
        self.shown = Some(Shown { at: now, keep_hidden: false, tip: tip_at(now) });
        self.fading_since = None;
    }

    /// `hold.end()`.
    pub fn end(&mut self, id: HoldId, now: f64) {
        let before = self.holds.len();
        self.holds.retain(|h| h.id != id);
        if self.holds.len() != before && self.holds.is_empty() {
            self.settle(now);
        }
    }

    fn settle(&mut self, now: f64) {
        self.appear_at = None;
        match &self.shown {
            None => {
                self.place.clear();
                self.line.clear();
            }
            Some(s) => self.leave_at = Some(now + (MIN_SHOWN_MS - (now - s.at)).max(0.0)),
        }
    }

    /// `setLoadingLine` / `setLoadingPlace`: only while a hold is open.
    pub fn set_line(&mut self, text: &str) {
        if !self.holds.is_empty() {
            self.line = text.into();
        }
    }

    pub fn set_place(&mut self, text: &str) {
        if !self.holds.is_empty() {
            self.place = text.into();
        }
    }

    /// `setLoadingAside(reason, on)`.
    pub fn set_aside(&mut self, why: Aside, on: bool) {
        let had = self.aside.contains(&why);
        self.aside.retain(|&a| a != why);
        if on {
            self.aside.push(why);
        }
        if had && !on && self.aside.is_empty() && self.framed.is_some() {
            self.reveal_on_sync = true;
        }
    }

    pub fn aside(&self) -> bool {
        !self.aside.is_empty() || self.reveal_on_sync
    }

    /// `syncLoading(busy)`: the frame's own hold over a world move.
    pub fn sync(&mut self, now: f64, busy: bool, place: &str, line: &str) {
        if self.reveal_on_sync {
            self.reveal_on_sync = false;
            if !busy {
                if let Some(s) = self.shown.as_mut() {
                    s.keep_hidden = true;
                }
            }
        }
        if !busy {
            if let Some(h) = self.framed.take() {
                self.end(h, now);
            }
            return;
        }
        match self.framed {
            None => self.framed = self.begin(now, place, line, APPEAR_MS, HOLD_MAX_MS),
            Some(_) => {
                self.set_place(place);
                self.set_line(line);
            }
        }
    }

    /// The clock: the appear delay, each hold's ceiling, the minimum showing and the fade.
    pub fn tick(&mut self, now: f64) {
        let gone: Vec<HoldId> =
            self.holds.iter().filter(|h| h.ceiling_at.is_some_and(|t| now >= t)).map(|h| h.id).collect();
        for id in gone {
            self.end(id, now);
        }
        if self.appear_at.is_some_and(|t| now >= t) {
            self.appear_at = None;
            if !self.holds.is_empty() && self.shown.is_none() {
                self.build(now);
            }
        }
        if self.leave_at.is_some_and(|t| now >= t) {
            self.leave_at = None;
            if self.holds.is_empty() && self.shown.is_some() {
                self.fading_since = Some(now);
                self.place.clear();
                self.line.clear();
            }
        }
        if self.fading_since.is_some_and(|t| now - t >= LOADING_FADE_MS) {
            self.fading_since = None;
            self.shown = None;
        }
    }

    /// A screen is drawn (not merely held).
    pub fn shown(&self) -> bool {
        self.shown.is_some() && self.fading_since.is_none()
    }

    pub fn held(&self) -> bool {
        !self.holds.is_empty()
    }

    /// The HUD pieces that stand above the screen go while it is seen (`body.ld-up`).
    pub fn hud_veiled(&self) -> bool {
        self.shown() && !self.aside() && !self.shown.as_ref().is_some_and(|s| s.keep_hidden)
    }

    /// The screen's opacity now: the 4-step fade in and out.
    pub fn opacity(&self, now: f64) -> f64 {
        let Some(s) = &self.shown else { return 0.0 };
        if self.aside() || s.keep_hidden {
            return 0.0;
        }
        let steps = |t: f64| ((t / LOADING_FADE_MS).clamp(0.0, 1.0) * 4.0).floor() / 4.0;
        match self.fading_since {
            Some(f) => 1.0 - steps(now - f),
            None => steps(now - s.at),
        }
    }
}

/// The faces the screen writes in (the skin's `--data` face at the CSS's sizes).
pub struct LoadingFaces<'a> {
    /// 44px.
    pub place: &'a WebFace,
    /// 15px, the step, in capitals.
    pub line: &'a WebFace,
    /// 14px, the corner.
    pub tip: &'a WebFace,
}

/// A picture to lay over the screen, with its size for `object-fit: cover`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Still {
    pub tex: TexId,
    pub w: f64,
    pub h: f64,
}

fn fill(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
    if w > 0.0 && h > 0.0 && color[3] > 0.0 {
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
    }
}

#[allow(clippy::too_many_arguments)]
fn shadowed(out: &mut Quads, face: &WebFace, text: &str, x: f64, y: f64, d: f64, color: [f64; 4], a: f64) {
    face.draw(out, text, x + d, y + d, [0.0, 0.0, 0.0, 0.85 * a]);
    face.draw(out, text, x, y, [color[0], color[1], color[2], color[3] * a]);
}

/// Words wrapped to `w` pixels on `face`.
fn wrap(face: &WebFace, text: &str, w: f64) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if !line.is_empty() && face.width(&next) > w {
            out.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

impl Loading {
    /// The screen on a `width` x `height` window at `now` ms; `ground` the sky, `shot` a screenshot shown since
    /// `shot_since` ms, `caption` its caption (else the tip).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        out: &mut Quads,
        faces: &LoadingFaces,
        width: f64,
        height: f64,
        now: f64,
        ground: Option<TexId>,
        shot: Option<(Still, f64)>,
        caption: Option<&str>,
    ) {
        let a = self.opacity(now);
        let Some(s) = &self.shown else { return };
        if a <= 0.0 {
            return;
        }
        let ink = c("#0e1013");
        fill(out, 0.0, 0.0, width, height, [ink[0], ink[1], ink[2], a]);
        if let Some(g) = ground {
            out.push(Quad {
                tex: Some(g),
                x: 0.0,
                y: 0.0,
                w: width,
                h: height,
                uv: FULL_UV,
                color: [1.0, 1.0, 1.0, a],
            });
        }
        if let Some((st, since)) = shot {
            // object-fit: cover, drifting from 1.0 to 1.06 over 24 s (ease-out), about 50% 60%
            let t = if self.still { 0.0 } else { ((now - since) / 24_000.0).clamp(0.0, 1.0) };
            let zoom = 1.0 + 0.06 * (1.0 - (1.0 - t) * (1.0 - t));
            let k = (width / st.w).max(height / st.h) * zoom;
            let (w, h) = (st.w * k, st.h * k);
            let (x, y) = ((width - w) * 0.5, (height - h) * 0.6);
            out.push(Quad { tex: Some(st.tex), x, y, w, h, uv: FULL_UV, color: [1.0, 1.0, 1.0, a] });
        }
        // the veil: clear to 45%, 0.55 at 72%, 0.88 at the foot, in 2px bands
        let mut y = (height * 0.45).floor();
        while y < height {
            let t = (y + 1.0) / height;
            let v = if t < 0.72 { 0.55 * (t - 0.45) / 0.27 } else { 0.55 + 0.33 * (t - 0.72) / 0.28 };
            fill(out, 0.0, y, width, 2.0, [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, v * a]);
            y += 2.0;
        }
        // the plate, bottom up from 56px: the bar, the line, the rule, the place
        let col_w = 360f64.min(width * 0.7);
        let left = 48.0;
        let bar_y = height - 56.0 - 6.0;
        fill(out, left - 2.0, bar_y - 2.0, col_w + 4.0, 10.0, c("#3a352a"));
        fill(out, left, bar_y, col_w, 6.0, [10.0 / 255.0, 12.0 / 255.0, 17.0 / 255.0, 0.65]);
        let brass = c("#c08a3e");
        if self.still {
            fill(out, left, bar_y, col_w, 6.0, [brass[0], brass[1], brass[2], 0.6 * a]);
        } else {
            let run_w = col_w * 0.28;
            let step = ((now % 1400.0) / 1400.0 * 28.0).floor() / 28.0;
            let x0 = left - run_w + step * (run_w * 4.6);
            let (cx0, cx1) = (x0.max(left), (x0 + run_w).min(left + col_w));
            fill(out, cx0, bar_y, cx1 - cx0, 4.0, [brass[0], brass[1], brass[2], a]);
            fill(out, cx0, bar_y + 4.0, cx1 - cx0, 2.0, [93.0 / 255.0, 77.0 / 255.0, 12.0 / 255.0, 0.9 * a]);
        }
        let line_h = 15.0 * 1.4;
        let line_y = bar_y - 14.0 - line_h;
        let line = if self.line.is_empty() { "Loading".to_string() } else { self.line.to_uppercase() };
        shadowed(out, faces.line, &line, left, line_y + (line_h - faces.line.line_h) / 2.0, 2.0, c("#9c937d"), a);
        let rule_y = line_y - 14.0 - 8.0;
        // shortcut: the gem is a small brass square, not the kit's px-gem glyph
        fill(out, left + 4.0, rule_y, 8.0, 8.0, [brass[0], brass[1], brass[2], a]);
        let rule = c("#7d7460");
        fill(out, left + 26.0, rule_y + 3.0, col_w - 26.0, 2.0, [rule[0], rule[1], rule[2], 0.55 * a]);
        if !self.place.is_empty() {
            let place_y = rule_y - 16.0 - 44.0 * 1.1;
            shadowed(out, faces.place, &self.place, left, place_y, 3.0, c("#e9e4d9"), a);
        }
        // the corner: the caption, else the tip, right-aligned, 1.5 line height
        let corner_w = 420f64.min(width * 0.4);
        let words = caption.unwrap_or(s.tip);
        let lines = wrap(faces.tip, words, corner_w);
        let lh = 14.0 * 1.5;
        let top = height - 56.0 - lh * lines.len() as f64;
        for (i, l) in lines.iter().enumerate() {
            let x = width - 32.0 - faces.tip.width(l);
            shadowed(out, faces.tip, l, x, top + i as f64 * lh + (lh - faces.tip.line_h) / 2.0, 2.0, c("#a89f88"), a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_load_shows_nothing_and_a_long_one_stands_its_minimum() {
        let mut l = Loading::new(false);
        let h = l.begin(0.0, "Daggerfall", "", APPEAR_MS, HOLD_MAX_MS).unwrap();
        l.tick(200.0);
        l.end(h, 200.0);
        l.tick(300.0);
        assert!(!l.shown() && l.place.is_empty());
        let h = l.begin(1000.0, "Daggerfall", "Raising the land", APPEAR_MS, HOLD_MAX_MS).unwrap();
        l.tick(1300.0);
        assert!(l.shown());
        assert!(l.hud_veiled());
        l.end(h, 1400.0);
        l.tick(1900.0);
        assert!(l.shown(), "650 ms from 1300");
        l.tick(1950.0);
        assert!(!l.shown());
        assert_eq!(l.opacity(1950.0 + 120.0), 0.5);
        l.tick(1950.0 + 240.0);
        assert_eq!(l.opacity(2200.0), 0.0);
    }

    #[test]
    fn holds_share_one_screen_and_the_ceiling_lets_go() {
        let mut l = Loading::new(false);
        l.begin(0.0, "A", "one", 0.0, 1000.0).unwrap();
        l.begin(10.0, "", "two", 0.0, HOLD_MAX_MS).unwrap();
        assert_eq!((l.place.as_str(), l.line.as_str()), ("A", "two"));
        assert!(l.shown());
        l.tick(1000.0);
        assert!(l.held());
        assert!(Loading::new(true).begin(0.0, "", "", 0.0, 1.0).is_none());
    }

    #[test]
    fn aside_and_the_frame_hold() {
        let mut l = Loading::new(false);
        l.sync(0.0, true, "Wayrest", "");
        l.tick(300.0);
        l.set_aside(Aside::Film, true);
        assert!(!l.hud_veiled() && l.opacity(400.0) == 0.0);
        l.set_aside(Aside::Film, false);
        assert!(l.aside(), "revealed on the next sync");
        l.sync(500.0, false, "", "");
        assert!(!l.aside() && !l.held());
    }

    #[test]
    fn words() {
        assert_eq!(boot_line("loading data"), "Reading the game data");
        assert_eq!(boot_line("streaming world 3"), "Raising the land");
        assert_eq!(boot_line("waking"), "Waking");
        assert_eq!(tip_at(60_000.0 * 5.0), LOADING_TIPS[1]);
        assert_eq!(loading_place_of(None, true, "here"), "");
        assert_eq!(loading_place_of(None, false, "here"), "here");
        assert!(LOADING_TIPS[0].contains(&GALLERY_MAX.to_string()));
    }
}
