//! `src/systems/dragon/dragonSite.js`, the half dfo-events `dragon::site` left to the host: the ground a Bay scan and a
//! theatre's square of ground past the Bay hold, as `dragon_site_of` reads it, and `createDragonSites`, the omen's site
//! found once and kept (a scan not yet whole, or a cell with no ground, asked again after `retry_ms`).
//!
//! The theatre's square (`groundIn`) is dfo-rulese `scenes::ground_in`; the scans are dfo-trades `pass::world`'s.

use dfo_events::dragon::law::Omen;
use dfo_events::dragon::site::{dragon_site_of, DragonSite, SiteAnswer};
use dfo_trades::pass::world::{BayScan, TheatreScan};

fn name_of(towns: &[serde_json::Value], i: Option<&usize>) -> String {
    i.and_then(|i| towns.get(*i)).and_then(|t| t.get("name")).and_then(serde_json::Value::as_str).unwrap_or("").into()
}

/// A Bay scan's ground: every region's pixels, in the scan's order, as (Bay pixel id, its town's name).
pub fn bay_ground(scan: &BayScan) -> Vec<(f64, String)> {
    scan.by_region
        .iter()
        .flat_map(|(_, ids)| ids.iter().map(|id| (*id as f64, name_of(&scan.towns, scan.town_at.get(id)))))
        .collect()
}

/// A theatre's square's ground (`groundIn`'s answer): every area's pixels as (world pixel key, its town's name).
pub fn theatre_ground(g: &TheatreScan) -> Vec<(f64, String)> {
    g.by_area
        .iter()
        .flat_map(|(_, keys)| keys.iter().map(|k| (*k as f64, name_of(&g.towns, g.town_of.get(k)))))
        .collect()
}

/// `createDragonSites`: the omen's site, kept once found; a miss is asked again only after `retry_ms`.
#[derive(Clone, Debug)]
pub struct DragonSites {
    retry_ms: f64,
    found: Option<(String, DragonSite)>,
    tried: Option<String>,
    tried_at: f64,
}

impl DragonSites {
    pub fn new(retry_ms: f64) -> Self {
        DragonSites { retry_ms, found: None, tried: None, tried_at: f64::NEG_INFINITY }
    }

    /// `of(o)` at `now`: the Bay's scan (None while not whole) and the theatres' `groundIn` (None while not whole).
    pub fn of(
        &mut self,
        o: Omen,
        now: f64,
        bay: &mut dyn FnMut() -> Option<BayScan>,
        ground_in: &mut dyn FnMut(f64, f64, f64) -> Option<TheatreScan>,
    ) -> Option<DragonSite> {
        let key = format!("{}:{}", dfo_js::num_str(o.w), dfo_js::num_str(o.s));
        if let Some((k, s)) = &self.found {
            if *k == key {
                return Some(s.clone());
            }
        }
        if self.tried.as_deref() == Some(key.as_str()) && now - self.tried_at < self.retry_ms {
            return None;
        }
        self.tried = Some(key.clone());
        self.tried_at = now;
        let answer = dragon_site_of(o, &mut || bay().map(|s| bay_ground(&s)), &mut |x0, y0, side| {
            ground_in(x0, y0, side).map(|g| theatre_ground(&g))
        });
        let SiteAnswer::Site(s) = answer else { return None };
        self.found = Some((key, s.clone()));
        Some(s)
    }
}
