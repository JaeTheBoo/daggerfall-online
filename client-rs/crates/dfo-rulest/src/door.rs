//! src/scenes/hostCombat.js, the poise door (`windupDoor`, `feudNoteWord`): one law for the three damage doors, asked
//! where each writes DFU's knockback. A blow on a foe winding up holds: its weight (its damage by its kind, half again
//! from behind the wind-up's locked facing, more for its weakness) goes on the foe's poise meter, and the brain answers
//! hold, break or stagger. An overreached foe is open: the first blow that lands staggers it.
//!
//! The meter and the stagger are dfo-rulesd's (`ai::tactics_brain::TacticsBrain::windup_struck`); the kind's weights
//! are dfo-actors' (`ai::tells`). The weakness (`feudWeakBlow`, a revenant's) is the host's hook.

use dfo_actors::ai::tells::{behind, blow_k, blow_weight, BlowKind, BlowWeapon};
use dfo_actors::enemy::sounds::is_class_enemy_id;
use dfo_rulesd::ai::enemy_motor::{Cx, EnemyAi};
use dfo_rulesd::ai::tactics_brain::TacticsBrain;

use crate::landing::{windup_feedback, windup_tag, Feedback, Tag, Word};

/// A peer's own judgement of its blow against its puppet (net/wire.js hitClassOf): its K, its back flag, its weakness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeerClass {
    pub k: f64,
    pub back: bool,
    pub weak: bool,
}

/// Whose blow it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum By {
    /// The player's own blow (`weapon` the player's, `claws` a beast's form). `from_player` false: a blow nobody
    /// struck (a foe's own spell, a SetHealth(0)) takes no tag and no ledger.
    Player { weapon: Option<BlowWeapon>, claws: bool, from_player: bool },
    /// A peer's (`wc` as the peer judged it; none: K_PEER, never from behind).
    Peer { wc: Option<PeerClass> },
    /// A foe's (`striker`): its own weapon, its own body for a monster.
    Foe { weapon: Option<BlowWeapon>, mobile_type: i64 },
}

/// The door's `opts`: the blow's kind, whether it is a spell's later round, whose, and where it came from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorBlow {
    pub kind: BlowKind,
    pub round: bool,
    pub by: By,
    pub from: Option<[f64; 3]>,
}

/// The struck foe as the door reads it: its kind and voice (for the feedback) and a Watchful revenant (no back
/// multiplier).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoorFoe {
    pub mobile_type: i64,
    pub quiet_voice: bool,
    pub watchful: bool,
}

/// `v`, a blow's weight on the meter, and whether it came from behind. `origin`/`yaw` are the wind-up's locked
/// facing; `weak` answers `feudWeakBlow` (asked only for a blow that is no peer's and no later round).
pub fn windup_weight(
    damage: f64,
    blow: &DoorBlow,
    origin: Option<[f64; 3]>,
    yaw: f64,
    watchful: bool,
    weak: impl FnOnce() -> bool,
) -> (f64, bool) {
    let (k, back, weak) = match blow.by {
        By::Peer { wc } => (
            wc.map_or_else(|| blow_k(blow.kind, None, false, blow.round, true), |w| w.k),
            wc.is_some_and(|w| w.back),
            wc.is_some_and(|w| w.weak),
        ),
        By::Foe { weapon, mobile_type } => {
            let k = blow_k(blow.kind, weapon, !is_class_enemy_id(mobile_type), blow.round, false);
            (k, behind(origin, yaw, blow.from), !blow.round && weak())
        }
        By::Player { weapon, claws, .. } => {
            let k = blow_k(blow.kind, weapon, claws, blow.round, false);
            (k, behind(origin, yaw, blow.from), !blow.round && weak())
        }
    };
    (blow_weight(damage, k, back && !watchful, weak), back)
}

/// What the door said: the brain's word (`None`: not winding up, DFU's knockback stands), the word my blow raises
/// ([`Tag`]), my blow's ledger notes (`noteFeud(entity, 'staggers' | 'backHits')`), and what it sounds and looks like.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Door {
    pub word: Option<Word>,
    pub tag: Option<Tag>,
    pub feud_stagger: bool,
    pub feud_back: bool,
    pub feedback: Feedback,
}

fn mine(blow: &DoorBlow) -> bool {
    matches!(blow.by, By::Player { from_player: true, .. })
}

/// `windupDoor(f, damage, opts, fx)`. `weight` is DFU's weight in classic units (read only when the foe is winding
/// up); `rolls` the pool's dice (the parry ring). `brain`/`cx` are the foe's tactics brain and its motor's host.
#[allow(clippy::too_many_arguments)]
pub fn windup_door(
    brain: &mut TacticsBrain,
    ai: &mut EnemyAi,
    cx: &mut Cx,
    foe: DoorFoe,
    damage: f64,
    blow: &DoorBlow,
    weight: impl FnOnce() -> f64,
    weak: impl FnOnce() -> bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Door {
    let body = Some((ai.feet, ai.height));
    if brain.overreach_open(ai) {
        let word = brain.windup_struck(ai, cx, weight(), 0.0).and_then(Word::parse);
        return after(word, foe, body, blow, true, false, rolls);
    }
    if !brain.windup_holds(ai) {
        return Door::default();
    }
    let (origin, yaw) = ai
        .tac
        .as_ref()
        .and_then(|s| s.blow.as_ref())
        .map_or((None, f64::NAN), |b| (Some(b.b.origin), b.b.yaw));
    let (v, back) = windup_weight(damage, blow, origin, yaw, foe.watchful, weak);
    let word = brain.windup_struck(ai, cx, weight(), v).and_then(Word::parse);
    after(word, foe, body, blow, false, back, rolls)
}

fn after(
    word: Option<Word>,
    foe: DoorFoe,
    body: Option<([f64; 3], f64)>,
    blow: &DoorBlow,
    open: bool,
    back: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Door {
    let feedback = windup_feedback(word, foe.mobile_type, foe.quiet_voice, body, rolls);
    let mut d = Door { word, feedback, ..Door::default() };
    if mine(blow) {
        d.tag = windup_tag(word, open);
        d.feud_stagger = word == Some(Word::Stagger);
        d.feud_back = back;
    }
    d
}
