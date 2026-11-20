//! Roleplay & Realism: Items, the parts the item rules ask (`src/systems/roleplayRealismItems/rriItems.js`,
//! `rriRealism.js`): its switches, its fourteen classes' virtuals (hands, slot, damage, armour, native material) and
//! its weapon balance tables. The client installs the mod at boot with every switch on.

use crate::armor::{ARMOR_CHAIN, ARMOR_CHAIN2, ARMOR_IRON, ARMOR_LEATHER};
use crate::item::Item;
use crate::weapons::{SKILL_AXE, SKILL_BLUNT};

/// The mod's switches (`modSetting('roleplay-realism-items', key)`); every module reads `enabled` too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rri {
    pub enabled: bool,
    pub bandaging: bool,
    pub weapon_balance: bool,
    pub new_weapons: bool,
    pub new_armor: bool,
}

impl Default for Rri {
    /// Every switch on, as the mod ships.
    fn default() -> Self {
        Rri {
            enabled: true,
            bandaging: true,
            weapon_balance: true,
            new_weapons: true,
            new_armor: true,
        }
    }
}

impl Rri {
    /// Every switch off.
    pub const OFF: Rri = Rri {
        enabled: false,
        bandaging: false,
        weapon_balance: false,
        new_weapons: false,
        new_armor: false,
    };

    /// `rriModule(key)`.
    pub fn module(&self, on: bool) -> bool {
        self.enabled && on
    }
}

/// The bandage (`BANDAGE_TEMPLATE`).
pub const BANDAGE_TEMPLATE: i64 = 249;

/// What kind of class a template's is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassKind {
    /// The Archer's Axe and the Light Flail: their own damage and skill, held in either hand.
    Weapon {
        group_index: i64,
        min: i64,
        max: i64,
        skill: i64,
    },
    /// The mail set (515-519): chain-mail armour values.
    Chain,
    /// The light set (520-526): leather, fur and brigandine.
    Light,
}

/// One class (`RRI_CLASSES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Class {
    pub index: i64,
    pub kind: ClassKind,
    /// The equip slot an armour class answers (the slot's `EQUIP_SLOTS` value).
    pub slot: Option<i32>,
}

use crate::equip::slot as s;

const fn weapon(index: i64, group_index: i64, min: i64, max: i64, skill: i64) -> Class {
    Class {
        index,
        kind: ClassKind::Weapon {
            group_index,
            min,
            max,
            skill,
        },
        slot: None,
    }
}
const fn armour(index: i64, kind: ClassKind, slot: i32) -> Class {
    Class {
        index,
        kind,
        slot: Some(slot),
    }
}

/// The fourteen classes.
pub const CLASSES: [Class; 14] = [
    weapon(513, 3, 2, 10, SKILL_AXE),
    weapon(514, 6, 3, 10, SKILL_BLUNT),
    armour(515, ClassKind::Chain, s::CHEST_ARMOR),
    armour(516, ClassKind::Chain, s::LEGS_ARMOR),
    armour(517, ClassKind::Chain, s::LEFT_ARM),
    armour(518, ClassKind::Chain, s::RIGHT_ARM),
    armour(519, ClassKind::Chain, s::FEET),
    armour(520, ClassKind::Light, s::CHEST_ARMOR),
    armour(521, ClassKind::Light, s::LEGS_ARMOR),
    armour(522, ClassKind::Light, s::HEAD),
    armour(523, ClassKind::Light, s::FEET),
    armour(524, ClassKind::Light, s::GLOVES),
    armour(525, ClassKind::Light, s::LEFT_ARM),
    armour(526, ClassKind::Light, s::RIGHT_ARM),
];

impl Rri {
    /// `customItemClass(templateIndex)`: the template's class while its module is on.
    pub fn class(&self, template_index: Option<f64>) -> Option<&'static Class> {
        let i = template_index.and_then(crate::js::index_of)?;
        let c = CLASSES.iter().find(|c| c.index == i)?;
        let on = match c.kind {
            ClassKind::Weapon { .. } => self.new_weapons,
            _ => self.new_armor,
        };
        self.module(on).then_some(c)
    }

    /// `rriNativeMaterialValue(item)`: the class's native material, else the item's own.
    pub fn native_material(&self, item: &Item) -> f64 {
        let raw = item.num_or("material", ARMOR_LEATHER as f64);
        match self.class(item.template_index()).map(|c| c.kind) {
            Some(ClassKind::Chain) if raw >= ARMOR_IRON as f64 => raw - 0x0100 as f64,
            Some(ClassKind::Light) if raw >= ARMOR_IRON as f64 => raw - 0x0200 as f64,
            Some(ClassKind::Chain) | Some(ClassKind::Light) => raw,
            _ => item.num_or("material", 0.0),
        }
    }

    /// The class's `materialArmorValue`, or `None` for a classic item.
    pub fn armor_value(&self, item: &Item) -> Option<f64> {
        let raw = item.num_or("material", ARMOR_LEATHER as f64);
        match self.class(item.template_index())?.kind {
            ClassKind::Chain => Some(chainmail_material_armor_value(raw)),
            ClassKind::Light => {
                let message = item.num_or("message", 0.0);
                Some(leather_material_armor_value(raw, message))
            }
            ClassKind::Weapon { .. } => None,
        }
    }

    /// `rriWeaponMinDamage` / `rriWeaponMaxDamage`: the balance table's answer while the module is on (0 for a
    /// weapon it does not list), `None` for Daggerfall's turn.
    pub fn weapon_damage(&self, template_index: Option<f64>, max: bool) -> Option<i64> {
        if !self.module(self.weapon_balance) {
            return None;
        }
        let i = template_index.and_then(crate::js::index_of).unwrap_or(-1);
        let table: &[(&[i64], i64)] = if max { &RRI_MAX } else { &RRI_MIN };
        Some(
            table
                .iter()
                .find(|(ws, _)| ws.contains(&i))
                .map_or(0, |&(_, v)| v),
        )
    }

    /// `isRriStackable`: the bandage stacks under the bandaging module.
    pub fn stacks(&self, item: &Item) -> bool {
        self.module(self.bandaging) && item.is("UselessItems2", BANDAGE_TEMPLATE)
    }
}

const RRI_MIN: [(&[i64], i64); 5] = [
    (&[113, 114, 117, 119, 121, 123], 1),
    (&[116, 118, 120, 122], 2),
    (&[127, 128, 115], 3),
    (&[124, 125, 126], 4),
    (&[129, 130], 5),
];
const RRI_MAX: [(&[i64], i64); 13] = [
    (&[113], 6),
    (&[114], 7),
    (&[116, 115], 8),
    (&[117], 10),
    (&[124], 12),
    (&[127], 13),
    (&[118, 119], 14),
    (&[120], 15),
    (&[121, 125], 16),
    (&[129], 17),
    (&[123, 128, 126], 18),
    (&[130], 19),
    (&[122], 19),
];

/// `leatherMaterialArmorValue(material, message)`: leather, fur and brigandine.
pub fn leather_material_armor_value(material: f64, message: f64) -> f64 {
    match material as i64 {
        _ if material.fract() != 0.0 => 0.0,
        ARMOR_LEATHER => {
            if message == 0.0 {
                3.0
            } else {
                5.0
            }
        }
        ARMOR_CHAIN | ARMOR_CHAIN2 => 6.0,
        0x200 => 5.0,
        0x201 | 0x202 => 7.0,
        0x203 => 8.0,
        0x204 => 9.0,
        0x205 | 0x206 => 11.0,
        0x207 => 12.0,
        0x208 => 13.0,
        0x209 => 14.0,
        _ => 0.0,
    }
}

/// `chainmailMaterialArmorValue(material)`.
pub fn chainmail_material_armor_value(material: f64) -> f64 {
    match material as i64 {
        _ if material.fract() != 0.0 => 0.0,
        ARMOR_LEATHER => 3.0,
        ARMOR_CHAIN | ARMOR_CHAIN2 => 5.0,
        0x200 => 6.0,
        0x201 | 0x202 => 8.0,
        0x203 => 9.0,
        0x204 => 11.0,
        0x205 | 0x206 => 13.0,
        0x207 => 15.0,
        0x208 => 17.0,
        0x209 => 18.0,
        _ => 0.0,
    }
}
