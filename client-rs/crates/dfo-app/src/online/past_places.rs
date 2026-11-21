//! The world's places past the Bay as the boot's far start reads them (src/scenes/bootStartHost.js farPixelOf over
//! worldPlaces.js): the places bake's Arena places, each under its province's region (worldPlaces.js placeOfRow, WW-R),
//! the countryside's places by their ids (tamrielCountry.js countryPixelOfId) and the Eltheric isles' towns and ruins
//! (etherPlaces.js etherPlacePixelOfId). Read once, off the frame's thread.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use dfo_rulesj::boot_start::FarPlace;
use dfo_scene::places::{arena_place_id, country_ordinal, country_place_id, PlacesBake};

/// The far start's lists: the places past the Bay, the country places and the isles' places by map id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FarLists {
    pub places: Vec<FarPlace>,
    pub countries: Vec<(i64, (i64, i64))>,
    pub isles: Vec<(i64, (i64, i64))>,
}

/// The lists off the bake, a place's region off `region_at` (its pixel's province region, -1 for none).
pub fn far_lists(bake: &PlacesBake, region_at: impl Fn(i64, i64) -> i64) -> FarLists {
    let places = bake
        .arena
        .iter()
        .filter(|p| !dfo_terrain::in_bay(p.bx, p.by))
        .filter_map(|p| {
            let (px, py) = (i64::from(p.bx), i64::from(p.by));
            let region = usize::try_from(region_at(px, py)).ok()?;
            Some(FarPlace { map_id: i64::from(arena_place_id(p)), px, py, name: p.name.clone(), region })
        })
        .collect();
    let mut countries: Vec<_> = bake
        .country
        .keys()
        .filter_map(|&(x, y)| Some((i64::from(country_place_id(country_ordinal(x, y)?)), (i64::from(x), i64::from(y)))))
        .collect();
    countries.sort_unstable();
    FarLists { places, countries, isles: isle_places() }
}

/// etherPlaces.js PLACE_KINDS: a port's town and a ruin's dungeon stand on their isle's centre.
fn isle_places() -> Vec<(i64, (i64, i64))> {
    use dfo_terrain::ether::{isle_of_cell, Kind, CELLS_W, CELL_PX, Y0, Y1};
    let mut out = Vec::new();
    for cy in 0..(Y1 - Y0) / CELL_PX {
        for cx in 0..CELLS_W {
            let Some(i) = isle_of_cell(cx, cy).filter(|i| matches!(i.kind, Kind::Port | Kind::Ruin)) else { continue };
            let id = dfo_worldrules::place_ids::ether_place_id(cx as u32, cy as u32);
            out.push((i64::from(id), (i64::from(i.px), i64::from(i.py))));
        }
    }
    out
}

type Slot = Option<(PathBuf, Arc<Mutex<Option<Arc<FarLists>>>>)>;

/// The lists for `arena2`: None until the read lands (asked once, on its own thread); an empty set where the bake or
/// the trace will not read.
pub fn far_lists_for(arena2: &Path) -> Option<Arc<FarLists>> {
    static ONE: Mutex<Slot> = Mutex::new(None);
    let mut one = ONE.lock().ok()?;
    if let Some((p, got)) = one.as_ref().filter(|(p, _)| p == arena2) {
        let _ = p;
        return got.lock().ok()?.clone();
    }
    let got = Arc::new(Mutex::new(None));
    *one = Some((arena2.to_path_buf(), got.clone()));
    let a = arena2.to_path_buf();
    std::thread::spawn(move || {
        let lists = match (PlacesBake::load_default(), crate::world::tamriel_trace::TamrielTrace::load(&a)) {
            (Ok(bake), Ok(t)) => far_lists(&bake, |x, y| {
                dfo_travel::world::region_of_theatre(crate::world::theatres::theatre_at(&t, x, y))
            }),
            (b, t) => {
                eprintln!("dfo-app: no far places past the Bay ({:?} {:?})", b.err(), t.err());
                FarLists::default()
            }
        };
        if let Ok(mut g) = got.lock() {
            *g = Some(Arc::new(lists));
        }
    });
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_places_past_the_bay_by_id_and_name() {
        let Ok(bake) = PlacesBake::load_default() else { return };
        // every Arena place past the Bay in Skyrim's region (62), for the law's own test
        let l = far_lists(&bake, |_, _| 62);
        assert!(!l.places.is_empty() && l.places.iter().all(|p| !dfo_terrain::in_bay(p.px as i32, p.py as i32)));
        let p = &l.places[0];
        let find = |v: &[(i64, (i64, i64))], i| v.iter().find(|(k, _)| *k == i).map(|(_, x)| *x);
        let by_name = dfo_rulesj::boot_start::far_pixel_of(
            None,
            dfo_events::starfall::sites::REGION_NAMES[62],
            &p.name,
            Some(&l.places),
            |_| None,
            |_| None,
        );
        assert_eq!(by_name, Some((p.px, p.py)));
        // a country place and an isle answer by their ids
        let &(cid, cpx) = l.countries.first().expect("country places");
        assert_eq!(find(&l.countries, cid), Some(cpx));
        let &(iid, ipx) = l.isles.first().expect("isles' places");
        assert!(dfo_worldrules::place_ids::is_ether_place_id(iid as f64));
        assert_eq!(
            dfo_rulesj::boot_start::far_pixel_of(Some(iid), "", "", Some(&l.places), |_| None, |i| find(&l.isles, i)),
            Some(ipx)
        );
        // a place with no province region is left out
        assert!(far_lists(&bake, |_, _| -1).places.is_empty());
    }
}
