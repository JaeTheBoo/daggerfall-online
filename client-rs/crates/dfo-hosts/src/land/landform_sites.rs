//! The landform sites past the Bay (src/scenes/landformSitesHost.js): when the table of sites moves (a site made, gone or
//! another rect), the standing pixels within its reach are built again behind their views, and the ones in flight once
//! they publish. The table itself is src/world/landforms.js's; the rebuild queue is the host's.

use std::collections::{BTreeSet, HashMap, HashSet};

/// How far a site moves the ground, pixels (the 5x5 of src/world/landforms.js sitesAbout).
pub const SITE_REACH_PIXELS: i32 = 2;

/// sitesMoved: the pixels whose site moved from one table to the next, in key order. A table maps a pixel to its
/// site's rect id; None is no table.
pub fn sites_moved(was: Option<&HashMap<[i32; 2], u32>>, now: Option<&HashMap<[i32; 2], u32>>) -> Vec<[i32; 2]> {
    let mut out = BTreeSet::new();
    for (k, v) in now.into_iter().flatten() {
        if was.and_then(|w| w.get(k)) != Some(v) {
            out.insert([k[1], k[0]]);
        }
    }
    for k in was.into_iter().flat_map(|w| w.keys()) {
        if !now.is_some_and(|n| n.contains_key(k)) {
            out.insert([k[1], k[0]]);
        }
    }
    // world keys order by row, then column
    out.into_iter().map(|[y, x]| [x, y]).collect()
}

/// pixelsMovedBy: the pixels within SITE_REACH_PIXELS of any of `sites`.
pub fn pixels_moved_by(sites: &[[i32; 2]]) -> HashSet<[i32; 2]> {
    let r = SITE_REACH_PIXELS;
    sites.iter().flat_map(|&[x, y]| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| [x + dx, y + dy]))).collect()
}

/// rebuildAbout: of the standing pixels, those the moved sites reach (and not owed a build behind their view), and of
/// the ones in flight, those to build again once they publish.
pub fn rebuild_about(
    moved: &[[i32; 2]],
    built: &[[i32; 2]],
    in_flight: &[[i32; 2]],
    owes: impl Fn([i32; 2]) -> bool,
) -> (Vec<[i32; 2]>, Vec<[i32; 2]>) {
    let reach = pixels_moved_by(moved);
    let again = built.iter().copied().filter(|p| reach.contains(p) && !owes(*p)).collect();
    let stale = in_flight.iter().copied().filter(|p| reach.contains(p)).collect();
    (again, stale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_sites_reach_their_pixels() {
        let was = HashMap::from([([5, 1], 1), ([2, 3], 2), ([9, 0], 3)]);
        let now = HashMap::from([([5, 1], 1), ([2, 3], 4), ([1, 0], 5)]);
        assert_eq!(sites_moved(Some(&was), Some(&now)), vec![[1, 0], [9, 0], [2, 3]]);
        assert_eq!(sites_moved(None, Some(&now)).len(), 3);
        assert!(sites_moved(Some(&now), Some(&now)).is_empty());
        assert_eq!(pixels_moved_by(&[[0, 0]]).len(), 25);
        let (again, stale) = rebuild_about(&[[0, 0]], &[[2, 2], [3, 0], [-1, 1]], &[[0, -2], [0, 3]], |p| p == [-1, 1]);
        assert_eq!(again, vec![[2, 2]]);
        assert_eq!(stale, vec![[0, -2]]);
    }
}
