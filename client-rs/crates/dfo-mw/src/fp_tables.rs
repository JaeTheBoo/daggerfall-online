//! The weapon and animation tables of the first-person rig, ported from src/formats/morrowind/mwFirstPerson.js:
//! Morrowind's weapon types and their four columns (weapontype.cpp: short and long group, class, flags), the
//! group fallback ladders (character.cpp), the attack key names, the movement and jump states, Daggerfall's
//! weapons and materials against Morrowind's records, the animation source lists and their searches.
use crate::anim::{
    anim_velocity, clip_groups, collect_text_keys, extract_tracks, get_text_key_time, normalize_text_keys,
    parse_anim_groups, reset_clip, AnimGroup, ClipKey, ClipOpts, ClipState, Track,
};
use crate::fp_records::{read_nif_header, NifHeader};
use crate::fp_records::{Light, Weapon};
use crate::nif::{parse_nif, Ref, TextKey};
use crate::skin::{accum_root_ref, track_binding, Skeleton, ACCUM_ROOT_NAMES};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Math.min / Math.max as JavaScript computes them: a NaN either side answers NaN.
pub(crate) fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}
pub(crate) fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// ESM::Weapon::Type (loadweap.hpp), the four negative pseudo-types included.
pub mod weapon_type {
    pub const PICK_PROBE: i32 = -4;
    pub const HAND_TO_HAND: i32 = -3;
    pub const SPELL: i32 = -2;
    pub const NONE: i32 = -1;
    pub const SHORT_BLADE_ONE_HAND: i32 = 0;
    pub const LONG_BLADE_ONE_HAND: i32 = 1;
    pub const LONG_BLADE_TWO_HAND: i32 = 2;
    pub const BLUNT_ONE_HAND: i32 = 3;
    pub const BLUNT_TWO_CLOSE: i32 = 4;
    pub const BLUNT_TWO_WIDE: i32 = 5;
    pub const SPEAR_TWO_WIDE: i32 = 6;
    pub const AXE_ONE_HAND: i32 = 7;
    pub const AXE_TWO_HAND: i32 = 8;
    pub const MARKSMAN_BOW: i32 = 9;
    pub const MARKSMAN_CROSSBOW: i32 = 10;
    pub const MARKSMAN_THROWN: i32 = 11;
    pub const ARROW: i32 = 12;
    pub const BOLT: i32 = 13;
}
use weapon_type as wt;

/// Rule 8's attach-bone column: only the bow and the two ammunitions leave the generic weapon bone.
pub fn weapon_attach_bone_of(t: i32) -> Option<&'static str> {
    match t {
        wt::MARKSMAN_BOW => Some("Weapon Bone Left"),
        wt::ARROW => Some("Bip01 Arrow"),
        wt::BOLT => Some("ArrowBone"),
        _ => None,
    }
}
pub const DEFAULT_WEAPON_BONE: &str = "Weapon Bone";
pub fn weapon_attach_bone(t: i32) -> &'static str {
    weapon_attach_bone_of(t).unwrap_or(DEFAULT_WEAPON_BONE)
}

/// Daggerfall's six strikes onto Morrowind's three attacks, by the shape of the motion.
pub fn df_strike_to_mw_attack(strike: &str) -> Option<&'static str> {
    match strike {
        "StrikeDown" | "StrikeDownLeft" | "StrikeDownRight" => Some("chop"),
        "StrikeLeft" | "StrikeRight" => Some("slash"),
        "StrikeUp" => Some("thrust"),
        _ => None,
    }
}
/// The strikes played as the slash run backwards (a backhand on the same arm).
pub const REVERSED_STRIKES: [&str; 1] = ["StrikeRight"];
pub fn strike_reversed(strike: &str) -> bool {
    REVERSED_STRIKES.contains(&strike)
}
pub const MW_SHOOT_ATTACK: &str = "shoot";
pub fn mw_attack_type(strike: &str, bow: bool) -> Option<&'static str> {
    if bow {
        return Some(MW_SHOOT_ATTACK);
    }
    df_strike_to_mw_attack(strike)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct KeySpan {
    pub start: String,
    pub stop: String,
}

/// Rule 11's key names inside the long group (character.cpp:1663-1815).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AttackKeys {
    pub reversed: bool,
    #[serde(rename = "windUp")]
    pub wind_up: KeySpan,
    pub release: KeySpan,
    pub follow: KeySpan,
    #[serde(rename = "hitKey")]
    pub hit_key: String,
    #[serde(rename = "minAttack")]
    pub min_attack: String,
    #[serde(rename = "maxAttack")]
    pub max_attack: String,
    #[serde(rename = "minHit")]
    pub min_hit: String,
}

pub fn attack_keys(attack_type: &str, strength: f64, reversed: bool) -> AttackKeys {
    let shoot = attack_type == MW_SHOOT_ATTACK;
    let hit = if shoot { "release" } else { "hit" };
    let word = if strength < 0.33 {
        "small"
    } else if strength < 0.66 {
        "medium"
    } else {
        "large"
    };
    let span = |a: String, b: String| KeySpan { start: a, stop: b };
    let wind_up = span(format!("{attack_type} start"), format!("{attack_type} max attack"));
    let release = span(format!("{attack_type} max attack"), format!("{attack_type} {hit}"));
    let follow = if shoot {
        span(format!("{attack_type} follow start"), format!("{attack_type} follow stop"))
    } else {
        span(format!("{attack_type} {word} follow start"), format!("{attack_type} {word} follow stop"))
    };
    // the backhand: the forward sections in reverse order; a shot never reverses
    let back = reversed && !shoot;
    let (wind_up, follow) = if back { (follow, wind_up) } else { (wind_up, follow) };
    AttackKeys {
        reversed: back,
        wind_up,
        release,
        follow,
        hit_key: format!("{attack_type} {hit}"),
        min_attack: format!("{attack_type} min attack"),
        max_attack: format!("{attack_type} max attack"),
        min_hit: format!("{attack_type} min hit"),
    }
}

/// calculateWindUp (character.cpp:1235-1248): 0..1 into the wind-up window, -1 when the window does not exist.
pub fn calculate_wind_up(current_time: f64, min_attack_time: f64, max_attack_time: f64) -> f64 {
    if min_attack_time == -1.0 || min_attack_time >= max_attack_time {
        return -1.0;
    }
    let f = (current_time - min_attack_time) / (max_attack_time - min_attack_time);
    js_min(1.0, js_max(0.0, f))
}

/// The release's skip-ahead (character.cpp:1774-1784): ordering tests only, never sentinel tests.
pub fn release_start_point(strength: f64, min_attack: f64, max_attack: f64, min_hit: f64, hit: f64) -> f64 {
    if min_attack == -1.0 || min_attack >= max_attack {
        return 0.0;
    }
    let mut start_point = 1.0 - strength;
    if max_attack <= min_hit && min_hit < hit {
        start_point *= (min_hit - max_attack) / (hit - max_attack);
    }
    start_point
}

pub const EQUIP_KEYS: [&str; 3] = ["equip start", "equip stop", "equip attach"];
pub const UNEQUIP_KEYS: [&str; 3] = ["unequip start", "unequip stop", "unequip detach"];

/// mShortGroup (weapontype.cpp): the stance suffix.
pub fn weapon_short_group(t: i32) -> &'static str {
    match t {
        wt::SHORT_BLADE_ONE_HAND => "1s",
        wt::LONG_BLADE_ONE_HAND | wt::PICK_PROBE => "1h",
        wt::BLUNT_ONE_HAND | wt::AXE_ONE_HAND => "1b",
        wt::LONG_BLADE_TWO_HAND => "2c",
        wt::AXE_TWO_HAND | wt::BLUNT_TWO_CLOSE => "2b",
        wt::BLUNT_TWO_WIDE | wt::SPEAR_TWO_WIDE => "2w",
        wt::MARKSMAN_BOW => "bow",
        wt::MARKSMAN_CROSSBOW => "crossbow",
        wt::MARKSMAN_THROWN => "1t",
        wt::HAND_TO_HAND => "hh",
        wt::SPELL => "spell",
        _ => "",
    }
}

/// mLongGroup (weapontype.cpp): the draw, attack and sheathe group.
pub fn weapon_long_group(t: i32) -> &'static str {
    match t {
        wt::SHORT_BLADE_ONE_HAND => "shortbladeonehand",
        wt::LONG_BLADE_ONE_HAND => "weapononehand",
        wt::BLUNT_ONE_HAND | wt::AXE_ONE_HAND => "bluntonehand",
        wt::LONG_BLADE_TWO_HAND => "weapontwohand",
        wt::AXE_TWO_HAND | wt::BLUNT_TWO_CLOSE => "blunttwohand",
        wt::BLUNT_TWO_WIDE | wt::SPEAR_TWO_WIDE => "weapontwowide",
        wt::MARKSMAN_BOW => "bowandarrow",
        wt::MARKSMAN_CROSSBOW => "crossbow",
        wt::MARKSMAN_THROWN => "throwweapon",
        wt::HAND_TO_HAND => "handtohand",
        wt::SPELL => "spellcast",
        wt::PICK_PROBE => "pickprobe",
        _ => "",
    }
}

/// getAllWeaponTypeShortGroups: every type's non-empty short group, as a sorted set.
pub fn all_weapon_short_groups() -> Vec<&'static str> {
    let set: BTreeSet<&str> = (wt::PICK_PROBE..=wt::BOLT).map(weapon_short_group).filter(|s| !s.is_empty()).collect();
    set.into_iter().collect()
}

pub mod weapon_class {
    pub const MELEE: i32 = 0;
    pub const RANGED: i32 = 1;
    pub const THROWN: i32 = 2;
    pub const AMMO: i32 = 3;
}
pub const MW_TWO_HANDED: i32 = 0x01;
pub const MW_HAS_HEALTH: i32 = 0x02;

pub fn weapon_class(t: i32) -> i32 {
    match t {
        wt::MARKSMAN_BOW | wt::MARKSMAN_CROSSBOW => weapon_class::RANGED,
        wt::MARKSMAN_THROWN => weapon_class::THROWN,
        wt::ARROW | wt::BOLT => weapon_class::AMMO,
        _ => weapon_class::MELEE,
    }
}

pub fn weapon_flags(t: i32) -> i32 {
    match t {
        wt::SPELL | wt::HAND_TO_HAND => MW_TWO_HANDED,
        wt::SHORT_BLADE_ONE_HAND | wt::LONG_BLADE_ONE_HAND | wt::BLUNT_ONE_HAND | wt::AXE_ONE_HAND => MW_HAS_HEALTH,
        wt::LONG_BLADE_TWO_HAND
        | wt::AXE_TWO_HAND
        | wt::BLUNT_TWO_CLOSE
        | wt::BLUNT_TWO_WIDE
        | wt::SPEAR_TWO_WIDE
        | wt::MARKSMAN_BOW
        | wt::MARKSMAN_CROSSBOW => MW_HAS_HEALTH | MW_TWO_HANDED,
        _ => 0,
    }
}

/// isRealWeapon (character.cpp:316-320): pick and probe are real weapons; fists, a spell and no weapon are not.
pub fn is_real_weapon(t: i32) -> bool {
    t != wt::HAND_TO_HAND && t != wt::SPELL && t != wt::NONE
}

/// The TwoHanded bit paired with the Melee class (character.cpp:584): bows take the one-handed ladder.
pub fn is_two_handed_melee(t: i32) -> bool {
    weapon_flags(t) & MW_TWO_HANDED != 0 && weapon_class(t) == weapon_class::MELEE
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GroupPick {
    pub group: Option<String>,
    pub fallback: Option<&'static str>,
}

/// fallbackShortWeaponGroup (character.cpp:602-637): asked, then (real weapons only) 2c or 1h, then the bare base.
pub fn compose_stance_group(base: &str, t: i32, has_group: &dyn Fn(&str) -> bool) -> GroupPick {
    let short = weapon_short_group(t);
    let asked = format!("{base}{short}");
    if has_group(&asked) {
        return GroupPick { group: Some(asked), fallback: None };
    }
    let bare = |ok: bool| {
        if ok {
            GroupPick { group: Some(base.to_string()), fallback: Some("bare") }
        } else {
            GroupPick { group: None, fallback: None }
        }
    };
    if !is_real_weapon(t) {
        return bare(has_group(base));
    }
    let rung = if is_two_handed_melee(t) { wt::LONG_BLADE_TWO_HAND } else { wt::LONG_BLADE_ONE_HAND };
    let ladder = format!("{base}{}", weapon_short_group(rung));
    if ladder != asked && has_group(&ladder) {
        return GroupPick { group: Some(ladder), fallback: Some("short") };
    }
    bare(has_group(base))
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MovementPick {
    pub group: Option<String>,
    pub walked: bool,
}

/// refreshMovementAnims (character.cpp:674-708): the stance ladder, the spell turn's prefix, then run to walk.
pub fn compose_movement_group(base: &str, t: i32, has_group: &dyn Fn(&str) -> bool) -> MovementPick {
    let short = weapon_short_group(t);
    let mut name = base.to_string();
    if !short.is_empty() && t == wt::SPELL && (base == "turnleft" || base == "turnright") {
        let prefixed = format!("{short}{base}");
        name = if has_group(&prefixed) { prefixed } else { base.to_string() };
    } else if !short.is_empty() {
        name = compose_stance_group(base, t, has_group).group.unwrap_or_else(|| base.to_string());
    }
    if !has_group(&name) {
        let walked = name.replacen("run", "walk", 1);
        if walked != name && has_group(&walked) {
            return MovementPick { group: Some(walked), walked: true };
        }
        return MovementPick { group: None, walked: false };
    }
    MovementPick { group: Some(name), walked: false }
}

/// getWeaponAnimation (character.cpp:573-592): the long group, falling to the 2h or 1h one for a real weapon only.
pub fn compose_weapon_group(t: i32, has_group: &dyn Fn(&str) -> bool) -> GroupPick {
    let asked = weapon_long_group(t);
    if !asked.is_empty() && has_group(asked) {
        return GroupPick { group: Some(asked.into()), fallback: None };
    }
    if !is_real_weapon(t) {
        return GroupPick { group: None, fallback: None };
    }
    let ladder =
        weapon_long_group(if is_two_handed_melee(t) { wt::LONG_BLADE_TWO_HAND } else { wt::LONG_BLADE_ONE_HAND });
    if ladder != asked && has_group(ladder) {
        return GroupPick { group: Some(ladder.into()), fallback: Some("long") };
    }
    GroupPick { group: None, fallback: None }
}

#[derive(Clone, Debug, Default)]
pub struct MoveInput {
    pub forward: f64,
    pub strafe: f64,
    pub running: bool,
    pub sneaking: bool,
    pub turning: f64,
    pub third_person: bool,
}

/// refreshCurrentAnims' movement ladder without the swim family: the base group name, or None standing still.
pub fn movement_anim_state(m: &MoveInput) -> Option<String> {
    let prefix = if m.sneaking {
        "sneak"
    } else if m.running {
        "run"
    } else {
        "walk"
    };
    if m.strafe.abs() > m.forward.abs() * 2.0 {
        return Some(format!("{prefix}{}", if m.strafe > 0.0 { "right" } else { "left" }));
    }
    if m.forward != 0.0 || m.strafe != 0.0 {
        return Some(format!("{prefix}{}", if m.forward >= 0.0 { "forward" } else { "back" }));
    }
    let turning = m.turning != 0.0 && !m.turning.is_nan();
    if turning && m.third_person && !m.sneaking {
        return Some(if m.turning > 0.0 { "turnright" } else { "turnleft" }.into());
    }
    None
}

#[derive(Clone, Debug)]
pub struct JumpInput {
    pub grounded: bool,
    pub swimming: bool,
    pub levitating: bool,
    pub jump_queued: bool,
    pub prior_in_air: bool,
    pub jump_playing: bool,
}
impl Default for JumpInput {
    fn default() -> Self {
        JumpInput {
            grounded: true,
            swimming: false,
            levitating: false,
            jump_queued: false,
            prior_in_air: false,
            jump_playing: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JumpState {
    pub jump: Option<&'static str>,
    #[serde(rename = "inJump")]
    pub in_jump: bool,
}

/// update()'s in-air derivation, the animation half (character.cpp:2195-2296).
pub fn jump_anim_state(j: &JumpInput) -> JumpState {
    let mut in_jump = false;
    let mut jump = None;
    if !j.swimming && !j.levitating {
        if !j.grounded {
            in_jump = true;
            jump = Some("inair");
        } else if !j.prior_in_air && j.jump_queued {
            in_jump = true;
        }
    }
    if !in_jump && j.jump_playing {
        jump = Some("landing");
    }
    JumpState { jump, in_jump }
}

/// character.cpp:750-752: the speeds assumed when a clip has no accum-root velocity (MW units a second).
pub const MOVEMENT_FALLBACK_SPEED_SNEAK: f64 = 33.5452;
pub const MOVEMENT_FALLBACK_SPEED_RUN: f64 = 222.857;
pub const MOVEMENT_FALLBACK_SPEED_WALK: f64 = 154.064;
pub const MOVEMENT_SPEED_CAP: f64 = 10.0;

pub fn turn_anim_speed(yaw_rate_per_sec: f64) -> f64 {
    js_min(1.5, yaw_rate_per_sec.abs() / std::f64::consts::PI)
}

/// mAmmoType: the bow's arrow and the crossbow's bolt; a thrown weapon is its own ammunition.
pub fn ammo_type_for(t: i32) -> i32 {
    match t {
        wt::MARKSMAN_BOW => wt::ARROW,
        wt::MARKSMAN_CROSSBOW => wt::BOLT,
        _ => wt::NONE,
    }
}
pub const ARROW_FALLBACK_NODE: &str = "ArrowBone";
pub fn arrow_attach_bone(t: i32) -> Option<&'static str> {
    let ammo = ammo_type_for(t);
    if ammo == wt::NONE {
        return None;
    }
    weapon_attach_bone_of(ammo)
}
/// A crossbow loads its next bolt itself; a bow waits for the next "shoot attach" key.
pub fn reloads_itself(t: i32) -> bool {
    t == wt::MARKSMAN_CROSSBOW
}
/// character.cpp:1676-1677: ranged and thrown classes shoot.
pub fn shoots_rather_than_swings(t: i32) -> bool {
    let c = weapon_class(t);
    c == weapon_class::RANGED || c == weapon_class::THROWN
}

/// Rule 32(a): the sneak sink in the object root's space.
pub fn sneak_offset(sneaking: bool, delta: f64) -> [f64; 3] {
    if sneaking && delta != 0.0 && !delta.is_nan() {
        [0.0, 0.0, -delta]
    } else {
        [0.0; 3]
    }
}

pub const FP_NECK_BONE: &str = "bip01 neck";
pub const FP_NECK_ROTATE_FACTOR: f64 = 0.75;
pub const FP_AIM_SPAN: f64 = 0.25;
pub const FP_AIM_DECAY_PER_SECOND: f64 = 0.5;

/// mAimingFactor's step: 1 while aiming, else a 0.5-per-second fall.
pub fn aiming_factor(prev: f64, accurate: bool, dt: f64) -> f64 {
    if accurate {
        return 1.0;
    }
    let p = if prev.is_nan() { 0.0 } else { prev };
    js_max(0.0, p - dt * FP_AIM_DECAY_PER_SECOND)
}
pub fn neck_rotate_factor(aim: f64) -> f64 {
    FP_NECK_ROTATE_FACTOR + FP_AIM_SPAN * aim
}

/// Daggerfall's weapon templates onto Morrowind's types: a port decision, row by row (the JS table's order).
pub const DF_TO_MW_WEAPON: [(&str, i32); 18] = [
    ("Dagger", wt::SHORT_BLADE_ONE_HAND),
    ("Tanto", wt::SHORT_BLADE_ONE_HAND),
    ("Shortsword", wt::SHORT_BLADE_ONE_HAND),
    ("Wakazashi", wt::SHORT_BLADE_ONE_HAND),
    ("Broadsword", wt::LONG_BLADE_ONE_HAND),
    ("Saber", wt::LONG_BLADE_ONE_HAND),
    ("Longsword", wt::LONG_BLADE_ONE_HAND),
    ("Katana", wt::LONG_BLADE_ONE_HAND),
    ("Claymore", wt::LONG_BLADE_TWO_HAND),
    ("Dai_Katana", wt::LONG_BLADE_TWO_HAND),
    ("Mace", wt::BLUNT_ONE_HAND),
    ("Flail", wt::BLUNT_ONE_HAND),
    ("Warhammer", wt::BLUNT_TWO_CLOSE),
    ("Staff", wt::BLUNT_TWO_WIDE),
    ("War_Axe", wt::AXE_TWO_HAND),
    ("Battle_Axe", wt::AXE_ONE_HAND),
    ("Short_Bow", wt::MARKSMAN_BOW),
    ("Long_Bow", wt::MARKSMAN_BOW),
];
pub fn df_to_mw_weapon(name: &str) -> Option<i32> {
    DF_TO_MW_WEAPON.iter().find(|(n, _)| *n == name).map(|e| e.1)
}

/// A mod's weapons of a classic shape, by template (Roleplay & Realism Items' Archer's Axe and Light Flail).
pub fn mod_weapon_to_mw(template: i32) -> Option<i32> {
    match template {
        513 => Some(wt::AXE_ONE_HAND),
        514 => Some(wt::BLUNT_ONE_HAND),
        _ => None,
    }
}
pub const MOD_WEAPON_TEMPLATES: [i32; 2] = [513, 514];

/// Daggerfall's materials against the tokens Morrowind's weapon ids carry, each a chain tried in order.
pub fn df_to_mw_material(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "Iron" => &["iron"],
        "Steel" => &["steel"],
        "Silver" => &["silver"],
        "Elven" => &["silver", "steel"],
        "Dwarven" => &["dwarven"],
        "Mithril" => &["ebony"],
        "Adamantium" => &["adamantium", "ebony"],
        "Ebony" => &["ebony"],
        "Orcish" => &["glass", "ebony"],
        "Daedric" => &["daedric"],
        _ => return None,
    })
}

/// The Daggerfall item a weapon lookup reads: its template, and whether it is a werecreature's claws.
#[derive(Clone, Debug, Default)]
pub struct DfWeaponItem {
    pub template_index: i32,
    pub werecreature_claws: bool,
}

/// A Daggerfall item to a Morrowind weapon type through DF_TO_MW_WEAPON (`weapons_table`: the template table,
/// name to index, in its own order); None for anything else, which draws no weapon.
pub fn df_weapon_to_mw(item: Option<&DfWeaponItem>, weapons_table: &[(&str, i32)]) -> i32 {
    let Some(item) = item.filter(|i| !i.werecreature_claws) else { return wt::NONE };
    for (name, tmpl) in weapons_table {
        if *tmpl == item.template_index {
            if let Some(t) = df_to_mw_weapon(name) {
                return t;
            }
        }
    }
    mod_weapon_to_mw(item.template_index).unwrap_or(wt::NONE)
}

/// The item's shape name in Morrowind's spelling (the two axes cross; Wakazashi is spelt Wakizashi).
pub fn df_weapon_shape(item: Option<&DfWeaponItem>, weapons_table: &[(&str, i32)]) -> Option<String> {
    let item = item.filter(|i| !i.werecreature_claws)?;
    let (name, _) = weapons_table.iter().find(|(_, t)| *t == item.template_index)?;
    let shape: String = name.to_lowercase().chars().filter(char::is_ascii_lowercase).collect();
    if shape.is_empty() {
        return None;
    }
    Some(
        match shape.as_str() {
            "wakazashi" => "wakizashi",
            "battleaxe" => "waraxe",
            "waraxe" => "battleaxe",
            s => s,
        }
        .to_string(),
    )
}

/// The WEAP record to hold: the type, unenchanted, id-sorted; those whose mesh the archives carry first; then the
/// material chain's first token present (and the item's shape among those), else the type's first.
pub fn pick_weapon_record<'a>(
    records: &'a [Weapon],
    t: i32,
    material: Option<&str>,
    has: Option<&dyn Fn(&str) -> bool>,
    shape: Option<&str>,
) -> Option<&'a Weapon> {
    let mut sorted: Vec<&Weapon> = records.iter().filter(|r| r.kind == t && !r.enchanted).collect();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));
    if sorted.is_empty() {
        return None;
    }
    let present: Vec<&Weapon> = match has {
        Some(h) => sorted.iter().copied().filter(|r| h(&format!("meshes/{}", r.model))).collect(),
        None => sorted.clone(),
    };
    let of_type = if present.is_empty() { &sorted } else { &present };
    let chain = material.and_then(df_to_mw_material).unwrap_or(&[]);
    for want in chain {
        let matches: Vec<&Weapon> = of_type.iter().copied().filter(|r| r.id.contains(want)).collect();
        if let Some(first) = matches.first() {
            let by_shape = shape.filter(|s| !s.is_empty()).and_then(|s| {
                matches
                    .iter()
                    .copied()
                    .find(|r| r.id.chars().filter(char::is_ascii_lowercase).collect::<String>().ends_with(s))
            });
            return Some(by_shape.unwrap_or(first));
        }
    }
    of_type.first().copied()
}

fn pick_carried_light<'a>(
    lights: &'a [Light],
    named: &str,
    exact_id: Option<&str>,
    has: Option<&dyn Fn(&str) -> bool>,
) -> Option<&'a Light> {
    let mut cands: Vec<&Light> = lights
        .iter()
        .filter(|l| {
            l.carry
                && !l.model.is_empty()
                && l.id.contains(named)
                && has.is_none_or(|h| h(&format!("meshes/{}", l.model)))
        })
        .collect();
    if cands.is_empty() {
        return None;
    }
    if let Some(exact) = exact_id.and_then(|x| cands.iter().find(|l| l.id == x)) {
        return Some(exact);
    }
    let units = |s: &str| s.encode_utf16().count();
    cands.sort_by(|a, b| units(&a.id).cmp(&units(&b.id)).then_with(|| a.id.cmp(&b.id)));
    cands.first().copied()
}

/// Which torch: a carriable light whose id names a torch, plain `torch` first, then the shortest id.
pub fn pick_torch_record<'a>(lights: &'a [Light], has: Option<&dyn Fn(&str) -> bool>) -> Option<&'a Light> {
    pick_carried_light(lights, "torch", Some("torch"), has)
}
/// Which lantern: the torch's shape with no exact id.
pub fn pick_lantern_record<'a>(lights: &'a [Light], has: Option<&dyn Fn(&str) -> bool>) -> Option<&'a Light> {
    pick_carried_light(lights, "lantern", None, has)
}

/// The lower-cased names of the nodes under `root_name` (itself included) by the first such ancestor met walking
/// up (detectBlendMask). Empty when the skeleton has no such node.
pub fn blend_mask_bones(skeleton: &Skeleton, root_name: &str) -> BTreeSet<String> {
    let want = root_name.to_lowercase();
    let mut out = BTreeSet::new();
    for node in &skeleton.nodes {
        let mut at = node.node;
        let mut hops = 0;
        while at >= 0 && hops < 256 {
            hops += 1;
            let Some(n) = skeleton.node(at) else { break };
            if n.name.to_lowercase() == want {
                out.insert(node.name.to_lowercase());
                break;
            }
            at = n.parent;
        }
    }
    out
}

/// Rule 54: the first-person camera is the rig's "camera" node, else its "head", else none (-1).
pub fn first_person_camera_ref(skeleton: &Skeleton) -> Ref {
    skeleton.by_name.get("camera").or_else(|| skeleton.by_name.get("head")).copied().unwrap_or(-1)
}

/// Rule 15's filter: a case-insensitive prefix on the shape name, "tri " stripped first; a nameless shape matches.
pub fn shape_matches_bone(shape_name: &str, bone: &str) -> bool {
    let name = shape_name.trim().to_lowercase();
    if name.is_empty() {
        return true;
    }
    let want = bone.to_lowercase();
    name.starts_with(&want) || name.strip_prefix("tri ").is_some_and(|r| r.starts_with(&want))
}

pub const FP_BASE_MODEL: &str = "meshes/xbase_anim.1st.nif";
pub const TP_BASE_MODEL: &str = "meshes/xbase_anim.nif";
pub const MW_UNITS_PER_METER: f64 = 69.99125109;

/// The .kf a model names: the extension swapped only when it is exactly ".nif".
pub fn anim_source_name(model: &str) -> String {
    let p = model.to_lowercase();
    match p.strip_suffix(".nif") {
        Some(stem) => format!("{stem}.kf"),
        None => p,
    }
}

fn anim_sources_for(base_model: Option<&str>, skeleton_path: &str, exists: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut out = vec![];
    let base = base_model.map(anim_source_name);
    if let Some(b) = base.as_ref().filter(|b| exists(b)) {
        out.push(b.clone());
    }
    let own = anim_source_name(skeleton_path);
    if Some(&own) != base.as_ref() && exists(&own) {
        out.push(own);
    }
    out
}

/// updateNpcBase's source list in push order (the caller searches it in reverse); a werewolf has only its own.
pub fn fp_anim_sources(skeleton_path: &str, exists: &dyn Fn(&str) -> bool, werewolf: bool) -> Vec<String> {
    anim_sources_for((!werewolf).then_some(FP_BASE_MODEL), skeleton_path, exists)
}
pub fn tp_anim_sources(skeleton_path: &str, exists: &dyn Fn(&str) -> bool, werewolf: bool) -> Vec<String> {
    anim_sources_for((!werewolf).then_some(TP_BASE_MODEL), skeleton_path, exists)
}
/// A creature's: xbase_anim first for a bipedal one, then its own model's .kf.
pub fn creature_anim_sources(model_path: &str, exists: &dyn Fn(&str) -> bool, bipedal: bool) -> Vec<String> {
    anim_sources_for(bipedal.then_some(TP_BASE_MODEL), model_path, exists)
}

/// One animation source as the searches read it: its text keys, its tracks and the groups it names.
#[derive(Clone, Debug, Default)]
pub struct AnimSource {
    pub keys: Vec<ClipKey>,
    pub track_map: HashMap<String, Track>,
    pub group_set: HashSet<String>,
}

/// getTextKeyTime across every source, the last pushed first.
pub fn sources_key_time(sources: &[AnimSource], text_key: &str) -> f64 {
    for s in sources.iter().rev() {
        let t = get_text_key_time(&s.keys, text_key);
        if t >= 0.0 {
            return t;
        }
    }
    -1.0
}

/// One source's accum-root velocity for a group.
pub fn source_velocity_of(source: Option<&AnimSource>, group: &str) -> f64 {
    let Some(s) = source else { return 0.0 };
    match ACCUM_ROOT_NAMES.iter().find(|n| s.track_map.contains_key(**n)) {
        Some(acc) => anim_velocity(&s.keys, s.track_map.get(*acc), group),
        None => 0.0,
    }
}

/// getVelocity's two searches (animation.cpp:1267-1338).
pub fn sources_velocity(sources: &[AnimSource], group: &str) -> f64 {
    let Some(i) = (0..sources.len()).rev().find(|&i| {
        get_text_key_time(&sources[i].keys, &format!("{group}: start")) >= 0.0
            || get_text_key_time(&sources[i].keys, &format!("{group}: loop start")) >= 0.0
    }) else {
        return 0.0;
    };
    let mut velocity = source_velocity_of(Some(&sources[i]), group);
    let mut j = i as isize - 1;
    while (velocity.is_nan() || velocity <= 1.0) && j >= 0 {
        velocity = source_velocity_of(Some(&sources[j as usize]), group);
        j -= 1;
    }
    velocity
}

/// play()'s search: the last-pushed source whose keys give the group a valid range.
pub fn pick_anim_source(sources: &[AnimSource], group: &str, opts: &ClipOpts) -> Option<(usize, ClipState)> {
    (0..sources.len()).rev().find_map(|i| reset_clip(&sources[i].keys, group, opts).ok().map(|s| (i, s)))
}

pub fn any_source_has_group(sources: &[AnimSource], group: &str) -> bool {
    sources.iter().any(|s| s.group_set.contains(group))
}

/// The times an arm's reach is measured at: `per_clip` samples of every start/stop pair every source carries,
/// else 25 over the idle's own span.
pub fn clip_sweep_times(sources: &[&[ClipKey]], idle: Option<(f64, f64)>, per_clip: usize) -> Vec<f64> {
    let mut spans = vec![];
    for keys in sources {
        let mut starts: HashMap<String, f64> = HashMap::new();
        for k in keys.iter() {
            let n = k.text.to_lowercase();
            let Some(i) = n.rfind(": ") else { continue };
            let (group, word) = (&n[..i], &n[i + 2..]);
            if let Some(w) = word.strip_suffix("start") {
                starts.insert(format!("{group}|{w}"), k.time);
            } else if let Some(w) = word.strip_suffix("stop") {
                if let Some(&from) = starts.get(&format!("{group}|{w}")) {
                    if k.time > from {
                        spans.push((from, k.time));
                    }
                }
            }
        }
    }
    if spans.is_empty() {
        let a = idle.map_or(0.0, |s| s.0);
        let b = idle.map_or(a, |s| s.1);
        return (0..25).map(|i| a + ((b - a) * i as f64) / 24.0).collect();
    }
    let mut out = vec![];
    for (a, b) in spans {
        for i in 0..per_clip {
            out.push(a + ((b - a) * i as f64) / (per_clip as f64 - 1.0));
        }
    }
    out
}

/// trackBinding's answer: (matched bone and ref, unmatched tracks, untracked bones).
pub type TrackBinding = (Vec<(String, Ref)>, Vec<String>, Vec<String>);

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Channels {
    pub rotation: i64,
    pub translation: usize,
    pub scale: usize,
}

/// One bone's track as the clip report lists it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TrackRow {
    pub bone: String,
    pub channels: Channels,
    #[serde(rename = "rotationType")]
    pub rotation_type: u32,
    #[serde(rename = "translationType")]
    pub translation_type: u32,
    #[serde(rename = "startTime")]
    pub start_time: f32,
    #[serde(rename = "stopTime")]
    pub stop_time: f32,
    pub frequency: f32,
    pub phase: f32,
}

/// What a .kf carries for one group: its header, keys, groups, the clip law's state and the legacy parse, its tracks
/// (sorted by bone: the tracks are a map here) and, given a skeleton, which bones they drive.
#[derive(Clone, Debug)]
pub struct ClipReport {
    pub header: NifHeader,
    pub raw_keys: Vec<TextKey>,
    pub keys: Vec<ClipKey>,
    pub groups: Vec<String>,
    pub group: String,
    pub clip: Result<ClipState, String>,
    pub loop_stop_finite: bool,
    pub legacy: Option<AnimGroup>,
    pub tracks: Vec<TrackRow>,
    pub binding: Option<TrackBinding>,
    pub accum_root: Option<Ref>,
    pub track_map: HashMap<String, Track>,
}

pub fn clip_report(
    kf_bytes: &[u8],
    skeleton: Option<&Skeleton>,
    group: &str,
    opts: &ClipOpts,
) -> Result<ClipReport, String> {
    if kf_bytes.is_empty() {
        return Err("no animation file - the archive carries no first-person .kf".into());
    }
    let nif = parse_nif(kf_bytes)?;
    let raw_keys = collect_text_keys(&nif);
    let keys = normalize_text_keys(&raw_keys);
    let track_map = extract_tracks(&nif);
    let clip = reset_clip(&keys, group, opts);
    let legacy = parse_anim_groups(&raw_keys).into_iter().find(|(n, _)| n == group).map(|e| e.1);
    let mut tracks: Vec<TrackRow> = track_map
        .iter()
        .map(|(bone, t)| TrackRow {
            bone: bone.clone(),
            channels: Channels {
                rotation: if !t.rotation_keys.is_empty() {
                    t.rotation_keys.len() as i64
                } else if t.xyz_rotations.is_some() {
                    -1
                } else {
                    0
                },
                translation: t.translations.keys.len(),
                scale: t.scales.keys.len(),
            },
            rotation_type: t.rotation_type,
            translation_type: t.translations.kind,
            start_time: t.start_time,
            stop_time: t.stop_time,
            frequency: t.frequency,
            phase: t.phase,
        })
        .collect();
    tracks.sort_by(|a, b| a.bone.cmp(&b.bone));
    Ok(ClipReport {
        header: read_nif_header(kf_bytes),
        groups: clip_groups(&keys),
        group: group.into(),
        loop_stop_finite: clip.as_ref().is_ok_and(|c| c.loop_stop_time.is_finite()),
        clip,
        legacy,
        tracks,
        binding: skeleton.map(|s| track_binding(s, &track_map)),
        accum_root: skeleton.and_then(|s| accum_root_ref(s, &track_map)),
        raw_keys,
        keys,
        track_map,
    })
}
