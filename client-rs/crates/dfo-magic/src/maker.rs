//! The spell maker's limits and its record builder, from `src/systems/spell/spellMaker.js` (DFU
//! DaggerfallSpellMakerWindow and DaggerfallEffectSettingsEditorWindow) and `src/systems/spell/madeSpell.js` (whether
//! the maker could have made a spell, and a spell held to its limits).
//!
//! The maker's effect list (names, groups, which components each supports, which are craftable) is the JS's
//! SPELL_MAKER_EFFECTS, kept as `data/maker-effects.json` and checked against the JS by the conformance test.

use crate::cost::{effect_cost, Cost};
use crate::record::{SpellEffect, SpellRecord, SETTING_KEYS};
use serde::Deserialize;
use std::sync::OnceLock;

/// The target bits (TargetTypes), in the order the window cycles them: a classic range index is its bit's position.
pub const TARGET_FLAGS_ALL: u8 = 31;
pub const TARGET_FLAGS_SELF: u8 = 1;
pub const TARGET_FLAGS_OTHER: u8 = 30;
/// The element bits (ElementTypes): Fire 1, Cold 2, Poison 4, Shock 8, Magic 16.
pub const ELEMENT_FLAGS_ALL: u8 = 31;
pub const ELEMENT_FLAGS_MAGIC_ONLY: u8 = 16;
/// What the window snaps back to with no effect chosen: Caster Only and Magic.
pub const DEFAULT_TARGET_INDEX: u8 = 0;
pub const DEFAULT_ELEMENT_INDEX: u8 = 4;

pub const MAX_EFFECTS_PER_SPELL: usize = 3;
pub const DEFAULT_SPELL_ICON: f64 = 1.0;
pub const SPELL_ICON_COUNT: f64 = 69.0;
pub const MAX_SPELL_NAME: usize = 31;
/// A book entry's new name may run to this (src/net/realm/actKinds.js SPELL_RENAME_MAX).
pub const SPELL_RENAME_MAX: usize = 64;
/// A crafted Spell Absorption's chance stops here, not at 100.
pub const SPELL_ABSORPTION_KEY: (i64, i64) = (20, 255);
pub const SPELL_ABSORPTION_CHANCE_BASE_MAX: f64 = 50.0;
/// Every ready-made band's index stands at this or below; a made spell's never does.
pub const READY_MADE_INDEX_CEILING: f64 = -45000.0;
/// The highest index SPELLS.STD gives a record (one byte).
const STOCK_INDEX_MAX: f64 = 255.0;

/// The refusal texts' ids (TEXT.RSC) and the maker's own no-effects line.
pub const SPELLMAKER_NOT_ENOUGH_GOLD_ID: u32 = 1702;
pub const NO_SPELLBOOK_ID: u32 = 1703;
pub const MUST_CHOOSE_NAME_ID: u32 = 1704;
pub const SPELL_INSCRIBED_ID: u32 = 1705;
pub const NO_EFFECTS_TEXT: &str = "You must add at least one effect to this spell.";
/// MiscItems Spellbook.
pub const SPELLBOOK_TEMPLATE_INDEX: f64 = 132.0;

const SELF_TARGET_KEYS: [(i64, i64); 17] = [
    (2, 255),
    (6, 0),
    (6, 1),
    (6, 2),
    (14, 255),
    (15, 255),
    (16, 255),
    (17, 255),
    (25, 255),
    (29, 255),
    (39, 0),
    (39, 1),
    (39, 2),
    (40, 255),
    (43, 255),
    (44, 255),
    (46, 255),
];

/// `MAGIC_ONLY_KEYS` (src/systems/effects.js): the effects whose AllowedElements is Magic alone.
pub fn magic_only(kind: i64, sub: i64) -> bool {
    match kind {
        2 | 14..=18 | 20..=22 | 25..=31 | 35 | 40 | 43 | 44 | 46 => sub == 255,
        3 | 6 | 39 => (0..=2).contains(&sub),
        8 => (0..=4).contains(&sub),
        9 => (0..=7).contains(&sub),
        10 | 11 => (0..=9).contains(&sub),
        13 | 23 | 24 => (0..=1).contains(&sub),
        33 => (0..=3).contains(&sub),
        _ => false,
    }
}

/// `allowedTargetsOf(type, subType)`.
pub fn allowed_targets_of(kind: i64, sub: i64) -> u8 {
    if SELF_TARGET_KEYS.contains(&(kind, sub)) {
        return TARGET_FLAGS_SELF;
    }
    let other = match kind {
        0 | 5 | 12 | 34 => sub == 255,
        1 | 4 => (0..=2).contains(&sub),
        7 => (0..=7).contains(&sub),
        11 => (0..=9).contains(&sub),
        33 => (0..=3).contains(&sub),
        _ => false,
    };
    if other {
        TARGET_FLAGS_OTHER
    } else {
        TARGET_FLAGS_ALL
    }
}

/// `allowedElementsOf(type, subType)`.
pub fn allowed_elements_of(kind: i64, sub: i64) -> u8 {
    if magic_only(kind, sub) {
        ELEMENT_FLAGS_MAGIC_ONLY
    } else {
        ELEMENT_FLAGS_ALL
    }
}

/// A classic index's bit.
pub fn flag_of_index(i: u8) -> u8 {
    1u8.checked_shl(u32::from(i)).unwrap_or(0)
}

/// What the window allows with these effects chosen. `forced`: no effect is chosen, so the window snaps the
/// selection back to Caster Only and Magic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed {
    pub targets: u8,
    pub elements: u8,
    pub forced: bool,
}

/// `updateAllowedButtons`: each slot's `(type, subType)`, None for an empty slot. Targets narrow (intersection),
/// elements widen from Magic (union).
pub fn update_allowed_buttons(slots: &[Option<(i64, i64)>]) -> Allowed {
    let used: Vec<(i64, i64)> = slots.iter().flatten().copied().collect();
    if used.is_empty() {
        return Allowed { targets: TARGET_FLAGS_ALL, elements: ELEMENT_FLAGS_MAGIC_ONLY, forced: true };
    }
    let mut targets = TARGET_FLAGS_ALL;
    let mut elements = ELEMENT_FLAGS_MAGIC_ONLY;
    for (t, s) in used {
        targets &= allowed_targets_of(t, s);
        elements |= allowed_elements_of(t, s);
    }
    Allowed { targets, elements, forced: false }
}

/// `firstAllowedIndex`: the lowest set bit's index, or None when nothing is allowed.
pub fn first_allowed_index(flags: u8) -> Option<u8> {
    (0..5).find(|&i| flags & flag_of_index(i) != 0)
}

/// `enforceSelected`: only an illegal selection moves, to the first allowed.
pub fn enforce_selected(index: u8, flags: u8) -> u8 {
    if flags & flag_of_index(index) != 0 {
        return index;
    }
    first_allowed_index(flags).unwrap_or(index)
}

/// `cycleAllowed`: one step of the window's row (`forward` +1, else -1), stepping over disallowed values.
pub fn cycle_allowed(index: u8, forward: bool, flags: u8) -> u8 {
    if flags & flags.wrapping_sub(1) == 0 {
        return first_allowed_index(flags).unwrap_or(index);
    }
    let mut i = index;
    for _ in 0..5 {
        i = if forward { (i % 5 + 1) % 5 } else { (i % 5 + 4) % 5 };
        if flags & flag_of_index(i) != 0 {
            return i;
        }
    }
    index
}

/// `SPINNER_RANGES[field]`, inclusive. None for no such field.
pub fn spinner_base_range(field: &str) -> Option<(f64, f64)> {
    Some(match field {
        "durationBase" | "durationMod" => (1.0, 60.0),
        "durationPerLevel" | "chancePerLevel" | "magnitudePerLevel" => (1.0, 20.0),
        "chanceBase" | "chanceMod" | "magnitudeBaseLow" | "magnitudeBaseHigh" | "magnitudeLevelBase"
        | "magnitudeLevelHigh" => (1.0, 100.0),
        _ => return None,
    })
}

/// `spinnerRange(field, effectKey)`: a crafted Spell Absorption's chance stops at 50.
pub fn spinner_range(field: &str, effect_key: Option<(i64, i64)>) -> Option<(f64, f64)> {
    let r = spinner_base_range(field)?;
    if field == "chanceBase" && effect_key == Some(SPELL_ABSORPTION_KEY) {
        return Some((r.0, SPELL_ABSORPTION_CHANCE_BASE_MAX));
    }
    Some(r)
}

/// `clampSetting`: the value truncated into its spinner's range; a field with no spinner keeps the value.
pub fn clamp_setting(field: &str, v: f64, effect_key: Option<(i64, i64)>) -> f64 {
    match spinner_range(field, effect_key) {
        Some((lo, hi)) => dfo_sheet::js::max(lo, dfo_sheet::js::min(hi, v.trunc())),
        None => v,
    }
}

/// An effect's eleven settings, as the editor holds them.
pub type Settings = SpellEffect;

/// `blankEffectSettings`: every spinner at 1.
pub fn blank_effect_settings() -> Settings {
    let mut s = SpellEffect::empty();
    for k in SETTING_KEYS {
        s.set_setting(k, 1.0);
    }
    s
}

/// `applyPairRules`: raising a minimum drags its maximum up, lowering a maximum drags its minimum down, for the base
/// pair and the plus pair.
pub fn apply_pair_rules(s: &mut Settings, changed: &str) {
    match changed {
        "magnitudeBaseLow" if s.magnitude_base_low > s.magnitude_base_high => {
            s.magnitude_base_high = s.magnitude_base_low
        }
        "magnitudeBaseHigh" if s.magnitude_base_high < s.magnitude_base_low => {
            s.magnitude_base_low = s.magnitude_base_high
        }
        "magnitudeLevelBase" if s.magnitude_level_base > s.magnitude_level_high => {
            s.magnitude_level_high = s.magnitude_level_base
        }
        "magnitudeLevelHigh" if s.magnitude_level_high < s.magnitude_level_base => {
            s.magnitude_level_base = s.magnitude_level_high
        }
        _ => {}
    }
}

/// `stepSetting`: one spinner step, clamped, then the pair rule. An unknown field changes nothing.
pub fn step_setting(s: &Settings, field: &str, delta: f64, effect_key: Option<(i64, i64)>) -> Settings {
    let mut next = s.clone();
    if let Some(v) = s.setting(field) {
        next.set_setting(field, clamp_setting(field, v + delta, effect_key));
        apply_pair_rules(&mut next, field);
    }
    next
}

/// `setSetting`: a typed value, clamped to its spinner, then the pair rule. `value` is `Number(typed)`.
pub fn set_setting(s: &Settings, field: &str, value: f64, effect_key: Option<(i64, i64)>) -> Settings {
    let mut next = s.clone();
    if s.setting(field).is_some() {
        next.set_setting(field, clamp_setting(field, value, effect_key));
        apply_pair_rules(&mut next, field);
    }
    next
}

/// Whether this index is a ready-made band's (a whole number at the ceiling or below).
pub fn is_ready_made_spell_index(i: f64) -> bool {
    i.is_finite() && i.fract() == 0.0 && i <= READY_MADE_INDEX_CEILING
}

/// `Number.isSafeInteger`.
fn safe_integer(x: f64) -> bool {
    dfo_sheet::js::is_safe_integer(x)
}

/// `lastMadeIndexOf`: a made spell's own index (below 0, above the ready-made bands), else 0.
pub fn last_made_index_of(i: f64) -> f64 {
    if safe_integer(i) && i < 0.0 && !is_ready_made_spell_index(i) {
        i
    } else {
        0.0
    }
}

/// The index mint: made spells take -1, -2, ... below every loaded one. The caller owns it (one per character).
#[derive(Clone, Debug, PartialEq)]
pub struct CustomIndexMint {
    next: f64,
}

impl Default for CustomIndexMint {
    fn default() -> Self {
        CustomIndexMint { next: -1.0 }
    }
}

impl CustomIndexMint {
    /// `mintCustomSpellIndex`.
    pub fn mint(&mut self) -> f64 {
        let i = self.next;
        self.next -= 1.0;
        i
    }

    /// `seedCustomSpellIndex`: step past every loaded made spell's index.
    pub fn seed<'a>(&mut self, spells: impl IntoIterator<Item = &'a SpellRecord>) {
        for sp in spells {
            if !sp.index.is_nan() && !is_ready_made_spell_index(sp.index) && sp.index <= self.next {
                self.next = sp.index - 1.0;
            }
        }
    }
}

/// One of the window's three slots: the chosen effect and its settings (unset fields start at 1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub kind: Option<f64>,
    /// None reads as -1.
    pub sub_type: Option<f64>,
    /// Each setting the slot names; the rest are 1.
    pub settings: Vec<(String, f64)>,
}

impl Slot {
    fn used(&self) -> Option<f64> {
        self.kind.filter(|t| t.is_nan() || *t >= 0.0)
    }

    fn effect(&self, kind: f64) -> SpellEffect {
        let mut st = blank_effect_settings();
        for (k, v) in &self.settings {
            st.set_setting(k, *v);
        }
        st.kind = kind;
        st.sub_type = self.sub_type.unwrap_or(-1.0);
        st
    }
}

/// `buildCustomSpell`: the slots compacted into a three-effect record (a crafted Spell Absorption's chance held at 50),
/// the icon wrapped into the icon count, and `index` the save's own or the mint's next.
pub fn build_custom_spell(
    slots: &[Option<Slot>],
    range_type: f64,
    element: f64,
    name: &str,
    icon: f64,
    index: Option<f64>,
    mint: &mut CustomIndexMint,
) -> SpellRecord {
    let mut effects = Vec::new();
    for s in slots.iter().flatten() {
        let Some(kind) = s.used() else { continue };
        let mut e = s.effect(kind);
        let absorption = kind == 20.0 && s.sub_type.unwrap_or(-1.0) == 255.0;
        if absorption && e.chance_base > SPELL_ABSORPTION_CHANCE_BASE_MAX {
            e.chance_base = SPELL_ABSORPTION_CHANCE_BASE_MAX;
        }
        effects.push(e);
        if effects.len() >= MAX_EFFECTS_PER_SPELL {
            break;
        }
    }
    while effects.len() < MAX_EFFECTS_PER_SPELL {
        effects.push(SpellEffect::empty());
    }
    SpellRecord {
        effects,
        element,
        range_type,
        name: name.to_string(),
        icon: ((icon % SPELL_ICON_COUNT) + SPELL_ICON_COUNT) % SPELL_ICON_COUNT,
        cost: 0.0,
        index: index.unwrap_or_else(|| mint.mint()),
        custom: true,
        ..SpellRecord::default()
    }
}

/// `editedEffectCost`: the settings editor's own label - one effect's cost, no range multiplier and no floor.
pub fn edited_effect_cost(slot: Option<&Slot>, skill_of: &dyn Fn(usize) -> f64, online: bool) -> Cost {
    match slot.and_then(|s| s.used().map(|k| s.effect(k))) {
        Some(e) => effect_cost(&e, skill_of, online),
        None => Cost::default(),
    }
}

/// `hasSpellbook`: any item of MiscItems' Spellbook template; each item as `(group, templateIndex)`.
pub fn has_spellbook<'a>(items: impl IntoIterator<Item = (&'a str, f64)>) -> bool {
    items.into_iter().any(|(g, t)| g == "MiscItems" && t == SPELLBOOK_TEMPLATE_INDEX)
}

/// The Buy ladder's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    Ok,
    /// Refused with a TEXT.RSC record.
    Refused(u32),
    /// Refused with [`NO_EFFECTS_TEXT`].
    NoEffects,
}

/// `validateSpellPurchase`, in DFU's order: the spellbook, the effects, the gold (`total_gold` is coins plus letters
/// of credit), then the name. `slots` holds each slot's effect type, None for an empty slot.
pub fn validate_spell_purchase(
    has_book: bool,
    slots: &[Option<f64>],
    total_gold: f64,
    gold_cost: f64,
    name: Option<&str>,
) -> Purchase {
    if !has_book {
        return Purchase::Refused(NO_SPELLBOOK_ID);
    }
    if !slots.iter().flatten().any(|t| *t >= 0.0) {
        return Purchase::NoEffects;
    }
    if total_gold < gold_cost {
        return Purchase::Refused(SPELLMAKER_NOT_ENOUGH_GOLD_ID);
    }
    if name.is_none_or(|n| n.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}').is_empty()) {
        return Purchase::Refused(MUST_CHOOSE_NAME_ID);
    }
    Purchase::Ok
}

/// `soldInShops`: a record whose name starts with '!' is one of the file's internal spells.
pub fn sold_in_shops(spell: Option<&SpellRecord>) -> bool {
    spell.is_some_and(|s| !s.name.starts_with('!'))
}

/// One row of the maker's effect list (src/systems/spell/spellEffects.js SPELL_MAKER_EFFECTS).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct MakerEffect {
    pub key: String,
    #[serde(rename = "type")]
    pub kind: i64,
    #[serde(rename = "subType")]
    pub sub_type: i64,
    pub group: String,
    pub subgroup: String,
    pub name: String,
    pub duration: bool,
    pub chance: bool,
    pub magnitude: bool,
    pub ported: bool,
    pub craftable: bool,
}

/// The maker's effect list, in the JS's order.
pub fn maker_effects() -> &'static [MakerEffect] {
    static LIST: OnceLock<Vec<MakerEffect>> = OnceLock::new();
    LIST.get_or_init(|| serde_json::from_str(include_str!("../data/maker-effects.json")).unwrap_or_default())
}

fn offered(key: (i64, i64)) -> bool {
    maker_effects().iter().any(|e| e.craftable && (e.kind, e.sub_type) == key)
}

/// `madeEffectKey`: `type & 0xff, subType & 0xff`.
pub fn made_effect_key(e: &SpellEffect) -> (i64, i64) {
    let b = |x: f64| i64::from(dfo_sheet::js::to_int32(x) & 0xff);
    (b(e.kind), b(e.sub_type))
}

/// `whatItDoes`: the range, the element and each real effect's numbers, as text.
pub fn what_it_does(spell: &SpellRecord) -> String {
    use dfo_sheet::js::number_to_string as s;
    let mut out = format!("{};{}", s(spell.range_type), s(spell.element));
    for e in spell.real_effects() {
        let mut nums = vec![s(e.kind), s(e.sub_type)];
        // a missing field (NaN here) joins as nothing, as the JS's undefined does
        nums.extend(SETTING_KEYS.iter().map(|k| e.setting(k).filter(|v| !v.is_nan()).map_or_else(String::new, s)));
        out.push('|');
        out.push_str(&nums.join(","));
    }
    out
}

fn five_way(n: f64) -> bool {
    safe_integer(n) && (0.0..=4.0).contains(&n)
}

fn allowed_by(spell: &SpellRecord, targets: u8, elements: u8) -> bool {
    // `1 << x` as the JS shifts: the count is ToInt32(x) & 31, so 1.5 reads bit 1 and -1 bit 31
    let bit = |x: f64| 1u32 << ((dfo_sheet::js::to_int32(x) as u32) & 31);
    (targets == 0 || u32::from(targets) & bit(spell.range_type) != 0) && u32::from(elements) & bit(spell.element) != 0
}

/// `madeByMaker`: one to three effects the maker offers, each number whole from 0 to its spinner's most, and a range
/// and element its effects allow.
pub fn made_by_maker(spell: &SpellRecord) -> bool {
    let used: Vec<&SpellEffect> = spell.real_effects().collect();
    if used.is_empty() || used.len() > MAX_EFFECTS_PER_SPELL || !five_way(spell.range_type) || !five_way(spell.element)
    {
        return false;
    }
    let mut targets = TARGET_FLAGS_ALL;
    let mut elements = ELEMENT_FLAGS_MAGIC_ONLY;
    for e in used {
        if !safe_integer(e.kind) || !safe_integer(e.sub_type) {
            return false;
        }
        let key = made_effect_key(e);
        if !offered(key) {
            return false;
        }
        let in_range = SETTING_KEYS.iter().all(|k| {
            let v = e.setting(k).unwrap_or(f64::NAN);
            safe_integer(v) && v >= 0.0 && spinner_range(k, Some(key)).is_some_and(|r| v <= r.1)
        });
        if !in_range {
            return false;
        }
        targets &= allowed_targets_of(key.0, key.1);
        elements |= allowed_elements_of(key.0, key.1);
    }
    allowed_by(spell, targets, elements)
}

/// `spellNameOk(v, most)`: 1 to `most` UTF-16 units, no control character.
pub fn spell_name_ok(v: &str, most: usize) -> bool {
    let len = v.encode_utf16().count();
    len >= 1 && len <= most && !v.chars().any(|c| (c as u32) < 0x20 || c as u32 == 0x7f)
}

/// `iconOk`: a whole icon index the pickers show.
pub fn icon_ok(v: f64) -> bool {
    safe_integer(v) && (0.0..=SPELL_ICON_COUNT - 1.0).contains(&v)
}

/// A made spell as the JS reads it from a save or a wire: its name may be no string, its no-icon mark any value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MadeInput {
    pub spell: SpellRecord,
    /// The name when it is a string.
    pub name: Option<String>,
    /// `noIcon` when it is a boolean.
    pub no_icon: Option<bool>,
}

/// A made spell held to the maker's limits ([`made_spell_held`]); `no_icon` rides along when it was a boolean.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub spell: SpellRecord,
    pub no_icon: Option<bool>,
}

/// `madeSpellHeld`: each number truncated into 0..its spinner's most, the range and element ones its effects allow,
/// the name kept when it is 1 to 64 characters, the icon when the pickers show it, the index when it is a made
/// spell's own. None for a spell the maker could not make.
pub fn made_spell_held(input: &MadeInput) -> Option<Held> {
    let spell = &input.spell;
    let used: Vec<&SpellEffect> = spell.real_effects().collect();
    if used.len() > MAX_EFFECTS_PER_SPELL {
        return None;
    }
    let mut targets = TARGET_FLAGS_ALL;
    let mut elements = ELEMENT_FLAGS_MAGIC_ONLY;
    let mut effects = Vec::new();
    for e in used {
        let key = made_effect_key(e);
        if !offered(key) {
            return None;
        }
        targets &= allowed_targets_of(key.0, key.1);
        elements |= allowed_elements_of(key.0, key.1);
        let mut held = SpellEffect { kind: e.kind, sub_type: e.sub_type, ..SpellEffect::default() };
        for k in SETTING_KEYS {
            let most = spinner_range(k, Some(key)).map_or(f64::NAN, |r| r.1);
            let v = e.setting(k).unwrap_or(f64::NAN).trunc();
            held.set_setting(k, dfo_sheet::js::max(0.0, dfo_sheet::js::min(most, v)));
        }
        effects.push(held);
    }
    if !allowed_by(spell, targets, elements) {
        return None;
    }
    while effects.len() < MAX_EFFECTS_PER_SPELL {
        effects.push(SpellEffect::empty());
    }
    let own_index = safe_integer(spell.index)
        && if spell.index < 0.0 { !is_ready_made_spell_index(spell.index) } else { spell.index > STOCK_INDEX_MAX };
    Some(Held {
        spell: SpellRecord {
            effects,
            element: spell.element,
            range_type: spell.range_type,
            name: input.name.clone().filter(|n| spell_name_ok(n, SPELL_RENAME_MAX)).unwrap_or_default(),
            icon: if icon_ok(spell.icon) { spell.icon } else { DEFAULT_SPELL_ICON },
            cost: 0.0,
            index: if own_index { spell.index } else { -1.0 },
            custom: true,
            ..SpellRecord::default()
        },
        no_icon: input.no_icon,
    })
}
