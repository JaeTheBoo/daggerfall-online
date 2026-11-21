//! pkg-winrows-poistars: the Starfall's province stars (src/scenes/starfall/starfallHost.js `laneSitesOf` and
//! `allSitesOf`): each warm theatre's night of stars (dfo-events `find_theatre_star_sites`, starfallSites.js
//! findTheatreStarSites) over its gate scan, kept off that lane's own gate of the game day (theatreGateSite.js
//! findTheatreGateSite over `gateNumber(day, lane)`), found again when the scan is a new one, kept two nights.
//! The Bay's stars stay the scenes3 feed's; these join them.
//! shortcut: the relay's WW5 word (`lanesOk`, session ww5Ok) is not read, so a province's stars stand on any relay;
//! read it once the session says it.

use std::collections::HashMap;

use dfo_events::gate::law::gate_number;
use dfo_events::gate::site::{find_theatre_gate_site, TheatreGateScan};
use dfo_events::starfall::law::{star_in_window, star_night_at};
use dfo_events::starfall::sites::{find_theatre_star_sites, StarSite, TheatreScan, Town};
use dfo_hosts::events::starfall::StarInSky;
use dfo_net::scene_feed::{SceneBook, StarKey};

/// A gate scan as starfallSites.js reads it: each area's pixels in area order, its towns, each pixel's town.
fn star_scan(g: &TheatreGateScan) -> TheatreScan {
    TheatreScan {
        by_area: g.by_area.values().map(|ks| ks.iter().map(|&k| k as i64).collect()).collect(),
        towns: g
            .towns
            .iter()
            .map(|t| Town { name: t.name.clone(), px: t.px, py: t.py, region: t.region, area: t.area })
            .collect(),
        town_of: g.town_of.iter().map(|(&k, &t)| (k, t as i64)).collect(),
    }
}

/// starfallHost.js `laneSitesOf`: lane `lane`'s night `n` over `g`, in the star window.
pub fn lane_sites(n: i64, lane: i64, g: &TheatreGateScan) -> Vec<StarSite> {
    let sc = star_scan(g);
    let gate_site_of = |day: f64| {
        find_theatre_gate_site(gate_number(day, lane as f64), g, &dfo_trades::pass::world::area_name)
            .map(|s| (s.px, s.py))
    };
    find_theatre_star_sites(n as f64, lane as f64, &sc, &gate_site_of)
        .into_iter()
        .filter(|s| star_in_window(s.n, s.k))
        .collect()
}

/// The province stars found, by (night, lane), with the scan they were found over (its pixel count and towns).
#[derive(Default)]
pub struct TheatreStars {
    nights: HashMap<(i64, i64), (usize, Vec<StarSite>)>,
}

impl TheatreStars {
    /// `allSitesOf(n)` past the Bay: every warm lane's stars of night `n`.
    fn sites_of(&mut self, n: i64, gates: &[TheatreGateScan]) -> Vec<StarSite> {
        let mut out = Vec::new();
        for g in gates {
            let size = g.by_area.values().map(Vec::len).sum::<usize>() + g.towns.len();
            let had = self.nights.get(&(n, g.theatre)).filter(|(s, _)| *s == size);
            let list = match had {
                Some((_, l)) => l.clone(),
                None => {
                    let l = lane_sites(n, g.theatre, g);
                    self.nights.insert((n, g.theatre), (size, l.clone()));
                    l
                }
            };
            out.extend(list);
        }
        out
    }

    /// `nightSites(t)` past the Bay, read by `book` at `t` (ms, the shared clock): the night's and the night before's
    /// stars, each placed in the scene whose origin is pixel `origin`'s corner, on `ground` where it is built.
    pub fn stars(
        &mut self,
        gates: &[TheatreGateScan],
        book: &SceneBook,
        t: f64,
        origin: (i32, i32),
        ground: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Vec<StarInSky> {
        if gates.is_empty() {
            return Vec::new();
        }
        let n = star_night_at(t) as i64;
        self.nights.retain(|&(k, _), _| k >= n - 2);
        let mut sites = self.sites_of(n - 1, gates);
        sites.extend(self.sites_of(n, gates));
        sites
            .iter()
            .filter_map(|s| {
                let [x, z] = star_heart(s, origin);
                let y = ground(x, z);
                book.star(StarKey::from(s), [x, y.unwrap_or(0.0), z], y.is_some(), t)
            })
            .collect()
    }
}

/// starfallHost.js `placeOf`: a star's heart in the scene, its pixel's corner from the origin's plus its spot.
fn star_heart(s: &StarSite, origin: (i32, i32)) -> [f64; 2] {
    let size = dfo_terrain::TERRAIN_SIZE;
    let corner = [(s.px - f64::from(origin.0)) * size, (f64::from(origin.1) - s.py) * size];
    [corner[0] + s.spot[0], corner[1] + s.spot[1]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::gate::site::GateTown;
    use std::collections::BTreeMap;

    /// TAMRIEL-WIDE: a theatre's ground past the Bay (Morrowind's lane), keyed by worldPixelKey.
    fn scan(lane: i64) -> TheatreGateScan {
        let key = |x: i64, y: i64| (y + 8192) * 16384 + (x + 8192);
        let mut by_area = BTreeMap::new();
        let mut town_of = BTreeMap::new();
        for a in 0..3i64 {
            let ks: Vec<f64> = (0..400).map(|i| key(1500 + a * 60 + i % 20, -300 + i / 20) as f64).collect();
            for &k in &ks {
                town_of.insert(k as i64, a as usize);
            }
            by_area.insert(100 + a, ks);
        }
        let towns = (0..3)
            .map(|a| GateTown {
                name: format!("T{a}"),
                px: 1510.0 + 60.0 * a as f64,
                py: -290.0,
                region: 1.0,
                area: Some(100.0 + a as f64),
            })
            .collect();
        TheatreGateScan { theatre: lane, by_area, towns, town_of }
    }

    #[test]
    fn a_province_night_is_the_ported_sites_past_the_bay_kept_until_the_scan_moves() {
        let g = scan(3);
        let none = |_: f64| None;
        let (n, all) = (0..400)
            .map(|n| (n, find_theatre_star_sites(n as f64, 3.0, &star_scan(&g), &none)))
            .find(|(_, l)| !l.is_empty())
            .expect("some night stands a star on lane 3");
        for s in &all {
            assert_eq!(s.lane, Some(3.0));
            assert!(s.px >= 1500.0 && s.py < 0.0, "past the Bay: {} {}", s.px, s.py);
        }
        let l = lane_sites(n, 3, &g);
        assert!(l.iter().all(|s| star_in_window(s.n, s.k) && all.iter().any(|a| a.k == s.k)), "the window's share");
        let mut ts = TheatreStars::default();
        assert_eq!(ts.sites_of(n, std::slice::from_ref(&g)), l);
        assert_eq!(ts.nights.len(), 1, "kept");
        let mut moved = g.clone();
        moved.towns.pop();
        ts.sites_of(n, std::slice::from_ref(&moved));
        assert_eq!(ts.nights.len(), 1, "a new scan is found again in place");
    }
}
