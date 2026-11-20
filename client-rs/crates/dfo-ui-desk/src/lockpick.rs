//! The lock's window (`src/ui/lockpickWindow.js`): the tumblers in cross-section, the pick under them and the
//! tension wrench in the keyway, painted on a [`LOCK_W`] x [`LOCK_H`] canvas and scaled to the window, with the
//! answer's words, the meta line (picks, pins set, skill), Auto attempt and Leave.
//!
//! The machine (systems/lockpick/lockpickAct.js: the pins' rise, the binding order, set, false set, slip, snap, the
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

/// A machine answer (lockpickAct.js's press and auto).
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

/// A pin's phase (lockpickAct.js `PIN`).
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

    /// The machine's answer: its words and its moment.
    pub fn answered(&mut self, v: &LockView, a: Answer) {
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
    }

    /// The picks are gone.
    pub fn picks_out(&mut self) {
        self.out = true;
        self.word = answer_words(Answer::None, 0);
    }

    pub fn tick(&mut self, dt: f64) {
        for t in [&mut self.shake, &mut self.open] {
            if let Some(s) = t {
                *s += dt;
            }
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
            let rows = (h * s).ceil().max(1.0) as usize;
            let (a, b) = (hex(c0, 1.0), hex(c1, 1.0));
            for r in 0..rows {
                let t = r as f64 / rows.saturating_sub(1).max(1) as f64;
                let col = [0, 1, 2, 3].map(|k| a[k] + (b[k] - a[k]) * t);
                c.fill_rect(x * s, y * s + r as f64, w * s, 1.0, col);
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

    /// Draws the window centred in `w` x `h`: the head, the lock, the words, the meta line, the presses, the keys.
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
        let pad = hud.css(14.0);
        let lock_w = (w - pad * 4.0).min(hud.css(560.0));
        let lock_h = lock_w * LOCK_H / LOCK_W;
        let lh = |s: f64| hud.line_h(font, s) + hud.css(4.0);
        let win_w = lock_w + pad * 2.0;
        let win_h =
            pad * 2.0 + lh(1.2) + lh(0.85) + lock_h + pad + lh(1.0) * 2.0 + lh(0.9) + lh(1.0) + hud.css(10.0) + lh(0.8);
        let (x0, mut y) = ((w - win_w) / 2.0, ((h - win_h) / 2.0).max(4.0));
        hud.rect(out, x0, y, win_w, win_h, hex(0x14161b, 0.97));
        hud.frame(out, [x0, y, win_w, win_h], hud.css(2.0), hex(0x7a7260, 1.0));
        let mid = x0 + win_w / 2.0;
        y += pad;
        hud.text_c(out, font, &self.title(), mid, y, 1.2, hex(0xf3cf86, 1.0));
        y += lh(1.2);
        hud.text_c(out, font, &self.difficulty, mid, y, 0.85, hex(0x9a9486, 1.0));
        y += lh(0.85);
        let art: Art = upload_image(&self.paint(v, lock_w / LOCK_W, now), upload);
        self.canvas_rect = [x0 + pad, y, lock_w, lock_h];
        draw_art(out, art, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, self.canvas_rect);
        y += lock_h + pad;
        let col = match self.word.1 {
            WordTone::Plain => hex(0xe9e4d9, 1.0),
            WordTone::Good => hex(0xc9f0b0, 1.0),
            WordTone::Warn => hex(0xffd98a, 1.0),
            WordTone::Bad => hex(0xcf4a3a, 1.0),
        };
        for l in dfo_ui::text::wrap_text(&font.fnt, &self.word.0, (lock_w) / hud.u).into_iter().take(2) {
            hud.text_c(out, font, &l, mid, y, 1.0, col);
            y += lh(1.0);
        }
        y = y.max(self.canvas_rect[1] + lock_h + pad + lh(1.0) * 2.0);
        let meta = format!(
            "Lockpicks: {}    Pins set: {} of {}    Lockpicking {}",
            v.picks.max(0),
            v.next,
            v.pins.len(),
            v.skill
        );
        hud.text_c(out, font, &meta, mid, y, 0.9, hex(0xe9e4d9, 1.0));
        y += lh(0.9);
        let auto_on = !(self.out || v.done);
        let gap = hud.css(10.0);
        let widths = ["Auto attempt", "Leave"].map(|t| hud.text_w(font, t, 1.0) + hud.css(24.0));
        let mut bx = mid - (widths[0] + widths[1] + gap) / 2.0;
        let bh = lh(1.0) + hud.css(6.0);
        for (i, (label, bw)) in ["Auto attempt", "Leave"].into_iter().zip(widths).enumerate() {
            let r = [bx, y, bw, bh];
            let on = i == 1 || auto_on;
            hud.rect(out, r[0], r[1], r[2], r[3], hex(0x1c1f26, 1.0));
            hud.frame(out, r, hud.css(2.0), if on { hex(0xc08a3e, 1.0) } else { hex(0x4a463d, 1.0) });
            let tc = if on { hex(0xe9e4d9, 1.0) } else { hex(0x9a9486, 1.0) };
            hud.text_c(out, font, label, bx + bw / 2.0, y + (bh - hud.line_h(font, 1.0)) / 2.0, 1.0, tc);
            if i == 0 {
                self.auto_rect = r;
            } else {
                self.leave_rect = r;
            }
            bx += bw + gap;
        }
        y += bh + hud.css(6.0);
        let keys = hud.fit(font, &self.keys_line(v.pins.len()), 0.8, win_w - pad * 2.0);
        hud.text_c(out, font, &keys, mid, y, 0.8, hex(0x9a9486, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_cuts_match_the_js() {
        // lockpickWindow.js keyLength(1234, 0..3), worked by hand through Math.imul and >>> 0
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
