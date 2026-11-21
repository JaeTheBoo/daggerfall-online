//! My pieces held in escrow and the collects I am owed (src/scenes/wildEscrowHost.js): an escrow of mine is asked back
//! once due, a killer's collect is asked for, and each answer is retried or let go by dfo-arena `wild::hosts`
//! (`escrow_after`, `collect_after`, `act_threw`). The lines are dfo-arena `wild::text`'s. What the service gives back
//! is the service's; the items it returns go into the pack by the online driver's answer, never decided here.

use std::collections::BTreeMap;

use dfo_arena::wild::hosts::{act_threw, collect_after, escrow_after, escrow_due, CollectNext, EscrowNext};
use dfo_arena::wild::text;

use super::{ask, HostFrame, HostOut};

#[derive(Clone, Debug, PartialEq)]
struct Escrow {
    name: Option<String>,
    killer: Option<String>,
    due: f64,
    tries: u32,
    busy: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Collect {
    receipt: String,
    due: f64,
    tries: u32,
    busy: bool,
}

#[derive(Debug, Default)]
pub struct WildEscrowHost {
    escrows: BTreeMap<String, Escrow>,
    collects: BTreeMap<String, Collect>,
    /// The session's escrows asked once (`wildAccount.escrows`).
    listed: bool,
}

/// A reclaim's or a collect's answer, as the online driver hands it back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub ok: bool,
    pub error: Option<String>,
    /// The session's own outcome is unknown (left to it).
    pub unknown: bool,
    /// The service's `wait` (s) on `escrow-wait`.
    pub wait: Option<f64>,
    /// The call threw.
    pub threw: bool,
}

impl WildEscrowHost {
    /// `held(e, {killer, name, say})`: an escrow of mine (`r`, its `back` second).
    #[allow(clippy::too_many_arguments)] // the service's answer's fields, as the JS takes them
    pub fn held(
        &mut self,
        r: &str,
        back_s: Option<f64>,
        killer: Option<&str>,
        name: Option<&str>,
        say: bool,
        now: f64,
        out: &mut HostOut,
    ) {
        if r.is_empty() || self.escrows.contains_key(r) {
            return;
        }
        let (due, minutes) = escrow_due(back_s, now);
        let e = Escrow { name: name.map(str::to_owned), killer: killer.map(str::to_owned), due, tries: 0, busy: false };
        self.escrows.insert(r.to_owned(), e);
        if say {
            out.says.push(text::held_note(killer, name, minutes));
        }
    }

    /// `collectHeard(cr, at)`: a killer's collect owed to me.
    pub fn collect_heard(&mut self, receipt: &str, r: &str) {
        if !r.is_empty() && !self.collects.contains_key(r) {
            let c = Collect { receipt: receipt.to_owned(), due: 0.0, tries: 0, busy: false };
            self.collects.insert(r.to_owned(), c);
        }
    }

    /// The frame: with a live session, ask the escrows once, then (alive, no death screen) each due reclaim and
    /// collect.
    pub fn frame(&mut self, f: &HostFrame, session: bool, alive: bool, out: &mut HostOut) {
        if !session {
            return;
        }
        if !self.listed {
            self.listed = true;
            out.intents.push(ask("wild", "escrows", Vec::new()));
        }
        if !alive {
            return;
        }
        let now = f.wall_ms;
        for (r, e) in self.escrows.iter_mut().filter(|(_, e)| !e.busy && now >= e.due) {
            e.busy = true;
            out.intents.push(ask("wild", "reclaim", vec![r.clone()]));
        }
        for c in self.collects.values_mut().filter(|c| !c.busy && now >= c.due) {
            c.busy = true;
            out.intents.push(ask("wild", "collect", vec![c.receipt.clone()]));
        }
    }

    /// The escrows list failed: ask it again next frame.
    pub fn list_failed(&mut self) {
        self.listed = false;
    }

    /// A reclaim's answer; `back` the item's long name when one came back.
    pub fn reclaimed(&mut self, r: &str, a: &Answer, back: Option<&str>, now: f64, out: &mut HostOut) {
        let Some(e) = self.escrows.get_mut(r) else { return };
        e.busy = false;
        if a.threw {
            (e.due, e.tries) = act_threw(e.tries, now);
            return;
        }
        match escrow_after(a.ok, a.error.as_deref(), a.unknown, a.wait, e.tries, now) {
            EscrowNext::Done => {
                let name = back.map(str::to_owned).or(e.name.clone());
                self.escrows.remove(r);
                out.says.push(text::held_back(name.as_deref()));
            }
            EscrowNext::Taken => {
                out.says.push(text::held_taken(e.killer.as_deref(), e.name.as_deref()));
                self.escrows.remove(r);
            }
            EscrowNext::Due { at, tries } => (e.due, e.tries) = (at, tries),
            EscrowNext::Drop => _ = self.escrows.remove(r),
        }
    }

    /// A collect's answer by the receipt it was asked with (the ask names the receipt, the queue its drop key).
    pub fn collected_receipt(&mut self, receipt: &str, a: &Answer, line: Option<String>, now: f64, out: &mut HostOut) {
        let r = self.collects.iter().find(|(_, c)| c.receipt == receipt).map(|(r, _)| r.clone());
        if let Some(r) = r {
            self.collected(&r, a, line, now, out);
        }
    }

    /// A collect's answer; `line` the line the item makes (policy or last gold, letter or the piece), from the
    /// answer's item.
    pub fn collected(&mut self, r: &str, a: &Answer, line: Option<String>, now: f64, out: &mut HostOut) {
        let Some(c) = self.collects.get_mut(r) else { return };
        c.busy = false;
        if a.threw {
            (c.due, c.tries) = act_threw(c.tries, now);
            return;
        }
        match collect_after(a.ok, a.error.as_deref(), a.unknown, c.tries, now) {
            CollectNext::Done => {
                self.collects.remove(r);
                out.says.extend(line);
            }
            CollectNext::Due { at, tries } => (c.due, c.tries) = (at, tries),
            CollectNext::Drop { late } => {
                self.collects.remove(r);
                if late {
                    out.says.push(text::collect_late());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn an_escrow_is_asked_back_when_due_and_said_back() {
        let mut h = WildEscrowHost::default();
        let mut out = HostOut::default();
        h.held("e1", Some(120.0), Some("Ann"), Some("Helm"), true, 0.0, &mut out);
        assert_eq!(out.says, vec![text::held_note(Some("Ann"), Some("Helm"), 2.0)]);
        let mut out = HostOut::default();
        h.frame(&frame_at(1000.0), true, true, &mut out);
        assert_eq!(out.intents, vec![ask("wild", "escrows", Vec::new())], "listed once, the escrow not due");
        let mut out = HostOut::default();
        h.frame(&frame_at(120_000.0), true, true, &mut out);
        h.frame(&frame_at(120_001.0), true, true, &mut out);
        assert_eq!(out.intents, vec![ask("wild", "reclaim", vec!["e1".into()])], "asked once while busy");
        let wait = Answer { error: Some("escrow-wait".into()), wait: Some(5.0), ..Answer::default() };
        h.reclaimed("e1", &wait, None, 120_000.0, &mut out);
        h.frame(&frame_at(126_001.0), true, true, &mut out);
        assert_eq!(out.intents.len(), 2);
        h.reclaimed("e1", &Answer { ok: true, ..Answer::default() }, None, 0.0, &mut out);
        assert_eq!(out.says, vec![text::held_back(Some("Helm"))]);
    }

    #[test]
    fn a_late_collect_is_said_and_let_go() {
        let mut h = WildEscrowHost::default();
        let mut out = HostOut::default();
        h.collect_heard("cr", "c1");
        h.frame(&frame_at(0.0), true, false, &mut out);
        assert_eq!(out.intents.len(), 1, "a dead frame asks nothing but the list");
        h.frame(&frame_at(0.0), true, true, &mut out);
        let late = Answer { error: Some("escrow-late".into()), ..Answer::default() };
        h.collected("c1", &late, None, 0.0, &mut out);
        assert_eq!(out.says, vec![text::collect_late()]);
    }
}
