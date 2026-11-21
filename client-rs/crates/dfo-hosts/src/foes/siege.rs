//! The relay's own fighters in a siege on this screen (src/scenes/siegeNpcs.js): who each one looks like and what its
//! sprite shows at an instant. Where they stand, their blows and their falls are the siege's state (dfo-events::siege);
//! nothing here is sent.

use super::Act;
use dfo_events::siege::link::{siege_npc_shown, SiegeNpc};
use dfo_events::siege::referee::siege_npc;
use dfo_mobiles::unit::{state_anims, Anims, State, HURT_ANIMS, HURT_ANIM_SPEED, PRIMARY_ATTACK_ANIM_SPEED};
use dfo_mobiles::{basics, Basics};

/// The City Watch knight (src/characters/mobile/mobileTypes.js KNIGHT_CITY_WATCH).
pub const KNIGHT_CITY_WATCH: u16 = 146;

/// One kind's look: its mobiles by turn, its name, how much taller it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookRow {
    pub mobiles: &'static [u16],
    pub name: &'static str,
    pub scale: f64,
}

/// SIEGE_NPC_LOOKS: the guard, the rebels (three faces by their number) and the Captain, a fifth taller.
pub const GUARD_LOOK: LookRow = LookRow { mobiles: &[KNIGHT_CITY_WATCH], name: "Town Guard", scale: 1.0 };
pub const REBEL_LOOK: LookRow = LookRow { mobiles: &[136, 143, 138], name: "Rebel", scale: 1.0 };
pub const CAPTAIN_LOOK: LookRow = LookRow { mobiles: &[144], name: "Rebel Captain", scale: 1.2 };

/// A fighter's look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub mobile: u16,
    pub name: &'static str,
    pub scale: f64,
}

/// A fighter's capsule for my swing, shaft and spell.
pub const SIEGE_NPC_RADIUS: f64 = 0.45;
pub const SIEGE_NPC_HEIGHT: f64 = 1.8;
/// A flinch, a fall and a landed swing are shown this long (ms).
pub const SIEGE_NPC_FLINCH_MS: f64 = 350.0;
pub const SIEGE_NPC_FALL_MS: f64 = 900.0;
pub const SIEGE_NPC_STRIKE_MS: f64 = 600.0;

/// siegeNpcLook: the look of the fighter of `kind` with id `id` ("n" and its number; any other kind looks a rebel).
pub fn siege_npc_look(kind: &str, id: &str) -> Look {
    let l = match kind {
        "guard" => GUARD_LOOK,
        "captain" => CAPTAIN_LOOK,
        _ => REBEL_LOOK,
    };
    let i = js_number(id.get(1..).unwrap_or("")).filter(|n| *n > 0.0).unwrap_or(0.0);
    let pick = (i % l.mobiles.len() as f64) as usize;
    Look { mobile: l.mobiles[pick], name: l.name, scale: l.scale }
}

/// JS Number() of a string: trimmed, empty is 0, anything not a number is None (NaN).
fn js_number(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return Some(0.0);
    }
    t.parse::<f64>().ok().filter(|n| n.is_finite())
}

fn tab(state: State, mobile: u16) -> &'static Anims {
    let b = Basics {
        has_idle: Some(basics(mobile).and_then(|b| b.has_idle).unwrap_or(false)),
        has_spell_animation: Some(false),
        has_ranged_attack1: Some(true),
        has_ranged_attack2: Some(false),
        ..Basics::default()
    };
    state_anims(state, mobile, &b, false, false).expect("only transforms have no table")
}

/// siegeNpcAct: what fighter `n` is doing at `now` (the relay's clock): gone, fall, windup, strike, flinch, walk, idle.
// The JS's two comparisons keep a NaN `since` falling, where a range test would call it gone.
#[allow(clippy::manual_range_contains)]
pub fn siege_npc_act(n: &SiegeNpc, now: f64, look: Look) -> Act {
    if n.down {
        let since = now - n.at;
        if since >= SIEGE_NPC_FALL_MS || since < 0.0 {
            return Act::once("gone", &HURT_ANIMS, 0.0);
        }
        return Act::once("fall", &HURT_ANIMS, (since / SIEGE_NPC_FALL_MS * 4.0).floor());
    }
    if let Some(k) = siege_npc(&n.kind).filter(|_| n.atk > 0.0) {
        let start = n.atk - k.windup_ms;
        if now >= start && now < n.atk {
            let f = if now - start >= k.windup_ms / 2.0 { 1.0 } else { 0.0 };
            return Act::once("windup", tab(State::Attack, look.mobile), f);
        }
        if now >= n.atk && now - n.atk < SIEGE_NPC_STRIKE_MS {
            let f = 2.0 + ((now - n.atk) / 1000.0 * PRIMARY_ATTACK_ANIM_SPEED).floor();
            return Act::once("strike", tab(State::Attack, look.mobile), f);
        }
    }
    if now - n.hurt_at >= 0.0 && now - n.hurt_at < SIEGE_NPC_FLINCH_MS {
        let f = ((now - n.hurt_at) / 1000.0 * HURT_ANIM_SPEED).floor();
        return Act::once("flinch", tab(State::Hurt, look.mobile), f);
    }
    let [x, z] = siege_npc_shown(n, now);
    let (act, state) = if (n.tx - x).hypot(n.tz - z) > 1.0 { ("walk", State::Move) } else { ("idle", State::Idle) };
    let anims = tab(state, look.mobile);
    Act { act, anims, frame: (now / 1000.0 * anims[0].fps).floor(), looped: true, k: None }
}
