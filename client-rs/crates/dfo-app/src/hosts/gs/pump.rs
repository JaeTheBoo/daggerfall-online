//! gsShadowHost.js pump on the page: the hosts that pump with the session's own each frame while the socket is open
//! (vitals, led, wear: dfo-net `GsHosts::pump`). Online the session is the driver's seat lent to the combat list, so
//! the driver's own pump does not run it. What the led host tells the game here is routed with the next frame's rows.

use dfo_net::gs_hosts::led::LedPump;
use dfo_net::gs_hosts::wear::{WearNow, Worn};
use dfo_net::gs_hosts::{Mode, RoomAt};
use serde_json::Value;

use crate::hosts::combat::gs::GsHostsHere;

/// What the pump reads of the page this frame.
pub struct PumpAt<'a> {
    /// The page clock, ms.
    pub now: f64,
    pub mode: Mode,
    /// The room's frame, or None while it has none.
    pub frame: Option<&'a RoomAt<'a>>,
    /// The player's feet on the page.
    pub body: Option<[f64; 3]>,
    /// The worn set (`wornOf`) and its unnamed slots, or None while the page has no save to read it from.
    pub worn: Option<&'a (Worn, Vec<u32>)>,
}

/// `wornOf(entity)` and `unnamedSlots(entity)` of a realm save: its equip table laid from each piece's `equipSlot`.
pub fn worn_of_save(save: &Value) -> (Worn, Vec<u32>) {
    let items = save["items"].as_array().into_iter().flatten().filter_map(dfo_items::Item::from_value);
    let mut table: Vec<Option<dfo_items::Item>> = Vec::new();
    for it in items {
        let Some(s) = it.num("equipSlot").filter(|s| *s >= 0.0 && s.fract() == 0.0).map(|s| s as usize) else {
            continue;
        };
        if table.len() <= s {
            table.resize(s + 1, None);
        }
        table[s] = Some(it);
    }
    let worn = dfo_rulesf::systems::wear_law::worn_of(&table).into_iter().map(|(u, s)| (u, s as u32)).collect();
    (worn, dfo_rulesf::systems::wear_law::unnamed_slots(&table).into_iter().map(|s| s as u32).collect())
}

/// One pump: a vitals report when the pools moved (at most every GS_VIT_REPORT_MS) or the held report's timer is due,
/// the led host's asks and reports, and the worn set told when it changed.
// shortcut: the room is taken as told where the body stands as soon as there is one (`bodyTold` waits LED_BODY_MS
// after the seat's first pose); every foe of the page's pool is another's puppet, so no ask of the page's own waits on it.
pub fn pump(here: &mut GsHostsHere, at: &PumpAt) {
    let ctx = dfo_net::gs_hosts::vitals::VitalsCtx {
        live: here.hosts.foes.live(),
        mode: at.mode,
        cast_seen: here.hosts.magic.seen(),
    };
    let v = here.vitals();
    let Some(session) = here.session.as_mut() else { return };
    if here.hosts.vitals.timer_at().is_some_and(|t| at.now >= t) {
        here.hosts.vitals.fire_timer(at.now, &ctx, &v, &mut |f: &Value| session.send_frame(f));
    }
    // with no save read the wear host is not pumped: an empty set would tell the server the player wears nothing
    let Some(worn) = at.worn else {
        here.hosts.vitals.pump(at.now, &ctx, &v, &mut |f: &Value| session.send_frame(f));
        return;
    };
    let led = LedPump { now: at.now, mode: at.mode, frame: at.frame, body: at.body, body_told: at.body.is_some() };
    let look = || worn.clone();
    let wear = WearNow { now: at.now, look: &look };
    here.hosts.pump(&led, &wear, &mut here.game, session);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saves_worn_pieces_are_named_by_slot_and_one_with_no_id_kept() {
        let save = serde_json::json!({ "items": [
            { "group": "Weapons", "templateIndex": 120, "equipSlot": 19, "uid": "00000000abcdef12" },
            { "group": "Armor", "templateIndex": 102, "equipSlot": 18 },
            { "group": "Armor", "templateIndex": 103, "uid": "00000000abcdef13" },
        ] });
        let (worn, keep) = worn_of_save(&save);
        assert_eq!(keep, vec![18]);
        assert_eq!(worn, vec![("00000000abcdef12".to_string(), 19)], "the unworn piece is no part of the set");
    }

    #[test]
    fn with_no_session_nothing_pumps() {
        let mut here = GsHostsHere::new(None, false);
        let worn = (vec![("u1".to_string(), 18)], vec![]);
        let at = PumpAt { now: 0.0, mode: Mode::Dungeon, frame: None, body: Some([0.0; 3]), worn: Some(&worn) };
        pump(&mut here, &at);
        assert!(here.session.is_none() && here.hosts.vitals.timer_at().is_none() && here.game.pool.keys().is_empty());
    }
}
