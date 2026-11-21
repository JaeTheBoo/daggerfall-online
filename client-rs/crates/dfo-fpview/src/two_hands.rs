//! The sprite lane's two hands, ported from src/combat/twoHands/twoHands.js and the display half of src/combat/twoHands/handsLaw.js: both
//! fists up, a pair of weapons, and the hands that pump on the run. A second hand is the same picture in the mirror:
//! each hand is placed as a right hand would be, and the hand drawn on the left of the screen is mirrored whole.
//!
//! Here: which record each hand draws and whether mirrored (the painted arm), the guard that draws the resting hand in
//! while the other strikes, the fists' bounce, the run's pump on the head bob's clock, and the rects the run draws.
//! Which hand a strike is thrown with and the off hand's odds and damage are rules (src/combat/twoHands/handsLaw.js strikeHandOf, DUAL,
//! offHand*), handed in as `strike_hand`, never decided here.
use dfo_mw::jsmath::{js_round, v8math};
use std::f64::consts::PI;

pub const NATIVE_W: f64 = 320.0;
pub const NATIVE_H: f64 = 200.0;

/// HANDS_MODE.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HandsMode {
    #[default]
    Single,
    Fists,
    Dual,
}

/// R or L.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    R,
    L,
}

impl Hand {
    pub fn other(self) -> Hand {
        match self {
            Hand::R => Hand::L,
            Hand::L => Hand::R,
        }
    }
}

pub fn two_handed(mode: HandsMode) -> bool {
    matches!(mode, HandsMode::Fists | HandsMode::Dual)
}

/// The strike a left hand throws keeps its way across the screen: its sweep right is the right hand's sweep left.
pub fn mirror_strike(state: &str) -> &str {
    match state {
        "StrikeLeft" => "StrikeRight",
        "StrikeRight" => "StrikeLeft",
        "StrikeDownLeft" => "StrikeDownRight",
        "StrikeDownRight" => "StrikeDownLeft",
        s => s,
    }
}

/// A sprite's texture coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uv {
    pub u0: f64,
    pub v0: f64,
    pub u1: f64,
    pub v1: f64,
}
/// The source rect read right to left.
pub const MIRROR_UV: Uv = Uv { u0: 1.0, v0: 0.0, u1: 0.0, v1: 1.0 };

/// A screen rect.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A rect mirrored about the middle of a screen `width` wide starting at `x0`.
pub fn mirror_rect(r: Rect, width: f64, x0: f64) -> Rect {
    Rect { x: x0 + (x0 + width) - (r.x + r.w), ..r }
}

/// Is a hand drawn on the left of the screen: the left hand, unless the player is left-handed.
pub fn hand_on_left(hand: Hand, left_handed: bool) -> bool {
    (hand == Hand::L) != left_handed
}

/// Which arm the bare hand's art (WEAPON10.CIF) paints in each record, as the screen shows it unflipped.
pub const MELEE_PAINTED_ARM: [Hand; 7] = [Hand::R, Hand::L, Hand::R, Hand::L, Hand::R, Hand::R, Hand::L];

/// The melee states by record (WeaponBasics' melee anims, Idle first).
pub const MELEE_STATES: [&str; 7] =
    ["Idle", "StrikeDown", "StrikeDownLeft", "StrikeLeft", "StrikeRight", "StrikeDownRight", "StrikeUp"];

/// strikePicture: which state's record a hand draws, and whether mirrored, so the arm on the screen is the hand that
/// throws the blow. `painted(state)` is the arm the art paints that state's record from.
pub fn strike_picture<'a>(
    hand: Hand,
    state: &'a str,
    left_handed: bool,
    painted: &dyn Fn(&str) -> Hand,
) -> (&'a str, bool) {
    let side = if hand_on_left(hand, left_handed) { Hand::L } else { Hand::R };
    if painted(state) == side {
        return (state, false);
    }
    let ms = mirror_strike(state);
    (ms, painted(ms) != side)
}

/// GUARD: the fists' tuck in design pixels, a weapon's lowering share of its height, the eases and the bounce.
pub mod guard {
    pub const IN: f64 = 10.0;
    pub const DOWN: f64 = 9.0;
    pub const LOWER: f64 = 0.12;
    pub const IN_TAU: f64 = 0.05;
    pub const OUT_TAU: f64 = 0.14;
    pub const BOUNCE_PX: f64 = 1.6;
    pub const BOUNCE_HZ: f64 = 1.15;
}

/// An exponential follower toward `target` with time constant `tau`.
pub fn ease_to(v: f64, target: f64, tau: f64, dt: f64) -> f64 {
    if !(tau > 0.0) {
        return target;
    }
    v + (target - v) * (1.0 - v8math::exp(-dt.max(0.0) / tau))
}

/// The guard's weight this frame: toward 1 while the other hand strikes.
pub fn guard_step(g: f64, other_striking: bool, dt: f64) -> f64 {
    let (target, tau) = if other_striking { (1.0, guard::IN_TAU) } else { (0.0, guard::OUT_TAU) };
    ease_to(g, target, tau, dt)
}

/// The guard's offset in design pixels for a hand at weight `g` drawn on the left (`left`) or right: toward the
/// middle and down (a weapon's `height` lowers it straight down), plus the fists' bounce, only ever down.
pub fn guard_offset(g: f64, left: bool, time: f64, bounce: f64, hand: Hand, height: Option<f64>) -> [f64; 2] {
    let to_mid = if left { 1.0 } else { -1.0 };
    let phase = if hand == Hand::L { PI } else { 0.0 };
    let b = if bounce > 0.0 {
        (1.0 - v8math::cos(time * 2.0 * PI * guard::BOUNCE_HZ + phase)) * guard::BOUNCE_PX * bounce
    } else {
        0.0
    };
    let height = height.filter(|h| h.is_finite());
    let down = height.map_or(guard::DOWN, |h| guard::LOWER * h);
    [if height.is_some() { 0.0 } else { to_mid * guard::IN * g }, down * g + b]
}

/// RUN_PUMP: the running arm's art and stroke, and the run's eases.
pub mod run_pump {
    pub const ARM_STATE: &str = "StrikeDownLeft";
    pub const ARM_FRAME: u32 = 1;
    pub const DROP: f64 = 1.05;
    pub const IN: f64 = 0.06;
    pub const OUT: f64 = 0.03;
    pub const SWAP: f64 = 0.5;
    pub const IN_TAU: f64 = 0.12;
    pub const OUT_TAU: f64 = 0.16;
    pub const PUNCH_TAU: f64 = 0.04;
    pub const MIN_SPEED: f64 = 1.0;
    pub const CATCH: f64 = 0.5;
    pub const AIR_GRACE: f64 = 0.6;
}
/// Metres a stride: the arms swing one stroke a step.
pub const RUN_STEP_M: f64 = 2.5;

/// The pump's phase from the head bob's timer: the right arm forward as the left foot is planted.
pub fn run_phase_of_bob(timer: f64) -> f64 {
    timer - PI / 2.0
}
fn stride_step(speed: f64, dt: f64) -> f64 {
    let sp = if speed.is_nan() { 0.0 } else { speed.max(0.0) };
    (sp * dt.max(0.0) * PI) / RUN_STEP_M
}
/// The stride's phase after `dt` at `speed`, with no bob to keep step with.
pub fn run_phase_step(phase: f64, speed: f64, dt: f64) -> f64 {
    (phase + stride_step(speed, dt)) % (2.0 * PI)
}
/// runPhaseFollow: the bob's phase while it is within CATCH of the stride's walk; else the walk sped up or slowed
/// toward it, the shorter way round. `bob` None with head bobbing off; `fresh` when nothing of the pump is drawn.
pub fn run_phase_follow(phase: f64, bob: Option<f64>, speed: f64, dt: f64, fresh: bool) -> f64 {
    let Some(bob) = bob.filter(|b| b.is_finite()) else { return run_phase_step(phase, speed, dt) };
    if fresh || !phase.is_finite() {
        return bob;
    }
    let walk = stride_step(speed, dt);
    let (lo, hi) = (walk * (1.0 - run_pump::CATCH), walk * (1.0 + run_pump::CATCH));
    let turn = 2.0 * PI;
    let off = bob - phase - turn * js_round((bob - phase) / turn);
    if off >= lo && off <= hi {
        return bob;
    }
    (phase + hi.min(lo.max(off))) % turn
}

/// The run kept through a hop: wanted on the ground, or aloft no longer than AIR_GRACE after it was wanted.
pub fn run_hands_kept(wanted: bool, aloft: bool, was_wanted: bool, air_seconds: f64) -> bool {
    wanted || (aloft && was_wanted && air_seconds <= run_pump::AIR_GRACE)
}

/// One hand's place in the pump: toward the middle (share of the view's width), down (share of the frame's height),
/// the arm's frame and the stroke (-1 back .. 1 forward).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pump {
    pub dx: f64,
    pub dy: f64,
    pub frame: u32,
    pub s: f64,
}
pub fn pump_of(phase: f64, hand: Hand) -> Pump {
    let s = v8math::sin(phase + if hand == Hand::L { PI } else { 0.0 });
    let (fwd, back) = (s.max(0.0), (-s).max(0.0));
    Pump {
        dx: run_pump::IN * fwd - run_pump::OUT * back,
        dy: (run_pump::DROP * (1.0 - s)) / 2.0,
        frame: run_pump::ARM_FRAME,
        s,
    }
}
/// The running weight this frame: up as a run starts, away as it ends, at once for a punch.
pub fn run_weight_step(w: f64, wanted: bool, punching: bool, dt: f64) -> f64 {
    if punching {
        return ease_to(w, 0.0, run_pump::PUNCH_TAU, dt);
    }
    if wanted {
        ease_to(w, 1.0, run_pump::IN_TAU, dt)
    } else {
        ease_to(w, 0.0, run_pump::OUT_TAU, dt)
    }
}

/// The fists' guard bounce comes and goes over this.
const BOUNCE_TAU: f64 = 0.3;
/// A hand on its way into or out of the run is this far under the view, in its own heights.
const BELOW: f64 = 0.15;

/// The run's answer for a frame.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RunIn {
    pub wanted: bool,
    pub punching: bool,
    pub speed: f64,
    /// The head bob's timer, None with head bobbing off.
    pub bob: Option<f64>,
}

/// The swing machine as a hand sees it (its state name and frame).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MachineView<'a> {
    pub state: &'a str,
    pub frame: u32,
}

/// The two hands' state (createTwoHands' `st`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TwoHands {
    pub mode: HandsMode,
    pub strike_hand: Option<Hand>,
    pub left_handed: bool,
    pub time: f64,
    /// R, L.
    pub guard: [f64; 2],
    pub bounce: f64,
    pub run_w: f64,
    pub run_phase: f64,
    pub run_wanted: bool,
    /// The hand whose punch was thrown off the running arm (its clone winds up from below the view).
    pub from_below: Option<Hand>,
}

fn hi(h: Hand) -> usize {
    match h {
        Hand::R => 0,
        Hand::L => 1,
    }
}

impl TwoHands {
    /// The frame: `strike` is the hand of the strike in flight (the server's and the law's answer), `standing` the
    /// body still.
    pub fn step(
        &mut self,
        dt: f64,
        mode: HandsMode,
        strike: Option<Hand>,
        left_handed: bool,
        run: Option<RunIn>,
        standing: bool,
    ) {
        let d = if dt.is_nan() { 0.0 } else { dt.clamp(0.0, 0.1) };
        self.mode = mode;
        self.left_handed = left_handed;
        match strike {
            Some(h) if Some(h) != self.strike_hand => {
                self.from_below = (self.run_w >= run_pump::SWAP).then_some(h);
            }
            None => self.from_below = None,
            _ => {}
        }
        self.strike_hand = strike;
        self.time += d;
        let two = two_handed(mode);
        for h in [Hand::R, Hand::L] {
            self.guard[hi(h)] = guard_step(self.guard[hi(h)], two && self.strike_hand == Some(h.other()), d);
        }
        let bounce_target = if mode == HandsMode::Fists && self.strike_hand.is_none() && standing { 1.0 } else { 0.0 };
        self.bounce = ease_to(self.bounce, bounce_target, BOUNCE_TAU, d);
        let r = run.unwrap_or_default();
        self.run_wanted = r.wanted;
        if self.run_wanted || self.run_w > 0.0 {
            self.run_phase = run_phase_follow(
                self.run_phase,
                r.bob.filter(|b| b.is_finite()).map(run_phase_of_bob),
                r.speed,
                d,
                !(self.run_w > 0.0),
            );
        }
        self.run_w = run_weight_step(self.run_w, self.run_wanted, r.punching, d);
        if !self.run_wanted && self.run_w < 1e-3 {
            self.run_w = 0.0;
        }
    }

    /// The arm the hands' art paints a melee record from: the bare hand's two arms with both fists up, else the right.
    pub fn painted_at(&self, record: usize) -> Hand {
        if self.mode == HandsMode::Fists {
            MELEE_PAINTED_ARM.get(record).copied().unwrap_or(Hand::R)
        } else {
            Hand::R
        }
    }
    pub fn painted(&self, state: &str) -> Hand {
        self.painted_at(MELEE_STATES.iter().position(|s| *s == state).unwrap_or(0))
    }
    fn side_of(&self, hand: Hand) -> Hand {
        if hand_on_left(hand, self.left_handed) {
            Hand::L
        } else {
            Hand::R
        }
    }
    /// A record is drawn in the mirror exactly when the arm it paints is not the hand's side.
    pub fn mirror_of(&self, hand: Hand, painted_side: Hand) -> bool {
        painted_side != self.side_of(hand)
    }
    fn mine(&self, hand: Hand, m: Option<&MachineView>) -> bool {
        m.is_some_and(|m| two_handed(self.mode) && self.strike_hand == Some(hand) && m.state != "Idle")
    }
    /// A hand's view of the machine: its picture's state and frame while the strike is its own, the idle otherwise.
    pub fn view<'a>(&self, hand: Hand, m: Option<&MachineView<'a>>) -> MachineView<'a> {
        match m {
            Some(m) if self.mine(hand, Some(m)) => {
                let (state, _) = strike_picture(hand, m.state, self.left_handed, &|s| self.painted(s));
                MachineView { state, frame: m.frame }
            }
            _ => MachineView { state: "Idle", frame: 0 },
        }
    }

    /// The guard's offset for a hand in canvas pixels, on the screen; a striking picture is never moved. `h` is the
    /// picture's drawn height (a pair's weapon lowers by its share of it).
    pub fn nudge(&self, hand: Hand, canvas: [f64; 2], h: Option<f64>, striking: bool) -> [f64; 2] {
        if striking {
            return [0.0, 0.0];
        }
        let height = h.filter(|h| self.mode == HandsMode::Dual && h.is_finite()).map(|h| (h * NATIVE_H) / canvas[1]);
        let [gx, gy] = guard_offset(
            self.guard[hi(hand)],
            hand_on_left(hand, self.left_handed),
            self.time,
            self.bounce,
            hand,
            height,
        );
        [(gx * canvas[0]) / NATIVE_W, (gy * canvas[1]) / NATIVE_H]
    }
    /// The same offset laid before a mirror: x turned about.
    pub fn nudge_before(&self, hand: Hand, canvas: [f64; 2], mirror: bool, h: Option<f64>, striking: bool) -> [f64; 2] {
        let [dx, dy] = self.nudge(hand, canvas, h, striking);
        [if mirror { -dx } else { dx }, dy]
    }

    /// The two hands in the order they are drawn: the one striking last.
    pub fn draw_order(&self) -> [Hand; 2] {
        if self.strike_hand == Some(Hand::L) {
            [Hand::R, Hand::L]
        } else {
            [Hand::L, Hand::R]
        }
    }

    /// One hand of a pair through the classic sprite: `quad` is FPSWeapon's own placement of the hand's view
    /// (unflipped). The rect to draw and whether the source is mirrored.
    pub fn classic_hand(&self, hand: Hand, canvas: [f64; 2], view: &MachineView, quad: Rect) -> (Rect, bool) {
        let mirror = self.mirror_of(hand, self.painted(view.state));
        let r = if mirror { mirror_rect(quad, canvas[0], 0.0) } else { quad };
        let [dx, dy] = self.nudge(hand, canvas, Some(quad.h), view.state != "Idle");
        (Rect { x: r.x + dx, y: r.y + dy, ..r }, mirror)
    }

    /// Where a hand rests on screen (the run's start and end): `rest` is its clone's pair rect or its classic idle
    /// rect. None outside a fists pair or with nothing shown.
    pub fn rest_rect(&self, hand: Hand, canvas: [f64; 2], rest: Option<Rect>) -> Option<Rect> {
        if self.mode != HandsMode::Fists {
            return None;
        }
        let rect = rest?;
        let mirror = self.mirror_of(hand, self.painted("Idle"));
        let r = if mirror { mirror_rect(rect, canvas[0], 0.0) } else { rect };
        let [dx, dy] = self.nudge(hand, canvas, None, false);
        Some(Rect { x: r.x + dx, y: r.y + dy, ..r })
    }

    /// The running hands' rects, in the order drawn, with whether each is mirrored. `idle` is the fist's idle quad,
    /// `rest(hand)` each hand's rest rect (rest_rect), `arm(frame)` the running arm's quad at a frame. Below the swap
    /// weight the rests lowered out of the view; above it the running arm pumped, rising from under the view.
    pub fn run_rects(
        &self,
        canvas: [f64; 2],
        idle: Rect,
        rest: &dyn Fn(Hand) -> Option<Rect>,
        arm: &dyn Fn(u32) -> Option<Rect>,
    ) -> Vec<(Hand, Rect, bool)> {
        let w = self.run_w;
        if !(w > 0.0) {
            return vec![];
        }
        let hands: Vec<Hand> = [Hand::R, Hand::L].into_iter().filter(|h| Some(*h) != self.strike_hand).collect();
        let under = |r: &Rect| canvas[1] + BELOW * r.h;
        if w < run_pump::SWAP {
            let k = w / run_pump::SWAP;
            return hands
                .into_iter()
                .filter_map(|hand| {
                    let r = rest(hand)?;
                    let mirror = self.mirror_of(hand, self.painted("Idle"));
                    Some((hand, Rect { y: r.y + (under(&r) - r.y) * k, ..r }, mirror))
                })
                .collect();
        }
        let k = (w - run_pump::SWAP) / (1.0 - run_pump::SWAP);
        let cx = idle.x + idle.w / 2.0;
        let mut drawn: Vec<(f64, Hand, Rect, bool)> = Vec::new();
        for hand in hands {
            let p = pump_of(self.run_phase, hand);
            let Some(q) = arm(p.frame) else { continue };
            let right = Rect { x: cx - q.w / 2.0 - p.dx * canvas[0], y: q.y + p.dy * q.h, w: q.w, h: q.h };
            let placed = if hand_on_left(hand, self.left_handed) { mirror_rect(right, canvas[0], 0.0) } else { right };
            let rect = Rect { y: placed.y + (under(&placed) - placed.y) * (1.0 - k), ..placed };
            drawn.push((p.s, hand, rect, self.mirror_of(hand, self.painted(run_pump::ARM_STATE))));
        }
        dfo_js::sort_by(&mut drawn, |a, b| a.0 - b.0);
        drawn.into_iter().map(|(_, h, r, m)| (h, r, m)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_resting_hand_tucks_in_while_the_other_strikes_and_the_run_eases_in() {
        let mut t = TwoHands::default();
        for _ in 0..30 {
            t.step(1.0 / 60.0, HandsMode::Fists, Some(Hand::R), false, None, true);
        }
        assert!(t.guard[1] > 0.99 && t.guard[0] < 1e-9, "{:?}", t.guard);
        let n = t.nudge(Hand::L, [640.0, 400.0], None, false);
        assert!(n[0] > 0.0 && n[1] > 0.0, "the left fist moves in toward the middle and down: {n:?}");
        assert_eq!(t.draw_order(), [Hand::L, Hand::R]);
        for _ in 0..120 {
            t.step(
                1.0 / 60.0,
                HandsMode::Fists,
                None,
                false,
                Some(RunIn { wanted: true, speed: 5.0, ..Default::default() }),
                false,
            );
        }
        assert!(t.run_w > 0.99);
        let idle = Rect { x: 400.0, y: 300.0, w: 120.0, h: 100.0 };
        let rects =
            t.run_rects([640.0, 400.0], idle, &|_| None, &|_| Some(Rect { x: 0.0, y: 200.0, w: 150.0, h: 200.0 }));
        assert_eq!(rects.len(), 2);
        assert!(rects.iter().any(|(h, r, _)| *h == Hand::L && r.x < 320.0), "the left arm is drawn on the left");
    }
}
