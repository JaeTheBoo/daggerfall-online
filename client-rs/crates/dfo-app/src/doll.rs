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

/// The player's doll from ARENA2 (`read` a file by name), on the race's backdrop or (`backdrop` false, a peer's doll:
/// remotePlayers.js `_composeDoll`'s `background: false`) on nothing, so the figure can be cut out.
pub fn compose_player(
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    pal: &DfPalette,
    p: &Player,
    backdrop: bool,
) -> Result<Doll, String> {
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
    let background = bg.bitmap(0, 0).filter(|_| backdrop);
    let body = Body { background, nude: &nude, clothed: &clothed, head: &head };
    Ok(compose(pal, &body, cloak.as_ref(), &items, plan.chest_covered, plan.legs_covered, false))
}

/// pkg-dungeon: remotePlayers.js:peerStubEntity: a peer's look as the doll's player. The look is relay data: the race
/// and face are clamped, an item outside the doll's groups or past the 27 slots is dropped. A piece worn in a look
/// (its `ap`) is drawn as the look (appearanceLaw.js:drawnPiece). The stub keeps no `artifact` field, so a peer's
/// artifact draws as its template, as the JS draws it; the hands and the hand wraps are the template's.
pub fn peer_player(look: &serde_json::Value) -> Player {
    use serde_json::{json, Value};
    const GROUPS: [&str; 5] = ["MensClothing", "WomensClothing", "Armor", "Weapons", "Jewellery"];
    let uint =
        |v: Option<&Value>, max: f64| v.and_then(|v| v.as_f64()).filter(|v| *v >= 0.0).map(|v| v.min(max).floor());
    let race = look.get("race").and_then(|r| r.as_str()).map_or("Breton".to_string(), |r| r.chars().take(16).collect());
    let female = look.get("gender").and_then(|g| g.as_str()) == Some("female");
    let face = uint(look.get("faceIndex"), 9.0).unwrap_or(0.0) as u8;
    let mut items = Vec::new();
    for it in look.get("items").and_then(|i| i.as_array()).into_iter().flatten().take(27) {
        let Some(ti) = uint(it.get("templateIndex"), 65535.0) else { continue };
        let Some(slot) = uint(it.get("equipSlot"), 1e6).filter(|s| *s < 27.0) else { continue };
        let Some(group) = it.get("group").and_then(|g| g.as_str()).filter(|g| GROUPS.contains(g)) else { continue };
        let mut row = json!({ "templateIndex": ti, "group": group, "equipSlot": slot });
        for k in ["material", "dye", "variant"] {
            if let Some(v) = uint(it.get(k), 4095.0) {
                row[k] = json!(v);
            }
        }
        let ap = json!({ "templateIndex": ti, "group": group, "ap": it.get("ap").cloned().unwrap_or(Value::Null) });
        if let Some(a) = dfo_sysa::appearances::appearance_of(&ap) {
            (row["templateIndex"], row["material"], row["variant"]) = (json!(a.t), json!(a.m), json!(a.v));
        }
        let Some(mut l) = dfo_items::Item::from_value(&row).as_ref().and_then(crate::online::sheet::look_of) else {
            continue;
        };
        l.slot = slot as i32;
        items.push(dfo_intent::Item { worn: Some(slot as u8), look: Some(l), ..Default::default() });
    }
    Player { race, female, face, items, ..Default::default() }
}

/// pkg-dungeon: remotePlayers.js alphaBounds and cropRgba (bottom up): the figure out of a doll's panel, rows in
/// the billboard's order. None for an empty doll.
pub fn figure(rgba: &[u8], w: u32, h: u32) -> Option<(Vec<u8>, u32, u32)> {
    let (w, h) = (w as usize, h as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    let mut any = false;
    for y in 0..h {
        for x in 0..w {
            if rgba[(y * w + x) * 4 + 3] != 0 {
                (x0, y0, x1, y1, any) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y), true);
            }
        }
    }
    if !any {
        return None;
    }
    let (cw, ch) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut out = vec![0; cw * ch * 4];
    for y in 0..ch {
        let src = ((y0 + y) * w + x0) * 4;
        out[(ch - 1 - y) * cw * 4..(ch - y) * cw * 4].copy_from_slice(&rgba[src..src + cw * 4]);
    }
    Some((out, cw as u32, ch as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_peer_look_is_clamped_to_the_dolls_fields() {
        let look = serde_json::json!({ "race": "Nord", "gender": "female", "faceIndex": 40,
            "items": [{ "templateIndex": 999999, "group": "Armor", "equipSlot": 3 }, { "templateIndex": 1, "group": "Junk", "equipSlot": 3 }] });
        let p = peer_player(&look);
        assert_eq!((p.race.as_str(), p.female, p.face), ("Nord", true, 9));
        assert!(p.items.is_empty());
    }

    #[test]
    fn a_peer_weapon_and_hand_wraps_carry_the_templates_hands() {
        use dfo_items::weapons::HAND_WRAPS_TEMPLATE;
        let look = serde_json::json!({ "items": [
            { "templateIndex": 113, "group": "Weapons", "equipSlot": 22, "material": 2 },
            { "templateIndex": HAND_WRAPS_TEMPLATE, "group": "Weapons", "equipSlot": 23 }] });
        let p = peer_player(&look);
        let looks: Vec<_> = p.items.iter().filter_map(|i| i.look.as_ref()).collect();
        assert_eq!(looks.len(), 2);
        assert_eq!((looks[0].slot, looks[0].material), (22, 2));
        assert!(looks[1].hand_wraps);
    }

    #[test]
    fn a_figure_is_cropped_and_turned_bottom_up() {
        let mut rgba = vec![0u8; 3 * 3 * 4];
        rgba[(3 + 1) * 4 + 3] = 255;
        rgba[(2 * 3 + 1) * 4] = 7;
        rgba[(2 * 3 + 1) * 4 + 3] = 255;
        let (out, w, h) = figure(&rgba, 3, 3).unwrap();
        assert_eq!((w, h), (1, 2));
        assert_eq!(out[0], 7, "the bottom row first");
        assert!(figure(&[0; 4], 1, 1).is_none());
    }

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
