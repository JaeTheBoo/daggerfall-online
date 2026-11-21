//! The Witches' Festival in the streets (src/scenes/witchesHost.js `createWitchesHost`): the town the player stands in
//! asked for its Hearth Offerings (one ask in flight, again each OFFERING_REFRESH_MS and after every move of mine),
//! and an offering's press: its owner named, a take, a fill or a taking-in asked of the festival service. The words
//! are dfo-hosts `foes::witches`; what a bowl holds, a take and a fill are the service's (dfo-trades).
//!
//! Seams: the offerings' art at the homes' doors (world/witchesDecor.js, festivalArt.js) and the Wyrd Sister's window
//! are not stood here; the service's answers come back through [`WitchesHost::heard`].

use std::collections::BTreeMap;

use dfo_hosts::foes::witches::whose;
use dfo_society::guild_words::English;
use dfo_trades::festival::words::festival_refusal_text;

use super::{ask, HostFrame, HostOut};

/// witchesHost.js OFFERING_REFRESH_MS: a town's offerings are asked again this often, never every frame.
pub const OFFERING_REFRESH_MS: f64 = 60_000.0;

/// One offering the service named: its key, its owner and whether it is mine.
#[derive(Clone, Debug, PartialEq)]
pub struct Offering {
    pub key: String,
    pub owner: String,
    pub mine: bool,
}

#[derive(Debug, Default)]
struct Town {
    at: f64,
    asking: bool,
    list: Vec<Offering>,
}

#[derive(Debug, Default)]
pub struct WitchesHost {
    towns: BTreeMap<i64, Town>,
    /// The festival is live here (the service's word).
    pub live: bool,
}

impl WitchesHost {
    /// `frame()`: outdoors and online, the town under me (`map_id`) asked when due.
    pub fn frame(&mut self, f: &HostFrame, map_id: Option<i64>, online: bool, out: &mut HostOut) {
        let Some(id) = map_id.filter(|_| online && f.outside && self.live) else { return };
        let t = self.towns.entry(id).or_insert(Town { at: f64::NEG_INFINITY, ..Town::default() });
        if !t.asking && f.wall_ms - t.at >= OFFERING_REFRESH_MS {
            t.asking = true;
            t.at = f.wall_ms;
            out.intents.push(ask("festival", "offerings", vec![id.to_string()]));
        }
    }

    /// A town's offerings heard (None: the ask failed, asked again when due).
    pub fn heard(&mut self, map_id: i64, list: Option<Vec<Offering>>) {
        let t = self.towns.entry(map_id).or_default();
        t.asking = false;
        if let Some(l) = list {
            t.list = l;
        }
    }

    /// After a move of mine (a fill, a take, a taking-in): the town asked again at once.
    pub fn moved(&mut self, map_id: i64) {
        if let Some(t) = self.towns.get_mut(&map_id) {
            t.at = f64::NEG_INFINITY;
        }
    }

    /// `activate(key, mode, verb)`: `home_mine` the offering stands at my own home.
    pub fn activate(&mut self, key: &str, info: bool, home_mine: bool, verb: Option<&str>, out: &mut HostOut) -> bool {
        let Some(o) = self.towns.values().flat_map(|t| &t.list).find(|o| o.key == key) else { return false };
        if verb.is_none() && info {
            out.says.push(whose(&o.owner));
            return true;
        }
        let act = if home_mine {
            if verb == Some("takeIn") || !self.live {
                "takeIn"
            } else {
                "fill"
            }
        } else if o.mine {
            out.says.push(festival_refusal_text(&English, Some("own")));
            return true;
        } else {
            "take"
        };
        out.intents.push(ask("festival", act, vec![key.to_owned()]));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn a_town_is_asked_once_a_minute_and_again_after_a_move() {
        let mut h = WitchesHost { live: true, ..WitchesHost::default() };
        let mut out = HostOut::default();
        h.frame(&frame_at(0.0), Some(7), true, &mut out);
        h.frame(&frame_at(10.0), Some(7), true, &mut out);
        assert_eq!(out.intents.len(), 1, "one ask in flight");
        h.heard(7, Some(vec![Offering { key: "o1".into(), owner: "Ann".into(), mine: false }]));
        h.frame(&frame_at(30_000.0), Some(7), true, &mut out);
        assert_eq!(out.intents.len(), 1, "not yet due");
        h.moved(7);
        h.frame(&frame_at(30_001.0), Some(7), true, &mut out);
        assert_eq!(out.intents.len(), 2);
        assert!(h.activate("o1", true, false, None, &mut out));
        assert_eq!(out.says, vec![whose("Ann")]);
    }
}
