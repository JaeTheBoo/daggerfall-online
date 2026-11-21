//! The portal stone's host (src/scenes/portalStoneHost.js): a stone used under the open sky asks the travel map for a
//! destination; a pick (or a portal book's kept spot) is asked of the world, refused first in the JS's words where the
//! player stands somewhere no portal opens (a hold: a fight, a duel, a siege's wards, a journey; the water; a boat;
//! a portal still open). Where the gate stands, the stone spent and the step through are the world's: its answer is
//! said.

use dfo_sysb::nr::portal_stone::{portal_hold, portal_hold_text, text, Holds};

use super::feed::WindowRows;
use super::{ask, WinOut};

pub const SCREEN: &str = "portalStone";

pub const UNPORTED: &[(&str, &str)] = &[
    ("portalStone", "src/systems/portalStone.js:portalStonePlace, spendPortalStone (the gate's spot, the stone spent)"),
    ("portalStone", "src/ui/travel/travelMapDoor.js:travelMapDoorReady (the map's teleport pick from a host: no door)"),
    ("portalStone", "src/scenes/pvpFlagHost.js:pvpFightLeft (the combat lock's seconds)"),
];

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

#[derive(Default)]
pub struct PortalStoneHost {
    /// The destination asked for, by name, until the world answers.
    asked: Option<String>,
}

impl PortalStoneHost {
    /// `openPortalStone`: a stone used. False (with the line said) where no portal opens or no map shows.
    pub fn open_stone(&self, h: &Here, map_ready: bool) -> (bool, WinOut) {
        let mut out = WinOut::default();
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
        if let Some(why) = door_refusal(h) {
            out.says.push(why.into());
            return out;
        }
        self.asked = Some(name.into());
        out.intents.push(ask(SCREEN, "open", &[&px.to_string(), &py.to_string(), name]));
        out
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
}
