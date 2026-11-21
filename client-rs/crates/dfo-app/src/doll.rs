//! The player's paper doll, composed from the world's player: the race's body set (src/systems/races.js raceArt: BODY, FACE and
//! SCBG by the race's art index), the worn pieces' layers (dfo-ui's `doll_plan` and `item_layer`) and the click map
//! for `slot_at`. The inventory, the character sheet and the trade window show it.
//!
//! Departure: the backdrop is the race's own SCBG; the JS swaps in the region's, town's or dungeon's.

use dfo_assets::cifrci::CifRciFile;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_intent::{Look, Player};
use dfo_ui::paperdoll::{compose, doll_plan, item_layer, Body, Doll, ItemGroup, Layer, WornPiece};

/// src/systems/races.js RACES' order: a race's art index.
const RACES: [&str; 8] = ["Breton", "Redguard", "Nord", "DarkElf", "HighElf", "WoodElf", "Khajiit", "Argonian"];

/// A race's art index (Breton for one this client does not know) and its BODY_MORPHOLOGY (Argonian 0, the elves
/// 1, the humans 2, Khajiit 3).
pub fn race_art(race: &str) -> (usize, i32) {
    let key: String = race.split_whitespace().collect();
    let i = RACES.iter().position(|r| r.eq_ignore_ascii_case(&key)).unwrap_or(0);
    let morphology = match i {
        7 => 0,
        3..=5 => 1,
        6 => 3,
        _ => 2,
    };
    (i, morphology)
}

/// raceArt's files: the backdrop, the nude and clothed bodies and the faces' CIF.
pub fn race_files(race: &str, female: bool) -> [String; 4] {
    let (i, _) = race_art(race);
    if female {
        [format!("SCBG{i:02}I0.IMG"), format!("BODY1{i}I0.IMG"), format!("BODY1{i}I1.IMG"), format!("FACE1{i}I0.CIF")]
    } else {
        [
            format!("SCBG{i:02}I0.IMG"),
            format!("BODY{i:02}I0.IMG"),
            format!("BODY{i:02}I1.IMG"),
            format!("FACE{i:02}I0.CIF"),
        ]
    }
}

fn group(g: u8) -> ItemGroup {
    match g {
        0 => ItemGroup::MensClothing,
        1 => ItemGroup::WomensClothing,
        2 => ItemGroup::Armor,
        3 => ItemGroup::Weapons,
        4 => ItemGroup::Jewellery,
        _ => ItemGroup::Other,
    }
}

pub fn worn_piece(l: &Look) -> WornPiece {
    WornPiece {
        group: group(l.group),
        template_index: l.template,
        template_archive: l.archive,
        template_record: l.record,
        variants: l.variants,
        draw_order: l.draw_order,
        material: l.material,
        variant: l.variant,
        dye: l.dye,
        equip_slot: l.slot,
        either_hand: l.either_hand,
        artifact_record: l.artifact_record,
        no_layer: l.hand_wraps,
    }
}

/// What the doll shows: a change of any of it composes the doll again.
pub fn doll_key(p: &Player) -> (String, bool, u8, Vec<Look>) {
    let worn = p.items.iter().filter(|i| i.worn.is_some()).filter_map(|i| i.look.clone()).collect();
    (p.race.clone(), p.female, p.face, worn)
}

/// The player's doll from ARENA2 (`read` a file by name).
pub fn compose_player(read: &dyn Fn(&str) -> Option<Vec<u8>>, pal: &DfPalette, p: &Player) -> Result<Doll, String> {
    let load = |name: &str| -> Result<Vec<u8>, String> { read(name).ok_or_else(|| format!("no {name}")) };
    let img = |name: &str, bytes: &[u8]| -> Result<Layer, String> {
        let f = ImgFile::load(bytes, name, Some(pal.clone())).map_err(|e| e.to_string())?;
        let (x, y) = f.image_offset();
        Ok(Layer { bmp: f.bitmap(0, 0).cloned().unwrap_or_default(), off: (x as i32, y as i32), dye: None, slot: None })
    };
    let [bg_name, nude_name, clothed_name, face_name] = race_files(&p.race, p.female);
    let bg_bytes = load(&bg_name)?;
    let bg = ImgFile::load(&bg_bytes, &bg_name, Some(pal.clone())).map_err(|e| e.to_string())?;
    let nude = img(&nude_name, &load(&nude_name)?)?;
    let clothed = img(&clothed_name, &load(&clothed_name)?)?;
    let face_bytes = load(&face_name)?;
    let face = CifRciFile::load(&face_bytes, &face_name, Some(pal.clone())).map_err(|e| e.to_string())?;
    let fi = p.face.min(9) as i32;
    let (fx, fy) = face.offset(fi);
    let bmp = face.bitmap(fi, 0).map_err(|e| e.to_string())?.unwrap_or_default();
    let head = Layer { bmp, off: (fx as i32, fy as i32), dye: None, slot: None };

    let (_, morphology) = race_art(&p.race);
    let worn: Vec<WornPiece> = doll_key(p).3.iter().map(worn_piece).collect();
    let plan = doll_plan(&worn, p.female, morphology);
    let layer = |slot: i32, image: &dfo_ui::paperdoll::ItemImage| -> Option<Layer> {
        let name = tex_name(image.archive as u32);
        let bytes = read(&name)?;
        let tex = TextureFile::load(&bytes, &name, Some(pal.clone())).ok()?;
        item_layer(&tex, slot, image)
    };
    let items: Vec<Layer> = plan.items.iter().filter_map(|(slot, image)| layer(*slot, image)).collect();
    let cloak = plan.cloak.as_ref().and_then(|(slot, image)| layer(*slot, image));
    let body = Body { background: bg.bitmap(0, 0), nude: &nude, clothed: &clothed, head: &head };
    Ok(compose(pal, &body, cloak.as_ref(), &items, plan.chest_covered, plan.legs_covered, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_race_names_its_art_and_body_shape() {
        assert_eq!(race_art("Breton"), (0, 2));
        assert_eq!(race_art("Dark Elf"), (3, 1));
        assert_eq!(race_art("Khajiit"), (6, 3));
        assert_eq!(race_art("Argonian"), (7, 0));
        assert_eq!(race_files("Nord", false)[1], "BODY02I0.IMG");
        assert_eq!(race_files("Nord", true)[3], "FACE12I0.CIF");
    }
}
