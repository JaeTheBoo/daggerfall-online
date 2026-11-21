//! The Vendor page of the home traders (`src/ui/vendor/vendorPage.js`): your traders, what stands at each with its
//! days left and Take back, what they have sold, the takings to collect, and the search over a region's traders
//! that sets or clears the waypoint. Drawn with the classic [`page`](crate::page) kit in place of the pause window's
//! DOM pane.
//!
//! The reads and the acts are the market service's ([`VendorState`]); a press answers a [`VendorIntent`]. The
//! search words are typed into a field the caller keeps (`query`). Departures: the pieces' pictures and their stats
//! panel are not drawn.

use crate::page::{Cell, Page, PageHit, PageView, Row};
use crate::text::Font;
use crate::Quads;

/// `leftText`: days or hours a piece still stands (`now` and `expires_at` in unix seconds).
pub fn left_text(expires_at: f64, now: f64) -> String {
    let left = (expires_at - now).max(0.0);
    if left >= 86_400.0 {
        format!("{}d left", (left / 86_400.0).floor())
    } else {
        format!("{}h left", (left / 3600.0).ceil().max(1.0))
    }
}

/// `agoText`.
pub fn ago_text(at: f64, now: f64) -> String {
    let s = (now - at).max(0.0);
    if s < 3600.0 {
        format!("{}m ago", (s / 60.0).round().max(1.0))
    } else if s < 86_400.0 {
        format!("{}h ago", (s / 3600.0).round())
    } else {
        format!("{}d ago", (s / 86_400.0).round())
    }
}

/// One piece at a trader, or one sale, or one search hit.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VendorLine {
    pub name: String,
    /// The line under it: the price and the days left, what a sale brought, the owner and the town.
    pub meta: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Trader {
    pub town: String,
    pub pieces: Vec<VendorLine>,
}

/// The market's reads for the page.
pub trait VendorState {
    /// Your traders, or the line to show while they are read or cannot be.
    fn traders(&self) -> Result<Vec<Trader>, String>;
    /// What they sold, newest first.
    fn sold(&self) -> Vec<VendorLine>;
    /// `VENDOR_PAGE_TEXT.takings`: the takings line, and whether there is gold to collect.
    fn takings(&self) -> (String, bool);
    /// The search's region name, the query and its hits (each with whether it is the waypoint).
    fn search(&self) -> (String, String, Vec<(VendorLine, bool)>);
    /// The waypoint set, named.
    fn waypoint(&self) -> Option<String>;
    /// The last act's word.
    fn word(&self) -> String {
        String::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VendorTab {
    #[default]
    Mine,
    Find,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VendorIntent {
    None,
    Close,
    Tab(VendorTab),
    /// Take back piece `piece` of trader `trader`.
    TakeBack {
        trader: usize,
        piece: usize,
    },
    Collect,
    /// Edit the search words.
    EditQuery,
    /// The previous or next region to search.
    Region(i32),
    /// Set (or clear, when it is the waypoint) hit `i` as the waypoint.
    Waypoint(usize),
    ClearWaypoint,
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Piece(usize, usize),
    Collect,
    Query,
    Region,
    Hit(usize),
    Clear,
}

#[derive(Debug, Default)]
pub struct VendorWindow {
    pub tab: VendorTab,
    kit: Page,
}

impl VendorWindow {
    fn view(&self, s: &dyn VendorState) -> (PageView, Vec<Act>) {
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        match self.tab {
            VendorTab::Mine => {
                push(Row::title("Your traders"), Act::None);
                match s.traders() {
                    Err(line) => push(Row::note(line), Act::None),
                    Ok(t) if t.is_empty() => push(Row::note("You have no trader."), Act::None),
                    Ok(traders) => {
                        for (ti, t) in traders.iter().enumerate() {
                            push(Row::plain(t.town.clone(), vec![]), Act::None);
                            if t.pieces.is_empty() {
                                push(Row::note("Nothing is up for sale."), Act::None);
                            }
                            for (pi, p) in t.pieces.iter().enumerate() {
                                let take = Cell::Button { label: "Take back".into(), enabled: true };
                                push(Row::plain(p.name.clone(), vec![take]), Act::Piece(ti, pi));
                                push(Row::note(p.meta.clone()), Act::None);
                            }
                        }
                    }
                }
                let (line, any) = s.takings();
                push(Row::plain(line, vec![Cell::Button { label: "Collect".into(), enabled: any }]), Act::Collect);
                push(Row::title("Sold"), Act::None);
                let sold = s.sold();
                if sold.is_empty() {
                    push(Row::note("Your traders have sold nothing yet."), Act::None);
                }
                for l in sold {
                    push(Row::plain(l.name, vec![]), Act::None);
                    push(Row::note(l.meta), Act::None);
                }
            }
            VendorTab::Find => {
                let (region, query, hits) = s.search();
                push(Row::title("Find traders"), Act::None);
                push(Row::plain("Region", vec![Cell::Step(region)]), Act::Region);
                let q = if query.is_empty() { "Search...".to_string() } else { query };
                push(Row::plain(q, vec![Cell::Button { label: "Search".into(), enabled: true }]), Act::Query);
                if let Some(w) = s.waypoint() {
                    let clear = Cell::Button { label: "Clear".into(), enabled: true };
                    push(Row::plain(format!("Waypoint: {w}"), vec![clear]), Act::Clear);
                }
                if hits.is_empty() {
                    push(Row::note("No trader's goods match that search."), Act::None);
                }
                for (i, (l, on)) in hits.into_iter().enumerate() {
                    let cell = Cell::Button { label: if on { "Clear" } else { "Waypoint" }.into(), enabled: true };
                    let mut row = Row::plain(l.name, vec![cell]);
                    row.selected = on;
                    push(row, Act::Hit(i));
                    push(Row::note(l.meta), Act::None);
                }
            }
        }
        let tabs = vec!["Your traders".into(), "Find traders".into()];
        let tab = usize::from(self.tab == VendorTab::Find);
        (PageView { title: "Vendor".into(), tabs, tab, rows, foot: s.word() }, acts)
    }

    pub fn click(&mut self, s: &dyn VendorState, vx: f64, vy: f64) -> VendorIntent {
        let (v, acts) = self.view(s);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => VendorIntent::Close,
            Some(PageHit::Tab(i)) => {
                (self.tab, self.kit) = (if i == 0 { VendorTab::Mine } else { VendorTab::Find }, Page::default());
                VendorIntent::Tab(self.tab)
            }
            Some(PageHit::Cell { row, dir, .. }) => match acts[row] {
                Act::Piece(trader, piece) => VendorIntent::TakeBack { trader, piece },
                Act::Collect => VendorIntent::Collect,
                Act::Query => VendorIntent::EditQuery,
                Act::Region => VendorIntent::Region(dir),
                Act::Hit(i) => VendorIntent::Waypoint(i),
                Act::Clear => VendorIntent::ClearWaypoint,
                Act::None => VendorIntent::None,
            },
            Some(PageHit::Row(row)) if acts[row] == Act::Query => VendorIntent::EditQuery,
            _ => VendorIntent::None,
        }
    }

    pub fn key_down(&mut self, s: &dyn VendorState, code: &str) -> VendorIntent {
        if code == "Escape" {
            return VendorIntent::Close;
        }
        let (v, _) = self.view(s);
        self.kit.key(&v, code);
        VendorIntent::None
    }

    pub fn wheel(&mut self, s: &dyn VendorState, dir: i32) {
        let (v, _) = self.view(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn VendorState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s);
        self.kit.draw(out, &v, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::{CONTENT, ROW_H};

    struct Market;
    impl VendorState for Market {
        fn traders(&self) -> Result<Vec<Trader>, String> {
            let piece = VendorLine { name: "Dwarven Sword".into(), meta: "300 gold - 3d left".into() };
            Ok(vec![Trader { town: "Daggerfall".into(), pieces: vec![piece] }])
        }
        fn sold(&self) -> Vec<VendorLine> {
            vec![]
        }
        fn takings(&self) -> (String, bool) {
            ("Takings waiting: 40 gold".into(), true)
        }
        fn search(&self) -> (String, String, Vec<(VendorLine, bool)>) {
            ("Daggerfall".into(), String::new(), vec![(VendorLine::default(), true)])
        }
        fn waypoint(&self) -> Option<String> {
            Some("Dwarven Sword".into())
        }
    }

    #[test]
    fn rows_answer_their_acts() {
        let y = |r: usize| CONTENT[1] + r as f64 * ROW_H + 2.0;
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        let mut w = VendorWindow::default();
        // title, town, piece, its note, takings
        assert_eq!(w.click(&Market, right, y(2)), VendorIntent::TakeBack { trader: 0, piece: 0 });
        assert_eq!(w.click(&Market, right, y(4)), VendorIntent::Collect);
        w.tab = VendorTab::Find;
        assert_eq!(w.click(&Market, right - 40.0, y(1)), VendorIntent::Region(-1));
        assert_eq!(w.click(&Market, CONTENT[0] + 10.0, y(2)), VendorIntent::EditQuery);
        assert_eq!(w.click(&Market, right, y(3)), VendorIntent::ClearWaypoint);
        assert_eq!(w.click(&Market, right, y(4)), VendorIntent::Waypoint(0));
    }

    #[test]
    fn time_words() {
        assert_eq!(left_text(1000.0 + 2.5 * 86_400.0, 1000.0), "2d left");
        assert_eq!(left_text(1000.0 + 100.0, 1000.0), "1h left");
        assert_eq!(left_text(0.0, 1000.0), "1h left");
        assert_eq!(ago_text(1000.0, 1000.0 + 30.0), "1m ago");
        assert_eq!(ago_text(1000.0, 1000.0 + 5400.0), "2h ago");
        assert_eq!(ago_text(1000.0, 1000.0 + 3.0 * 86_400.0), "3d ago");
    }
}
