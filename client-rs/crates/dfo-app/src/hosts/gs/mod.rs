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
pub mod pump;
pub mod swing;
pub mod told;
pub mod vitals;
pub mod wear;

use dfo_audio::clips::{hit_sound_for, ENEMY_HIT_VOLUME};
use dfo_audio::cues::{Clip, Cue};
use dfo_items::locale::LocaleText;
use dfo_net::gs_hosts::foes::FoesEvent;
use dfo_net::gs_hosts::led::LedEvent;
use dfo_net::gs_hosts::loot::{LootEvent, LootLane};
use dfo_net::gs_hosts::vitals::VitalsEvent;
use dfo_net::gs_hosts::wear::WearEvent;
use dfo_net::gs_hosts::HostEvent;
use dfo_wire::gs::GS_FOE_OWNER;
use serde_json::{json, Value};

use super::combat::foes::{BodyWord, FoePool};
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

/// src/scenes/hostCombat.js `calmLine`: the HUD line for a foe of kind `m` talked down with language skill `s`, in the
/// player's language (`text`: the foe's localised name, then the Port table's `gs.calm.line`).
pub fn calm_line(m: u32, s: u32, text: &LocaleText) -> String {
    let port = |key: &str, en: &str| text.read_table("Port_Strings", key).unwrap_or(en).to_owned();
    let shown = dfo_arena::arena::ladder::enemy_display_name(i64::from(m)).map(str::to_owned);
    let foe = text.enemy_name(&json!(m), Some(shown.unwrap_or_else(|| port("gs.calm.foe", "The enemy"))));
    let skill = dfo_sheet::skills::SKILL_NAMES_EN.get(s as usize).copied().unwrap_or("");
    port("gs.calm.line", "{foe} is pacified by your {skill} skill.")
        .replace("{foe}", &foe.unwrap_or_default())
        .replace("{skill}", skill)
}

/// The pools after the server's `harm` rows took `harm` off this player's health (gsFoesHost.js servedRoll's
/// damage through the dungeon's own door, which floors the health at none).
// shortcut: foeDamageScaled's scale is 1 (the held foes' damageScale is not carried on the harm row); carry it when
// the led foe record does.
pub fn harmed(v: dfo_net::gs_hosts::vitals::Vitals, harm: f64) -> dfo_net::gs_hosts::vitals::Vitals {
    let dmg = dfo_combat::damage::stock::foe_damage_scaled(false, None, harm);
    dfo_net::gs_hosts::vitals::Vitals { health: (v.health - dmg).max(0.0), ..v }
}

/// The game server's display hosts of one page.
pub struct GsDisplay {
    pub blows: blow::Blows,
    pub mauls: maul::Mauls,
    /// The held-foe swing's doors (gsLedHost.js struck, swing, maul).
    pub swings: swing::HeldSwings,
    pub bodies: body::Bodies,
    /// The player's language for the lines said here; English (no table) until the client loads a locale.
    pub text: LocaleText,
    /// The last frame's rows, for the draw and the tests.
    pub last: GsOut,
    /// The hit sounds' roll.
    seed: u32,
    /// Each peer's look as the server holds it worn (gsWearHost.js `dressedLook`), by relay id, for the peers' draw.
    pub dressed: Vec<(String, Value)>,
    /// The corpse window's asks of this frame (hosts::windows::corpse), read before the bodies' pump.
    pub asks: Vec<crate::hosts::windows::corpse::CorpseAsk>,
    /// The damage frame's pass (dfo_rulesm served_swings): which reached foes wait for the server's verdict.
    pub served: dfo_rulesm::served_swings::ServedSwings,
    /// The local player's weapon machine.
    machine: dfo_combat::swing::WeaponMachine,
}

impl Default for GsDisplay {
    fn default() -> Self {
        GsDisplay {
            blows: Default::default(),
            mauls: Default::default(),
            swings: Default::default(),
            bodies: Default::default(),
            text: Default::default(),
            last: Default::default(),
            seed: 0,
            dressed: Vec::new(),
            asks: Default::default(),
            served: Default::default(),
            machine: dfo_combat::swing::WeaponMachine::new(false, false),
        }
    }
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
        pool: &mut FoePool,
    ) -> &GsOut {
        let mut out = GsOut::default();
        out.up.append(&mut self.swings.queued);
        for e in told {
            self.route(e, now, lane.as_deref_mut(), dungeon, pool, &mut out);
        }
        // the led host's `fell`: a body the server lays its list on; one it let go holds nothing (`_gsBody` false)
        for key in std::mem::take(&mut pool.fell) {
            if self.bodies.fell(key, now, lane.as_deref()) {
                pool.set_body(key, BodyWord::Held);
            }
        }
        for key in pool.keys() {
            if pool.get(key).is_some_and(|f| f.body == BodyWord::Held) && self.bodies.of(key).is_none() {
                pool.set_body(key, BodyWord::Refused);
            }
        }
        // the corpse window's intents: a held body's window and takes (claimed of the server by the ledger), a
        // peer's body peeked at once
        for a in std::mem::take(&mut self.asks) {
            use crate::hosts::windows::corpse::{BodyRef, CorpseAsk};
            match a {
                CorpseAsk::Open(BodyRef::Held(k)) => self.bodies.window(k, true, now, lane.as_deref(), &mut out),
                CorpseAsk::Close(BodyRef::Held(k)) => self.bodies.window(k, false, now, lane.as_deref(), &mut out),
                CorpseAsk::Take { body: BodyRef::Held(k), row, n } => {
                    self.bodies.take(k, row, n, now, lane.as_deref(), &mut out)
                }
                CorpseAsk::Open(BodyRef::Peer { from, seq }) => dungeon.bodies.peek_now(&from, seq),
                // a layout body's presses are the room's (room_loot `door`, read off the same presses); a peer's
                // body's takes wait on its owner (exteriorFoes.js)
                CorpseAsk::Open(BodyRef::Layout(_))
                | CorpseAsk::Close(BodyRef::Layout(_) | BodyRef::Peer { .. })
                | CorpseAsk::Take { body: BodyRef::Layout(_) | BodyRef::Peer { .. }, .. } => {}
            }
        }
        self.bodies.pump(now, lane.as_deref(), &mut out);
        // the room's words on containers the server judges carry its verdicts on this player's room claims
        for (_, l) in &out.words {
            dungeon.room.hear(l, lane.as_deref()); // hosts3-gaps6: a layout body's state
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

    fn route(
        &mut self,
        e: &HostEvent,
        now: f64,
        lane: Option<&mut LootLane>,
        d: &mut DungeonHosts,
        pool: &mut FoePool,
        out: &mut GsOut,
    ) {
        match e {
            // a key is the dungeon pool's led number (hosts::dungeon::led `dungeon_led_number`) or the encounter
            // pool's (hosts::combat::foes, past every led number)
            HostEvent::Led(LedEvent::Hold { key, i, .. }) => {
                d.led.hold(*key as i64, true);
                self.swings.hold(*key, i.as_u64());
                self.bodies.held(*key, i);
            }
            HostEvent::Led(LedEvent::LetGo(key)) => {
                d.led.hold(*key as i64, false);
                self.swings.hold(*key, None);
            }
            // the led host's pump (hosts::gs::pump) calls the pool's `fell` too, a report later; the stream's record
            // lays the body at once, and a second fall of the same body is the same body
            HostEvent::Led(LedEvent::Sync { key, by_other, mine, .. }) if *by_other || *mine => pool.fell.push(*key),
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
                d.layout.apply(data, now); // hosts3-gaps6
                if let Some(bw) = data.get("bw").and_then(Value::as_array) {
                    d.bodies.hear(GS_FOE_OWNER, data.get("k").and_then(Value::as_str), bw);
                }
            }
            HostEvent::Foes(FoesEvent::Calm { m, s }) => out.lines.push(calm_line(*m, *s, &self.text)),
            HostEvent::Loot(LootEvent::Words { k, l }) => out.words.push((k.clone(), l.clone())),
            HostEvent::Vitals(VitalsEvent::Died) => out.died = true,
            HostEvent::Wear(WearEvent::Refused(line)) => out.lines.push((*line).to_owned()),
            HostEvent::Led(LedEvent::Served { live: false, .. }) => {
                self.mauls.forget();
                self.swings.forget();
                self.bodies.stop(now, out);
                // every body is set aside for the next room, to be asked for again there (`park`)
                for key in pool.keys() {
                    pool.set_body(key, BodyWord::Unset);
                }
            }
            _ => {}
        }
    }

    /// The peers' looks dressed with the wear host's kits: a peer the server holds a kit for wears its rows in place
    /// of the look's own items; one with none keeps its look. A peer with no look is not drawn.
    pub fn dress<'a>(
        &mut self,
        peers: impl Iterator<Item = (&'a str, &'a Value)>,
        kits: &indexmap::IndexMap<String, Vec<Value>>,
    ) {
        self.dressed = peers
            .filter(|(_, look)| look.is_object())
            .map(|(id, look)| {
                let worn = kits.get(id).map_or_else(|| look.clone(), |rows| wear::dressed_look(look, rows));
                (id.to_owned(), worn)
            })
            .collect();
    }

    /// What the last frame's verdicts play (gsBlowHost.js landServedBlow, landServedShot): a swing or a shaft that took
    /// health rings its hit, a spell's landing rings none; and the health the server's `harm` rows took off this player,
    /// for the fight's pain cry. A held foe's blow at another plays nothing here: its number is the server's to land.
    // shortcut: Played carries no blade and no foe feet, so the hit is a weapon's, heard at the ear, and a miss's
    // sound (zeroDamageHitSound needs the blade) plays none; carry both on Played once the swing pass keeps them.
    pub fn played(&mut self) -> (Vec<Cue>, f64) {
        let (mut cues, mut harm) = (Vec::new(), 0.0);
        for p in &self.last.plays {
            match p {
                Play::Blow(b) if b.d > 0.0 && !b.spell => {
                    self.seed = (self.seed | 1).wrapping_mul(0x2c1b_3c6d).rotate_left(13);
                    let clip = hit_sound_for(true, f64::from(self.seed) / (f64::from(u32::MAX) + 1.0));
                    cues.push(Cue::OneShot { clip: Clip::Index(clip as u32), volume: ENEMY_HIT_VOLUME, pitch: 1.0 });
                }
                Play::Harm(d) => harm += d,
                _ => {}
            }
        }
        (cues, harm)
    }

    /// dungeonContext.js's melee hit frame on the foes the server holds: each held foe the swing reaches from `eye`
    /// looking `fwd` is kept for its verdict and its `hit` queued (gsLedHost.js `struck`), with the strike as its way.
    /// Answers how many.
    pub fn press(&mut self, now: f64, pool: &FoePool, eye: [f64; 3], fwd: [f64; 3], way: Option<&str>) -> usize {
        use dfo_rulesm::served_swings::ReachedFoe;
        let keys = self.swings.reached(pool, eye, fwd);
        // gsBlowHost.js servedSwings at the damage frame: each reached foe the held door holds is the server's
        // hosts3-gaps6: a layout foe the server streams is the room's own (dungeon::layout_foes), by its number
        let layout = |k: u64| {
            let f = pool.get(k).filter(|f| f.owner == GS_FOE_OWNER)?;
            crate::hosts::dungeon::layout_foes::LayoutFoes::number_of(f.id)
        };
        let reached: Vec<ReachedFoe> = keys
            .iter()
            .map(|k| ReachedFoe {
                id: *k,
                led_held: self.swings.of(*k).is_some(),
                own_from: layout(*k).is_none(),
                room_foe: layout(*k).is_some(),
                enc_id: None,
                gs: self.swings.of(*k).map(|i| i as f64),
                sur_i: None,
                index: layout(*k).map_or(-1.0, |i| i as f64),
            })
            .collect();
        let hand = blow::SwingHand { way: way.map(str::to_owned), ..blow::SwingHand::default() };
        let mut n = 0;
        for r in self.served.swing(&reached, true, now).into_iter().filter(|r| r.served) {
            let went = match (r.led, layout(r.foe)) {
                (true, _) => self.swings.struck(&mut self.blows, r.foe, now, hand.clone()),
                (false, Some(i)) => self.swings.struck_layout(&mut self.blows, i, now, hand.clone()),
                (false, None) => false,
            };
            n += usize::from(went);
        }
        n
    }

    /// The local player's weapon machine (src/characters/weaponStates.js machineAttack, machineStep): a press starts a
    /// click strike (src/combat/playerWeapon.js `_rollClickStrike`), and the blow goes to the held foes at the machine's
    /// `hit` moment, not at the press. `speed` is the live Speed the swing's clock reads (classic timing, no ctx).
    /// Answers the strike's name at its hit, for [`GsDisplay::press`].
    // shortcut: an armed melee machine with no wielder ctx (no weight, strength or pace) stands for every hand; a bow,
    // a gun or bare hands step their own machine once the fight host knows the hand.
    pub fn swing_step(&mut self, dt_s: f64, pressed: bool, speed: f64) -> Option<&'static str> {
        use dfo_combat::swing::{MachineEvent, WeaponState};
        if pressed && self.machine.state == WeaponState::Idle {
            self.seed = (self.seed | 1).wrapping_mul(0x2c1b_3c6d).rotate_left(13);
            let roll = f64::from(self.seed) / (f64::from(u32::MAX) + 1.0);
            if let Some(st) = WeaponState::from_name(dfo_combat::reach::roll_click_strike(roll)) {
                self.machine.attack(st);
            }
        }
        let state = self.machine.state;
        self.machine.step(dt_s, speed, None).contains(&MachineEvent::Hit).then(|| state.name())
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
mod dress_tests {
    use super::*;

    #[test]
    fn a_harm_row_lowers_the_health_to_none_at_most() {
        let v = dfo_net::gs_hosts::vitals::Vitals {
            health: 50.0,
            max_health: 50.0,
            magicka: 0.0,
            max_magicka: 0.0,
            fatigue: 0.0,
            max_fatigue: 0.0,
        };
        assert_eq!(harmed(v, 6.0).health, 44.0);
        assert_eq!(harmed(v, 80.0).health, 0.0);
        assert_eq!(harmed(v, 6.0).max_health, 50.0);
    }

    #[test]
    fn a_peer_with_a_kit_wears_the_servers_rows() {
        let mut g = GsDisplay::default();
        let look = json!({ "items": [{ "equipSlot": 18, "templateIndex": 1 }] });
        let none = Value::Null;
        let mut kits = indexmap::IndexMap::new();
        kits.insert("a".to_owned(), vec![json!({ "equipSlot": 18, "templateIndex": 9 })]);
        g.dress([("a", &look), ("b", &look), ("c", &none)].into_iter(), &kits);
        assert_eq!(g.dressed.len(), 2, "no look, no draw");
        assert_eq!(g.dressed[0].1["items"][0]["templateIndex"], json!(9));
        assert_eq!(g.dressed[1].1, look);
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
        g.step(
            0.0,
            &[HostEvent::Led(LedEvent::Hold { key: n as u64, i: json!(9), own: true })],
            None,
            &mut d,
            &mut FoePool::default(),
        );
        let f = LedFoe { seq: 4, loose: true, ..Default::default() };
        assert!(d.led.held(&f));
        assert_eq!(d.led.kept(&f, 6.0, "fall", false, false), 0.0);
        let out = g.step(1.0, &[], None, &mut d, &mut FoePool::default());
        assert_eq!(out.up, vec![json!({ "t": "hit", "i": n, "xs": 1, "kind": "spell", "dmg": 6.0, "wy": 3, "fl": 1 })]);
        g.step(2.0, &[HostEvent::Led(LedEvent::LetGo(n as u64))], None, &mut d, &mut FoePool::default());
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
        let out = g.step(0.0, &told, None, &mut d, &mut FoePool::default());
        assert_eq!(out.lines, vec!["Rat is pacified by your Etiquette skill.".to_string(), "No.".into()]);
        assert!(out.died);
        assert_eq!(out.plays, vec![Play::Harm(4.0)]);
        assert_eq!(out.words.len(), 1);
    }

    #[test]
    fn a_landed_swing_rings_a_hit_a_spell_none_and_the_harm_is_summed() {
        let blow = |d: f64, spell: bool| {
            Play::Blow(blow::Played { key: "x5".into(), d, shaft: false, spell, dose_spent: false })
        };
        let mut g = GsDisplay::default();
        g.last.plays = vec![blow(7.0, false), blow(0.0, false), blow(5.0, true), Play::Harm(3.0), Play::Harm(2.5)];
        let (cues, harm) = g.played();
        assert_eq!(harm, 5.5);
        assert_eq!(cues.len(), 1, "{cues:?}");
        let Cue::OneShot { clip: Clip::Index(c), volume, .. } = &cues[0] else { panic!("{cues:?}") };
        assert!((dfo_audio::clips::sound::HIT1 as u32..dfo_audio::clips::sound::HIT1 as u32 + 5).contains(c));
        assert_eq!(*volume, ENEMY_HIT_VOLUME);
    }

    #[test]
    fn the_calm_line_is_said_in_the_players_language() {
        let mut text = LocaleText::default();
        text.locale = "de".into();
        text.patch("de", "Port_Strings", [("gs.calm.line".to_string(), "{foe} beruhigt ({skill}).".to_string())]);
        assert_eq!(calm_line(0, 1, &text), "Rat beruhigt (Etiquette).");
        assert_eq!(calm_line(0, 1, &LocaleText::default()), "Rat is pacified by your Etiquette skill.");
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
        let out =
            g.step(0.0, &h.told.events, h.hosts.loot.lane_mut(), &mut DungeonHosts::default(), &mut FoePool::default());
        assert!(out.lines.iter().any(|l| l.contains("pacified")), "{:?}", out.lines);
    }

    #[test]
    fn a_pool_foe_the_server_holds_falls_into_a_body_and_one_let_go_holds_nothing() {
        use crate::world::frame::FoeTells;
        use dfo_intent::{Mobile, MobileAnim, MobileKind};
        let kind = MobileKind::Monster { mobile_type: 7, female: false };
        let m = Mobile { id: 4, kind, anim: MobileAnim::Idle, feet: [0.0; 3], yaw: 0.0 };
        let mut pool = FoePool::default();
        pool.step(&[FoeTells { owner: "a".into(), id: 4, health: Some(0.0), ..Default::default() }], &[m]);
        let key = pool.puppet_of("a", 4.0).unwrap();
        let mut lane = dfo_net::gs_hosts::loot::LootHost::new();
        lane.welcome(Some(&json!("d")), false);
        let (mut g, mut d) = (GsDisplay::default(), DungeonHosts::default());
        let hold = HostEvent::Led(LedEvent::Hold { key, i: json!(9), own: false });
        let dead = HostEvent::Led(LedEvent::Sync { key, record: json!({ "d": 1 }), by_other: true, mine: false });
        g.step(0.0, &[hold, dead], lane.lane_mut(), &mut d, &mut pool);
        assert_eq!(pool.get(key).unwrap().body, BodyWord::Held);
        assert!(g.bodies.of(key).is_some_and(|b| b.canon == "enc:9" && b.shut));
        g.step(1000.0, &[HostEvent::Led(LedEvent::Lives(key))], lane.lane_mut(), &mut d, &mut pool);
        assert_eq!(pool.get(key).unwrap().body, BodyWord::Refused, "a body let go holds nothing");
    }

    #[test]
    fn a_press_strikes_at_the_machines_hit_not_at_once() {
        let mut g = GsDisplay::default();
        assert_eq!(g.swing_step(0.0, true, 50.0), None, "the press itself lands nothing");
        let hit = (0..200).find_map(|_| g.swing_step(1.0 / 60.0, false, 50.0));
        assert!(hit.is_some_and(|w| w.starts_with("Strike")), "{hit:?}");
    }
}
