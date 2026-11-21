//! The Portal Book's host (src/scenes/portalBookHost.js): the book's box over the world (keep this house, open a portal
//! to a kept spot, forget one). The box and its picks are dfo-ui-world's `portal_book`; a keep, a forget and a portal
//! opened are asked of the world (the book is the save's, a stone the pack's).

use dfo_ui::talk::ChoiceWindow;
use dfo_ui_world::portal_book::{book_pick, book_window, forget_pick, forget_window, BookAnswer, PortalSpot};

use super::feed::WindowRows;
use super::{HostBox, WinFrame, WinOut};

pub use dfo_ui_world::portal_book::SCREEN;

pub const UNPORTED: &[(&str, &str)] = &[];

/// The book as the world said it: the kept spots, the stones carried, and whether the house stood in may be kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub spots: Vec<PortalSpot>,
    pub stones: u32,
    pub here: bool,
}

#[derive(Default)]
pub struct PortalBookHost {
    /// The book open, and whether its forget menu is up.
    pub open: Option<(Book, bool)>,
}

fn boxed(w: ChoiceWindow) -> HostBox {
    HostBox { screen: SCREEN, lines: w.lines, options: w.options.into_iter().map(|o| (o.code, o.label)).collect() }
}

// shortcut: the book is opened by its item's use, which no host routes yet; call open_book there.
#[allow(dead_code)]
fn interior(f: &WinFrame) -> bool {
    matches!(f.view.place, Some(dfo_intent::Place::Interior { .. }))
}

/// The save's book (`readPortalBook(playerEntity.portalBook)`) and its Portal Stones (`portalStonesIn`), when item
/// `item` of the save's pack is a Portal Book (world.js `openPortal`'s `isPortalBook`); None for any other item.
// shortcut: `here` (bookHouseOf: the house stood in may be kept) is false; read the visit's home and deed when the
// interior host carries them online.
pub fn book_of(entity: &serde_json::Value, item: u64) -> Option<Book> {
    let items = entity["items"].as_array()?;
    let tpl = |i: &serde_json::Value| i["templateIndex"].as_f64();
    let used = items.iter().find(|i| i["id"].as_f64() == Some(item as f64))?;
    if !dfo_events::gate::spoils::is_portal_book(tpl(used), used["group"].as_str()) {
        return None;
    }
    let stones = (items.iter().filter(|i| dfo_events::gate::spoils::is_portal_stone(tpl(i))))
        .map(|i| i["stackCount"].as_f64().unwrap_or(1.0))
        .sum::<f64>();
    let spots = dfo_sysb::nr::portal_book::read_portal_book(&entity["portalBook"]);
    let kind = |s: &serde_json::Value| match s["k"].as_str() {
        Some("home") => Some(dfo_ui_world::portal_book::SpotKind::Home),
        Some("hall") => Some(dfo_ui_world::portal_book::SpotKind::Hall),
        Some("friend") => Some(dfo_ui_world::portal_book::SpotKind::Friend),
        _ => None,
    };
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
    let spots = spots.iter().filter_map(|s| Some(PortalSpot { k: kind(s)?, n: text(&s["n"]), t: text(&s["t"]) }));
    Some(Book { spots: spots.collect(), stones: stones as u32, here: false })
}

impl PortalBookHost {
    /// `open()`: the book's box.
    #[allow(dead_code)]
    pub fn open_book(&mut self, book: Book, f: &WinFrame) -> WinOut {
        let b = boxed(book_window(&book.spots, book.stones, interior(f), book.here));
        self.open = Some((book, false));
        WinOut { boxes: vec![b], ..Default::default() }
    }

    /// A key on the book's box (or on its forget menu).
    pub fn pick(&mut self, code: &str, f: &WinFrame, _rows: &dyn WindowRows) -> WinOut {
        let Some((book, forgetting)) = self.open.take() else { return WinOut::default() };
        let exterior = matches!(f.view.place, Some(dfo_intent::Place::Exterior { .. }));
        let a = if forgetting {
            forget_pick(code, book.spots.len())
        } else {
            book_pick(code, book.spots.len(), book.here, exterior)
        };
        match a {
            BookAnswer::Ask(u) => WinOut { intents: vec![dfo_intent::Intent::Ui(u)], ..Default::default() },
            BookAnswer::Say(l) => WinOut { says: vec![l], ..Default::default() },
            BookAnswer::ForgetMenu => {
                let b = boxed(forget_window(&book.spots));
                self.open = Some((book, true));
                WinOut { boxes: vec![b], ..Default::default() }
            }
            BookAnswer::Close => WinOut::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_world::portal_book::SpotKind;

    #[test]
    fn the_book_keeps_opens_and_forgets_through_the_world() {
        let view = dfo_intent::WorldView::default();
        let f = WinFrame { now_ms: 0.0, wall_ms: 0.0, view: &view, player: None, covered: false };
        let spot = PortalSpot { k: SpotKind::Home, n: String::new(), t: "Wayrest".into() };
        let book = Book { spots: vec![spot], stones: 2, here: false };
        let mut h = PortalBookHost::default();
        let out = h.open_book(book.clone(), &f);
        assert_eq!(out.boxes[0].lines[1], "You carry 2 Portal Stones.");
        let rows = super::super::feed::NoRows;
        assert_eq!(h.pick("KeyF", &f, &rows).boxes[0].lines, vec!["Forget which spot?".to_string()]);
        assert_eq!(h.pick("Digit1", &f, &rows).intents.len(), 1, "forget asked");
        let out_view = dfo_intent::WorldView {
            place: Some(dfo_intent::Place::Exterior { px: 1, py: 1, region: String::new(), location: String::new() }),
            ..Default::default()
        };
        let f = WinFrame { view: &out_view, ..f };
        h.open_book(book, &f);
        let out = h.pick("Digit1", &f, &rows);
        assert!(matches!(&out.intents[0], dfo_intent::Intent::Ui(u) if u.verb == "open"));
    }

    #[test]
    fn the_saves_book_and_stones_open_from_the_book_item() {
        let book = serde_json::json!({"templateIndex": dfo_events::gate::spoils::PORTAL_BOOK_TEMPLATE,
            "group": "UselessItems2", "id": 7});
        let stone = serde_json::json!({"templateIndex": dfo_events::gate::spoils::PORTAL_STONE_TEMPLATE,
            "stackCount": 3, "id": 8});
        let spot = serde_json::json!({"k": "home", "n": "", "t": "Wayrest", "m": 9, "b": 1, "d": [850, 200],
            "a": [850.5 * 32768.0, 2.0, 299.5 * 32768.0], "w": 0.5});
        let entity = serde_json::json!({"items": [book, stone], "portalBook": [spot]});
        let b = book_of(&entity, 7).expect("the book");
        assert_eq!((b.stones, b.spots.len()), (3, 1), "{b:?}");
        assert!(book_of(&entity, 8).is_none(), "a stone is no book");
    }
}
