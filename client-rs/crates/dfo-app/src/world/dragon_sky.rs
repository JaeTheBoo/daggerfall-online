//! The Dwarven Dragon online (src/scenes/dragonHost.js `createDragonSky`): each watch's site found off the Bay's gate
//! scan (src/systems/dragon/dragonSite.js `dragonSiteOf` / `createDragonSites`, kept once found), the relay's row
//! asked of dfo-net's [`SectionBook::dragon`] and laid in the scene (dragonHost.js `toScene` / `toSite` / `groundY`).
//!
//! Seam: the theatres past the Bay (`theatreGates.groundIn`) are not scanned by the app, so a cell wholly past the Bay
//! answers no site yet (asked again each frame, as `createDragonSites`' retry does).

use dfo_events::dragon::law::{Omen, DRAGON_NATIVE_PER_M};
use dfo_events::dragon::link::MySite;
use dfo_events::dragon::site::{dragon_site_of, SiteAnswer};
use dfo_events::gate::site::GateScan;
use dfo_net::section_feed::SectionBook;
use dfo_terrain::stream::{map_pixel_to_world_coords, SCENE_MAP_RATIO};

use super::sections::DragonRow;

/// `dragonSite.js` bayScan's ground: (Bay pixel id, its town's name) of each scanned pixel.
pub fn bay_ground(scan: &GateScan) -> Vec<(f64, String)> {
    let name = |id: f64| {
        let t = scan.town_at.get(id as usize).copied().unwrap_or(-1);
        usize::try_from(t).ok().and_then(|t| scan.towns.get(t)).map(|t| t.name.clone()).unwrap_or_default()
    };
    scan.by_region.values().flatten().map(|&id| (id, name(id))).collect()
}

/// dragonHost.js toScene: the site's frame (metres about its native point) in the scene laid about pixel `origin`.
pub fn to_scene(s: &MySite, origin: (i32, i32), x: f64, z: f64) -> [f64; 2] {
    let (cx, cz) = map_pixel_to_world_coords(origin.0, origin.1);
    [(s.sx + x * DRAGON_NATIVE_PER_M - cx) / SCENE_MAP_RATIO, (s.sz + z * DRAGON_NATIVE_PER_M - cz) / SCENE_MAP_RATIO]
}

/// The sites found, by watch (`createDragonSites`' cache).
#[derive(Default)]
pub struct DragonSky {
    site: Option<MySite>,
    /// The latest hurt the host's own blows gave (dragonHost.js:212), taken with the room's word.
    pub hit_at: f64,
}

impl DragonSky {
    /// The site of `o`'s watch: kept once found; a scan not whole or a cell with no ground asks again.
    fn site_of(&mut self, o: Omen, bay: Option<&GateScan>) -> Option<MySite> {
        if let Some(s) = self.site.filter(|s| s.w == o.w) {
            return Some(s);
        }
        let mut bay_fn = || bay.map(bay_ground);
        let mut theatres = |_: f64, _: f64, _: f64| None;
        match dragon_site_of(o, &mut bay_fn, &mut theatres) {
            SiteAnswer::Site(s) => {
                self.site = Some(MySite { w: s.w, sx: s.sx, sz: s.sz });
                self.site
            }
            _ => None,
        }
    }

    /// The frame's dragon row in the scene at the relay's clock `t` (ms): `origin` the scene's pixel, `feet` my feet
    /// (scene), `ground` the drawn ground's height at scene (x, z).
    pub fn frame(
        &mut self,
        book: &mut SectionBook,
        t: f64,
        bay: Option<&GateScan>,
        origin: (i32, i32),
        feet: [f64; 3],
        ground: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Option<DragonRow> {
        let site = book.dragon_watch(t).and_then(|d| self.site_of(Omen { w: d.w, s: d.s }, bay));
        let (cx, cz) = map_pixel_to_world_coords(origin.0, origin.1);
        // dragonHost.js toScene / toSite: the site's frame is metres about its native point
        let to_scene = |s: &MySite, x: f64, z: f64| {
            [
                (s.sx + x * DRAGON_NATIVE_PER_M - cx) / SCENE_MAP_RATIO,
                (s.sz + z * DRAGON_NATIVE_PER_M - cz) / SCENE_MAP_RATIO,
            ]
        };
        let far = site.map_or(f64::INFINITY, |s| {
            let n = [feet[0] * SCENE_MAP_RATIO + cx, feet[2] * SCENE_MAP_RATIO + cz];
            ((n[0] - s.sx) / DRAGON_NATIVE_PER_M).hypot((n[1] - s.sz) / DRAGON_NATIVE_PER_M)
        });
        let row = book.dragon(t, site, far)?;
        let s = site?;
        // groundY: the drawn ground, else the site's, else my feet's
        let o = to_scene(&s, 0.0, 0.0);
        let site_y = ground(o[0], o[1]);
        let [x, z] = to_scene(&s, row.feet[0], row.feet[2]);
        let y = ground(x, z).or(site_y).unwrap_or(feet[1]) + row.feet[1].max(0.0);
        Some(DragonRow {
            feet: [x, y, z],
            yaw: row.yaw,
            moving: row.moving,
            blow: row.blow,
            hurt_at: row.hurt_at.max(self.hit_at),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_watch_no_dragon_and_the_site_lies_where_its_frame_says() {
        let mut sky = DragonSky::default();
        let mut book = SectionBook::default();
        assert!(sky.frame(&mut book, 0.0, None, (207, 213), [0.0; 3], &|_, _| None).is_none());
        // a site at the scene's own corner maps to the origin
        let (cx, cz) = map_pixel_to_world_coords(207, 213);
        sky.site = Some(MySite { w: 1.0, sx: cx, sz: cz });
        assert_eq!(sky.site_of(Omen { w: 1.0, s: 0.0 }, None), sky.site);
    }

    #[test]
    fn a_site_past_the_bay_is_keyed_and_laid_in_its_own_pixel() {
        use dfo_events::dragon::law::pixel_centre_native;
        use dfo_events::dragon::site::{in_bay, world_pixel_key, world_pixel_of_key};
        // a pixel east and north of the Bay (the TAMRIEL-WIDE grid): its key round-trips and no Bay pixel shares it
        let (px, py) = (1210.0, -40.0);
        assert!(!in_bay(px, py));
        let k = world_pixel_key(px, py);
        assert_eq!(world_pixel_of_key(k), (px, py));
        assert_ne!(k, world_pixel_key(210.0, 460.0));
        let (sx, sz) = pixel_centre_native(px, py);
        let site = MySite { w: 1.0, sx, sz };
        let half = 32768.0 / 2.0 / SCENE_MAP_RATIO;
        let at = to_scene(&site, (1210, -40), 0.0, 0.0);
        assert!((at[0] - half).abs() < 1e-6 && (at[1] - half).abs() < 1e-6, "{at:?}");
        // ten metres east of the site is ten scene metres east
        let east = to_scene(&site, (1210, -40), 10.0, 0.0);
        assert!((east[0] - at[0] - 10.0 * DRAGON_NATIVE_PER_M / SCENE_MAP_RATIO).abs() < 1e-9);
    }
}
