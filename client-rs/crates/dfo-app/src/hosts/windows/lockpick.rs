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

pub const UNPORTED: &[(&str, &str)] = &[
    ("lockpick", "src/systems/lockpick/lockpickSounds.js:createLockEar (the pick's sounds: no sound row in WinOut)"),
    ("lockpick", "src/world/actionSystem.js:lockpicked (the graph's door swung: the world's)"),
];

#[derive(Default)]
pub struct LockpickDoor {
    pub host: LockpickHost,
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
    fn key(&self) -> String {
        self.host.attempt.as_ref().map(|a| a.key.clone()).unwrap_or_default()
    }

    fn out_of(&self, ev: Vec<HostEvent>, gentle: bool) -> WinOut {
        let mut out = WinOut::default();
        for e in ev {
            match e {
                HostEvent::Say(s) | HostEvent::Line(s) => out.says.push(s),
                HostEvent::Overlay { what, seed, difficulty, .. } => {
                    out.lock = Some(Box::new(LockDoor { what, difficulty, seed, gentle, view: Default::default() }));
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

    // shortcut: a lock met is the activate path's and the window's break or open is no LockRequest yet; call these there.
    /// `begin`: a lock met, at the character's live Lockpicking and Agility; `gentle` the player's gentle-acts rule.
    #[allow(dead_code)]
    pub fn begin(&mut self, p: &Picker, a: LockAsk, gentle: bool) -> WinOut {
        let ev = self.host.begin(&English, p, a);
        self.out_of(ev, gentle)
    }

    /// The window's answer (`break` or `open`), sent to the world with the lock's key.
    #[allow(dead_code)]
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
}
