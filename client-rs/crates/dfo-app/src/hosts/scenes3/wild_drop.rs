//! Taking my own drop after a fall in the open zone (src/scenes/wildDropHost.js `wildTakeDrop`): the receipt's drop
//! key is asked of the wild account once (a short keep of the keys asked), in the room the body lies in. The answer's
//! record (dfo-arena `wild::hosts::drop_taken_death`) and the pack's changes are the online driver's: the items
//! taken leave the pack by the service's word, never by this host.

use std::collections::VecDeque;

use dfo_arena::pvp::receipt::read_wild_receipt;
use serde_json::Value;

use super::{ask, HostOut};

/// `_wildTaking`'s cap.
const TAKING_MAX: usize = 32;

#[derive(Debug, Default)]
pub struct WildDropHost {
    taking: VecDeque<String>,
}

impl WildDropHost {
    /// `wildTakeDrop(rc, room)`: `session` live and not lost, `room` the receipt's room or the body's.
    pub fn take(&mut self, rc: &Value, room: Option<&str>, session: bool, out: &mut HostOut) -> bool {
        let key = read_wild_receipt(rc).and_then(|r| r.claims.get("r").and_then(Value::as_str).map(str::to_owned));
        let (Some(key), Some(room)) = (key, room) else { return false };
        if !session || self.taking.contains(&key) {
            return false;
        }
        self.taking.push_back(key);
        if self.taking.len() > TAKING_MAX {
            self.taking.pop_front();
        }
        out.intents.push(ask("wild", "drop", vec![rc.to_string(), room.to_owned()]));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_receipt_or_no_room_asks_nothing() {
        let mut h = WildDropHost::default();
        let mut out = HostOut::default();
        assert!(!h.take(&Value::String("junk".into()), Some("w1"), true, &mut out));
        assert!(!h.take(&Value::Null, None, true, &mut out));
        assert!(out.intents.is_empty());
    }
}
