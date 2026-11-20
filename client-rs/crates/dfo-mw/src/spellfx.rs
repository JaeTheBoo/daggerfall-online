//! Which Morrowind visuals a Daggerfall spell is drawn with, ported from src/formats/morrowind/mwSpellFx.js. Each
//! Daggerfall effect is drawn as the Morrowind effect nearest it, and the magic effects' records (MGEF) name the
//! casting, bolt, hit and area meshes, the particle texture and the bolt's light. A look only: what a spell does is
//! Daggerfall's, unchanged. Not carried, as in the JS: VFX_Multiple (a bolt of several effects is the first one's).
use crate::jsmath::v8math;
use serde::Serialize;
use std::collections::HashMap;

/// Morrowind's magic effect indices, the ones the mapping names.
pub mod mw_effect {
    pub const WATER_BREATHING: i32 = 0;
    pub const WATER_WALKING: i32 = 2;
    pub const SHIELD: i32 = 3;
    pub const FEATHER: i32 = 8;
    pub const JUMP: i32 = 9;
    pub const LEVITATE: i32 = 10;
    pub const SLOW_FALL: i32 = 11;
    pub const LOCK: i32 = 12;
    pub const OPEN: i32 = 13;
    pub const FIRE_DAMAGE: i32 = 14;
    pub const SHOCK_DAMAGE: i32 = 15;
    pub const FROST_DAMAGE: i32 = 16;
    pub const DRAIN_ATTRIBUTE: i32 = 17;
    pub const DAMAGE_HEALTH: i32 = 23;
    pub const DAMAGE_MAGICKA: i32 = 24;
    pub const DAMAGE_FATIGUE: i32 = 25;
    pub const POISON: i32 = 27;
    pub const DISINTEGRATE_WEAPON: i32 = 37;
    pub const INVISIBILITY: i32 = 39;
    pub const CHAMELEON: i32 = 40;
    pub const LIGHT: i32 = 41;
    pub const CHARM: i32 = 44;
    pub const PARALYZE: i32 = 45;
    pub const SILENCE: i32 = 46;
    pub const SOUND: i32 = 48;
    pub const CALM_HUMANOID: i32 = 49;
    pub const CALM_CREATURE: i32 = 50;
    pub const DISPEL: i32 = 57;
    pub const SOULTRAP: i32 = 58;
    pub const MARK: i32 = 60;
    pub const RECALL: i32 = 61;
    pub const DETECT_ANIMAL: i32 = 64;
    pub const DETECT_ENCHANTMENT: i32 = 65;
    pub const DETECT_KEY: i32 = 66;
    pub const SPELL_ABSORPTION: i32 = 67;
    pub const REFLECT: i32 = 68;
    pub const CURE_COMMON_DISEASE: i32 = 69;
    pub const CURE_POISON: i32 = 72;
    pub const CURE_PARALYZATION: i32 = 73;
    pub const RESTORE_ATTRIBUTE: i32 = 74;
    pub const RESTORE_HEALTH: i32 = 75;
    pub const RESTORE_FATIGUE: i32 = 77;
    pub const FORTIFY_ATTRIBUTE: i32 = 79;
    pub const ABSORB_ATTRIBUTE: i32 = 85;
    pub const ABSORB_HEALTH: i32 = 86;
    pub const ABSORB_FATIGUE: i32 = 88;
    pub const RESIST_FIRE: i32 = 90;
    pub const RESIST_FROST: i32 = 91;
    pub const RESIST_SHOCK: i32 = 92;
    pub const RESIST_MAGICKA: i32 = 93;
    pub const RESIST_POISON: i32 = 97;
    pub const RESIST_PARALYSIS: i32 = 99;
    pub const TURN_UNDEAD: i32 = 101;
    pub const BOUND_DAGGER: i32 = 120;
}
use mw_effect as e;

/// The Daggerfall magic skills a school falls back on, baked from src/systems/skills.js SKILLS.
pub mod skill {
    pub const DESTRUCTION: i32 = 22;
    pub const RESTORATION: i32 = 23;
    pub const ILLUSION: i32 = 24;
    pub const ALTERATION: i32 = 25;
    pub const THAUMATURGY: i32 = 26;
    pub const MYSTICISM: i32 = 27;
}

/// A Daggerfall element's harm in Morrowind: fire, cold, poison, shock, magic.
pub const ELEMENT_DAMAGE: [i32; 5] = [e::FIRE_DAMAGE, e::FROST_DAMAGE, e::POISON, e::SHOCK_DAMAGE, e::DAMAGE_HEALTH];

/// The families whose look is the spell's element where the element is not magic.
const ELEMENTAL: [i32; 5] = [1, 4, 5, 7, 11];

/// Daggerfall's classic effect key (type, subtype; None takes every subtype) to the Morrowind effect it is drawn as.
const DF_TO_MW: &[(i32, Option<i32>, i32)] = &[
    (0, None, e::PARALYZE),
    (1, Some(0), e::DAMAGE_HEALTH),
    (1, Some(1), e::DAMAGE_FATIGUE),
    (1, Some(2), e::DAMAGE_MAGICKA),
    (2, None, e::BOUND_DAGGER),
    (3, Some(0), e::CURE_COMMON_DISEASE),
    (3, Some(1), e::CURE_POISON),
    (3, Some(2), e::CURE_PARALYZATION),
    (4, Some(0), e::DAMAGE_HEALTH),
    (4, Some(1), e::DAMAGE_FATIGUE),
    (4, Some(2), e::DAMAGE_MAGICKA),
    (5, None, e::DISINTEGRATE_WEAPON),
    (6, Some(0), e::DISPEL),
    (6, Some(1), e::TURN_UNDEAD),
    (6, Some(2), e::DISPEL),
    (7, None, e::DRAIN_ATTRIBUTE),
    (8, Some(0), e::RESIST_FIRE),
    (8, Some(1), e::RESIST_FROST),
    (8, Some(2), e::RESIST_POISON),
    (8, Some(3), e::RESIST_SHOCK),
    (8, Some(4), e::RESIST_MAGICKA),
    (9, None, e::FORTIFY_ATTRIBUTE),
    (10, Some(8), e::RESTORE_HEALTH),
    (10, Some(9), e::RESTORE_FATIGUE),
    (10, None, e::RESTORE_ATTRIBUTE),
    (11, Some(8), e::ABSORB_HEALTH),
    (11, Some(9), e::ABSORB_FATIGUE),
    (11, None, e::ABSORB_ATTRIBUTE),
    (12, None, e::SOULTRAP),
    (13, None, e::INVISIBILITY),
    (14, None, e::LEVITATE),
    (15, None, e::LIGHT),
    (16, None, e::LOCK),
    (17, None, e::OPEN),
    (18, None, e::RESTORE_HEALTH),
    (19, None, e::SILENCE),
    (20, None, e::SPELL_ABSORPTION),
    (21, None, e::REFLECT),
    (22, None, e::RESIST_MAGICKA),
    (23, None, e::CHAMELEON),
    (24, None, e::CHAMELEON),
    (25, None, e::SLOW_FALL),
    (26, None, e::RESIST_PARALYSIS),
    (27, None, e::JUMP),
    (28, None, e::FEATHER),
    (30, None, e::WATER_BREATHING),
    (31, None, e::WATER_WALKING),
    (33, Some(2), e::CALM_HUMANOID),
    (33, None, e::CALM_CREATURE),
    (34, None, e::CHARM),
    (35, None, e::SHIELD),
    (39, Some(0), e::DETECT_ENCHANTMENT),
    (39, Some(1), e::DETECT_ANIMAL),
    (39, Some(2), e::DETECT_KEY),
    (40, None, e::DETECT_ENCHANTMENT),
    (43, None, e::RECALL),
    (44, None, e::SOUND),
    (45, None, e::RESTORE_HEALTH),
    (46, None, e::MARK),
];

/// A family the table has no row for: its school's plainest member.
fn school_fallback(school: i32) -> Option<i32> {
    match school {
        skill::DESTRUCTION => Some(e::DAMAGE_HEALTH),
        skill::RESTORATION => Some(e::RESTORE_HEALTH),
        skill::ILLUSION => Some(e::LIGHT),
        skill::ALTERATION => Some(e::SHIELD),
        skill::THAUMATURGY | skill::MYSTICISM => Some(e::DISPEL),
        _ => None,
    }
}

/// A Daggerfall spell effect's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DfEffect {
    pub kind: i32,
    pub sub_type: Option<i32>,
}

/// The Morrowind effect a Daggerfall effect is drawn as; `school` its Daggerfall skill, for a family the table does
/// not name. Elemental harm takes the element unless it is magic (4).
pub fn mw_effect_of(effect: Option<&DfEffect>, element: i32, school: i32) -> i32 {
    let kind = effect.map_or(0, |x| x.kind);
    let sub = effect.and_then(|x| x.sub_type).unwrap_or(255) & 0xff;
    if ELEMENTAL.contains(&kind) && (0..=3).contains(&element) {
        return ELEMENT_DAMAGE[element as usize];
    }
    let row = |s: Option<i32>| DF_TO_MW.iter().find(|r| r.0 == kind && r.1 == s).map(|r| r.2);
    row(Some(sub)).or_else(|| row(None)).or_else(|| school_fallback(school)).unwrap_or(e::DAMAGE_HEALTH)
}

/// The spell fields the plan reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpellFx {
    /// 0..=4; anything else is magic.
    pub element: Option<i32>,
    /// A missing effect is skipped.
    pub effects: Vec<Option<DfEffect>>,
    pub range_type: Option<i32>,
}

/// The spell's effects as Morrowind effects, in its own order. A spell with no effects (another player's cast) is
/// its element's harm.
pub fn mw_effects_of_spell(sp: &SpellFx, school_of: &dyn Fn(&DfEffect) -> i32) -> Vec<i32> {
    let element = sp.element.filter(|x| (0..=4).contains(x)).unwrap_or(4);
    let list: Vec<&DfEffect> = sp.effects.iter().flatten().collect();
    if list.is_empty() {
        return vec![ELEMENT_DAMAGE[element as usize]];
    }
    list.into_iter().map(|x| mw_effect_of(Some(x), element, school_of(x))).collect()
}

/// The default school: Destruction.
pub fn destruction(_: &DfEffect) -> i32 {
    skill::DESTRUCTION
}

/// OpenMW's own stand-ins where an effect names no visual, and the hands' glow.
pub mod vfx_default {
    pub const CAST: &str = "vfx_defaultcast";
    pub const BOLT: &str = "vfx_defaultbolt";
    pub const HIT: &str = "vfx_defaulthit";
    pub const AREA: &str = "vfx_defaultarea";
    pub const HANDS: &str = "vfx_hands";
}
/// MGEF flags: NegativeLight inverts the colour; ContinuousVfx loops the hit visual.
pub const MGEF_CONTINUOUS_VFX: u32 = 0x20;
pub const MGEF_NEGATIVE_LIGHT: u32 = 0x800;

/// A magic effect record's visual fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mgef {
    pub casting: Option<String>,
    pub bolt: Option<String>,
    pub hit: Option<String>,
    pub area: Option<String>,
    pub particle: Option<String>,
    pub color: Option<[f64; 3]>,
    pub flags: Option<u32>,
}

/// MagicEffect::getColor's rgb: the record's bytes over 255, inverted under NegativeLight.
pub fn mgef_colour(m: Option<&Mgef>) -> [f64; 3] {
    let c = m.and_then(|m| m.color).unwrap_or([255.0; 3]).map(|v| v / 255.0);
    if m.and_then(|m| m.flags).unwrap_or(0) & MGEF_NEGATIVE_LIGHT != 0 {
        c.map(|v| 1.0 - v)
    } else {
        c
    }
}

/// Morrowind units to the foot.
pub const MW_UNITS_PER_FOOT: f64 = 64.0 / 3.0;
/// A Daggerfall area's radius (metres) as the scale of Morrowind's area visual, spawned at twice the area.
pub fn area_visual_scale(radius_metres: f64, units_per_metre: f64) -> f64 {
    (2.0 * (radius_metres * units_per_metre)) / MW_UNITS_PER_FOOT
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ActorFx {
    pub scale: f64,
    pub offset: f64,
}

/// Animation::addEffect's sizing for an actor that is not a person: a body `height` tall and `radius` round
/// (metres) scales by max(x, y, z / 2) / 64 of its bounds once that passes 1, lifted or sunk off a 128-unit body.
pub fn actor_fx_transform(height: f64, radius: f64, units_per_metre: f64) -> ActorFx {
    let z = height * units_per_metre;
    let xy = 2.0 * radius * units_per_metre;
    let ratio = crate::particles::js_max(xy, crate::particles::js_max(xy, z / 2.0)) / 64.0;
    let offset = if z < 128.0 {
        z - 128.0
    } else if z < xy + xy {
        128.0 - z
    } else {
        0.0
    };
    ActorFx { scale: if ratio > 1.0 { ratio } else { 1.0 }, offset: offset * ratio }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Visual {
    pub id: String,
    pub model: String,
    pub texture: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BoltVisual {
    pub id: String,
    pub model: String,
    pub texture: Option<String>,
    pub colour: [f64; 3],
}

/// The plan for one spell: each visual's id, archive path and texture.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SpellFxPlan {
    pub effects: Vec<i32>,
    pub cast: Vec<Visual>,
    pub bolt: Option<BoltVisual>,
    pub hit: Vec<Visual>,
    pub area: Vec<Visual>,
    pub hands: Option<Visual>,
}

#[derive(Clone, Copy, PartialEq)]
enum Slot {
    Cast,
    Bolt,
    Hit,
    Area,
}

fn non_empty(s: &Option<String>) -> Option<&String> {
    s.as_ref().filter(|s| !s.is_empty())
}

/// The plan for one spell. `mgefs` maps a Morrowind effect index to its record; `model_of(id)` answers a visual id's
/// mesh path. A visual whose id resolves to no mesh is left out: a look is not worth refusing the cast.
pub fn spell_fx_plan(
    sp: &SpellFx,
    mgefs: Option<&HashMap<i32, Mgef>>,
    model_of: &dyn Fn(&str) -> Option<String>,
    school_of: &dyn Fn(&DfEffect) -> i32,
) -> SpellFxPlan {
    let ids = mw_effects_of_spell(sp, school_of);
    let effects: Vec<Option<&Mgef>> = ids.iter().map(|i| mgefs.and_then(|m| m.get(i))).collect();
    let visual = |m: Option<&Mgef>, slot: Slot| -> Option<Visual> {
        let (named, default) = match slot {
            Slot::Cast => (m.and_then(|m| non_empty(&m.casting)), vfx_default::CAST),
            Slot::Bolt => (m.and_then(|m| non_empty(&m.bolt)), vfx_default::BOLT),
            Slot::Hit => (m.and_then(|m| non_empty(&m.hit)), vfx_default::HIT),
            Slot::Area => (m.and_then(|m| non_empty(&m.area)), vfx_default::AREA),
        };
        let id = named.map_or(default, |s| s.as_str()).to_lowercase();
        let model = model_of(&id).filter(|s| !s.is_empty())?;
        Some(Visual { id, model, texture: m.and_then(|m| non_empty(&m.particle)).cloned() })
    };
    let unique = |list: Vec<Option<Visual>>| {
        let mut seen: Vec<String> = vec![];
        list.into_iter()
            .flatten()
            .filter(|v| {
                let k = format!("{}|{}", v.model, v.texture.as_deref().unwrap_or(""));
                let fresh = !seen.contains(&k);
                seen.push(k);
                fresh
            })
            .collect::<Vec<_>>()
    };
    let ranged = matches!(sp.range_type, Some(2) | Some(4));
    let mut bolt = None;
    if ranged {
        if let Some(first) = visual(effects[0], Slot::Bolt) {
            let colours: Vec<[f64; 3]> = effects.iter().map(|m| mgef_colour(*m)).collect();
            let mean = |k: usize| colours.iter().fold(0.0, |a, c| a + c[k]) / colours.len() as f64;
            bolt = Some(BoltVisual {
                id: first.id,
                model: first.model,
                // one projectile effect: the first effect's texture
                texture: if effects.len() == 1 {
                    effects[0].and_then(|m| non_empty(&m.particle)).cloned()
                } else {
                    None
                },
                colour: [mean(0), mean(1), mean(2)],
            });
        }
    }
    let last = *effects.last().unwrap();
    let mut cast: Vec<Visual> = vec![];
    for v in effects.iter().filter_map(|m| visual(*m, Slot::Cast)) {
        // one casting visual per model
        if !cast.iter().any(|w| w.model == v.model) {
            cast.push(v);
        }
    }
    SpellFxPlan {
        effects: ids.clone(),
        cast,
        bolt,
        hit: unique(effects.iter().map(|m| visual(*m, Slot::Hit)).collect()),
        area: unique(effects.iter().map(|m| visual(*m, Slot::Area)).collect()),
        hands: model_of(vfx_default::HANDS).filter(|s| !s.is_empty()).map(|model| Visual {
            id: vfx_default::HANDS.to_string(),
            model,
            texture: last.and_then(|m| non_empty(&m.particle)).cloned(),
        }),
    }
}

/// The bolt's attitude in the Morrowind world: the caster's pitch about -X, then its yaw about -Z, so the mesh's +Y
/// runs along `dir`. Column-vector 3x3.
pub fn bolt_attitude(dir: [f64; 3]) -> [f32; 9] {
    let l = crate::jsmath::hypot3(dir[0], dir[1], dir[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    let d = [dir[0] / l, dir[1] / l, dir[2] / l];
    let yaw = v8math::atan2(d[0], d[1]);
    let pitch = -v8math::asin(crate::particles::js_max(-1.0, crate::particles::js_min(1.0, d[2])));
    let (cy, sy, cp, sp) = (v8math::cos(yaw), v8math::sin(yaw), v8math::cos(pitch), v8math::sin(pitch));
    let rz = [cy, sy, 0.0, -sy, cy, 0.0, 0.0, 0.0, 1.0];
    let rx = [1.0, 0.0, 0.0, 0.0, cp, sp, 0.0, -sp, cp];
    let mut o = [0.0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = (rz[r * 3] * rx[c] + rz[r * 3 + 1] * rx[3 + c] + rz[r * 3 + 2] * rx[6 + c]) as f32;
        }
    }
    o
}

/// The bolt's spin: a turn a second about its own -Y, on the simulation clock.
pub const BOLT_SPIN_PER_S: f64 = std::f64::consts::PI * 2.0;
pub fn bolt_spin(seconds: f64) -> [f32; 9] {
    let a = -seconds * BOLT_SPIN_PER_S;
    let (c, s) = (v8math::cos(a), v8math::sin(a));
    [c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c].map(|v| v as f32)
}
