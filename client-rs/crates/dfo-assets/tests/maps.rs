//! MAPS.BSA, CLIMATE.PAK and POLITIC.PAK read to the same regions, locations, climates and tables as
//! src/formats/mapsFile.js (conformance/assets/maps.mjs).
mod canon;
mod common;
use dfo_assets::maps::{MapsFile, REGION_NAMES, REGION_RACES, REGION_TEMPLES, RMB_BLOCK_PREFIXES};

fn hash_i32(v: impl Iterator<Item = i32>) -> String {
    common::fnv(&v.flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

#[test]
fn every_region_and_location_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("maps") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let (maps, climate, politic) = (
        common::read_arena2(&arena2, "MAPS.BSA"),
        common::read_arena2(&arena2, "CLIMATE.PAK"),
        common::read_arena2(&arena2, "POLITIC.PAK"),
    );
    let f = MapsFile::new(&maps, &climate, &politic).unwrap();
    let s = |k: &str| fx[k].as_str().unwrap().to_string();
    assert_eq!(f.region_count() as u64, fx["regionCount"].as_u64().unwrap());
    assert_eq!(common::fnv(&f.climate_pak.buffer), s("climatePak"));
    assert_eq!(common::fnv(&f.politic_pak.buffer), s("politicPak"));
    let pixels = || (0..500).flat_map(|y| (0..1000).map(move |x| (x, y)));
    assert_eq!(hash_i32(pixels().map(|(x, y)| f.climate_index(x, y))), s("climateIndex"));
    assert_eq!(hash_i32(pixels().map(|(x, y)| f.politic_index(x, y))), s("politicIndex"));
    assert_eq!(hash_i32(pixels().map(|(x, y)| f.region_index_at(x, y))), s("regionIndexAt"));
    assert_eq!(serde_json::to_value(REGION_NAMES.as_slice()).unwrap(), fx["regionNames"]);
    assert_eq!(serde_json::to_value(REGION_RACES.as_slice()).unwrap(), fx["regionRaces"]);
    assert_eq!(serde_json::to_value(REGION_TEMPLES.as_slice()).unwrap(), fx["regionTemples"]);
    assert_eq!(serde_json::to_value(RMB_BLOCK_PREFIXES.as_slice()).unwrap(), fx["rmbBlockPrefixes"]);
    let index_of: Vec<i64> = REGION_NAMES.iter().map(|n| f.region_index(n).map_or(-1, |i| i as i64)).collect();
    assert_eq!(serde_json::to_value(index_of).unwrap(), fx["regionIndexOf"]);

    let mut failures = Vec::new();
    for (r, w) in fx["regions"].as_array().unwrap().iter().enumerate() {
        assert_eq!(f.region_name(r as i32), w["name"].as_str().unwrap());
        let region = match (f.region(r), w["ok"].as_bool().unwrap()) {
            (Ok(reg), true) => reg,
            (Err(_), false) => continue,
            (got, _) => {
                failures.push(format!("region {r}: Rust ok {} != JS", got.is_ok()));
                continue;
            }
        };
        assert_eq!(region.location_count as u64, w["locationCount"].as_u64().unwrap());
        if canon::canon_hash(&region) != w["hash"].as_str().unwrap() {
            failures.push(format!("region {r}: hash differs"));
        }
        assert_eq!(f.location(r, 0).map(|l| l.name), Ok(region.map_names[0].clone()));
        for (l, wl) in w["locations"].as_array().unwrap().iter().enumerate() {
            match (f.location_in(&region, r, l), wl["ok"].as_bool().unwrap()) {
                (Ok(loc), true) => {
                    let got = (
                        canon::canon_hash(&loc),
                        loc.exterior.exterior_data.block_names.len() as u64,
                        loc.dungeon.blocks.as_ref().map_or(0, |b| b.len()) as u64,
                        f.read_location_id_fast(r, l).unwrap() as u64,
                    );
                    let want = (
                        wl["hash"].as_str().unwrap().to_string(),
                        wl["blockNames"].as_u64().unwrap(),
                        wl["dungeonBlocks"].as_u64().unwrap(),
                        wl["locationIdFast"].as_u64().unwrap(),
                    );
                    if got != want {
                        failures.push(format!("region {r} location {l}: {got:?} != {want:?}"));
                    }
                }
                (Err(_), false) => {}
                (got, _) => failures.push(format!("region {r} location {l}: Rust ok {} != JS", got.is_ok())),
            }
        }
    }
    assert!(failures.is_empty(), "{} differ:\n{}", failures.len(), failures[..failures.len().min(20)].join("\n"));
}
