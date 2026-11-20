//! The three pools' maxima as the sheet and the bars show them (chargen.js `defineLiveMaxHealth` /
//! `defineLiveMaxMagicka`), and the online layer that rides on top of them (src/systems/renownLayer.js).

use crate::character::{Character, LayerExtra, Stat};
use crate::derived::{career_spell_point_multiplier, spell_points_for};
use crate::js;
use crate::jsval::JsNum;
use crate::level::even_hp_of;
use crate::stats::{live_stat, max_fatigue};

/// `RENOWN_HP_PER_LEVEL`.
pub const RENOWN_HP_PER_LEVEL: f64 = 3.0;
/// `RENOWN_MP_PER_LEVEL`.
pub const RENOWN_MP_PER_LEVEL: f64 = 2.0;
/// `RENOWN_MAX`.
pub const RENOWN_MAX: f64 = 50.0;

/// `Number.isFinite(v) && v > 0 ? Math.trunc(v) : 0`: only a real number counts.
fn whole_positive(v: &JsNum) -> f64 {
    match v.number() {
        Some(v) if v.is_finite() && v > 0.0 => v.trunc(),
        _ => 0.0,
    }
}

/// `renownHpOf(entity)`.
pub fn renown_hp_of(e: &Character) -> f64 {
    whole_positive(&e.renown_hp)
}

/// `spireHpOf(entity)`.
pub fn spire_hp_of(e: &Character) -> f64 {
    whole_positive(&e.spire_hp)
}

/// `renownMpOf(entity)`.
pub fn renown_mp_of(e: &Character) -> f64 {
    whole_positive(&e.renown_mp)
}

/// `foldMpOf(entity)`: the channels' magicka.
pub fn fold_mp_of(e: &Character) -> f64 {
    e.mods.as_ref().map_or(0.0, |m| whole_positive(&m.magicka))
}

/// The stored maximum health (`rawMaxHealth`) as arithmetic reads it: 0 when the save holds none (the getter's
/// own start), a null 0 too.
pub fn raw_max_health(e: &Character) -> f64 {
    match &e.max_health {
        JsNum::Undefined => 0.0,
        v => v.num(),
    }
}

/// `Number.isFinite(entity.rawMaxHealth) ? entity.rawMaxHealth : entity.maxHealth` on a live character: the stored
/// maximum where it is a finite number (0 when the save held none), else the live maximum.
pub fn stored_max_health(e: &Character) -> f64 {
    match &e.max_health {
        JsNum::Undefined => 0.0,
        v => v
            .number()
            .filter(|v| v.is_finite())
            .unwrap_or_else(|| max_health(e)),
    }
}

/// `limiter >= 1 && limiter < stored ? limiter : stored`.
fn limited(limiter: &JsNum, stored: f64) -> f64 {
    let l = limiter.num();
    if l >= 1.0 && l < stored {
        l
    } else {
        stored
    }
}

/// The live maximum health (DaggerfallEntity.MaxHealth): the stored value under the lycanthrope's limiter, plus
/// Renown's health and the Spire's Stoneskin.
pub fn max_health(e: &Character) -> f64 {
    let stored = raw_max_health(e);
    limited(&e.max_health_limiter, stored) + renown_hp_of(e) + spire_hp_of(e)
}

/// The live maximum magicka (DaggerfallEntity.MaxMagicka): live Intelligence x the class's multiplier (the
/// stored value without a class), plus the modifier, Renown's and the channels' magicka; never below 0.
pub fn max_magicka(e: &Character) -> f64 {
    let raw = match e.career.as_ref().filter(|c| !c.falsy) {
        Some(c) => spell_points_for(
            live_stat(e, Stat::Intelligence),
            career_spell_point_multiplier(c),
        ),
        None => match &e.max_magicka {
            JsNum::Undefined => 0.0,
            v => v.num(),
        },
    };
    let effective = raw + e.max_magicka_modifier.or(0.0) + renown_mp_of(e) + fold_mp_of(e);
    if effective < 0.0 {
        0.0
    } else {
        effective
    }
}

/// `fillVitalSigns(entity)`: all three pools to their maxima.
pub fn fill_vital_signs(e: &mut Character) {
    e.health = JsNum::Num(max_health(e));
    e.fatigue = JsNum::Num(max_fatigue(e));
    e.magicka = JsNum::Num(max_magicka(e));
}

/// `keepFraction(v, from, to)`: `v` moved from a maximum of `from` to one of `to`, keeping its fraction.
pub fn keep_fraction(v: f64, from: f64, to: f64) -> f64 {
    if !(v > 0.0) || !(from > 0.0) || !(to >= 0.0) || from == to {
        return v;
    }
    js::min(to, js::max(1.0, js::round((v * to) / from)))
}

/// `renownBonus(level)`: the health and magicka a Renown level adds online.
pub fn renown_bonus(level: f64) -> (f64, f64) {
    let l = js::max(
        1.0,
        js::min(
            RENOWN_MAX,
            js::round(if level.is_nan() { 0.0 } else { level }),
        ),
    );
    (
        RENOWN_HP_PER_LEVEL * (l - 1.0),
        RENOWN_MP_PER_LEVEL * (l - 1.0),
    )
}

/// `setRenownLayer(entity, level)`: put the layer for `level` on (`None` or 1 takes Renown's part off), keeping
/// current health and magicka at the same fraction. Answers the bonus put on, `(hp, mp)`.
pub fn set_renown_layer(e: &mut Character, level: Option<f64>) -> (f64, f64) {
    let safe = level.filter(|&l| js::is_safe_integer(l));
    let r = match safe {
        Some(l) if l > 1.0 => renown_bonus(l),
        _ => (0.0, 0.0),
    };
    let online = safe.is_some_and(|l| l >= 1.0);
    e.layer.level = if online { safe } else { None };
    let x = if online { e.layer.extra } else { None };
    let even = if online {
        let end = e
            .stats
            .as_ref()
            .and_then(|s| s.get(Stat::Endurance))
            .unwrap_or(f64::NAN);
        even_hp_of(
            e,
            Some(stored_max_health(e)),
            end + x.map_or(0.0, |x| x.end),
        )
    } else {
        0.0
    };
    let b = if x.is_some() || (even != 0.0 && !even.is_nan()) {
        (
            r.0 + x.map_or(0.0, |x| x.hp) + even,
            r.1 + x.map_or(0.0, |x| x.mp),
        )
    } else {
        r
    };
    e.even_hp = JsNum::Num(even);
    if renown_hp_of(e) == b.0 && renown_mp_of(e) == b.1 {
        return b;
    }
    let hp_from = max_health(e);
    let mp_from = max_magicka(e);
    e.renown_hp = JsNum::Num(b.0);
    e.renown_mp = JsNum::Num(b.1);
    if let Some(h) = e.health.number().filter(|h| h.is_finite()) {
        e.health = JsNum::Num(keep_fraction(h, hp_from, max_health(e)));
    }
    if let Some(m) = e.magicka.number().filter(|m| m.is_finite()) {
        e.magicka = JsNum::Num(keep_fraction(m, mp_from, max_magicka(e)));
    }
    b
}

/// `setOnlineLayerExtra(entity, extra)`: the Firmament's `{ hp, mp, end }`, laid on at once where the layer is
/// on. Answers the layer's bonus as it now stands.
pub fn set_online_layer_extra(e: &mut Character, extra: Option<LayerExtra>) -> (f64, f64) {
    let num = |v: Option<f64>| v.filter(|v| !v.is_nan()).unwrap_or(0.0).trunc();
    let hp = js::max(0.0, num(extra.map(|x| x.hp)));
    let mp = js::max(0.0, num(extra.map(|x| x.mp)));
    let end = num(extra.map(|x| x.end));
    e.layer.extra = if hp != 0.0 || mp != 0.0 || end != 0.0 {
        Some(LayerExtra { hp, mp, end })
    } else {
        None
    };
    match e.layer.level {
        None => (renown_hp_of(e), renown_mp_of(e)),
        level => set_renown_layer(e, level),
    }
}

/// `refreshOnlineLayer(entity, { keepHealth })`: put the layer on again at its Renown level (nothing with the
/// layer off). `keep_health` leaves current health as it stands, bounded by the new maximum.
pub fn refresh_online_layer(e: &mut Character, keep_health: bool) {
    let Some(level) = e.layer.level else { return };
    let health = e.health.number();
    set_renown_layer(e, Some(level));
    if keep_health {
        if let Some(h) = health.filter(|h| h.is_finite()) {
            e.health = JsNum::Num(js::min(h, max_health(e)));
        }
    }
}

/// `maxHealthWith(entity, { raw, level, endurance })`: the maximum health `entity` would hold with a stored
/// maximum of `raw` at `level` and `endurance`, the layer's floor read again for them.
pub fn max_health_with(e: &Character, raw: f64, level: f64, endurance: f64) -> f64 {
    let on = e.layer.level.is_some();
    let even = if on {
        let view = Character {
            career: e.career.clone(),
            level: JsNum::Num(level),
            ..Character::default()
        };
        even_hp_of(
            &view,
            Some(raw),
            endurance + e.layer.extra.map_or(0.0, |x| x.end),
        )
    } else {
        0.0
    };
    let own = limited(&e.max_health_limiter, raw);
    let held_even = if on { e.even_hp.or(0.0) } else { 0.0 };
    own + renown_hp_of(e) - held_even + even + spire_hp_of(e)
}
