//! Arena's ports past the Bay (src/scenes/tamrielPortsHost.js): the port on a pixel off the Bay, and the nearest one
//! within a pixel (dfo-hosts `sea::ports::arena_port_near`), for the harbour book's town. Which Arena place stands on
//! a pixel and whether it is a port is the world's roll past the Bay, read here off the places bake (dfo-scene
//! `places::PlacesBake`, the JS's `arenaPlaceOnPixel`), loaded once on a worker thread. The same bake pins the
//! capitals' centre pixels (tamrielCapitals.js `capitalCentrePixel`), and the worker makes the landform sites' table
//! from it and MAPS.BSA's templates.

use std::path::PathBuf;
use std::sync::Arc;

use dfo_assets::maps::MapsFile;
use dfo_hosts::sea::ports::arena_port_near;
use dfo_scene::places::{ArenaPlace, PlacesBake, Templates};
use dfo_terrain::in_bay;

use super::landform_sites::{sites_of, SiteTable};
use super::workers::LandWorker;

type BakeLoader = LandWorker<(), Option<PathBuf>, Result<(PlacesBake, Option<SiteTable>), String>>;

/// The worker's job: the bake, and with the game's data the landform sites' table over it.
fn load(arena2: Option<PathBuf>) -> Result<(PlacesBake, Option<SiteTable>), String> {
    let bake = PlacesBake::load_default()?;
    let sites = arena2.and_then(|a| {
        let [m, c, p] = crate::places::maps_bytes(&a).ok()?;
        let maps = MapsFile::new(&m, &c, &p).ok()?;
        Some(sites_of(&bake, &Templates::new(&dfo_scene::build::all_locations(&maps))))
    });
    Ok((bake, sites))
}

#[derive(Default)]
pub struct PortsHost {
    loader: Option<BakeLoader>,
    /// The bake was asked (it loads once, or is said missing once).
    asked: bool,
    pub bake: Option<Arc<PlacesBake>>,
    at: Option<(i32, i32)>,
    /// The harbour book's Arena port near the player's pixel (world.js `navalHarbourNear`'s `arenaPortNear`), read
    /// again when the pixel moves.
    pub near: Option<ArenaPlace>,
    /// The landform sites' table made with the bake, until the landform host takes it.
    pub sites: Option<SiteTable>,
}

impl PortsHost {
    /// `arenaPortAt(x, y)`: the Bay's own pixels have no Arena port.
    pub fn port_at<T>(&self, x: i32, y: i32, arena_port_at: &impl Fn(i32, i32) -> Option<T>) -> Option<T> {
        if in_bay(x, y) {
            None
        } else {
            arena_port_at(x, y)
        }
    }

    pub fn port_near<T>(&self, x: i32, y: i32, arena_port_at: impl Fn(i32, i32) -> Option<T>) -> Option<T> {
        arena_port_near(x, y, |x, y| self.port_at(x, y, &arena_port_at))
    }

    /// The Arena place on pixel (x, y) when it is a port, off the bake (none before it loads).
    pub fn arena_port_at(&self, x: i32, y: i32) -> Option<&ArenaPlace> {
        self.port_at(x, y, &|x, y| self.bake.as_deref()?.arena_on(x, y).filter(|p| p.port))
    }

    /// Capital `k`'s centre pixel (CAPITALS' order: the Imperial City is 0), off the bake.
    pub fn capital_centre(&self, k: usize) -> Option<[i32; 2]> {
        let pin = self.bake.as_deref()?.capitals.get(k)?.as_ref()?;
        Some([pin.px, pin.py])
    }

    /// The frame: the bake asked of its worker once (`arena2` the game's data, for the sites' templates) and landed;
    /// the port near the player's pixel `at` read again when it moved or the bake landed.
    pub fn step(&mut self, at: Option<(i32, i32)>, arena2: Option<&std::path::Path>) {
        if !self.asked {
            self.asked = true;
            self.loader = LandWorker::spawn("dfo-places-bake", load);
            if let Some(l) = self.loader.as_mut() {
                l.post((), arena2.map(PathBuf::from));
            }
        }
        if let Some((_, got)) = self.loader.as_mut().and_then(|l| l.take().pop()) {
            self.loader = None;
            match got {
                Ok((b, sites)) => {
                    self.bake = Some(Arc::new(b));
                    self.sites = sites;
                    self.at = None;
                }
                Err(e) => eprintln!("dfo-app: no Arena ports past the Bay ({e})"),
            }
        }
        if self.at == at {
            return;
        }
        self.at = at;
        self.near = at.and_then(|(x, y)| self.port_near(x, y, |x, y| self.arena_port_at(x, y)).cloned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_past_the_bay_is_found_and_none_on_it() {
        let h = PortsHost::default();
        let every = |x: i32, y: i32| Some((x, y));
        assert_eq!(h.port_near(2000, 300, every), Some((2000, 300)));
        assert_eq!(h.port_at(200, 200, &every), None, "the Bay's own pixel");
    }

    #[test]
    fn the_bake_reads_arena_ports_and_the_capitals_centres() {
        let text = r#"{ "version": 1, "capitals": [ { "key": "imperial-city", "px": 1500, "py": 400, "slices": [] } ],
            "arena": [
              { "bx": 2000, "by": 300, "province": "Skyrim", "provinceIndex": 1, "id": 4, "kind": "town",
                "name": "Dawnstar", "port": true, "climate": 230, "look": 0 },
              { "bx": 2003, "by": 300, "province": "Skyrim", "provinceIndex": 1, "id": 5, "kind": "town",
                "name": "Inland", "port": false, "climate": 230, "look": 0 },
              { "bx": 200, "by": 200, "province": "Bay", "provinceIndex": 0, "id": 6, "kind": "town",
                "name": "OnTheBay", "port": true, "climate": 230, "look": 0 } ],
            "country": [] }"#;
        let mut h = PortsHost {
            asked: true,
            bake: Some(Arc::new(PlacesBake::from_json(text).expect("a bake"))),
            ..PortsHost::default()
        };
        h.step(Some((2001, 301)), None);
        assert_eq!(h.near.as_ref().map(|p| p.name.as_str()), Some("Dawnstar"), "within a pixel");
        h.step(Some((2003, 300)), None);
        assert!(h.near.is_none(), "an inland town is no port");
        assert!(h.arena_port_at(200, 200).is_none(), "the Bay's own pixel");
        assert_eq!(h.capital_centre(0), Some([1500, 400]));
        assert_eq!(h.capital_centre(1), None);
    }
}
