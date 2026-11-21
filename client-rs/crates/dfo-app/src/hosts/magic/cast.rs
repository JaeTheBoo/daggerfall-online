//! The page's side of src/scenes/gsMagicHost.js: a release the fight host asked for (`magic cast`) goes up on the
//! game server's socket as dfo-net's `cast` frame, where the server counts the spell; what the server says back
//! (its verdict, a refusal) is routed by the combat list's session (hosts/combat/gs.rs) and read here for the HUD.
//! The wire law is dfo-net's (`gs_hosts::magic::MagicHost`): this door only hands it the spell, the aim and the room.

use dfo_net::gs_hosts::magic::{Cast, CastCtx, MagicEvent, Spell, Token, SPELL_REFUSED_TEXT};
use dfo_net::gs_hosts::{HostEvent, Mode, RoomAt};
use dfo_sysa::mysticism::SILENCED_TEXT;
use serde_json::Value;

use crate::hosts::combat::gs::GsHostsHere;
use crate::online::CastFrame;

#[derive(Default)]
pub struct CastDoor {
    /// The last release's token id.
    tokens: u64,
}

impl CastDoor {
    /// `servedCasts().cast`: the book's spell `index` released from `eye` along `dir`, sent when a session stands, the
    /// book holds its record and the server counts it here. True when the frame went up.
    /// `frame` tells the eye and aim in a cell's or a building's room; without it only a dungeon's casts go up.
    #[allow(clippy::too_many_arguments)]
    pub fn send(
        &mut self,
        index: usize,
        eye: [f64; 3],
        dir: [f64; 3],
        mode: Mode,
        frame: Option<CastFrame>,
        book: &[Value],
        gs: &mut GsHostsHere,
    ) -> bool {
        let Some(session) = gs.session.as_mut() else { return false };
        let Some(record) = book.get(index).filter(|v| !v.is_null()) else { return false };
        let magic = &mut gs.hosts.magic;
        if !magic.casts_open() {
            return false;
        }
        // the eye is told in the room's frame here, so the wire's frame stands at its zero
        let (eye, dir) = frame.map_or((eye, dir), |f| f.tell(eye, dir));
        let told = RoomAt::At([0.0; 3]);
        let ctx = CastCtx { live: gs.hosts.foes.live(), mode, frame: frame.map(|_| &told), book };
        let spell = Spell { value: record, at: Some(index), gift_only: false };
        let cast = Cast { spell, eye, dir, free: false, elsewhere: false, item: None };
        self.tokens += 1;
        let mut token = Token { id: self.tokens, cost: None, served: None };
        magic.cast(&cast, Some(&mut token), &ctx, &mut |f: &Value| session.send_frame(f))
    }
}

/// What the magic host told the game this frame, as HUD lines: a refused cast's, which says the silence when the
/// player holds one (gsMagicHost.js told: `silenceBlocksCast(entity) ? silencedText() : SPELL_REFUSED_TEXT`).
// shortcut: `silenced` is MagicFeed's, which the online driver does not fill yet (the wire carries no activeEffects).
pub fn told_lines(told: &[HostEvent], silenced: bool) -> Vec<String> {
    let line = if silenced { SILENCED_TEXT } else { SPELL_REFUSED_TEXT };
    told.iter().filter(|e| matches!(e, HostEvent::Magic(MagicEvent::Refused))).map(|_| line.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn no_session_or_no_record_sends_nothing() {
        let mut gs = GsHostsHere::new(None, false);
        let book = vec![json!({ "index": 3, "rangeType": 2, "element": 0, "effects": [] })];
        assert!(!CastDoor::default().send(0, [0.0; 3], [0.0, 0.0, 1.0], Mode::Dungeon, None, &book, &mut gs));
        let mut gs = GsHostsHere::new(Some("ws://127.0.0.1:1"), false);
        assert!(!CastDoor::default().send(1, [0.0; 3], [0.0, 0.0, 1.0], Mode::Dungeon, None, &book, &mut gs));
    }

    #[test]
    fn a_refusal_reads_the_fizzle_line() {
        let told = [HostEvent::Magic(MagicEvent::Refused), HostEvent::Magic(MagicEvent::CastsOff)];
        assert_eq!(told_lines(&told, false), vec![SPELL_REFUSED_TEXT.to_string()]);
        assert_eq!(told_lines(&told, true), vec![SILENCED_TEXT.to_string()]);
    }
}
