//! The open package's online rows: the rest window, the tutorials book, the social menu of the player in front and
//! the profile card, filled from what the net world already heard. A row with nothing heard leaves its window closed
//! (its sample shows offline only).

use dfo_intent::WorldSource;
use dfo_net::intent::NetWorld;
use dfo_ui_desk::social::PeerActions;
use dfo_ui_panes::cards::tutorials::{Page, TutorialsView};
use dfo_ui_systems::rest::{RestState, RestVitals};

use super::netfeed::PaneRows;
use super::Feed;

/// The rest window's reads online: the world's vitals and its clock.
struct NetRest {
    vitals: RestVitals,
    clock: (u32, u32),
}

impl RestState for NetRest {
    // the window runs no session until the player picks one (restWindow.js, the session the host starts)
    fn hours(&self) -> i64 {
        0
    }
    fn vitals(&self) -> Option<RestVitals> {
        Some(self.vitals)
    }
    fn world_clock(&self) -> Option<(u32, u32)> {
        Some(self.clock)
    }
}

/// The open package's rows into `feed`.
pub fn fill_open(feed: &mut Feed, world: &mut NetWorld, rows: &PaneRows) {
    let view = world.view();
    let hud = view.hud;
    if rows.online && hud.health.1 > 0.0 {
        // restWindow.js restVitalsLine: the entity's health, its maximum, fatigue and magicka
        let vitals = RestVitals {
            health: hud.health.0 as f64,
            max_health: hud.health.1 as f64,
            fatigue: hud.fatigue.0 as f64,
            magicka: hud.magicka.0 as f64,
        };
        let m = u32::from(view.minute);
        feed.rest = Some(Box::new(NetRest { vitals, clock: (m / 60, m % 60) }));
    }
    if feed.tutorials.is_none() {
        feed.tutorials = Some(tutorials_view());
    }
    trade_near(world);
    // world.js tradePack: the offer is made from the save's own pack (read only: no escrow is wired, so it never moves)
    if let Some(e) = rows.entity.filter(|_| world.open.trade.session.is_some()) {
        world.open.trade.pack = Some(Box::new(dfo_net::ui::trade_pack_open::EntityPack::new(e.clone())));
    }
    feed.player_trade = trade_window(world, rows.entity);
    feed.peer_menu = peer_in_front(world).map(|peer| {
        let trade = world.open.trade.actions_for(&peer);
        // world.js peerActsFor: the social picture's actionsFor, Inspect always
        let a = world.social.picture.actions_for(&peer);
        let acts = PeerActions {
            can_friend: a.can_friend,
            can_invite: a.can_invite,
            why_not_friend: a.why_not_friend.map(str::to_string),
            why_not_invite: a.why_not_invite.map(str::to_string),
            can_inspect: Some(true),
            // world.js tradeActionsFor (relay version, range, the manager's state); duelActionsFor
            can_trade: Some(trade.0),
            why_not_trade: trade.1,
            trade_label: trade.2,
            duel_row: duel_row(world, &peer),
            can_decline_duel: world.open.duel.actions_for(&peer).1,
            ..PeerActions::default()
        };
        (world.open.name_of(&peer), peer, acts)
    });
    feed.profile_card = world.open.profile();
    if let Some(door) = world.open.take_door() {
        // egClient.js askStart / the boards' door; brokerDoor.js, bountyDoor.js through `OpenBook::want_door`
        world.set_door(door);
    }
    if rows.online {
        // craftWritHost.js held: the player's pack (`player().items`)
        let items =
            rows.entity.and_then(|e| e.get("items")).and_then(serde_json::Value::as_array).cloned().unwrap_or_default();
        board::fill_board(feed, world, items);
    }
}

/// world.js duelActionsFor: 'Accept duel' (with its why) while their challenge waits, 'Yield the duel' while ours is on.
fn duel_row(world: &NetWorld, peer: &str) -> Option<dfo_ui_desk::social::DuelRow> {
    let (row, _) = world.open.duel.actions_for(peer);
    row.map(|(label, k, enabled, why)| dfo_ui_desk::social::DuelRow { label, k, enabled, why })
}

/// world.js tradeNear: each peer within TRADE_RANGE_M of my feet (tradeSession.js inTradeRange).
// shortcut: my feet are the eye less PLAYER_EYE_M; upgrade when the view carries the body's feet.
fn trade_near(world: &mut NetWorld) {
    const PLAYER_EYE_M: f64 = 1.6;
    let e = world.view().pose.eye;
    let me = [e[0] as f64, e[1] as f64 - PLAYER_EYE_M, e[2] as f64];
    let near = world
        .near
        .iter()
        .map(|(id, f)| {
            (id.clone(), dfo_economy::trade::in_trade_range(Some(&me), Some(f), dfo_economy::trade::TRADE_RANGE_M))
        })
        .collect();
    world.open.trade.near = near;
    // duelSession.js near / ringFor: the same feet, for the duel's host
    // (the duel's law reads natives: scene metres times NATIVES_PER_M)
    let nat = |p: [f64; 3]| p.map(|v| v * dfo_arena::duel::session::NATIVES_PER_M);
    world.open.duel.env.my_feet = Some(nat(me));
    world.open.duel.env.feet = world.near.iter().map(|(id, f)| (id.clone(), nat(*f))).collect();
}

/// socialPick.js pickPeerInFront: the peer the camera's ray meets first (townTalk.js rayPersonDistance), within
/// SOCIAL_REACH. A tie keeps the first.
fn peer_in_front(world: &NetWorld) -> Option<String> {
    use dfo_rulesf::player::social_pick::SOCIAL_REACH;
    let (eye, fwd) = world.open.aim?;
    let mut best: Option<(&String, f64)> = None;
    for (id, feet) in &world.near {
        let d = dfo_rulesg::road_strike::ray_person_distance(eye, fwd, *feet);
        if d < best.map_or(f64::INFINITY, |b| b.1) {
            best = Some((id, d));
        }
    }
    best.filter(|b| b.1 <= SOCIAL_REACH).map(|b| b.0.clone())
}

/// The tutorials' prefs file (tutorials.js TUTORIALS_SEEN_PREF, TUTORIAL_POPUPS_PREF on uiPrefs' shelf).
// CLIENT-DECIDES: a client-local pref, as the JS keeps it in the page's storage.
pub fn tutorial_prefs_path() -> Option<std::path::PathBuf> {
    crate::store::config_dir().map(|d| d.join("tutorials.json"))
}

/// The prefs as stored: `{ tutorialsSeen: [...], tutorialPopups: bool }`.
pub fn tutorial_prefs() -> serde_json::Value {
    tutorial_prefs_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// tutorialsPane.js's book: every page of the catalogue (dfo-sysb's port of `TUTORIALS`), the pages read and the
/// popups' switch from the prefs (tutorials.js seenTutorials, tutorialPopupsOn).
fn tutorials_view() -> TutorialsView {
    let prefs = tutorial_prefs();
    use dfo_sysb::swb::tutorials::{tutorial_groups, tutorials};
    let pages: Vec<Page> = tutorials(true)
        .iter()
        .map(|t| Page {
            id: t.id.clone(),
            group: t.group.clone(),
            title: t.title.clone(),
            trigger: t.trigger.clone(),
            body: t.body.clone(),
            points: t.points.clone(),
        })
        .collect();
    let seen = prefs["tutorialsSeen"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .filter(|id| pages_have(&pages, id))
        .collect();
    let popups_on = prefs["tutorialPopups"] != serde_json::Value::Bool(false);
    TutorialsView { pages, groups: tutorial_groups().to_vec(), seen, popups_on }
}

fn pages_have(pages: &[Page], id: &str) -> bool {
    pages.iter().any(|p| p.id == id)
}

#[path = "netfeed_open_board.rs"]
mod board;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn online_the_rest_reads_the_world_and_f_finds_the_player_in_front() {
        let mut w = NetWorld::new();
        w.open.aim = Some(([0.0, 1.6, 0.0], [1.0, 0.0, 0.0]));
        w.near =
            vec![("far".into(), [9.0, 0.0, 0.0]), ("p1".into(), [1.0, 0.0, 0.0]), ("side".into(), [0.0, 0.0, 1.0])];
        let mut f = Feed::default();
        fill_open(&mut f, &mut w, &PaneRows { online: true, ..Default::default() });
        assert_eq!(f.peer_menu.as_ref().map(|m| m.1.as_str()), Some("p1"));
        assert!(f.tutorials.as_ref().is_some_and(|t| !t.pages.is_empty()));
        assert!(f.profile_card.is_none());
    }
}

/// world.js frame: `player.arena` is the live duel's ring outdoors (campToScene(live.c), DUEL_RADIUS_M), else none.
/// The ring's centre is world natives; the motor's frame is scene metres (natives over NATIVES_PER_M).
pub fn duel_ring(world: &NetWorld, outdoors: bool) -> Option<[f64; 3]> {
    let (c, _) = world.open.duel.ring().filter(|_| outdoors)?;
    Some(c.map(|v| v / dfo_arena::duel::session::NATIVES_PER_M))
}

/// The motor's arena set to the duel's ring (motor.js _keepInArena clamps to it with clampToRing after every step),
/// or the duel's ring taken off once the duel is over. Another arena (one with a clamp or another radius) is kept.
pub fn wall_duel(arena: &mut Option<dfo_motor::client::Arena>, ring: Option<[f64; 3]>) {
    use dfo_arena::duel::session::DUEL_RADIUS_M;
    match ring {
        Some(centre) => {
            *arena = Some(dfo_motor::client::Arena { centre, radius: DUEL_RADIUS_M, ceil_above: f64::NAN, clamp: None })
        }
        None if arena.as_ref().is_some_and(|a| a.clamp.is_none() && a.radius == DUEL_RADIUS_M) => *arena = None,
        None => {}
    }
}

#[cfg(test)]
mod duel_wall_tests {
    use super::*;

    /// The JS's own numbers: node -e clampToRing(...) from src/net/duel/duelSession.js, with CAPSULE_RADIUS 0.35.
    #[test]
    fn the_duel_ring_holds_the_body_where_the_js_does() {
        use dfo_motor::client::Arena;
        let mut a: Option<Arena> = None;
        wall_duel(&mut a, Some([0.0, 0.0, 0.0]));
        let r = a.as_ref().unwrap();
        let to = dfo_arena::duel::session::clamp_to_ring(&[20.0, 1.0, 5.0], &r.centre, r.radius, 0.35);
        assert_eq!(to, Some([11.302160126693117, 2.8255400316732793]));
        let to = dfo_arena::duel::session::clamp_to_ring(&[400.5, 2.0, -30.25], &[390.0, 0.0, -20.0], 12.0, 0.35);
        assert_eq!(to, Some([398.33643949851114, -28.13795284378469]));
        assert_eq!(dfo_arena::duel::session::clamp_to_ring(&[3.0, 0.0, 4.0], &[1.0, 0.0, 1.0], 12.0, 0.35), None);
        wall_duel(&mut a, None);
        assert!(a.is_none());
    }
}

/// playerTradeDoor.js createPlayerTradeWindow's frame: the live session (or the one just over, for its last word),
/// my pack less what I offer, my offer, theirs and the footer's status line.
fn trade_window(
    world: &NetWorld,
    entity: Option<&serde_json::Value>,
) -> Option<(String, Box<dfo_ui_enhanced::goods::player_trade::PlayerTradeData>)> {
    use dfo_net::ui::trade_pack_open::key_of;
    use dfo_ui_enhanced::goods::common::ItemLine;
    use dfo_ui_enhanced::goods::player_trade::{status_text, Phase, PlayerTradeData};
    use serde_json::Value;
    let s = world.open.trade.session.as_ref()?;
    let line = |id: u64, it: &Value, n: Option<i64>| ItemLine {
        id,
        name: it["shortName"].as_str().or(it["name"].as_str()).unwrap_or("Item").to_string(),
        stack: n.or(it["stackCount"].as_i64()).filter(|n| *n > 1).map(|n| n as u32),
        weight: it["weightKg"].as_f64().unwrap_or(0.0),
        ..ItemLine::default()
    };
    let items = entity.and_then(|e| e["items"].as_array()).cloned().unwrap_or_default();
    let keyed: Vec<(u64, &Value)> = items.iter().enumerate().map(|(i, it)| (key_of(i, it), it)).collect();
    // the window hides offered pieces from my pack column (stagedItems)
    let pack = keyed
        .iter()
        .filter(|(k, it)| !s.mine.iter().any(|m| m.0 == *k) && it["equipSlot"].is_null())
        .map(|(k, it)| line(*k, it, None))
        .collect();
    let offer = s
        .mine
        .iter()
        .filter_map(|(k, n)| keyed.iter().find(|e| e.0 == *k).map(|(_, it)| line(*k, it, Some(*n))))
        .collect();
    let theirs = s.their_items.iter().enumerate().map(|(i, it)| line(i as u64, it, None)).collect();
    let phase = match s.phase {
        "committing" => Phase::Committing,
        "done" => Phase::Done,
        "cancelled" => Phase::Cancelled,
        _ => Phase::Open,
    };
    let peer = world.open.name_of(&s.peer);
    let range = dfo_economy::trade::TRADE_RANGE_M as u32;
    let status = status_text(phase, &s.last, s.withdrawing(), s.both_locked(), s.my_lock, &peer, range);
    let purse = entity.and_then(|e| e["goldPieces"].as_f64()).unwrap_or(0.0).max(0.0) as u64;
    let d = PlayerTradeData {
        peer,
        tab: 0,
        pack,
        offer,
        theirs,
        my_gold: s.my_gold.to_string(),
        purse,
        their_gold: s.their_gold.max(0) as u64,
        my_lock: s.my_lock,
        their_lock: s.their_lock,
        my_confirm: s.my_confirm,
        both_locked: s.both_locked(),
        has_content: s.has_content(),
        withdrawing: s.withdrawing(),
        phase,
        status,
        selected: None,
    };
    Some((s.sid.clone(), Box::new(d)))
}
