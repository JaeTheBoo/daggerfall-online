//! The landform sites past the Bay (src/scenes/landformSitesHost.js `createLandformSites`): the table of sites made
//! again when what stands the places moved, and the standing pixels a moved site reaches built again behind their
//! views, the ones in flight once they publish. The picks are dfo-hosts `land::landform_sites`.
//!
//! The table itself is dfo-rulesl `landform_beyond::landform_sites_beyond` over the places' rows ([`table_of`]); the
//! caller hands it to [`LandformSites::refresh`], and the terrain's `setLandformBeyond` and the stream's rebuild queue
//! take what it answers.

use std::collections::{BTreeSet, HashMap};

use dfo_hosts::land::landform_sites::{rebuild_about, sites_moved};
use dfo_intent::WORLD_PIXEL_SPAN;
use dfo_rulesl::landform_beyond::{landform_sites_beyond, SiteRow};

/// A table of sites: a pixel to its site's rect id.
pub type SiteTable = HashMap<[i32; 2], u32>;

/// `landformSitesBeyond(rows)` as a table by pixel: each world pixel key read back to its [px, py].
pub fn table_of<'a>(rows: impl IntoIterator<Item = SiteRow<'a>>) -> SiteTable {
    let side = 2 * WORLD_PIXEL_SPAN as u32;
    let pixel = |k: u32| [(k % side) as i32 - WORLD_PIXEL_SPAN, (k / side) as i32 - WORLD_PIXEL_SPAN];
    landform_sites_beyond(rows).into_iter().map(|(k, rect)| (pixel(k), rect)).collect()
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
}
