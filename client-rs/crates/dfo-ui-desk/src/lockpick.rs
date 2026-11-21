//! The lock's window (`src/ui/lockpickWindow.js`): the tumblers in cross-section, the pick under them and the
//! tension wrench in the keyway, painted on a [`LOCK_W`] x [`LOCK_H`] canvas and scaled to the window, with the
//! answer's words, the meta line (picks, pins set, skill), Auto attempt and Leave.
//!
//! The machine (src/systems/lockpick/lockpickAct.js: the pins' rise, the binding order, set, false set, slip, snap, the
//! Auto roll) is the rules crate's: the window reads it as a [`LockView`] and answers every key, click and press as a
//! [`LockRequest`]; the host hands each machine answer back to [`LockpickWindow::answered`] for its words.

use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::native::Metrics;
use dfo_ui::text::Font;
use dfo_ui::{Quads, TexId};
use dfo_ui_world::canvas::{hex, Canvas, Rgba};
use dfo_ui_world::gate::Hud;
use dfo_ui_world::kit::{draw_art, in_rect, upload_image};

pub const LOCK_W: f64 = 520.0;
pub const LOCK_H: f64 = 260.0;

/// `LOCK_GEOM`: the housing's box, the shear line, the keyway's floor, a pin's widths and lengths.
pub mod geom {
    pub const LEFT: f64 = 70.0;
    pub const RIGHT: f64 = 470.0;
    pub const TOP: f64 = 26.0;
    pub const SHEAR: f64 = 128.0;
    pub const BOTTOM: f64 = 222.0;
    pub const KEYWAY: f64 = 206.0;
    pub const CHAMBER: f64 = 30.0;
    pub const DRIVER: f64 = 40.0;
    pub const KEY_MIN: u32 = 26;
    pub const KEY_MAX: u32 = 46;
}

const SHAKE_S: f64 = 0.28;
const FALL_S: f64 = 0.6;
const OPEN_S: f64 = 0.7;

/// `keyLength`: a pin's key length on the canvas, by the lock's seed and its place.
pub fn key_length(seed: u32, i: usize) -> f64 {
    let h = (seed ^ ((i as u32 + 1).wrapping_mul(0x9e3779b1))).wrapping_mul(0x85ebca6b);
    (geom::KEY_MIN + (h >> 8) % (geom::KEY_MAX - geom::KEY_MIN + 1)) as f64
}

/// `chamberX`: a chamber's middle for a lock of `n` pins.
pub fn chamber_x(n: usize, i: usize) -> f64 {
    let span = geom::RIGHT - geom::LEFT - 90.0;
    if n <= 1 {
        (geom::LEFT + geom::RIGHT) / 2.0
    } else {
        geom::LEFT + 45.0 + span * i as f64 / (n - 1) as f64
    }
}

/// `chamberAt`: the chamber under canvas `x` (its whole pitch), or `None` off the housing.
pub fn chamber_at(n: usize, x: f64) -> Option<usize> {
    if !(geom::LEFT..=geom::RIGHT).contains(&x) {
        return None;
    }
    let half = if n <= 1 {
        (geom::RIGHT - geom::LEFT) / 2.0
    } else {
        (geom::CHAMBER * 0.9).max((chamber_x(n, 1) - chamber_x(n, 0)) / 2.0)
    };
    (0..n).find(|&i| (x - chamber_x(n, i)).abs() <= half)
}

/// The window's acts (`LOCK_KEYS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockAct {
    Left,
    Right,
    Press,
    Auto,
    Pin(usize),
}

/// `lockKeyAct`: a key's act in the lock.
pub fn lock_key_act(code: &str) -> Option<LockAct> {
    Some(match code {
        "ArrowLeft" | "KeyA" | "JoystickAxis6Button1" => LockAct::Left,
        "ArrowRight" | "KeyD" | "JoystickAxis6Button0" => LockAct::Right,
        "Space" | "ArrowUp" | "KeyW" | "Enter" | "NumpadEnter" | "JoystickAxis7Button0" => LockAct::Press,
        "KeyQ" | "JoystickButton2" => LockAct::Auto,
        _ => {
            let d = code.strip_prefix("Digit").or_else(|| code.strip_prefix("Numpad"))?;
            let n: usize = d.parse().ok().filter(|n| (1..=9).contains(n))?;
            LockAct::Pin(n - 1)
        }
    })
}

/// A machine answer (src/systems/lockpick/lockpickAct.js's press and auto).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Lift,
    Springy,
    Set,
    FalseSet,
    Already,
    Slip,
    Break,
    Open,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WordTone {
    #[default]
    Plain,
    Good,
    Warn,
    Bad,
}

/// `LOCK_WORDS` for an answer, and its tone. `left`: the picks left after a snap.
pub fn answer_words(a: Answer, left: i64) -> (String, WordTone) {
    let w = match a {
        Answer::Lift => "This pin is binding. Press again while it waits at the line.",
        Answer::Springy => "That pin springs straight back. It is not binding yet.",
        Answer::Set => "Click. The pin sets.",
        Answer::FalseSet => {
            "A false set. That pin is a spool, cut narrow so it catches early. Lift it and set it again."
        }
        Answer::Already => "That pin is already set.",
        Answer::Slip => "Your pick slips, and a pin drops back.",
        Answer::Break if left > 0 => return (format!("Your lockpick snaps! {left} left."), WordTone::Bad),
        Answer::Break => "Your last lockpick snaps!",
        Answer::Open => "The plug turns. The lock is open.",
        Answer::None => "You have no lockpicks left.",
    };
    let tone = match a {
        Answer::Set | Answer::Open => WordTone::Good,
        Answer::FalseSet | Answer::Springy => WordTone::Warn,
        Answer::Slip | Answer::Break | Answer::None => WordTone::Bad,
        _ => WordTone::Plain,
    };
    (w.into(), tone)
}

pub const START_WORDS: &str =
    "Lift the pins one at a time. The binding pin rises slowly and waits at the line. Press again while it waits to set it.";
pub const GENTLE_WORDS: &str =
    "Gentle work is on, so the pins need no timing. Auto attempt rolls your chance. A failed roll snaps a pick.";
pub const GENTLE_PRESS: &str = "Gentle work is on, so the pins are not lifted one by one. Use Auto attempt.";

/// A pin's phase (src/systems/lockpick/lockpickAct.js `PIN`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PinPhase {
    #[default]
    Rest,
    Rising,
    Set,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pin {
    pub phase: PinPhase,
    /// Its lift, 0 at rest to 1 at the shear line.
    pub y: f64,
    pub spool: bool,
    pub false_set: bool,
}

/// The machine's state as the window reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LockView {
    pub pins: Vec<Pin>,
    /// The pin the pick is under.
    pub pos: usize,
    /// Pins set so far.
    pub next: usize,
    pub done: bool,
    pub open: bool,
    /// The hand senses the binding pin (its chamber is lit).
    pub sense: bool,
    pub binding: Option<usize>,
    pub last_pin: Option<usize>,
    pub picks: i64,
    pub skill: i64,
}

/// What the window asks of the machine or its door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockRequest {
    Move(i32),
    Aim(usize),
    Press,
    Auto,
    Leave,
    /// The machine's answers the door is told (src/ui/lockpickWindow.js `answered` -> `deps.onAnswer(a)`): a pick
    /// snapped, the lock open.
    Break,
    Open,
}

/// The window: its words, its moments (shake, fall, turn) and its presses as last drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct LockpickWindow {
    pub what: String,
    pub difficulty: String,
    pub seed: u32,
    pub gentle: bool,
    pub reduced: bool,
    /// The picks are gone: only Leave stays.
    pub out: bool,
    pub word: (String, WordTone),
    shake: Option<f64>,
    fall: Option<(f64, f64)>,
    open: Option<f64>,
    canvas_rect: [f64; 4],
    auto_rect: [f64; 4],
    leave_rect: [f64; 4],
}

impl LockpickWindow {
    pub fn new(what: &str, difficulty: &str, seed: u32, gentle: bool) -> LockpickWindow {
        LockpickWindow {
            what: what.into(),
            difficulty: difficulty.into(),
            seed,
            gentle,
            reduced: false,
            out: false,
            word: ((if gentle { GENTLE_WORDS } else { START_WORDS }).into(), WordTone::Plain),
            shake: None,
            fall: None,
            open: None,
            canvas_rect: [0.0; 4],
            auto_rect: [0.0; 4],
            leave_rect: [0.0; 4],
        }
    }

    pub fn title(&self) -> String {
        format!("Picking {}", self.what)
    }

    /// The keys line.
    pub fn keys_line(&self, n: usize) -> String {
        if self.gentle {
            "Q: auto attempt. Esc: leave.".into()
        } else {
            format!(
                "Left and Right or 1-{n}: choose a pin. Space, Up, W, Enter or a click: lift and set. Q: auto attempt. Esc: leave."
            )
        }
    }

    fn gentle_word(&mut self) {
        self.word = (GENTLE_PRESS.into(), WordTone::Warn);
    }

    /// One act by its name; a refused one says why.
    pub fn act(&mut self, v: &LockView, a: LockAct) -> Option<LockRequest> {
        match a {
            LockAct::Auto => {
                if self.out {
                    self.word = answer_words(Answer::None, 0);
                    return None;
                }
                (!v.done).then_some(LockRequest::Auto)
            }
            _ if self.gentle => {
                self.gentle_word();
                None
            }
            LockAct::Press => (!self.out && !v.done).then_some(LockRequest::Press),
            LockAct::Left => (!self.out).then_some(LockRequest::Move(-1)),
            LockAct::Right => (!self.out).then_some(LockRequest::Move(1)),
            LockAct::Pin(i) => (!self.out).then_some(LockRequest::Aim(i)),
        }
    }

    /// A key; Escape (the overlay's back) leaves.
    pub fn key(&mut self, v: &LockView, code: &str, repeat: bool) -> Option<LockRequest> {
        match lock_key_act(code) {
            Some(LockAct::Press | LockAct::Auto) if repeat => None,
            Some(a) => self.act(v, a),
            None => (code == "Escape").then_some(LockRequest::Leave),
        }
    }

    fn canvas_x(&self, x: f64) -> f64 {
        (x - self.canvas_rect[0]) / self.canvas_rect[2].max(1.0) * LOCK_W
    }

    /// The pointer over a chamber aims the pick there (never said under Gentle work).
    pub fn pointer_move(&mut self, v: &LockView, x: f64, y: f64) -> Option<LockRequest> {
        if !in_rect(self.canvas_rect, x, y) || self.gentle || self.out {
            return None;
        }
        chamber_at(v.pins.len(), self.canvas_x(x)).map(LockRequest::Aim)
    }

    /// A left press: Auto, Leave, or a chamber (aim, then press). Answers the requests in order.
    pub fn click(&mut self, v: &LockView, x: f64, y: f64) -> Vec<LockRequest> {
        if in_rect(self.auto_rect, x, y) {
            return self.act(v, LockAct::Auto).into_iter().collect();
        }
        if in_rect(self.leave_rect, x, y) {
            return vec![LockRequest::Leave];
        }
        if !in_rect(self.canvas_rect, x, y) {
            return Vec::new();
        }
        let Some(i) = chamber_at(v.pins.len(), self.canvas_x(x)) else { return Vec::new() };
        let mut out = Vec::new();
        if !self.gentle && !self.out {
            out.push(LockRequest::Aim(i));
        }
        out.extend(self.act(v, LockAct::Press));
        out
    }

    /// The machine's answer: its words and its moment; a break or an open is the door's to hear (`deps.onAnswer`).
    pub fn answered(&mut self, v: &LockView, a: Answer) -> Option<LockRequest> {
        match a {
            Answer::FalseSet if !self.reduced => self.shake = Some(0.0),
            Answer::Break => {
                let at = v.last_pin.unwrap_or(v.pos);
                self.fall = Some((0.0, chamber_x(v.pins.len(), at)));
            }
            Answer::Open => self.open = Some(0.0),
            _ => {}
        }
        self.word = answer_words(a, v.picks.max(0));
        match a {
            Answer::Break => Some(LockRequest::Break),
            Answer::Open => Some(LockRequest::Open),
            _ => None,
        }
    }

    /// The picks are gone.
    pub fn picks_out(&mut self) {
        self.out = true;
        self.word = answer_words(Answer::None, 0);
    }

    pub fn tick(&mut self, dt: f64) {
        for s in [&mut self.shake, &mut self.open].into_iter().flatten() {
            *s += dt;
        }
        if let Some((s, _)) = &mut self.fall {
            *s += dt;
        }
    }

    /// Paints the lock at `scale` canvas pixels a lock unit; `now` (seconds) pulses the binding chamber.
    pub fn paint(&self, v: &LockView, scale: f64, now: f64) -> UiImage {
        let mut c = Canvas::new((LOCK_W * scale) as u32, (LOCK_H * scale) as u32);
        let s = scale;
        let fill =
            |c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, col: Rgba| c.fill_rect(x * s, y * s, w * s, h * s, col);
        let lit = |c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, c0: u32, c1: u32| {
            // whole pixel rows: two part-covered strips over one pixel would darken it
            let (y0, y1) = ((y * s).round(), ((y + h) * s).round());
            let rows = ((y1 - y0) as usize).max(1);
            let (a, b) = (hex(c0, 1.0), hex(c1, 1.0));
            for r in 0..rows {
                let t = (r as f64 + 0.5) / rows as f64;
                let col = [0, 1, 2, 3].map(|k| a[k] + (b[k] - a[k]) * t);
                c.fill_rect(x * s, y0 + r as f64, w * s, 1.0, col);
            }
        };
        use geom::*;
        let shake_x = match self.shake {
            Some(t) if t < SHAKE_S => (t * 70.0).sin() * 3.0 * (1.0 - t / SHAKE_S),
            _ => 0.0,
        };
        let turn = self.open.map_or(0.0, |t| (t / OPEN_S).min(1.0));
        c.clear(hex(0x0b0d11, 1.0));
        lit(&mut c, LEFT, TOP, RIGHT - LEFT, SHEAR - TOP, 0xb88a46, 0x6f4e22);
        lit(&mut c, LEFT + 6.0 + shake_x, SHEAR + turn * 6.0, RIGHT - LEFT - 12.0, BOTTOM - SHEAR, 0x9c7436, 0x4e3616);
        fill(&mut c, LEFT + 6.0 + shake_x, KEYWAY + turn * 6.0, RIGHT - LEFT - 12.0, 8.0, hex(0x0d0b08, 1.0));
        fill(&mut c, LEFT, SHEAR - 1.0, RIGHT - LEFT, 2.0, hex(0x1b130a, 1.0));
        let outline = [(LEFT * s, TOP * s), (RIGHT * s, TOP * s), (RIGHT * s, BOTTOM * s), (LEFT * s, BOTTOM * s)];
        c.stroke_ring(&outline, 2.0 * s, hex(0x050608, 1.0));
        let n = v.pins.len();
        let mut tips = Vec::with_capacity(n);
        for (i, p) in v.pins.iter().enumerate() {
            let (x, w, key) = (chamber_x(n, i), 18.0, key_length(self.seed, i));
            let rest_top = KEYWAY - key;
            let rise = rest_top - SHEAR;
            let set = p.phase == PinPhase::Set;
            let key_top = rest_top - if set { 0.0 } else { p.y * rise };
            let driver_bottom = if set { SHEAR - 1.0 } else { key_top };
            let driver_top = driver_bottom - DRIVER;
            fill(&mut c, x - CHAMBER / 2.0, TOP + 6.0, CHAMBER, KEYWAY - TOP - 6.0, hex(0x16120c, 1.0));
            if v.sense && v.binding == Some(i) && !self.gentle && !v.done && !self.out {
                let k = if self.reduced { 0.7 } else { 0.55 + 0.25 * (now * 5.0).sin() };
                let (x0, y0, x1, y1) = (x - CHAMBER / 2.0 - 2.0, TOP + 4.0, x + CHAMBER / 2.0 + 2.0, KEYWAY + 2.0);
                let ring = [(x0 * s, y0 * s), (x1 * s, y0 * s), (x1 * s, y1 * s), (x0 * s, y1 * s)];
                c.stroke_ring(&ring, 2.0 * s, hex(0xf3cf86, k));
            }
            let coils = 7;
            let spring: Vec<(f64, f64)> = (0..=coils * 2)
                .map(|k| {
                    let yy = TOP + 8.0 + (driver_top - TOP - 8.0) * k as f64 / (coils * 2) as f64;
                    ((x + if k % 2 == 1 { 7.0 } else { -7.0 }) * s, yy * s)
                })
                .collect();
            c.stroke(&spring, 1.5 * s, hex(0x8f949c, 1.0));
            lit(&mut c, x - w / 2.0, driver_top, w, DRIVER, 0xd7dbe2, 0x7b818c);
            if p.spool {
                fill(&mut c, x - w / 2.0, driver_top + DRIVER * 0.35, 4.0, DRIVER * 0.3, hex(0x16120c, 1.0));
                fill(&mut c, x + w / 2.0 - 4.0, driver_top + DRIVER * 0.35, 4.0, DRIVER * 0.3, hex(0x16120c, 1.0));
                if p.false_set {
                    fill(&mut c, x - w / 2.0, driver_top - 3.0, w, 2.0, hex(0xffd98a, 0.85));
                }
            }
            let key_bottom = if set { KEYWAY } else { key_top + key };
            let kt = if set { KEYWAY - key } else { key_top };
            lit(&mut c, x - w / 2.0, kt, w, key_bottom - kt - 5.0, 0xf3cf86, 0x9a6a2c);
            let point = [
                ((x - w / 2.0) * s, (key_bottom - 5.0) * s),
                ((x + w / 2.0) * s, (key_bottom - 5.0) * s),
                (x * s, (key_bottom + 1.0) * s),
            ];
            c.fill_poly(&point, hex(0x9a6a2c, 1.0));
            if set {
                fill(&mut c, x - w / 2.0 - 3.0, SHEAR - 2.0, w + 6.0, 2.0, hex(0xc9f0b0, 0.9));
            }
            tips.push((x, if set { KEYWAY } else { key_bottom }));
        }
        let wrench = [
            (22.0 * s, (KEYWAY - 34.0 + turn * 10.0) * s),
            (22.0 * s, (KEYWAY + 14.0) * s),
            ((LEFT + 26.0) * s, (KEYWAY + 14.0) * s),
        ];
        c.stroke(&wrench, 5.0 * s, hex(0xa7adb7, 1.0));
        if !self.out && !(v.done && !v.open) {
            if let Some(&(ax, tip)) = tips.get(v.pos).or(tips.first()) {
                let tip_y = if v.done { KEYWAY } else { KEYWAY.min(tip + 1.0) };
                let pick = [
                    (0.0, (KEYWAY + 4.0) * s),
                    ((ax - 12.0) * s, (KEYWAY + 4.0) * s),
                    ((ax - 2.0) * s, tip_y * s),
                    ((ax + 3.0) * s, (tip_y - 2.0) * s),
                ];
                c.stroke(&pick, 3.0 * s, hex(0xdfe3ea, 1.0));
                fill(&mut c, 0.0, KEYWAY + 1.0, 34.0, 7.0, hex(0x6b4428, 1.0));
            }
        }
        if let Some((t, fx)) = self.fall.filter(|f| f.0 < FALL_S) {
            let k = t / FALL_S;
            let y = KEYWAY + 2.0 + k * k * 40.0;
            c.stroke(&[((fx - 10.0) * s, y * s), ((fx + 2.0) * s, (y - 4.0) * s)], 3.0 * s, hex(0xdfe3ea, 1.0 - k));
        }
        if let Some(t) = self.open.filter(|_| !self.reduced) {
            c.fill_rect(0.0, 0.0, LOCK_W * s, LOCK_H * s, hex(0xc9f0b0, 0.18 * (1.0 - (t / OPEN_S).min(1.0))));
        }
        c.image()
    }

    /// Draws the window centred in `w` x `h` in the Plus dress (src/ui/enhanced/enhancedPlusStyle.js's `.lk-*` rules): the head, the
    /// lock, the words, the three meta chips, the presses and the keys. Lengths are the sheet's CSS pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        font: &Font,
        v: &LockView,
        w: f64,
        h: f64,
        now: f64,
        upload: &mut dyn FnMut(&UiImage) -> TexId,
    ) {
        let hud = Hud::new(w, h);
        let k = |px: f64| hud.css(px);
        let (win_w, win_h) = (k(572.0), k(526.0));
        let (x0, y0) = (((w - win_w) / 2.0).round(), ((h - win_h) / 2.0).round().max(0.0));
        let mid = x0 + win_w / 2.0;
        // the frame: a brass edge fading in, a dark rule, then the panel
        for (i, c) in [0x9a9079, 0x7a7260, 0x5a5446, 0x050608].into_iter().enumerate() {
            let d = i as f64;
            hud.frame(out, [x0 + d, y0 + d, win_w - 2.0 * d, win_h - 2.0 * d], 1.0, hex(c, 1.0));
        }
        let (ix, iw) = (x0 + 4.0, win_w - 8.0);
        hud.rect(out, ix, y0 + 4.0, iw, k(66.0), hex(0x1d1f22, 1.0));
        hud.rect(out, ix, y0 + 4.0 + k(66.0), iw, win_h - 8.0 - k(66.0), hex(0x0e1014, 1.0));
        hud.rect(out, ix, y0 + k(70.0), iw, 1.0, hex(0x363532, 1.0));
        // a pale outline outside the frame, a dark lip inside it, and a brass stud at each corner
        hud.frame(out, [x0 - 1.0, y0 - 1.0, win_w + 2.0, win_h + 2.0], 1.0, hex(0xc2b79a, 1.0));
        hud.frame(out, [x0 + 4.0, y0 + 4.0, win_w - 8.0, win_h - 8.0], 1.0, hex(0x16140f, 1.0));
        crate::plus::studs(&hud, out, [x0 - 1.0, y0 - 1.0, win_w + 2.0, win_h + 2.0]);
        hud.text(out, font, &self.title(), x0 + k(21.0), y0 + k(24.0), 1.05, hex(0xefe0b8, 1.0));
        hud.text(out, font, &self.difficulty, x0 + k(21.0), y0 + k(47.0), 0.8, hex(0xd9d0bc, 1.0));

        let (lock_w, lock_h) = (k(544.0), k(272.0));
        self.canvas_rect = [x0 + k(14.0), y0 + k(79.0), lock_w, lock_h];
        let art: Art = upload_image(&self.paint(v, lock_w / LOCK_W, now), upload);
        draw_art(out, art, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, self.canvas_rect);

        let col = match self.word.1 {
            WordTone::Plain => hex(0xfbf8f0, 1.0),
            WordTone::Good => hex(0xc9f0b0, 1.0),
            WordTone::Warn => hex(0xffd98a, 1.0),
            WordTone::Bad => hex(0xffc4bb, 1.0),
        };
        let mut y = y0 + k(361.0);
        for l in dfo_ui::text::wrap_text(&font.fnt, &self.word.0, (iw - k(28.0)) / hud.u).into_iter().take(2) {
            hud.text_c(out, font, &l, mid, y, 1.0, col);
            y += k(20.0);
        }

        // the meta chips, centred with a 9 px gap
        let chips = [
            format!("Lockpicks: {}", v.picks.max(0)),
            format!("Pins set: {} of {}", v.next, v.pins.len()),
            format!("Lockpicking {}", v.skill),
        ];
        let cs = 0.8;
        let cw: Vec<f64> = chips.iter().map(|c| hud.text_w(font, c, cs) + k(18.0)).collect();
        let gap = k(9.0);
        let mut cx = (mid - (dfo_js::sum(cw.iter().copied()) + gap * 2.0) / 2.0).round();
        let (cy, ch) = (y0 + k(399.0), k(24.0));
        for (c, cw) in chips.iter().zip(&cw) {
            hud.rect(out, cx, cy, *cw, ch, hex(0x0c0f12, 1.0));
            hud.frame(out, [cx, cy, *cw, ch], 1.0, hex(0x050608, 1.0));
            hud.text_c(out, font, c, cx + cw / 2.0, cy + (ch - hud.line_h(font, cs)) / 2.0, cs, hex(0xf3cf86, 1.0));
            cx += cw + gap;
        }

        // the presses: Auto in the danger red, Leave in bone
        let auto_on = !(self.out || v.done);
        let gap = k(9.0);
        let widths = ["Auto attempt", "Leave"].map(|t| hud.text_w(font, t, 1.0) + k(32.0));
        let mut bx = (mid - (widths[0] + widths[1] + gap) / 2.0).round();
        let (by, bh) = (y0 + k(431.0), k(38.0));
        for (i, (label, bw)) in ["Auto attempt", "Leave"].into_iter().zip(widths).enumerate() {
            let r = [bx, by, bw, bh];
            let on = i == 1 || auto_on;
            hud.frame(out, r, 1.0, hex(0x050608, 1.0));
            let inner = [bx + 1.0, by + 1.0, bw - 2.0, bh - 2.0];
            let (edge, low, top, bottom) = if i == 0 {
                (hex(0xff503f, 1.0), hex(0x911f17, 1.0), hex(0x241514, 1.0), hex(0x180e0e, 1.0))
            } else {
                (hex(0xcec1a2, 1.0), hex(0xcec1a2, 1.0), hex(0x1c1f26, 1.0), hex(0x1c1f26, 1.0))
            };
            hud.rect(out, inner[0], inner[1], inner[2], inner[3] * 0.8, top);
            hud.rect(out, inner[0], inner[1] + inner[3] * 0.8, inner[2], inner[3] * 0.2, bottom);
            hud.frame(out, inner, k(2.0), if on { edge } else { hex(0x4a463d, 1.0) });
            hud.rect(
                out,
                inner[0],
                inner[1] + inner[3] - k(2.0),
                inner[2],
                k(2.0),
                if on { low } else { hex(0x4a463d, 1.0) },
            );
            let tc = if on { hex(0xe6dec6, 1.0) } else { hex(0x9a9486, 1.0) };
            hud.text_c(out, font, label, bx + bw / 2.0, by + (bh - hud.line_h(font, 1.0)) / 2.0, 1.0, tc);
            if i == 0 {
                self.auto_rect = r;
            } else {
                self.leave_rect = r;
            }
            bx += bw + gap;
        }

        let ks = 0.85;
        let mut y = y0 + k(481.0);
        let lines = dfo_ui::text::wrap_text(&font.fnt, &self.keys_line(v.pins.len()), (iw - k(28.0)) / (hud.u * ks));
        for l in lines.into_iter().take(2) {
            hud.text_c(out, font, &l, mid, y, ks, hex(0xb9ab93, 1.0));
            y += k(16.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_cuts_match_the_js() {
        // src/ui/lockpickWindow.js keyLength(1234, 0..3), worked by hand through Math.imul and >>> 0
        let js = |seed: u32, i: u32| {
            let h = ((seed ^ (i + 1).wrapping_mul(0x9e3779b1)) as u64 * 0x85ebca6b) as u32;
            26 + (h >> 8) % 21
        };
        // node: [0..4].map(i => keyLength(1234, i)) is 34,35,32,45,42
        let got: Vec<f64> = (0..5).map(|i| key_length(1234, i)).collect();
        assert_eq!(got, [34.0, 35.0, 32.0, 45.0, 42.0]);
        for i in 0..5 {
            assert_eq!(key_length(1234, i), js(1234, i as u32) as f64);
            assert!((26.0..=46.0).contains(&key_length(1234, i)));
        }
    }

    #[test]
    fn a_chamber_answers_its_whole_pitch() {
        assert_eq!(chamber_x(5, 0), 115.0);
        assert_eq!(chamber_x(5, 4), 425.0);
        assert_eq!(chamber_at(5, 130.0), Some(0));
        assert_eq!(chamber_at(5, 69.0), None);
        assert_eq!(chamber_at(1, 300.0), Some(0));
    }

    #[test]
    fn keys_map_to_acts() {
        assert_eq!(lock_key_act("KeyA"), Some(LockAct::Left));
        assert_eq!(lock_key_act("Numpad3"), Some(LockAct::Pin(2)));
        assert_eq!(lock_key_act("Digit0"), None);
        assert_eq!(lock_key_act("KeyQ"), Some(LockAct::Auto));
    }

    #[test]
    fn gentle_work_offers_only_auto() {
        let v = LockView { pins: vec![Pin::default(); 4], picks: 2, ..LockView::default() };
        let mut w = LockpickWindow::new("the door", "", 1, true);
        assert_eq!(w.key(&v, "Space", false), None);
        assert_eq!(w.word.0, GENTLE_PRESS);
        assert_eq!(w.key(&v, "KeyQ", false), Some(LockRequest::Auto));
        assert_eq!(w.key(&v, "KeyQ", true), None, "a held key repeats nothing");
        w.picks_out();
        assert_eq!(w.key(&v, "KeyQ", false), None);
        assert_eq!(w.word.0, "You have no lockpicks left.");
        assert_eq!(w.key(&v, "Escape", false), Some(LockRequest::Leave));
    }

    #[test]
    fn a_snap_says_the_picks_left() {
        assert_eq!(answer_words(Answer::Break, 3).0, "Your lockpick snaps! 3 left.");
        assert_eq!(answer_words(Answer::Break, 0).0, "Your last lockpick snaps!");
    }
}
