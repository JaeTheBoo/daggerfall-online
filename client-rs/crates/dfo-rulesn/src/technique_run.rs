//! The technique key's runner, its two halves the host's doors do not hold (`src/combat/techniques.js`):
//! stepTechnique's aim (`run_aim`: a window holds the key, the presses and releases of the two keys, the aim held a
//! frame at a time, the release asked again and gone) and stepAct's swing (`run_swing`: the blow follows the feet and
//! the look to its hit, and ends with the machine at rest or given up), with execute's swing begun (`begin_swing`).
//!
//! The rest is dfo-combat `technique`'s: the refusal, the cooldowns, the aim itself and the blow. The host hands them
//! in as answers. The flight, the shot and the rain acts, and a press's price, stay the host's: `run_aim` answers
//! `Execute` and the host runs execute.

use dfo_combat::technique::blow::{Blow, BlowArc};
use dfo_combat::technique::runner::Refusal;

/// `SWING_GIVE_UP_S`: a swing the machine never took is let go after this long.
pub const SWING_GIVE_UP_S: f64 = 3.0;

/// The technique in hand for a key: its id and the piece it rides (the act keeps the piece it began with).
#[derive(Clone, Debug, PartialEq)]
pub struct HandKey {
    pub id: String,
    pub item: u64,
    /// `tech.aim`: the technique is aimed before it goes.
    pub aims: bool,
}

/// The keys' edges this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub pressed: bool,
    pub pressed2: bool,
    pub released: bool,
    pub released2: bool,
}

/// An aim held: the key that began it, how long, its hand and its target now.
#[derive(Clone, Debug, PartialEq)]
pub struct Aim<T> {
    pub key: u8,
    pub t: f64,
    pub hand: HandKey,
    pub target: T,
}

/// What a frame of `run_aim` did.
#[derive(Clone, Debug, PartialEq)]
pub enum AimOut<T> {
    /// Nothing to do, or an aim held on.
    Idle,
    /// An aim begun or set aside.
    Aim,
    /// A line said (a refusal, or a target out of reach).
    Say(String),
    /// The technique goes: the host runs execute with this hand and target (None for one not aimed).
    Execute { key: u8, hand: HandKey, target: Option<T> },
}

/// A swing in flight: its blow and its clock.
#[derive(Clone, Debug, PartialEq)]
pub struct SwingAct {
    pub t: f64,
    pub blow: Blow,
}

/// The runner's state: the keys last frame, the aim held and the swing in flight.
#[derive(Clone, Debug, PartialEq)]
pub struct TechRunner<T> {
    pub prev: bool,
    pub prev2: bool,
    pub aim: Option<Aim<T>>,
    pub swing: Option<SwingAct>,
}

impl<T> Default for TechRunner<T> {
    fn default() -> Self {
        Self { prev: false, prev2: false, aim: None, swing: None }
    }
}

impl<T: Clone> TechRunner<T> {
    /// A window holds the world: the aim set aside, and a key still down as it closes asks to be pressed again.
    pub fn blocked(&mut self) {
        self.aim = None;
        self.prev = true;
        self.prev2 = true;
    }

    /// The two keys' edges, held now against last frame.
    pub fn edges(&mut self, held: bool, held2: bool) -> Edges {
        let e = Edges {
            pressed: held && !self.prev,
            pressed2: held2 && !self.prev2,
            released: !held && self.prev,
            released2: !held2 && self.prev2,
        };
        self.prev = held;
        self.prev2 = held2;
        e
    }

    /// stepTechnique's aim, after the act's step: an aim held on (`step` seconds) or let go, else a press. `hand_of`
    /// the hand for a key; `refuse` the refusal for a key's hand (dfo-combat `refusal`); `aim_for` the target now;
    /// `target_ok` whether a target may be gone to (else the line why, None for OUT_OF_REACH_TEXT).
    #[allow(clippy::too_many_arguments)]
    pub fn run_aim(
        &mut self,
        step: f64,
        e: Edges,
        ready: bool,
        cancel: bool,
        hand_of: impl Fn(u8) -> Option<HandKey>,
        mut refuse: impl FnMut(Option<&HandKey>, u8) -> Option<Refusal>,
        mut aim_for: impl FnMut(&HandKey) -> T,
        target_ok: impl Fn(&T) -> Result<(), Option<String>>,
    ) -> AimOut<T> {
        let say = |r: Refusal| match r {
            Refusal::Silent => AimOut::Idle,
            Refusal::Say(s) => AimOut::Say(s),
        };
        if let Some(a) = &mut self.aim {
            a.t += step;
            let hand = hand_of(a.key);
            let same = hand.as_ref().is_some_and(|h| h.id == a.hand.id && h.item == a.hand.item);
            if !same || !ready || cancel {
                self.aim = None;
                return AimOut::Aim;
            }
            let hand = hand.unwrap_or_else(|| a.hand.clone());
            a.target = aim_for(&hand);
            if !(if a.key == 2 { e.released2 } else { e.released }) {
                return AimOut::Idle;
            }
            let Some(a) = self.aim.take() else { return AimOut::Idle };
            if let Some(why) = refuse(Some(&hand), a.key) {
                return say(why);
            }
            if let Err(why) = target_ok(&a.target) {
                return AimOut::Say(why.unwrap_or_else(|| OUT_OF_REACH_TEXT.into()));
            }
            return AimOut::Execute { key: a.key, hand, target: Some(a.target) };
        }
        if !e.pressed && !e.pressed2 {
            return AimOut::Idle;
        }
        let key = if e.pressed { 1 } else { 2 };
        let hand = hand_of(key);
        if let Some(why) = refuse(hand.as_ref(), key) {
            return say(why);
        }
        let Some(hand) = hand else { return AimOut::Idle };
        if hand.aims {
            let target = aim_for(&hand);
            self.aim = Some(Aim { key, t: 0.0, hand, target });
            return AimOut::Aim;
        }
        AimOut::Execute { key, hand, target: None }
    }

    /// execute's swing: its blow set on the weapon and the strike asked of the machine (`started`); the act begins
    /// only where the strike began (then the host pays its price). Answers whether it began.
    pub fn begin_swing(&mut self, blow: Blow, started: bool) -> bool {
        if started {
            self.swing = Some(SwingAct { t: 0.0, blow });
        }
        started
    }

    /// stepAct's swing, `dt` seconds on: held while paralyzed; the blow follows the feet to its hit (and the look, a
    /// blow on no one foe and not all round); ended with the machine at rest after it began, or given up. Answers the
    /// swing's end (its blow is taken off the weapon), or None while it goes on.
    pub fn run_swing(
        &mut self,
        dt: f64,
        paralyzed: bool,
        machine_idle: bool,
        feet: Option<[f64; 3]>,
        yaw: Option<f64>,
    ) -> Option<SwingAct> {
        if paralyzed {
            return None;
        }
        let a = self.swing.as_mut()?;
        a.t += dt;
        if a.blow.lane.is_none() {
            if let Some(f) = feet {
                a.blow.feet = Some(f);
                if a.blow.arc != BlowArc::All && a.blow.target.is_none() {
                    a.blow.yaw = yaw.unwrap_or(a.blow.yaw);
                }
            }
        }
        if (a.t > 0.0 && machine_idle) || a.t > SWING_GIVE_UP_S {
            return self.swing.take();
        }
        None
    }
}

/// `OUT_OF_REACH_TEXT`.
pub const OUT_OF_REACH_TEXT: &str = "Out of reach.";
