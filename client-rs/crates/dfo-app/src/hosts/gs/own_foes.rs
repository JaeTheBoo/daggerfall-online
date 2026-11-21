//! The page's own foes: the pool whose brains this page runs (src/scenes/hostCombat.js's foe loop over a pool the page
//! stands, each foe an `EnemyAI` of src/characters/enemy/enemyMotor.js with src/ai/tactics.js's brain). A foe of this
//! pool is the page's to ask the game server to hold (gsLedHost.js `stand`, `f._gsOwn`); once held, its blows are the
//! server's to roll (gsMaulHost.js, gsLedHost.js `swing`).
//!
//! One frame of a foe, in the JS's order: its target machine (enemyTargets.js runTargetMachine, [`own_targets`]), its
//! motor and brain, its attack driver (enemyAttack.js, [`own_attack`]) and the blow it lands, its held blow's cues
//! (hostCombat.js tellCues, dfo-rulesm `tell_cues`) and its attract voice (hostCombat.js tickEnemySound). A landed
//! blow is resolved by hostCombat.js's laws (dfo-rulesw): a held foe's goes up to be rolled, one at me is judged by its
//! reach (`foeMeleeReaches`) for the page's damage door, and one at another foe lands by `applyDamageToNonPlayer` when
//! both sheets are known. A foe at no health falls ([`OwnFrame::fell`]) for its body to be minted.
//!
//! The motor and the brain are dfo-rulesd's (`ai::enemy_motor`, `ai::tactics_brain`), held to the JS by their
//! conformance runs; this pool only owns and steps them.
//!
//! CLIENT-DECIDES: the page-hosted foe's whole pursuit and its brain (enemyMotor.js:1622 `update`, tactics.js:497
//! `tacticsStep`), as dfo-rulesd marks them, and its blow on another foe (hostCombat.js:639 applyDamageToNonPlayer).

use dfo_actors::enemy::sounds::is_class_enemy_id;
use dfo_actors::enemy::sounds::EnemySoundSource;
use dfo_actors::enemy::targets::{Candidate, Chooser, FoeAi, TargetOpts, TeamEntity, Who};
use dfo_combat::damage::stock::{calculate_attack_damage, BlowOpts};
use dfo_combat::damage::{Fighter, Hooks, Weapon};
use dfo_combat::swing::MachineEvent;
use dfo_motor::collider::Collider;
use dfo_rulesd::ai::enemy_motor::{Cx, EnemyAi, EnemyOpts, MotorHost, Target, TargetBody, GIVE_UP_TICKS};
use dfo_rulesd::ai::tactics_brain::{Hold, Key, TacticsBrain};
use dfo_rulesm::tell_cues::{BlowHold, TellBlow, TellCue, TellFoe};
use dfo_rulesw::landing::{apply_damage_to_non_player, foe_melee_reaches, Landed, StrikeWeapon, Striker, Struck};
use dfo_rulesw::sounds::{tick_enemy_sound, Volumes};
use dfo_rulesw::stand_ask;
use dfo_rulesw::voices::{enemy_attack_voice, play_foe_voice, Gender, VoiceFoe};
use dfo_rulesw::Play3d;
use dfo_sheet::dfrandom::DfRandom;

use super::own_attack::FoeAttack;
use super::own_targets::{player_cand, run_target_machine, Cand};

/// A die of its own: xorshift32 from a seed.
pub(crate) fn xorshift(mut s: u32) -> impl FnMut() -> f64 {
    move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        f64::from(s) / (f64::from(u32::MAX) + 1.0)
    }
}

/// A foe's fighting sheet, for its blow on another foe (`calculateAttackDamage`'s attacker or target), and the weapon
/// it swings.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub fighter: Fighter,
    pub weapon: Option<Weapon>,
}

/// One foe this page runs.
pub struct OwnFoe {
    /// The pool's number for it (`pool.numberOf(f)`).
    pub n: u64,
    pub mobile_type: u16,
    pub ai: EnemyAi,
    /// The server's word on it: held (`_gsOwn` with `_gs`). The led host keeps the ask's own clock.
    pub held: Option<u64>,
    /// Its attack clock and weapon machine (`f.attack`).
    pub attack: FoeAttack,
    /// Its voice (`f.sounds`): the attract clock and its clips.
    pub sound: EnemySoundSource<Box<dyn FnMut() -> f64>>,
    /// Its held blow's cue memory (`f._tellCue`).
    pub tell: TellCue,
    /// What its voices read (`f.gender`, `entity.isClass`, the race its first voice rolls).
    pub voice: VoiceFoe,
    pub health: f64,
    pub dead: bool,
    /// Its entity as its marks stood it (own_scale::dress): `damageScale` for the server's roll of its blow at me.
    pub entity: serde_json::Value,
    /// Its loot, rolled as it stands (enemyLoot.js spawnEnemyLoot at the spawn), laid on its body when it falls.
    pub loot: Vec<dfo_items::Item>,
    /// Its sheet, once the spawn hands one: without it a blow on another foe misses.
    pub sheet: Option<Sheet>,
    /// The event its kill is told to (gsEventTag.js eventAsk: `ek`, and `er` 1 for the event's chief), for its ask.
    pub event: serde_json::Map<String, serde_json::Value>,
    /// The star it hunts before the party (`f.starSite`, a Delve Vigil's relic): a [`Ward`] of that site.
    pub star_site: Option<String>,
}

/// A body the pool's foes may hunt that is no foe (delveBodies.js makeRelic, starfallHost.js makeWard): a star ward
/// of `site`, hunted only by a foe marked for it. Its blows are counted, never rolled.
#[derive(Clone, Debug, PartialEq)]
pub struct Ward {
    /// Its target id, apart from every foe's.
    pub id: u64,
    pub site: String,
    pub feet: [f64; 3],
    pub height: f64,
}

/// The die and the live Speed one foe's motor reads (`EnemyAI` opts `rolls`, `liveSpeed`).
struct Host<'a> {
    roll: &'a mut dyn FnMut() -> f64,
    speed: f64,
}

impl MotorHost for Host<'_> {
    fn roll(&mut self) -> f64 {
        (self.roll)()
    }
    fn live_speed(&mut self) -> f64 {
        self.speed
    }
}

/// What the frame reads of the world beyond the pool.
#[derive(Clone, Copy, Debug)]
pub struct OwnFeed {
    /// The player's feet.
    pub player: [f64; 3],
    /// The Enhancements' CombatVoices switch.
    pub voices_on: bool,
    /// The player's acute hearing (acuteHearingMultiplier).
    pub hearing: f64,
    pub vol: Volumes,
}

impl Default for OwnFeed {
    fn default() -> Self {
        OwnFeed { player: [0.0; 3], voices_on: true, hearing: 1.0, vol: Volumes::default() }
    }
}

/// A blow one of my foes landed this frame.
#[derive(Clone, Debug, PartialEq)]
pub enum FoeBlow {
    /// A held foe's blow at me: the server is asked to roll it (gsLedHost.js `swing`), by the foe's number.
    Ask(u64),
    /// A blow at me the page judges: whether it reached (and a dodge, told to the dodge listeners).
    AtMe { n: u64, reaches: bool, dodged: bool },
    /// My held foe's blow at another held foe: the server's to roll (gsLedHost.js `maul`, gsMaulHost.js `ask`), by
    /// the two numbers the server holds them by.
    Maul { gs: u64, at: u64 },
    /// A blow on another of my foes, landed.
    AtFoe { n: u64, on: u64, landed: Landed },
}

/// One frame of the pool.
#[derive(Clone, Debug, Default)]
pub struct OwnFrame {
    pub plays: Vec<Play3d>,
    pub blows: Vec<FoeBlow>,
    /// Foes that fell this frame: their number, where they lie and the loot they stood with.
    pub fell: Vec<(u64, [f64; 3], Vec<dfo_items::Item>)>,
    /// A wind-up at me began (the target bar marks the foe), or a perfect dodge was made.
    pub threat: Vec<u64>,
    pub perfect: bool,
}

/// The page's own pool.
pub struct OwnFoes {
    pub foes: Vec<OwnFoe>,
    /// The wards its marked foes hunt (a Vigil's relic while its site runs).
    pub wards: Vec<Ward>,
    /// Each blow that reached a ward, by the ward's site (makeRelic's `hurtFromFoe`), until the ward's host reads it.
    pub ward_hit: Vec<String>,
    brain: TacticsBrain,
    #[allow(dead_code)]
    next: u64,
    seed: u32,
    dfr: DfRandom,
    /// The terms of the player who stands the foes, for the loot each rolls as it stands (None: none rolled).
    pub roller: Option<super::own_loot::Roller>,
}

impl Default for OwnFoes {
    fn default() -> Self {
        OwnFoes {
            foes: Vec::new(),
            wards: Vec::new(),
            ward_hit: Vec::new(),
            brain: TacticsBrain::new(true, Box::new(xorshift(0x6d2b_79f5))),
            next: 0,
            seed: 0x9e37_79b9,
            dfr: DfRandom::default(),
            roller: None,
        }
    }
}

impl OwnFoes {
    /// A foe stands in the pool (`pool.add`): its number, the next free one.
    // shortcut: no room stands its foes here yet (the served pool shows them); call this from the dungeon's spawn
    // when a room the server does not hold is played.
    #[allow(dead_code)]
    pub fn stand(&mut self, mobile_type: u16, feet: [f64; 3], yaw: f64, opts: EnemyOpts) -> u64 {
        self.next += 1;
        let mut ai = EnemyAi::new(feet, yaw, EnemyOpts { mobile_id: i64::from(mobile_type), ..opts });
        ai.id = self.next;
        let mut attack = FoeAttack::default();
        attack.ranged_attack = ai.has_bow_attack;
        let roll: Box<dyn FnMut() -> f64> =
            Box::new(xorshift(self.seed ^ (self.next as u32).wrapping_mul(0x85eb_ca6b)));
        let is_class = is_class_enemy_id(i64::from(mobile_type));
        let mut dice = xorshift(self.seed ^ (self.next as u32).wrapping_mul(0x27d4_eb2f) | 1);
        let loot = self.roller.map_or_else(Vec::new, |w| super::own_loot::roll(i64::from(mobile_type), w, &mut dice));
        self.foes.push(OwnFoe {
            n: self.next,
            mobile_type,
            ai,
            held: None,
            attack,
            sound: EnemySoundSource::new(i64::from(mobile_type), roll),
            tell: TellCue::default(),
            voice: VoiceFoe {
                is_class,
                mobile_type: i64::from(mobile_type),
                gender: Gender::Male,
                ..Default::default()
            },
            health: 1.0,
            dead: false,
            loot,
            entity: serde_json::json!({}),
            sheet: None,
            event: serde_json::Map::new(),
            star_site: None,
        });
        self.next
    }

    #[allow(dead_code)] // shortcut: the spawn hook calls it (own_scale.rs)
    /// The spawn's marks on foe `n` (super dungeon, growth, champion, elite): its entity dressed with them.
    pub fn dress(&mut self, n: u64, marks: &super::own_scale::Marks) {
        if let Some(f) = self.foes.iter_mut().find(|f| f.n == n) {
            f.entity = super::own_scale::dress(std::mem::take(&mut f.entity), marks);
        }
    }

    /// The blow scale of my foe the server holds as number `gs`, None for none of mine.
    pub fn scale_of_held(&self, gs: u64) -> Option<f64> {
        let f = self.foes.iter().find(|f| f.held == Some(gs))?;
        Some(super::own_scale::scale_of(&f.entity))
    }

    /// The foe as the led host reads it (`ledEligible`, the `stand` ask's fields): a plain foe of this page's, of a
    /// kind the server holds (gsLedHost.js `ledKind`: no companion, no marks, no champion).
    // shortcut: every own foe stands plain (no sheet marks, grant, terms or revenant), male and hostile; carry the
    // entity's sheet once the spawn hands one.
    pub fn led_foe(&self, n: u64) -> Option<dfo_net::gs_hosts::led::LedFoe> {
        let f = self.foes.iter().find(|f| f.n == n)?;
        // shortcut: an own foe carries no elite, champion, side, level or grant yet, so its ask names its kind alone;
        // give `js` those fields when the dungeon's spawn stands them here.
        let js = serde_json::json!({ "mobileType": f.mobile_type, "entity": {} });
        Some(dfo_net::gs_hosts::led::LedFoe {
            number: n as i64,
            mobile: f64::from(f.mobile_type),
            feet: f.ai.feet,
            yaw: Some(f.ai.yaw),
            dead: f.dead,
            kind: stand_ask::led_kind(&js),
            female: f.voice.gender == Gender::Female,
            peaceful: !f.ai.is_hostile,
            grant: stand_ask::led_grant(&js),
            marks: stand_ask::led_marks(&js),
            terms: stand_ask::led_terms(&js),
            event: f.event.clone(),
            health: f.health,
            body_unset: true,
            ..Default::default()
        })
    }

    /// The pool's foes as target candidates (the host's shared list): the player first, then each foe.
    fn cands(&self, player: [f64; 3]) -> Vec<Cand> {
        let mut c = vec![player_cand(Some(player))];
        for f in &self.foes {
            let ai = FoeAi {
                is_hostile: f.ai.is_hostile,
                feet: Some(f.ai.feet),
                height: Some(f.ai.height),
                would_be_spawned: f.ai.would_be_spawned,
                ..FoeAi::default()
            };
            c.push(Cand {
                target: Target {
                    id: f.ai.id,
                    foe: Some(TargetBody { feet: f.ai.feet, height: Some(f.ai.height), centre_offset: None }),
                    dead: f.dead,
                    ..Target::default()
                },
                chain: Candidate::new(Who::Foe { entity: None, ai }),
                targetless: f.ai.target.is_none(),
            });
        }
        for w in &self.wards {
            let body = TargetBody { feet: w.feet, height: Some(w.height), centre_offset: Some(w.height / 2.0) };
            let ai = FoeAi { feet: Some(w.feet), height: Some(w.height), would_be_spawned: true, ..FoeAi::default() };
            let entity = TeamEntity {
                team: Some("Civilian".into()),
                mobile_team: Some("Civilian".into()),
                ..Default::default()
            };
            let mut chain = Candidate::new(Who::Foe { entity: Some(entity), ai });
            (chain.civilian, chain.star_ward, chain.site) = (true, true, Some(w.site.clone()));
            c.push(Cand {
                target: Target { id: w.id, foe: Some(body), ..Target::default() },
                chain,
                targetless: false,
            });
        }
        c
    }

    /// One frame of every foe. A foe the server holds is stepped too: the JS page keeps running its brain, and only
    /// its blows' rolls are the server's.
    // shortcut: no senses context (stealth, concealment) and the default live Speed; the host's reads come in as the
    // pool learns them.
    pub fn step(&mut self, collider: &Collider, dt: f64, feed: &OwnFeed) -> OwnFrame {
        let mut out = OwnFrame::default();
        let mut roll = xorshift(self.seed);
        let player = feed.player;
        let o = TargetOpts::default();
        for i in 0..self.foes.len() {
            if self.foes[i].dead {
                continue;
            }
            // the target machine over the shared list, the chooser itself skipped by identity
            let mut cands = self.cands(player);
            cands[i + 1].chain.is_self = true;
            let me = Chooser { star_site: self.foes[i].star_site.clone(), ..Chooser::default() };
            let pass = run_target_machine(&mut self.foes[i].ai, &me, &cands, Some(player), dt, collider, &o);
            if let Some(id) = pass.recruit {
                let me_id = self.foes[i].ai.id;
                if let Some(other) = self.foes.iter_mut().find(|f| f.ai.id == id) {
                    other.ai.target = Some(Target { id: me_id, ..Target::default() });
                }
            }
            let f = &mut self.foes[i];
            let mut host = Host { roll: &mut roll, speed: f.attack.live_speed };
            let mut cx = Cx { collider, host: &mut host };
            f.ai.update(&mut cx, &mut self.brain, dt, player, None, false, false);
            let aim = pass.at.unwrap_or(player);
            let events = f.attack.update(dt, &mut f.ai, aim, false, self.brain.clock.now(), &mut self.dfr, &mut roll);
            if events.contains(&MachineEvent::Hit) && !f.attack.fired_ranged {
                let v = enemy_attack_voice(&mut f.voice, feed.voices_on, &mut roll);
                out.plays.extend(play_foe_voice(f.ai.feet, v, || feed.vol.monster));
                let blow = self.land(i, player, &mut roll);
                out.blows.extend(blow);
            }
            let f = &mut self.foes[i];
            let cue = f.tell.step(&tell_foe(f, &tell_blow(&f.ai)), feed.hearing, self.brain.clock.now());
            out.plays.extend(cue.played.iter().map(|c| Play3d {
                clip: c.clip,
                at: c.at,
                volume: c.volume,
                max_distance: c.max_distance,
                linear: true,
                pitch: Some(c.pitch),
            }));
            if cue.threat {
                out.threat.push(f.n);
            }
            out.perfect |= cue.perfect;
            let (_, play) =
                tick_enemy_sound(&mut f.sound, f.ai.feet, Some(player), dt, feed.hearing, false, feed.vol, None);
            out.plays.extend(play);
        }
        for f in self.foes.iter_mut().filter(|f| !f.dead && f.health <= 0.0) {
            f.dead = true;
            out.fell.push((f.n, f.ai.feet, std::mem::take(&mut f.loot)));
        }
        self.foes.retain(|f| !f.dead);
        self.brain.tick(dt);
        self.seed = (roll() * f64::from(u32::MAX)) as u32 | 1;
        out
    }

    /// The blow foe `i` landed at its strike frame: asked of the server for a held foe, judged by its reach at me,
    /// or landed on the foe it hunts.
    fn land(&mut self, i: usize, player: [f64; 3], roll: &mut dyn FnMut() -> f64) -> Option<FoeBlow> {
        let now = Some(self.brain.clock.now());
        let f = &self.foes[i];
        let on = f.ai.target.as_ref().filter(|t| !t.is_player).map(|t| t.id);
        // a ward is no body the server holds: its blow is counted here, whoever holds the foe
        if let Some(w) = on.and_then(|on| self.wards.iter().find(|w| w.id == on)) {
            let (feet, site) = (w.feet, w.site.clone());
            if foe_melee_reaches(&mut self.foes[i].ai, feet, now).0 {
                self.ward_hit.push(site);
            }
            return None;
        }
        let f = &self.foes[i];
        if f.held.is_some() {
            return Some(FoeBlow::Ask(f.n));
        }
        let Some(on) = on else {
            let (reaches, dodged) = foe_melee_reaches(&mut self.foes[i].ai, player, now);
            return Some(FoeBlow::AtMe { n: self.foes[i].n, reaches, dodged });
        };
        let j = self.foes.iter().position(|g| g.ai.id == on && !g.dead)?;
        if let (Some(gs), Some(at)) = (self.foes[i].held, self.foes[j].held) {
            return Some(FoeBlow::Maul { gs, at });
        }
        let target_feet = self.foes[j].ai.feet;
        let (reaches, _) = foe_melee_reaches(&mut self.foes[i].ai, target_feet, now);
        let damage = if reaches { self.roll_damage(i, j, roll) } else { 0.0 };
        let (a, t) = if i < j {
            let (l, r) = self.foes.split_at_mut(j);
            (&l[i], &mut r[0])
        } else {
            let (l, r) = self.foes.split_at_mut(i);
            (&r[0], &mut l[j])
        };
        let weapon = a.sheet.as_ref().and_then(|s| s.weapon.as_ref());
        let swing = dfo_audio::clips::swing_sound_for(weapon.map_or(dfo_audio::clips::Swinger::Fist, |w| {
            dfo_audio::clips::Swinger::Weapon { template: w.template_index as u32, custom: None }
        }));
        let strike = StrikeWeapon { held: weapon.is_some(), armed: weapon.is_some(), swing_clip: swing };
        let striker = Striker { is_class: a.voice.is_class, feet: Some(a.ai.feet) };
        let holds = self.brain.windup_holds(&t.ai);
        let dir = {
            let d = [t.ai.feet[0] - a.ai.feet[0], 0.0, t.ai.feet[2] - a.ai.feet[2]];
            let l = dfo_motor::jsmath::hypot2(d[0], d[2]);
            (l > 1e-6).then(|| [d[0] / l, 0.0, d[2] / l])
        };
        let mut struck = Struck {
            ai: Some(&mut t.ai),
            windup_holds: holds,
            staff_boss: false,
            is_class: t.voice.is_class,
            female: t.voice.gender == Gender::Female,
            basics_weight: None,
            items_kg: 0.0,
            blood_index: None,
            parry_sounds: dfo_rulesw::landing::parry_sounds(i64::from(t.mobile_type)),
            voice: t.voice,
        };
        let mut unity = xorshift(0x2545_f491 ^ t.n as u32);
        let landed =
            apply_damage_to_non_player(damage, striker, &mut struck, strike, dir, false, true, roll, &mut unity);
        t.voice = struck.voice;
        // DecreaseHealth on the pool's own record, then the struck foe turns on its striker
        t.health -= landed.damage;
        let by = Target {
            id: a.ai.id,
            foe: Some(TargetBody { feet: a.ai.feet, height: Some(a.ai.height), centre_offset: None }),
            ..Target::default()
        };
        t.ai.make_enemy_hostile_to_attacker(Some(by), landed.hostile_at, GIVE_UP_TICKS);
        Some(FoeBlow::AtFoe { n: a.n, on: t.n, landed })
    }

    /// `calculateAttackDamage(attacker, target)` for foe `i` on foe `j`: a miss without both sheets.
    fn roll_damage(&mut self, i: usize, j: usize, roll: &mut dyn FnMut() -> f64) -> f64 {
        let (Some(a), Some(t)) = (self.foes[i].sheet.as_ref(), self.foes[j].sheet.as_ref()) else { return 0.0 };
        let o = BlowOpts::default();
        let dfr = &mut self.dfr;
        let mut df = || f64::from(dfr.rand());
        calculate_attack_damage(&a.fighter, &t.fighter, a.weapon.as_ref(), &o, roll, &mut df, &Hooks::IDENTITY).damage
    }
}

/// The held blow as tellCues reads it: a wind-up's, or a charge's still to land.
fn tell_blow(ai: &EnemyAi) -> Option<TellBlow> {
    let s = ai.tac.as_ref()?;
    let b = match s.state.as_str() {
        "windup" => s.blow.as_ref(),
        "dash" => s.dash.as_ref().map(|d| &d.blow),
        _ => None,
    }?;
    Some(TellBlow {
        id: u64::from(b.n),
        land: b.b.land,
        feint: b.feint,
        wind_pitch: b.wind_pitch,
        kind: b.b.kind.clone(),
        cut: b.b.cut.is_some(),
    })
}

fn tell_foe<'a>(f: &OwnFoe, blow: &'a Option<TellBlow>) -> TellFoe<'a> {
    TellFoe {
        blow: blow.as_ref(),
        at_me: f.ai.tac.as_ref().is_some_and(|s| s.key == Some(Key::Local)),
        mobile_type: i64::from(f.mobile_type),
        quiet_voice: false,
        melee_seq: f64::from(f.attack.swing_seq),
        landed_at: f.ai.io.blow_landed_at,
        hold: match f.ai.io.blow_hold {
            Hold::None => BlowHold::No,
            Hold::Spent => BlowHold::Spent,
            _ => BlowHold::Other,
        },
        perfect_at: f.ai.io.perfect_at,
        feet: f.ai.feet,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Flat;
    impl dfo_motor::terrain::HeightSource for Flat {
        fn height_at(&self, _x: f64, _z: f64) -> f64 {
            0.0
        }
    }

    #[test]
    fn an_own_foe_steps_on_the_level() {
        let col = Collider::with_ground(Box::new(Flat));
        let mut pool = OwnFoes::default();
        let n = pool.stand(7, [6.0, 0.0, 0.0], 0.0, EnemyOpts::default());
        assert_eq!(n, 1);
        for _ in 0..120 {
            pool.step(&col, 1.0 / 60.0, &OwnFeed::default());
        }
        let f = &pool.foes[0].ai;
        assert!(f.feet[0] < 6.0, "a hostile foe closes on the player: {:?}", f.feet);
    }

    #[test]
    fn a_foe_at_me_swings_and_its_blow_is_judged_or_asked() {
        let col = Collider::with_ground(Box::new(Flat));
        let mut pool = OwnFoes::default();
        pool.stand(7, [0.0, 0.0, 1.2], std::f64::consts::PI, EnemyOpts::default());
        let mut blows = Vec::new();
        for _ in 0..900 {
            blows.extend(pool.step(&col, 1.0 / 60.0, &OwnFeed::default()).blows);
        }
        assert!(blows.iter().any(|b| matches!(b, FoeBlow::AtMe { n: 1, .. })), "it swung at me: {blows:?}");
        pool.foes[0].held = Some(4);
        let mut asked = Vec::new();
        for _ in 0..900 {
            asked.extend(pool.step(&col, 1.0 / 60.0, &OwnFeed::default()).blows);
        }
        assert!(
            asked.iter().all(|b| *b == FoeBlow::Ask(1)) && !asked.is_empty(),
            "a held foe's blow is asked: {asked:?}"
        );
    }

    #[test]
    fn a_foe_at_no_health_falls_once_where_it_stood() {
        let col = Collider::with_ground(Box::new(Flat));
        let mut pool = OwnFoes::default();
        pool.stand(7, [3.0, 0.0, 3.0], 0.0, EnemyOpts::default());
        pool.foes[0].health = 0.0;
        let fr = pool.step(&col, 1.0 / 60.0, &OwnFeed::default());
        assert_eq!(fr.fell.len(), 1);
        assert!(pool.foes.is_empty());
        assert!(pool.step(&col, 1.0 / 60.0, &OwnFeed::default()).fell.is_empty());
    }
}
