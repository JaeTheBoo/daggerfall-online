//! Which animation set a held item swings, and its art: src/combat/fpsWeapon.js's WEAPON_TYPES, weaponTypeForItem
//! (DFU's ConvertItemToAPIWeaponType with the port's own guns and hand wraps), plainWeaponType, the guns' tables,
//! and frameToColor32's metal dye over a WEAPON*.CIF frame. The classic tables and the placement are dfo-render's
//! `fp_weapon`; this module names the port's extra types around them.
use dfo_assets::palette::DfPalette;
use dfo_render::fp_weapon::{weapon_anims, Align, WeaponAnim, WeaponType};
use dfo_ui::paperdoll::{apply_dye_to_index, DyeTarget, DYE_UNCHANGED, MATERIAL_DYES};

/// WEAPON_TYPES: DFU's WeaponTypes, then the port's two guns past its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    None,
    /// A classic set with WEAPON*.CIF art.
    Cif(WeaponType),
    Thunderlock,
    ThunderlockMagic,
    Pistolet,
    PistoletMagic,
}

const CIF_TYPES: [WeaponType; 17] = {
    use WeaponType::*;
    [
        LongBlade,
        LongBladeMagic,
        Staff,
        StaffMagic,
        Dagger,
        DaggerMagic,
        Mace,
        MaceMagic,
        Flail,
        FlailMagic,
        Warhammer,
        WarhammerMagic,
        Battleaxe,
        BattleaxeMagic,
        Bow,
        Melee,
        Werecreature,
    ]
};

impl Kind {
    /// The JS's number for the type (-1 for None).
    pub fn id(self) -> i32 {
        match self {
            Kind::None => -1,
            Kind::Cif(t) => t as i32,
            Kind::Thunderlock => 17,
            Kind::ThunderlockMagic => 18,
            Kind::Pistolet => 19,
            Kind::PistoletMagic => 20,
        }
    }

    /// The type a JS number names.
    pub fn from_id(id: i32) -> Option<Kind> {
        match id {
            -1 => Some(Kind::None),
            0..=16 => Some(Kind::Cif(CIF_TYPES[id as usize])),
            17 => Some(Kind::Thunderlock),
            18 => Some(Kind::ThunderlockMagic),
            19 => Some(Kind::Pistolet),
            20 => Some(Kind::PistoletMagic),
            _ => None,
        }
    }

    /// Every type but None, in id order.
    pub fn all() -> impl Iterator<Item = Kind> {
        (0..=20).filter_map(Kind::from_id)
    }

    /// isGunType.
    pub fn is_gun(self) -> bool {
        matches!(self, Kind::Thunderlock | Kind::ThunderlockMagic | Kind::Pistolet | Kind::PistoletMagic)
    }

    /// GetWeaponFilename; the guns and None have no CIF.
    pub fn file_name(self) -> Option<&'static str> {
        match self {
            Kind::Cif(t) => Some(t.file_name()),
            _ => None,
        }
    }

    /// The machine's FPSWeapon gate: bare hands or claws.
    pub fn is_unarmed(self) -> bool {
        matches!(self, Kind::Cif(WeaponType::Melee | WeaponType::Werecreature))
    }

    pub fn is_bow(self) -> bool {
        self == Kind::Cif(WeaponType::Bow)
    }
}

/// The guns' strips: frames a pull plays (combat/gun/thunderlockStrip.js, pistolStrip.js).
pub const THUNDERLOCK_STRIP_FRAMES: u16 = 7;
pub const PISTOL_STRIP_FRAMES: u16 = 6;

const fn gun_row(record: u16, n: u16) -> WeaponAnim {
    WeaponAnim { record, num_frames: n, fps: 10.0, align: Align::Right, offset: 0.0 }
}
/// gunAnims(n): the idle on record 0, every strike direction the same `n` fire frames on record 1.
const fn gun_anims(n: u16) -> [WeaponAnim; 7] {
    let f = gun_row(1, n);
    [gun_row(0, 1), f, f, f, f, f, f]
}
const THUNDERLOCK_ANIMS: [WeaponAnim; 7] = gun_anims(THUNDERLOCK_STRIP_FRAMES);
const PISTOLET_ANIMS: [WeaponAnim; 7] = gun_anims(PISTOL_STRIP_FRAMES);

/// getWeaponAnims: the classic sets are dfo-render's tables; None swings the general set, as the JS routes it.
pub fn anims(k: Kind) -> &'static [WeaponAnim; 7] {
    match k {
        Kind::Thunderlock | Kind::ThunderlockMagic => &THUNDERLOCK_ANIMS,
        Kind::Pistolet | Kind::PistoletMagic => &PISTOLET_ANIMS,
        Kind::Cif(t) => weapon_anims(t),
        Kind::None => weapon_anims(WeaponType::LongBlade),
    }
}

/// plainWeaponType: the enchanted promotion undone, for a weapon whose element glow is drawn over its plain frames.
pub fn plain(k: Kind) -> Kind {
    use WeaponType::*;
    match k {
        Kind::Cif(LongBladeMagic) => Kind::Cif(LongBlade),
        Kind::Cif(StaffMagic) => Kind::Cif(Staff),
        Kind::Cif(DaggerMagic) => Kind::Cif(Dagger),
        Kind::Cif(MaceMagic) => Kind::Cif(Mace),
        Kind::Cif(FlailMagic) => Kind::Cif(Flail),
        Kind::Cif(WarhammerMagic) => Kind::Cif(Warhammer),
        Kind::Cif(BattleaxeMagic) => Kind::Cif(Battleaxe),
        Kind::ThunderlockMagic => Kind::Thunderlock,
        Kind::PistoletMagic => Kind::Pistolet,
        other => other,
    }
}

pub const THUNDERLOCK_TEMPLATE: i32 = 560;
pub const PISTOLET_TEMPLATE: i32 = 562;
pub const HAND_WRAPS_TEMPLATE: i32 = 563;

/// The held item as weaponTypeForItem reads it. `custom` is a custom item class's own answer (Roleplay & Realism
/// Items' weapons), already given the enchanted flag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeldItem {
    pub template_index: i32,
    pub enchanted: bool,
    pub werecreature_claws: bool,
    pub custom: Option<Kind>,
}

/// weaponTypeForItem: the animation set an item swings. No item is bare hands.
pub fn kind_for_item(item: Option<&HeldItem>) -> Kind {
    use WeaponType::*;
    let Some(it) = item else { return Kind::Cif(Melee) };
    if it.werecreature_claws {
        return Kind::Cif(Werecreature);
    }
    if it.template_index == HAND_WRAPS_TEMPLATE {
        return Kind::Cif(Melee);
    }
    if it.template_index == THUNDERLOCK_TEMPLATE {
        return if it.enchanted { Kind::ThunderlockMagic } else { Kind::Thunderlock };
    }
    if it.template_index == PISTOLET_TEMPLATE {
        return if it.enchanted { Kind::PistoletMagic } else { Kind::Pistolet };
    }
    if let Some(k) = it.custom {
        return k;
    }
    let (plain, magic) = match it.template_index {
        113 => (Dagger, DaggerMagic),
        115 => (Staff, StaffMagic),
        114 | 116..=123 => (LongBlade, LongBladeMagic),
        124 => (Mace, MaceMagic),
        125 => (Flail, FlailMagic),
        126 => (Warhammer, WarhammerMagic),
        127 | 128 => (Battleaxe, BattleaxeMagic),
        // A bow has no enchanted sheet.
        129 | 130 => (Bow, Bow),
        _ => return Kind::None,
    };
    Kind::Cif(if it.enchanted { magic } else { plain })
}

pub const MATERIAL_STEEL: i32 = 1;

/// The metal dye a weapon frame is baked with: None for steel (the files' own colour), else weaponDyeColor, which
/// answers Unchanged (the silver table) for anything that is no metal.
pub fn weapon_dye(material: i32) -> Option<u8> {
    if material == MATERIAL_STEEL {
        return None;
    }
    Some(usize::try_from(material).ok().and_then(|m| MATERIAL_DYES.get(m).copied()).unwrap_or(DYE_UNCHANGED))
}

/// frameToColor32 with its dye: a CIF frame (indexed, rows top-down) as RGBA8 rows bottom-up, the texture store's
/// layout, with the metal dye over the 0x70-0x7F band. Index 0 is transparent.
pub fn frame_rgba(width: usize, height: usize, indices: &[u8], palette: &DfPalette, dye: Option<u8>) -> Vec<u8> {
    let mut out = vec![0u8; width * height * 4];
    for row in 0..height {
        let dst = height - 1 - row;
        for col in 0..width {
            let idx = indices[row * width + col];
            if idx == 0 {
                continue;
            }
            let idx = dye.map_or(idx, |d| apply_dye_to_index(idx, d, DyeTarget::WeaponsAndArmor));
            let c = palette.get(idx);
            let o = (dst * width + col) * 4;
            out[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for id in -1..=20 {
            assert_eq!(Kind::from_id(id).unwrap().id(), id);
        }
        assert_eq!(Kind::from_id(21), None);
    }

    #[test]
    fn an_enchanted_claymore_swings_the_magic_long_blade_and_a_bow_stays_a_bow() {
        let it = HeldItem { template_index: 122, enchanted: true, ..Default::default() };
        assert_eq!(kind_for_item(Some(&it)), Kind::Cif(WeaponType::LongBladeMagic));
        let it = HeldItem { template_index: 130, enchanted: true, ..Default::default() };
        assert_eq!(kind_for_item(Some(&it)), Kind::Cif(WeaponType::Bow));
        assert_eq!(kind_for_item(None), Kind::Cif(WeaponType::Melee));
    }
}
