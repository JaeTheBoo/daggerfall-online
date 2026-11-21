//! The landform sites past the Bay (src/scenes/landformSitesHost.js `createLandformSites`): the table of sites made
//! again when what stands the places moved, and the standing pixels a moved site reaches built again behind their
//! views, the ones in flight once they publish. The picks are dfo-hosts `land::landform_sites`.
//!
//! The table itself is dfo-rulesl `landform_beyond::landform_sites_beyond` over the places' rows ([`sites_of`], the
//! places bake's, made on the ports' worker); the frame hands it to [`LandformSites::refresh`] and the ground's rebuild
//! door takes the pixels it answers. The terrain kernel's levelling by the table (`setLandformBeyond`) is not in the
//! app, so the table is kept and no ground is levelled by it.

use std::collections::{BTreeSet, HashMap};

use dfo_hosts::land::landform_sites::{rebuild_about, sites_moved};
use dfo_intent::WORLD_PIXEL_SPAN;
use dfo_rulesl::landform_beyond::{landform_sites_beyond, SiteRow};
use dfo_scene::places::{types, PlacesBake, Templates, CAPITALS};

/// A table of sites: a pixel to its site's rect id.
pub type SiteTable = HashMap<[i32; 2], u32>;

/// `landformSitesBeyond(rows)` as a table by pixel: each world pixel key read back to its [px, py].
pub fn table_of<'a>(rows: impl IntoIterator<Item = SiteRow<'a>>) -> SiteTable {
    let side = 2 * WORLD_PIXEL_SPAN as u32;
    let pixel = |k: u32| [(k % side) as i32 - WORLD_PIXEL_SPAN, (k / side) as i32 - WORLD_PIXEL_SPAN];
    landform_sites_beyond(rows).into_iter().map(|(k, rect)| (pixel(k), rect)).collect()
}

/// `pastBaySites` over the places bake as the table: the inland one-pixel capitals with a plan levelled as a TownCity
/// (no such capital has a harbour, so none has an open canal), and every Arena place not on a capital's pixel with
/// the MAPS template it clones.
pub fn sites_of(bake: &PlacesBake, templates: &Templates) -> SiteTable {
    let capitals = CAPITALS.iter().zip(&bake.capitals).filter_map(|(cap, pin)| {
        let (pin, d) = (pin.as_ref()?, &cap.dims);
        if d.w * d.h > 1 || cap.shore {
            return None;
        }
        let width = cap.plan.first()?.split_whitespace().count() as i32;
        let height = cap.plan.len() as i32;
        Some(SiteRow { px: pin.px, py: pin.py, exterior: true, width, height, first_block: "", town_city: true })
    });
    let places = bake.arena.iter().filter(|p| bake.capital_on(p.bx, p.by).is_none()).filter_map(|p| {
        let t = templates.arena_template(p)?;
        let e = &t.exterior.exterior_data;
        Some(SiteRow {
            px: p.bx,
            py: p.by,
            exterior: true,
            width: i32::from(e.width),
            height: i32::from(e.height),
            first_block: e.block_names.first().map_or("", String::as_str),
            town_city: t.map_table_data.location_type == types::TOWN_CITY,
        })
    });
    table_of(capitals.chain(places))
}

#[derive(Default)]
pub struct LandformSites {
    pub table: Option<SiteTable>,
    pub generation: u32,
    /// Pixels posted under an older table, built again once they publish.
    stale: BTreeSet<[i32; 2]>,
}

/// What a refresh asks of the stream.
#[derive(Debug, Default, PartialEq)]
pub struct Refreshed {
    /// The table moved (the terrain takes the new one).
    pub moved: bool,
    /// Standing pixels to build again behind their views.
    pub again: Vec<[i32; 2]>,
}

impl LandformSites {
    /// `refresh()`: `next` the table as the places stand now (None when they did not move), `built` the standing
    /// pixels, `in_flight` those being built, `owes` a pixel already owed a build.
    pub fn refresh(
        &mut self,
        next: Option<SiteTable>,
        built: &[[i32; 2]],
        in_flight: &[[i32; 2]],
        owes: impl Fn([i32; 2]) -> bool,
    ) -> Refreshed {
        let mut out = Refreshed::default();
        // a pixel posted under the old table, published since: built again, once
        let published: Vec<[i32; 2]> = self.stale.iter().copied().filter(|p| built.contains(p)).collect();
        for p in published {
            self.stale.remove(&p);
            if !owes(p) {
                out.again.push(p);
            }
        }
        self.stale.retain(|p| in_flight.contains(p));
        let Some(next) = next else { return out };
        let moved = sites_moved(self.table.as_ref(), Some(&next));
        if self.table.is_some() && moved.is_empty() {
            return out;
        }
        let first = self.table.is_none();
        self.table = Some(next);
        self.generation += 1;
        out.moved = true;
        if !first && !moved.is_empty() {
            let (again, stale) = rebuild_about(&moved, built, in_flight, &owes);
            out.again.extend(again);
            self.stale.extend(stale);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moved_site_builds_its_neighbours_again_and_the_first_table_none() {
        let mut h = LandformSites::default();
        let first = h.refresh(Some(HashMap::from([([1200, 40], 1)])), &[[1201, 40]], &[], |_| false);
        assert!(first.moved && first.again.is_empty(), "as the world mounts no pixel stands");
        let same = h.refresh(Some(HashMap::from([([1200, 40], 1)])), &[[1201, 40]], &[], |_| false);
        assert!(!same.moved);
        let next =
            h.refresh(Some(HashMap::from([([1200, 40], 2)])), &[[1201, 40], [1300, 40]], &[[1199, 41]], |_| false);
        assert_eq!(next.again, vec![[1201, 40]]);
        let later = h.refresh(None, &[[1199, 41]], &[], |_| false);
        assert_eq!(later.again, vec![[1199, 41]], "the one in flight, once it published");
        assert_eq!(h.generation, 2);
    }

    #[test]
    fn the_table_is_keyed_by_the_site_pixel() {
        let row = SiteRow {
            px: -1200,
            py: 400,
            exterior: true,
            width: 2,
            height: 2,
            first_block: "TVRNAL01.RMB",
            town_city: false,
        };
        let t = table_of([row, SiteRow { px: 10, py: 10, ..row }]);
        assert_eq!(t.keys().collect::<Vec<_>>(), vec![&[-1200, 400]], "a Bay pixel never takes a site");
    }

    #[test]
    fn the_bakes_places_and_inland_capitals_stand_sites_past_the_bay() {
        let (Ok(bake), Some(a)) = (PlacesBake::load_default(), dfo_assets::arena2_path()) else { return };
        let Ok([m, c, p]) = crate::places::maps_bytes(&a) else { return };
        let maps = dfo_assets::maps::MapsFile::new(&m, &c, &p).expect("MAPS.BSA");
        let t = sites_of(&bake, &Templates::new(&dfo_scene::build::all_locations(&maps)));
        assert!(t.len() > 100, "{} sites", t.len());
        assert!(t.keys().all(|&[x, y]| !dfo_terrain::in_bay(x, y)), "never a Bay pixel");
        let inland = CAPITALS.iter().zip(&bake.capitals).filter(|(c, p)| p.is_some() && !c.shore && c.dims.w == 1);
        for (_, pin) in inland {
            let pin = pin.as_ref().unwrap();
            assert!(t.contains_key(&[pin.px, pin.py]), "the capital {} levelled as a town", pin.key);
        }
    }
}
