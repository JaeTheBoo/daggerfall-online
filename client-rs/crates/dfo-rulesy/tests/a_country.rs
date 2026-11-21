//! tamrielCountry.js against the JS (conformance/dfo-rulesy/a_country.mjs): the ids, the Bay's count and land, the rates,
//! the pick and what a pixel stands past the Bay (the Ghostfence's block among them), and every kind's name.
mod common;

use std::collections::{BTreeMap, HashMap};

use common::{cases, check, f};
use dfo_js::hash32;
use dfo_rulesy::country::*;
use serde_json::{json, Value};

/// A JS Map written as [[key, value]] in insertion order, as rows sorted by key (the Rust keeps a BTreeMap).
fn sorted(v: &Value) -> Value {
    let mut rows = v.as_array().unwrap().clone();
    rows.sort_by(|a, b| f(&a[0]).total_cmp(&f(&b[0])));
    Value::Array(rows)
}

fn counts_of(v: &Value) -> Counts {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let row = r[1].as_array().unwrap().iter().map(|k| (f(&k[0]) as u32, f(&k[1]) as u32)).collect();
            (f(&r[0]) as i64, row)
        })
        .collect()
}

fn land_of(v: &Value) -> BTreeMap<i64, u32> {
    v.as_array().unwrap().iter().map(|r| (f(&r[0]) as i64, f(&r[1]) as u32)).collect()
}

fn rates_json(r: &Rates) -> Value {
    Value::Array(
        r.iter().map(|(c, steps)| json!([c, steps.iter().map(|(t, x)| json!([t, x])).collect::<Vec<_>>()])).collect(),
    )
}

fn climate(x: i64, y: i64) -> i64 {
    223 + i64::from(hash32(&[5.0, (x >> 4) as f64, (y >> 4) as f64]) % 6)
}

#[test]
fn country_matches_js() {
    let all = cases("a_country");
    let mut seen = 0;
    for c in &all {
        let (name, args, want) = (c[0].as_str().unwrap(), &c[1], &c[2]);
        let got = match name {
            "consts" => {
                let frames: serde_json::Map<String, Value> =
                    COUNTRY_TYPES.iter().map(|t| (t.to_string(), json!(country_name_frames(*t)))).collect();
                json!({
                    "COUNTRY_SALT": COUNTRY_SALT, "COUNTRY_TYPES": COUNTRY_TYPES, "COUNTRY_LANE": COUNTRY_LANE,
                    "COUNTRY_LANES": COUNTRY_LANES, "COUNTRY_INDEX_BASE": COUNTRY_INDEX_BASE,
                    "COUNTRY_GRID": { "x0": GRID_X0, "y0": GRID_Y0, "wBits": GRID_W_BITS, "h": GRID_H },
                    "LAIR_LANE": LAIR_LANE, "WATER_BYTE": WATER_BYTE, "TEMPLE_EPITHETS": TEMPLE_EPITHETS,
                    "TEMPLE_NOUNS": TEMPLE_NOUNS, "TEMPLE_GODS": TEMPLE_GODS, "TAVERN_KINDS": TAVERN_KINDS,
                    "COUNTRY_NAME_FRAMES": frames, "tavernsA": TAVERNS_A.to_vec(), "tavernsB": TAVERNS_B.to_vec(),
                })
            }
            "ids" => {
                let (x, y) = (f(&args[0]), f(&args[1]));
                let n = country_ordinal(x, y);
                let id = (n >= 0).then(|| json!(country_place_id(n)));
                let index = (n >= 0).then(|| json!(country_location_index(n)));
                json!({ "n": n, "id": id, "index": index, "seed": country_name_seed(x, y), "roll": country_roll(x, y) })
            }
            "countryPixelOfId" => json!(country_pixel_of_id(f(&args[0])).map(|(x, y)| json!({ "x": x, "y": y }))),
            "isCountryPlaceId" => json!(is_country_place_id(f(&args[0]))),
            "countryCounts" => {
                let t: Vec<(u32, i64, i64)> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| (f(&r[0]) as u32, f(&r[1]) as i64, f(&r[2]) as i64))
                    .collect();
                let counts = country_counts(&t, climate);
                let rows: Vec<Value> = counts
                    .iter()
                    .map(|(c, row)| json!([c, row.iter().map(|(k, n)| json!([k, n])).collect::<Vec<_>>()]))
                    .collect();
                // each climate's row sorted by kind on both sides
                let norm = |v: &Value| {
                    Value::Array(sorted(v).as_array().unwrap().iter().map(|r| json!([r[0], sorted(&r[1])])).collect())
                };
                check(name, args, &norm(&Value::Array(rows)), &norm(want));
                seen += 1;
                continue;
            }
            "bayLand" => {
                let land =
                    bay_land(climate, |x, y, c| c == 223 || hash32(&[6.0, x as f64, y as f64]).is_multiple_of(7));
                check(name, args, &json!(land.iter().map(|(c, n)| json!([c, n])).collect::<Vec<_>>()), &sorted(want));
                seen += 1;
                continue;
            }
            "countryRates" | "countryRates.types" => {
                let types: Vec<u32> = if name == "countryRates" {
                    COUNTRY_TYPES.to_vec()
                } else {
                    args[2].as_array().unwrap().iter().map(|t| f(t) as u32).collect()
                };
                let r = country_rates(&counts_of(&args[0]), &land_of(&args[1]), &types);
                check(name, args, &rates_json(&r), &sorted(want));
                seen += 1;
                continue;
            }
            "pick" => {
                let rates: Rates = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        let steps = r[1].as_array().unwrap().iter().map(|s| (f(&s[0]) as u32, f(&s[1]))).collect();
                        (f(&r[0]) as i64, steps)
                    })
                    .collect();
                let lens: BTreeMap<u32, usize> =
                    args[1].as_array().unwrap().iter().map(|r| (f(&r[0]) as u32, f(&r[1]) as usize)).collect();
                let rows = want.as_array().unwrap();
                let at: HashMap<(i64, i64), &Value> =
                    rows.iter().map(|r| ((f(&r[0]) as i64, f(&r[1]) as i64), r)).collect();
                let climate_at = |x: i64, y: i64| f(&at[&(x, y)][2]) as i64;
                let height_at = |x: i64, y: i64| f(&at[&(x, y)][3]);
                let ground = |x: i64, y: i64| at[&(x, y)][4].as_bool().unwrap();
                let inside = |x: i64, y: i64| at[&(x, y)][5].as_bool().unwrap();
                let roll = CountryRoll {
                    rates: &rates,
                    lens: &lens,
                    climate_at: &climate_at,
                    height_at: &height_at,
                    ground: &ground,
                    inside_ghostfence: &inside,
                };
                assert!(rows.iter().any(|r| r[5].as_bool().unwrap()), "no pixel inside the Ghostfence");
                assert!(rows.iter().any(|r| f(&r[0]) < 0.0 && !r[7].is_null()), "no place west of the Bay");
                for r in rows {
                    let (x, y) = (f(&r[0]) as i64, f(&r[1]) as i64);
                    let pick = country_pick(Some(&rates), Some(&lens), climate_at(x, y), x, y, inside);
                    let got = json!([
                        r[0],
                        r[1],
                        r[2],
                        r[3],
                        r[4],
                        r[5],
                        pick,
                        roll.stands_at(x, y),
                        roll.may_stand_at(x, y)
                    ]);
                    check(name, &json!([x, y]), &got, r);
                }
                seen += 1;
                continue;
            }
            "pick.none" => {
                let rates: Rates = [(226, vec![(1, 0.5)])].into_iter().collect();
                let lens: BTreeMap<u32, usize> = [(1, 3)].into_iter().collect();
                let no = |_: i64, _: i64| false;
                json!([
                    country_pick(None, Some(&lens), 226, 0, -100, no),
                    country_pick(Some(&rates), None, 226, -300, 600, no),
                    country_pick(Some(&rates), Some(&lens), 225, -300, 600, no)
                ])
            }
            "countryName" => {
                let (kind, bank) = (f(&args[0]) as u32, f(&args[1]) as u8);
                json!(args[2]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| country_name(kind, bank, f(s) as u32))
                    .collect::<Vec<_>>())
            }
            other => panic!("unknown case {other}"),
        };
        check(name, args, &got, want);
        seen += 1;
    }
    assert_eq!(seen, all.len());
}
