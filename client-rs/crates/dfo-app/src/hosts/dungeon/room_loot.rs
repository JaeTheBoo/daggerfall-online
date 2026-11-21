//! A dungeon room's shared containers, the claims side (src/scenes/roomLootHost.js `createRoomLoot`, its
//! `roomClaimTick`): this player's takes and puts the host has not answered, lapsed, said again and given up on the
//! frame, and a verdict's line as it lands. The rules are dfo-scenerules' (`room_claim_tick`, `room_verdict_line`);
//! the room's lists themselves (judging, composing, minting) wait on src/systems/roomLoot.js's port.

use dfo_intent::{Intent, UiAsk};
use dfo_scenerules::scenes::top::room_loot_host::{room_claim_tick, room_lapsed_text, room_verdict_line, Mine};

/// What the claims' frame hands the client.
#[derive(Debug, Default, PartialEq)]
pub struct RoomOut {
    /// Lines over the middle of the screen.
    pub lines: Vec<String>,
    /// The containers whose words go to the room again now (`roomSayNow`).
    pub say: Vec<String>,
    /// The containers to compose again (a lapse puts the piece back).
    pub compose: Vec<String>,
}

/// The room loot host's claims.
#[derive(Default)]
pub struct RoomLoot {
    mine: Vec<Mine>,
    /// The containers this client judges (it holds the room's seat).
    judged: Vec<String>,
    /// The layout body the corpse window shows (`corpse:N`).
    pub shown: Option<String>,
}

impl RoomLoot {
    /// A take (`claim`) or put said to the room at `now`.
    // shortcut: said, judge and open are the room containers' window doors (hosts/windows, not standing yet) and the
    // room seat's word, which no feed carries yet; the verdicts and the frame are fed (hosts::gs, hosts::dungeon).
    #[allow(dead_code)]
    pub fn said(&mut self, id: &str, canon: &str, claim: bool, now: f64) {
        let m =
            Mine { id: id.into(), canon: canon.into(), claim, at: now, said_at: now, lapsed: false, refused: false };
        self.mine.push(m);
    }

    /// Whether this client judges `canon` (the room's seat is its own).
    #[allow(dead_code)]
    pub fn judge(&mut self, canon: &str, on: bool) {
        self.judged.retain(|c| c != canon);
        if on {
            self.judged.push(canon.into());
        }
    }

    /// A verdict on claim `id`: `g` > 0 a grant; the line said for a refusal (none where a sibling was granted).
    pub fn verdict(&mut self, id: &str, g: f64, won_sibling: bool, refusal: Option<&str>) -> Option<String> {
        let at = self.mine.iter().position(|m| m.id == id)?;
        let m = self.mine.remove(at);
        if m.claim {
            room_verdict_line(g, won_sibling, refusal)
        } else {
            None
        }
    }

    /// `roomClaimTick(nowMs)`: `due` the containers roomSettle moved this frame.
    pub fn frame(&mut self, now: f64, due: &[String]) -> RoomOut {
        let judged = &self.judged;
        let tick = room_claim_tick(&mut self.mine, now, &|c| judged.iter().any(|j| j == c), due);
        RoomOut {
            lines: tick.lapsed.iter().map(|_| room_lapsed_text()).collect(),
            say: tick.resay,
            compose: tick.lapsed,
        }
    }

    /// The corpse window's presses (`corpse open <key>`, `take <row> <n>`, `close`) over a dungeon layout body
    /// (`corpse:N`), which the room's claims serve, not the game server's bodies. `window_free`: the corpse window is
    /// over no other body. A take leaves as a `room claim` request (its container, row and count); the seat judges it
    /// (judgeRoomClaim), never this client. Whether the press was this door's.
    pub fn door(&mut self, a: &UiAsk, window_free: bool, out: &mut Vec<Intent>) -> bool {
        match (a.verb.as_str(), a.args.first()) {
            ("open", Some(k)) if k.starts_with("corpse:") && window_free => self.shown = Some(k.clone()),
            ("take", _) => {
                let Some(canon) = self.shown.clone() else { return false };
                let row = a.args.first().and_then(|r| r.parse::<usize>().ok());
                let n = a.args.get(1).and_then(|n| n.parse::<f64>().ok()).unwrap_or(1.0);
                let Some(row) = row.filter(|_| n > 0.0 && n.is_finite()) else { return true };
                let args = vec![canon, row.to_string(), n.trunc().max(1.0).to_string()];
                out.push(crate::hosts::combat::ask("room", "claim", args));
            }
            ("close", _) if self.shown.is_some() => self.shown = None,
            _ => return false,
        }
        true
    }

    /// Claims in flight.
    #[allow(dead_code)]
    pub fn open(&self) -> usize {
        self.mine.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unanswered_take_is_said_again_then_lapses_with_its_line() {
        let mut r = RoomLoot::default();
        r.said("c1", "corpse:3", true, 0.0);
        assert_eq!(r.frame(1000.0, &[]), RoomOut::default());
        assert_eq!(r.frame(1600.0, &[]).say, vec!["corpse:3".to_string()]);
        let out = r.frame(4000.0, &[]);
        assert_eq!((out.lines.len(), out.compose), (1, vec!["corpse:3".to_string()]));
        assert!(r.frame(5000.0, &[]).lines.is_empty(), "lapsed once");
        assert_eq!(r.verdict("c1", 0.0, false, None).as_deref(), Some("Someone took that first."));
        assert_eq!(r.open(), 0);
    }

    #[test]
    fn a_container_this_client_judges_is_never_said_again() {
        let mut r = RoomLoot::default();
        r.judge("loot:1", true);
        r.said("p1", "loot:1", false, 0.0);
        assert!(r.frame(2000.0, &[]).say.is_empty());
        assert_eq!(r.verdict("p1", 1.0, false, None), None);
    }

    #[test]
    fn the_corpse_window_over_a_layout_body_asks_the_room_for_its_takes() {
        let press = |verb: &str, args: &[&str]| UiAsk {
            screen: "corpse".into(),
            verb: verb.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        };
        let (mut r, mut out) = (RoomLoot::default(), Vec::new());
        assert!(!r.door(&press("open", &["foeCorpse:4"]), true, &mut out), "the game server's body");
        assert!(!r.door(&press("open", &["corpse:3"]), false, &mut out), "the window is over another body");
        assert!(!r.door(&press("take", &["0", "1"]), true, &mut out));
        assert!(r.door(&press("open", &["corpse:3"]), true, &mut out));
        assert!(r.door(&press("take", &["2", "5"]), true, &mut out));
        assert_eq!(
            out,
            vec![crate::hosts::combat::ask("room", "claim", vec!["corpse:3".into(), "2".into(), "5".into()])]
        );
        assert!(r.door(&press("close", &[]), true, &mut out));
        assert_eq!(r.shown, None);
    }
}
