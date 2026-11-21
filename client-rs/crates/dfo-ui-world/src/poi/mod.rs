//! The POI editor's windows, ported from `src/ui/poi`: the editor's bar, outliner and inspector ([`editor`]), the
//! shared model library ([`library`]), the approvals queue and history ([`review`]), the UV editor's tools ([`uv`]),
//! and a POI's mark on the world maps ([`marks`]).
//!
//! The JS draws these as DOM panels over the editor's world; here each is a dfo-ui page. The store, the law's checks
//! and the editor's undo stack are the caller's: each window reads them through a trait and hands back a request.
//! A field a builder types into comes back as an `Edit` request naming the field; the app opens its text entry.

pub mod editor;
pub mod library;
pub mod marks;
pub mod review;
pub mod uv;

use dfo_ui::page::{Cell, PageHit, PageView, Row};

/// A page built with the request behind each row and each cell, so a press maps straight to its request.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Built<A> {
    pub view: PageView,
    pub row_acts: Vec<Option<A>>,
    pub cell_acts: Vec<Vec<Option<A>>>,
}

impl<A: Clone> Built<A> {
    pub fn new(title: impl Into<String>, tabs: Vec<String>, tab: usize) -> Built<A> {
        Built {
            view: PageView { title: title.into(), tabs, tab, rows: vec![], foot: String::new() },
            row_acts: vec![],
            cell_acts: vec![],
        }
    }

    /// A row; `on_row` answers a press on its label, `cells` each pair a cell and its request.
    pub fn row(&mut self, row: Row, on_row: Option<A>, cells: Vec<(Cell, Option<A>)>) {
        let (cs, acts): (Vec<Cell>, Vec<Option<A>>) = cells.into_iter().unzip();
        self.view.rows.push(Row { cells: cs, ..row });
        self.row_acts.push(on_row);
        self.cell_acts.push(acts);
    }

    pub fn title(&mut self, label: impl Into<String>) {
        self.row(Row::title(label), None, vec![]);
    }

    pub fn note(&mut self, label: impl Into<String>) {
        self.row(Row::note(label), None, vec![]);
    }

    /// A button cell.
    pub fn button(label: impl Into<String>, act: A) -> (Cell, Option<A>) {
        (Cell::Button { label: label.into(), enabled: true }, Some(act))
    }

    /// A button that shows but answers nothing.
    pub fn off(label: impl Into<String>) -> (Cell, Option<A>) {
        (Cell::Button { label: label.into(), enabled: false }, None)
    }

    pub fn text(label: impl Into<String>) -> (Cell, Option<A>) {
        (Cell::Text(label.into()), None)
    }

    /// The request behind a row or cell press (tabs and the close are the window's own).
    pub fn act(&self, hit: PageHit) -> Option<A> {
        match hit {
            PageHit::Row(r) => self.row_acts.get(r).cloned().flatten(),
            PageHit::Cell { row, cell, .. } => self.cell_acts.get(row)?.get(cell).cloned().flatten(),
            _ => None,
        }
    }
}

/// The text core's `{name}` holes, filled.
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    args.iter().fold(template.to_string(), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
}
