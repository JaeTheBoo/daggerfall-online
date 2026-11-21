//! The shared model library (`src/ui/poi/poiLibraryPanel.js`): the shelf with its search, and the keep dialog.
//!
//! The store's items and the builder's rights come through [`LibraryState`]; the search and its paging are ported
//! here because they decide what the page shows.

use super::{fill, Built};
use dfo_ui::page::{Cell, PageHit, Row};

/// How many entries a page of the shelf shows before "Show more".
pub const SHELF_PAGE: usize = 60;

/// One model on the shelf.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShelfItem {
    pub id: String,
    pub name: String,
    pub tags: Vec<String>,
    pub by: String,
    pub parts: usize,
    pub triangles: usize,
}

/// Every word of the query is somewhere in the name, the tags or the maker (`shelfMatches`).
pub fn shelf_matches(item: &ShelfItem, query: &str) -> bool {
    let hay = std::iter::once(item.name.as_str())
        .chain(item.tags.iter().map(String::as_str))
        .chain(std::iter::once(item.by.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    query.to_lowercase().split_whitespace().all(|w| hay.contains(w))
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// The store and the builder, as the library reads them.
pub trait LibraryState {
    /// `None` while the store is asked.
    fn items(&self) -> Option<&[ShelfItem]>;
    fn query(&self) -> &str;
    fn mine_only(&self) -> bool;
    /// How many matches show (grows by [`SHELF_PAGE`]).
    fn shown(&self) -> usize;
    fn handle(&self) -> Option<&str>;
    fn approver(&self) -> bool;
    /// The `.glb` writer is wired.
    fn can_export(&self) -> bool;
    /// The entry whose "Take off the shelf" was pressed once.
    fn dropping(&self) -> Option<&str>;
    /// The status line (a refusal, "Kept in the library: ...").
    fn said(&self) -> &str;
}

#[derive(Debug, Clone, PartialEq)]
pub enum LibraryRequest {
    EditQuery,
    ToggleMine,
    Refresh,
    Close,
    ShowMore,
    Place(String),
    SaveGlb(String),
    Change(String),
    /// First press asks, the second takes it off.
    Drop(String),
}

/// The keep dialog's facts (`keep`): the source's counts and the words typed so far.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Keep {
    pub name: String,
    pub tags: String,
    pub about: String,
    pub parts: usize,
    pub lights: usize,
    pub problems: Vec<String>,
    pub busy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepRequest {
    EditName,
    EditTags,
    EditAbout,
    Keep,
    Cancel,
}

fn mine(s: &dyn LibraryState, it: &ShelfItem) -> bool {
    s.handle().is_some_and(|h| it.by.to_lowercase() == h.to_lowercase())
}

/// The shelf's page.
pub fn library_page(s: &dyn LibraryState) -> Built<LibraryRequest> {
    type B = Built<LibraryRequest>;
    let mut b = B::new("Library", vec![], 0);
    b.note("Models shared by every builder. Place one, then click where it should stand.");
    let q = s.query();
    let find = if q.is_empty() { "Search by name, tag or maker".to_string() } else { q.to_string() };
    b.row(
        Row::plain(find, vec![]),
        Some(LibraryRequest::EditQuery),
        vec![B::button("Edit", LibraryRequest::EditQuery)],
    );
    b.row(
        Row::plain("Mine", vec![]),
        Some(LibraryRequest::ToggleMine),
        vec![(Cell::Toggle(s.mine_only()), Some(LibraryRequest::ToggleMine))],
    );
    b.row(
        Row::plain("", vec![]),
        None,
        vec![B::button("Refresh the list", LibraryRequest::Refresh), B::button("Cancel", LibraryRequest::Close)],
    );
    let Some(items) = s.items() else {
        b.note("Asking the store...");
        return b;
    };
    let hits: Vec<&ShelfItem> =
        items.iter().filter(|it| (!s.mine_only() || mine(s, it)) && shelf_matches(it, q)).collect();
    for it in hits.iter().take(s.shown()) {
        b.title(it.name.clone());
        if !it.tags.is_empty() {
            b.note(it.tags.join(" · "));
        }
        b.note(format!(
            "by {} · {} · {}",
            it.by,
            plural(it.parts, "part", "parts"),
            plural(it.triangles, "triangle", "triangles")
        ));
        let mut cells = vec![B::button("Place", LibraryRequest::Place(it.id.clone()))];
        if s.can_export() {
            cells.push(B::button("Save as .glb", LibraryRequest::SaveGlb(it.id.clone())));
        }
        if mine(s, it) || s.approver() {
            cells.push(B::button("Change...", LibraryRequest::Change(it.id.clone())));
            let drop =
                if s.dropping() == Some(it.id.as_str()) { "Take it off the shelf?" } else { "Take off the shelf" };
            cells.push(B::button(drop, LibraryRequest::Drop(it.id.clone())));
        }
        b.row(Row::plain("", vec![]), None, cells);
    }
    if hits.is_empty() {
        b.note(if items.is_empty() {
            "The shelf is empty. Keep a model from its inspector, or as you import it."
        } else {
            "Nothing on the shelf matches."
        });
    }
    if hits.len() > s.shown() {
        let more = fill("Show more ({n} more)", &[("n", &(hits.len() - s.shown()).to_string())]);
        b.row(Row::plain("", vec![]), None, vec![B::button(more, LibraryRequest::ShowMore)]);
    }
    b.view.foot = s.said().to_string();
    b
}

/// The keep dialog's page.
pub fn keep_page(k: &Keep) -> Built<KeepRequest> {
    type B = Built<KeepRequest>;
    let mut b = B::new("Keep in the library", vec![], 0);
    b.note("Every builder can place it. Its picture is drawn from its parts.");
    b.note(format!("{}, {}", plural(k.parts, "part", "parts"), plural(k.lights, "light", "lights")));
    for (word, v, r) in [
        ("Name", &k.name, KeepRequest::EditName),
        ("Tags", &k.tags, KeepRequest::EditTags),
        ("Description", &k.about, KeepRequest::EditAbout),
    ] {
        let shown =
            if v.is_empty() && r == KeepRequest::EditTags { "ruin, stone, small".to_string() } else { v.clone() };
        b.row(Row::plain(word, vec![]), Some(r), vec![B::text(shown), B::button("Edit", r)]);
    }
    for p in k.problems.iter().take(12) {
        b.note(p.clone());
    }
    let keep = if k.busy { B::off("Keep it") } else { B::button("Keep it", KeepRequest::Keep) };
    b.row(Row::plain("", vec![]), None, vec![keep, B::button("Cancel", KeepRequest::Cancel)]);
    b
}

/// A press on the library: the close is the "Cancel".
pub fn library_hit(b: &Built<LibraryRequest>, hit: PageHit) -> Option<LibraryRequest> {
    if hit == PageHit::Close {
        return Some(LibraryRequest::Close);
    }
    b.act(hit)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub struct Shelf {
        pub items: Option<Vec<ShelfItem>>,
        pub shown: usize,
    }

    impl LibraryState for Shelf {
        fn items(&self) -> Option<&[ShelfItem]> {
            self.items.as_deref()
        }
        fn query(&self) -> &str {
            ""
        }
        fn mine_only(&self) -> bool {
            false
        }
        fn shown(&self) -> usize {
            self.shown
        }
        fn handle(&self) -> Option<&str> {
            Some("Mob")
        }
        fn approver(&self) -> bool {
            false
        }
        fn can_export(&self) -> bool {
            true
        }
        fn dropping(&self) -> Option<&str> {
            Some("b")
        }
        fn said(&self) -> &str {
            ""
        }
    }

    pub fn shelf() -> Shelf {
        let it = |id: &str, name: &str, by: &str| ShelfItem {
            id: id.into(),
            name: name.into(),
            tags: vec!["ruin".into(), "stone".into()],
            by: by.into(),
            parts: 3,
            triangles: 1,
        };
        Shelf {
            items: Some(vec![it("a", "Old well", "Jae"), it("b", "Broken tower", "mob"), it("c", "Shrine", "Latty")]),
            shown: 2,
        }
    }

    #[test]
    fn search_paging_and_rights() {
        let item =
            ShelfItem { name: "Old Well".into(), tags: vec!["stone".into()], by: "Jae".into(), ..ShelfItem::default() };
        assert!(shelf_matches(&item, "  well  JAE "));
        assert!(!shelf_matches(&item, "well wood"));
        assert!(shelf_matches(&item, ""));
        let b = library_page(&shelf());
        let labels: Vec<_> = b
            .view
            .rows
            .iter()
            .flat_map(|r| r.cells.iter())
            .filter_map(|c| match c {
                Cell::Button { label, .. } => Some(label.as_str()),
                _ => None,
            })
            .collect();
        // only the builder's own entry may change; the asked drop shows its question
        assert_eq!(labels.iter().filter(|l| **l == "Change...").count(), 1);
        assert!(labels.contains(&"Take it off the shelf?"));
        assert!(labels.contains(&"Show more (1 more)"));
        assert!(b.view.rows.iter().any(|r| r.label == "by Jae · 3 parts · 1 triangle"));
        let empty = library_page(&Shelf { items: None, shown: 60 });
        assert_eq!(empty.view.rows.last().unwrap().label, "Asking the store...");
    }
}
