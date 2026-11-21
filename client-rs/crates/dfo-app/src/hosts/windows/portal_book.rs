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
}
