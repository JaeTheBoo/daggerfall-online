//! The front door's film (`src/ui/intro/introScreen.js` runIntro): gesture, then the score-led film, then the held title the menu
//! stands on. This is its state machine and its overlay. Each step answers `IntroAsk`s: the app owns the score
//! (`src/systems/introTheme.js`), the menu, the landscape and the page's title mark, and tells the screen what came of each ask.
//!
//! Drawn here: the gate (its ground, Begin, Skip intro), the film's flat layers (ground, cloud, shade, vignette,
//! letterbox), the credits' captions, the narrator's line, the footer and the title's place. Not drawn: the landscape
//! (the app draws `intro_sky` and the GPU film under this), the credits' logos and the brand mark (repo pictures the
//! app uploads; `IntroArt`), the map's words, the CSS blur, and the gradients, which are stepped in blocks.

use dfo_ui::text::{draw_text, measure_text, Font};
use dfo_ui::{Quad, Quads, TexId, FULL_UV};

use crate::intro_cue::{
    intro_frame_at, Frame, Land, INTRO_CREDITS, INTRO_NARRATION, MENU_FADE_SECONDS, TITLE_READY_TIME,
};

/// How long the gate waits for the film's city to be built.
pub const CITY_WAIT_MS: f64 = 20000.0;
/// The score time the landed title holds.
pub const TITLE_HELD_TIME: f64 = TITLE_READY_TIME + 1.0;
/// How long the menu takes to come up over the landed title.
pub const DOORS_FADE_MS: f64 = 650.0;
/// The score's level under the menu (`src/systems/introTheme.js` MENU_THEME_GAIN).
pub const MENU_THEME_GAIN: f64 = 0.26;

/// Where the film is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Preparing,
    Ready,
    Starting,
    Playing,
    Paused,
    Landed,
    Released,
}

/// What brought the title in: the score carried it, the player skipped, or it opened with no film.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandHow {
    Carried,
    Skipped,
    Opened,
}

/// What the screen asks the app.
#[derive(Debug, Clone, PartialEq)]
pub enum IntroAsk {
    /// Unlock the audio, load the score, and start it at the menu's level once both answer (a skip).
    StartAtMenuLevel,
    /// Unlock the audio and load the score; answer with `begun`.
    UnlockAndPrepare,
    /// Ramp the score to `gain` over `secs`.
    SetLevel { gain: f64, secs: f64 },
    /// Duck the score to the menu's level at the player's first press on the menu.
    DuckAtFirstPress,
    /// Open the menu over the title (`onReveal`), inert, fading in over `DOORS_FADE_MS` (0 under reduced motion).
    Reveal { fade_ms: f64 },
    /// Mark the page as standing on the held title, or not (`holdTitle`).
    HoldTitle(bool),
    /// The menu's fade is done: make it live and focus its first door.
    FocusMenu,
    /// Let the landscape go and take the overlay down.
    Release,
}

/// The film and the title it lands on.
#[derive(Debug, Clone, PartialEq)]
pub struct IntroScreen {
    pub phase: Phase,
    pub reduced: bool,
    /// The frozen cue, for a deterministic review.
    pub freeze_at: Option<f64>,
    pub gate_hidden: bool,
    pub begin_enabled: bool,
    pub begin_word: &'static str,
    /// The live region's words (read aloud, never drawn).
    pub status: &'static str,
    pub footer: Option<&'static str>,
    pub map_shown: bool,
    pub how: Option<LandHow>,
    pub frame: Option<Frame>,
}

impl IntroScreen {
    /// A film at its gate, or (`landed`) straight onto the held title.
    pub fn new(landed: bool, reduced: bool, freeze_at: Option<f64>) -> (IntroScreen, Vec<IntroAsk>) {
        let mut s = IntroScreen {
            phase: Phase::Preparing,
            reduced,
            freeze_at,
            gate_hidden: false,
            begin_enabled: false,
            begin_word: "Begin",
            status: "Preparing...",
            footer: None,
            map_shown: false,
            how: None,
            frame: None,
        };
        let asks = if landed { s.land(LandHow::Opened) } else { Vec::new() };
        (s, asks)
    }

    fn gate_open(&self) -> bool {
        !self.gate_hidden && matches!(self.phase, Phase::Preparing | Phase::Ready | Phase::Paused)
    }

    /// The title lands (`land`).
    pub fn land(&mut self, how: LandHow) -> Vec<IntroAsk> {
        if matches!(self.phase, Phase::Landed | Phase::Released) {
            return Vec::new();
        }
        let mut asks = Vec::new();
        if how == LandHow::Skipped {
            asks.push(IntroAsk::StartAtMenuLevel);
            asks.push(IntroAsk::SetLevel { gain: MENU_THEME_GAIN, secs: MENU_FADE_SECONDS });
        }
        self.phase = Phase::Landed;
        self.how = Some(how);
        self.gate_hidden = true;
        if how == LandHow::Carried {
            asks.push(IntroAsk::DuckAtFirstPress);
        }
        asks.push(IntroAsk::HoldTitle(true));
        asks.push(IntroAsk::Reveal { fade_ms: if self.reduced { 0.0 } else { DOORS_FADE_MS } });
        asks
    }

    /// The menu could not be opened over the title: let everything go.
    pub fn finish(&mut self) -> Vec<IntroAsk> {
        if self.phase == Phase::Released {
            return Vec::new();
        }
        self.phase = Phase::Released;
        vec![IntroAsk::HoldTitle(false), IntroAsk::Release]
    }

    /// The menu's fade ran out.
    pub fn fade_done(&self) -> Vec<IntroAsk> {
        if self.phase == Phase::Landed {
            vec![IntroAsk::FocusMenu]
        } else {
            Vec::new()
        }
    }

    /// The score, the credits and the city are ready (or the city's wait ran out).
    pub fn prepared(&mut self) {
        if self.phase != Phase::Preparing {
            return;
        }
        self.phase = Phase::Ready;
        self.begin_enabled = true;
        self.status = if self.reduced {
            "Tap anywhere to begin. Reduced motion is on."
        } else {
            "Tap anywhere to begin. Best with sound on."
        };
        if self.freeze_at.is_some() {
            self.phase = Phase::Playing;
            self.gate_hidden = true;
        }
    }

    /// The continent's map is drawn: a title that landed before it fades it in.
    pub fn map_ready(&mut self) {
        self.map_shown = true;
    }

    /// A press on the gate: Begin.
    pub fn begin(&mut self) -> Vec<IntroAsk> {
        if matches!(self.phase, Phase::Landed | Phase::Released | Phase::Starting) {
            return Vec::new();
        }
        self.phase = Phase::Starting;
        self.begin_enabled = false;
        self.status = "Opening...";
        vec![IntroAsk::UnlockAndPrepare]
    }

    /// What came of Begin: the audio unlocked, the score loaded, the score started. `resuming`: it was a Resume.
    pub fn begun(&mut self, unlocked: bool, loaded: bool, started: bool, resuming: bool) -> Vec<IntroAsk> {
        if self.phase != Phase::Starting {
            return Vec::new();
        }
        if !loaded {
            self.gate_hidden = true;
            self.footer = Some("Music couldn't load. You can still continue.");
            return self.land(LandHow::Opened);
        }
        if !unlocked || !started {
            self.phase = if resuming { Phase::Paused } else { Phase::Ready };
            self.begin_enabled = true;
            self.begin_word = if resuming { "Resume" } else { "Begin" };
            self.status = "Tap anywhere to enable sound.";
            return Vec::new();
        }
        self.phase = Phase::Playing;
        self.gate_hidden = true;
        self.status = "";
        Vec::new()
    }

    /// A click anywhere on the film (`on_skip`: on Skip intro).
    pub fn click(&mut self, on_skip: bool) -> Vec<IntroAsk> {
        if on_skip {
            return self.land(LandHow::Skipped);
        }
        if self.gate_open() {
            return self.begin();
        }
        Vec::new()
    }

    /// A key: Escape skips; Enter or Space begins while the gate stands (or skips from Skip intro's focus).
    pub fn key(&mut self, key: &str, repeat: bool, on_skip: bool) -> Vec<IntroAsk> {
        if repeat || matches!(self.phase, Phase::Landed | Phase::Released) {
            return Vec::new();
        }
        match key {
            "Escape" => self.land(LandHow::Skipped),
            "Enter" | " " if self.gate_open() => {
                if on_skip {
                    self.land(LandHow::Skipped)
                } else {
                    self.begin()
                }
            }
            _ => Vec::new(),
        }
    }

    /// One frame at score time `time` (`theme.time`), the audio running or not, the page hidden or not.
    pub fn frame_at(&mut self, land: Land, time: f64, audio_running: bool, hidden: bool) -> Vec<IntroAsk> {
        if self.phase == Phase::Released {
            return Vec::new();
        }
        let t = if self.phase == Phase::Landed { TITLE_HELD_TIME } else { self.freeze_at.unwrap_or(time) };
        let st = intro_frame_at(land, t, self.reduced);
        if self.phase == Phase::Playing && self.freeze_at.is_none() && !audio_running && !hidden {
            self.phase = Phase::Paused;
            self.gate_hidden = false;
            self.begin_enabled = true;
            self.begin_word = "Resume";
            self.status = "Tap anywhere to resume the music and film.";
        }
        if self.phase == Phase::Paused && audio_running {
            self.phase = Phase::Playing;
            self.gate_hidden = true;
        }
        let ready = st.ready;
        self.frame = Some(st);
        if ready && self.phase == Phase::Playing {
            return self.land(LandHow::Carried);
        }
        Vec::new()
    }

    /// Whether the film shows this frame.
    pub fn film_shown(&self) -> bool {
        matches!(self.phase, Phase::Playing | Phase::Paused | Phase::Landed) || self.freeze_at.is_some()
    }

    /// The narrator's line this frame: the brightest, and its opacity.
    pub fn narration(&self) -> Option<(&'static str, f64)> {
        let f = self.frame.as_ref()?;
        let (i, o) =
            f.narration.iter().copied().enumerate().fold((0, 0.0), |b, (i, o)| if o > b.1 { (i, o) } else { b });
        (o > 0.0).then(|| (INTRO_NARRATION[i].text, o))
    }

    /// Where a press lands on the overlay drawn at `w` x `h`.
    pub fn hit(&self, w: f64, h: f64, x: f64, y: f64) -> Option<IntroHit> {
        if self.phase == Phase::Landed || self.phase == Phase::Released {
            return None;
        }
        let l = layout(w, h);
        if !self.gate_hidden || self.phase != Phase::Landed {
            let s = l.skip;
            if x >= s[0] && x < s[0] + s[2] && y >= s[1] && y < s[1] + s[3] {
                return Some(IntroHit::Skip);
            }
        }
        (!self.gate_hidden).then_some(IntroHit::Gate)
    }
}

/// What a press on the overlay is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntroHit {
    Skip,
    Gate,
}

/// The overlay's boxes at `w` x `h`: Begin and Skip intro (x, y, w, h).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntroLayout {
    pub begin: [f64; 4],
    pub skip: [f64; 4],
}

/// Begin: 168 x 48 at the middle; Skip intro: 44 high, 20 in from the right, 16 down.
pub fn layout(w: f64, h: f64) -> IntroLayout {
    let (bw, bh) = (168.0, 48.0);
    let (sw, sh) = (107.0, 44.0);
    IntroLayout {
        begin: [((w - bw) / 2.0).round(), ((h - bh) / 2.0).round(), bw, bh],
        skip: [w - 20.0 - sw, 16.0, sw, sh],
    }
}

/// The pictures the app uploads (repo assets, not ARENA2): the brand mark and the two credits' logos.
#[derive(Debug, Clone, Copy, Default)]
pub struct IntroArt {
    pub logo: Option<(TexId, f64, f64)>,
    pub credits: [Option<(TexId, f64, f64)>; 2],
}

fn rgba(hex: u32, a: f64) -> [f64; 4] {
    [((hex >> 16) & 255) as f64 / 255.0, ((hex >> 8) & 255) as f64 / 255.0, (hex & 255) as f64 / 255.0, a]
}

fn fill(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
    if w > 0.0 && h > 0.0 && color[3] > 0.0 {
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
    }
}

fn frame(out: &mut Quads, r: [f64; 4], color: [f64; 4]) {
    fill(out, r[0], r[1], r[2], 1.0, color);
    fill(out, r[0], r[1] + r[3] - 1.0, r[2], 1.0, color);
    fill(out, r[0], r[1] + 1.0, 1.0, r[3] - 2.0, color);
    fill(out, r[0] + r[2] - 1.0, r[1] + 1.0, 1.0, r[3] - 2.0, color);
}

/// A radial gradient over `w` x `h` stepped in `cell`-pixel blocks: centre at (cx, cy) fractions, `stops` of
/// (distance as a fraction of the farthest corner, colour), and the blocks over `under`.
fn radial(out: &mut Quads, w: f64, h: f64, cx: f64, cy: f64, stops: &[(f64, [f64; 4])], cell: f64) {
    let (ox, oy) = (cx * w, cy * h);
    let far = [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)]
        .iter()
        .map(|(x, y)| (((x - ox) / w).powi(2) + ((y - oy) / h).powi(2)).sqrt())
        .fold(0.0, f64::max);
    let mut y = 0.0;
    while y < h {
        let mut x = 0.0;
        while x < w {
            // an ellipse the box's shape: distance in fractions of each side
            let d = ((((x + cell / 2.0 - ox) / w).powi(2) + ((y + cell / 2.0 - oy) / h).powi(2)).sqrt()) / far;
            let c = stop_at(stops, d);
            fill(out, x, y, cell.min(w - x), cell.min(h - y), c);
            x += cell;
        }
        y += cell;
    }
}

fn stop_at(stops: &[(f64, [f64; 4])], d: f64) -> [f64; 4] {
    let first = stops[0];
    if d <= first.0 {
        return first.1;
    }
    for p in stops.windows(2) {
        let (a, b) = (p[0], p[1]);
        if d <= b.0 {
            let k = (d - a.0) / (b.0 - a.0);
            return std::array::from_fn(|i| a.1[i] + (b.1[i] - a.1[i]) * k);
        }
    }
    stops[stops.len() - 1].1
}

const INK: u32 = 0xe5d5ab;

#[allow(clippy::too_many_arguments)]
fn text_at(out: &mut Quads, font: &Font, text: &str, cx: f64, y: f64, scale: f64, color: [f64; 4], spacing: f64) {
    // the CSS's letter-spacing, a glyph at a time
    let w = measure_text(&font.fnt, text) * scale + spacing * (text.chars().count().max(1) - 1) as f64;
    let mut x = (cx - w / 2.0).round();
    let mut buf = [0u8; 4];
    for ch in text.chars() {
        // draw_text answers the advance, not the end x
        x += draw_text(out, font, ch.encode_utf8(&mut buf), x, y, scale, color) + spacing;
    }
}

impl IntroScreen {
    /// The whole overlay at `w` x `h` with no landscape: [`Self::draw_under`] then [`Self::draw_over`].
    pub fn draw(&self, out: &mut Quads, font: &Font, art: &IntroArt, w: f64, h: f64) {
        self.draw_under(out, w, h);
        self.draw_over(out, font, art, w, h);
    }

    /// The layers under the landscape: the page's ground and the film's own, which the landscape covers.
    pub fn draw_under(&self, out: &mut Quads, w: f64, h: f64) {
        fill(out, 0.0, 0.0, w, h, rgba(0x06090b, 1.0));
        if let (true, Some(f)) = (self.film_shown(), &self.frame) {
            let held = self.phase == Phase::Landed;
            let film = if held { 1.0 } else { f.opening };
            let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * film];
            if !(held && !self.map_shown) {
                radial(
                    out,
                    w,
                    h,
                    0.65,
                    0.42,
                    &[(0.0, a(rgba(0x6d6250, 1.0))), (0.36, a(rgba(0x233541, 1.0))), (0.76, a(rgba(0x080e17, 1.0)))],
                    8.0,
                );
            }
        }
    }

    /// The layers over the landscape: cloud, shade, letterbox, captions, the title, the gate, Skip intro, the footer.
    pub fn draw_over(&self, out: &mut Quads, font: &Font, art: &IntroArt, w: f64, h: f64) {
        if self.film_shown() {
            if let Some(f) = &self.frame {
                let held = self.phase == Phase::Landed;
                let film = if held { 1.0 } else { f.opening };
                let a = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * film];
                fill(out, 0.0, 0.0, w, h, a(rgba(0xd5d8d4, if self.reduced { 0.0 } else { f.cloud * 0.88 })));
                fill(out, 0.0, 0.0, w, h, a(rgba(0x030609, f.shade)));
                // .intro-vignette: clear to 28%, then darker to the corners
                let edge = rgba(0x010305, 0.0);
                radial(
                    out,
                    w,
                    h,
                    0.5,
                    0.48,
                    &[(0.28, a(edge)), (0.7, a(rgba(0x010305, 0.35))), (1.0, a(rgba(0x010305, 0.88)))],
                    8.0,
                );
                let bar = (h * 0.055).round();
                fill(out, 0.0, 0.0, w, bar, a(rgba(0x040608, 1.0)));
                fill(out, 0.0, h - bar, w, bar, a(rgba(0x040608, 1.0)));
                for (k, c) in INTRO_CREDITS.iter().enumerate() {
                    let o = f.credits[k] * film;
                    if o <= 0.0 {
                        continue;
                    }
                    let col = rgba(INK, o);
                    // .intro-credit: the caption over the logo, 22 px apart, the pair centred; Nexus's box is smaller
                    let (mw, mh) = if c.key == "nexus" { (0.45, 0.17) } else { (0.62, 0.29) };
                    let text_h = font.fnt.fixed_height as f64 * 2.0;
                    let img = art.credits[k].map(|(tex, tw, th)| {
                        // max-width / max-height with width:auto: shrunk to fit, never grown
                        let s = ((w * mw) / tw).min((h * mh) / th).min(1.0);
                        (tex, tw * s, th * s)
                    });
                    let top = ((h - text_h - img.map_or(0.0, |i| 22.0 + i.2)) / 2.0).round();
                    text_at(out, font, &c.text.to_uppercase(), w / 2.0, top, 2.0, col, 4.0);
                    if let Some((tex, iw, ih)) = img {
                        out.push(
                            Quad {
                                tex: Some(tex),
                                x: (w - iw) / 2.0,
                                y: top + text_h + 22.0,
                                w: iw,
                                h: ih,
                                uv: FULL_UV,
                                color: [1.0, 1.0, 1.0, o],
                            }
                            .soft(),
                        );
                    }
                }
                if let Some((line, o)) = self.narration() {
                    let y = h - (h * 0.115).max(58.0) - 30.0;
                    text_at(out, font, line, w / 2.0, y, 2.0, rgba(0xefe3c4, o * film), 1.0);
                }
                let t = f.title;
                if t.opacity > 0.0 {
                    let tw = if held { (w * 0.37).min(535.0).min(h * 0.64) } else { (w * 0.412).min(595.0) };
                    let cy = if held { h * 0.41 } else { h * 0.48 + t.y * h };
                    match art.logo {
                        Some((tex, lw, lh)) => {
                            let (dw, dh) = (tw * t.scale, tw * t.scale * lh / lw);
                            out.push(
                                Quad {
                                    tex: Some(tex),
                                    x: w / 2.0 - dw / 2.0 - dw * 0.1,
                                    y: cy - dh / 2.0,
                                    w: dw,
                                    h: dh,
                                    uv: FULL_UV,
                                    color: [1.0, 1.0, 1.0, t.opacity],
                                }
                                .soft(),
                            );
                        }
                        None => text_at(out, font, "DFO Online", w / 2.0, cy - 8.0, 4.0, rgba(INK, t.opacity), 2.0),
                    }
                }
            }
        }
        if !self.gate_hidden {
            fill(out, 0.0, 0.0, w, h, rgba(0x06090b, 1.0));
            radial(out, w, h, 0.5, 0.42, &[(0.0, rgba(0x14222d, 0.8)), (0.75, rgba(0x030609, 1.0))], 8.0);
            let l = layout(w, h);
            let dim = if self.begin_enabled { 1.0 } else { 0.5 };
            let b = l.begin;
            fill(out, b[0], b[1], b[2], b[3], rgba(0x081018, 0.53 * dim));
            frame(out, b, rgba(0x8c7851, dim));
            text_at(
                out,
                font,
                &self.begin_word.to_uppercase(),
                b[0] + b[2] / 2.0,
                b[1] + 17.0,
                2.0,
                rgba(INK, dim),
                2.0,
            );
        }
        if !matches!(self.phase, Phase::Landed | Phase::Released) {
            let s = layout(w, h).skip;
            fill(out, s[0], s[1], s[2], s[3], rgba(0x040608, 0.6));
            frame(out, s, rgba(0xb1a17a, 0.26));
            text_at(out, font, "SKIP INTRO", s[0] + s[2] / 2.0, s[1] + 16.0, 1.0, rgba(INK, 1.0), 2.0);
        }
        if let Some(f) = self.footer {
            let y = if self.phase == Phase::Landed { 74.0 } else { h - 18.0 - 14.0 };
            text_at(out, font, &f.to_uppercase(), w / 2.0, y, 1.0, rgba(0x898a82, 1.0), 2.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAND: Land = Land { centre: [0.0, 0.0], span: [1000.0, 1000.0] };

    #[test]
    fn gate_begins_plays_and_lands_carried() {
        let (mut s, asks) = IntroScreen::new(false, false, None);
        assert!(asks.is_empty());
        assert_eq!(s.click(false), [IntroAsk::UnlockAndPrepare]);
        assert_eq!(s.phase, Phase::Starting);
        assert!(s.click(false).is_empty());
        assert!(s.begun(true, true, true, false).is_empty());
        assert_eq!(s.phase, Phase::Playing);
        assert!(s.frame_at(LAND, 10.0, true, false).is_empty());
        let asks = s.frame_at(LAND, TITLE_READY_TIME + 0.01, true, false);
        assert_eq!(s.phase, Phase::Landed);
        assert_eq!(
            asks,
            [IntroAsk::DuckAtFirstPress, IntroAsk::HoldTitle(true), IntroAsk::Reveal { fade_ms: DOORS_FADE_MS }]
        );
        assert_eq!(s.fade_done(), [IntroAsk::FocusMenu]);
        assert_eq!(s.finish(), [IntroAsk::HoldTitle(false), IntroAsk::Release]);
    }

    #[test]
    fn a_stalled_score_pauses_and_resumes() {
        let (mut s, _) = IntroScreen::new(false, false, None);
        s.prepared();
        assert_eq!(s.status, "Tap anywhere to begin. Best with sound on.");
        s.key("Enter", false, false);
        s.begun(true, true, true, false);
        s.frame_at(LAND, 5.0, false, false);
        assert_eq!((s.phase, s.begin_word, s.gate_hidden), (Phase::Paused, "Resume", false));
        s.frame_at(LAND, 5.0, true, false);
        assert_eq!(s.phase, Phase::Playing);
        // a hidden page is not a stall
        s.frame_at(LAND, 6.0, false, true);
        assert_eq!(s.phase, Phase::Playing);
    }

    #[test]
    fn skips_and_failures_land_on_the_title() {
        let (mut s, _) = IntroScreen::new(false, true, None);
        let asks = s.key("Escape", false, false);
        assert_eq!(asks[0], IntroAsk::StartAtMenuLevel);
        assert_eq!(asks.last(), Some(&IntroAsk::Reveal { fade_ms: 0.0 }));
        assert!(s.key("Escape", false, false).is_empty());

        let (mut s, _) = IntroScreen::new(false, false, None);
        s.begin();
        let asks = s.begun(true, false, false, false);
        assert_eq!(s.how, Some(LandHow::Opened));
        assert_eq!(s.footer, Some("Music couldn't load. You can still continue."));
        assert!(asks.contains(&IntroAsk::HoldTitle(true)));

        let (mut s, _) = IntroScreen::new(false, false, None);
        s.begin();
        s.begun(false, true, false, false);
        assert_eq!((s.phase, s.begin_enabled), (Phase::Ready, true));

        let (s, asks) = IntroScreen::new(true, false, None);
        assert_eq!(s.phase, Phase::Landed);
        assert_eq!(asks, [IntroAsk::HoldTitle(true), IntroAsk::Reveal { fade_ms: DOORS_FADE_MS }]);
    }

    #[test]
    fn frozen_cue_plays_at_once_and_held_title_holds_its_time() {
        let (mut s, _) = IntroScreen::new(false, false, Some(12.0));
        s.prepared();
        assert_eq!(s.phase, Phase::Playing);
        s.frame_at(LAND, 99.0, false, false);
        assert_eq!(s.frame.as_ref().map(|f| f.time), Some(12.0));
        let (mut s, _) = IntroScreen::new(true, false, None);
        s.frame_at(LAND, 3.0, true, false);
        assert_eq!(s.frame.as_ref().map(|f| f.time), Some(TITLE_HELD_TIME));
    }

    #[test]
    fn presses_find_skip_and_the_gate() {
        let (s, _) = IntroScreen::new(false, false, None);
        let l = layout(960.0, 600.0);
        assert_eq!(l.begin, [396.0, 276.0, 168.0, 48.0]);
        assert_eq!(s.hit(960.0, 600.0, l.skip[0] + 1.0, l.skip[1] + 1.0), Some(IntroHit::Skip));
        assert_eq!(s.hit(960.0, 600.0, 10.0, 500.0), Some(IntroHit::Gate));
    }
}
