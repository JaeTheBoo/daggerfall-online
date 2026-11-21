//! The game server's rows on the page's display side (src/scenes/gs*Host.js). The session and its six feature hosts
//! are dfo-net's (`gs::GsSession`, `gs_hosts::GsHosts`), routed each frame by the combat list's
//! `hosts::combat::gs::GsHostsHere` (with the online source's rows, `WorldSource::gs_rows`, joined to its feed); what
//! they told the game ([`HostEvent`]) is read here, after that step:
//!
//! - the held foes' word goes to the dungeon's pool door (`hosts::dungeon::led`), the foes stream's body digests to
//!   the body reader (`hosts::dungeon::body_loot`);
//! - the verdicts on this player's blows ([`blow`], gsBlowHost.js), on held foes' blows at each other ([`maul`],
//!   gsMaulHost.js) and the bodies of held foes ([`body`], gsBodyHost.js) are kept and played as [`Play`] rows;
//! - the blows the dungeon's pool told up go to the socket as `hit` frames ([`told`], gsToldHost.js);
//! - the lines the hosts say (a calm, a refused wear, a refused blow) and the server's call of this player's death.
//!
//! Nothing here lands a blow or moves a piece: the server rolls them, and the page only shows its verdicts.

pub mod blow;
pub mod body;
pub mod maul;
pub mod told;

use dfo_net::gs_hosts::foes::FoesEvent;
use dfo_net::gs_hosts::led::LedEvent;
use dfo_net::gs_hosts::loot::{LootEvent, LootLane};
use dfo_net::gs_hosts::vitals::VitalsEvent;
use dfo_net::gs_hosts::wear::WearEvent;
use dfo_net::gs_hosts::HostEvent;
use dfo_wire::gs::GS_FOE_OWNER;
use serde_json::{json, Value};

use super::dungeon::DungeonHosts;

/// A verdict the page plays (its sound, blood, cry and number): the server's numbers, never the page's roll.
#[derive(Clone, Debug, PartialEq)]
pub enum Play {
    /// This player's swing, shaft or spell, by the foe's wire name (`x5` a held foe, `l3` a layout foe).
    Blow(blow::Played),
    /// A held foe's blow at another (or at the server's own foe).
    Maul(maul::Played),
    /// A foe's blow at this player the server rolled: its damage.
    Harm(f64),
}

/// What the game server's rows hand the client this frame.
#[derive(Debug, Default, PartialEq)]
pub struct GsOut {
    /// Lines over the middle of the screen.
    pub lines: Vec<String>,
    /// Frames for the game server's socket.
    pub up: Vec<Value>,
    /// The verdicts to play.
    pub plays: Vec<Play>,
    /// The room's words on containers the server judges (`applyDungeonActions(GS_FOE_OWNER, { k, l })`).
    pub words: Vec<(String, Vec<Value>)>,
    /// The server called this player dead (`forcePlayerDeath`).
    pub died: bool,
    /// Pieces for the pack: a granted claim's (under the server's `uid`), or one laid on a body and handed back.
    pub given: Vec<(Value, f64)>,
}

/// src/scenes/hostCombat.js `calmLine`: the HUD line for a foe of kind `m` talked down with language skill `s`.
pub fn calm_line(m: u32, s: u32) -> String {
    let foe = dfo_arena::arena::ladder::enemy_display_name(i64::from(m)).unwrap_or("The enemy");
    let skill = dfo_sheet::skills::SKILL_NAMES_EN.get(s as usize).copied().unwrap_or("");
    format!("{foe} is pacified by your {skill} skill.")
}

/// The game server's display hosts of one page.
#[derive(Default)]
pub struct GsDisplay {
    pub blows: blow::Blows,
    pub mauls: maul::Mauls,
    pub bodies: body::Bodies,
    /// The last frame's rows, for the draw and the tests.
    pub last: GsOut,
}

impl GsDisplay {
    /// One frame at `now` (the page clock, ms): `told` what the hosts told the game this frame, oldest first; `lane`
    /// the loot host's lane while the server judges this dungeon's loot.
    pub fn step(
        &mut self,
        now: f64,
        told: &[HostEvent],
        mut lane: Option<&mut LootLane>,
        dungeon: &mut DungeonHosts,
    ) -> &GsOut {
        let mut out = GsOut::default();
        for e in told {
            self.route(e, now, lane.as_deref_mut(), dungeon, &mut out);
        }
        self.bodies.pump(now, lane.as_deref(), &mut out);
        // the room's words on containers the server judges carry its verdicts on this player's room claims
        for (_, l) in &out.words {
            for y in l.iter().filter_map(|w| w.get("y")).filter_map(Value::as_array).flatten() {
                let (Some(id), Some(g)) = (y.get(0).and_then(Value::as_str), y.get(1).and_then(Value::as_f64)) else {
                    continue;
                };
                let why = lane.as_deref().and_then(|l| l.refused_text(id));
                out.lines.extend(dungeon.room.verdict(id, g, false, why));
            }
        }
        out.up.extend(dungeon.led.told.drain(..).filter_map(|t| told::tell(&t)));
        self.last = out;
        &self.last
    }

    fn route(&mut self, e: &HostEvent, now: f64, lane: Option<&mut LootLane>, d: &mut DungeonHosts, out: &mut GsOut) {
        match e {
            // the dungeon pool's key is its led number (hosts::dungeon::led `dungeon_led_number`)
            HostEvent::Led(LedEvent::Hold { key, i, .. }) => {
                d.led.hold(*key as i64, true);
                self.bodies.held(*key, i);
            }
            HostEvent::Led(LedEvent::LetGo(key)) => d.led.hold(*key as i64, false),
            // shortcut: the pool's `fell` is a no-op in hosts::combat::gs (PageGame), so a held foe's death by the
            // stream's record stands in for its body falling; take the pool's own call once it stands.
            HostEvent::Led(LedEvent::Sync { key, by_other, mine, .. }) if *by_other || *mine => {
                self.bodies.fell(*key, now, lane.as_deref());
            }
            HostEvent::Led(LedEvent::Lives(key)) => self.bodies.lives(*key, now),
            HostEvent::Led(LedEvent::Away(key)) => self.bodies.away(*key),
            HostEvent::Led(LedEvent::Forget(key)) => self.bodies.forget(*key),
            HostEvent::Led(LedEvent::Loot(f)) => self.bodies.loot(f, lane, now, out),
            HostEvent::Led(LedEvent::Maul(f)) => {
                let here = |i: u64| d.led.holds(i as i64);
                out.plays.extend(self.mauls.verdict(f, now, &here).map(Play::Maul));
            }
            HostEvent::Led(LedEvent::Blow { frame, .. }) | HostEvent::Foes(FoesEvent::Blow(frame)) => {
                match self.blows.verdict(frame, now) {
                    Some(blow::Verdict::Played(p)) => out.plays.push(Play::Blow(p)),
                    Some(blow::Verdict::Said(line)) => out.lines.push(line.to_owned()),
                    Some(blow::Verdict::Quiet) | None => {}
                }
            }
            HostEvent::Led(LedEvent::Harm { frame, .. }) | HostEvent::Foes(FoesEvent::Harm(frame)) => {
                out.plays.push(Play::Harm(frame.get("dmg").and_then(Value::as_f64).unwrap_or(0.0)));
            }
            HostEvent::Foes(FoesEvent::Apply(data)) => {
                if let Some(bw) = data.get("bw").and_then(Value::as_array) {
                    d.bodies.hear(GS_FOE_OWNER, data.get("k").and_then(Value::as_str), bw);
                }
            }
            HostEvent::Foes(FoesEvent::Calm { m, s }) => out.lines.push(calm_line(*m, *s)),
            HostEvent::Loot(LootEvent::Words { k, l }) => out.words.push((k.clone(), l.clone())),
            HostEvent::Vitals(VitalsEvent::Died) => out.died = true,
            HostEvent::Wear(WearEvent::Refused(line)) => out.lines.push((*line).to_owned()),
            HostEvent::Led(LedEvent::Served { live: false, .. }) => {
                self.mauls.forget();
                self.bodies.stop(now, out);
            }
            _ => {}
        }
    }

    /// `--scene gs`: the offline sample, what a dungeon's server would say on its first frames (its welcome, a foe it
    /// holds, a calm, a refused set), for the combat list's game server hosts to route.
    pub fn sample() -> Vec<dfo_net::gs::GsEvent> {
        use dfo_net::gs::GsEvent;
        vec![
            GsEvent::Welcome(json!({ "foes": true, "loot": "gs:sample", "vt": 1 })),
            GsEvent::Frame(json!({ "t": "calm", "i": 1, "m": 0, "s": 1 })),
            GsEvent::Frame(json!({ "t": "worn", "q": 1, "why": "busy" })),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::dungeon::led::{dungeon_led_number, LedFoe};

    #[test]
    fn the_hold_word_reaches_the_dungeon_pool_and_its_told_blow_goes_up() {
        let mut g = GsDisplay::default();
        let mut d = DungeonHosts::default();
        d.led.step(None, true);
        let n = dungeon_led_number(4);
        g.step(0.0, &[HostEvent::Led(LedEvent::Hold { key: n as u64, i: json!(9), own: true })], None, &mut d);
        let f = LedFoe { seq: 4, loose: true, ..Default::default() };
        assert!(d.led.held(&f));
        assert_eq!(d.led.kept(&f, 6.0, "fall", false, false), 0.0);
        let out = g.step(1.0, &[], None, &mut d);
        assert_eq!(out.up, vec![json!({ "t": "hit", "i": n, "xs": 1, "kind": "spell", "dmg": 6.0, "wy": 3, "fl": 1 })]);
        g.step(2.0, &[HostEvent::Led(LedEvent::LetGo(n as u64))], None, &mut d);
        assert!(!d.led.held(&f));
    }

    #[test]
    fn the_hosts_lines_and_the_death_are_handed_on() {
        let mut g = GsDisplay::default();
        let mut d = DungeonHosts::default();
        let told = [
            HostEvent::Foes(FoesEvent::Calm { m: 0, s: 1 }),
            HostEvent::Wear(WearEvent::Refused("No.")),
            HostEvent::Vitals(VitalsEvent::Died),
            HostEvent::Foes(FoesEvent::Harm(json!({ "t": "harm", "i": 1, "dmg": 4 }))),
            HostEvent::Loot(LootEvent::Words { k: "d".into(), l: vec![json!({ "k": "loot:1" })] }),
        ];
        let out = g.step(0.0, &told, None, &mut d);
        assert_eq!(out.lines, vec!["Rat is pacified by your Etiquette skill.".to_string(), "No.".into()]);
        assert!(out.died);
        assert_eq!(out.plays, vec![Play::Harm(4.0)]);
        assert_eq!(out.words.len(), 1);
    }

    #[test]
    fn the_sample_routes_to_lines() {
        let mut h = crate::hosts::combat::gs::GsHostsHere::new(None, false);
        let feed = crate::hosts::combat::gs::GsFeed {
            mode: Some(dfo_net::gs_hosts::Mode::Dungeon),
            events: GsDisplay::sample(),
            ..Default::default()
        };
        h.step(0.0, 0.016, &feed, &mut Default::default());
        let mut g = GsDisplay::default();
        let out = g.step(0.0, &h.told.events, h.hosts.loot.lane_mut(), &mut DungeonHosts::default());
        assert!(out.lines.iter().any(|l| l.contains("pacified")), "{:?}", out.lines);
    }
}
