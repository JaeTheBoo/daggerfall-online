//! The gun lab's machine (`src/combat/gun/gunMachine.js`) and the pistols' pair (`src/combat/gun/pistolPair.js`).

use super::sheet::{FIRE_FRAMES, PISTOL_STRIP};

/// A gun machine's state: Idle, then Firing (its frames at `fps`), then Cooling (the reload), then Idle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunState {
    /// Loaded and waiting for the trigger.
    Idle,
    /// The shot's frames play.
    Firing,
    /// The reload runs.
    Cooling,
}

impl GunState {
    /// The JS name of the state.
    pub fn name(self) -> &'static str {
        match self {
            GunState::Idle => "Idle",
            GunState::Firing => "Firing",
            GunState::Cooling => "Cooling",
        }
    }
}

/// What one step of a gun machine produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunEvent {
    /// The shot reached its hit frame.
    Hit,
    /// The reload finished.
    Ready,
}

impl GunEvent {
    /// The JS name of the event.
    pub fn name(self) -> &'static str {
        match self {
            GunEvent::Hit => "hit",
            GunEvent::Ready => "ready",
        }
    }
}

/// `createGunMachine`: one shot of `frames` frames at `fps`, a hit on `hit_frame`, then a reload of `cooldown_ms`.
#[derive(Clone, Debug, PartialEq)]
pub struct GunMachine {
    /// Where the cycle is.
    pub state: GunState,
    /// The frame drawn while Firing; 0 otherwise.
    pub frame: f64,
    /// Frames a second while Firing.
    pub fps: f64,
    /// The reload, ms.
    pub cooldown_ms: f64,
    /// The frame the shot's hit lands on.
    pub hit_frame: f64,
    /// The cycle's length in frames.
    pub frames: f64,
    /// The trigger is held: an Idle step fires.
    pub trigger: bool,
    /// Shots fired so far.
    pub shots: u64,
    /// Seconds into the shot (`_t`).
    pub t: f64,
    /// Milliseconds into the reload (`_cool`).
    pub cool: f64,
    /// The hit of this shot has landed (`_hitThisShot`).
    pub hit_this_shot: bool,
}

impl Default for GunMachine {
    fn default() -> Self {
        GunMachine::new(14.0, 1700.0, 1.0, FIRE_FRAMES)
    }
}

impl GunMachine {
    /// `createGunMachine({ fps, cooldownMs, hitFrame, frames })`; the JS defaults are `Default`.
    pub fn new(fps: f64, cooldown_ms: f64, hit_frame: f64, frames: f64) -> Self {
        GunMachine {
            state: GunState::Idle,
            frame: 0.0,
            fps,
            cooldown_ms,
            hit_frame,
            frames,
            trigger: false,
            shots: 0,
            t: 0.0,
            cool: 0.0,
            hit_this_shot: false,
        }
    }

    /// How far into the reload, ms; 0 outside Cooling.
    pub fn cooled_ms(&self) -> f64 {
        if self.state == GunState::Cooling {
            self.cool
        } else {
            0.0
        }
    }

    /// Pull the trigger: false while a shot or a reload runs (the one-shot cannot be replaced).
    pub fn fire(&mut self) -> bool {
        if self.state != GunState::Idle {
            return false;
        }
        self.state = GunState::Firing;
        self.frame = 0.0;
        self.t = 0.0;
        self.hit_this_shot = false;
        self.shots += 1;
        true
    }

    /// Advance `dt` seconds; answers the hit on the hit frame, ready when the reload ends.
    pub fn step(&mut self, dt: f64) -> Option<GunEvent> {
        let mut event = None;
        match self.state {
            GunState::Firing => {
                self.t += dt;
                let adv = (self.t * self.fps + 1e-9).floor();
                self.frame = adv.min(self.frames - 1.0);
                if !self.hit_this_shot && self.frame >= self.hit_frame {
                    self.hit_this_shot = true;
                    event = Some(GunEvent::Hit);
                }
                if adv >= self.frames {
                    self.state = GunState::Cooling;
                    self.cool = 0.0;
                    self.frame = 0.0;
                }
            }
            GunState::Cooling => {
                self.cool += dt * 1000.0;
                if self.cool >= self.cooldown_ms {
                    self.state = GunState::Idle;
                    event = Some(GunEvent::Ready);
                }
            }
            GunState::Idle => {
                if self.trigger {
                    self.fire();
                }
            }
        }
        event
    }
}

/// A hand: right or left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// The right hand (`'R'`).
    R,
    /// The left hand (`'L'`).
    L,
}

impl Hand {
    /// The other hand (`otherHand`).
    pub fn other(self) -> Hand {
        match self {
            Hand::R => Hand::L,
            Hand::L => Hand::R,
        }
    }
    /// `'R'` or `'L'`.
    pub fn name(self) -> &'static str {
        match self {
            Hand::R => "R",
            Hand::L => "L",
        }
    }
}

/// `PAIR_TRIGGER`: how the trigger is pulled with a pistol in each hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairTrigger {
    /// One pistol, the used hand.
    Single,
    /// The flurry law: the lead opens, a pull inside the flurry window is the other hand's.
    Alternate,
    /// Both barrels on one pull.
    Volley,
    /// Each hand its own button: the left mouse button the right hand, the right button the left.
    PerHand,
}

/// The flurry window (`src/combat/twoHands/handsLaw.js` FLURRY_WINDOW), seconds.
const FLURRY_WINDOW: f64 = 0.75;

/// The shot a pull fired: its hand, whether the off hand's, whether a flurry's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PairShot {
    /// The hand that fired.
    pub hand: Hand,
    /// It is not the lead hand.
    pub off: bool,
    /// The flurry law named it.
    pub flurry: bool,
}

/// `createPair`: two gun machines and the rule for which one a pull fires.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    /// How a pull fires.
    pub trigger: PairTrigger,
    /// The hand that opens an exchange.
    pub lead: Hand,
    /// The right pistol.
    pub r: GunMachine,
    /// The left pistol.
    pub l: GunMachine,
    /// The pair's own clock, seconds.
    pub t: f64,
    /// The hand that fired last.
    pub last: Option<Hand>,
    /// When the last shot's frames ended (-Infinity before any).
    pub last_end: f64,
    /// The draw order, most recent last.
    pub order: [Hand; 2],
    /// The last shot fired.
    pub last_shot: Option<PairShot>,
}

impl Pair {
    /// `createPair({ trigger, lead, fps, cooldownMs, hitFrame })`, the cycle the Pistolet strip's.
    pub fn new(trigger: PairTrigger, lead: Hand, fps: f64, cooldown_ms: f64, hit_frame: f64) -> Self {
        let m = GunMachine::new(fps, cooldown_ms, hit_frame, PISTOL_STRIP.frames);
        Pair {
            trigger,
            lead,
            r: m.clone(),
            l: m,
            t: 0.0,
            last: None,
            last_end: f64::NEG_INFINITY,
            order: [Hand::L, Hand::R],
            last_shot: None,
        }
    }

    /// A hand's machine.
    pub fn machine(&self, h: Hand) -> &GunMachine {
        match h {
            Hand::R => &self.r,
            Hand::L => &self.l,
        }
    }

    fn machine_mut(&mut self, h: Hand) -> &mut GunMachine {
        match h {
            Hand::R => &mut self.r,
            Hand::L => &mut self.l,
        }
    }

    fn loaded(&self, h: Hand) -> bool {
        self.machine(h).state == GunState::Idle
    }

    fn since_last(&self) -> f64 {
        match self.last {
            Some(h) if self.machine(h).state == GunState::Firing => 0.0,
            _ => self.t - self.last_end,
        }
    }

    /// `strikeHandOf` in Dual mode (`src/combat/twoHands/handsLaw.js`): the hand to strike and whether it is a flurry's.
    // hands::strike_hand_of in Dual mode, on this pair's own Hand type
    fn flurry_hand(&self) -> (Hand, bool) {
        let since = self.since_last();
        match self.last {
            Some(last) if since <= FLURRY_WINDOW => (last.other(), true),
            _ => (self.lead, false),
        }
    }

    fn shoot(&mut self, h: Hand, flurry: bool) -> bool {
        if !self.machine_mut(h).fire() {
            return false;
        }
        self.last = Some(h);
        self.order = [h.other(), h];
        self.last_shot = Some(PairShot { hand: h, off: h != self.lead, flurry });
        true
    }

    /// The hands a pull of `button` (0 left mouse, 2 right) would fire, before the loaded check.
    pub fn pick(&self, button: u8) -> Vec<Hand> {
        match self.trigger {
            PairTrigger::Single => vec![self.lead],
            PairTrigger::Volley => vec![self.lead, self.lead.other()],
            PairTrigger::PerHand => vec![if button == 2 { Hand::L } else { Hand::R }],
            PairTrigger::Alternate => vec![self.flurry_hand().0],
        }
    }

    /// A pull of the trigger; answers the hands that fired. Alternate falls to the loaded hand when the named one
    /// is reloading.
    pub fn pull(&mut self, button: u8) -> Vec<Hand> {
        let mut fired = Vec::new();
        if self.trigger == PairTrigger::Alternate {
            let (named, flurry) = self.flurry_hand();
            let h = if self.loaded(named) {
                Some(named)
            } else if self.loaded(named.other()) {
                Some(named.other())
            } else {
                None
            };
            if let Some(h) = h {
                if self.shoot(h, flurry) {
                    fired.push(h);
                }
            }
            return fired;
        }
        for h in self.pick(button) {
            if self.shoot(h, false) {
                fired.push(h);
            }
        }
        fired
    }

    /// `fireHand`: one named hand, if it is loaded.
    pub fn fire_hand(&mut self, h: Hand) -> Vec<Hand> {
        if self.loaded(h) && self.shoot(h, false) {
            vec![h]
        } else {
            Vec::new()
        }
    }

    /// Both machines on one clock; answers each hand's event, right then left.
    pub fn step(&mut self, dt: f64) -> [Option<GunEvent>; 2] {
        self.t += dt;
        let mut out = [None, None];
        for (i, h) in [Hand::R, Hand::L].into_iter().enumerate() {
            let was_firing = self.machine(h).state == GunState::Firing;
            out[i] = self.machine_mut(h).step(dt);
            if was_firing && self.machine(h).state != GunState::Firing && self.last == Some(h) {
                self.last_end = self.t;
            }
        }
        out
    }

    /// The hands drawn: one in Single, both otherwise.
    pub fn hands(&self) -> Vec<Hand> {
        if self.trigger == PairTrigger::Single {
            vec![self.lead]
        } else {
            vec![Hand::R, Hand::L]
        }
    }
}
