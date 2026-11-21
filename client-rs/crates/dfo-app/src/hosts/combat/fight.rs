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
use dfo_audio::cues::{Clip, Cue};
use dfo_combat::damage::dice100;
use dfo_hosts::ketch::deck::{ketch_frame_look, DeckPose, DeckState, FrameLook, KetchDeck};
use dfo_intent::{Intent, Player};
use dfo_magic::casting::{
    cast_release_s, readied_hands_frame, ready_spell, valid_cast_rate, Ready, ReadyAsk, SpellCastAnim,
};
use dfo_sysa::enemy_spells::SPELL_CAST_SOUND;
use dfo_sysa::mysticism::{PRESS_BUTTON_TO_FIRE_SPELL, SILENCED_TEXT};

use super::{ask, Out};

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

    /// One frame: the frame's intents read in order (a ready, an abort, a recast, the attack click), the hands stepped
    /// by `dt`, the voices, then the ketch's deck.
    pub fn step(
        &mut self,
        now: f64,
        dt: f64,
        feed: &FightFeed,
        player: Option<&Player>,
        intents: &[Intent],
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
                Intent::AbortSpell => self.readied = None,
                Intent::Attack => {
                    if let Some(r) = self.readied {
                        let rate = valid_cast_rate(feed.cast_rate.unwrap_or(1.0));
                        self.hands.play_one_shot(r.element as f64, false, rate);
                    } else {
                        self.grunt(feed, player, out);
                    }
                }
                _ => {}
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
        self.ketch_frame(now, feed);
    }

    /// hostMagic.js `readySpell`: SetReadySpell's gates in DFU's order and its HUD line. A caster-only spell is cast at
    /// once (its click is the ready).
    fn ready(&mut self, index: u32, feed: &FightFeed, player: Option<&Player>, out: &mut Out) {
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
            return;
        };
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
        h.step(0.0, 0.016, &feed, Some(&p), &[Intent::ReadySpell { spell: 0 }], &mut out);
        assert_eq!(out.mid, vec![PRESS_BUTTON_TO_FIRE_SPELL.to_string()]);
        assert!(h.hands_frame.is_some(), "the readied hands are up");
        let mut out = Out::default();
        h.step(16.0, 0.016, &feed, Some(&p), &[Intent::Attack], &mut out);
        assert!(h.hands.is_playing());
        let mut asked = false;
        for k in 0..40 {
            let mut out = Out::default();
            h.step(32.0 + k as f64 * 16.0, 0.016, &feed, Some(&p), &[], &mut out);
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
        h.step(0.0, 0.016, &quiet, Some(&p), &[Intent::ReadySpell { spell: 0 }], &mut out);
        assert_eq!(out.mid, vec![SILENCED_TEXT.to_string()]);
        let mut out = Out::default();
        h.step(0.0, 0.016, &FightFeed::default(), Some(&p), &[Intent::ReadySpell { spell: 1 }], &mut out);
        assert!(h.hands.is_playing(), "a caster-only spell's hands start at the ready");
    }

    #[test]
    fn the_ketch_deck_is_posed_only_aboard() {
        let mut h = FightHosts::default();
        h.step(0.0, 0.016, &FightFeed::default(), None, &[], &mut Out::default());
        assert!(h.deck.is_none());
        let aboard = FightFeed { ketch: Some(None), ..FightFeed::default() };
        h.step(1000.0, 0.016, &aboard, None, &[], &mut Out::default());
        assert!(h.deck.is_some() && h.deck_look.is_some());
    }
}
