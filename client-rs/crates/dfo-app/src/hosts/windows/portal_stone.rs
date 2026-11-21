//! The portal stone's host (src/scenes/portalStoneHost.js): a stone used under the open sky asks the travel map for a
//! destination; a pick (or a portal book's kept spot) is asked of the world, refused first in the JS's words where the
//! player stands somewhere no portal opens (a hold: a fight, a duel, a siege's wards, a journey; the water; a boat;
//! a portal still open). Where the gate stands, the stone spent and the step through are the world's: its answer is
//! said.

use dfo_items::Item;
use dfo_sysb::nr::portal_stone::{
    portal_hold, portal_hold_text, portal_stone_place, spend_portal_stone, text, Holds, Probe,
};

use super::feed::WindowRows;
use dfo_intent::Intent;

use super::{ask, WinOut};

pub const SCREEN: &str = "portalStone";

pub const UNPORTED: &[(&str, &str)] = &[];

/// Where the player stands, as the stone's door reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Here {
    /// Out under the open sky, and not in a made level that refuses stones.
    pub open_sky: bool,
    pub holds: Holds,
    pub swimming: bool,
    pub aboard: bool,
    /// The player's own portal still stands.
    pub standing: bool,
}

/// `portalDoorRefusal()`: why no portal opens here, or None.
pub fn door_refusal(h: &Here) -> Option<&'static str> {
    if !h.open_sky {
        return Some(text::NOT_HERE);
    }
    if let Some(t) = portal_hold(h.holds).and_then(portal_hold_text) {
        return Some(t);
    }
    if h.swimming {
        return Some(text::WATER);
    }
    if h.aboard {
        return Some(text::ABOARD);
    }
    h.standing.then_some(text::STANDING)
}

/// The world's refusal word for a gate it would not stand (`place.refused`, a stone gone).
fn refused_text(why: &str) -> Option<String> {
    Some(match why {
        "room" => text::ROOM.into(),
        "ground" => text::GROUND.into(),
        "event" => text::EVENT.into(),
        "street" => text::NO_STREET.into(),
        "gone" => text::gone(),
        _ => return None,
    })
}

/// `standPortal`'s place (src/systems/portalStone.js `portalStonePlace`): along the facing, short of a wall, on the
/// ground, off an event's ground; the spot, or the line why not (nothing is spent). CLIENT-DECIDES: a pre-check on
/// the player's own collider; the world stands the gate and may still refuse.
pub fn place_or_line(
    feet: [f64; 3],
    yaw: f64,
    ground: Option<Probe>,
    wall: Option<Probe>,
    event_ground: &dyn Fn([f64; 3]) -> bool,
) -> Result<[f64; 3], String> {
    portal_stone_place(feet, yaw, ground, wall, event_ground).map_err(|why| refused_text(why).unwrap_or_default())
}

/// `standPortal`'s spend (src/systems/portalStone.js `spendPortalStone`), offline only: one stone off the stack at
/// `at`, or the gone line. CLIENT-DECIDES: online the home spends its own copy.
pub fn spend_or_line(list: &mut Vec<Item>, at: usize) -> Result<(), String> {
    if spend_portal_stone(list, at) {
        Ok(())
    } else {
        Err(text::gone())
    }
}

// pkg-winrows-smallports
/// src/ui/travel/travelMapDoor.js:travelMapDoorReady: the held map chosen (ui/map/mapSkin.js heldMapChosen: it reads
/// no ARENA2 art) or the classic window's art (TRAV0I00 and its pages) loaded. `open_stone`'s `map_ready`.
pub fn travel_map_door_ready(held_map_chosen: bool, classic_art_loaded: bool) -> bool {
    held_map_chosen || classic_art_loaded
}

#[derive(Default)]
pub struct PortalStoneHost {
    /// The destination asked for, by name, until the world answers.
    asked: Option<String>,
    /// A stone used and its map up: the map's next pick is the stone's (`onTeleport`), not a journey.
    armed: bool,
    // pkg-winrows-econday
    /// pvpFlagHost.js `pvpFightLeft()`: the combat lock left on me, ms, fed each tick off the flag host.
    pub fight_left_ms: f64,
}

/// The tick's presses as the stone host takes them: a Portal Stone used becomes the stone's `Use`
/// (src/scenes/world.js `openPortal` -> `openPortalStone`, nothing spent yet), and, while a stone is `armed`, the travel
/// map's pick becomes its `Pick` (the map's `onTeleport` -> `standPortal`) rather than a journey.
pub fn route(intents: Vec<Intent>, player: Option<&dfo_intent::Player>, armed: bool) -> Vec<Intent> {
    let stone = |id: u64| {
        player.is_some_and(|p| {
            p.items.iter().any(|i| i.id == id && i.name == dfo_events::gate::spoils::PORTAL_STONE_NAME)
        })
    };
    intents
        .into_iter()
        .map(|i| match i {
            Intent::UseItem { item } if stone(item) => ask(SCREEN, "Use", &[&item.to_string()]),
            Intent::Travel { px, py } if armed => ask(SCREEN, "Pick", &[&px.to_string(), &py.to_string()]),
            i => i,
        })
        .collect()
}

/// Where the player stands as the client knows it: under the open sky when the place is the open world.
/// shortcut: no hold (fight, duel, siege, journey), swim, deck or own-gate row reaches the client; the world refuses
/// those at the stand. Feed them when NetRows carries them.
pub fn here_of(place: Option<&dfo_intent::Place>) -> Here {
    Here { open_sky: matches!(place, Some(dfo_intent::Place::Exterior { .. })), ..Default::default() }
}

impl PortalStoneHost {
    pub fn armed(&self) -> bool {
        self.armed
    }

    /// A stone's `Use` from [`route`]: the door asked, then the travel map opened in its teleport mode (`opens_map`).
    /// The classic map's art is the client's own (screens.rs), so the map door is ready.
    pub fn used(&mut self, h: &Here) -> (bool, WinOut) {
        let (ok, out) = self.open_stone(h, travel_map_door_ready(false, true));
        self.armed = ok;
        (ok, out)
    }

    /// The map's `Pick` from [`route`]: the stand, the stone disarmed.
    /// shortcut: the classic map's pick reaches the client as a pixel alone, so the opened line names no town; pass
    /// the map's own name once its intent carries one.
    pub fn picked(&mut self, h: &Here, px: i32, py: i32) -> WinOut {
        self.armed = false;
        self.stand(h, px, py, "the place picked")
    }

    /// The map shut with no pick: nothing spent, the stone disarmed.
    pub fn map_shut(&mut self) {
        self.armed = false;
    }

    /// `openPortalStone`: a stone used. False (with the line said) where no portal opens or no map shows.
    pub fn open_stone(&self, h: &Here, map_ready: bool) -> (bool, WinOut) {
        let mut out = WinOut::default();
        if self.lock_refused(&mut out) {
            return (false, out);
        }
        match door_refusal(h) {
            Some(why) => out.says.push(why.into()),
            None if !map_ready => out.says.push(text::NO_MAP.into()),
            None => return (true, out),
        }
        (false, out)
    }

    /// `standPortal`: the map's pick (or a kept spot) at map pixel (`px`, `py`), named `name`, asked of the world.
    pub fn stand(&mut self, h: &Here, px: i32, py: i32, name: &str) -> WinOut {
        let mut out = WinOut::default();
        if self.lock_refused(&mut out) {
            return out;
        }
        if let Some(why) = door_refusal(h) {
            out.says.push(why.into());
            return out;
        }
        self.asked = Some(name.into());
        out.intents.push(ask(SCREEN, "open", &[&px.to_string(), &py.to_string(), name]));
        out
    }

    /// `lockRefused()`: the combat lock holds the stone, its seconds said (`pvpLockSay(pvpPortalLockText(s))`).
    fn lock_refused(&self, out: &mut WinOut) -> bool {
        let s = dfo_arena::pvp::hud::pvp_lock_secs(self.fight_left_ms);
        if s > 0.0 {
            out.says.push(dfo_arena::pvp::hud::pvp_portal_lock_text(s).english());
        }
        s > 0.0
    }

    /// The world's answer to a stand: the portal opened, or the line why not.
    pub fn frame(&mut self, r: &dyn WindowRows) -> WinOut {
        let mut out = WinOut::default();
        for a in r.answers().into_iter().filter(|a| a.screen == SCREEN && a.verb == "open") {
            let name = self.asked.take().unwrap_or_default();
            if a.reply.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                out.says.push(text::opened(&name));
            } else {
                out.says.extend(a.reply.get("error").and_then(|e| e.as_str()).and_then(refused_text));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::feed::Answer;
    use super::*;
    use serde_json::json;

    struct Opened;
    impl WindowRows for Opened {
        fn answers(&self) -> Vec<Answer> {
            vec![Answer { screen: SCREEN.into(), verb: "open".into(), args: vec![], reply: json!({ "ok": true }) }]
        }
    }

    #[test]
    fn a_refused_spot_is_said_and_an_open_one_asked() {
        let out_here = Here { open_sky: true, ..Default::default() };
        assert_eq!(door_refusal(&Here::default()), Some(text::NOT_HERE));
        assert_eq!(door_refusal(&Here { swimming: true, ..out_here }), Some(text::WATER));
        let busy = Here { holds: Holds { duel: true, ..Default::default() }, ..out_here };
        assert_eq!(door_refusal(&busy), portal_hold_text("duel"));
        let mut h = PortalStoneHost::default();
        assert_eq!(h.open_stone(&out_here, false).1.says, vec![text::NO_MAP.to_string()]);
        assert!(h.open_stone(&out_here, true).0);
        assert_eq!(h.stand(&out_here, 3, 4, "Wayrest").intents, vec![ask(SCREEN, "open", &["3", "4", "Wayrest"])]);
        assert_eq!(h.frame(&Opened).says, vec![text::opened("Wayrest")]);
    }

    #[test]
    fn the_place_is_found_short_of_walls_and_off_events() {
        // portalStone.js: PORTAL_AHEAD 2, PORTAL_WALL_GAP 0.6, PORTAL_MIN_AHEAD 1.2, PORTAL_GROUND_PROBE 3.
        let flat = |_: [f64; 3], _: [f64; 3], _: f64| Some(1.0);
        let none = |_: [f64; 3]| false;
        let at = place_or_line([0.0, 0.0, 0.0], 0.0, Some(&flat), None, &none).unwrap();
        assert_eq!(at, [0.0, 0.0, 2.0]);
        let wall = |_: [f64; 3], _: [f64; 3], _: f64| Some(1.5);
        assert_eq!(place_or_line([0.0; 3], 0.0, Some(&flat), Some(&wall), &none), Err(text::ROOM.to_string()));
        assert_eq!(place_or_line([0.0; 3], 0.0, None, None, &none), Err(text::GROUND.to_string()));
        let event = |_: [f64; 3]| true;
        assert_eq!(place_or_line([0.0; 3], 0.0, Some(&flat), None, &event), Err(text::EVENT.to_string()));
    }

    #[test]
    fn one_stone_is_spent_off_the_stack() {
        let stone = |n: f64| {
            let mut it = Item::new("misc", dfo_events::gate::spoils::PORTAL_STONE_TEMPLATE as i64);
            it.set_num("stackCount", n);
            it
        };
        let mut list = vec![stone(2.0)];
        assert!(spend_or_line(&mut list, 0).is_ok());
        assert_eq!(list.len(), 1);
        assert!(spend_or_line(&mut list, 0).is_ok());
        assert!(list.is_empty());
        assert_eq!(spend_or_line(&mut list, 0), Err(text::gone()));
    }

    // pkg-winrows-smallports
    #[test]
    fn the_map_door_is_ready_on_either_skin() {
        assert!(travel_map_door_ready(true, false) && travel_map_door_ready(false, true));
        let open = Here { open_sky: true, ..Default::default() };
        let (ok, o) = PortalStoneHost::default().open_stone(&open, travel_map_door_ready(false, false));
        assert!(!ok);
        assert_eq!(o.says, vec![text::NO_MAP]);
    }

    // pkg-winrows-econday
    #[test]
    fn the_combat_lock_holds_the_stone_and_says_its_seconds() {
        let mut h = PortalStoneHost { fight_left_ms: 4_200.0, ..Default::default() };
        let here = Here { open_sky: true, ..Default::default() };
        let (ok, out) = h.open_stone(&here, true);
        assert!(!ok);
        assert_eq!(out.says, vec!["You are in combat. Wait 5 s to use a Portal Stone.".to_string()]);
        assert!(h.stand(&here, 1, 2, "x").intents.is_empty(), "the step held too");
        h.fight_left_ms = 0.0;
        assert!(h.open_stone(&here, true).0);
    }
}
