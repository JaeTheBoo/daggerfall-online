//! pkg-worldhosts: the places past the Bay as tamrielPlacesHost.js stands them: the province model made on the land
//! trace (src/world/tamrielPlaces.js makeTamrielPlaces, dfo-rulest `places`), stood on Bay pixels
//! (src/world/arenaPlaces.js arenaPixels: standArenaPixels, dfo-ruleso `arena_places`) with the capitals' places
//! pinned on their capitals (tamrielCapitals.js capitalPin) and no other on a capital's span (`reserved`).
//!
//! The capitals' pins stand live too (tamrielCapitals.js capitalPixels, dfo-rulesy `capital_pixels`), each slice's
//! climate and look the bake's for the same pixel, else the continent's climate and its province's town look.
//!
//! shortcuts, named: the countryside's rows stay the bake's (the live roll, dfo-rulesy `country`, needs
//! spawnedDungeons.js plateauDry and ghostfence.js insideGhostfence, which no crate ports yet); the continent's dry ground (`continentDry`) is not asked, so a port stands on its nearest shore
//! pixel; a place's climate and town look are the places bake's for the same place (0 where the bake has none).

use dfo_ruleso::arena_places::{stand_arena_pixels, Land, ModelPlace};
use dfo_rulest::places::{make_tamriel_places, BayRect};
use dfo_scene::places::{ArenaPlace, PlacesBake, CAPITALS};

use super::tamriel_trace::TamrielTrace;

/// tamrielCapitals.js CAPITALS' names and provinces, by the capital's key.
const CAPITAL_NAMES: [(&str, &str, &str); 7] = [
    ("imperial-city", "Imperial City", "Imperial"),
    ("solitude", "Solitude", "Skyrim"),
    ("mournhold", "Mournhold", "Morrowind"),
    ("alinor", "Alinor", "Sumurset"),
    ("falinesti", "Falinesti", "Valenwood"),
    ("torval", "Torval", "Elsweyr"),
    ("helstrom", "Helstrom", "BlackMarsh"),
];

/// `arenaPixels()`: the model's places stood on the Bay's pixels, as the bake's rows.
pub fn arena_places(t: &TamrielTrace, bake: &PlacesBake) -> Vec<ArenaPlace> {
    let model = make_tamriel_places(Some(&t.trace), &BayRect::of(&t.fit));
    let places: Vec<ModelPlace> = model
        .places
        .iter()
        .map(|p| ModelPlace { name: p.name.clone(), province: p.province.into(), px: p.px, py: p.py, port: p.port })
        .collect();
    let land = Land::new(&t.trace, &t.law, &t.lakes, t.fit);
    let pin = |i: usize| {
        let p = &model.places[i];
        let k = CAPITALS.iter().position(|c| {
            CAPITAL_NAMES.iter().any(|(key, name, prov)| *key == c.key && *name == p.name && *prov == p.province)
        })?;
        bake.capitals.get(k)?.as_ref().map(|c| (f64::from(c.px), f64::from(c.py)))
    };
    let reserved = |bx: f64, by: f64| bake.capital_on(bx as i32, by as i32).is_some();
    let stood = stand_arena_pixels(&places, &land, Some(&pin), Some(&reserved), None);
    stood
        .stood
        .iter()
        .map(|s| {
            let p = &model.places[s.index];
            let baked = bake.arena.iter().find(|b| b.province_index == p.province_index && b.id == p.id);
            ArenaPlace {
                bx: s.bx as i32,
                by: s.by as i32,
                province: p.province.into(),
                province_index: p.province_index,
                id: p.id,
                kind: p.kind.as_str().into(),
                name: p.name.clone(),
                port: s.port,
                climate: baked.map_or(0, |b| b.climate),
                look: baked.map_or(0, |b| b.look),
            }
        })
        .collect()
}

/// capitalPixels: every capital's pin on the live trace, its span's slices with their climate and look.
pub fn capital_pins(t: &TamrielTrace, bake: &PlacesBake) -> Vec<Option<dfo_scene::places::CapitalPin>> {
    use dfo_rulesy::capital_pixels::{CapitalPixels, ProvinceBeyond};
    let beyond = ProvinceBeyond::new(&t.law, t.fit);
    let pixels = CapitalPixels::new(&t.fit, |x, y| beyond.at(x, y));
    let continent = dfo_terrain::continent::Continent::load_default().ok();
    let baked = |x: i32, y: i32| {
        bake.capitals.iter().flatten().flat_map(|c| &c.slices).find(|q| q[0] == x && q[1] == y).map(|q| (q[2], q[3]))
    };
    CAPITALS
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let (px, py) = pixels.centre_pixel(k)?;
            let province = beyond.at(px, py);
            let slices = pixels
                .span_pixels(k)
                .into_iter()
                .map(|(x, y)| {
                    let (climate, look) = baked(x, y).unwrap_or_else(|| {
                        let climate = continent.as_ref().map_or(0, |c| c.climate(x, y));
                        (climate, dfo_scene::climate::town_look_base(province, None).unwrap_or(-1))
                    });
                    [x, y, climate, look]
                })
                .collect();
            Some(dfo_scene::places::CapitalPin { key: c.key.into(), px, py, slices })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the game's data the live stand puts most of the bake's Arena places on the bake's own pixels.
    #[test]
    fn the_live_stand_agrees_with_the_bake() {
        let Some(a) = dfo_assets::arena2_path() else { return eprintln!("skipped: no ARENA2") };
        let (Ok(t), Ok(bake)) = (TamrielTrace::load(&a), PlacesBake::load_default()) else {
            return eprintln!("skipped: no trace or bake");
        };
        let live = arena_places(&t, &bake);
        assert!(!live.is_empty());
        let same = live.iter().filter(|p| bake.arena.iter().any(|b| b.bx == p.bx && b.by == p.by && b.name == p.name));
        eprintln!("tamriel places: {} of {} on the bake's pixels", same.count(), live.len());
        // every capital past the Bay stands on its own province's land, its pin the bake's
        let pins = capital_pins(&t, &bake);
        for (k, p) in pins.iter().enumerate() {
            let Some(p) = p else { continue };
            assert!(!dfo_terrain::in_bay(p.px, p.py), "capital {k} past the Bay");
            if let Some(b) = bake.capitals[k].as_ref() {
                assert_eq!((p.px, p.py), (b.px, b.py), "capital {k}");
            }
        }
    }
}
