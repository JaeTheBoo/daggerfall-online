//! The loot window's filter bar (src/ui/storeFilter.js): the search and three menus (the pack's pages plus Materials, the
//! rarity tiers the list holds, the metals its armour and weapons are made of), each listing only what the list
//! holds, with its count. Pure: the app says, per row, its page, whether it is a material, its tier and its metal.

/// `STORE_FILTERS`: All, Materials, then the pack's nine pages (src/ui/packPages.js `PACK_PAGES`), as (id, label).
pub const STORE_FILTERS: [(&str, &str); 11] = [
    ("all", "All"),
    ("materials", "Materials"),
    ("weapons", "Weapons"),
    ("armor", "Armor"),
    ("clothing", "Clothing"),
    ("magic", "Magic"),
    ("potions", "Potions"),
    ("ingredients", "Ingredients"),
    ("books", "Books"),
    ("valuables", "Valuables"),
    ("misc", "Misc"),
];

/// `RARITY_ORDER` with each tier's label.
pub const RARITY_ORDER: [(&str, &str); 7] = [
    ("common", "Common"),
    ("magic", "Magic"),
    ("rare", "Rare"),
    ("legendary", "Legendary"),
    ("aetheric", "Aetheric"),
    ("artifact", "Artifact"),
    ("gilded", "Gilded"),
];

/// `MATERIAL_ORDER`: leather and chain, then the plate and weapon metals.
pub const MATERIAL_ORDER: [&str; 12] = [
    "Leather",
    "Chain",
    "Iron",
    "Steel",
    "Silver",
    "Elven",
    "Dwarven",
    "Mithril",
    "Adamantium",
    "Ebony",
    "Orcish",
    "Daedric",
];

/// What the filter reads of one row.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterRow {
    /// `pageOf`'s id ("weapons" .. "misc").
    pub page: &'static str,
    /// `isMaterialItem`: the Materials Bag's own test.
    pub material_item: bool,
    /// `rarityOf`'s id ("common" .. "gilded").
    pub rarity: &'static str,
    /// `storeMaterialOf`: the metal the card says, or "".
    pub metal: String,
    /// The row's own name.
    pub name: String,
}

/// `freshStoreFilter()`: every menu on "all", no search.
#[derive(Debug, Clone, PartialEq)]
pub struct StoreFilter {
    pub cat: String,
    pub rarity: String,
    pub material: String,
    pub query: String,
}

impl Default for StoreFilter {
    fn default() -> Self {
        StoreFilter { cat: "all".into(), rarity: "all".into(), material: "all".into(), query: String::new() }
    }
}

/// One menu entry: its id, label and count.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterOption {
    pub id: String,
    pub label: String,
    pub count: usize,
}

/// One closed menu as the bar draws it: its entries and the chosen one's index.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterMenu {
    pub options: Vec<FilterOption>,
    pub chosen: usize,
    /// Whether the menu's words carry the count (the page menu: always; the others: every entry but their name's).
    pub count_all: bool,
}

impl FilterMenu {
    /// An entry's words: `label (count)`, except the rarity and material menus' own names.
    pub fn text(&self, i: usize) -> String {
        let o = &self.options[i];
        if self.count_all || o.id != "all" {
            format!("{} ({})", o.label, o.count)
        } else {
            o.label.clone()
        }
    }
}

fn cat_accepts(r: &FilterRow, cat: &str) -> bool {
    match cat {
        "materials" => r.material_item,
        _ if cat == "all" || !STORE_FILTERS.iter().any(|f| f.0 == cat) => true,
        _ => r.page == cat,
    }
}

fn rarity_accepts(r: &FilterRow, rarity: &str) -> bool {
    !RARITY_ORDER.iter().any(|t| t.0 == rarity) || r.rarity == rarity
}

fn material_accepts(r: &FilterRow, material: &str) -> bool {
    !MATERIAL_ORDER.contains(&material) || r.metal == material
}

/// `storeQuery`: trimmed, lower-cased, at most 40 characters.
pub fn store_query(q: &str) -> String {
    q.trim().to_lowercase().chars().take(40).collect()
}

/// `filterStore`: the indices of the rows the filter shows, in the list's order.
pub fn filter_store(rows: &[FilterRow], f: &StoreFilter) -> Vec<usize> {
    let q = store_query(&f.query);
    (0..rows.len())
        .filter(|&i| {
            let r = &rows[i];
            cat_accepts(r, &f.cat)
                && rarity_accepts(r, &f.rarity)
                && material_accepts(r, &f.material)
                && (q.is_empty() || r.name.to_lowercase().contains(&q))
        })
        .collect()
}

fn chosen_of(options: &[FilterOption], id: &str) -> usize {
    options.iter().position(|o| o.id == id).unwrap_or(0)
}

/// `storeFilterOptions`, `storeRarityOptions` and `storeMaterialOptions`: the three menus over `rows`. The rarity
/// menu is absent while the ladder is off (`rarity_on` false).
pub fn store_menus(rows: &[FilterRow], f: &StoreFilter, rarity_on: bool) -> Vec<FilterMenu> {
    let mut out = Vec::new();
    let pages: Vec<FilterOption> = STORE_FILTERS
        .iter()
        .filter_map(|(id, label)| {
            let count = if *id == "all" { rows.len() } else { rows.iter().filter(|r| cat_accepts(r, id)).count() };
            (*id == "all" || count > 0 || *id == f.cat).then(|| FilterOption {
                id: id.to_string(),
                label: label.to_string(),
                count,
            })
        })
        .collect();
    out.push(FilterMenu { chosen: chosen_of(&pages, &f.cat), options: pages, count_all: true });
    if rarity_on {
        let mut tiers = vec![FilterOption { id: "all".into(), label: "Rarity".into(), count: rows.len() }];
        for (id, label) in RARITY_ORDER {
            let count = rows.iter().filter(|r| r.rarity == id).count();
            if count > 0 || id == f.rarity {
                tiers.push(FilterOption { id: id.into(), label: label.into(), count });
            }
        }
        out.push(FilterMenu { chosen: chosen_of(&tiers, &f.rarity), options: tiers, count_all: false });
    }
    let mut metals = vec![FilterOption { id: "all".into(), label: "Material".into(), count: rows.len() }];
    for id in MATERIAL_ORDER {
        let count = rows.iter().filter(|r| r.metal == id).count();
        if count > 0 || id == f.material {
            metals.push(FilterOption { id: id.into(), label: id.into(), count });
        }
    }
    out.push(FilterMenu { chosen: chosen_of(&metals, &f.material), options: metals, count_all: false });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(page: &'static str, rarity: &'static str, metal: &str, name: &str) -> FilterRow {
        FilterRow { page, material_item: false, rarity, metal: metal.into(), name: name.into() }
    }

    #[test]
    fn the_menus_list_what_the_pile_holds_and_the_filter_narrows_it() {
        let rows = vec![
            row("weapons", "common", "Steel", "Longsword"),
            row("weapons", "rare", "Steel", "Dagger"),
            row("armor", "common", "Chain", "Cuirass"),
            row("valuables", "common", "", "Ruby"),
        ];
        let f = StoreFilter::default();
        let m = store_menus(&rows, &f, true);
        assert_eq!(m[0].text(0), "All (4)");
        assert_eq!(
            m[0].options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(),
            ["all", "weapons", "armor", "valuables"]
        );
        assert_eq!((m[1].text(0), m[1].text(2)), ("Rarity".into(), "Rare (1)".into()));
        assert_eq!(m[2].options.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["all", "Chain", "Steel"]);
        assert_eq!(filter_store(&rows, &f), [0, 1, 2, 3]);
        let f = StoreFilter { cat: "weapons".into(), query: "  DAG ".into(), ..StoreFilter::default() };
        assert_eq!(filter_store(&rows, &f), [1]);
        let f = StoreFilter { material: "Chain".into(), ..StoreFilter::default() };
        assert_eq!(filter_store(&rows, &f), [2]);
        // a chosen page that holds nothing now stays listed, at nought
        let f = StoreFilter { cat: "books".into(), ..StoreFilter::default() };
        let m = store_menus(&rows, &f, false);
        assert_eq!((m.len(), m[0].text(m[0].chosen)), (2, "Books (0)".into()));
    }
}
