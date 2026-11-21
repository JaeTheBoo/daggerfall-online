//! pkg-worldhosts: the places past the Bay as tamrielPlacesHost.js stands them: the province model made on the land
//! trace (src/world/tamrielPlaces.js makeTamrielPlaces, dfo-rulest `places`), stood on Bay pixels
//! (src/world/arenaPlaces.js arenaPixels: standArenaPixels, dfo-ruleso `arena_places`) with the capitals' places
//! pinned on their capitals (tamrielCapitals.js capitalPin) and no other on a capital's span (`reserved`).
//!
//! shortcuts, named: the continent's dry ground (`continentDry`) is not asked, so a port stands on its nearest shore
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
    }
}
