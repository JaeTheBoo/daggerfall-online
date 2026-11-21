//! The fight's hosts on the place's frame:
//!
//! - the player-cast engine (src/scenes/hostMagic.js): the readied spell and its gate (SetReadySpell), the one pair of
//!   casting hands (dfo-magic `casting::SpellCastAnim`) started by the attack click while a spell is readied, the cast's
//!   sound at its release, and the readied hands' frame for the draw;
//! - the combat laws' host side (src/scenes/hostCombat.js): the player's attack grunt at a swing and the pain cry at a
//!   hit taken, from dfo-actors' voice tables (the JS file holds laws only; its loot, damage and equipment rolls are
//!   CLIENT-DECIDES and stay the server's);
//! - the Sky-Ketch's deck (src/scenes/ketch/ketchDeckHost.js): the deck posed each frame from the voyage the page holds,
//!   and the frame's look by the hour (dfo-hosts `ketch::deck`).
//!
//! The release of a spell is CLIENT-DECIDES in the JS (the missile, its flight and what it lands): here the release
//! asks the server to cast the readied spell, and nothing lands on the page.

use dfo_actors::combat::voices::{is_heavy_damage, player_voice, ATTACK_VOICE_CHANCE, PAIN_VOICE_CHANCE};
use dfo_actors::enemy::sounds::{is_class_enemy_id, sounds_of, KNIGHT_CITY_WATCH};
use dfo_audio::clips::sound::HIT2;
use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_combat::damage::dice100;
use dfo_events::ketch::deck as kt;
use dfo_hosts::ketch::deck::{ketch_frame_look, DeckPose, DeckState, FrameLook, KetchDeck};
use dfo_hosts::marks::blood_centre;
use dfo_intent::{Intent, Player};
use dfo_magic::casting::{
    cast_release_s, readied_hands_frame, ready_spell, valid_cast_rate, Ready, ReadyAsk, SpellCastAnim,
};
use dfo_render::kill_fx::{KillFx, KillLook};
use dfo_scene::ketch::model::{build_ketch_ship, Deck};
use dfo_sysa::enemy_spells::SPELL_CAST_SOUND;
use dfo_sysa::mysticism::{PRESS_BUTTON_TO_FIRE_SPELL, SILENCED_TEXT};
use serde_json::{json, Value};

use super::{ask, Out};

/// src/scenes/hostCombat.js: a held blow's parry clips (`PARRY_1` and its nine), their volume, and the reach of a
/// wind-up's feedback.
const PARRY_1: u32 = 428;
const PARRY_SOUND_COUNT: f64 = 9.0;
const PARRY_VOLUME: f64 = 1.1;
const WINDUP_HEARD_M: f64 = 16.0;
/// src/systems/storefrontSounds.js: how far a kill's own sound carries.
const KILL_SOUND_M: f64 = 30.0;

/// A body fallen to a wearer's blow with its kill look (playKill's arguments): look, feet, height, width.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KillAt {
    pub look: String,
    pub at: [f64; 3],
    pub h: f64,
    pub w: f64,
}

/// A telegraphed blow's word heard for a foe (`windupFeedback`): `stagger` or `hold`, and the foe's kind, feet, height,
/// whether it keeps quiet (a watchman's own word) and whether its kind parries with sound (ENEMY_BASICS `parrySounds`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Windup {
    pub word: String,
    pub mobile_type: i64,
    pub feet: [f64; 3],
    pub height: f64,
    pub quiet: bool,
    pub parry_sounds: bool,
}

/// src/render/killFx.js's looks by their store names.
fn kill_look(name: &str) -> Option<KillLook> {
    Some(match name {
        "ashen" => KillLook::Ashen,
        "voidrend" => KillLook::Voidrend,
        "pyre" => KillLook::Pyre,
        "tonal" => KillLook::Tonal,
        _ => return None,
    })
}

/// The deck law's numbers (src/net/ketch/ketchDeck.js) as the made level reads them, from dfo-events' port.
pub fn ketch_deck() -> Option<Deck> {
    fn v<T: serde::Serialize>(x: &T) -> serde_json::Value {
        serde_json::to_value(x).unwrap_or_default()
    }
    let (bow, qw, main_top, console, cabin_door, vault, engine) = (
        kt::KT_BOW,
        kt::KT_QUARTER_WALL,
        kt::KT_MAIN_TOP,
        kt::KT_CONSOLE,
        kt::KT_CABIN_DOOR,
        kt::KT_VAULT,
        kt::KT_ENGINE,
    );
    let (sx, sy, sz, sr) = kt::KT_COURSE_START;
    let land = *kt::KT_LINE_LAND;
    let mut law = json!({
        "KT_ANCHOR": v(&kt::KT_ANCHOR), "KT_WAIST": v(&kt::KT_WAIST), "KT_GALLERY": v(&kt::KT_GALLERY),
        "KT_LANDING": v(&kt::KT_LANDING), "KT_HOLD": v(&kt::KT_HOLD), "KT_HATCH": v(&kt::KT_HATCH),
        "KT_HOLD_HATCH": v(&kt::KT_HOLD_HATCH), "KT_QUARTER_WALL": { "z": qw.0, "h": qw.1 },
        "KT_ANCHOR_LIFT": v(&kt::KT_ANCHOR_LIFT), "KT_LIFT": v(&kt::KT_LIFT),
        "KT_MAIN_TOP": { "x": main_top.0, "z": main_top.1, "r": main_top.2, "y": main_top.3 },
        "KT_YARD": v(&kt::KT_YARD), "KT_LINE": v(&kt::KT_LINE), "KT_LINE_LAND": { "x": land.x, "z": land.z },
        "KT_RAIL_R": kt::KT_RAIL_R, "KT_RAIL_GAPS": v(&*kt::KT_RAIL_GAPS), "KT_GUN_ZS": kt::KT_GUN_ZS,
        "KT_GUN_DEPTH": kt::KT_GUN_DEPTH, "KT_COURSE": v(&*kt::KT_COURSE),
        "KT_COURSE_SPEC": { "x": kt::KT_COURSE_X, "start": { "x": sx, "y": sy, "z": sz, "r": sr } },
    });
    let b = json!({
        "KT_GANGWAY": v(&*kt::KT_GANGWAY), "KT_BRIDGE": v(&kt::KT_BRIDGE), "KT_HELM": v(&kt::KT_HELM),
        "KT_CONSOLE": { "x0": console.0, "x1": console.1, "z0": console.2, "z1": console.3, "h": console.4 },
        "KT_RESONATORS": *kt::KT_RESONATORS, "KT_BRIDGE_CRADLES": kt::KT_BRIDGE_CRADLES,
        "KT_SECTIONS": dfo_worldrules::ketch::KT_SECTIONS, "KT_CABIN": v(&kt::KT_CABIN),
        "KT_CABIN_DOOR": { "x0": cabin_door.0, "x1": cabin_door.1, "z": cabin_door.2 },
        "KT_VAULT": { "x": vault.0, "z": vault.1 }, "KT_STERN_LIFT": v(&kt::KT_STERN_LIFT),
        "KT_WAIST_COVER": {
            "capstans": kt::KT_WAIST_CAPSTANS.map(|(x, z, r, h)| json!({ "x": x, "z": z, "r": r, "h": h })),
            "covers": kt::KT_WAIST_COVERS.map(|(x, z, w, d, h)| json!({ "x": x, "z": z, "w": w, "d": d, "h": h })),
        },
    });
    let c = json!({
        "KT_WARDEN_POSTS": kt::KT_WARDEN_POSTS,
        "KT_ENGINE": { "x": engine.0, "z": engine.1, "r": engine.2, "h": engine.3 },
        "KT_SOCKETS": *kt::KT_SOCKETS, "KT_CRADLES": kt::KT_CRADLES, "KT_VENTS": kt::KT_VENTS,
        "KT_HAMMER": { "rows": kt::KT_HAMMER_ROWS, "lanes": kt::KT_HAMMER_LANES },
        "KT_STEAM": { "z": kt::KT_STEAM_Z, "w": kt::KT_STEAM_W },
        "KT_ARCS": { "z": kt::KT_ARCS_Z, "w": kt::KT_ARCS_W, "post": kt::KT_ARCS_POST },
        "KT_DECK_H": kt::KT_DECK_H, "KT_MAIN_MAST": v(&kt::KT_MAIN_MAST),
        "KT_BOW": { "tip": bow.0, "beam": bow.1, "at": bow.2 },
    });
    for part in [b, c] {
        if let (Some(l), Value::Object(p)) = (law.as_object_mut(), part) {
            l.extend(p);
        }
    }
    serde_json::from_value(law).ok()
}

/// SetReadySpell's line when the magicka is short (Internal_Strings `youDontHaveTheSpellPoints`).
pub const NO_SPELL_POINTS: &str = "You don't have the spell points.";
/// The arcs' frames the ketch's model holds (src/world/ketch/ketchModel.js buildKetchParts `arc`).
const KETCH_ARC_FRAMES: usize = 4;

/// src/systems/races.js: a race's index by its name (1 Breton .. 8 Argonian).
fn race_index(name: &str) -> i32 {
    const RACES: [&str; 8] = ["Breton", "Redguard", "Nord", "Dark Elf", "High Elf", "Wood Elf", "Khajiit", "Argonian"];
    RACES.iter().position(|r| r.eq_ignore_ascii_case(name)).map_or(1, |i| i as i32 + 1)
}

/// What the fight's hosts read each frame.
#[derive(Clone, Debug, Default)]
pub struct FightFeed {
    /// The cast's gates: magic barred here, silenced, the cast's rate (castSpeed).
    pub barred: bool,
    pub silenced: bool,
    pub cast_rate: Option<f64>,
    /// The combat voices are on (the CombatVoices setting), and a beast form keeps them silent.
    pub voices: bool,
    pub transformed: bool,
    /// Health the player lost since the last frame (the vitals' drop).
    pub hurt: f64,
    /// The most health (the pain's heavy test).
    pub max_health: f64,
    /// The Sky-Ketch's voyage, while the deck stands (None: not aboard).
    pub ketch: Option<Option<DeckState>>,
    /// The shared clock's seconds and the relay's ms, for the deck's hazards.
    pub shared_s: f64,
    pub relay_ms: f64,
    /// A window is up (the host's `held`): a cast pressed waits for it to close.
    pub held: bool,
    /// Bodies fallen to a kill look since the last frame, and the wind-up words heard for foes.
    pub kills: Vec<KillAt>,
    pub windups: Vec<Windup>,
    /// The player asks for less motion (the kill bursts throw fewer flashes).
    pub reduced: bool,
}

/// The readied spell: its book index, element, range type and stored cost.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Readied {
    pub index: u32,
    pub element: u8,
    pub range_type: u8,
    pub cost: f64,
}

pub struct FightHosts {
    pub hands: SpellCastAnim,
    pub readied: Option<Readied>,
    /// The last spell readied (RecastSpell readies it again).
    last: Option<u32>,
    /// The readied hands' record and the cast's frame this frame (-1 none), for the draw.
    pub hands_frame: Option<i32>,
    pub cast_frame: i32,
    seed: u32,
    ketch: Option<KetchDeck>,
    pub deck: Option<DeckPose>,
    pub deck_look: Option<FrameLook>,
    /// The Sky-Ketch's level collision (buildKetchShip's `hit`), built once aboard.
    pub ship_hit: Option<Vec<f64>>,
    /// The attack press kept for the readied spell (`pendingClickCast`): it fires once no window holds it.
    pending: bool,
    /// The kill effects (hostMagic.js `killFx`), stepped here and drawn by the frame's pass.
    pub kill_fx: KillFx,
    /// The camera's shake asked this frame (a foe's stagger), and where a clang shows (`showMissEffect`).
    pub shake: Option<f64>,
    pub clangs: Vec<[f64; 3]>,
}

impl Default for FightHosts {
    fn default() -> Self {
        FightHosts {
            hands: SpellCastAnim::default(),
            readied: None,
            last: None,
            hands_frame: None,
            cast_frame: -1,
            seed: 0x2545_f491,
            ketch: None,
            deck: None,
            deck_look: None,
            ship_hit: None,
            pending: false,
            kill_fx: KillFx::new(0x9e37_79b9, false),
            shake: None,
            clangs: Vec::new(),
        }
    }
}

impl FightHosts {
    fn roll(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f64 / (u32::MAX as f64 + 1.0)
    }

    /// hostMagic.js `spellArmed` and `interceptAttack`: while a spell is readied the attack press is the cast's, so the
    /// swing never reaches the source.
    // shortcut: a spell in the free hand beside a drawn weapon (spellHandUp) leaves the press to the weapon in the JS;
    // the Player view carries no hands, so every press with a spell readied is the cast's.
    pub fn holds_swing(&self) -> bool {
        self.readied.is_some() || self.pending
    }

    /// The tick's intents the source sees: the attack press taken out while the cast holds it.
    pub fn swing_of(&self, intents: &[Intent]) -> Vec<Intent> {
        let held = self.holds_swing();
        intents.iter().filter(|i| !(held && matches!(i, Intent::Attack))).cloned().collect()
    }

    /// One frame: the frame's intents read in order (a ready, an abort, a recast, the attack press), the kept press
    /// fired once no window holds it and the hands are free, the hands stepped by `dt`, the voices, the foes' wind-up
    /// feedback, the kill bursts, then the ketch's deck. `eye` is the camera's.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        now: f64,
        dt: f64,
        feed: &FightFeed,
        player: Option<&Player>,
        intents: &[Intent],
        eye: [f64; 3],
        out: &mut Out,
    ) {
        for i in intents {
            match i {
                Intent::ReadySpell { spell } => self.ready(*spell, feed, player, out),
                Intent::RecastSpell => {
                    if let Some(s) = self.last {
                        self.ready(s, feed, player, out);
                    }
                }
                Intent::AbortSpell => {
                    self.readied = None;
                    self.pending = false;
                }
                Intent::Attack => {
                    if self.readied.is_some() {
                        self.pending = true;
                    } else {
                        self.grunt(feed, player, out);
                    }
                }
                _ => {}
            }
        }
        // firePending: the hands take turns and a window holds the press until it closes
        if self.pending && !feed.held && !self.hands.is_playing() {
            self.pending = false;
            if let Some(r) = self.readied {
                let rate = valid_cast_rate(feed.cast_rate.unwrap_or(1.0));
                self.hands.play_one_shot(r.element as f64, false, rate);
            }
        }
        let tick = self.hands.tick(dt, &mut || true);
        if tick.fired {
            if let Some(r) = self.readied.take() {
                // CLIENT-DECIDES (hostMagic.js releaseFrame and its missile): the server casts the readied spell.
                out.intents.push(ask("magic", "cast", vec![r.index.to_string()]));
                let clip = SPELL_CAST_SOUND.get(r.element as usize).copied().unwrap_or(SPELL_CAST_SOUND[4]);
                out.cues.push(Cue::OneShot { clip: Clip::Index(clip), volume: 1.0, pitch: 1.0 });
            }
        }
        self.cast_frame = self.hands.frame_index();
        let spell = self.readied.map(|r| (r.range_type as f64, r.element as f64));
        self.hands_frame = readied_hands_frame(spell, self.hands.is_playing());
        if feed.hurt > 0.0 {
            self.pain(feed, player, out);
        }
        self.shake = None;
        self.clangs.clear();
        for w in &feed.windups {
            self.windup(w, out);
        }
        self.kills_frame(dt, feed, eye, out);
        self.ketch_frame(now, feed);
    }

    /// hostMagic.js `playKill` and `stepKills`: a burst where each body fell, its own sound, the live bursts flown.
    // shortcut: the ghost (the fallen flat copied and burnt away) needs the body's billboard, which the feed does not
    // carry; the burst stands alone, as the JS's does when no ghost is given.
    fn kills_frame(&mut self, dt: f64, feed: &FightFeed, eye: [f64; 3], out: &mut Out) {
        self.kill_fx.reduced = feed.reduced;
        let e = eye.map(|v| v as f32);
        for k in &feed.kills {
            let Some(look) = kill_look(&k.look) else { continue };
            let (h, w) = (if k.h > 0.0 { k.h } else { 1.8 }, if k.w > 0.0 { k.w } else { 0.8 });
            if self.kill_fx.start(look, k.at.map(|v| v as f32), h as f32, w as f32, Some(e)) {
                let opts = Opts3d { max_distance: Some(KILL_SOUND_M), ..Opts3d::default() };
                let clip = Clip::Key(format!("storefront:kill-{}", k.look));
                out.cues.push(Cue::Play3d { clip, pos: k.at, volume: 1.0, opts });
            }
        }
        self.kill_fx.step(dt as f32);
    }

    /// hostCombat.js `windupFeedback`: a stagger's clang, hit and bark (a person's only when it is the living watch's)
    /// and the camera's kick; a held blow's parry ring for a kind that parries with sound.
    fn windup(&mut self, w: &Windup, out: &mut Out) {
        let at = blood_centre(w.feet, if w.height > 0.0 { w.height } else { 1.8 });
        let heard = |pitch: Option<f64>| Opts3d { max_distance: Some(WINDUP_HEARD_M), pitch, ..Opts3d::default() };
        match w.word.as_str() {
            "stagger" => {
                self.clangs.push(at);
                out.cues.push(Cue::Play3d { clip: Clip::Index(HIT2 as u32), pos: at, volume: 1.0, opts: heard(None) });
                let person = is_class_enemy_id(w.mobile_type);
                let voiced = !person || (w.mobile_type == KNIGHT_CITY_WATCH && !w.quiet);
                if let Some(bark) = sounds_of(w.mobile_type).and_then(|s| s.1).filter(|_| voiced) {
                    let clip = Clip::Index(bark as u32);
                    out.cues.push(Cue::Play3d { clip, pos: at, volume: 1.0, opts: heard(Some(0.7)) });
                }
                self.shake = Some(0.6);
            }
            "hold" if w.parry_sounds => {
                let clip = Clip::Index(PARRY_1 + (self.roll() * PARRY_SOUND_COUNT).floor() as u32);
                out.cues.push(Cue::Play3d { clip, pos: at, volume: PARRY_VOLUME, opts: heard(None) });
            }
            _ => {}
        }
    }

    /// hostMagic.js `readySpell`: SetReadySpell's gates in DFU's order and its HUD line. A caster-only spell is cast at
    /// once (its click is the ready).
    fn ready(&mut self, index: u32, feed: &FightFeed, player: Option<&Player>, out: &mut Out) {
        // a press kept for the last spell is never this one's
        self.pending = false;
        let Some(sp) = player.and_then(|p| p.spells.get(index as usize)) else { return };
        let a = ReadyAsk {
            barred: feed.barred,
            free: false,
            silenced: feed.silenced,
            cast_in_progress: self.hands.is_playing(),
            // the server checks the magicka again; the book's cost is what the page shows it at
            magicka: f64::INFINITY,
            cost: sp.cost as f64,
            range_type: sp.target as f64,
        };
        match ready_spell(a) {
            Ready::Barred | Ready::Busy => {}
            Ready::Silenced => {
                self.readied = None;
                out.mid.push(SILENCED_TEXT.into());
            }
            Ready::NoSpellPoints { .. } => {
                self.readied = None;
                out.mid.push(NO_SPELL_POINTS.into());
            }
            Ready::Readied { cost, caster_only } => {
                self.last = Some(index);
                self.readied = Some(Readied { index, element: sp.element, range_type: sp.target, cost });
                if caster_only {
                    let rate = valid_cast_rate(feed.cast_rate.unwrap_or(1.0));
                    self.hands.play_one_shot(sp.element as f64, false, rate);
                } else {
                    out.mid.push(PRESS_BUTTON_TO_FIRE_SPELL.into());
                }
            }
        }
    }

    /// The seconds from the click to the spell leaving the hands at the feed's rate (the HUD's cast bar).
    pub fn release_in(&self, feed: &FightFeed) -> f64 {
        cast_release_s(valid_cast_rate(feed.cast_rate.unwrap_or(1.0)))
    }

    /// hostCombat.js `playerAttackGrunt`: one swing in five, never with the voices off or in a beast's form.
    // shortcut: a bow's silence and a vampire's own clip read the held weapon and the infection, which the Player
    // view does not carry; every swing is a weapon's and every voice the race's.
    fn grunt(&mut self, feed: &FightFeed, player: Option<&Player>, out: &mut Out) {
        let Some(p) = player.filter(|_| feed.voices && !feed.transformed) else { return };
        let roll = self.roll();
        if !dice100(ATTACK_VOICE_CHANCE, roll) {
            return;
        }
        let mut r = || self.roll();
        let v = player_voice(race_index(&p.race), !p.female, true, false, &mut r);
        if v.clip >= 0 {
            out.cues.push(Cue::OneShot { clip: Clip::Index(v.clip as u32), volume: 1.0, pitch: 1.0 + v.pitch_lift });
        }
    }

    /// hostCombat.js `playerPainVoice`: two hits in five cry out, heavy at a quarter of the most health.
    fn pain(&mut self, feed: &FightFeed, player: Option<&Player>, out: &mut Out) {
        let Some(p) = player.filter(|_| feed.voices && !feed.transformed) else { return };
        let roll = self.roll();
        if !dice100(PAIN_VOICE_CHANCE, roll) {
            return;
        }
        let heavy = is_heavy_damage(feed.hurt, feed.max_health);
        let mut r = || self.roll();
        let v = player_voice(race_index(&p.race), !p.female, false, heavy, &mut r);
        if v.clip >= 0 {
            out.cues.push(Cue::OneShot { clip: Clip::Index(v.clip as u32), volume: 1.0, pitch: 1.0 + v.pitch_lift });
        }
    }

    /// src/scenes/ketch/ketchDeckHost.js: the deck stands while I am aboard; each frame it is posed and the light read.
    fn ketch_frame(&mut self, now: f64, feed: &FightFeed) {
        let Some(v) = &feed.ketch else {
            self.ketch = None;
            self.deck = None;
            self.deck_look = None;
            self.ship_hit = None;
            return;
        };
        if self.ship_hit.is_none() {
            // src/world/ketch/ketchModel.js buildKetchShip: the level's collision, the same ship every call
            self.ship_hit = Some(ketch_deck().map(|d| build_ketch_ship(&d).hit).unwrap_or_default());
        }
        let deck = self.ketch.get_or_insert_with(|| KetchDeck::new(KETCH_ARC_FRAMES));
        self.deck = Some(deck.pose(v.as_ref(), feed.shared_s, feed.relay_ms, &[]));
        let minute = (now / 60_000.0) % 1440.0;
        self.deck_look = Some(ketch_frame_look(None, minute, false, None));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Spell;

    fn mage() -> Player {
        let fire = Spell { name: "Fireball".into(), cost: 9, target: 2, element: 0, ..Spell::default() };
        let heal = Spell { name: "Heal".into(), cost: 5, target: 0, element: 4, ..Spell::default() };
        Player { race: "Breton".into(), spells: vec![fire, heal], ..Player::default() }
    }

    #[test]
    fn a_readied_spell_is_cast_by_the_click_and_asked_at_its_release() {
        let mut h = FightHosts::default();
        let p = mage();
        let feed = FightFeed::default();
        let mut out = Out::default();
        h.step(0.0, 0.016, &feed, Some(&p), &[Intent::ReadySpell { spell: 0 }], [0.0; 3], &mut out);
        assert_eq!(out.mid, vec![PRESS_BUTTON_TO_FIRE_SPELL.to_string()]);
        assert!(h.hands_frame.is_some(), "the readied hands are up");
        let mut out = Out::default();
        h.step(16.0, 0.016, &feed, Some(&p), &[Intent::Attack], [0.0; 3], &mut out);
        assert!(h.hands.is_playing());
        let mut asked = false;
        for k in 0..40 {
            let mut out = Out::default();
            h.step(32.0 + k as f64 * 16.0, 0.016, &feed, Some(&p), &[], [0.0; 3], &mut out);
            asked |= out.intents.iter().any(|i| matches!(i, Intent::Ui(a) if a.verb == "cast" && a.args == ["0"]));
        }
        assert!(asked, "the release asked the server to cast");
        assert!(h.readied.is_none());
    }

    #[test]
    fn silence_clears_the_ready_and_a_caster_only_spell_casts_at_once() {
        let mut h = FightHosts::default();
        let p = mage();
        let mut out = Out::default();
        let quiet = FightFeed { silenced: true, ..FightFeed::default() };
        h.step(0.0, 0.016, &quiet, Some(&p), &[Intent::ReadySpell { spell: 0 }], [0.0; 3], &mut out);
        assert_eq!(out.mid, vec![SILENCED_TEXT.to_string()]);
        let mut out = Out::default();
        h.step(0.0, 0.016, &FightFeed::default(), Some(&p), &[Intent::ReadySpell { spell: 1 }], [0.0; 3], &mut out);
        assert!(h.hands.is_playing(), "a caster-only spell's hands start at the ready");
    }

    #[test]
    fn the_ketch_deck_is_posed_only_aboard() {
        let mut h = FightHosts::default();
        h.step(0.0, 0.016, &FightFeed::default(), None, &[], [0.0; 3], &mut Out::default());
        assert!(h.deck.is_none());
        let aboard = FightFeed { ketch: Some(None), ..FightFeed::default() };
        h.step(1000.0, 0.016, &aboard, None, &[], [0.0; 3], &mut Out::default());
        assert!(h.deck.is_some() && h.deck_look.is_some());
        assert!(h.ship_hit.as_ref().is_some_and(|t| !t.is_empty()), "the level's collision is built aboard");
    }

    #[test]
    fn the_deck_law_reads_whole() {
        let d = ketch_deck().expect("every KT_ row reads");
        assert_eq!(d.sections, 8);
        assert_eq!(d.waist_cover.covers.len(), 3);
    }

    #[test]
    fn a_readied_spell_holds_the_swing_and_a_window_holds_the_press() {
        let mut h = FightHosts::default();
        let p = mage();
        h.step(
            0.0,
            0.016,
            &FightFeed::default(),
            Some(&p),
            &[Intent::ReadySpell { spell: 0 }],
            [0.0; 3],
            &mut Out::default(),
        );
        assert!(h.swing_of(&[Intent::Attack]).is_empty(), "the press is the cast's");
        let held = FightFeed { held: true, ..FightFeed::default() };
        h.step(16.0, 0.016, &held, Some(&p), &[Intent::Attack], [0.0; 3], &mut Out::default());
        assert!(!h.hands.is_playing(), "a window holds the press");
        h.step(32.0, 0.016, &FightFeed::default(), Some(&p), &[], [0.0; 3], &mut Out::default());
        assert!(h.hands.is_playing(), "it fires once the window closes");
        assert_eq!(FightHosts::default().swing_of(&[Intent::Attack]).len(), 1, "no spell: the swing goes on");
    }

    #[test]
    fn a_kill_bursts_with_its_sound_and_a_stagger_clangs() {
        let mut h = FightHosts::default();
        let feed = FightFeed {
            kills: vec![KillAt { look: "pyre".into(), at: [0.0, 0.0, 5.0], h: 1.8, w: 0.8 }],
            windups: vec![Windup {
                word: "stagger".into(),
                mobile_type: 3,
                feet: [0.0, 0.0, 4.0],
                ..Windup::default()
            }],
            ..FightFeed::default()
        };
        let mut out = Out::default();
        h.step(0.0, 0.016, &feed, None, &[], [0.0; 3], &mut out);
        assert!(h.kill_fx.live());
        let key = |c: &Cue| matches!(c, Cue::Play3d { clip: Clip::Key(k), .. } if k == "storefront:kill-pyre");
        assert!(out.cues.iter().any(key), "{:?}", out.cues);
        assert_eq!(h.shake, Some(0.6));
        assert_eq!(h.clangs.len(), 1);
        assert_eq!(out.cues.len(), 3, "the kill's sound, the hit and the bark");
    }
}
