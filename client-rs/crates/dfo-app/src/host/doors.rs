//! The served doors: each JS module's one setter and its readers (src/systems/standingOwed.js, src/systems/servedCasts.js,
//! src/systems/classicLootFrame.js, src/systems/item/craftDoor.js, src/systems/spell/curseBookDoor.js with src/systems/spell/curseBookAsk.js, src/systems/ledDoor.js, src/systems/proofTold.js,
//! src/systems/decor/homeDecorCap.js, src/systems/eliteGates/spireKit.js, src/net/wild/wildInsureSlot.js), as one struct the client owns.
//! A served row comes in through [`Doors::serve`], keyed by the JS setter's name; a retry goes out from
//! [`Doors::frame`]. The checks are the JS's own, so a bad row reads as the JS reads it.
//! The online driver serves the room stood in and the seat's word on the open world, and runs the frame; a reader
//! marked `allow(dead_code)` waits on the host that reads it.

use std::collections::{HashMap, VecDeque};

use dfo_intent::{Intent, UiAsk};
use dfo_net::rooms::is_cell_room;
use dfo_rulesc::net::realm::piece_book_shape::piece_uid_ok;
use dfo_rulesc::net::realm::proof_book::proof_valid;
use serde_json::Value;

/// src/systems/ledDoor.js `LED_NUMBERS`: the numbers a foe's lead takes.
pub const LED_NUMBERS: i64 = 32767;
/// src/systems/proofTold.js `PROOFS_HELD_MAX`.
pub const PROOFS_HELD_MAX: usize = 256;
/// src/systems/spell/curseBookAsk.js `CURSE_ASK_AGAIN_MS`: the waits between asks for the curse book, the last held.
#[allow(dead_code)] // the hosts that read it are not online yet
pub const CURSE_ASK_AGAIN_MS: [f64; 4] = [5_000.0, 15_000.0, 30_000.0, 60_000.0];

/// `ledNumberOf(f)`: a led foe's number from its sequence.
pub fn led_number_of(seq: i64) -> i64 {
    seq.rem_euclid(LED_NUMBERS) + 1
}
/// `ledWatchNumberOf(g)`: a watchman's number, past the foes'.
#[allow(dead_code)] // the hosts that read it are not online yet
pub fn led_watch_number_of(id: i64) -> i64 {
    LED_NUMBERS + 1 + id.rem_euclid(LED_NUMBERS)
}

/// `spireWake()`'s answer: the hall's height, half width and time.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SpireWake {
    pub h: f64,
    pub hw: f64,
    pub tm: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Doors {
    standing_owed: HashMap<i64, i64>,
    pub served_casts: bool,
    pub served_foe_casts: bool,
    pub craft_served: bool,
    cells_served: bool,
    dungeon_served: bool,
    stood_room: Option<String>,
    wild_insure: Option<Value>,
    loot_frame: Option<(Value, Option<String>, i64)>,
    curse_open: bool,
    curse_tries: usize,
    curse_again_at: Option<f64>,
    proofs: VecDeque<(String, Value)>,
    decor_room: Option<(String, i64)>,
    spire_footing: f64,
    spire_wake: SpireWake,
}

impl Default for Doors {
    fn default() -> Self {
        Doors {
            standing_owed: HashMap::new(),
            served_casts: false,
            served_foe_casts: false,
            craft_served: false,
            // src/systems/ledDoor.js: cells are served until a host says not; dungeons only once one says so
            cells_served: true,
            dungeon_served: false,
            stood_room: None,
            wild_insure: None,
            loot_frame: None,
            curse_open: false,
            curse_tries: 0,
            curse_again_at: None,
            proofs: VecDeque::new(),
            decor_room: None,
            spire_footing: 0.0,
            spire_wake: SpireWake::default(),
        }
    }
}

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

impl Doors {
    /// A served row by its JS setter's name. Answers false for a name no door holds.
    pub fn serve(&mut self, setter: &str, v: &Value) -> bool {
        match setter {
            "setStandingOwed" => self.set_standing_owed(v),
            "setServedCasts" => self.served_casts = !v.is_null(),
            "setServedFoeCasts" => self.served_foe_casts = !v.is_null(),
            "setCraftDoor" => self.craft_served = v.as_bool() == Some(true),
            "setCellsServed" => self.cells_served = v.as_bool() != Some(false),
            "setDungeonServed" => self.dungeon_served = v.as_bool() == Some(true),
            "setStoodRoom" => self.stood_room = v.as_str().map(str::to_owned),
            "setWildInsureBook" => self.wild_insure = (!v.is_null()).then(|| v.clone()),
            "setClassicLootFrame" => {
                let frame = v.get("frame").filter(|f| !f.is_null()).cloned();
                let mark = v.get("mark").and_then(Value::as_str).map(str::to_owned);
                let lit = v.get("lit").and_then(Value::as_i64).unwrap_or(-1);
                self.loot_frame = frame.map(|f| (f, mark, lit));
            }
            "openCurseBookDoor" => self.open_curse_book_door(v.as_bool() == Some(true)),
            "proofTold" => self.proof_told(&v["it"], v["kind"].as_str().unwrap_or(""), v.get("pf")),
            "noteHomeDecorList" => {
                let key = format!("{}:{}", v["mapId"], v["buildingKey"].as_str().unwrap_or(""));
                let cap = v["data"]["cap"].as_i64().filter(|c| *c > 0);
                self.decor_room = cap.map(|c| (key, c));
            }
            "registerSpireFooting" => {
                let f = n(v);
                self.spire_footing = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
            }
            "registerSpireWake" => {
                let (h, hw, tm) = (n(&v["h"]), n(&v["hw"]), n(&v["tm"]));
                self.spire_wake = if h.is_finite() && hw.is_finite() {
                    SpireWake { h, hw, tm: if tm.is_finite() && tm > 0.0 { tm } else { 0.0 } }
                } else {
                    SpireWake::default()
                };
            }
            _ => return false,
        }
        true
    }

    /// `setStandingOwed(map)`: only a safe integer above 0 is owed.
    fn set_standing_owed(&mut self, map: &Value) {
        self.standing_owed = map
            .as_object()
            .map(|m| {
                m.iter()
                    .filter_map(|(k, v)| {
                        let owed = v.as_i64().filter(|o| *o > 0 && *o < (1i64 << 53))?;
                        Some((k.parse::<i64>().ok()?, owed))
                    })
                    .collect()
            })
            .unwrap_or_default();
    }
    /// `standingOwedOf(faction)`.
    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn standing_owed_of(&self, faction: i64) -> i64 {
        self.standing_owed.get(&faction).copied().unwrap_or(0)
    }

    /// `serverHoldsFoesIn(key)`: an interior always, a cell while cells are served, a dungeon once dungeons are.
    pub fn server_holds_foes_in(&self, key: Option<&str>) -> bool {
        key.is_some_and(|k| {
            k.starts_with("interior:")
                || (self.cells_served && is_cell_room(k))
                || (self.dungeon_served && k.starts_with("dungeon:"))
        })
    }
    /// `serverHoldsFoesHere()`: the room the player stands in.
    pub fn server_holds_foes_here(&self) -> bool {
        self.server_holds_foes_in(self.stood_room.as_deref())
    }

    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn wild_insure_book(&self) -> Option<&Value> {
        self.wild_insure.as_ref()
    }

    /// `classicLootFrame(mark)`: the frame and its lit row, only for the mark it was set under.
    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn classic_loot_frame(&self, mark: Option<&str>) -> Option<(&Value, i64)> {
        self.loot_frame.as_ref().filter(|(_, m, _)| m.as_deref() == mark).map(|(f, _, lit)| (f, *lit))
    }

    /// `openCurseBookDoor(entity)`: a new door (or none), its tries and its pending ask dropped.
    fn open_curse_book_door(&mut self, on: bool) {
        self.curse_open = on;
        self.curse_tries = 0;
        self.curse_again_at = None;
    }
    /// What came of an ask for the curse book at `now_ms`: a refusal asks again after the next wait.
    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn curse_book_answered(&mut self, ok: bool, now_ms: f64) {
        if ok || !self.curse_open {
            self.curse_tries = 0;
            self.curse_again_at = None;
            return;
        }
        let wait = CURSE_ASK_AGAIN_MS[self.curse_tries.min(CURSE_ASK_AGAIN_MS.len() - 1)];
        self.curse_tries += 1;
        self.curse_again_at = Some(now_ms + wait);
    }

    /// `proofTold(it, kind, pf)` for a piece by its uid: the latest kept, the oldest let go past PROOFS_HELD_MAX.
    fn proof_told(&mut self, it: &Value, kind: &str, pf: Option<&Value>) {
        let kind_ok = (1..=16).contains(&kind.len()) && kind.bytes().all(|b| b.is_ascii_lowercase());
        let uid = it.get("uid").filter(|u| piece_uid_ok(u)).and_then(Value::as_str);
        let (Some(uid), true, true) = (uid, kind_ok, proof_valid(pf)) else { return };
        self.proofs.retain(|(k, _)| k != uid);
        self.proofs.push_back((uid.to_owned(), serde_json::json!({ "k": kind, "pf": pf })));
        if self.proofs.len() > PROOFS_HELD_MAX {
            self.proofs.pop_front();
        }
    }
    /// `proofOf(it)` by its uid.
    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn proof_of(&self, uid: &str) -> Option<&Value> {
        self.proofs.iter().find(|(k, _)| k == uid).map(|(_, p)| p)
    }

    /// `homeDecorCap(mapId, buildingKey)`.
    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn home_decor_cap(&self, map_id: i64, building_key: &str) -> Option<i64> {
        self.decor_room.as_ref().filter(|(k, _)| *k == format!("{map_id}:{building_key}")).map(|(_, c)| *c)
    }

    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn spire_footing(&self) -> f64 {
        self.spire_footing
    }
    #[allow(dead_code)] // the hosts that read it are not online yet
    pub fn spire_wake(&self) -> SpireWake {
        self.spire_wake
    }

    /// One frame at the client's `now_ms`: the curse book's ask again, when its wait ran out.
    pub fn frame(&mut self, now_ms: f64) -> Option<Intent> {
        let due = self.curse_open && self.curse_again_at.is_some_and(|at| now_ms >= at);
        due.then(|| {
            self.curse_again_at = None;
            // curseBookAsk.js: bookAct(entity, 'curseSpells', {}), the realm's act
            let screen = dfo_net::realm_acts::REALM_ACT_SCREEN.into();
            Intent::Ui(UiAsk { screen, verb: "curseSpells".into(), args: vec!["{}".into()] })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rows_read_as_the_js_reads_them() {
        let mut d = Doors::default();
        assert!(d.serve("setStandingOwed", &json!({"20": 3, "21": 0, "x": 4, "22": 1.5})));
        assert_eq!((d.standing_owed_of(20), d.standing_owed_of(21), d.standing_owed_of(22)), (3, 0, 0));
        assert!(!d.serve("noSuchDoor", &json!(1)));
        assert!(d.server_holds_foes_in(Some("interior:1")) && !d.server_holds_foes_in(Some("dungeon:2")));
        d.serve("setDungeonServed", &json!(true));
        d.serve("setStoodRoom", &json!("dungeon:2"));
        assert!(d.server_holds_foes_here());
        assert_eq!((led_number_of(32767), led_watch_number_of(1)), (1, 32769));
        d.serve("setClassicLootFrame", &json!({"frame": {"rows": 2}, "mark": "a", "lit": 1}));
        assert!(d.classic_loot_frame(Some("a")).is_some_and(|(_, lit)| lit == 1));
        assert!(d.classic_loot_frame(None).is_none());
        d.serve("registerSpireFooting", &json!(4));
        d.serve("registerSpireWake", &json!({"h": 2, "hw": 1, "tm": -1}));
        assert_eq!((d.spire_footing(), d.spire_wake()), (1.0, SpireWake { h: 2.0, hw: 1.0, tm: 0.0 }));
        d.serve("noteHomeDecorList", &json!({"mapId": 7, "buildingKey": "b", "data": {"cap": 40}}));
        assert_eq!((d.home_decor_cap(7, "b"), d.home_decor_cap(7, "c")), (Some(40), None));
    }

    #[test]
    fn the_curse_book_is_asked_again_after_each_wait() {
        let mut d = Doors::default();
        d.serve("openCurseBookDoor", &json!(true));
        d.curse_book_answered(false, 0.0);
        assert!(d.frame(4_999.0).is_none());
        assert!(d.frame(5_000.0).is_some());
        d.curse_book_answered(false, 5_000.0);
        assert!(d.frame(19_999.0).is_none() && d.frame(20_000.0).is_some());
        for _ in 0..5 {
            d.curse_book_answered(false, 0.0);
        }
        assert!(d.frame(59_999.0).is_none() && d.frame(60_000.0).is_some(), "the last wait holds");
        d.curse_book_answered(true, 0.0);
        assert!(d.frame(1e9).is_none());
    }
}
