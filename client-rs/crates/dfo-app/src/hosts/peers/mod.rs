//! `src/net/remotePlayers.js` RemotePlayers on the page: the other players of my relay room, drawn where the relay's
//! play-out shows them (`peer.play.shown`, smoothed with the JS's own buffer in dfo-net `smooth::Play`).
//! - The 'Other players' card's sprite side (the JS default): each peer stands as its class's enemy sprite
//!   (`classMobileType`), a beast as the Werewolf or Wereboar, puppeted off its pose through the mobiles' path
//!   (crate::sprites): `mv` walks it, a change of `an` swings it.
//! - The doll side: each look's paper doll, dressed with the game server's kit (gsWearHost.js `dressedLook`, kept on
//!   `GsDisplay::dressed`), cropped to the figure and stood at the feet `PEER_HEIGHT` tall (`_composeDoll`).
//! - The names over them (`namePoints`): a head within NAME_RANGE, projected, sized by its depth (`nameScaleFor`).

use std::collections::HashMap;
use std::path::Path;

use dfo_assets::cifrci::CifRciFile;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_intent::{Look, Mobile, MobileAnim, MobileKind};
use dfo_render::{BillboardBatch, TexKey};
use dfo_ui::image::UiImage;
use dfo_ui::paperdoll::{compose, doll_plan, item_layer, Body, Layer, WornPiece};
use dfo_ui_social::names::NamePoint;
use serde_json::Value;

use crate::world::TextureData;

#[cfg(test)]
mod local;

/// The archive the peers' dolls are uploaded under (the JS's synthetic `PEER_ARCHIVE`; none of ARENA2's is this high).
pub const PEER_ARCHIVE: u16 = 9106;
/// `PEER_HEIGHT`: a doll stands the player's capsule tall.
pub const PEER_HEIGHT: f64 = 1.8;
/// `NAME_RANGE`: a name past this many metres (on the ground) is not drawn.
pub const NAME_RANGE: f64 = 60.0;
/// `NAME_SCALE_REF`, `NAME_SCALE_MIN`, `NAME_SCALE_MAX`: the size law's reference depth and bounds.
pub const NAME_SCALE_REF: f64 = 18.0;
pub const NAME_SCALE_MIN: f64 = 0.55;
pub const NAME_SCALE_MAX: f64 = 1.5;
/// `DOLLS_MAX`: the most dolls kept at once.
pub const DOLLS_MAX: usize = 64;
/// DFU's Thief class-enemy, `classMobileType`'s answer for a class it does not know.
const THIEF_MOBILE_TYPE: u16 = 138;
/// MobileTypes' Werewolf and Wereboar: a peer in beast form is the beast.
const WEREWOLF: u16 = 9;
const WEREBOAR: u16 = 14;
/// A peer's mobile id carries this bit: the server's foes never do.
const PEER_ID_BIT: u64 = 1 << 63;
/// `LOOK_GROUPS`: the item groups the doll art knows, in dfo_intent::Look's group order.
const LOOK_GROUPS: [&str; 5] = ["MensClothing", "WomensClothing", "Armor", "Weapons", "Jewellery"];
/// The equip table's slots (`createEquipTable`): a slot past it is dropped.
const EQUIP_SLOTS: u64 = 27;

/// `classMobileType(name)`: a career's class-enemy MobileType (128 Mage .. 145 Knight); Thief for no class or one
/// this build does not know.
pub fn class_mobile_type(class: Option<&str>) -> u16 {
    let t = class.filter(|c| !c.is_empty()).map_or(-1, dfo_realm::dex::enums::mobile_type);
    if (128..=145).contains(&t) {
        t as u16
    } else {
        THIEF_MOBILE_TYPE
    }
}

/// `nameScaleFor(depth)`: REF / depth, clamped; a point on the lens is as near as a point can be.
pub fn name_scale_for(depth: f64) -> f64 {
    if !depth.is_finite() || depth <= 0.0 {
        return NAME_SCALE_MAX;
    }
    (NAME_SCALE_REF / depth).clamp(NAME_SCALE_MIN, NAME_SCALE_MAX)
}

/// The mobile id a peer stands under in the mobiles' path (FNV-1a of its relay id, the peer bit set).
pub fn mobile_id(peer: &str) -> u64 {
    let h = peer.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    h | PEER_ID_BIT
}

/// One peer as this frame draws it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PeerRow {
    pub id: String,
    pub name: String,
    /// Its feet in the scene.
    pub feet: [f64; 3],
    pub yaw: f64,
    pub moving: bool,
    /// The pose's swing counter (`an`).
    pub an: i64,
    /// `wb`: 1 werewolf, 2 wereboar, 0 a person.
    pub beast: u8,
    /// Its look, dressed with the server's kit; Null before an introduction says it.
    pub look: Value,
    /// Renown (`lv`) and guild tag (`gt`), the relay's stamps.
    pub renown: Option<u32>,
    pub guild_tag: Option<String>,
}

/// The peers of the relay with a shown pose, as rows. `dressed` is GsDisplay::dressed (the looks worn, by relay id);
/// a peer missing from it takes its own look. `origin` is the open air's scene origin pixel (a cell room's pose is
/// the wire's native frame, world.js onlineToScene); None indoors, where the pose is the scene's.
pub fn peer_rows<'a>(
    peers: impl Iterator<Item = &'a dfo_net::relay::Peer>,
    dressed: &[(String, Value)],
    origin: Option<(i32, i32)>,
) -> Vec<PeerRow> {
    peers
        .filter_map(|p| {
            let s = &p.play.shown;
            let n = |k: &str| s.get(k).and_then(Value::as_f64);
            let at = [n("x")?, n("y")?, n("z")?];
            // shortcut: a concealed pose (`cv`, INVIS-LOOK) is not drawn; the JS draws it translucent in the blended
            // phase. Draw it veiled once the conceal mode is fed here.
            if (n("cv").unwrap_or(0.0) as i64) & 7 != 0 {
                return None;
            }
            let look = dressed.iter().find(|(id, _)| *id == p.id).map_or_else(|| p.look.clone(), |(_, l)| l.clone());
            Some(PeerRow {
                id: p.id.clone(),
                name: p.name.as_str().unwrap_or("").to_owned(),
                feet: origin.map_or(at, |o| crate::world::online::camp_to_scene(at, o)),
                yaw: n("yaw").unwrap_or(0.0),
                moving: n("mv").is_some_and(|m| m != 0.0),
                an: n("an").unwrap_or(0.0) as i64,
                beast: n("wb").map_or(0, |b| b as u8),
                look,
                renown: p.lv.as_f64().filter(|v| *v >= 0.0).map(|v| v as u32),
                guild_tag: p.gt.as_str().map(str::to_owned),
            })
        })
        .collect()
}

/// `peerStubEntity(look)`'s doll: race, sex, face and the worn pieces with their templates' pictures. A piece of a
/// group the doll does not know, past the equip table, or whose template the book lacks is dropped.
pub fn stub_doll(look: &Value) -> (String, bool, u8, Vec<Look>) {
    let race = look["race"].as_str().map_or("Breton".to_owned(), |r| r.chars().take(16).collect());
    let female = look["gender"].as_str() == Some("female");
    let face = look["faceIndex"].as_u64().filter(|f| *f <= 9).unwrap_or(0) as u8;
    let uint = |v: &Value, max: u64| v.as_u64().filter(|n| *n <= max);
    let mut slots = [false; EQUIP_SLOTS as usize];
    let mut worn = Vec::new();
    for it in look["items"].as_array().into_iter().flatten() {
        let (Some(ti), Some(slot)) = (uint(&it["templateIndex"], 65535), uint(&it["equipSlot"], EQUIP_SLOTS - 1))
        else {
            continue;
        };
        let Some(group) = LOOK_GROUPS.iter().position(|g| it["group"].as_str() == Some(g)) else { continue };
        let Some(t) = crate::itemart::rules().book.by_index(ti as f64) else { continue };
        // the first piece said for a slot wears it (`equip.slots[slot]` is set once)
        if std::mem::replace(&mut slots[slot as usize], true) {
            continue;
        }
        let n = |v: Option<f64>| v.unwrap_or(0.0) as i32;
        worn.push(Look {
            group: group as u8,
            template: ti as i32,
            archive: n(t.player_texture_archive),
            record: n(t.player_texture_record),
            variants: n(t.variants),
            draw_order: n(t.draw_order_or_effect),
            material: uint(&it["material"], 4095).map_or(0, |m| m as i32),
            variant: uint(&it["variant"], 4095).map_or(0, |m| m as i32),
            dye: uint(&it["dye"], 255).map(|d| d as u8),
            slot: slot as i32,
            ..Look::default()
        });
    }
    (race, female, face, worn)
}

/// `composeLook(entity).items` from a save: each worn piece (an `equipSlot`) with the doll's fields
/// (`LOOK_ITEM_FIELDS`) it carries, for the relay hello's look.
// shortcut: a weapon's glow (`glow`) and a worn appearance (`ap`) are left off, and a hidden cloak is not left out;
// add them when the client reads the glow and the appearances.
pub fn look_items(save: &Value) -> Value {
    const FIELDS: [&str; 6] = ["templateIndex", "group", "material", "dye", "variant", "equipSlot"];
    let worn = save["items"].as_array().into_iter().flatten().filter(|it| it["equipSlot"].is_number());
    let item = |it: &Value| {
        let o: serde_json::Map<String, Value> =
            FIELDS.iter().filter(|k| !it[**k].is_null()).map(|k| ((*k).to_owned(), it[*k].clone())).collect();
        Value::Object(o)
    };
    Value::Array(worn.map(item).collect())
}

/// The doll of a stub with no backdrop (`_composeDoll`'s `background: false`): the race's body, face and worn layers.
fn compose_stub(
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    pal: &DfPalette,
    stub: &(String, bool, u8, Vec<Look>),
) -> Option<UiImage> {
    let (race, female, face, worn) = stub;
    let [_, nude_name, clothed_name, face_name] = crate::doll::race_files(race, *female);
    let img = |name: &str| -> Option<Layer> {
        let f = ImgFile::load(&read(name)?, name, Some(pal.clone())).ok()?;
        let (x, y) = f.image_offset();
        Some(Layer {
            bmp: f.bitmap(0, 0).cloned().unwrap_or_default(),
            off: (x as i32, y as i32),
            dye: None,
            slot: None,
        })
    };
    let (nude, clothed) = (img(&nude_name)?, img(&clothed_name)?);
    let face_bytes = read(&face_name)?;
    let faces = CifRciFile::load(&face_bytes, &face_name, Some(pal.clone())).ok()?;
    let fi = i32::from(*face);
    let (fx, fy) = faces.offset(fi);
    let head = Layer {
        bmp: faces.bitmap(fi, 0).ok()?.unwrap_or_default(),
        off: (fx as i32, fy as i32),
        dye: None,
        slot: None,
    };
    let (_, morphology) = crate::doll::race_art(race);
    let pieces: Vec<WornPiece> = worn.iter().map(crate::doll::worn_piece).collect();
    let plan = doll_plan(&pieces, *female, morphology);
    let layer = |slot: i32, image: &dfo_ui::paperdoll::ItemImage| -> Option<Layer> {
        let name = tex_name(image.archive as u32);
        let bytes = read(&name)?;
        let tex = TextureFile::load(&bytes, &name, Some(pal.clone())).ok()?;
        item_layer(&tex, slot, image)
    };
    let items: Vec<Layer> = plan.items.iter().filter_map(|(slot, image)| layer(*slot, image)).collect();
    let cloak = plan.cloak.as_ref().and_then(|(slot, image)| layer(*slot, image));
    let body = Body { background: None, nude: &nude, clothed: &clothed, head: &head };
    Some(compose(pal, &body, cloak.as_ref(), &items, plan.chest_covered, plan.legs_covered, false).image)
}

/// `alphaBounds` + `cropRgba(.., { bottomUp: true })`: the figure's rows and columns with any alpha, cut out and
/// flipped bottom-up for the billboard. None for an empty picture.
pub fn crop_figure(img: &UiImage) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h) = (img.width as usize, img.height as usize);
    let alpha = |x: usize, y: usize| img.rgba[(y * w + x) * 4 + 3] != 0;
    let rows: Vec<usize> = (0..h).filter(|&y| (0..w).any(|x| alpha(x, y))).collect();
    let cols: Vec<usize> = (0..w).filter(|&x| (0..h).any(|y| alpha(x, y))).collect();
    let (&y0, &y1, &x0, &x1) = (rows.first()?, rows.last()?, cols.first()?, cols.last()?);
    let (cw, ch) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut out = Vec::with_capacity(cw * ch * 4);
    for y in (y0..=y1).rev() {
        out.extend_from_slice(&img.rgba[(y * w + x0) * 4..(y * w + x1 + 1) * 4]);
    }
    Some((cw as u32, ch as u32, out))
}

/// A composed doll on the GPU: its record under PEER_ARCHIVE and its size in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
struct DollArt {
    record: u16,
    size: [f32; 2],
}

/// The peers' host: this frame's rows, each peer's last swing counter, and the dolls by look.
pub struct Peers {
    /// The 'Other players' card's sprite side (`peerClassSprites`, on unless the player turned it off).
    pub sprites_on: bool,
    pub rows: Vec<PeerRow>,
    last_an: HashMap<String, i64>,
    /// Each look's doll (None: it could not be composed), with the frame it was last asked.
    dolls: HashMap<String, (Option<DollArt>, u64)>,
    next_record: u16,
    turn: u64,
    palette: Option<DfPalette>,
}

impl Default for Peers {
    fn default() -> Self {
        Peers {
            sprites_on: true,
            rows: Vec::new(),
            last_an: HashMap::new(),
            dolls: HashMap::new(),
            next_record: 0,
            turn: 0,
            palette: None,
        }
    }
}

impl Peers {
    /// This frame's rows; a peer gone takes its swing counter with it.
    pub fn set_rows(&mut self, rows: Vec<PeerRow>) {
        self.last_an.retain(|id, _| rows.iter().any(|r| r.id == *id));
        self.rows = rows;
    }

    /// The peer standing as a class or beast sprite (`_syncMobilePeer`'s choice), or None for the doll.
    fn mobile_type(&self, r: &PeerRow) -> Option<u16> {
        match r.beast {
            1 => Some(WEREWOLF),
            2 => Some(WEREBOAR),
            // a peer with no look yet keeps the doll until its look lands (AUDIT CONTRIB S1)
            _ if self.sprites_on && r.look.is_object() => Some(class_mobile_type(r.look["class"].as_str())),
            _ => None,
        }
    }

    /// The sprite peers as mobiles, for the mobiles' rebuild: `mv` walks, a change of `an` since the last rebuild
    /// swings (first sight is no swing). Call once a rebuild.
    pub fn mobiles(&mut self) -> Vec<Mobile> {
        let mut out = Vec::new();
        for r in &self.rows {
            let Some(mobile_type) = self.mobile_type(r) else { continue };
            let struck = self.last_an.insert(r.id.clone(), r.an).is_some_and(|was| was != r.an);
            let anim = match (struck, r.moving) {
                // the attack sequence's d100: the JS rolls it, a display pick either way
                (true, _) => MobileAnim::Attack { roll: (r.an.rem_euclid(100) + 1) as i32 },
                (_, true) => MobileAnim::Move,
                _ => MobileAnim::Idle,
            };
            let female = r.look["gender"].as_str() == Some("female");
            out.push(Mobile {
                id: mobile_id(&r.id),
                kind: MobileKind::Monster { mobile_type, female },
                anim,
                feet: r.feet.map(|v| v as f32),
                yaw: r.yaw as f32,
            });
        }
        out
    }

    /// The doll peers' billboards: a look composed the first time it is worn (new pictures to `upload`), stood at
    /// the feet. A beast whose sprite is not up draws nothing (BEAST-PEER): a beast is never the person.
    pub fn dolls(&mut self, arena2: Option<&Path>, upload: &mut Vec<TextureData>) -> Vec<BillboardBatch> {
        self.turn += 1;
        let mut out = Vec::new();
        let rows: Vec<PeerRow> = self.rows.iter().filter(|r| self.mobile_type(r).is_none()).cloned().collect();
        for r in rows {
            let key = r.look.to_string();
            if !self.dolls.contains_key(&key) {
                let art = arena2.and_then(|a| self.compose(a, &r.look, upload));
                self.dolls.insert(key.clone(), (art, self.turn));
                self.evict();
            }
            let Some(entry) = self.dolls.get_mut(&key) else { continue };
            entry.1 = self.turn;
            let Some(art) = entry.0 else { continue };
            out.push(BillboardBatch {
                texture: TexKey::new(PEER_ARCHIVE, art.record, 0),
                size: art.size,
                bases: vec![r.feet.map(|v| v as f32)],
            });
        }
        out
    }

    fn compose(&mut self, arena2: &Path, look: &Value, upload: &mut Vec<TextureData>) -> Option<DollArt> {
        if self.palette.is_none() {
            let bytes = dfo_scene::build::read_arena2(arena2, "ART_PAL.COL").ok()?;
            self.palette = DfPalette::from_file(&bytes, "ART_PAL.COL").ok();
        }
        let read = |name: &str| dfo_scene::build::read_arena2(arena2, name).ok();
        let img = compose_stub(&read, self.palette.as_ref()?, &stub_doll(look))?;
        let (w, h, rgba) = crop_figure(&img)?;
        let record = self.next_record;
        self.next_record = self.next_record.wrapping_add(1);
        upload.push(TextureData::plain(TexKey::new(PEER_ARCHIVE, record, 0), w, h, rgba));
        let size = [(PEER_HEIGHT * f64::from(w) / f64::from(h)) as f32, PEER_HEIGHT as f32];
        Some(DollArt { record, size })
    }

    /// SLAM7: past DOLLS_MAX the doll asked longest ago goes (its record is not reused before the counter wraps).
    fn evict(&mut self) {
        while self.dolls.len() > DOLLS_MAX {
            let Some(old) = self.dolls.iter().min_by_key(|(_, (_, t))| *t).map(|(k, _)| k.clone()) else { return };
            self.dolls.remove(&old);
        }
    }

    /// `namePoints`: each peer's head within NAME_RANGE of the eye on the ground, on the screen in window pixels
    /// (`project` a scene point's share of a `w` x `h` window, None behind the eye), sized by its depth along `fwd`.
    // shortcut: the head is PEER_HEIGHT over the feet for a sprite too (the JS reads the frame's own height), no wall
    // test (`sightBlockedBy`), and the lens scale is 1; read the sprite's height and the collider when they reach here.
    pub fn name_points(
        &self,
        eye: [f64; 3],
        fwd: [f64; 3],
        w: f64,
        h: f64,
        project: &dyn Fn([f64; 3]) -> Option<[f64; 2]>,
    ) -> Vec<NamePoint> {
        let mut out = Vec::new();
        for r in &self.rows {
            let f = r.feet;
            let (dx, dz) = (f[0] - eye[0], f[2] - eye[2]);
            if dx * dx + dz * dz > NAME_RANGE * NAME_RANGE {
                continue;
            }
            let head = [f[0], f[1] + PEER_HEIGHT, f[2]];
            let Some([sx, sy]) = project(head) else { continue };
            let (x, y) = (sx * w, sy * h);
            if x < -200.0 || x > w + 200.0 || y < -50.0 || y > h + 50.0 {
                continue;
            }
            let depth = (0..3).map(|k| (head[k] - eye[k]) * fwd[k]).sum::<f64>();
            out.push(NamePoint {
                id: r.id.clone(),
                name: r.name.clone(),
                x,
                y,
                scale: name_scale_for(depth),
                renown: r.renown,
                guild_tag: r.guild_tag.clone(),
                ..NamePoint::default()
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_class_names_its_sprite_and_anything_else_is_the_thief() {
        assert_eq!(class_mobile_type(Some("Mage")), 128);
        assert_eq!(class_mobile_type(Some("Knight")), 145);
        assert_eq!(class_mobile_type(Some("Rat")), THIEF_MOBILE_TYPE);
        assert_eq!(class_mobile_type(Some("Knight_CityWatch")), THIEF_MOBILE_TYPE);
        assert_eq!(class_mobile_type(None), THIEF_MOBILE_TYPE);
    }

    #[test]
    fn the_name_size_halves_with_twice_the_depth_inside_its_band() {
        assert_eq!(name_scale_for(18.0), 1.0);
        assert_eq!(name_scale_for(36.0), 0.5_f64.max(NAME_SCALE_MIN));
        assert_eq!(name_scale_for(0.0), NAME_SCALE_MAX);
        assert_eq!(name_scale_for(1000.0), NAME_SCALE_MIN);
    }

    #[test]
    fn a_swing_is_a_change_of_an_never_its_first_sight() {
        let mut p = Peers::default();
        let row = |an: i64, mv: bool| PeerRow {
            id: "p1".into(),
            an,
            moving: mv,
            look: json!({ "class": "Warrior", "gender": "female" }),
            ..PeerRow::default()
        };
        p.set_rows(vec![row(4, false)]);
        let m = p.mobiles();
        assert_eq!(m[0].anim, MobileAnim::Idle, "first sight");
        assert_eq!(m[0].kind, MobileKind::Monster { mobile_type: 144, female: true });
        assert_ne!(m[0].id & PEER_ID_BIT, 0);
        p.set_rows(vec![row(5, true)]);
        assert_eq!(p.mobiles()[0].anim, MobileAnim::Attack { roll: 6 });
        p.set_rows(vec![row(5, true)]);
        assert_eq!(p.mobiles()[0].anim, MobileAnim::Move);
    }

    #[test]
    fn the_doll_side_takes_a_peer_without_a_look_or_with_sprites_off_and_a_beast_never() {
        let mut p = Peers::default();
        let row = |id: &str, look: Value, beast: u8| PeerRow { id: id.into(), look, beast, ..PeerRow::default() };
        p.set_rows(vec![row("a", Value::Null, 0), row("b", json!({ "class": "Bard" }), 0), row("c", Value::Null, 1)]);
        let ids: Vec<u64> = p.mobiles().iter().map(|m| m.id).collect();
        assert_eq!(ids, vec![mobile_id("b"), mobile_id("c")]);
        p.sprites_on = false;
        assert_eq!(p.mobiles().len(), 1, "the beast stays the beast");
    }

    #[test]
    fn the_stub_keeps_known_groups_in_the_table_and_the_first_piece_a_slot() {
        let look = json!({ "race": "Nord", "gender": "female", "faceIndex": 3, "items": [
            { "templateIndex": 102, "group": "Armor", "equipSlot": 9, "material": 512 },
            { "templateIndex": 103, "group": "Armor", "equipSlot": 9 },
            { "templateIndex": 102, "group": "Potions", "equipSlot": 10 },
            { "templateIndex": 102, "group": "Armor", "equipSlot": 40 }
        ]});
        let (race, female, face, worn) = stub_doll(&look);
        assert_eq!((race.as_str(), female, face), ("Nord", true, 3));
        assert_eq!(worn.len(), 1);
        assert_eq!((worn[0].template, worn[0].slot, worn[0].material, worn[0].group), (102, 9, 512, 2));
        assert_eq!(stub_doll(&Value::Null).0, "Breton");
    }

    #[test]
    fn the_hellos_look_carries_the_worn_pieces_doll_fields() {
        let save = json!({ "items": [
            { "id": 1, "group": "Armor", "templateIndex": 102, "material": 513, "equipSlot": 18, "stackCount": 1 },
            { "id": 2, "group": "Weapons", "templateIndex": 120 }
        ]});
        let want = json!([{ "group": "Armor", "templateIndex": 102, "material": 513, "equipSlot": 18 }]);
        assert_eq!(look_items(&save), want);
        assert_eq!(look_items(&Value::Null), json!([]));
    }

    #[test]
    fn the_crop_cuts_to_the_figure_and_turns_it_bottom_up() {
        // a 3x3 picture with alpha at (1,0) and (1,1) only
        let mut rgba = vec![0u8; 3 * 3 * 4];
        rgba[(1) * 4..(1) * 4 + 4].copy_from_slice(&[10, 0, 0, 255]);
        rgba[(3 + 1) * 4..(3 + 1) * 4 + 4].copy_from_slice(&[20, 0, 0, 255]);
        let (w, h, out) = crop_figure(&UiImage { width: 3, height: 3, rgba }).expect("a figure");
        assert_eq!((w, h), (1, 2));
        assert_eq!((out[0], out[4]), (20, 10), "the bottom row first");
        assert!(crop_figure(&UiImage { width: 2, height: 2, rgba: vec![0; 16] }).is_none());
    }

    #[test]
    fn a_name_is_a_projected_head_inside_the_range() {
        let mut p = Peers::default();
        let row =
            |id: &str, z: f64| PeerRow { id: id.into(), name: id.into(), feet: [0.0, 0.0, z], ..PeerRow::default() };
        p.set_rows(vec![row("near", 18.0), row("far", 70.0)]);
        let project = |q: [f64; 3]| Some([0.5, 0.5 - q[1] / 100.0]);
        let pts = p.name_points([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 800.0, 600.0, &project);
        assert_eq!(pts.len(), 1);
        assert_eq!((pts[0].id.as_str(), pts[0].x), ("near", 400.0));
        assert!((pts[0].y - (0.5 - PEER_HEIGHT / 100.0) * 600.0).abs() < 1e-9);
        assert!((pts[0].scale - NAME_SCALE_REF / 18.0).abs() < 1e-9);
    }
}
