//! The pack picker's sift (`src/ui/packPicker.js` `siftEntries`): which of a picker's entries show under a search, a
//! page, a tier and a metal. The picker's tiles are the drawing thread's.

use serde_json::Value;

use super::store_filter::{
    store_filter_accepts, store_material_accepts, store_query, store_rarity_accepts, StoreFilter, StoreTests,
};

/// An entry a picker offers: its piece and the name its tile wears.
pub struct PackEntry<'a> {
    pub item: &'a Value,
    pub name: &'a str,
}

/// `siftEntries`: the places of the entries a sift shows, in their own order - every one when the sift leaves all in.
pub fn sift_entries(entries: &[PackEntry], s: &StoreFilter, tests: &StoreTests) -> Vec<usize> {
    let q = store_query(&s.query);
    let all = q.is_empty() && s.cat == "all" && s.rarity == "all" && s.material == "all";
    (0..entries.len())
        .filter(|&i| {
            let e = &entries[i];
            all || (store_filter_accepts(e.item, &s.cat, tests)
                && store_rarity_accepts(e.item, &s.rarity)
                && store_material_accepts(e.item, &s.material, tests)
                && (q.is_empty() || e.name.to_lowercase().contains(&q)))
        })
        .collect()
}
