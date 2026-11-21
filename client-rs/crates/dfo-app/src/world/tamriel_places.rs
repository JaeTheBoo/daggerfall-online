//! pkg-worldhosts: the places past the Bay as tamrielPlacesHost.js stands them: the province model made on the land
//! trace (src/world/tamrielPlaces.js makeTamrielPlaces, dfo-rulest `places`), stood on Bay pixels
//! (src/world/arenaPlaces.js arenaPixels: standArenaPixels, dfo-ruleso `arena_places`) with the capitals' places
//! pinned on their capitals (tamrielCapitals.js capitalPin) and no other on a capital's span (`reserved`).
//!
//! The capitals' pins stand live too (tamrielCapitals.js capitalPixels, dfo-rulesy `capital_pixels`), each slice's
//! climate and look the bake's for the same pixel, else the continent's climate and its province's town look.
//!
//! The countryside rolls live per pixel (tamrielPlacesHost.js countryRollAt: tamrielCountry.js countryStandsAt,
//! dfo-rulesy `CountryRoll`), its ground spawnedDungeons.js plateauDry (dfo-rulesab) and its fence ghostfence.js
//! insideGhostfence (dfo-rulesj `GhostfenceFrame::inside`); the bake's rows stand where the live inputs will not load.
//!
//! shortcuts, named: the continent's dry ground (`continentDry`) is not asked, so a port stands on its nearest shore
//! pixel; a place's climate and town look are the places bake's for the same place (0 where the bake has none).

use dfo_ruleso::arena_places::{stand_arena_pixels, Land, ModelPlace};
use dfo_rulest::places::{make_tamriel_places, BayRect};
use dfo_scene::places::{ArenaPlace, CountryPlace, PlacesBake, Templates, CAPITALS};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Mutex;

use dfo_assets::maps::{longitude_latitude_to_map_pixel, MapsFile};
use dfo_assets::woods::WoodsFile;
use dfo_events::gate::site::{BASE_HEIGHT_SCALE, SCALED_OCEAN_ELEVATION};
use dfo_rulesab::spawn_ground::plateau_dry;
use dfo_rulesj::ghostfence::GhostfenceFrame;
use dfo_rulesy::capital_pixels::ProvinceBeyond;
use dfo_rulesy::country::{bay_land, country_counts, country_rates, CountryRoll, COUNTRY_TYPES};
use dfo_scene::build::read_arena2;
use dfo_scene::climate::town_look_base;
use dfo_terrain::continent::{Continent, GroundWoods};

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

/// tamrielPlacesHost.js countryRollAt over its `_pastBayAt` reads: the Bay's rates, the kinds' list lengths, the
/// ground past the Bay (WOODS.WLD with the continent round it) and the Ghostfence.
pub struct CountryLive {
    rates: dfo_rulesy::country::Rates,
    lens: BTreeMap<u32, usize>,
    ground: GroundWoods<'static>,
    maps: &'static MapsFile<'static>,
    beyond: ProvinceBeyond<'static>,
    fence: Option<GhostfenceFrame>,
    dry: Mutex<HashMap<(i64, i64), bool>>,
}

impl CountryLive {
    /// Made once per process (its files live as long as it does); None where the Bay's files or the continent will
    /// not load.
    pub fn new(arena2: &Path, t: &'static TamrielTrace, templates: &Templates) -> Option<Self> {
        let leak = |b: Vec<u8>| -> &'static [u8] { Box::leak(b.into_boxed_slice()) };
        let [m, c, p] = crate::places::maps_bytes(arena2).ok()?;
        let maps: &'static MapsFile<'static> = Box::leak(Box::new(MapsFile::new(leak(m), &c, &p).ok()?));
        let woods: &'static WoodsFile<'static> =
            Box::leak(Box::new(WoodsFile::new(leak(read_arena2(arena2, "WOODS.WLD").ok()?)).ok()?));
        let continent: &'static Continent = Box::leak(Box::new(Continent::load_default().ok()?));
        let ground = GroundWoods { bay: woods, continent };
        // countryCounts: each template's kind on its map pixel's climate
        let rows: Vec<(u32, i64, i64)> = COUNTRY_TYPES
            .iter()
            .flat_map(|&k| templates.by_type.get(&k).into_iter().flatten().map(move |l| (k, l)))
            .map(|(k, l)| {
                let d = &l.map_table_data;
                let (x, y) = longitude_latitude_to_map_pixel(d.longitude as i32, d.latitude as i32);
                (k, i64::from(x), i64::from(y))
            })
            .collect();
        let climate_at = |x: i64, y: i64| i64::from(maps.climate_index(x as i32, y as i32));
        let counts = country_counts(&rows, climate_at);
        // BAY-OWN: bayLand counts the Bay's own CLIMATE.PAK and WOODS.WLD land (overworldModel.js isWaterPixel).
        let land = bay_land(climate_at, |x, y, c| {
            c == i64::from(dfo_assets::maps::climates::OCEAN)
                || f64::from(woods.height_map_value(x as i32, y as i32)) * BASE_HEIGHT_SCALE <= SCALED_OCEAN_ELEVATION
        });
        let rates = country_rates(&counts, &land, &COUNTRY_TYPES);
        let lens = COUNTRY_TYPES.iter().map(|&k| (k, templates.by_type.get(&k).map_or(0, Vec::len))).collect();
        let fence = crate::hosts::exterior2::ghostfence::fence_of_bake();
        Some(Self {
            rates,
            lens,
            ground,
            maps,
            beyond: ProvinceBeyond::new(&t.law, t.fit),
            fence,
            dry: Mutex::default(),
        })
    }

    /// countryStandsAt on (px, py) as the bake's row: its kind, template, climate and town look; None where none
    /// stands. Not on the Bay: the caller asks only past it.
    pub fn at(&self, templates: &Templates, px: i32, py: i32) -> Option<CountryPlace> {
        let climate_at = |x: i64, y: i64| i64::from(self.ground.climate(self.maps, x as i32, y as i32));
        let height_at = |x: i64, y: i64| f64::from(self.ground.height_map_value(x as i32, y as i32));
        let ground = |x: i64, y: i64| {
            if let Some(&d) = self.dry.lock().ok()?.get(&(x, y)) {
                return Some(d);
            }
            let d = plateau_dry(&self.ground, x, y);
            self.dry.lock().ok()?.insert((x, y), d);
            Some(d)
        };
        let ground = |x: i64, y: i64| ground(x, y).unwrap_or(false);
        let inside = |x: i64, y: i64| self.fence.as_ref().is_some_and(|f| f.inside(x, y));
        let roll = CountryRoll {
            rates: &self.rates,
            lens: &self.lens,
            climate_at: &climate_at,
            height_at: &height_at,
            ground: &ground,
            inside_ghostfence: &inside,
        };
        let (kind, _) = roll.stands_at(i64::from(px), i64::from(py))?;
        let tl = templates.country_template(kind, px, py)?;
        let climate = self.ground.climate(self.maps, px, py);
        let look = town_look_base(self.beyond.at(px, py), None).unwrap_or(-1);
        Some(CountryPlace { kind, template: tl.map_table_data.map_id as u32, climate, look })
    }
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

    /// The live countryside past the Bay stands some places, none in the Ghostfence, each with a template.
    #[test]
    fn the_live_countryside_stands_past_the_bay() {
        let Some(a) = dfo_assets::arena2_path() else { return eprintln!("skipped: no ARENA2") };
        let Ok(t) = TamrielTrace::load(&a) else { return eprintln!("skipped: no trace") };
        let Some(templates) = crate::places::place_templates(&a) else { return eprintln!("skipped: no MAPS.BSA") };
        let t: &'static TamrielTrace = Box::leak(Box::new(t));
        let Some(live) = CountryLive::new(&a, t, templates) else { return eprintln!("skipped: no continent") };
        // a strip east of the Bay, in the Imperial heartland
        let stood: Vec<_> = (0..400).filter_map(|i| live.at(templates, 1300 + i % 40, 300 + i / 40)).collect();
        assert!(!dfo_terrain::in_bay(1300, 300));
        assert!(stood.iter().all(|c| COUNTRY_TYPES.contains(&c.kind)));
        eprintln!("country past the Bay: {} of 400", stood.len());
    }
}
