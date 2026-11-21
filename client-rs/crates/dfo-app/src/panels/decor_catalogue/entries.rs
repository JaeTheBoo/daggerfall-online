//! decorCatalogue.js decorCatalogue and decorFlatLight: each collected piece filed as its kind, named, numbered
//! where a name is shared, and ordered by kind, then most common first.

use std::collections::HashMap;

use dfo_tail::decor::catalogue::{
    decor_kind_one, decor_what_kind, flat_base, flat_kind, light_name, model_kind, DECOR_KINDS, LIGHTS_ARCHIVE,
};
use serde_json::{json, Value};

use super::collect::{Collected, Piece};

/// improvedInteriorLighting.js IIL_FIREPLACE_MODELS.
const FIREPLACES: [i64; 2] = [41116, 41117];

fn from_rank(f: &str) -> u8 {
    match f {
        "room" => 0,
        "dungeon" => 1,
        "street" => 2,
        "nature" => 3,
        "mod" => 4,
        "modstreet" => 5,
        _ => 0,
    }
}
fn outside(f: &str) -> bool {
    matches!(f, "street" | "nature" | "modstreet")
}

/// `decorFlatLight(flat)`: a TEXTURE.210 light's colour, range and intensity within the piece law's bounds.
pub fn decor_flat_light(flat: [i64; 2]) -> Option<Value> {
    if flat[0] as f64 != LIGHTS_ARCHIVE {
        return None;
    }
    let (range, intensity, color) = dfo_scene::interior::interior_light_properties(flat[1].clamp(0, 65535) as u16);
    Some(json!({
        "color": color.map(|v| v.clamp(0.0, 1.0)),
        "range": range.clamp(1.0, 30.0),
        "intensity": intensity.clamp(0.05, 4.0),
    }))
}

struct Row<'a> {
    key: &'a str,
    c: &'a Piece,
    kind: &'static str,
    base: String,
    name: String,
}

fn kind_of(c: &Piece) -> &'static str {
    let mut kind = match (c.model, c.flat) {
        (Some(m), _) => model_kind(Some(&json!(m))),
        _ if c.person => "people",
        (None, Some([a, _])) => flat_kind(&json!(a)),
        _ => "decor",
    };
    let plain = kind == "furniture" || kind == "decor";
    let what = if plain && c.from != "mod" {
        match (c.model, c.flat) {
            (Some(m), _) => decor_what_kind(Some(&json!({ "model": m }))),
            (None, Some(f)) => decor_what_kind(Some(&json!({ "flat": f }))),
            _ => None,
        }
    } else {
        None
    };
    if let Some(w) = what {
        kind = w;
    } else if c.from == "dungeon" && plain {
        kind = "dungeon";
    } else if (c.from == "street" || c.from == "modstreet") && plain {
        kind = "outdoor";
    } else if c.from == "mod" && plain {
        kind = "mods";
    }
    if c.nature.is_some() {
        kind = "nature";
    }
    kind
}

fn own_name(c: &Piece, kind: &str) -> Option<String> {
    match (c.model, c.flat) {
        (Some(m), _) if kind == "storage" => {
            let n = dfo_sysb::swb::world_tooltips::house_container_name(m as f64);
            (n != dfo_sysb::swb::world_tooltips::INTERACT_TEXT).then(|| n.to_string())
        }
        (Some(_), _) if kind == "bed" => Some("Bed".into()),
        (Some(m), _) if FIREPLACES.contains(&m) => Some("Fireplace".into()),
        (Some(_), _) => None,
        (None, Some([_, r])) if kind == "light" => light_name(r as f64).map(str::to_string),
        (None, Some([a, r])) if kind == "nature" => {
            let base = c.nature.unwrap_or(a);
            if dfo_terrain::floracover::is_tree_record(base as u32, r as u32) {
                Some("Tree".into())
            } else {
                flat_base(&json!(a)).map(str::to_string)
            }
        }
        (None, Some([a, _])) => flat_base(&json!(a)).map(str::to_string),
        _ => None,
    }
}

fn id_order(c: &Piece) -> i64 {
    c.model.unwrap_or_else(|| c.flat.map_or(0, |[a, r]| a * 1000 + r))
}

/// `decorCatalogue(collected)`: the frozen entries (`key, model, flat, kind, name, count, storage, light, from,
/// outside, inRoom, nude, nature?`).
pub fn decor_catalogue(collected: &Collected) -> Vec<Value> {
    let mut rows: Vec<Row> = collected
        .iter()
        .map(|(key, c)| {
            let kind = kind_of(c);
            let base = own_name(c, kind).or_else(|| decor_kind_one(kind).map(str::to_string)).unwrap_or_default();
            Row { key, c, kind, base, name: String::new() }
        })
        .collect();
    // a name shared is numbered, place by place, in id order; the first place's lone piece keeps its bare name
    let mut by_base: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, r) in rows.iter().enumerate() {
        let g = match r.c.nature {
            Some(n) => format!("{}|{n}", r.base),
            None => r.base.clone(),
        };
        by_base.entry(g).or_default().push(i);
    }
    for list in by_base.values_mut() {
        list.sort_by_key(|&i| (from_rank(rows[i].c.from), id_order(rows[i].c)));
        let mut taken = 0;
        let mut i = 0;
        while i < list.len() {
            let f = from_rank(rows[list[i]].c.from);
            let j = i + list[i..].iter().take_while(|&&k| from_rank(rows[k].c.from) == f).count();
            let lone = taken == 0 && j - i == 1;
            for (n, &k) in list[i..j].iter().enumerate() {
                let r = &mut rows[k];
                r.name = if lone { r.base.clone() } else { format!("{} {}", r.base, taken + n + 1) };
            }
            taken += j - i;
            i = j;
        }
    }
    let kind_order = |k: &str| DECOR_KINDS.iter().position(|(id, _)| *id == k).unwrap_or(usize::MAX);
    rows.sort_by(|a, b| {
        kind_order(a.kind)
            .cmp(&kind_order(b.kind))
            .then(b.c.count.cmp(&a.c.count))
            .then(id_order(a.c).cmp(&id_order(b.c)))
    });
    rows.into_iter()
        .map(|r| {
            let c = r.c;
            let plain_in_room = !outside(c.from) || {
                let k = match (c.model, c.flat) {
                    (Some(m), _) => model_kind(Some(&json!(m))),
                    _ if c.person => "people",
                    (None, Some([a, _])) => flat_kind(&json!(a)),
                    _ => "decor",
                };
                k == "furniture" || k == "decor"
            };
            let mut e = json!({
                "key": r.key,
                "model": c.model,
                "flat": c.flat,
                "kind": r.kind,
                "name": r.name,
                "count": c.count,
                "storage": r.kind == "storage",
                "light": c.flat.and_then(decor_flat_light),
                "from": c.from,
                "outside": outside(c.from),
                "inRoom": plain_in_room,
                "nude": c.flat.is_some_and(|[a, r]| dfo_mobiles::nude_flats::is_nude_flat(a as i32, r as i32)),
            });
            if let Some(n) = c.nature {
                e["nature"] = json!(n);
            }
            e
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::decor_catalogue::{add_decor_nature, Collected};

    fn piece(model: Option<i64>, flat: Option<[i64; 2]>, from: &'static str, count: u32) -> Piece {
        Piece { model, flat, count, person: false, from, nature: None }
    }

    #[test]
    fn files_names_and_numbers() {
        let mut c = Collected::new();
        c.insert("m41000".into(), piece(Some(41000), None, "room", 5));
        c.insert("f210.3".into(), piece(None, Some([210, 3]), "room", 2));
        c.insert("f210.4".into(), piece(None, Some([210, 4]), "room", 1));
        c.insert("f205.1".into(), piece(None, Some([205, 1]), "room", 1));
        c.insert("f205.2".into(), piece(None, Some([205, 2]), "dungeon", 1));
        add_decor_nature(&mut c);
        let cat = decor_catalogue(&c);
        let by = |k: &str| cat.iter().find(|e| e["key"] == k).unwrap().clone();
        assert_eq!((by("m41000")["kind"].clone(), by("m41000")["name"].clone()), (json!("bed"), json!("Bed")));
        assert_eq!(by("f210.3")["name"], json!("Candle"));
        assert!(by("f210.3")["light"].is_object());
        // a room's lone Box keeps its bare name; the dungeon's is numbered after it
        assert_eq!((by("f205.1")["name"].clone(), by("f205.2")["name"].clone()), (json!("Box"), json!("Box 2")));
        assert_eq!(by("f504.12")["name"], json!("Tree 1"));
        assert_eq!(by("f504.12")["kind"], json!("nature"));
        assert_eq!(cat[0]["kind"], json!("bed"));
    }
}
