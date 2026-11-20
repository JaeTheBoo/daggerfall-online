//! An item's picture in a list (`inventoryItemImage`, src/systems/item/itemTemplates.js; DFU's GetItemImage with
//! forPaperDoll false over GetInventoryTextureArchive/Record) and the dye it is drawn with (`itemDyeColor`,
//! `itemDyeTarget`, src/systems/item/itemDye.js).
//!
//! The ladder, in the JS's order: the port's own weapon art (Thunderlock, Pistolet, the dragon), no picture for the
//! Transportation rows whose columns name another item's art, a custom class's own archive and record (Roleplay &
//! Realism: Items), the world texture for the world-textured groups (the item's own fields first), an artifact's
//! own record, else the body's player archive (`playerArchiveFor`) at the template's record plus its variant. Then the
//! katana's +1, the template's world texture where both are 0, and the dye (a new material's `iconDye`, a Repair
//! Kit's metal, else the item's own).
//!
//! A JS `undefined` number is NaN here, so an address the JS cannot draw is one [`ItemImage::address`] refuses.

use crate::armor::{self, clamp_armor_variant, FIRST_FEMALE_ARCHIVE};
use crate::item::Item;
use crate::rri::{ClassKind, Rri};
use crate::templates::{Template, TemplateBook};
use crate::weapons::{w as ids, THUNDERLOCK_TEMPLATE};

/// `DYE_TARGETS`: the swatch a dye changes.
pub const DYE_TARGET_CLOTHING: i64 = 0;
pub const DYE_TARGET_WEAPONS_AND_ARMOR: i64 = 1;
/// `DYE_COLORS.Unchanged` (also Chain and Silver).
pub const DYE_UNCHANGED: f64 = 18.0;
/// The metals' dyes, Iron..Daedric (`DYE_COLORS`): a weapon's by its material 0..9, a Repair Kit's by its metal.
pub const METAL_DYES: [f64; 10] = [15.0, 16.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0];

/// The pistolet's template and archive (systems/pistolet.js).
pub const PISTOLET_TEMPLATE: i64 = 562;
/// The tame dragon's item (systems/dragon/dragonMount.js) and its picture's record in its look's archive.
pub const DRAGON_MOUNT_TEMPLATE: i64 = 1820;
const DRAGON_ICON_RECORD: f64 = 15.0;
/// `DWARVEN_DRAGON_ARCHIVE`, `AETHERBRIGHT_ARCHIVE` (characters/dwarvenDragonId.js).
const DRAGON_ARCHIVES: [f64; 2] = [1800.0, 1801.0];
/// The Horse: the one Transportation row whose picture columns are its own.
const TRANSPORT_HORSE: i64 = 94;
/// The cloaks, which skip their interior picture (`CLOAK_TEMPLATES`, characters/paperdoll/paperdollArt.js).
const CLOAK_TEMPLATES: [i64; 4] = [154, 155, 191, 192];
/// The groups that keep their world sprite (`WORLD_TEXTURE_GROUPS`).
const WORLD_TEXTURE_GROUPS: [&str; 3] = ["UselessItems1", "ReligiousItems", "MiscItems"];

/// Who the picture is for: the body the player archive follows (`{ gender, race }`; a race by its morphology,
/// `BODY_MORPHOLOGY`: 0 Argonian, 1 Elf, 2 Human, 3 Khajiit).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identity {
    pub female: bool,
    pub morphology: i64,
}

impl Default for Identity {
    /// The JS default: a male Breton.
    fn default() -> Self {
        Identity { female: false, morphology: 2 }
    }
}

/// `{ archive, record, dye, dyeTarget }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemImage {
    pub archive: f64,
    pub record: f64,
    pub dye: f64,
    /// [`DYE_TARGET_CLOTHING`], [`DYE_TARGET_WEAPONS_AND_ARMOR`], or none: the picture is drawn as it is.
    pub dye_target: Option<i64>,
}

impl ItemImage {
    /// The TEXTURE archive and record `requestIcon` draws, or none where it refuses (not whole numbers, a negative
    /// record).
    pub fn address(&self) -> Option<(u16, u16)> {
        let whole = |x: f64| x.is_finite() && x.fract() == 0.0;
        (whole(self.archive) && whole(self.record) && self.record >= 0.0 && self.archive >= 0.0)
            .then_some((self.archive as u16, self.record as u16))
    }

    /// The dye and its swatch as the drawing takes them: none where no swatch is named or the dye is no whole
    /// palette swatch number.
    pub fn dye_pair(&self) -> Option<(u8, i64)> {
        let t = self.dye_target?;
        (self.dye.is_finite() && self.dye.fract() == 0.0 && (0.0..=255.0).contains(&self.dye))
            .then_some((self.dye as u8, t))
    }
}

/// `x ?? y` over two number fields: the first where the field is there and not null.
fn either(item: &Item, a: &str, b: &str) -> f64 {
    match item.get(a) {
        Some(v) if !v.is_null() => v.as_f64().unwrap_or(f64::NAN),
        _ => item.num(b).unwrap_or(f64::NAN),
    }
}

fn finite(item: &Item, k: &str) -> Option<f64> {
    item.num(k).filter(|x| x.is_finite())
}

/// A template column, NaN where the row has none (the JS's `undefined`).
fn col(x: Option<f64>) -> f64 {
    x.unwrap_or(f64::NAN)
}

/// `Math.min`: NaN wins.
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// `weaponDyeColor(material)` (characters/weapons.js).
pub fn weapon_dye_color(material: f64) -> f64 {
    METAL_DYES.iter().enumerate().find(|(m, _)| *m as f64 == material).map_or(DYE_UNCHANGED, |(_, d)| *d)
}

/// `armorDyeColor(material)`: Iron..Daedric plate (0x200..0x209) their metal's dye, anything else Unchanged.
pub fn armor_dye_color(material: f64) -> f64 {
    let m = material - armor::ARMOR_IRON as f64;
    if (0.0..=9.0).contains(&m) && m.fract() == 0.0 {
        METAL_DYES[m as usize]
    } else {
        DYE_UNCHANGED
    }
}

fn is_clothing(item: &Item) -> bool {
    item.in_group("MensClothing") || item.in_group("WomensClothing")
}

/// `itemDyeTarget(item)`.
pub fn item_dye_target(item: &Item) -> Option<i64> {
    if (item.in_group("Weapons") || item.in_group("Armor")) && !item.truthy("artifact") {
        return Some(DYE_TARGET_WEAPONS_AND_ARMOR);
    }
    is_clothing(item).then_some(DYE_TARGET_CLOTHING)
}

/// `itemDyeColor(item)`.
pub fn item_dye_color(item: &Item) -> f64 {
    if item.truthy("artifact") {
        return DYE_UNCHANGED;
    }
    let own = finite(item, "dyeColor");
    if item.in_group("Weapons") {
        return own.unwrap_or_else(|| weapon_dye_color(either(item, "material", "nativeMaterialValue")));
    }
    if item.in_group("Armor") {
        return own.unwrap_or_else(|| armor_dye_color(either(item, "material", "nativeMaterialValue")));
    }
    if is_clothing(item) {
        return finite(item, "dye").or(own).unwrap_or(DYE_UNCHANGED);
    }
    own.unwrap_or(DYE_UNCHANGED)
}

/// `playerArchiveFor(item, template, identity)`: the player-texture archive the item's art lives in for this body.
pub fn player_archive_for(item: &Item, t: &Template, who: Identity) -> f64 {
    let base = t.player_texture_archive.unwrap_or(0.0);
    if is_clothing(item) {
        return if base == 0.0 { 0.0 } else { base + who.morphology as f64 };
    }
    if item.in_group("Armor") {
        return armor::armor_archive(!who.female, who.morphology) as f64;
    }
    if item.in_group("Weapons") {
        if item.template_index() == Some(ids::ARROW as f64) || t.custom == Some(true) {
            return base;
        }
        return if who.female { base - 1.0 } else { base };
    }
    base
}

/// `resolvePaperdollRecord(template, variant)`: the template's record plus the variant, a cloak's past its interior.
pub fn resolve_paperdoll_record(t: &Template, variant: f64) -> f64 {
    let start = col(t.player_texture_record);
    if t.variants.unwrap_or(0.0) > 0.0 {
        let cloak = CLOAK_TEMPLATES.contains(&t.index);
        return start + if cloak { 1.0 } else { 0.0 } + variant;
    }
    start
}

/// `usesWorldTexture(item, template)`.
pub fn uses_world_texture(item: &Item, t: &Template) -> bool {
    t.custom == Some(true)
        || item.group().is_some_and(|g| WORLD_TEXTURE_GROUPS.contains(&g))
        || t.ingredient()
        || item.is("Weapons", ids::ARROW)
}

/// `ownItemImage(item)`: the port's own weapon art (systems/thunderlock.js, pistolet.js, dragon/dragonMount.js).
pub fn own_item_image(item: &Item) -> Option<(f64, f64)> {
    let gilded = item.str("rarity") == Some("gilded");
    let gun_icon = if gilded { 3.0 } else { 1.0 };
    match item.template_index().and_then(crate::js::index_of)? {
        THUNDERLOCK_TEMPLATE => Some((THUNDERLOCK_TEMPLATE as f64, gun_icon)),
        PISTOLET_TEMPLATE => Some((PISTOLET_TEMPLATE as f64, gun_icon)),
        DRAGON_MOUNT_TEMPLATE => {
            let look = item.num("dragonLook") == Some(1.0);
            Some((DRAGON_ARCHIVES[look as usize], DRAGON_ICON_RECORD))
        }
        _ => None,
    }
}

/// The Repair Kit's dye by the metal it mends (`kitDye`, systems/professions/profTemplates.js).
pub fn kit_dye(item: &Item) -> Option<f64> {
    let m = item.num("kitMetal").filter(|m| m.fract() == 0.0 && (0.0..10.0).contains(m))?;
    Some(METAL_DYES[m as usize])
}

/// The armour's raw material as a Roleplay & Realism class reads it (`item?.material ?? Leather`).
fn rri_raw(item: &Item) -> f64 {
    match item.get("material") {
        Some(v) if !v.is_null() => v.as_f64().unwrap_or(f64::NAN),
        _ => armor::ARMOR_LEATHER as f64,
    }
}

/// A light-set class's record (`lightRecord`, `helmetRecord`, roleplayRealismItems/rriItems.js).
fn light_record(item: &Item, body_archive: f64, helmet: bool) -> f64 {
    let raw = rri_raw(item);
    let fur = raw == armor::ARMOR_LEATHER as f64 && item.num("message").unwrap_or(0.0) == 1.0;
    let off = body_archive - FIRST_FEMALE_ARCHIVE as f64;
    let (offset, leather) = if helmet {
        match off as i64 {
            _ if off.fract() != 0.0 => (off, 16.0),
            1..=3 => (2.0, 16.0),
            4 | 6 => (6.0, 17.0),
            0 => (1.0, 18.0),
            5 | 7 => (5.0, 19.0),
            _ => (off, 16.0),
        }
    } else {
        let o = if off < 4.0 { 2.0 } else { 6.0 };
        (o, if o < 4.0 { 16.0 } else { 17.0 })
    };
    if fur {
        offset
    } else if raw >= armor::ARMOR_IRON as f64 {
        8.0 + offset
    } else {
        leather
    }
}

/// A mail-set class's record by material (ItemHauberk and its kin; the chausses' middle arm).
fn chain_record(item: &Item, index: i64) -> f64 {
    let raw = rri_raw(item);
    let leather = raw == armor::ARMOR_LEATHER as f64;
    match index {
        515 => {
            if leather {
                3.0
            } else {
                7.0
            }
        }
        516 => {
            if leather {
                10.0
            } else if raw >= armor::ARMOR_CHAIN as f64 && raw < 0x0202 as f64 {
                11.0
            } else {
                16.0
            }
        }
        517 => {
            if leather {
                17.0
            } else {
                21.0
            }
        }
        518 => {
            if leather {
                22.0
            } else {
                26.0
            }
        }
        _ => 0.0,
    }
}

/// `inventoryItemImage(item, identity)`: the picture an item draws in a list, or none (an unknown template, a
/// Transportation row with no art of its own).
pub fn inventory_item_image(item: &Item, book: &TemplateBook, rri: &Rri, who: Identity) -> Option<ItemImage> {
    let t = book.of(item.template_index())?;
    let dyed =
        |archive, record| ItemImage { archive, record, dye: item_dye_color(item), dye_target: item_dye_target(item) };
    if let Some((archive, record)) = own_item_image(item) {
        return Some(dyed(archive, record));
    }
    let transport = book.groups.iter().find(|(g, _)| g == "Transportation").map(|(_, l)| l.as_slice());
    if transport.unwrap_or(&[]).iter().any(|i| *i != TRANSPORT_HORSE && Some(*i as f64) == item.template_index()) {
        return None;
    }
    if let Some(cls) = rri.class(item.template_index()) {
        let body = player_archive_for(item, t, who);
        let (archive, record) = match cls.kind {
            ClassKind::Weapon { .. } => (cls.index as f64, col(t.player_texture_record)),
            ClassKind::Chain => (body, chain_record(item, cls.index)),
            ClassKind::Light => (cls.index as f64, light_record(item, body, cls.index == 522)),
        };
        return Some(dyed(archive, record));
    }
    let (archive, mut record);
    if uses_world_texture(item, t) {
        archive = finite(item, "worldTextureArchive").unwrap_or(col(t.world_texture_archive));
        record = finite(item, "worldTextureRecord").unwrap_or(col(t.world_texture_record));
    } else if let Some(r) = item.truthy("artifact").then(|| finite(item, "playerTextureRecord")).flatten() {
        archive = finite(item, "playerTextureArchive").unwrap_or_else(|| player_archive_for(item, t, who));
        record = r;
    } else {
        archive = player_archive_for(item, t, who);
        let variants = t.variants.unwrap_or(0.0);
        record = if variants > 0.0 {
            let asked = item.num("variant").unwrap_or(0.0);
            let v = if item.in_group("Armor") {
                clamp_armor_variant(t.index as f64, item.num("material").unwrap_or(0.0), asked)
            } else {
                js_min(asked, variants - 1.0)
            };
            resolve_paperdoll_record(t, v)
        } else {
            col(t.player_texture_record)
        };
    }
    if item.is("Weapons", ids::KATANA) {
        record += 1.0;
    }
    let (archive, record) = if archive == 0.0 && record == 0.0 {
        (col(t.world_texture_archive), col(t.world_texture_record))
    } else {
        (archive, record)
    };
    if let Some(d) = t.icon_dye.filter(|d| d.is_finite()) {
        return Some(ItemImage { archive, record, dye: d, dye_target: Some(DYE_TARGET_WEAPONS_AND_ARMOR) });
    }
    if t.kit_dye == Some(true) {
        if let Some(d) = kit_dye(item) {
            return Some(ItemImage { archive, record, dye: d, dye_target: Some(DYE_TARGET_WEAPONS_AND_ARMOR) });
        }
    }
    Some(dyed(archive, record))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> TemplateBook {
        TemplateBook::embedded(true)
    }

    fn pic(group: &str, ti: i64, fields: &[(&str, f64)], who: Identity) -> Option<ItemImage> {
        let mut it = Item::new(group, ti);
        for (k, v) in fields {
            it.set_num(k, *v);
        }
        inventory_item_image(&it, &book(), &Rri::default(), who)
    }

    #[test]
    fn a_weapon_draws_the_bodys_archive_dyed_by_its_metal() {
        let male = Identity::default();
        let female = Identity { female: true, ..male };
        let sword = pic("Weapons", 120, &[("material", 3.0)], male).unwrap();
        assert_eq!((sword.address(), sword.dye_pair()), (Some((234, 12)), Some((19, DYE_TARGET_WEAPONS_AND_ARMOR))));
        assert_eq!(pic("Weapons", 120, &[], female).unwrap().address(), Some((233, 12)));
        // the katana takes the right hand's picture
        assert_eq!(
            pic("Weapons", ids::KATANA, &[], male).unwrap().record,
            1.0 + book().by_index(121.0).unwrap().player_texture_record.unwrap()
        );
    }

    #[test]
    fn armour_and_a_cloak_follow_the_body_and_the_variant() {
        let male = Identity::default();
        // an iron plate cuirass: the male human archive, variant clamped to 1..3
        let c = pic("Armor", 102, &[("material", 0x200 as f64)], male).unwrap();
        assert_eq!((c.address(), c.dye), (Some((251, 4)), 15.0));
        // a cloak skips its interior record
        assert_eq!(pic("MensClothing", 154, &[], male).unwrap().address(), Some((241, 22)));
    }

    #[test]
    fn transport_has_no_picture_but_the_horse_does() {
        let who = Identity::default();
        assert_eq!(pic("Transportation", 93, &[], who), None);
        assert_eq!(pic("Transportation", TRANSPORT_HORSE, &[], who).and_then(|p| p.address()), Some((201, 0)));
    }
}
