//! The season's Brass Fissures about me (src/scenes/seasonHost.js `stageSites` and `placeOf`): the stage's fissures
//! drawn once a stage over the Bay's gate scan and the room's roads (seasonWorld.js stageFissures, kept off Basic
//! Roads' bands), each heart laid in the scene for the combat list's season frame (hosts/combat/social.rs).
//!
//! The lanes past the Bay follow the Bay's (`laneSites`, dfo-ruleso `lane_sites`, over crate::world::theatres' scans).
//! The roads past the Bay are scenes3's (TamrielRoadsHost: its build, `landedIn` and its layer, which the fissures
//! keep off with the Bay's). shortcut: a fissure beside its gate of the day is not given way (`fissureUnderGate`: the gate's
//! site of the day is not asked here).

use dfo_events::gate::site::GateScan;
use dfo_terrain::pathdata::Paths;
use dfo_terrain::roadband::near_road;
use dfo_terrain::roadclearance::UNITS_PER_METRE;
use dfo_terrain::roads::RoadNet;
use dfo_terrain::sampler::TERRAIN_SIZE;
use dfo_trades::pass::world::{season_stage_at, stage_fissures, BayScan, Fissure, OnRoad};
use serde_json::json;

/// The gate scan as seasonWorld.js reads it (`byRegion`, `towns`, `townAt`).
pub fn bay_scan_of(scan: &GateScan) -> BayScan {
    BayScan {
        by_region: scan.by_region.iter().map(|(r, ids)| (*r, ids.iter().map(|&i| i as i64).collect())).collect(),
        towns: scan
            .towns
            .iter()
            .map(|t| json!({ "name": t.name, "px": t.px, "py": t.py, "region": t.region }))
            .collect(),
        town_at: scan
            .town_at
            .iter()
            .enumerate()
            .filter_map(|(id, &t)| usize::try_from(t).ok().map(|t| (id as i64, t)))
            .collect(),
    }
}

/// The stage's fissures, kept by the stage and the scan's being whole.
#[derive(Default)]
pub struct SeasonSites {
    roads: Option<Option<RoadNet>>,
    key: Option<(i64, i64)>,
    list: Vec<Fissure>,
    lanes: dfo_ruleso::lane_sites::LaneSites,
}

impl SeasonSites {
    /// The Bay's fissures at the relay's clock `now` (ms), each with its heart's spot in the scene laid about pixel
    /// `origin` (seasonHost.js placeOf: the pixel's corner plus its spot). None before the scan is whole.
    pub fn frame(
        &mut self,
        now: f64,
        scan: Option<&GateScan>,
        th: Option<&super::theatres::Theatres>,
        past: Option<&crate::hosts::scenes3::tamriel_roads::TamrielRoadsHost>,
        origin: (i32, i32),
    ) -> Vec<Fissure> {
        let layer = past.map(|p| p.past());
        let Some(at) = season_stage_at(now) else {
            self.list.clear();
            self.key = None;
            return Vec::new();
        };
        let Some(scan) = scan else { return Vec::new() };
        let roads = self.roads.get_or_insert_with(|| match RoadNet::load(&dfo_terrain::roads::default_dir()) {
            Ok(n) => Some(n),
            Err(e) => {
                eprintln!("season: no roads ({e})");
                None
            }
        });
        if self.key != Some((at.n, at.stage)) {
            self.key = Some((at.n, at.stage));
            let paths = roads.as_ref().map(|net| Paths { net, past: layer.as_deref() });
            // seasonWorld.js onRoad: the heart within FISSURE_ROAD_M of a road's or a track's band
            let on_road = |px: i64, py: i64, spot: [f64; 2], m: f64| {
                near_road(
                    paths.as_ref(),
                    px as i32,
                    py as i32,
                    spot[0] * UNITS_PER_METRE,
                    spot[1] * UNITS_PER_METRE,
                    m * UNITS_PER_METRE,
                )
            };
            let rn: Option<OnRoad> = paths.is_some().then_some(&on_road);
            self.list = stage_fissures(at.n, at.stage, &bay_scan_of(scan), rn);
        }
        let mut all = self.list.clone();
        // laneSites: each theatre's fissures once the roads past the Bay are laid over its areas, kept off them
        let paths = roads.as_ref().map(|net| Paths { net, past: layer.as_deref() });
        let on_road = |px: i64, py: i64, spot: [f64; 2], m: f64| {
            near_road(
                paths.as_ref(),
                px as i32,
                py as i32,
                spot[0] * UNITS_PER_METRE,
                spot[1] * UNITS_PER_METRE,
                m * UNITS_PER_METRE,
            )
        };
        let roads_id = layer.as_ref().map_or(0, |l| std::sync::Arc::as_ptr(l) as u64);
        for (i, sc) in th.map_or(&[][..], |t| &t.scans[..]).iter().enumerate() {
            let ask = dfo_ruleso::lane_sites::LaneAsk {
                n: at.n,
                stage: at.stage,
                scan: sc,
                scan_id: i as u64 + 1,
                roads: paths.is_some().then_some(&on_road as OnRoad),
                roads_id,
                past: past.map(|p| p as &dyn dfo_ruleso::lane_sites::PastRoads),
                roads_version: past.map_or(0.0, dfo_ruleso::lane_sites::PastRoads::build),
                now,
            };
            all.extend(self.lanes.sites(sc.theatre, &ask).iter().cloned());
        }
        let (ox, oy) = (i64::from(origin.0), i64::from(origin.1));
        all.iter()
            .map(|f| {
                let mut f = f.clone();
                f.spot =
                    [(f.px - ox) as f64 * TERRAIN_SIZE + f.spot[0], -(f.py - oy) as f64 * TERRAIN_SIZE + f.spot[1]];
                f
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::gate::site::GateTown;
    use std::collections::BTreeMap;

    #[test]
    fn the_scan_reads_as_seasonworld_reads_it_and_spots_lie_about_the_origin() {
        let mut by_region = BTreeMap::new();
        by_region.insert(3, vec![1205.0, 1206.0]);
        let town = GateTown { name: "Ash".into(), px: 205.0, py: 1.0, region: 3.0, area: None };
        let mut town_at = vec![-1; 2000];
        town_at[1205] = 0;
        let scan = GateScan { by_region, towns: vec![town], town_at };
        let b = bay_scan_of(&scan);
        assert_eq!(b.by_region, vec![(3, vec![1205, 1206])]);
        assert_eq!(b.town_at.get(&1205), Some(&0));
        assert_eq!(b.towns[0]["name"], "Ash");
        assert!(SeasonSites::default().frame(0.0, None, None, None, (0, 0)).is_empty());
    }
}
