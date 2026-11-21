//! The open zone's PvP hosts, wired as the JS wires them (src/scenes/world.js): the guards host wraps the rules host,
//! which wraps the flag host. The flag (src/scenes/pvpFlagHost.js) holds my flag and the referee's words and beats once
//! a second; the rules (src/scenes/pvpRulesHost.js) poll every 250 ms; the hunt (src/scenes/pvpGuardsHost.js) polls once
//! a second. The laws are dfo-arena's (`pvp::flag`, `pvp::rules`, `pvp::villain`).
//!
//! CLIENT-DECIDES in the JS: the rules host ends buffs on the player entity, sets a rider on foot and recasts the worn
//! set; the hunt spawns this client's guards. Here each is a request to the server, never an outcome applied.

use dfo_arena::pvp::flag::{FlagCtx, FlagOut, PvpFlagHost};
use dfo_arena::pvp::hud::{pvp_lock_secs, pvp_rest_lock_text};
use dfo_arena::pvp::rules::{pvp_rest_text, ActiveEffect, PvpRulesState, PVP_RULES_POLL_MS};
use dfo_arena::pvp::villain::{
    hunt_due, is_villain, pvp_guards_come, pvp_guards_gone, villain_hunted, villain_mirror, VillainMirror, HUNT_TICKS,
    PVP_GUARDS_POLL_MS,
};
use dfo_intent::Player;
use dfo_sheet::skills::SKILL_NAMES_EN;
use serde_json::Value;

use super::{ask, Out};
use crate::rate::Rate;

/// The flag host's beat: its lock's end and the zone's edge (src/scenes/pvpFlagHost.js `setInterval(..., 1000)`).
const FLAG_BEAT_MS: f64 = 1000.0;

/// The attribute names `villainMirror` reads, in the sheet's order (Strength to Luck).
const STATS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// What the PvP hosts read each frame: the online layer's, or the offline sample's.
#[derive(Clone, Debug, Default)]
pub struct PvpFeed {
    /// I stand in the open zone (`wildHere`, set by the world host each frame).
    pub zone: bool,
    /// My peer id on the relay.
    pub me: Option<String>,
    /// The referee's `wref` words since the last frame.
    pub wref: Vec<Value>,
    /// The motor: grounded, levitating, riding.
    pub motor: (bool, bool, bool),
    /// My live effects as the flag's strip reads them.
    pub effects: Vec<Option<ActiveEffect>>,
    /// The street's city watch stands (`cityGuards`), and I stand in a settlement's streets.
    pub watch: bool,
    pub settled: bool,
    /// The mode is the exterior.
    pub outdoors: bool,
    /// My feet in the watch's frame, and the view's yaw.
    pub feet: Option<[f64; 3]>,
    pub yaw: f64,
    /// My health above 0.
    pub alive: bool,
    /// Hunters the watch stood for me that still stand (the hunt counts them each poll).
    pub hunters: usize,
}

/// The hunt's state: when it began and how many it has sent.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hunt {
    at: f64,
    sent: f64,
}

/// The three PvP hosts of one page.
pub struct PvpHosts {
    pub flag: PvpFlagHost,
    pub rules: PvpRulesState,
    flag_beat: Rate,
    rules_poll: Rate,
    guards_poll: Rate,
    /// Was I limited at the last rules poll (`was`)?
    was: bool,
    hunt: Option<Hunt>,
    /// The rest window's refusal now (`registerPreventRestCondition`), None when I may rest.
    pub rest_refusal: Option<String>,
    /// The open zone's mask (cyrodiilZone.js), which the client asks once online and reads each frame.
    pub wild: crate::world::cyrodiil_zone::CyrodiilZone,
}

impl Default for PvpHosts {
    fn default() -> Self {
        PvpHosts {
            flag: PvpFlagHost::new(),
            rules: PvpRulesState::new(),
            flag_beat: Rate::new(1000.0 / FLAG_BEAT_MS),
            rules_poll: Rate::new(1000.0 / PVP_RULES_POLL_MS),
            guards_poll: Rate::new(1000.0 / PVP_GUARDS_POLL_MS),
            was: false,
            hunt: None,
            rest_refusal: None,
            wild: Default::default(),
        }
    }
}

impl PvpHosts {
    /// My flag up in the open zone (`pvpLimited`).
    pub fn limited(&self, zone: bool) -> bool {
        self.flag.on() && zone
    }

    /// Whether the watch hunts me now.
    pub fn hunting(&self) -> bool {
        self.hunt.is_some()
    }

    /// One frame at `now` (ms): the referee's words, then whichever of the three polls is due.
    pub fn step(&mut self, now: f64, feed: &PvpFeed, player: Option<&Player>, out: &mut Out) {
        let level = player.map_or(f64::NAN, |p| p.level as f64);
        let ctx = FlagCtx { now, zone: feed.zone, level, me: feed.me.clone() };
        let mut fo = FlagOut::default();
        for g in &feed.wref {
            self.flag.heard(g, &ctx, &mut fo);
        }
        if self.flag_beat.due(now, false) {
            self.flag.beat(&ctx, &mut fo);
            self.flag.leave(&ctx, &mut fo);
        }
        flag_out(fo, out);
        if self.rules_poll.due(now, false) {
            self.rules_tick(now, feed, out);
        }
        if self.guards_poll.due(now, false) {
            self.guards_tick(now, feed, player, out);
        }
    }

    /// The flag's key or button (`toggle`).
    pub fn toggle(&mut self, now: f64, feed: &PvpFeed, level: f64, out: &mut Out) -> bool {
        let ctx = FlagCtx { now, zone: feed.zone, level, me: feed.me.clone() };
        let mut fo = FlagOut::default();
        let ok = self.flag.toggle(&ctx, &mut fo);
        flag_out(fo, out);
        ok
    }

    /// src/scenes/pvpRulesHost.js `tick`.
    fn rules_tick(&mut self, now: f64, feed: &PvpFeed, out: &mut Out) {
        let on = self.limited(feed.zone);
        let mut effects = feed.effects.clone();
        let t = self.rules.host_tick(on, self.was, feed.motor, &mut effects);
        let lock = pvp_lock_secs(self.flag.fight_left(now));
        self.rest_refusal = match (on, lock > 0.0) {
            (true, true) => Some(pvp_rest_lock_text(lock).english()),
            (true, false) => Some(pvp_rest_text().english()),
            _ => None,
        };
        // CLIENT-DECIDES (src/systems/wild/pvpRules.js stripPvpBuffs): the buffs the law ends go as a request.
        // The law drops the ended entries from the list, so the kept ones are walked as a subsequence.
        let mut kept = effects.iter().peekable();
        let mut ended: Vec<String> = Vec::new();
        for a in &feed.effects {
            if kept.peek() == Some(&a) {
                kept.next();
            } else if let Some(a) = a {
                ended.push(a.kind.clone());
            }
        }
        if !ended.is_empty() {
            out.intents.push(ask("pvp", "dispel", ended));
        }
        if t.ride_foot {
            out.intents.push(ask("pvp", "ride-foot", vec![]));
        }
        if t.recast_held {
            out.intents.push(ask("pvp", "recast-held", vec![]));
        }
        out.mid.extend(t.lines.iter().map(|l| l.english()));
        self.was = on;
    }

    /// src/scenes/pvpGuardsHost.js `tick`: the hunt begins, sends its hunters, and ends.
    fn guards_tick(&mut self, now: f64, feed: &PvpFeed, player: Option<&Player>, out: &mut Out) {
        let red = is_villain(self.flag.villainy().unwrap_or(f64::NAN));
        let on = feed.watch
            && feed.feet.is_some()
            && villain_hunted(red, feed.zone, feed.outdoors, feed.settled, feed.alive);
        if !on {
            if self.hunt.take().is_some() {
                out.intents.push(ask("pvp", "hunt-end", vec![]));
                out.mid.push(pvp_guards_gone().english());
            }
            return;
        }
        let hunt = self.hunt.get_or_insert_with(|| {
            out.mid.push(pvp_guards_come().english());
            Hunt { at: now, sent: 0.0 }
        });
        let (send, sent) = hunt_due(hunt.at, now, hunt.sent, feed.hunters as f64);
        hunt.sent = sent;
        let feet = feed.feet.unwrap_or_default();
        // "constantly come after": the hunters standing are set on my feet again each poll.
        out.intents.push(ask("pvp", "hunt-keep", vec![HUNT_TICKS.to_string(), coords(feet)]));
        if send > 0.0 {
            let fwd = [feed.yaw.sin(), 0.0, feed.yaw.cos()];
            let m = mirror_of(player);
            let mirror = serde_json::json!({ "level": m.level, "skills": m.skill_overrides, "stats": m.stats });
            out.intents.push(ask(
                "pvp",
                "hunt-guard",
                vec![send.to_string(), coords(feet), coords(fwd), mirror.to_string()],
            ));
        }
    }
}

/// The street I stand in as the safe streets read it (world.js locationIndex's row for the town's pixel): its type,
/// its exterior and its world rectangle (streamingWorld.js locationWorldRect), in the wire's world units.
pub fn street_zone(px: i32, py: i32, loc: &dfo_assets::maps::Location) -> dfo_arena::wild::safe::ZoneLoc {
    let (ox, oz) = dfo_terrain::stream::map_pixel_to_world_coords(px, py);
    let (tx, ty) = dfo_terrain::location::tile_origin(loc);
    let e = &loc.exterior.exterior_data;
    let (min_x, min_z) = (ox + f64::from(tx) * 2.0 * 128.0, oz + f64::from(ty) * 2.0 * 128.0);
    dfo_arena::wild::safe::ZoneLoc {
        location_type: Some(i64::from(loc.map_table_data.location_type)),
        has_exterior: e.width > 0 && e.height > 0,
        rect: Some(dfo_arena::wild::safe::LocRect {
            min_x,
            max_x: min_x + f64::from(e.width) * 4096.0,
            min_z,
            max_z: min_z + f64::from(e.height) * 4096.0,
        }),
    }
}

/// A town's pixel and its row as the safe streets read it.
pub type Street = ((i32, i32), dfo_arena::wild::safe::ZoneLoc);

/// settledAt over the town's own row: do the wire feet `p` stand in its streets.
pub fn settled_in(p: [f64; 3], street: Option<&Street>) -> bool {
    let Some(&((px, py), z)) = street else { return false };
    let at = move |x: f64, y: f64| ((x as i32, y as i32) == (px, py)).then_some(z);
    dfo_arena::wild::safe::settled_at(Some(p), Some(&at))
}

fn coords(p: [f64; 3]) -> String {
    format!("{},{},{}", p[0], p[1], p[2])
}

/// The flag's lines (mid-screen and the town talk) and my flag to the relay (`setWildFlag`).
fn flag_out(fo: FlagOut, out: &mut Out) {
    for s in fo.said {
        let line = s.line.english();
        out.mid.push(line.clone());
        out.talk.push(line);
    }
    for on in fo.sent {
        out.intents.push(ask("pvp", "flag", vec![(on as u8).to_string()]));
    }
}

/// `villainMirror(entity)`: my level, my live skills by DFU id and my live attributes.
pub fn mirror_of(player: Option<&Player>) -> VillainMirror {
    let level = player.map_or(f64::NAN, |p| p.level as f64);
    let skill = |id: i32| {
        let name = SKILL_NAMES_EN.get(id as usize).copied().unwrap_or("");
        player.and_then(|p| p.skills.iter().find(|s| s.name == name)).map_or(0.0, |s| s.value as f64)
    };
    let stat = |k: &str| {
        let i = STATS.iter().position(|s| *s == k);
        player.zip(i).map_or(0.0, |(p, i)| p.stats[i].0 as f64)
    };
    villain_mirror(level, skill, stat)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_villain_in_the_towns_rect_is_settled_and_one_past_it_is_not() {
        let z = dfo_arena::wild::safe::ZoneLoc {
            location_type: Some(0),
            has_exterior: true,
            rect: Some(dfo_arena::wild::safe::LocRect { min_x: 100.0, max_x: 8292.0, min_z: 200.0, max_z: 8392.0 }),
        };
        let street = ((0, 499), z);
        assert!(settled_in([4000.0, 0.0, 4000.0], Some(&street)));
        assert!(!settled_in([30000.0, 0.0, 4000.0], Some(&street)), "past the rect's margin");
        let farm = ((0, 499), dfo_arena::wild::safe::ZoneLoc { location_type: Some(3), ..z });
        assert!(!settled_in([4000.0, 0.0, 4000.0], Some(&farm)), "a farm is no settlement");
        assert!(!settled_in([4000.0, 0.0, 4000.0], None));
    }
    use dfo_intent::Intent;
    use serde_json::json;

    fn feed() -> PvpFeed {
        PvpFeed {
            zone: true,
            me: Some("me".into()),
            watch: true,
            settled: true,
            outdoors: true,
            feet: Some([1.0, 0.0, 2.0]),
            alive: true,
            ..PvpFeed::default()
        }
    }

    #[test]
    fn a_red_villain_in_town_is_hunted_and_the_hunt_ends_out_of_the_streets() {
        let mut h = PvpHosts::default();
        let mut f = feed();
        f.wref = vec![json!({ "k": "flag", "id": "me", "f": 1 }), json!({ "k": "vil", "n": 99999 })];
        let mut out = Out::default();
        h.step(0.0, &f, None, &mut out);
        assert!(h.flag.on(), "the referee's word put my flag up");
        assert!(h.hunting());
        assert!(out.mid.iter().any(|l| l.contains("guards come")), "{:?}", out.mid);
        let sent: Vec<_> =
            out.intents.iter().filter(|i| matches!(i, Intent::Ui(a) if a.verb == "hunt-guard")).collect();
        assert_eq!(sent.len(), 1, "the first hunters go at once");
        f.wref.clear();
        f.settled = false;
        let mut out = Out::default();
        h.step(1000.0, &f, None, &mut out);
        assert!(!h.hunting());
        assert!(out.mid.iter().any(|l| l.contains("stop the hunt")));
    }

    #[test]
    fn the_flag_going_up_asks_the_buffs_ended() {
        let mut h = PvpHosts::default();
        let mut f = feed();
        f.wref = vec![json!({ "k": "flag", "id": "me", "f": 1 })];
        f.effects = vec![Some(ActiveEffect { kind: "shield".into(), ..ActiveEffect::default() })];
        let mut out = Out::default();
        h.step(0.0, &f, None, &mut out);
        assert!(out.intents.iter().any(|i| matches!(i, Intent::Ui(a) if a.verb == "dispel")), "{:?}", out.intents);
        assert!(h.rest_refusal.is_some());
    }
}
