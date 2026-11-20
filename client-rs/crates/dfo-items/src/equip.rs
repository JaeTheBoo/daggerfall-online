//! Equipping (`src/systems/equip.js`, `src/characters/equipTable.js`, `equipRules.js`): which hand or slot a piece
//! goes to, what it pushes out, the armour it adds per body part, and a class's forbidden gear.

use crate::armor::{is_shield_template, part, shield_parts, shield_value, NUMBER_BODY_PARTS};
use crate::item::Item;
use crate::js;
use crate::rri::ClassKind;
use crate::weapons::{
    w, weapon_skill_used, HAND_WRAPS_TEMPLATE, PISTOLET_TEMPLATE, THUNDERLOCK_TEMPLATE,
};
use crate::weapons::{
    SKILL_ARCHERY, SKILL_AXE, SKILL_BLUNT, SKILL_HAND_TO_HAND, SKILL_LONG_BLADE, SKILL_SHORT_BLADE,
};
use crate::ItemRules;

/// `EQUIP_SLOTS`: the 27 slots of the equip table, `NONE` for no slot.
pub mod slot {
    pub const NONE: i32 = -1;
    pub const AMULET0: i32 = 0;
    pub const AMULET1: i32 = 1;
    pub const BRACELET0: i32 = 2;
    pub const BRACELET1: i32 = 3;
    pub const RING0: i32 = 4;
    pub const RING1: i32 = 5;
    pub const BRACER0: i32 = 6;
    pub const BRACER1: i32 = 7;
    pub const MARK0: i32 = 8;
    pub const MARK1: i32 = 9;
    pub const CRYSTAL0: i32 = 10;
    pub const CRYSTAL1: i32 = 11;
    pub const HEAD: i32 = 12;
    pub const RIGHT_ARM: i32 = 13;
    pub const CLOAK1: i32 = 14;
    pub const LEFT_ARM: i32 = 15;
    pub const CLOAK2: i32 = 16;
    pub const CHEST_CLOTHES: i32 = 17;
    pub const CHEST_ARMOR: i32 = 18;
    pub const RIGHT_HAND: i32 = 19;
    pub const GLOVES: i32 = 20;
    pub const LEFT_HAND: i32 = 21;
    pub const UNKNOWN1: i32 = 22;
    pub const LEGS_ARMOR: i32 = 23;
    pub const LEGS_CLOTHES: i32 = 24;
    pub const UNKNOWN2: i32 = 25;
    pub const FEET: i32 = 26;
    /// The table's length.
    pub const COUNT: usize = 27;
}

/// `ITEM_HANDS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Hands {
    None = 0,
    RightOnly = 1,
    LeftOnly = 2,
    Either = 3,
    Both = 4,
}

/// `ITEM_GROUPS`: a group's number, as the equip table switches on it.
pub fn group_number(group: &str) -> Option<i32> {
    const NAMES: [&str; 29] = [
        "Drugs",
        "UselessItems1",
        "Armor",
        "Weapons",
        "MagicItems",
        "Artifacts",
        "MensClothing",
        "Books",
        "Furniture",
        "UselessItems2",
        "ReligiousItems",
        "Maps",
        "WomensClothing",
        "Paintings",
        "Gems",
        "PlantIngredients1",
        "PlantIngredients2",
        "CreatureIngredients1",
        "CreatureIngredients2",
        "CreatureIngredients3",
        "MiscellaneousIngredients1",
        "MetalIngredients",
        "MiscellaneousIngredients2",
        "Transportation",
        "Deeds",
        "Jewellery",
        "QuestItems",
        "MiscItems",
        "Currency",
    ];
    if group == "None" {
        return Some(-1);
    }
    NAMES.iter().position(|&n| n == group).map(|i| i as i32)
}

/// A slot rule (`SLOT_RULES`): one slot, or the first open of a pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    One(i32),
    Pair(i32, i32),
}

fn slot_rule(group: &str, template: i64) -> Option<Rule> {
    use slot::*;
    use Rule::*;
    Some(match (group, template) {
        ("Armor", 102) => One(CHEST_ARMOR),
        ("Armor", 103) => One(GLOVES),
        ("Armor", 104) => One(LEGS_ARMOR),
        ("Armor", 105) => One(LEFT_ARM),
        ("Armor", 106) => One(RIGHT_ARM),
        ("Armor", 107) => One(HEAD),
        ("Armor", 108) => One(FEET),
        ("Armor", 109..=112) => One(LEFT_HAND),
        ("Jewellery", 133 | 138 | 139) => Pair(AMULET0, AMULET1),
        ("Jewellery", 134) => Pair(BRACER0, BRACER1),
        ("Jewellery", 135) => Pair(RING0, RING1),
        ("Jewellery", 136) => Pair(BRACELET0, BRACELET1),
        ("Jewellery", 137) => Pair(MARK0, MARK1),
        ("MensClothing", 141..=146 | 157..=161 | 163..=173 | 176..=181) => One(CHEST_CLOTHES),
        ("MensClothing", 147..=150) => One(FEET),
        ("MensClothing", 151..=153 | 156 | 162 | 174 | 175) => One(LEGS_CLOTHES),
        ("MensClothing", 154 | 155) => Pair(CLOAK2, CLOAK1),
        ("WomensClothing", 182..=185 | 194..=198 | 200..=210 | 214..=216) => One(CHEST_CLOTHES),
        ("WomensClothing", 186..=189) => One(FEET),
        ("WomensClothing", 190 | 193 | 199 | 211..=213) => One(LEGS_CLOTHES),
        ("WomensClothing", 191 | 192) => Pair(CLOAK2, CLOAK1),
        _ => return None,
    })
}

/// `WEAPON_HANDS`: the classic weapons' hands, by template, whatever the item's group.
pub(crate) fn weapon_hands(template: i64) -> Option<Hands> {
    match template {
        113 | 114 | 116..=121 | 124 | 127 => Some(Hands::Either),
        115 | 122 | 123 | 125 | 126 | 128..=130 => Some(Hands::Both),
        _ => None,
    }
}

/// `EQUIP_DELAY_TIMES`: the pause a weapon or armour piece costs to put on, by its place in its group.
pub const EQUIP_DELAY_TIMES: [u32; 18] = [
    500, 700, 1200, 900, 900, 1800, 1600, 1700, 1700, 3000, 3400, 2000, 2200, 2000, 2200, 2000,
    4000, 5000,
];

/// `SLOT_BODY_PART`: an armour slot's body part.
pub fn body_part_for_slot(s: i32) -> i32 {
    match s {
        slot::HEAD => part::HEAD,
        slot::RIGHT_ARM => part::RIGHT_ARM,
        slot::LEFT_ARM => part::LEFT_ARM,
        slot::CHEST_ARMOR => part::CHEST,
        slot::GLOVES => part::HANDS,
        slot::LEGS_ARMOR => part::LEGS,
        slot::FEET => part::FEET,
        _ => -1,
    }
}

/// `slotForBodyPart(part)`.
pub fn slot_for_body_part(p: i32) -> i32 {
    (0..slot::COUNT as i32)
        .find(|&s| body_part_for_slot(s) == p && p >= 0)
        .unwrap_or(slot::NONE)
}

/// A class's gear limits (`DFCareer`): the bitfield of forbidden armours, shields and proficiencies, and the
/// forbidden materials.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Career {
    pub weapon_armor_shields_bitfield: u32,
    pub forbidden_materials_flags: u32,
}

/// `ARMOR_BITS_SHIFT`: where the armour bits sit in the career's bitfield.
pub const ARMOR_BITS_SHIFT: u32 = 6;

/// `isBrokenItem(item)`: its condition has run out.
pub fn is_broken_item(item: &Item) -> bool {
    item.has("currentCondition") && item.num_or_nan("currentCondition") < 1.0
}

/// `1 << x` as JS reads it.
fn shl1(x: f64) -> i32 {
    1i32.wrapping_shl(js::to_uint32(x) & 31)
}

impl ItemRules {
    /// `getItemHands(item)`: the hands a piece is held in. `bow_left_hand` is the setting
    /// `Enhancements.BowLeftHandWithSwitching` (off by default).
    pub fn item_hands(&self, item: &Item, bow_left_hand: bool) -> Hands {
        let g = item.group().and_then(group_number);
        let weapon = g == group_number("Weapons");
        if !weapon && g != group_number("Armor") {
            return Hands::None;
        }
        let i = item.template_index().and_then(js::index_of);
        if weapon {
            match i {
                Some(w::SHORT_BOW) | Some(w::LONG_BOW) => {
                    return if bow_left_hand {
                        Hands::LeftOnly
                    } else {
                        Hands::Both
                    }
                }
                Some(THUNDERLOCK_TEMPLATE) => return Hands::Both,
                Some(PISTOLET_TEMPLATE) | Some(HAND_WRAPS_TEMPLATE) => return Hands::Either,
                _ => {}
            }
        }
        if let Some(ClassKind::Weapon { .. }) =
            self.rri.class(item.template_index()).map(|c| c.kind)
        {
            return Hands::Either;
        }
        if let Some(h) = i.and_then(weapon_hands) {
            return h;
        }
        if is_shield_template(item.template_index()) {
            return Hands::LeftOnly;
        }
        Hands::None
    }

    /// `getEquipSlot(entity, item)` against the equip table `slots` (27 entries, `None` an open slot).
    pub fn equip_slot(&self, slots: &[Option<Item>], item: &Item, bow_left_hand: bool) -> i32 {
        let open = |s: i32| s != slot::NONE && slots.get(s as usize).is_some_and(|x| x.is_none());
        let first = |a: i32, b: i32| {
            if open(a) {
                a
            } else if open(b) {
                b
            } else {
                a
            }
        };
        let group = item.group().unwrap_or("");
        if group == "Armor" {
            if let Some(s) = self.rri.class(item.template_index()).and_then(|c| c.slot) {
                return s;
            }
        }
        let i = item.template_index().and_then(js::index_of);
        match group {
            "Gems" => first(slot::CRYSTAL0, slot::CRYSTAL1),
            "Jewellery" | "Armor" | "MensClothing" | "WomensClothing" => {
                match i.and_then(|i| slot_rule(group, i)) {
                    Some(Rule::One(s)) => s,
                    Some(Rule::Pair(a, b)) => first(a, b),
                    None => slot::NONE,
                }
            }
            "Weapons" => {
                let mine = self.item_hands(item, bow_left_hand);
                let right = slots
                    .get(slot::RIGHT_HAND as usize)
                    .and_then(|x| x.as_ref());
                if right.is_some_and(|r| self.item_hands(r, bow_left_hand) == Hands::Both)
                    && mine != Hands::LeftOnly
                {
                    return slot::RIGHT_HAND;
                }
                match mine {
                    Hands::RightOnly | Hands::Both => slot::RIGHT_HAND,
                    Hands::LeftOnly => slot::LEFT_HAND,
                    Hands::Either => first(slot::RIGHT_HAND, slot::LEFT_HAND),
                    Hands::None => slot::NONE,
                }
            }
            _ => slot::NONE,
        }
    }

    /// `wearableItem(item)`: it has a slot on an empty table.
    pub fn wearable(&self, item: &Item, bow_left_hand: bool) -> bool {
        let empty: Vec<Option<Item>> = vec![None; slot::COUNT];
        self.equip_slot(&empty, item, bow_left_hand) != slot::NONE
    }

    /// `mayHold(item, hand)`: whether a piece may be held in that hand.
    pub fn may_hold(&self, item: &Item, hand: i32, bow_left_hand: bool) -> bool {
        let h = self.item_hands(item, bow_left_hand);
        match hand {
            slot::LEFT_HAND => matches!(h, Hands::Either | Hands::LeftOnly),
            slot::RIGHT_HAND => matches!(h, Hands::Either | Hands::RightOnly | Hands::Both),
            _ => false,
        }
    }

    /// `wearLeavers(entity, item, slot)`: the slots emptied when a piece goes on at `at`.
    pub fn wear_leavers(
        &self,
        slots: &[Option<Item>],
        item: &Item,
        at: i32,
        bow_left_hand: bool,
    ) -> Vec<i32> {
        if at == slot::NONE {
            return Vec::new();
        }
        let mut out = Vec::new();
        if item.in_group("Weapons") && self.item_hands(item, bow_left_hand) == Hands::Both {
            out.extend([slot::LEFT_HAND, slot::RIGHT_HAND]);
        }
        if at == slot::LEFT_HAND {
            let right = slots
                .get(slot::RIGHT_HAND as usize)
                .and_then(|x| x.as_ref());
            if right.is_some_and(|r| self.item_hands(r, bow_left_hand) == Hands::Both) {
                out.push(slot::RIGHT_HAND);
            }
        }
        out.push(at);
        out
    }

    /// `equipDelayFor(item)`: the pause in milliseconds, `None` where the JS reads past its table (a fractional
    /// template index).
    pub fn equip_delay(&self, item: &Item) -> Option<u32> {
        let ti = item.template_index().unwrap_or(f64::NAN);
        let gi = match self.rri.class(item.template_index()).map(|c| c.kind) {
            Some(ClassKind::Weapon { group_index, .. }) => group_index as f64,
            _ if item.in_group("Weapons") => ti - 113.0,
            _ if item.in_group("Armor") => ti - 102.0,
            _ => -1.0,
        };
        if gi >= 0.0 && gi < EQUIP_DELAY_TIMES.len() as f64 {
            js::index_of(gi).map(|g| EQUIP_DELAY_TIMES[g as usize])
        } else {
            Some(0)
        }
    }

    fn armor_slot(&self, item: &Item) -> Option<i32> {
        if let Some(s) = self.rri.class(item.template_index()).and_then(|c| c.slot) {
            return Some(s);
        }
        match item
            .template_index()
            .and_then(js::index_of)
            .and_then(|i| slot_rule("Armor", i))
        {
            Some(Rule::One(s)) => Some(s),
            _ => None,
        }
    }

    /// `armorBodyParts(item)`: the body parts an armour piece covers.
    pub fn armor_body_parts(&self, item: &Item) -> Vec<i32> {
        if !item.in_group("Armor") {
            return Vec::new();
        }
        if is_shield_template(item.template_index()) {
            return shield_parts(item.template_index()).to_vec();
        }
        match self.armor_slot(item).map(body_part_for_slot) {
            Some(p) if p >= 0 => vec![p],
            _ => Vec::new(),
        }
    }

    /// `updateEquippedArmorValues(entity, item, equipping)`: the body parts' armour values (100 is bare; each
    /// point of armour takes 5 off) as a piece goes on or comes off.
    pub fn update_armor_values(
        &self,
        values: &mut [f64; NUMBER_BODY_PARTS],
        item: &Item,
        equipping: bool,
    ) {
        let footwear: Option<&[i64]> = match item.group() {
            Some("MensClothing") => Some(&[147, 148, 149]),
            Some("WomensClothing") => Some(&[186, 187, 188]),
            _ => None,
        };
        let ti = item.template_index().and_then(js::index_of);
        let is_footwear = footwear.is_some_and(|f| ti.is_some_and(|i| f.contains(&i)));
        if !item.in_group("Armor") && !is_footwear {
            return;
        }
        let sign = if equipping { -1.0 } else { 1.0 };
        if !is_shield_template(item.template_index()) {
            let p = match self.armor_slot(item) {
                Some(s) => body_part_for_slot(s),
                None if footwear.is_some() => part::FEET,
                None => return,
            };
            if p < 0 {
                return;
            }
            values[p as usize] += sign * crate::armor::item_armor_value(item, &self.rri) * 5.0;
        } else {
            let bonus = shield_value(item.template_index()).unwrap_or(0.0);
            for &p in shield_parts(item.template_index()) {
                values[p as usize] += sign * bonus * 5.0;
            }
        }
    }

    /// `weaponProficiencyFlag(item)`: the proficiency bit of the skill a weapon uses, -1 for none.
    pub fn weapon_proficiency_flag(&self, item: &Item) -> i32 {
        match weapon_skill_used(item.template_index(), &self.rri) {
            Some(SKILL_SHORT_BLADE) => 1,
            Some(SKILL_LONG_BLADE) => 2,
            Some(SKILL_HAND_TO_HAND) => 4,
            Some(SKILL_AXE) => 8,
            Some(SKILL_BLUNT) => 16,
            Some(SKILL_ARCHERY) => 32,
            _ => -1,
        }
    }

    /// `isForbiddenEquip(career, item)`: the class may not use the piece.
    pub fn is_forbidden_equip(&self, career: &Career, item: &Item) -> bool {
        let bits = career.weapon_armor_shields_bitfield;
        let armors = ((bits >> ARMOR_BITS_SHIFT) & 0x07) as i32;
        let shields = ((bits >> 9) & 0x0f) as i32;
        let proficiencies = (bits & 0x3f) as i32;
        let materials = career.forbidden_materials_flags as i32;
        let material = item.num_or_nan("material");
        if item.in_group("Armor") {
            let shield = is_shield_template(item.template_index());
            let ti = item.template_index().unwrap_or(f64::NAN);
            if shield && (shl1(ti - 109.0) & shields) != 0 {
                return true;
            }
            if !shield
                && (shl1((js::to_int32(self.rri.native_material(item)) >> 8) as f64) & armors) != 0
            {
                return true;
            }
            return (js::to_int32(material) >> 8) == 2
                && (shl1((js::to_int32(material) & 0xff) as f64) & materials) != 0;
        }
        if item.in_group("Weapons") {
            if (self.weapon_proficiency_flag(item) & proficiencies) != 0 {
                return true;
            }
            return (shl1(material) & materials) != 0;
        }
        false
    }
}
