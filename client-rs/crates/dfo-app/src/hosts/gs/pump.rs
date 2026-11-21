//! gsShadowHost.js pump on the page: the hosts that pump with the session's own each frame while the socket is open
//! (vitals, led, wear: dfo-net `GsHosts::pump`). Online the session is the driver's seat lent to the combat list, so
//! the driver's own pump does not run it. What the led host tells the game here is routed with the next frame's rows.

use dfo_net::gs_hosts::led::{LedEvent, LedPump};
use dfo_net::gs_hosts::HostEvent;

/// gsShadowHost.js LED_BODY_MS: how long after the body was first told the room's foes may be asked for.
pub const LED_BODY_MS: f64 = 250.0;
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

/// gsShadowHost.js `bodyTold`: the room was told where the body stands LED_BODY_MS ago. `bodyAt` is the first body
/// sent after the welcome (`bodyAt ??= lastSend`) and a welcome forgets it.
// shortcut: the seat's `in` frame is the driver's; the first pump with a body in the room's frame stands for it.
pub fn body_told(body_at: &mut Option<f64>, told: &[HostEvent], at: &PumpAt) -> bool {
    if told.iter().any(|e| matches!(e, HostEvent::Led(LedEvent::Served { .. }))) {
        *body_at = None;
    }
    if at.body.is_some() && at.frame.is_some() {
        body_at.get_or_insert(at.now);
    }
    body_at.is_some_and(|t| at.now - t >= LED_BODY_MS)
}

/// dungeonContext.js drainFatigue's `onExhausted` door on the page: the shown fatigue drained to nothing with health
/// left, and rest.js exhaustionOutcome answered the rest hour (no foe about, dry feet), so the needs mark the hour out
/// cold (needs.js markOutCold) and its listener, the vitals host, says it at once (`out_cold`). Answers whether it did.
// shortcut: online the server drains the fatigue, so the collapse is read off the shown pools' edge; any live foe of
// the pool counts as nearby (areEnemiesNearby's sight and spawn band are not read) and swimming is not read.
pub fn out_cold(here: &mut GsHostsHere, now: f64, mode: Mode, fatigue: f64, health: f64) -> bool {
    use dfo_rulesn::out_cold::{exhaustion_outcome, Exhaustion, RestBody};
    let was = here.fatigue_was.replace(fatigue);
    if !(was.is_some_and(|w| w > 0.0) && fatigue <= 0.0 && health > 0.0) {
        return false;
    }
    let near = here.game.pool.keys().iter().any(|k| here.game.pool.get(*k).is_some_and(|f| !f.dead));
    let body = RestBody {
        max_health: None,
        medical: 0.0,
        endurance: 0.0,
        rapid: 0,
        career_flags: 0,
        max_magicka: None,
        max_fatigue: 0.0,
        online: true,
    };
    if !matches!(exhaustion_outcome(near, false, &body, false, true), Exhaustion::Rest { .. }) {
        return false;
    }
    let ctx =
        dfo_net::gs_hosts::vitals::VitalsCtx { live: here.hosts.foes.live(), mode, cast_seen: here.hosts.magic.seen() };
    let v = here.vitals();
    let Some(session) = here.session.as_mut() else { return false };
    here.hosts.vitals.out_cold(now, &ctx, &v, &mut |f: &Value| session.send_frame(f));
    true
}

/// One pump: a vitals report when the pools moved (at most every GS_VIT_REPORT_MS) or the held report's timer is due,
/// the led host's asks and reports, and the worn set told when it changed.
// every foe of the page's pool is another's puppet, so no ask of the page's own waits on it.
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
    let body_told = body_told(&mut here.body_at, &here.told.events, at);
    let led = LedPump { now: at.now, mode: at.mode, frame: at.frame, body: at.body, body_told };
    let look = || worn.clone();
    let wear = WearNow { now: at.now, look: &look };
    here.hosts.pump(&led, &wear, &mut here.game, session);
    // gsLedHost.js `stand`: each own foe of this page's is asked for, as it stands or as the player nears it
    use crate::hosts::combat::gs::{OWN_KEY_BASE, OWN_POOL};
    let own: Vec<u64> = here.game.own.foes.iter().map(|f| OWN_KEY_BASE + f.n).collect();
    for key in own {
        here.hosts.led.stand(key, OWN_POOL, &led, &mut here.game, &mut |f: &Value| session.send_frame(f));
    }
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
        assert!(!body_told(&mut here.body_at, &[], &at), "no room frame");
        assert!(here.session.is_none() && here.hosts.vitals.timer_at().is_none() && here.game.pool.keys().is_empty());
    }

    #[test]
    fn the_body_is_told_led_body_ms_after_its_first_send_and_a_welcome_forgets_it() {
        let room = RoomAt::At([0.0; 3]);
        let at = |now| PumpAt { now, mode: Mode::Dungeon, frame: Some(&room), body: Some([0.0; 3]), worn: None };
        let mut b = None;
        assert!(!body_told(&mut b, &[], &at(100.0)));
        assert!(body_told(&mut b, &[], &at(350.0)));
        let w = HostEvent::Led(LedEvent::Served { live: true, dungeon: true });
        assert!(!body_told(&mut b, &[w], &at(400.0)));
    }

    #[test]
    fn a_drain_to_nothing_is_read_off_the_edge_only() {
        let mut here = GsHostsHere::new(None, false);
        assert!(!out_cold(&mut here, 0.0, Mode::Dungeon, 5.0, 10.0));
        // no session: the edge is read, nothing is said
        assert!(!out_cold(&mut here, 1.0, Mode::Dungeon, 0.0, 10.0));
        assert_eq!(here.fatigue_was, Some(0.0));
    }
}
