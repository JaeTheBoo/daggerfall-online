//! The magic list's scene hosts, stood in the app beside the fight host (hosts/combat/fight.rs), which keeps the
//! readied spell, the casting hands and the release's ask (`magic cast`). These read that ask and the game server's
//! word on it:
//!
//! - [`flight`]: the cast's missile and its impact flash as src/scenes/hostMagic.js draws them;
//! - [`cast`]: src/scenes/gsMagicHost.js's cast door, the release sent up where the game server counts the spell, and
//!   its refusal read for the HUD;
//! - [`aura`]: src/scenes/auraHost.js's gather of the auras and armory kits worn on mine and the peers' bodies.
//!
//! src/scenes/hostEnchant.js's display seams are the windows' (hosts/windows/enchant.rs). Nothing here lands a spell:
//! what a cast struck, cost and did is the server's.

pub mod aura;
pub mod cast;
pub mod flight;
pub mod mw_fx;

use dfo_audio::cues::Cue;
use dfo_intent::{Intent, Place, Player, UiAsk, WorldView};
use dfo_net::gs_hosts::magic::MagicEvent;
use dfo_net::gs_hosts::{HostEvent, Mode};
use dfo_render::{Camera, SceneData};
use serde_json::Value;

use crate::hosts::combat::gs::GsHostsHere;

/// What the magic hosts read each frame beside the view.
#[derive(Clone, Debug, Default)]
pub struct MagicFeed {
    /// The spellbook's records as the online driver holds them (`rangeType`, `element`, `effects`, `index`); empty
    /// offline, where no cast goes up.
    pub book: Vec<Value>,
    /// The room's frame a cell's or a building's cast is told in (the online driver's); None in a dungeon.
    pub frame: Option<crate::online::CastFrame>,
    pub aura: aura::AuraFeed,
    /// The player holds a silence (mysticism.js silenceBlocksCast), so a refused cast says it.
    pub silenced: bool,
}

/// What a frame of the magic hosts asks of the game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MagicOut {
    pub mid: Vec<String>,
    pub intents: Vec<Intent>,
    pub cues: Vec<Cue>,
}

#[derive(Default)]
pub struct MagicHosts {
    pub feed: MagicFeed,
    pub cast: cast::CastDoor,
    pub flights: flight::Flights,
    pub aura: aura::AuraHost,
    /// Morrowind's spell effects running in the world (src/scenes/mwMagicFx.js).
    pub mw_fx: mw_fx::MwMagicFx,
    pub out: MagicOut,
    /// The Light effect's candle while it burns (src/scenes/magicCandle.js).
    pub candle: Option<LitCandle>,
    /// The wobble's rolls: cosmetic, nothing else reads them.
    rolls: u32,
    /// The server's markers on the player (`fx` rounds' `l`, gsMagicHost.js rounds -> setServedLingering), so a
    /// silence the server holds reads here; a new welcome clears them.
    pub worn: Value,
}

impl MagicHosts {
    /// The player holds a silence: the feed's own word, or a served marker (mysticism.js silenceBlocksCast).
    pub fn silenced(&self) -> bool {
        self.feed.silenced || dfo_sysa::mysticism::is_silenced(Some(&self.worn))
    }

    /// The served markers as the PvP rules' strip reads them (pvpRules.js stripPvpBuffs): kinds the server holds, none
    /// of them my own cast.
    pub fn worn_effects(&self) -> Vec<Option<dfo_arena::pvp::rules::ActiveEffect>> {
        let list = self.worn.get("activeEffects").and_then(Value::as_array);
        let kind = |a: &Value| a.get("kind").and_then(Value::as_str).map(str::to_string);
        let effect = |k| dfo_arena::pvp::rules::ActiveEffect { kind: k, ..Default::default() };
        list.map(|l| l.iter().map(|a| kind(a).map(effect)).collect()).unwrap_or_default()
    }

    /// The `fx` rounds and welcomes heard this frame set the served markers (servedSpell.js setServedLingering).
    fn wear(&mut self, told: &[HostEvent]) {
        for e in told {
            match e {
                HostEvent::Magic(MagicEvent::Rounds(r)) => {
                    if !self.worn.is_object() {
                        self.worn = serde_json::json!({ "activeEffects": [] });
                    }
                    let l = r.get("l").cloned().unwrap_or_default();
                    dfo_sysb::sw::served_spell::set_served_lingering(&mut self.worn, &l, &Value::Null, &mut || {
                        Value::Null
                    });
                }
                HostEvent::Magic(MagicEvent::ClearLingering) => {
                    dfo_sysb::sw::served_spell::clear_served_lingering(&mut self.worn);
                }
                _ => {}
            }
        }
    }
}

/// The Light effect (15, 255) on the caster: its candle burns until `until_ms` on the hosts' clock.
#[derive(Clone, Debug, Default)]
pub struct LitCandle {
    pub until_ms: f64,
    pub wobble: dfo_hosts::marks::CandleWobble,
}

/// A book record's Light effect on the caster, as its duration in rounds (src/systems/effects.js rollDuration); None
/// when the spell lights nothing (no Light effect, or not cast on the caster: DFU's StartLight is the player's only).
/// `level` is the caster's level (src/systems/effects.js rollDuration).
pub fn light_rounds(record: &Value, level: f64) -> Option<f64> {
    if record["rangeType"].as_u64() != Some(0) {
        return None;
    }
    // SPELLS.STD keeps its bytes signed (dfo-assets SpellEffect), so the subtype 255 reads -1 there; a made spell says 255
    let byte = |v: &Value| v.as_i64().map(|n| n & 0xff);
    let e = record["effects"]
        .as_array()?
        .iter()
        .find(|e| byte(&e["type"]) == Some(15) && byte(&e["subType"]) == Some(255))?;
    let n = |k: &str| e[k].as_f64().unwrap_or(0.0);
    let mult = (level / n("durationPerLevel").max(1.0)).floor().max(1.0);
    Some(n("durationBase") + n("durationMod") * mult)
}

/// One magic round, one classic minute, in real milliseconds on the shared clock.
pub const ROUND_MS: f64 = 1.0 / dfo_travel::clock::ONLINE_MINUTES_PER_MS;

/// The world's mode as the game server's hosts read it.
pub fn mode_of(place: Option<&Place>) -> Mode {
    match place {
        Some(Place::Dungeon { .. }) => Mode::Dungeon,
        Some(Place::Interior { .. }) => Mode::Interior,
        Some(Place::Exterior { .. }) => Mode::Exterior,
        _ => Mode::Other,
    }
}

/// The book places of the releases the fight host asked for this frame (`magic cast <index>`).
pub fn releases(asked: &[Intent]) -> Vec<usize> {
    asked
        .iter()
        .filter_map(|i| match i {
            Intent::Ui(UiAsk { screen, verb, args }) if screen == "magic" && verb == "cast" => {
                args.first()?.parse().ok()
            }
            _ => None,
        })
        .collect()
}

impl MagicHosts {
    /// One frame at `now_ms`, `dt` s: each release asked flies from the camera's eye along its aim and goes up to the
    /// game server, the flights step against `scene`'s walls and the `ground`, what the server refused is said, and the
    /// wearers are gathered.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        now_ms: f64,
        dt: f64,
        asked: &[Intent],
        view: &WorldView,
        player: Option<&Player>,
        scene: &SceneData,
        ground: &dyn Fn(f64, f64) -> Option<f64>,
        cam: &Camera,
        gs: &mut GsHostsHere,
    ) -> &MagicOut {
        let mut out = MagicOut::default();
        let (eye, dir) = (cam.eye.map(f64::from), cam.forward().map(f64::from));
        self.flights.bake(&view.place, scene);
        let mode = mode_of(view.place.as_ref());
        for i in releases(asked) {
            if let Some(s) = player.and_then(|p| p.spells.get(i)) {
                let kind = flight::fx_kind(self.feed.book.get(i), s.element);
                let bodies: Vec<[f64; 3]> = view.mobiles.iter().map(|m| m.feet.map(f64::from)).collect();
                let before = self.flights.missiles.len();
                self.flights.release(s.target, s.element, kind, eye, dir, &bodies, ground);
                // pkg-dungeon: the missile carries its record and the caster's level (corpseMarker.js struck)
                if self.flights.missiles.len() > before {
                    if let Some(m) = self.flights.missiles.last_mut() {
                        m.spell = self.feed.book.get(i).cloned();
                        m.level = player.map_or(1.0, |p| f64::from(p.level.max(1)));
                    }
                }
            }
            self.cast.send(i, eye, dir, mode, self.feed.frame, &self.feed.book, gs);
            // the page lights its own candle at the release (hostMagic.js), as the JS applies the cast to itself
            let level = player.map_or(1.0, |p| f64::from(p.level.max(1)));
            if let Some(rounds) = self.feed.book.get(i).and_then(|r| light_rounds(r, level)) {
                let wobble = self.candle.take().unwrap_or_default().wobble;
                self.candle = Some(LitCandle { until_ms: now_ms + rounds * ROUND_MS, wobble });
            }
        }
        self.flights.step(dt, ground);
        self.wear(&gs.told.events);
        let told = cast::told_lines(&gs.told.events, self.silenced());
        // a refused cast lands nothing, its candle included
        if !told.is_empty() {
            self.candle = None;
        }
        if self.candle.as_ref().is_some_and(|c| now_ms >= c.until_ms) {
            self.candle = None;
        }
        if let Some(c) = self.candle.as_mut() {
            let r = &mut self.rolls;
            c.wobble.tick(dt, &mut || {
                *r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                f64::from(*r >> 8) / f64::from(1u32 << 24)
            });
        }
        out.mid.extend(told);
        self.aura.step(now_ms / 1000.0, &self.feed.aura, eye, &mut out.intents);
        self.out = out;
        &self.out
    }

    /// The burning candle's light ahead of the camera's feet, turned with the camera's facing; no sprite, as first
    /// person shows none (CANDLE-POV).
    pub fn candle_light(&self, cam: &Camera) -> Option<dfo_render::PointLight> {
        let c = self.candle.as_ref()?;
        let eye = cam.eye.map(f64::from);
        let feet = [eye[0], eye[1] - dfo_motor::motor::EYE_HEIGHT, eye[2]];
        let height = dfo_motor::motor::CAPSULE_HEIGHT;
        Some(dfo_hosts::marks::candle(feet, height, cam.forward().map(f64::from), &c.wobble, false).1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosts::combat::ask;
    use dfo_intent::Spell;

    #[test]
    fn a_release_asked_flies_from_the_eye_and_offline_sends_nothing() {
        let mut h = MagicHosts::default();
        let mut gs = GsHostsHere::new(None, false);
        let spell = Spell { name: "Fireball".into(), target: 2, element: 0, ..Spell::default() };
        let player = Player { spells: vec![Spell::default(), spell], ..Player::default() };
        let asked = [ask("magic", "cast", vec!["1".into()]), ask("magic", "abort", vec![])];
        let cam = Camera::new(1.0);
        let out = h.step(
            0.0,
            0.016,
            &asked,
            &WorldView::default(),
            Some(&player),
            &SceneData::default(),
            &|_, _| None,
            &cam,
            &mut gs,
        );
        assert!(out.mid.is_empty() && out.intents.is_empty());
        assert_eq!(h.flights.missiles.len(), 1);
        assert_eq!(h.flights.missiles[0].element, 0);
    }

    #[test]
    fn light_on_the_caster_burns_its_rounds_and_a_refusal_puts_it_out() {
        use serde_json::json;
        let light = json!({"rangeType": 0, "effects": [{"type": 15, "subType": 255, "durationBase": 3,
            "durationMod": 2, "durationPerLevel": 4}]});
        assert_eq!(light_rounds(&light, 1.0), Some(5.0), "level 1: the per-level multiplier clamps at 1");
        assert_eq!(light_rounds(&light, 9.0), Some(7.0), "level 9: floor(9 / 4) = 2 steps");
        assert_eq!(light_rounds(&json!({"rangeType": 2, "effects": light["effects"]}), 1.0), None, "not on the caster");
        let std = json!({"rangeType": 0, "effects": [{"type": 15, "subType": -1, "durationBase": 1, "durationMod": 1,
            "durationPerLevel": 1}]});
        assert_eq!(light_rounds(&std, 1.0), Some(2.0), "SPELLS.STD's signed byte");
        assert_eq!(light_rounds(&json!({"rangeType": 0, "effects": [{"type": 8, "subType": 255}]}), 1.0), None);
        let mut h = MagicHosts::default();
        h.feed.book = vec![light];
        let mut gs = GsHostsHere::new(None, false);
        let cam = Camera::new(1.0);
        let asked = [ask("magic", "cast", vec!["0".into()])];
        let step = |h: &mut MagicHosts, gs: &mut GsHostsHere, now: f64, asked: &[Intent]| {
            h.step(now, 0.016, asked, &WorldView::default(), None, &SceneData::default(), &|_, _| None, &cam, gs);
        };
        step(&mut h, &mut gs, 1000.0, &asked);
        let l = h.candle_light(&cam).expect("a candle once Light is released");
        assert_eq!((l.range, l.color), (15.0, [1.0; 3]));
        step(&mut h, &mut gs, 1000.0 + 5.0 * ROUND_MS - 1.0, &[]);
        assert!(h.candle.is_some(), "still within its five rounds");
        step(&mut h, &mut gs, 1000.0 + 5.0 * ROUND_MS, &[]);
        assert!(h.candle.is_none(), "out after its rounds");
        step(&mut h, &mut gs, 0.0, &asked);
        gs.told.events.push(dfo_net::gs_hosts::HostEvent::Magic(dfo_net::gs_hosts::magic::MagicEvent::Refused));
        step(&mut h, &mut gs, 16.0, &[]);
        assert!(h.candle.is_none(), "a refused cast lights nothing");
    }

    #[test]
    fn a_served_silence_says_itself_on_a_refusal_until_a_welcome_clears_it() {
        use serde_json::json;
        let mut h = MagicHosts::default();
        assert!(!h.silenced());
        let rounds = |l: Value| HostEvent::Magic(MagicEvent::Rounds(json!({ "l": l })));
        h.wear(&[rounds(json!([[2, 4]]))]);
        assert!(h.silenced(), "code 2 is the silence");
        assert_eq!(cast::told_lines(&[HostEvent::Magic(MagicEvent::Refused)], h.silenced()), ["You are silenced."]);
        h.wear(&[rounds(json!([[1, 3]]))]);
        assert!(!h.silenced(), "a list without it takes it off");
        h.wear(&[rounds(json!([[2, 4]])), HostEvent::Magic(MagicEvent::ClearLingering)]);
        assert!(!h.silenced(), "a welcome clears every marker");
    }

    #[test]
    fn releases_read_only_the_magic_cast_ask() {
        let asked = [ask("magic", "cast", vec!["4".into()]), ask("gs", "frame", vec!["1".into()]), Intent::Attack];
        assert_eq!(releases(&asked), [4]);
    }

    #[test]
    fn the_mode_follows_the_place() {
        assert_eq!(mode_of(None), Mode::Other);
        let p = Place::Exterior { px: 1, py: 1, region: String::new(), location: String::new() };
        assert_eq!(mode_of(Some(&p)), Mode::Exterior);
    }
}
