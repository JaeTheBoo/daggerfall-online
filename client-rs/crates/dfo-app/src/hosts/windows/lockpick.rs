//! The lockpick's door (src/scenes/lockpickHost.js, dfo-trades' [`LockpickHost`]): a lock met in Steal mode opens the
//! lockpick window (dfo-ui-desk's `lockpick`) over its seed and look-at text, or says the character carries no pick.
//! The window's answers (a pick snapped, the lock opened) and the opened lock's tail (the door entered, the graph's
//! door swung, the Thieves Guild's tally) go to the world as presses: the pick spent and the skill tallied are its.

use dfo_items::Item;
use dfo_society::guild_words::English;
use dfo_trades::lockpick::host::{HostEvent, LockAsk, LockpickHost, Picker, Tail};

use super::{ask, WinOut};
use crate::panels::desk::LockDoor;
use crate::panels::PanelId;

pub const SCREEN: &str = "lockpick";

/// src/ui/lockpickWindow.js LOCK_WORDS.gentlePress.
const GENTLE_PRESS: &str = "Gentle work is on, so the pins are not lifted one by one. Use Auto attempt.";

pub const UNPORTED: &[(&str, &str)] = &[];

// pkg-winrows-smallports
/// src/ui/lockpickWindow.js LOCK_WORDS for a machine answer (lockpickAct.js's keys), `left` the picks after a snap.
pub fn lock_word(answer: &str, left: i64) -> Option<String> {
    answer_of(answer).map(|a| dfo_ui_desk::lockpick::answer_words(a, left).0)
}

/// The machine's answer word as the window takes it.
fn answer_of(answer: &str) -> Option<dfo_ui_desk::lockpick::Answer> {
    use dfo_ui_desk::lockpick::Answer as A;
    Some(match answer {
        "lift" => A::Lift,
        "springy" => A::Springy,
        "set" => A::Set,
        "false-set" => A::FalseSet,
        "already" => A::Already,
        "slip" => A::Slip,
        "break" => A::Break,
        "open" => A::Open,
        "none" => A::None,
        _ => return None,
    })
}

#[derive(Default)]
pub struct LockpickDoor {
    pub host: LockpickHost,
    /// The window's door as last fed (its view refreshed from the attempt's tumblers each press and frame).
    door: Option<LockDoor>,
    /// The page clock at the last frame, ms.
    last_ms: Option<f64>,
    /// The die's state (xorshift).
    die: u64,
    // pkg-winrows-locksig: the machine's answers this frame, for the ear (lock_meet.rs createLockEar)
    pub heard: Vec<String>,
}

/// The tail's name on the wire.
fn tail_word(t: &Tail) -> &'static str {
    match t {
        Tail::Plain => "plain",
        Tail::FrontDoor => "frontDoor",
        Tail::Graph { .. } => "graph",
    }
}

impl LockpickDoor {
    pub fn key(&self) -> String {
        self.host.attempt.as_ref().map(|a| a.key.clone()).unwrap_or_default()
    }

    fn out_of(&mut self, ev: Vec<HostEvent>, gentle: bool) -> WinOut {
        let mut out = WinOut::default();
        for e in ev {
            match e {
                HostEvent::Say(s) | HostEvent::Line(s) => out.says.push(s),
                HostEvent::Overlay { what, seed, difficulty, .. } => {
                    let d = LockDoor { what, difficulty, seed, gentle, view: self.view(), answer: None };
                    self.door = Some(d.clone());
                    self.die = u64::from(seed) | 1;
                    out.lock = Some(Box::new(d));
                }
                HostEvent::Mount => out.opens.push(PanelId::Lockpick),
                HostEvent::OnOpen | HostEvent::Enter | HostEvent::Lockpicked => {
                    let tail = self.host.attempt.as_ref().map_or("plain", |a| tail_word(&a.tail));
                    out.intents.push(ask(SCREEN, "opened", &[&self.key(), tail]));
                }
                _ => {}
            }
        }
        out
    }

    /// The tumblers as the window reads them (src/ui/lockpickWindow.js `drawMeta`/`paint` read `act.state()`).
    fn view(&self) -> dfo_ui_desk::lockpick::LockView {
        use dfo_trades::lockpick::Phase;
        use dfo_ui_desk::lockpick::{LockView, Pin, PinPhase};
        let Some(a) = self.host.attempt.as_ref() else { return LockView::default() };
        let act = &a.act;
        let pins = act
            .pins
            .iter()
            .map(|p| Pin {
                phase: match p.phase {
                    Phase::Set => PinPhase::Set,
                    Phase::Rise | Phase::Hang => PinPhase::Rising,
                    _ => PinPhase::Rest,
                },
                y: p.y,
                spool: p.spool,
                false_set: p.false_set,
            })
            .collect();
        let binding = act.binding();
        LockView {
            pins,
            pos: act.pos,
            next: act.next,
            done: act.done,
            open: act.open,
            sense: act.sense,
            binding: (binding >= 0).then_some(binding as usize),
            last_pin: (act.last_pin >= 0).then_some(act.last_pin as usize),
            picks: 0,
            skill: 0,
        }
    }

    /// The window's door again with its view refreshed.
    fn fed(&self) -> Option<Box<LockDoor>> {
        let mut d = self.door.clone()?;
        let picks = d.view.picks;
        let skill = d.view.skill;
        d.view = self.view();
        (d.view.picks, d.view.skill) = (picks, skill);
        Some(Box::new(d))
    }

    // shortcut: the die is a local xorshift seeded by the lock's seed, not the JS's Math.random; upgrade if the world
    // ever rolls the presses itself.
    fn roll(&mut self) -> f64 {
        let mut x = self.die.max(1);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.die = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A window press (src/ui/lockpickWindow.js `doAct`: move, aim, press, auto) run on the attempt's own tumblers
    /// (src/systems/lockpick/lockpickAct.js); a `break` or `open` answer goes to the world (`deps.onAnswer`) with the
    /// lock's key, which spends the pick and opens the lock. Gentle work takes only Auto (`gentleWord` otherwise).
    // CLIENT-DECIDES: the tumblers' timing and rolls are the window's, as in the JS; the world rules the pick spent.
    pub fn act(&mut self, verb: &str, arg: f64) -> WinOut {
        let gentle = self.door.as_ref().is_some_and(|d| d.gentle);
        if self.host.attempt.is_none() || self.door.is_none() {
            return WinOut::default();
        }
        if gentle && verb != "Auto" {
            return WinOut { says: vec![GENTLE_PRESS.into()], ..Default::default() };
        }
        let answer = {
            let mut rolls = Vec::new();
            for _ in 0..4 {
                rolls.push(self.roll());
            }
            let mut it = rolls.into_iter();
            let mut rng = move || it.next().unwrap_or(0.5);
            let act = &mut self.host.attempt.as_mut().unwrap().act;
            match verb {
                "Move" => {
                    act.move_by(arg);
                    None
                }
                "Aim" => {
                    act.aim(arg);
                    None
                }
                "Press" => act.press(&mut rng),
                "Auto" => act.auto(&mut rng),
                _ => None,
            }
        };
        // the window hears the answer (its words and moment), and tells a break or an open back as its `Break`/`Open`
        // pkg-winrows-locksig
        self.heard.extend(answer.map(str::to_string));
        if let (Some(d), Some(a)) = (self.door.as_mut(), answer.and_then(answer_of)) {
            d.answer = Some((d.answer.map_or(1, |(n, _)| n + 1), a));
        }
        let mut out = WinOut { lock: self.fed(), ..Default::default() };
        // pkg-winrows-smallports: src/ui/lockpickWindow.js LOCK_WORDS[answer] (dfo-ui-desk answer_words), said; a snap
        // counts the picks the door holds less the one gone.
        if let Some(line) = answer.and_then(|a| {
            let left = self.door.as_ref().map_or(0, |d| d.view.picks - 1).max(0);
            lock_word(a, left)
        }) {
            out.says.push(line);
        }
        out
    }

    /// One frame (src/ui/lockpickWindow.js's loop: `act.tick(dt)`): the moving pins go on while the window is up.
    pub fn frame(&mut self, now_ms: f64) -> WinOut {
        let dt = self.last_ms.map_or(0.0, |l| (now_ms - l) / 1000.0);
        self.last_ms = Some(now_ms);
        let busy = self.host.busy();
        let Some(a) = self.host.attempt.as_mut() else { return WinOut::default() };
        if self.door.is_none() || a.act.done || !busy {
            return WinOut::default();
        }
        a.act.tick(dt);
        WinOut { lock: self.fed(), ..Default::default() }
    }

    /// `begin`: a lock met, at the character's live Lockpicking and Agility; `gentle` the player's gentle-acts rule.
    pub fn begin(&mut self, p: &Picker, a: LockAsk, gentle: bool) -> WinOut {
        let ev = self.host.begin(&English, p, a);
        self.out_of(ev, gentle)
    }

    /// The window's answer (`break` or `open`), sent to the world with the lock's key.
    pub fn answer(&mut self, items: &mut Vec<Item>, a: &str) -> WinOut {
        let key = self.key();
        self.host.answer(items, a);
        WinOut { intents: vec![ask(SCREEN, a, &[&key])], ..Default::default() }
    }

    /// The window shut (`onClose`): an opened lock's tail asked of the world. The graph's door is the world's to
    /// swing, so its own result hook waits on the world's answer.
    pub fn close(&mut self, by_self: bool, alive: bool) -> WinOut {
        let ev = self.host.close(by_self, alive, &mut || false);
        self.out_of(ev, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_trades::lockpick::item::{LOCKPICK_GROUP, LOCKPICK_TEMPLATE};

    #[test]
    fn no_pick_is_said_and_a_lock_opens_its_window() {
        let mut d = LockpickDoor::default();
        let mut none = Vec::new();
        let p = Picker { items: &mut none, level: 1.0, skill: 30.0, agility: 50.0 };
        let a =
            || LockAsk { lock: 5.0, chance: 50.0, key: "k".into(), what: None, exterior: true, tail: Tail::FrontDoor };
        let out = d.begin(&p, a(), false);
        assert!(out.opens.is_empty() && out.says.len() == 1, "{out:?}");
        let mut items = vec![Item::new(LOCKPICK_GROUP, LOCKPICK_TEMPLATE)];
        let p = Picker { items: &mut items, level: 1.0, skill: 30.0, agility: 50.0 };
        let out = d.begin(&p, a(), false);
        assert_eq!(out.opens, vec![PanelId::Lockpick]);
        assert_eq!(out.lock.map(|l| l.seed), Some(dfo_trades::lockpick::lock_seed("k")));
        assert_eq!(d.answer(&mut items, "open").intents, vec![ask(SCREEN, "open", &["k"])]);
        assert_eq!(d.close(true, true).intents, vec![ask(SCREEN, "opened", &["k", "frontDoor"])]);
    }

    // pkg-winrows-smallports
    #[test]
    fn the_answers_carry_the_js_words() {
        assert_eq!(lock_word("set", 0).as_deref(), Some("Click. The pin sets."));
        assert_eq!(lock_word("break", 2).as_deref(), Some("Your lockpick snaps! 2 left."));
        assert_eq!(lock_word("break", 0).as_deref(), Some("Your last lockpick snaps!"));
        assert_eq!(
            lock_word("false-set", 0).as_deref(),
            Some("A false set. That pin is a spool, cut narrow so it catches early. Lift it and set it again.")
        );
        assert_eq!(lock_word("bogus", 0), None);
    }
}
