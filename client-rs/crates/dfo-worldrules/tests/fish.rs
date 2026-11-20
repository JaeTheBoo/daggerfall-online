//! The passive fish's species and placement against the JS: conformance/fixtures/wrules/fish.json.

mod common;

use common::{check, f, num};
use dfo_worldrules::fish::{self as fi, Column, Species, SpeciesArgs, WaterColumns};
use serde_json::{json, Value};

fn rolls(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        let x = *list.get(i).expect("the Rust drew more rolls than the JS");
        i += 1;
        x
    }
}

fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

fn nums(p: &[f64]) -> Value {
    Value::Array(p.iter().map(|x| num(*x)).collect())
}

fn species(i: &Value) -> &'static Species {
    &fi::catalog()[i.as_u64().unwrap() as usize]
}

fn set(v: &Value) -> Vec<&'static Species> {
    v.as_array().unwrap().iter().map(species).collect()
}

fn sp(s: &Species) -> Value {
    json!([
        num(s.template_index),
        s.item_name,
        num(s.texture_archive),
        num(s.texture_record),
        num(s.spawn_weight),
        num(s.billboard_height),
        num(s.billboard_aspect),
        s.texture_name,
        num(s.cruise_speed_multiplier),
        num(s.flee_speed_multiplier),
        num(s.min_school_size),
        num(s.max_school_size),
        num(s.min_height_multiplier),
        num(s.max_height_multiplier),
        num(s.flee_dart_hold_min),
        num(s.flee_dart_hold_max),
        s.biomes,
        num(s.min_depth_fraction),
        num(s.max_depth_fraction)
    ])
}

struct Sea;
impl WaterColumns for Sea {
    fn column(&self, x: f64, z: f64) -> Option<Column> {
        let d = ((x.floor().abs() * 7.0 + z.floor().abs() * 13.0) % 120.0) - 10.0;
        // As the JS: a NaN depth is a column.
        if d < 0.0 {
            None
        } else {
            Some(Column { ocean_y: 5.0, seafloor_y: 5.0 - d, depth: d })
        }
    }
    fn rendered_seafloor_y(&self, c: &Column, x: f64, _z: f64) -> f64 {
        c.seafloor_y + ((x * 3.0).floor().abs() % 3.0) * 0.25
    }
}

fn placed(p: Option<([f64; 3], Column)>) -> Value {
    p.map_or(Value::Null, |(pos, c)| json!({ "pos": nums(&pos), "depth": num(c.depth) }))
}

#[test]
fn fish_matches_js() {
    check("fish.json", 2000, |name, a| match name {
        "catalog" => Value::Array(fi::catalog().iter().map(sp).collect()),
        "passiveFishSpecies" => {
            let g = a[0].as_array().unwrap();
            let n = |i: usize| f(&g[i]);
            sp(&fi::passive_fish_species(&SpeciesArgs {
                template_index: n(0),
                item_name: g[1].as_str().unwrap(),
                texture_record: n(2),
                spawn_weight: n(3),
                billboard_height: n(4),
                billboard_aspect: n(5),
                texture_name: g[6].as_str().unwrap(),
                cruise_speed_multiplier: n(7),
                flee_speed_multiplier: n(8),
                min_school_size: n(9),
                max_school_size: n(10),
                biomes: n(11) as u32,
                min_depth_fraction: n(12),
                max_depth_fraction: n(13),
                min_height_multiplier: n(14),
                max_height_multiplier: n(15),
                flee_dart_hold_min: n(16),
                flee_dart_hold_max: n(17),
                texture_archive: fi::FISH_TEXTURE_ARCHIVE,
            }))
        }
        "speciesOfTemplate" => fi::species_of_template(f(&a[0])).map_or(Value::Null, |s| num(s.template_index)),
        "isFishTemplateIndex" => json!(fi::is_fish_template_index(f(&a[0]))),
        "climateToBiome" => json!(fi::climate_to_biome(f(&a[0]))),
        "depthWeight01" => num(fi::depth_weight01(species(&a[0]), f(&a[1]))),
        "effectiveWeight" => num(fi::effective_weight(species(&a[0]), f(&a[1]) as u32, f(&a[2]))),
        "pickSpecies" => fi::pick_species(&set(&a[1]), f(&a[2]), f(&a[3]), &mut rolls(&a[0]))
            .map_or(Value::Null, |s| num(s.template_index)),
        "pickSpeciesByWeight" => {
            fi::pick_species_by_weight(&set(&a[1]), &mut rolls(&a[0])).map_or(Value::Null, |s| num(s.template_index))
        }
        "insideUnitCircle" => nums(&fi::inside_unit_circle(&mut rolls(&a[0]))),
        "vector3Slerp" => nums(&fi::vector3_slerp(v3(&a[0]), v3(&a[1]), f(&a[2]))),
        "reflect3" => nums(&fi::reflect3(v3(&a[0]), v3(&a[1]))),
        "scaledAttemptsPerPixel" => num(fi::scaled_attempts_per_pixel(f(&a[0]))),
        "schoolRadius" => num(fi::school_radius(f(&a[0]))),
        "fishBillboardSize" => {
            let (w, h) = fi::fish_billboard_size(species(&a[0]), f(&a[1]));
            json!({ "w": num(w), "h": num(h) })
        }
        "resolveColumnRange" => match fi::resolve_column_range(&Sea, f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])) {
            None => Value::Null,
            Some(r) => json!({
                "minY": num(r.min_y), "maxY": num(r.max_y), "oceanY": num(r.ocean_y), "depth": num(r.column.depth)
            }),
        },
        "pickFishY" => fi::pick_fish_y(f(&a[1]), f(&a[2]), f(&a[3]), species(&a[4]), f(&a[5]), &mut rolls(&a[0]))
            .map_or(Value::Null, num),
        "resolveFishPosition" => {
            placed(fi::resolve_fish_position(&Sea, f(&a[1]), f(&a[2]), species(&a[3]), f(&a[4]), &mut rolls(&a[0])))
        }
        "pickSchoolmatePosition" => {
            let existing: Option<Vec<[f64; 3]>> = a[3].as_array().map(|e| e.iter().map(v3).collect());
            placed(fi::pick_schoolmate_position(&Sea, v3(&a[1]), f(&a[2]), existing.as_deref(), &mut rolls(&a[0])))
        }
        "rayUprightCapsule" => {
            match fi::ray_upright_capsule(v3(&a[0]), v3(&a[1]), f(&a[2]), v3(&a[3]), f(&a[4]), f(&a[5])) {
                None => Value::Null,
                Some(h) => json!({ "dist": num(h.dist), "normal": nums(&h.normal) }),
            }
        }
        "fishConsts" => json!([
            nums(&fi::FISH_TEMPLATE_INDICES),
            num(fi::FISH_ITEM_GROUP),
            num(fi::DEPTH_EDGE_SOFTNESS),
            num(fi::FISH_TEXTURE_ARCHIVE),
            num(fi::MAX_LIVE_FISH_LIMIT),
            num(fi::MINIMUM_SWIM_DEPTH)
        ]),
        "rangeInt" => num(fi::range_int(f(&a[1]), f(&a[2]), &mut rolls(&a[0]))),
        "rangeFloat" => num(fi::range_float(f(&a[1]), f(&a[2]), &mut rolls(&a[0]))),
        _ => panic!("unknown case {name}"),
    });
}
