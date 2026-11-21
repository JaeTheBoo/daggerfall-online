//! What the page sends for a blow or a spell between foes when the game server holds the foe it meets
//! (src/scenes/gsFoeCasts.js), and the hand a melee `hit` frame names (src/net/gsWire.js `hitHand`). Never a number:
//! a held foe's spell this page leads goes up as the spell it cast (`fcast`), a companion's swing, shaft or spell at a
//! held foe as an `ally` frame, and the server rolls each from its own copy (game-server/src/heldCasts.js,
//! allyBlows.js). Nothing here decides an outcome: it only routes what the server referees.
//!
//! The JS `queue` (a microtask after the landing pass) is [`GsFoeCasts::flush`]: the host calls it once the pass that
//! met the foes is done. The JS `inRoom(ai.feet)` is the caller's [`Companion::at`], and `held(f)` its [`HeldFoe::held`].

use dfo_wire::gs::up::{Ally, FoeCast, Up};
use dfo_wire::gs::{GS_FOE_CAST_ON_MAX, GS_SPELL_INDEX_MAX, SHOT_MATERIAL_MAX, SHOT_TEMPLATE_MAX};
use serde::Serialize;
use serde_json::Value;

/// gsFoeCasts.js `COMPANION_ASKED_MS`: how long a companion's swing asked at a held foe answers the number its page's
/// roll then resolves, in milliseconds.
pub const COMPANION_ASKED_MS: f64 = 1000.0;
/// gsFoeCasts.js `SELF_CAST_TAKEN_MS`: how long after a held foe's spell on itself its page takes the server's health
/// for it, in milliseconds.
pub const SELF_CAST_TAKEN_MS: f64 = 1000.0;

/// The weapon a melee swing struck with, as `hitHand` reads it. A missing or non-number field is NaN.
#[derive(Clone, Debug, PartialEq)]
pub struct Blade {
    /// `templateIndex`.
    pub template_index: f64,
    /// `material`; `None` where null or missing (read as 0).
    pub material: Option<f64>,
    /// `uid`, where a string.
    pub uid: Option<String>,
}

/// The hand part of a melee `hit` frame: `[template, material]` and the piece's id, or `bh` 1 the bare hand.
/// All `None` where the blade is malformed (`{}`).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct HitHand {
    /// `w`: `[template, material]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<[u32; 2]>,
    /// `u`: the piece's id (16 lowercase hex digits).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u: Option<String>,
    /// `bh` 1: no blade, the bare hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bh: Option<u8>,
}

/// gsWire.js `count`: a safe integer of zero or more.
fn count(v: f64) -> bool {
    v >= 0.0 && v.fract() == 0.0 && v <= 9_007_199_254_740_991.0
}

/// gsWire.js `ITEM_ID`: `/^[0-9a-f]{16}$/`.
fn item_id(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// src/net/gsWire.js `hitHand(blade)`: what a melee `hit` frame says of the hand that struck.
pub fn hit_hand(blade: Option<&Blade>) -> HitHand {
    let Some(b) = blade else { return HitHand { bh: Some(1), ..HitHand::default() } };
    let material = b.material.unwrap_or(0.0);
    if !count(b.template_index)
        || b.template_index > SHOT_TEMPLATE_MAX
        || !count(material)
        || material > SHOT_MATERIAL_MAX
    {
        return HitHand::default();
    }
    HitHand { w: Some([b.template_index as u32, material as u32]), u: b.uid.clone().filter(|u| item_id(u)), bh: None }
}

/// A striker or caster as `ownCompanion` and the `ally` frame read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Companion {
    /// Its identity on this page: the JS keys its asked swings by the object itself.
    pub key: u64,
    /// `companion != null`.
    pub companion: bool,
    /// `puppet` is truthy.
    pub puppet: bool,
    /// `_ownFrom != null`: another page's companion shown here.
    pub own_from: bool,
    /// `dead` is truthy.
    pub dead: bool,
    /// `seq` and `_ownSeq`, where numbers.
    pub seq: Option<f64>,
    pub own_seq: Option<f64>,
    /// `mobileType`, where a number.
    pub mobile_type: Option<f64>,
    /// `inRoom(ai.feet)`: its feet in the room's frame, `None` where it has no feet or they are out of the room.
    pub at: Option<[f64; 3]>,
}

/// A foe as the casts read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldFoe {
    /// `_gs`: the server's number for it.
    pub gs: u64,
    /// `dead` is truthy.
    pub dead: bool,
    /// `held(f)`: the game server holds it.
    pub held: bool,
    /// `_gsOwn === true`: this page leads it.
    pub gs_own: bool,
}

/// A spell's caster: one of this page's companions, a foe, or anyone else (the player, a peer).
#[derive(Clone, Copy, Debug)]
pub enum Caster<'a> {
    Companion(&'a Companion),
    Foe(&'a HeldFoe),
    Other,
}

/// gsFoeCasts.js `ownCompanion(striker)`: a companion of this page's own, standing (a crew hand, a sworn revenant).
pub fn own_companion(c: Option<&Companion>) -> bool {
    c.is_some_and(|c| c.companion && !c.puppet && !c.own_from && !c.dead)
}

/// gsFoeCasts.js `companionNumber`: its number on this page's lane, from one up (`seq`, else `_ownSeq`).
pub fn companion_number(c: &Companion) -> Option<f64> {
    [c.seq, c.own_seq].into_iter().flatten().find(|n| n.fract() == 0.0 && *n >= 1.0)
}

/// gsFoeCasts.js `centimetres`: `Math.round(v * 100) / 100`.
pub fn centimetres(v: f64) -> f64 {
    dfo_js::round(v * 100.0) / 100.0
}

/// gsFoeCasts.js `stockIndex`: a stock spell's index as the wire names one (`index`, where a number), or `None` for a
/// custom spell or one of no stock place.
pub fn stock_index(index: Option<f64>, custom: bool) -> Option<u32> {
    index.filter(|i| i.fract() == 0.0 && *i >= 0.0 && *i < GS_SPELL_INDEX_MAX && !custom).map(|i| i as u32)
}

/// The `ally` frame of companion `c` at foe `f` (gsFoeCasts.js `ally`, the same frame gsToldHost.js `tell` builds):
/// with `sh` 1 a shaft, with `sp` a spell. `None` where it has no number, no species or no place in the room.
/// A number past u64 or a species past u32 is not built (the JS sends it and the server's readGsAlly drops it).
pub fn ally_frame(c: &Companion, f: &HeldFoe, sh: bool, sp: Option<u32>) -> Option<Ally> {
    let n = companion_number(c).filter(|n| *n <= u64::MAX as f64)?;
    let m = c.mobile_type.filter(|m| m.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(m))?;
    let at = c.at?;
    Some(Ally { i: f.gs, xs: Some(1), n: n as u64, m: m as u32, f: at.map(centimetres), sh: sh.then_some(1), sp })
}

/// A held foe's spell on itself (gsFoeCasts.js `self`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfCast {
    /// The page lands nothing of it: a spell that only heals.
    pub lands_nothing: bool,
    /// The foe's `_gsHealed` stamp: until then its page takes the server's health for it. `None`: nothing went up.
    pub healed_until: Option<f64>,
}

/// src/systems/effects.js `isHealHealth(e)`: type 10, sub-type 8 (a null effect is not).
fn is_heal_health(e: &Value) -> bool {
    e.get("type").and_then(Value::as_f64) == Some(10.0) && e.get("subType").and_then(Value::as_f64) == Some(8.0)
}

/// gsFoeCasts.js `createGsFoeCasts`: the areas gathering while one landing pass runs and each companion's last swing
/// asked of the server. `send` puts a frame on the game server's socket and answers whether it went.
#[derive(Clone, Debug, Default)]
pub struct GsFoeCasts {
    /// One held caster's area, gathered while it lands, by caster and spell, in the order they began.
    areas: Vec<((u64, u32), FoeCast)>,
    /// Each companion's last swing asked: by its key, the foe and when.
    asked: Vec<(u64, u64, f64)>,
}

/// `leads(f)`: a held foe this page leads, whose own casts it tells the server of.
pub fn leads(f: &HeldFoe) -> bool {
    !f.dead && f.held && f.gs_own
}

impl GsFoeCasts {
    /// A new, empty set.
    pub fn new() -> Self {
        Self::default()
    }

    fn area(&mut self, key: (u64, u32)) -> Option<&mut FoeCast> {
        self.areas.iter_mut().find(|(k, _)| *k == key).map(|(_, a)| a)
    }

    /// A foe's spell `sp` (its stock index, [`stock_index`]) met foe `target` (hostMagic.js applySpellToFoe). Answers
    /// whether the server lands it, and then the page lands nothing: my own held foe's area on a held foe, or my
    /// companion's spell on one.
    pub fn spell(
        &mut self,
        caster: Caster<'_>,
        target: &HeldFoe,
        sp: Option<u32>,
        send: impl FnMut(Up) -> bool,
    ) -> bool {
        let mut send = send;
        let Some(sp) = sp else { return false };
        if target.dead || !target.held {
            return false;
        }
        let f = match caster {
            Caster::Companion(c) if own_companion(Some(c)) => {
                if let Some(frame) = ally_frame(c, target, false, Some(sp)) {
                    send(Up::Ally(frame));
                }
                return true;
            }
            Caster::Foe(f) if leads(f) && f.gs != target.gs => f,
            _ => return false,
        };
        if let Some(area) = self.area((f.gs, sp)) {
            if area.on.len() < GS_FOE_CAST_ON_MAX && !area.on.contains(&target.gs) {
                area.on.push(target.gs);
            }
            return true;
        }
        self.areas.push(((f.gs, sp), FoeCast { i: f.gs, sp, on: vec![target.gs], rf: None, ab: None, me: None }));
        true
    }

    /// My own held foe `f` cast spell `sp` on itself, with `effects` (`spell.effects`, `[]` where none): the server
    /// lands it on its copy, whose next health this page takes.
    pub fn self_cast(
        &mut self,
        f: &HeldFoe,
        sp: Option<u32>,
        effects: &[Value],
        now: f64,
        mut send: impl FnMut(Up) -> bool,
    ) -> SelfCast {
        let none = SelfCast { lands_nothing: false, healed_until: None };
        let Some(sp) = sp else { return none };
        if !leads(f) || !send(Up::Fcast(FoeCast { i: f.gs, sp, on: vec![], rf: None, ab: None, me: Some(1) })) {
            return none;
        }
        SelfCast { lands_nothing: effects.iter().all(is_heal_health), healed_until: Some(now + SELF_CAST_TAKEN_MS) }
    }

    /// My own held foe's spell my Spell Absorption drank: it goes up with the held foes its area met in the same
    /// pass, as one cast (game-server/src/heldAbsorb.js).
    pub fn absorbed(&mut self, caster: &HeldFoe, sp: Option<u32>) -> bool {
        let Some(sp) = sp.filter(|_| leads(caster)) else { return false };
        if let Some(area) = self.area((caster.gs, sp)) {
            area.ab = Some(1);
        } else {
            self.areas
                .push(((caster.gs, sp), FoeCast { i: caster.gs, sp, on: vec![], rf: None, ab: Some(1), me: None }));
        }
        true
    }

    /// My own held foe's spell turned back off my Spell Reflection: the server lands it on its caster.
    pub fn turned(&mut self, caster: &HeldFoe, sp: Option<u32>, mut send: impl FnMut(Up) -> bool) -> bool {
        sp.is_some_and(|sp| {
            leads(caster) && send(Up::Fcast(FoeCast { i: caster.gs, sp, on: vec![], rf: Some(1), ab: None, me: None }))
        })
    }

    /// My companion `c`'s swing came due at held foe `f`, or (`shaft`) its shaft met it: the server is asked to roll
    /// it. Answers whether it was asked.
    pub fn companion(
        &mut self,
        c: &Companion,
        f: &HeldFoe,
        shaft: bool,
        now: f64,
        mut send: impl FnMut(Up) -> bool,
    ) -> bool {
        if !own_companion(Some(c)) || f.dead || !f.held {
            return false;
        }
        if !ally_frame(c, f, shaft, None).is_some_and(|frame| send(Up::Ally(frame))) {
            return false;
        }
        self.asked.retain(|(k, _, _)| *k != c.key);
        self.asked.push((c.key, f.gs, now));
        true
    }

    /// Whether my companion `c`'s blow on held foe `f` was asked of the server at its swing, so its number goes
    /// nowhere.
    pub fn asked(&self, c: Option<&Companion>, f: &HeldFoe, now: f64) -> bool {
        c.and_then(|c| self.asked.iter().find(|(k, _, _)| *k == c.key))
            .is_some_and(|&(_, foe, at)| foe == f.gs && now - at <= COMPANION_ASKED_MS)
    }

    /// The JS `queue`d sends, once the landing pass is done: each area gathered goes up as one `fcast`, in the order
    /// they began. Call it after every pass that may have met foes.
    pub fn flush(&mut self, mut send: impl FnMut(Up) -> bool) {
        for (_, cast) in self.areas.drain(..) {
            send(Up::Fcast(cast));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_hand_and_a_bad_blade() {
        assert_eq!(hit_hand(None).bh, Some(1));
        let b = Blade { template_index: 1001.0, material: None, uid: None };
        assert_eq!(hit_hand(Some(&b)), HitHand::default());
    }
}
