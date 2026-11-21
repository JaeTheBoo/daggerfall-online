//! The seizure of a fallen player's drop (src/scenes/wildSeizeHost.js `wildSeizeFrame`): a fall I saw whose own tab did
//! not take its drop is asked of the wild account in its place once due, and a passing failure is asked again
//! (dfo-arena `wild::hosts::seize_after`). The service decides what falls; this host only asks and keeps the queue.

use std::collections::BTreeMap;

use dfo_arena::wild::hosts::{seize_after, SeizeNext};

use super::{ask, HostFrame, HostOut};

/// One seizure owed: the fall receipt, its room, where the body fell (the room's frame), when it is due (ms) and its
/// tries so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Seize {
    pub receipt: String,
    pub room: String,
    pub at: Option<[f64; 3]>,
    pub due: f64,
    pub tries: u32,
    pub grace_waited: bool,
}

#[derive(Debug, Default)]
pub struct WildSeizeHost {
    /// Keyed by the receipt's drop key (`r`).
    owed: BTreeMap<String, Seize>,
    /// Asked and not yet answered.
    asked: BTreeMap<String, Seize>,
    /// The drop keys whose remains stand already (their tab took it): never seized again.
    pub remains: std::collections::BTreeSet<String>,
}

impl WildSeizeHost {
    /// A fall heard whose drop this tab may seize once `due` (ms); one owed or asked already keeps its own.
    pub fn owe(&mut self, key: &str, s: Seize) {
        if !self.asked.contains_key(key) {
            self.owed.entry(key.to_owned()).or_insert(s);
        }
    }

    pub fn owed(&self) -> usize {
        self.owed.len() + self.asked.len()
    }

    /// The rooms of the seizures owed, whose relays the frame asks whether they sign the collect.
    pub fn rooms(&self) -> impl Iterator<Item = &str> {
        self.owed.values().map(|s| s.room.as_str())
    }

    /// The frame: each due seizure leaves as a `wild fall` request (receipt, room, the collect flag when its room signs
    /// the collect, the body's place).
    pub fn frame(&mut self, f: &HostFrame, collect_at: impl Fn(&str) -> bool, out: &mut HostOut) {
        let now = f.wall_ms;
        let due: Vec<String> = self.owed.iter().filter(|(_, s)| now >= s.due).map(|(k, _)| k.clone()).collect();
        for k in due {
            let Some(s) = self.owed.remove(&k) else { continue };
            if self.remains.contains(&k) {
                continue;
            }
            let mut args = vec![s.receipt.clone(), s.room.clone(), u8::from(collect_at(&s.room)).to_string()];
            // shortcut: no body's place known falls back to the player's feet in the room's frame (campToWire), which
            // the app does not hold; the service then lays it at the receipt's own spot.
            if let Some(p) = s.at {
                args.extend(p.iter().map(|v| v.to_string()));
            }
            out.intents.push(ask("wild", "fall", args));
            self.asked.insert(k, s);
        }
    }

    /// The fall's answer by the receipt it was asked with.
    pub fn answered_receipt(&mut self, receipt: &str, deposit: bool, error: Option<&str>, now: f64) {
        let key = self.asked.iter().find(|(_, s)| s.receipt == receipt).map(|(k, _)| k.clone());
        if let Some(k) = key {
            self.answered(&k, deposit, error, now);
        }
    }

    /// The fall's answer: `deposit` true when it laid items (the deposit is the online driver's), else the error. A
    /// passing failure is owed again.
    pub fn answered(&mut self, key: &str, deposit: bool, error: Option<&str>, now: f64) {
        let Some(s) = self.asked.remove(key) else { return };
        if deposit {
            return;
        }
        if let SeizeNext::Due { at, tries, grace_waited } = seize_after(error, s.tries, s.grace_waited, now) {
            self.owed.insert(key.to_owned(), Seize { due: at, tries, grace_waited, ..s });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn a_due_seizure_is_asked_once_and_a_passing_failure_again() {
        let mut h = WildSeizeHost::default();
        let s = Seize { receipt: "rc".into(), room: "w1".into(), at: None, due: 1000.0, tries: 0, grace_waited: false };
        h.owe("k", s);
        assert_eq!(h.rooms().collect::<Vec<_>>(), vec!["w1"], "the owed room, for its relay's collect word");
        let mut out = HostOut::default();
        h.frame(&frame_at(500.0), |_| false, &mut out);
        assert!(out.intents.is_empty(), "not due yet");
        h.frame(&frame_at(1000.0), |_| true, &mut out);
        h.frame(&frame_at(1001.0), |_| true, &mut out);
        assert_eq!(out.intents, vec![ask("wild", "fall", vec!["rc".into(), "w1".into(), "1".into()])]);
        h.answered("k", false, Some("offline"), 1000.0);
        assert_eq!(h.owed(), 1);
        h.answered("k", false, Some("offline"), 1000.0);
        let mut out = HostOut::default();
        h.frame(&frame_at(6000.0), |_| false, &mut out);
        assert_eq!(out.intents.len(), 1, "asked again 5 s on");
        h.answered("k", false, Some("nope"), 6000.0);
        assert_eq!(h.owed(), 0, "given up");
    }
}
