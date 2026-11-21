//! Port of src/world/dungeon/curatedRecords.js, its shipped list, and of src/world/dungeon/curatedBlocks.js: the curated
//! delve blocks' records (src/assets/delve/, the lab's export), each checked by the record law (dfo-worldrules
//! `curated_records::curated_record_error`, curatedRecordError) and against the ones before it - number 0 (the lab's
//! draft) never ships, and an id or a number twice stops the list by name. [`curated_block_of`] makes a record's block
//! of its base (its drops taken out, its adds laid in) and [`curated_anchors`] places its anchors in a laid dungeon.

use crate::mesh::js_hypot;
use crate::GLOBAL_SCALE;
use dfo_assets::blocks::{
    RdbActionResource, RdbBlock, RdbFlatResource, RdbLightResource, RdbModelReference, RdbModelResource, RdbObject,
    RdbObjectRoot, RdbResources, RDB_RESOURCE_FLAT, RDB_RESOURCE_LIGHT, RDB_RESOURCE_MODEL, ROTATION_DIVISOR,
};
use dfo_js::round;
use dfo_worldrules::curated_records as law;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::OnceLock;

/// CURATED_BLOCK_INDEX: a curated block's index is this plus its number.
pub const CURATED_BLOCK_INDEX: usize = 907_000;
/// CURATED_POSITION / CURATED_POSITION_STEP: a curated block's record position, past every BSA's.
pub const CURATED_POSITION: usize = 1 << 36;
pub const CURATED_POSITION_STEP: usize = 1 << 28;
/// CURATED_ADD_POSITION: an added object's position is this plus its place in the record's adds.
pub const CURATED_ADD_POSITION: usize = 0x7f00_0000;
/// The editor's flat archive (its markers).
const EDITOR_ARCHIVE: u16 = 199;

/// A piece a record takes out of its base block: a model, a marker or a flat (record -1 for any), at a place within `r`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Drop {
    pub model: Option<u32>,
    pub marker: Option<String>,
    pub flat: Option<[i64; 2]>,
    pub at: [f64; 3],
    pub r: f64,
}
/// A piece a record adds: a model (turned by `rot`, degrees), a flat (archive, record), an editor marker (a foe's with
/// its mobile) or a light (its reach, metres).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Add {
    pub model: Option<u32>,
    pub flat: Option<[u16; 2]>,
    pub marker: Option<String>,
    pub mobile: Option<u16>,
    pub light: Option<f64>,
    pub rot: Option<[f64; 3]>,
    pub at: [f64; 3],
}
/// A site's anchor: its kind, its place, its reach and its vault.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Anchor {
    pub kind: String,
    pub at: [f64; 3],
    pub r: f64,
    pub vault: [f64; 3],
}
/// One curated block: its id and number, the RDB it is made from, the dungeon types it stands in, and its edits.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CuratedRecord {
    pub id: String,
    pub n: u32,
    pub base: String,
    pub types: Vec<u32>,
    #[serde(default)]
    pub drop: Vec<Drop>,
    #[serde(default)]
    pub add: Vec<Add>,
    #[serde(default)]
    pub anchors: Vec<Anchor>,
}

/// checkedRecords: each record parsed and checked by the law and against the ones before it; the first refusal by
/// name.
pub fn checked_records(sources: &[&str]) -> Result<Vec<CuratedRecord>, String> {
    let list = sources
        .iter()
        .map(|s| serde_json::from_str::<Value>(s).map_err(|e| format!("curated block ?: {e}")))
        .collect::<Result<Vec<_>, _>>()?;
    typed(law::checked_records(list)?)
}
fn typed(list: Vec<Value>) -> Result<Vec<CuratedRecord>, String> {
    list.into_iter().map(|v| serde_json::from_value(v).map_err(|e| format!("curated block ?: {e}"))).collect()
}

/// CURATED_RECORDS: the blocks that ship (dfo-worldrules lists and checks the files).
pub fn curated_records() -> &'static [CuratedRecord] {
    static R: OnceLock<Vec<CuratedRecord>> = OnceLock::new();
    R.get_or_init(|| typed(law::curated_records().to_vec()).expect("the shipped curated records check"))
}

/// curatedBlockName: a curated block's own name.
pub fn curated_block_name(n: u32) -> String {
    format!("NDLV{n:04}.RDB")
}
/// curatedByName: a block's curated record by its name, among `records`.
pub fn curated_by_name<'a>(name: &str, records: &'a [CuratedRecord]) -> Option<&'a CuratedRecord> {
    records.iter().find(|r| curated_block_name(r.n) == name)
}
/// isCuratedName: whether a block's name has a curated one's shape.
pub fn is_curated_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() == 12 && name.starts_with("NDLV") && b[4..8].iter().all(u8::is_ascii_digit) && name.ends_with(".RDB")
}
/// lightRadiusOf: a light's reach in metres as the block's radius units.
pub fn light_radius_of(m: f64) -> u16 {
    round(m / (GLOBAL_SCALE * 3.0)) as u16
}

/// The editor marker's flat record (CURATED_MARKERS).
fn marker_record(name: &str) -> Option<i64> {
    law::CURATED_MARKERS.iter().find(|m| m.0 == name).map(|m| i64::from(m.1))
}
/// The base's objects that act or that an action names: never dropped, so no chain is broken and no way is shut.
fn linked_of(rdb: &RdbBlock) -> HashSet<i64> {
    let mut linked = HashSet::new();
    for o in rdb.object_root_list.iter().flat_map(|g| g.rdb_objects.iter().flatten()) {
        let a = &o.resources.model_resource.action_resource;
        let f = &o.resources.flat_resource;
        if o.object_type == RDB_RESOURCE_MODEL {
            if a.flags != 0 || a.next_object_offset > 0 || a.previous_object_offset > 0 {
                linked.insert(o.position as i64);
            }
            if a.next_object_offset > 0 {
                linked.insert(i64::from(a.next_object_offset));
            }
            if a.previous_object_offset > 0 {
                linked.insert(a.previous_object_offset);
            }
        }
        if o.object_type == RDB_RESOURCE_FLAT && (f.action > 0 || f.next_object_offset > 0) {
            linked.insert(o.position as i64);
            if f.next_object_offset > 0 {
                linked.insert(i64::from(f.next_object_offset));
            }
        }
    }
    linked
}
/// Whether a drop names this object: its model's id, its flat (any record of the archive at -1), or its marker.
fn takes(d: &Drop, o: &RdbObject, rdb: &RdbBlock) -> bool {
    if let Some(model) = d.model {
        return o.object_type == RDB_RESOURCE_MODEL
            && rdb
                .model_reference_list
                .get(o.resources.model_resource.model_index as usize)
                .is_some_and(|m| m.model_id_num == model);
    }
    if o.object_type != RDB_RESOURCE_FLAT {
        return false;
    }
    let f = &o.resources.flat_resource;
    let [archive, record] = match d.flat {
        Some(f) => f,
        None => [i64::from(EDITOR_ARCHIVE), d.marker.as_deref().and_then(marker_record).unwrap_or(i64::MIN)],
    };
    i64::from(f.texture_archive) == archive && (record == -1 || i64::from(f.texture_record) == record)
}
/// An action that does nothing, as the JS writes one (its offsets 0, not the reader's -1).
fn action_none() -> RdbActionResource {
    RdbActionResource { previous_object_offset: 0, next_object_index: 0, ..RdbActionResource::default() }
}
fn model_none() -> RdbModelResource {
    RdbModelResource { action_resource: action_none(), ..RdbModelResource::default() }
}
fn flat_of(archive: u16, record: u16, mobile: u16) -> RdbFlatResource {
    RdbFlatResource {
        texture_bitfield: ((u32::from(archive) << 7) | u32::from(record & 0x7f)) as u16, // the JS's & 0xffff
        texture_archive: archive,
        texture_record: record,
        faction_or_mobile_id: mobile,
        next_object_offset: -1,
        ..RdbFlatResource::default()
    }
}

/// curatedBlockOf: the base's RDB as the record makes it - the base's objects within a drop taken out (an object an
/// action names is kept), each add laid as an object of its own (a model's id joining the reference list, a light a
/// Light resource), in a root of its own. The block's own index and position are [`CURATED_BLOCK_INDEX`] and
/// [`CURATED_POSITION`] on its number.
pub fn curated_block_of(rdb: &RdbBlock, rec: &CuratedRecord) -> RdbBlock {
    let linked = linked_of(rdb);
    let dropped = |o: &RdbObject| {
        let m = [o.x_pos as f64 * GLOBAL_SCALE, -o.y_pos as f64 * GLOBAL_SCALE, o.z_pos as f64 * GLOBAL_SCALE];
        !linked.contains(&(o.position as i64))
            && rec
                .drop
                .iter()
                .any(|d| takes(d, o, rdb) && js_hypot(&[m[0] - d.at[0], m[1] - d.at[1], m[2] - d.at[2]]) <= d.r)
    };
    let mut refs = rdb.model_reference_list.clone();
    let mut ref_of = |id: u32| {
        // a described reference means more (`DOR`: an action door)
        refs.iter().position(|m| m.model_id_num == id && m.description.is_empty()).unwrap_or_else(|| {
            refs.push(RdbModelReference { model_id: id.to_string(), model_id_num: id, description: String::new() });
            refs.len() - 1
        })
    };
    let added: Vec<RdbObject> = rec
        .add
        .iter()
        .enumerate()
        .map(|(k, a)| {
            let u = |v: f64| round(v / GLOBAL_SCALE) as i32;
            let mut o = RdbObject {
                position: CURATED_ADD_POSITION + k,
                next: 0,
                previous: 0,
                index: k,
                x_pos: u(a.at[0]),
                y_pos: u(-a.at[1]),
                z_pos: u(a.at[2]),
                object_type: RDB_RESOURCE_FLAT,
                resource_offset: 0,
                resources: RdbResources {
                    model_resource: model_none(),
                    flat_resource: flat_of(0, 0, 0),
                    light_resource: RdbLightResource::default(),
                },
            };
            if let Some(model) = a.model {
                let [rx, ry, rz] = a.rot.unwrap_or([0.0; 3]).map(|deg| round(-deg * ROTATION_DIVISOR) as i32);
                o.object_type = RDB_RESOURCE_MODEL;
                o.resources.model_resource = RdbModelResource {
                    x_rotation: rx,
                    y_rotation: ry,
                    z_rotation: rz,
                    model_index: ref_of(model) as u16,
                    ..model_none()
                };
            } else if let Some(light) = a.light {
                o.object_type = RDB_RESOURCE_LIGHT;
                o.resources.light_resource.radius = light_radius_of(light);
            } else {
                let [archive, record] = a.flat.unwrap_or_else(|| {
                    [EDITOR_ARCHIVE, a.marker.as_deref().and_then(marker_record).unwrap_or(0) as u16]
                });
                o.resources.flat_resource = flat_of(archive, record, a.mobile.unwrap_or(0));
            }
            o
        })
        .collect();
    let mut roots: Vec<RdbObjectRoot> = rdb
        .object_root_list
        .iter()
        .map(|g| RdbObjectRoot {
            root_offset: g.root_offset,
            rdb_objects: g.rdb_objects.as_ref().map(|l| l.iter().filter(|o| !dropped(o)).cloned().collect()),
        })
        .collect();
    roots.push(RdbObjectRoot { root_offset: 0, rdb_objects: Some(added) });
    RdbBlock { model_reference_list: refs, object_root_list: roots, ..rdb.clone() }
}

/// One anchor of a laid dungeon (curatedAnchors' row): in the dungeon's frame, with its record's id.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedAnchor {
    pub kind: String,
    pub r: f64,
    pub at: [f64; 3],
    pub vault: [f64; 3],
    pub id: String,
}

/// curatedAnchors: each curated block's anchors in the dungeon's frame (its origin added), in block order. `blocks`
/// are the layout's names and origins (x, z).
pub fn curated_anchors(blocks: &[(&str, [f64; 2])], records: &[CuratedRecord]) -> Vec<PlacedAnchor> {
    let mut out = Vec::new();
    for &(name, [ox, oz]) in blocks {
        let Some(rec) = is_curated_name(name).then(|| curated_by_name(name, records)).flatten() else { continue };
        for a in &rec.anchors {
            out.push(PlacedAnchor {
                kind: a.kind.clone(),
                r: a.r,
                at: [a.at[0] + ox, a.at[1], a.at[2] + oz],
                vault: [a.vault[0] + ox, a.vault[1], a.vault[2] + oz],
                id: rec.id.clone(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_ship_the_mine_gallery_second() {
        let r = curated_records();
        assert_eq!(
            r.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
            ["crypt-hall", "mine-gallery", "desecrated-chapel", "throne-hall"]
        );
        let mine = &r[1];
        assert_eq!((mine.n, mine.base.as_str(), &mine.types[..]), (2, "W0000016.RDB", &[5u32][..]));
        assert_eq!(mine.drop[2].marker.as_deref(), Some("enemy"));
        assert_eq!(mine.add[11].light, Some(5.0));
        assert_eq!(mine.anchors[0].vault, [6.2, 32.0, 16.0]);
    }

    #[test]
    fn a_draft_a_twin_or_a_refused_record_is_named() {
        let a = r#"{"id":"aaa","n":1,"base":"N0000001.RDB","types":[1]}"#;
        assert_eq!(
            checked_records(&[r#"{"id":"ddd","n":0,"base":"N0000001.RDB","types":[1]}"#]).unwrap_err(),
            "curated block ddd: n: 0 is the lab's draft"
        );
        assert_eq!(checked_records(&[a, a]).unwrap_err(), "curated block aaa: id: twice");
        assert_eq!(
            checked_records(&[a, r#"{"id":"bbb","n":1,"base":"N0000001.RDB","types":[1]}"#]).unwrap_err(),
            "curated block bbb: n: twice"
        );
        assert_eq!(
            checked_records(&[r#"{"id":"ccc","n":2,"base":"x","types":[1]}"#]).unwrap_err(),
            "curated block ccc: base: an interior block of BLOCKS.BSA (N or W, seven digits)"
        );
    }

    #[test]
    fn names_and_anchors() {
        assert!(is_curated_name("NDLV0004.RDB") && !is_curated_name("NDLV04.RDB") && !is_curated_name("N0000004.RDB"));
        let laid = [("N0000001.RDB", [0.0, 0.0]), ("NDLV0004.RDB", [51.2, -51.2])];
        let a = curated_anchors(&laid, curated_records());
        // throne-hall: { kind: weighing, at: [41.6, 25.6, 7.6], r: 4, vault: [41.6, 25.6, 4.2] }
        assert_eq!(a.len(), 1);
        assert_eq!((a[0].kind.as_str(), a[0].r, a[0].id.as_str()), ("weighing", 4.0, "throne-hall"));
        assert_eq!(a[0].at, [41.6 + 51.2, 25.6, 7.6 - 51.2]);
        assert_eq!(a[0].vault, [41.6 + 51.2, 25.6, 4.2 - 51.2]);
        assert_eq!(light_radius_of(5.0), 67);
    }
}
