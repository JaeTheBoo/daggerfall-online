//! The paper-doll compositor the inventory and the character sheet show, ported from `src/ui/paperDoll.js`
//! (DFU's PaperDollRenderer): the 110x184 composite of the backdrop's sub-rect, the cloak's interior, the body, the
//! clothed body's two bands, the head and the worn items in draw order, each palette-indexed record at its baked
//! screen offset minus the doll's origin. Index 0 is transparent; 0xff is the item mask, which shows the backdrop
//! (a helm erases the hair under it). [`slot_at`] is GetEquipIndex: the topmost item pixel under a point.
//!
//! [`doll_plan`] picks each worn piece's record (GetItemImage for the doll: variants, archives, dyes, draw order) from
//! the item and template fields the caller hands; [`item_layer`] reads it from its TEXTURE archive. Departures: the
//! custom RRI classes and the port's own weapon art come in as the item rules resolve them. Further departures: no mod art (truecolor layers, the 4x density), no racial
//! overrides, no UI-pack backdrop.

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::maps::is_province_region;
use dfo_assets::palette::DfPalette;

use crate::charsheet::{PAPERDOLL_H, PAPERDOLL_ORIGIN, PAPERDOLL_W};
use crate::image::UiImage;

pub const W: usize = PAPERDOLL_W as usize;
pub const H: usize = PAPERDOLL_H as usize;
/// backgroundSubRect's top-left in the SCBG picture.
pub const BG_SUBRECT: [usize; 2] = [8, 7];
/// The clothed body's band split.
pub const WAIST_HEIGHT: i32 = 40;

/// `regionBackgroundIdxChars`, the Bay's 62 regions' SCBG digit.
pub const REGION_BACKGROUND_CHARS: [u8; 62] = *b"31222051521122202022305622220000066606606003333335555133320023";

/// `paperDollBackground`: the SCBG picture behind the doll. `region` is the politic index - 128.
pub fn paper_doll_background(
    race_background: &str,
    enabled: bool,
    region: i32,
    in_town: bool,
    in_dungeon: bool,
    in_graveyard: bool,
) -> String {
    if !enabled {
        return race_background.into();
    }
    // BAY-OWN: the Bay's region backdrops; a province past the Bay takes the context's.
    let bay = region >= 0 && (region as usize) < REGION_BACKGROUND_CHARS.len();
    if !bay && !is_province_region(region) {
        return race_background.into();
    }
    if in_town {
        return "SCBG04I0.IMG".into();
    }
    if in_dungeon {
        return "SCBG07I0.IMG".into();
    }
    if in_graveyard {
        return "SCBG08I0.IMG".into();
    }
    if bay {
        format!("SCBG0{}I0.IMG", REGION_BACKGROUND_CHARS[region as usize] as char)
    } else {
        race_background.into()
    }
}

/// DyeTargets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DyeTarget {
    Clothing,
    WeaponsAndArmor,
}

const METAL_TABLES: [(u8, [u8; 16]); 10] = [
    (15, [119, 120, 87, 121, 88, 89, 122, 90, 123, 91, 124, 92, 125, 93, 94, 95]),
    (16, [112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127]),
    (18, [224, 112, 80, 113, 81, 114, 115, 82, 116, 83, 117, 84, 85, 86, 87, 88]),
    (19, [224, 112, 80, 113, 81, 114, 115, 82, 116, 83, 117, 84, 118, 86, 119, 120]),
    (20, [144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159]),
    (21, [103, 104, 105, 106, 107, 108, 109, 110, 111, 216, 217, 218, 219, 220, 221, 222]),
    (22, [90, 91, 124, 92, 125, 93, 126, 94, 127, 216, 217, 218, 219, 220, 221, 222]),
    (23, [119, 120, 121, 122, 123, 124, 125, 126, 127, 216, 217, 218, 219, 220, 221, 222]),
    (24, [198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 216, 217, 218, 219, 220, 221]),
    (25, [239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254]),
];
/// The 'None' table: any other dye on metal.
const METAL_NONE: [u8; 16] = [112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127];

/// `applyDyeToIndex`: ChangeDye on one palette index (DyeColors by value: 0..9 the cloths, 15..25 the metals).
pub fn apply_dye_to_index(index: u8, dye: u8, target: DyeTarget) -> u8 {
    let start = if target == DyeTarget::Clothing { 0x60 } else { 0x70 };
    if !(start..=start + 0x0f).contains(&index) {
        return index;
    }
    let i = (index - start) as usize;
    match target {
        DyeTarget::Clothing => {
            let base = match dye {
                0 => 0x60,
                1 => 0x50,
                2 => 0xef,
                3 => 0x20,
                4 => 0x30,
                5 => 0x40,
                6 => 0x70,
                7 => 0x80,
                8 => 0x90,
                9 => 0xa0,
                _ => 0x60,
            };
            base + i as u8
        }
        DyeTarget::WeaponsAndArmor => METAL_TABLES.iter().find(|(d, _)| *d == dye).map_or(METAL_NONE, |t| t.1)[i],
    }
}

/// One indexed layer: a texture record (or IMG/CIF) with its baked screen offset.
#[derive(Debug, Clone)]
pub struct Layer {
    pub bmp: DfBitmap,
    /// The record's offset on the 320x200 screen (PAPERDOLL_ORIGIN is taken off).
    pub off: (i32, i32),
    /// The dye and its target, or none for the body, the head and jewellery.
    pub dye: Option<(u8, DyeTarget)>,
    /// The equip slot, for an item layer (the click map; an item's 0xff mask shows the backdrop).
    pub slot: Option<u32>,
}

/// The composite and its item layers in draw order, for [`slot_at`].
#[derive(Debug, Clone)]
pub struct Doll {
    pub image: UiImage,
    pub layout: Vec<Layer>,
}

/// The body set the compose starts from (PaperDollRenderer's character layer).
pub struct Body<'a> {
    /// The SCBG backdrop picture (its BG_SUBRECT is cut out).
    pub background: Option<&'a DfBitmap>,
    pub nude: &'a Layer,
    pub clothed: &'a Layer,
    pub head: &'a Layer,
}

fn blit(out: &mut [u8], l: &Layer, palette: &DfPalette, rows: Option<(i32, i32)>, under: Option<&[u8]>) {
    let (px, py) = (l.off.0 - PAPERDOLL_ORIGIN[0] as i32, l.off.1 - PAPERDOLL_ORIGIN[1] as i32);
    let (w, h) = (l.bmp.width.max(0), l.bmp.height.max(0));
    let (y0, y1) = rows.unwrap_or((0, h));
    for y in y0.max(0)..y1.min(h) {
        let dy = py + y;
        if dy < 0 || dy >= H as i32 {
            continue;
        }
        for x in 0..w {
            let dx = px + x;
            if dx < 0 || dx >= W as i32 {
                continue;
            }
            let Some(&raw) = l.bmp.data.get((y * w + x) as usize) else { continue };
            let o = (dy as usize * W + dx as usize) * 4;
            match raw {
                0 => {}
                0xff => {
                    if let Some(u) = under {
                        out[o..o + 4].copy_from_slice(&u[o..o + 4]);
                    }
                }
                idx => {
                    let idx = l.dye.map_or(idx, |(d, t)| apply_dye_to_index(idx, d, t));
                    let [r, g, b] = palette.get(idx);
                    out[o..o + 4].copy_from_slice(&[r, g, b, 255]);
                }
            }
        }
    }
}

/// `composeDoll`: the backdrop, `cloak` (the first worn cloak's interior), the body (the clothed bands unless the
/// chest or the legs are covered, or `nudity` allows the bare body), the head, then `items` in paperdollOrder.
pub fn compose(
    palette: &DfPalette,
    body: &Body,
    cloak: Option<&Layer>,
    items: &[Layer],
    chest_covered: bool,
    legs_covered: bool,
    nudity: bool,
) -> Doll {
    let mut out = vec![0u8; W * H * 4];
    if let Some(bg) = body.background {
        for y in 0..H {
            for x in 0..W {
                let i = (y + BG_SUBRECT[1]) * bg.width.max(0) as usize + x + BG_SUBRECT[0];
                let [r, g, b] = palette.get(bg.data.get(i).copied().unwrap_or(0));
                out[(y * W + x) * 4..(y * W + x) * 4 + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
    let under = out.clone();
    let mut layout = Vec::new();
    if let Some(c) = cloak {
        blit(&mut out, c, palette, None, Some(&under));
        layout.push(c.clone());
    }
    blit(&mut out, body.nude, palette, None, None);
    if !nudity {
        if !chest_covered {
            blit(&mut out, body.clothed, palette, Some((0, WAIST_HEIGHT)), None);
        }
        if !legs_covered {
            blit(&mut out, body.clothed, palette, Some((WAIST_HEIGHT, body.clothed.bmp.height)), None);
        }
    }
    blit(&mut out, body.head, palette, None, None);
    for it in items {
        blit(&mut out, it, palette, None, Some(&under));
        layout.push(it.clone());
    }
    Doll { image: UiImage { width: W as u32, height: H as u32, rgba: out }, layout }
}

/// `slotAtPaperDoll`: the slot of the topmost item pixel (not 0, not the mask) at doll-relative `(px, py)`.
pub fn slot_at(doll: &Doll, px: i32, py: i32) -> Option<u32> {
    doll.layout.iter().rev().find_map(|l| {
        let (x, y) = (px - (l.off.0 - PAPERDOLL_ORIGIN[0] as i32), py - (l.off.1 - PAPERDOLL_ORIGIN[1] as i32));
        if x < 0 || y < 0 || x >= l.bmp.width || y >= l.bmp.height {
            return None;
        }
        let idx = *l.bmp.data.get((y * l.bmp.width + x) as usize)?;
        (idx != 0 && idx != 0xff).then_some(l.slot).flatten()
    })
}

/// ItemGroups that wear a doll layer; every other group is `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemGroup {
    MensClothing,
    WomensClothing,
    Armor,
    Weapons,
    Jewellery,
    Other,
}

/// One worn piece as the doll reads it: the item's own fields and its template's. The caller resolves the template
/// (and a look's drawn piece) from the item rules; this file only picks the record.
#[derive(Debug, Clone, PartialEq)]
pub struct WornPiece {
    pub group: ItemGroup,
    pub template_index: i32,
    /// The template's playerTextureArchive, playerTextureRecord, variants and drawOrderOrEffect.
    pub template_archive: i32,
    pub template_record: i32,
    pub variants: i32,
    pub draw_order: i32,
    /// The native material value (0x0000 leather, 0x0100 chain, 0x0200.. plate) for armour, 0..9 for weapons.
    pub material: i32,
    pub variant: i32,
    /// A clothing piece's dye (DyeColors), none for the default blue.
    pub dye: Option<u8>,
    pub equip_slot: i32,
    /// An Either-hand weapon (getItemHands == Either): worn right it takes the next record.
    pub either_hand: bool,
    /// An artifact's own record (SetArtifact's playerTextureRecord), for armour and weapons.
    pub artifact_record: Option<i32>,
    /// Hand wraps: worn on the fists, with no layer of their own.
    pub no_layer: bool,
}

/// GetItemImage(forPaperDoll): the archive, the record and the dye remap (none for jewellery and artifacts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemImage {
    pub archive: i32,
    pub record: i32,
    pub dye: u8,
    pub target: Option<DyeTarget>,
}

/// EquipSlots used by the doll.
pub const SLOT_CLOAK1: i32 = 14;
pub const SLOT_CLOAK2: i32 = 16;
pub const SLOT_CHEST_CLOTHES: i32 = 17;
pub const SLOT_CHEST_ARMOR: i32 = 18;
pub const SLOT_RIGHT_HAND: i32 = 19;
pub const SLOT_LEGS_CLOTHES: i32 = 24;
/// DyeColors.Blue, the clothes' default, and Unchanged.
pub const DYE_BLUE: u8 = 0;
pub const DYE_UNCHANGED: u8 = 18;
/// GetWeaponDyeColor / GetArmorDyeColor by plate metal (Iron..Daedric).
pub const MATERIAL_DYES: [u8; 10] = [15, 16, 18, 19, 20, 21, 22, 23, 24, 25];
pub const CLOAK_TEMPLATES: [i32; 4] = [154, 155, 191, 192];
pub const FIRST_FEMALE_ARCHIVE: i32 = 245;
pub const FIRST_MALE_ARCHIVE: i32 = 249;
pub const ARTIFACT_MALE_ARCHIVE: i32 = 432;
pub const ARTIFACT_FEMALE_ARCHIVE: i32 = 433;
const PLATE_IRON: i32 = 0x0200;

/// `armorArchive`: the per-gender armour archive offset by the body morphology (0 Argonian, 1 Elf, 2 Human, 3
/// Khajiit).
pub fn armor_archive(female: bool, morphology: i32) -> i32 {
    (if female { FIRST_FEMALE_ARCHIVE } else { FIRST_MALE_ARCHIVE }) + morphology
}

/// `clampArmorVariant`: ItemBuilder.SetVariant's material-family clamps.
pub fn clamp_armor_variant(template_index: i32, material: i32, variant: i32) -> i32 {
    let leather = material == 0;
    let chain = material == 0x0100 || material == 0x0103;
    let c = |lo: i32, hi: i32| variant.clamp(lo, hi);
    match template_index {
        102 | 105 | 106 => match (leather, chain) {
            (true, _) => 0,
            (_, true) => 4,
            _ => c(1, 3),
        },
        104 => match (leather, chain) {
            (true, _) => c(0, 1),
            (_, true) => 6,
            _ => c(2, 5),
        },
        103 => i32::from(!leather),
        108 => {
            if leather {
                0
            } else {
                c(1, 2)
            }
        }
        _ => variant,
    }
}

fn armor_dye(material: i32) -> u8 {
    if material >= PLATE_IRON {
        MATERIAL_DYES.get((material - PLATE_IRON) as usize).copied().unwrap_or(DYE_UNCHANGED)
    } else {
        DYE_UNCHANGED
    }
}

/// `paperdollItemImage`: the doll layer of one worn piece, or none for a group without one. Departures: the custom
/// RRI classes and the port's own weapon art (the item rules hand those as an artifact-style record).
pub fn paperdoll_item_image(p: &WornPiece, female: bool, morphology: i32) -> Option<ItemImage> {
    if p.no_layer {
        return None;
    }
    let right_either = p.group == ItemGroup::Weapons && p.equip_slot == SLOT_RIGHT_HAND && p.either_hand;
    if let (Some(rec), ItemGroup::Armor | ItemGroup::Weapons) = (p.artifact_record, p.group) {
        let archive = if female { ARTIFACT_FEMALE_ARCHIVE } else { ARTIFACT_MALE_ARCHIVE };
        return Some(ItemImage { archive, record: rec + i32::from(right_either), dye: DYE_UNCHANGED, target: None });
    }
    let mut record = p.template_record;
    match p.group {
        ItemGroup::MensClothing | ItemGroup::WomensClothing => {
            if p.variants > 0 {
                record += i32::from(CLOAK_TEMPLATES.contains(&p.template_index)) + p.variant.min(p.variants - 1);
            }
            let dye = p.dye.unwrap_or(DYE_BLUE);
            Some(ItemImage { archive: p.template_archive + morphology, record, dye, target: Some(DyeTarget::Clothing) })
        }
        ItemGroup::Armor => {
            if p.variants > 0 {
                record += clamp_armor_variant(p.template_index, p.material, p.variant);
            }
            let (archive, dye) = (armor_archive(female, morphology), armor_dye(p.material));
            Some(ItemImage { archive, record, dye, target: Some(DyeTarget::WeaponsAndArmor) })
        }
        ItemGroup::Weapons => {
            let dye = MATERIAL_DYES.get(p.material.max(0) as usize).copied().unwrap_or(DYE_UNCHANGED);
            let target = Some(DyeTarget::WeaponsAndArmor);
            Some(ItemImage { archive: p.template_archive, record: record + i32::from(right_either), dye, target })
        }
        ItemGroup::Jewellery if p.equip_slot > 11 => {
            Some(ItemImage { archive: p.template_archive, record, dye: DYE_UNCHANGED, target: None })
        }
        _ => None,
    }
}

/// What the doll draws for a worn set: the cloak interior (the first worn cloak of Cloak2 then Cloak1, its own
/// record dyed as clothing), the items by ascending drawOrder with their slots, and whether the chest and the legs
/// hide the clothed body's bands.
#[derive(Debug, Clone, PartialEq)]
pub struct DollPlan {
    pub cloak: Option<(i32, ItemImage)>,
    pub items: Vec<(i32, ItemImage)>,
    pub chest_covered: bool,
    pub legs_covered: bool,
}

/// `composeDoll`'s choice of layers over the equip table (BlitCloakInterior, BlitBody's slot tests, BlitItems).
pub fn doll_plan(worn: &[WornPiece], female: bool, morphology: i32) -> DollPlan {
    let in_slot = |s: i32| worn.iter().find(|p| p.equip_slot == s);
    let cloak = [SLOT_CLOAK2, SLOT_CLOAK1].iter().filter_map(|&s| in_slot(s)).find_map(|p| {
        CLOAK_TEMPLATES.contains(&p.template_index).then(|| {
            let (archive, record) = (p.template_archive + morphology, p.template_record);
            let dye = p.dye.unwrap_or(DYE_BLUE);
            (p.equip_slot, ItemImage { archive, record, dye, target: Some(DyeTarget::Clothing) })
        })
    });
    let mut ordered: Vec<&WornPiece> = worn.iter().collect();
    ordered.sort_by_key(|p| p.draw_order); // stable, as Array.sort
    let items = ordered
        .into_iter()
        .filter_map(|p| paperdoll_item_image(p, female, morphology).map(|i| (p.equip_slot, i)))
        .collect();
    DollPlan {
        cloak,
        items,
        chest_covered: in_slot(SLOT_CHEST_CLOTHES).is_some() || in_slot(SLOT_CHEST_ARMOR).is_some(),
        legs_covered: in_slot(SLOT_LEGS_CLOTHES).is_some(),
    }
}

/// `loadRecord`: one plan entry as a [`Layer`] from its TEXTURE archive (archive 237's records 52 and 54 sit at
/// (237, 43), as the JS pins them). `None` past the archive's records or on an unreadable one.
pub fn item_layer(tex: &dfo_assets::texture::TextureFile, slot: i32, img: &ItemImage) -> Option<Layer> {
    if img.record < 0 || img.record >= tex.record_count() {
        return None;
    }
    let bmp = tex.bitmap(img.record, 0).ok()??;
    let off = if img.archive == 237 && (img.record == 52 || img.record == 54) {
        (237, 43)
    } else {
        let (x, y) = tex.offset(img.record);
        (x as i32, y as i32)
    };
    Some(Layer { bmp, off, dye: img.target.map(|t| (img.dye, t)), slot: Some(slot as u32) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(w: i32, h: i32, fill: u8, off: (i32, i32), slot: Option<u32>) -> Layer {
        Layer { bmp: DfBitmap { width: w, height: h, data: vec![fill; (w * h) as usize] }, off, dye: None, slot }
    }

    #[test]
    fn mask_shows_the_backdrop_and_the_top_item_answers_the_click() {
        let mut pal = DfPalette::default();
        pal.set(5, 10, 20, 30);
        pal.set(9, 200, 0, 0);
        let bg = DfBitmap { width: 130, height: 200, data: vec![5; 130 * 200] };
        let none = layer(0, 0, 0, (200, 8), None);
        let hair = layer(10, 10, 9, (210, 18), None);
        let body = Body { background: Some(&bg), nude: &none, clothed: &none, head: &hair };
        let mut helm = layer(10, 10, 9, (210, 18), Some(4));
        helm.bmp.data[0] = 0xff;
        let doll = compose(&pal, &body, None, &[helm], false, false, false);
        let px = |x: usize, y: usize| doll.image.rgba[(y * W + x) * 4..(y * W + x) * 4 + 3].to_vec();
        assert_eq!(px(10, 10), vec![10, 20, 30]); // the masked pixel erased the hair to the backdrop
        assert_eq!(px(11, 10), vec![200, 0, 0]);
        assert_eq!(slot_at(&doll, 11, 10), Some(4));
        assert_eq!(slot_at(&doll, 10, 10), None);
        assert_eq!(slot_at(&doll, 0, 0), None);
    }

    #[test]
    fn plan_takes_the_first_cloak_and_orders_by_draw_order() {
        let piece = |group, template_index, draw_order, equip_slot| WornPiece {
            group,
            template_index,
            template_archive: 239,
            template_record: 21,
            variants: 0,
            draw_order,
            material: 0,
            variant: 0,
            dye: None,
            equip_slot,
            either_hand: false,
            artifact_record: None,
            no_layer: false,
        };
        let worn = [
            piece(ItemGroup::Armor, 102, 50, SLOT_CHEST_ARMOR),
            piece(ItemGroup::MensClothing, 154, 90, SLOT_CLOAK1),
            piece(ItemGroup::MensClothing, 141, 40, SLOT_CLOAK2), // not a cloak template: skipped for the interior
        ];
        let plan = doll_plan(&worn, false, 2);
        assert_eq!(plan.cloak.map(|c| (c.0, c.1.archive, c.1.record)), Some((SLOT_CLOAK1, 241, 21)));
        assert_eq!(
            plan.items.iter().map(|i| i.0).collect::<Vec<_>>(),
            vec![SLOT_CLOAK2, SLOT_CHEST_ARMOR, SLOT_CLOAK1]
        );
        assert!(plan.chest_covered && !plan.legs_covered);
    }

    #[test]
    fn dye_tables() {
        assert_eq!(apply_dye_to_index(0x65, 2, DyeTarget::Clothing), 0xf4);
        assert_eq!(apply_dye_to_index(0x5f, 2, DyeTarget::Clothing), 0x5f);
        assert_eq!(apply_dye_to_index(0x70, 25, DyeTarget::WeaponsAndArmor), 239);
        assert_eq!(apply_dye_to_index(0x7f, 3, DyeTarget::WeaponsAndArmor), 127);
    }
}
