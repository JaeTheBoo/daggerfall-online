//! The Market tab of the Notice Board (`src/ui/marketTab.js`): the seven views under Buy and Sell (Materials, Crafted,
//! Auctions, Goods; Orders, My listings; History), their filters (search, family, tier, least quality, order, currency),
//! the rows under their column names, the pages, and the picked row's part-buy bar: the units to buy, the ask line,
//! Buy, Report and a moderator's Remove. Your silver and what is on the road stand at the top. Drawn with the classic
//! [`page`](dfo_ui::page) kit in place of the board's DOM pane.
//!
//! The market service's reads come through [`MarketState`]; every press answers a [`MarketIntent`]. The tab keeps only
//! its own choices (the view, the filters, the page, the picked row and its units). It never prices anything: each
//! row's price, courier and median, the ask line of a part-buy and whether Buy may be pressed are the state's words.
//! The Post form (`orderForm`) is drawn inline under Orders: the material, the units, the silver each, and Post.
//! The List form (`listForm`, [`crate::market_list`]) is drawn inline under My listings for a Stores material.
//! Departures: the pack picker and the piece's look are not drawn; the median's polyline is not drawn; the
//! suppliers' counters are one line that opens them ([`MarketIntent::OpenSuppliers`]).

use dfo_js::round as js_round;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

/// `MARKET_SHOWN`: the rows a page holds.
pub const MARKET_SHOWN: u64 = 100;
/// `MARKET_PAGES_MAX`.
pub const MARKET_PAGES_MAX: u64 = 500;
/// `PICK_UNITS`: the units a picked row offers first.
pub const PICK_UNITS: u32 = 20;

/// `MARKET_VIEWS`, in the row's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarketView {
    #[default]
    Materials,
    Crafted,
    Auctions,
    Goods,
    Mine,
    Orders,
    History,
}

impl MarketView {
    pub const ALL: [MarketView; 7] = [
        MarketView::Materials,
        MarketView::Crafted,
        MarketView::Auctions,
        MarketView::Goods,
        MarketView::Mine,
        MarketView::Orders,
        MarketView::History,
    ];

    /// The wire's id of the view.
    pub fn id(self) -> &'static str {
        ["materials", "crafted", "auctions", "goods", "mine", "orders", "history"][self as usize]
    }

    /// `MARKET_VIEWS`' label.
    pub fn label(self) -> &'static str {
        ["Materials", "Crafted", "Auctions", "Goods", "My listings", "Orders", "History"][self as usize]
    }

    /// `MARKET_SORTS`: the orders a view of pieces is read in, its own first.
    pub fn sorts(self) -> &'static [&'static str] {
        match self {
            MarketView::Crafted => &["cheap", "dear", "new", "quality"],
            MarketView::Goods => &["cheap", "dear", "new"],
            MarketView::Auctions => &["ending", "cheap", "dear", "new"],
            _ => &[],
        }
    }

    /// `MARKET_PAGED_VIEWS`.
    pub fn paged(self) -> bool {
        matches!(self, MarketView::Crafted | MarketView::Goods | MarketView::Auctions | MarketView::Orders)
    }

    /// `CURRENCY_VIEWS`: the views a realm character sees in Silver or in Gold.
    pub fn priced(self) -> bool {
        matches!(self, MarketView::Materials | MarketView::Crafted | MarketView::History)
    }

    /// `SEARCHED_VIEWS`: searched by the pieces' names.
    pub fn searched(self) -> bool {
        matches!(self, MarketView::Crafted | MarketView::Auctions)
    }

    /// The column names over the rows (`listHead`).
    pub fn head(self) -> &'static [&'static str] {
        match self {
            MarketView::Materials => &["Material", "Price", "From", "7-day median"],
            MarketView::Crafted => &["Piece", "Quality", "Price", "From"],
            MarketView::Goods => &["Piece", "Condition", "Price", "From"],
            MarketView::Auctions => &["Masterwork", "Quality", "Standing bid"],
            _ => &[],
        }
    }
}

/// `MARKET_VIEW_GROUPS`: the views in their parts.
pub const MARKET_VIEW_GROUPS: [(&str, &[MarketView]); 3] = [
    ("Buy", &[MarketView::Materials, MarketView::Crafted, MarketView::Auctions, MarketView::Goods]),
    ("Sell", &[MarketView::Orders, MarketView::Mine]),
    ("", &[MarketView::History]),
];

/// `MARKET_WORDS`.
pub mod words {
    pub const READING: &str = "Reading the market...";
    pub const SLOW: &str = "The market did not load.";
    pub const SETTLED: &str = "Your waiting trades are settled.";
    pub const SUPPLIERS: &str = "Suppliers: fixed prices, delivered straight into your Stores";
    pub const NO_MATERIALS: &str = "Nothing like that is for sale.";
    pub const NO_CRAFTED: &str = "No crafted pieces like that are for sale.";
    pub const NO_GOODS: &str = "Nobody is selling gear from their pack.";
    pub const NO_GOODS_KIND: &str = "Nothing like that is for sale.";
    pub const NO_ORDERS: &str = "No buy orders right now.";
    pub const NO_HISTORY: &str = "Nothing has sold this week.";
    pub const NO_LISTINGS: &str = "You have nothing on the market.";
    pub const YOUR_LISTINGS: &str = "Your listings";
    pub const NO_STORES: &str = "You have no materials to sell.";
    pub const NO_AUCTIONS: &str = "No Masterwork is up for auction.";
    pub const NO_AUCTIONS_KIND: &str = "No Masterwork of that kind is up for auction.";
    pub const SELL_PACK: &str = "Sell from your pack";
    pub const ON_THE_ROAD: &str = "On the road";
    pub const LIST_TITLE: &str = "List on the market";
    pub const POST_TITLE: &str = "Post a buy order";
    pub const REPORTED: &str = "Reported. A moderator will look at it.";
}

/// A whole number in en-US grouping: "1,234".
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `plural`: "1 minute", "1,200 hours".
pub fn plural(n: u64, one: &str) -> String {
    format!("{} {one}{}", grouped(n), if n == 1 { "" } else { "s" })
}

/// `arrivalText`: "32 minutes", "2 hours", "arrived" (unix seconds).
pub fn arrival_text(at_s: f64, now_s: f64) -> String {
    let s = at_s - now_s;
    if s <= 0.0 {
        return "arrived".into();
    }
    let m = (s / 60.0).ceil();
    if m < 90.0 {
        plural(m as u64, "minute")
    } else {
        plural(js_round(m / 60.0) as u64, "hour")
    }
}

/// The market's `agoText`: "2 days ago", "3 hours ago", "just now".
pub fn ago_text(at_s: f64, now_s: f64) -> String {
    let s = (now_s - at_s).max(0.0);
    if s >= 86_400.0 {
        format!("{} ago", plural((s / 86_400.0).floor() as u64, "day"))
    } else if s >= 3600.0 {
        format!("{} ago", plural((s / 3600.0).floor() as u64, "hour"))
    } else {
        "just now".into()
    }
}

/// `endsText`.
pub fn ends_text(ends_at: f64, now_s: f64) -> String {
    if ends_at - now_s <= 0.0 {
        "ended".into()
    } else {
        format!("ends in {}", arrival_text(ends_at, now_s))
    }
}

/// The sort's words in the Order list.
pub fn sort_word(sort: &str) -> &'static str {
    match sort {
        "dear" => "Dearest first",
        "new" => "Newest first",
        "quality" => "Best quality first",
        "ending" => "Ending soonest",
        _ => "Cheapest first",
    }
}

/// The pager's pages for `total` rows on page `page` (`pagerNode`): at least the page shown, at most the cap.
pub fn page_count(page: u64, total: u64) -> u64 {
    (page + 1).max(MARKET_PAGES_MAX.min(total.div_ceil(MARKET_SHOWN)))
}

/// `market.page.of`.
pub fn page_line(page: u64, pages: u64, total: u64) -> String {
    format!("Page {} of {} · {} in all", grouped(page + 1), grouped(pages), grouped(total))
}

/// A long line cut into lines of at most `chars` characters at the spaces, for the kit's one-line rows.
// shortcut: counts characters, not the font's pixels; a view built without a font cannot measure.
pub fn wrapped(text: &str, chars: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > chars {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// The characters a note row of the kit's content takes (240 virtual pixels in the small font).
pub const NOTE_CHARS: usize = 52;

/// One listing, auction, order or sale as the service words it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarketRow {
    pub name: String,
    /// The cells right of the name, in the view's column order after the first (the price "12 Drakes each", where it
    /// comes from with its courier, the median; the quality, the standing bid).
    pub cols: Vec<String>,
    /// The account's own row ("yours").
    pub mine: bool,
    /// An auction this account's bid leads.
    pub leading: bool,
    /// The reports a moderator sees on it; `None` for anyone else.
    pub reports: Option<u64>,
    /// `stolenLine`, where the piece is stolen.
    pub stolen: Option<String>,
    /// The most units a part-buy may take (1 for a piece, which is bought whole).
    pub units: u32,
}

/// A view's answer.
#[derive(Debug, Clone, PartialEq)]
pub enum MarketRead {
    /// Nothing read yet.
    Reading,
    /// The read failed: its words, and whether Try again is offered (a shut market offers none).
    Failed {
        text: String,
        retry: bool,
    },
    Rows(Vec<MarketRow>),
}

/// A part of My listings, Orders or History: a title, its lines, the words when it is empty.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarketSection {
    pub title: String,
    pub lines: Vec<MarketLine>,
    pub empty: String,
}

/// A line of a section: its name, the line under it, and its press (Cancel, Withdraw, Fill 20, Collect...).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarketLine {
    pub name: String,
    pub note: String,
    pub button: Option<(String, bool)>,
}

/// The tab's filters and page, as the read asks them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MarketQuery {
    pub view: MarketView,
    /// An index into [`MarketState::families`]; `None` is "All".
    pub family: Option<usize>,
    /// 0 is any grade.
    pub tier: u8,
    /// An index into [`MarketView::sorts`].
    pub sort: usize,
    /// The least quality, an index into [`MarketState::qualities`]; 0 is any.
    pub quality: usize,
    pub page: u64,
    pub gold: bool,
}

/// The market's reads for the tab.
pub trait MarketState {
    /// `walletNode`'s line: "Your silver: 120 Drakes (...)".
    fn wallet(&self) -> String;
    /// What travels: one line each ("3 Iron Ingots from Sentinel - 32 minutes").
    fn road(&self) -> Vec<String>;
    /// The current view's rows for the query.
    fn read(&self, q: &MarketQuery) -> MarketRead;
    /// A paged view's total rows, when the service said.
    fn total(&self) -> Option<u64>;
    /// The material or piece families the view's filter offers.
    fn families(&self, view: MarketView) -> Vec<String>;
    /// `QUALITY_NAMES` from the second on (the first is "Any quality").
    fn qualities(&self) -> Vec<String>;
    /// A realm character's: the views show Silver or Gold.
    fn gold_ok(&self) -> bool;
    /// The search words typed for the view (materials, or the pieces' names).
    fn query(&self, view: MarketView) -> String;
    /// The picked row's ask for `units`: "Buy 20 Iron Ingots for 240 Drakes + 12 courier?", and whether Buy may be
    /// pressed. For an auction, the bid's words and whether Bid may be pressed.
    fn ask(&self, row: usize, units: u32) -> (String, bool);
    /// My listings, Orders or History in their parts.
    fn sections(&self, view: MarketView) -> Vec<MarketSection>;
    /// `marketCatalogue()`: each material a buy order may name, its key and its words ("Iron Ingot (tier 2)").
    fn catalogue(&self) -> Vec<(String, String)> {
        Vec::new()
    }
    /// The Post form's hint and whether Post may be pressed, for `units` at `price` silver each (marketTab orderForm
    /// `refresh`: the orders' cap and the silver the order holds).
    fn post_hint(&self, units: u32, price: u32) -> (String, bool) {
        let _ = (units, price);
        (String::new(), true)
    }
    /// marketTab listForm `listable(key)`: each Stores material a silver listing may take, with its units.
    fn listable(&self) -> Vec<crate::market_list::Listable> {
        Vec::new()
    }
    /// The List form's hint and whether List may be pressed, for a listing worth `worth` silver (listForm `refresh`:
    /// the listings' cap, the worth's bound, the fee and what reaches the seller).
    fn list_hint(&self, worth: u64) -> (String, bool) {
        let _ = worth;
        (String::new(), true)
    }
    /// The List form's hint for a kind (listForm `refresh`): a piece's and an auction's words differ from a material's.
    fn list_hint_kind(&self, kind: crate::market_list::ListKind, worth: u64) -> (String, bool) {
        let _ = kind;
        self.list_hint(worth)
    }
    /// marketTab listForm: the pack's pieces the List form may name (`m.goods`, `m.pieces`).
    fn list_goods(&self) -> Vec<crate::market_list::ListGood> {
        Vec::new()
    }
    /// The pack picker's last pick (packPicker.js pick -> `st.list.good`), by its id.
    fn list_chosen(&self) -> Option<String> {
        None
    }
    /// The last act's word.
    fn word(&self) -> String {
        String::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarketIntent {
    None,
    Close,
    /// Read the view with these filters (a view, a filter, the currency or a page changed).
    Read(MarketQuery),
    Retry,
    /// Edit the search words of the view.
    EditQuery,
    /// Buy `units` of row `row`.
    Buy {
        row: usize,
        units: u32,
    },
    /// Bid on auction row `row` (the amount is the field the caller keeps).
    Bid(usize),
    /// Step the bid typed for row `row` by `dir`.
    BidStep {
        row: usize,
        dir: i32,
    },
    Report(usize),
    Remove(usize),
    /// A section line's press (Cancel, Withdraw, Fill, Collect).
    Line {
        section: usize,
        line: usize,
    },
    /// marketTab.js listForm's List: `units` of the Stores' `material` at `price` silver each.
    ListMaterial {
        material: String,
        units: u32,
        price: u32,
    },
    /// marketTab.js listForm: open the pack picker to choose the piece (packPicker.js packPickerNode).
    List,
    /// marketTab.js listForm's List (`item`): the pack's piece at `pick` for `price` gold (marketBook `postGood`).
    ListGood {
        pick: usize,
        price: u32,
        item: String,
    },
    /// marketTab.js listForm's List (`piece`) or the auction (`auction`): the crafted piece by its maker's record at
    /// `price` silver (an auction's opening bid) (marketBook `postPiece`).
    ListPiece {
        provenance: String,
        wear: u32,
        price: u32,
        auction: bool,
    },
    /// marketTab.js orderForm's Post: a buy order for `units` of `material` at `price` silver each.
    PostOrder {
        material: String,
        units: u32,
        price: u32,
    },
    OpenSuppliers,
    /// From the Goods to the List form opened on the pack.
    SellFromPack,
}

/// Rows and the act each answers, built together (the kit's rows carry no payload).
#[derive(Debug, Clone)]
pub struct Lines<A> {
    pub rows: Vec<Row>,
    pub acts: Vec<A>,
}

impl<A: Clone> Lines<A> {
    pub fn new() -> Self {
        Lines { rows: Vec::new(), acts: Vec::new() }
    }

    pub fn push(&mut self, mut r: Row, a: A) {
        r.label = crate::chat::plain(&r.label);
        for c in &mut r.cells {
            match c {
                Cell::Text(t) | Cell::Step(t) | Cell::Button { label: t, .. } => *t = crate::chat::plain(t),
                Cell::Toggle(_) => {}
            }
        }
        self.rows.push(r);
        self.acts.push(a);
    }

    /// A long note cut into the kit's one-line rows.
    pub fn note(&mut self, text: &str, none: A) {
        for l in wrapped(text, NOTE_CHARS) {
            self.push(Row::note(l), none.clone());
        }
    }

    pub fn title(&mut self, text: &str, none: A) {
        self.push(Row::title(text), none);
    }

    /// A row of one button.
    pub fn button(&mut self, label: &str, button: &str, enabled: bool, a: A) {
        self.push(Row::plain(label, vec![Cell::Button { label: button.into(), enabled }]), a);
    }
}

impl<A: Clone> Default for Lines<A> {
    fn default() -> Self {
        Self::new()
    }
}

/// The rail's views, in `MARKET_VIEW_GROUPS`' order (Buy, then Sell, then the record).
pub fn rail_views() -> Vec<MarketView> {
    MARKET_VIEW_GROUPS.iter().flat_map(|(_, v)| v.iter().copied()).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    None,
    Query,
    Family,
    Tier,
    Sort,
    Quality,
    Currency,
    Pick(usize),
    Units,
    Buy(usize),
    BidStep(usize),
    Report(usize),
    Remove(usize),
    Prev,
    Next,
    Retry,
    Line(usize, usize),
    List,
    Post,
    PostMaterial,
    PostUnits,
    PostPrice,
    PostSend,
    ListStep(crate::market_list::ListField),
    ListChoose,
    ListSend,
    Suppliers,
    SellPack,
}

#[derive(Debug, Default)]
pub struct MarketTab {
    pub q: MarketQuery,
    /// The picked row, and the units its part-buy asks.
    pub picked: Option<usize>,
    pub units: u32,
    /// The Post form, open: its material (an index of the catalogue), units and silver each.
    pub post: Option<PostDraft>,
    /// The List form, open.
    pub list: Option<crate::market_list::ListDraft>,
    kit: Page,
}

/// marketTab.js `st.post`: the Post form's choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostDraft {
    pub material: usize,
    pub units: u32,
    pub price: u32,
}

impl Default for PostDraft {
    fn default() -> Self {
        PostDraft { material: 0, units: 1, price: 1 }
    }
}

/// `MARKET_UNITS_MAX` (STORES_MAX) and `MARKET_PRICE_MAX` (src/net/marketLaw.js).
const POST_UNITS_MAX: u32 = 10_000;
const POST_PRICE_MAX: u32 = 1_000_000;

impl MarketTab {
    fn view(&self, s: &dyn MarketState) -> (PageView, Vec<Act>) {
        let mut l = Lines::new();
        let view = self.q.view;
        let read = s.read(&self.q);
        let shut = matches!(&read, MarketRead::Failed { retry: false, .. });
        if !shut {
            l.note(&s.wallet(), Act::None);
        }
        let road = s.road();
        if !road.is_empty() {
            l.title(words::ON_THE_ROAD, Act::None);
            for r in road {
                l.note(&r, Act::None);
            }
        }
        if let MarketRead::Failed { text, retry } = &read {
            l.note(text, Act::None);
            if !retry {
                return self.page(l, s);
            }
            l.button("", "Try again", true, Act::Retry);
        }
        self.filters(&mut l, s);
        match view {
            MarketView::Mine | MarketView::Orders | MarketView::History => {
                for (si, sec) in s.sections(view).into_iter().enumerate() {
                    if !sec.title.is_empty() {
                        l.title(&sec.title, Act::None);
                    }
                    if sec.lines.is_empty() && !sec.empty.is_empty() {
                        l.note(&sec.empty, Act::None);
                    }
                    for (li, line) in sec.lines.into_iter().enumerate() {
                        let cells = line
                            .button
                            .map(|(label, enabled)| vec![Cell::Button { label, enabled }])
                            .unwrap_or_default();
                        l.push(Row::plain(line.name, cells), Act::Line(si, li));
                        if !line.note.is_empty() {
                            l.push(Row::note(line.note), Act::None);
                        }
                    }
                }
                match view {
                    MarketView::Mine => {
                        l.button(words::LIST_TITLE, if self.list.is_some() { "Hide" } else { "List" }, true, Act::List);
                        self.list_form(&mut l, s);
                    }
                    MarketView::Orders => {
                        l.button(words::POST_TITLE, if self.post.is_some() { "Hide" } else { "Post" }, true, Act::Post);
                        self.post_form(&mut l, s);
                    }
                    _ => {}
                }
            }
            _ => self.listing(&mut l, s, read),
        }
        if view.paged() {
            if let Some(total) = s.total() {
                let pages = page_count(self.q.page, total);
                if pages > 1 {
                    l.push(Row::note(page_line(self.q.page, pages, total)), Act::None);
                    l.button("", "Previous", self.q.page > 0, Act::Prev);
                    l.button("", "Next", self.q.page + 1 < pages, Act::Next);
                }
            }
        }
        self.page(l, s)
    }

    /// The filters over a view's rows (`filtersNode`, the currency switch, the Goods' way to sell).
    fn filters(&self, l: &mut Lines<Act>, s: &dyn MarketState) {
        let view = self.q.view;
        if view == MarketView::Materials || view.searched() {
            let q = s.query(view);
            let shown = match (q.is_empty(), view) {
                (false, _) => q,
                (true, MarketView::Materials) => "Search".into(),
                (true, _) => "Search by name".into(),
            };
            l.button(&shown, "Search", true, Act::Query);
        }
        if !matches!(view, MarketView::Mine | MarketView::History) {
            let fams = s.families(view);
            let fam = self.q.family.and_then(|f| fams.get(f).cloned()).unwrap_or_else(|| "All".into());
            l.push(Row::plain("Family", vec![Cell::Step(fam)]), Act::Family);
        }
        if view == MarketView::Materials {
            let tier = if self.q.tier == 0 { "Any grade".to_string() } else { format!("Tier {}", self.q.tier) };
            l.push(Row::plain("Tier", vec![Cell::Step(tier)]), Act::Tier);
        }
        if view == MarketView::Crafted {
            let ql = match self.q.quality {
                0 => "Any quality".to_string(),
                n => s.qualities().get(n - 1).cloned().unwrap_or_default(),
            };
            l.push(Row::plain("Least quality", vec![Cell::Step(ql)]), Act::Quality);
        }
        if let Some(sort) = view.sorts().get(self.q.sort) {
            l.push(Row::plain("Order", vec![Cell::Step(sort_word(sort).into())]), Act::Sort);
        }
        if view.priced() && s.gold_ok() {
            let c = if self.q.gold { "Gold" } else { "Silver" };
            l.push(Row::plain("Currency", vec![Cell::Step(c.into())]), Act::Currency);
        }
        if view == MarketView::Goods && s.gold_ok() {
            l.button(words::SELL_PACK, "Sell", true, Act::SellPack);
        }
    }

    /// The rows of Materials, Crafted, Auctions or Goods, the picked one's bar under it.
    fn listing(&self, l: &mut Lines<Act>, s: &dyn MarketState, read: MarketRead) {
        let view = self.q.view;
        let list = match read {
            MarketRead::Rows(r) => r,
            MarketRead::Reading => {
                l.note(words::READING, Act::None);
                return;
            }
            MarketRead::Failed { .. } => vec![],
        };
        let head = view.head();
        if !list.is_empty() {
            let cells = head[1..].iter().map(|h| Cell::Text((*h).into())).collect();
            l.push(Row { label: head[0].into(), tone: Tone::Dim, cells, selected: false }, Act::None);
        }
        for (i, r) in list.iter().enumerate() {
            let tag = match (r.mine, r.leading) {
                (true, _) => " (yours)",
                (false, true) => " (your bid leads)",
                _ => "",
            };
            let mut row = Row::plain(format!("{}{tag}", r.name), r.cols.iter().cloned().map(Cell::Text).collect());
            row.selected = self.picked == Some(i);
            l.push(row, Act::Pick(i));
            if self.picked == Some(i) {
                self.bar(l, s, i, r);
            }
        }
        if list.is_empty() {
            let filtered = self.q.family.is_some() || !s.query(view).is_empty();
            let empty = match (view, filtered) {
                (MarketView::Materials, _) => words::NO_MATERIALS,
                (MarketView::Crafted, _) => words::NO_CRAFTED,
                (MarketView::Goods, true) => words::NO_GOODS_KIND,
                (MarketView::Goods, false) => words::NO_GOODS,
                (_, true) => words::NO_AUCTIONS_KIND,
                (_, false) => words::NO_AUCTIONS,
            };
            l.note(empty, Act::None);
        }
        if view == MarketView::Materials {
            l.button(words::SUPPLIERS, "Open", true, Act::Suppliers);
        }
    }

    /// `pickedBar` / `auctionBar`: the row's whole words, the units of a part-buy, the ask, and the presses.
    fn bar(&self, l: &mut Lines<Act>, s: &dyn MarketState, i: usize, r: &MarketRow) {
        let auction = self.q.view == MarketView::Auctions;
        if !r.cols.is_empty() {
            l.note(&r.cols.join(" · "), Act::None);
        }
        if let Some(why) = &r.stolen {
            l.note(why, Act::None);
        }
        let units = self.units.clamp(1, r.units.max(1));
        if auction && !r.mine {
            l.push(Row::plain("Your bid in silver", vec![Cell::Step("Bid".into())]), Act::BidStep(i));
        } else if !auction && r.units > 1 {
            l.push(Row::plain("Units to buy", vec![Cell::Step(units.to_string())]), Act::Units);
        }
        let (ask, ok) = s.ask(i, units);
        l.note(&ask, Act::None);
        if !r.mine {
            l.button("", if auction { "Bid" } else { "Buy" }, ok, Act::Buy(i));
            l.button("", "Report", true, Act::Report(i));
        }
        if let Some(n) = r.reports {
            l.button(&plural(n, "report"), "Remove", true, Act::Remove(i));
        }
    }

    /// marketTab.js `orderForm`: the material, the units, the silver each, the hint, and Post the order.
    fn post_form(&self, l: &mut Lines<Act>, s: &dyn MarketState) {
        let Some(d) = self.post else { return };
        let cat = s.catalogue();
        let Some((_, name)) = cat.get(d.material.min(cat.len().saturating_sub(1))) else {
            return l.note("The market names no material to order.", Act::None);
        };
        l.push(Row::plain("Material", vec![Cell::Step(name.clone())]), Act::PostMaterial);
        l.push(Row::plain("Units", vec![Cell::Step(d.units.to_string())]), Act::PostUnits);
        l.push(Row::plain("Silver each", vec![Cell::Step(d.price.to_string())]), Act::PostPrice);
        let (hint, ok) = s.post_hint(d.units, d.price);
        l.note(&hint, Act::None);
        l.button("", "Post the order", ok, Act::PostSend);
    }

    /// marketTab.js `listForm`: the kind, then a material's units and silver each, or the piece chosen in the pack
    /// picker and its price; the hint, and List.
    fn list_form(&self, l: &mut Lines<Act>, s: &dyn MarketState) {
        use crate::market_list::ListField as F;
        let Some(mut d) = self.list else { return };
        l.push(Row::plain("Kind", vec![Cell::Step(d.kind.label().into())]), Act::ListStep(F::Kind));
        if d.kind.picks() {
            let chosen = chosen_good(s, d.kind);
            let what = chosen.as_ref().map_or_else(|| "Choose from your pack".to_string(), |g| g.name.clone());
            l.push(Row::plain("Piece", vec![Cell::Text(what)]), Act::ListChoose);
            let word = match d.kind {
                crate::market_list::ListKind::Item => "Price in gold",
                crate::market_list::ListKind::Auction => "Opening bid (silver)",
                _ => "Silver",
            };
            d.price = d.price.clamp(1, crate::market_list::PRICE_MAX);
            l.push(Row::plain(word, vec![Cell::Step(d.price.to_string())]), Act::ListStep(F::Price));
            let (hint, ok) = s.list_hint_kind(d.kind, d.worth());
            l.note(&hint, Act::None);
            return l.button("", "List it", ok && chosen.is_some(), Act::ListSend);
        }
        let all = s.listable();
        d.settle(&all);
        let Some(m) = all.get(d.material) else {
            return l.note("Your Stores hold nothing to list.", Act::None);
        };
        l.push(Row::plain("Material", vec![Cell::Step(m.name.clone())]), Act::ListStep(F::Material));
        l.push(Row::plain("Units", vec![Cell::Step(d.units.to_string())]), Act::ListStep(F::Units));
        l.push(Row::plain("Silver each", vec![Cell::Step(d.price.to_string())]), Act::ListStep(F::Price));
        let (hint, ok) = s.list_hint_kind(d.kind, d.worth());
        l.note(&hint, Act::None);
        l.button("", "List it", ok && d.can(&all), Act::ListSend);
    }

    fn page(&self, l: Lines<Act>, s: &dyn MarketState) -> (PageView, Vec<Act>) {
        let views = rail_views();
        let tabs = views.iter().map(|v| v.label().to_string()).collect();
        let tab = views.iter().position(|v| *v == self.q.view).unwrap_or(0);
        (PageView { title: "Market".into(), tabs, tab, rows: l.rows, foot: s.word() }, l.acts)
    }

    /// A filter or a page changed: the picked row let go, and the read asked.
    fn reread(&mut self) -> MarketIntent {
        self.picked = None;
        MarketIntent::Read(self.q.clone())
    }

    fn go(&mut self, view: MarketView) -> MarketIntent {
        let gold = self.q.gold;
        (self.q, self.kit) = (MarketQuery { view, gold, ..MarketQuery::default() }, Page::default());
        self.reread()
    }

    fn step(&mut self, s: &dyn MarketState, act: Act, dir: i32) -> MarketIntent {
        let wrap = |v: usize, n: usize| ((v as i64 + dir as i64).rem_euclid(n.max(1) as i64)) as usize;
        let view = self.q.view;
        match act {
            Act::Family => {
                // index 0 of the list is "All"
                let n = s.families(view).len() + 1;
                let at = wrap(self.q.family.map_or(0, |f| f + 1), n);
                self.q.family = at.checked_sub(1);
            }
            Act::Tier => self.q.tier = wrap(self.q.tier as usize, 8) as u8,
            Act::Quality => self.q.quality = wrap(self.q.quality, s.qualities().len() + 1),
            Act::Sort => self.q.sort = wrap(self.q.sort, view.sorts().len()),
            Act::Currency => self.q.gold = !self.q.gold,
            Act::Units => {
                let most = self.picked.and_then(|i| row_units(s, &self.q, i)).unwrap_or(1);
                self.units = (self.units as i64 + dir as i64).clamp(1, most as i64) as u32;
                return MarketIntent::None;
            }
            Act::BidStep(row) => return MarketIntent::BidStep { row, dir },
            Act::ListStep(f) => {
                let all = s.listable();
                if let Some(d) = self.list.as_mut() {
                    d.step(&all, f, dir);
                }
                return MarketIntent::None;
            }
            Act::PostMaterial | Act::PostUnits | Act::PostPrice => {
                // shortcut: steps of 1 (10 past 100) in place of typed fields; upgrade with the kit's number field
                let n = s.catalogue().len();
                if let Some(d) = self.post.as_mut() {
                    let by = |v: u32| if v >= 100 { 10 } else { 1 };
                    let to =
                        |v: u32, most: u32| (i64::from(v) + i64::from(dir) * by(v)).clamp(1, i64::from(most)) as u32;
                    match act {
                        Act::PostMaterial => {
                            d.material = (d.material as i64 + dir as i64).rem_euclid(n.max(1) as i64) as usize
                        }
                        Act::PostUnits => d.units = to(d.units, POST_UNITS_MAX),
                        _ => d.price = to(d.price, POST_PRICE_MAX),
                    }
                }
                return MarketIntent::None;
            }
            _ => return MarketIntent::None,
        }
        self.q.page = 0;
        self.reread()
    }

    pub fn click(&mut self, s: &dyn MarketState, vx: f64, vy: f64) -> MarketIntent {
        let (v, acts) = self.view(s);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => MarketIntent::Close,
            Some(PageHit::Tab(i)) => match rail_views().get(i) {
                Some(view) if *view != self.q.view => self.go(*view),
                _ => MarketIntent::None,
            },
            Some(PageHit::Cell { row, dir, .. }) if dir != 0 => self.step(s, acts[row], dir),
            Some(PageHit::Cell { row, .. }) => self.press(s, acts[row]),
            Some(PageHit::Row(row)) => match acts[row] {
                Act::Pick(_) | Act::Query => self.press(s, acts[row]),
                _ => MarketIntent::None,
            },
            _ => MarketIntent::None,
        }
    }

    fn press(&mut self, s: &dyn MarketState, act: Act) -> MarketIntent {
        match act {
            Act::Pick(i) => {
                if self.picked == Some(i) {
                    self.picked = None;
                } else {
                    // `pickOf`: a piece is bought whole, a material starts at twenty or what is listed
                    self.picked = Some(i);
                    self.units = row_units(s, &self.q, i).unwrap_or(1).min(PICK_UNITS);
                }
                MarketIntent::None
            }
            Act::Query => MarketIntent::EditQuery,
            Act::Buy(row) if self.q.view == MarketView::Auctions => MarketIntent::Bid(row),
            Act::Buy(row) => {
                // the units the bar showed, so the ask read and the buy sent agree
                let most = row_units(s, &self.q, row).unwrap_or(1).max(1);
                MarketIntent::Buy { row, units: self.units.clamp(1, most) }
            }
            Act::Report(i) => MarketIntent::Report(i),
            Act::Remove(i) => MarketIntent::Remove(i),
            Act::Prev | Act::Next => {
                self.q.page = if act == Act::Prev { self.q.page.saturating_sub(1) } else { self.q.page + 1 };
                self.kit = Page::default();
                self.reread()
            }
            Act::Retry => {
                self.picked = None;
                MarketIntent::Retry
            }
            Act::Line(section, line) => MarketIntent::Line { section, line },
            Act::List => {
                self.list = if self.list.is_some() { None } else { Some(Default::default()) };
                MarketIntent::None
            }
            Act::ListChoose => MarketIntent::List,
            Act::ListSend if self.list.is_some_and(|d| d.kind.picks()) => {
                let Some(d) = self.list else { return MarketIntent::None };
                let Some(g) = chosen_good(s, d.kind) else { return MarketIntent::List };
                if !s.list_hint_kind(d.kind, d.worth()).1 {
                    return MarketIntent::None;
                }
                match (d.kind, g.provenance) {
                    (crate::market_list::ListKind::Item, _) => {
                        MarketIntent::ListGood { pick: g.pick, price: d.price, item: g.item }
                    }
                    (k, Some(provenance)) => MarketIntent::ListPiece {
                        provenance,
                        wear: g.wear,
                        price: d.price,
                        auction: k == crate::market_list::ListKind::Auction,
                    },
                    _ => MarketIntent::None,
                }
            }
            Act::ListSend => {
                let Some(mut d) = self.list else { return MarketIntent::None };
                let all = s.listable();
                d.settle(&all);
                match all.get(d.material) {
                    Some(m) if d.can(&all) && s.list_hint(d.worth()).1 => {
                        MarketIntent::ListMaterial { material: m.key.clone(), units: d.units, price: d.price }
                    }
                    _ => MarketIntent::None,
                }
            }
            Act::Post => {
                self.post = if self.post.is_some() { None } else { Some(PostDraft::default()) };
                MarketIntent::None
            }
            Act::PostSend => {
                let Some(d) = self.post else { return MarketIntent::None };
                match s.catalogue().get(d.material) {
                    Some((key, _)) if s.post_hint(d.units, d.price).1 => {
                        MarketIntent::PostOrder { material: key.clone(), units: d.units, price: d.price }
                    }
                    _ => MarketIntent::None,
                }
            }
            Act::Suppliers => MarketIntent::OpenSuppliers,
            Act::SellPack => {
                self.go(MarketView::Mine);
                self.list.get_or_insert_with(Default::default);
                MarketIntent::SellFromPack
            }
            _ => MarketIntent::None,
        }
    }

    pub fn key_down(&mut self, s: &dyn MarketState, code: &str) -> MarketIntent {
        if code == "Escape" {
            return MarketIntent::Close;
        }
        let (v, _) = self.view(s);
        self.kit.key(&v, code);
        MarketIntent::None
    }

    pub fn wheel(&mut self, s: &dyn MarketState, dir: i32) {
        let (v, _) = self.view(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn MarketState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s);
        self.kit.draw(out, &v, width, height, font);
    }
}

fn row_units(s: &dyn MarketState, q: &MarketQuery, i: usize) -> Option<u32> {
    match s.read(q) {
        MarketRead::Rows(r) => r.get(i).map(|r| r.units.max(1)),
        _ => None,
    }
}

/// The pack picker's pick, while it fits the kind (marketTab listForm: `st.list.good`, else none chosen).
fn chosen_good(s: &dyn MarketState, kind: crate::market_list::ListKind) -> Option<crate::market_list::ListGood> {
    let id = s.list_chosen()?;
    s.list_goods().into_iter().find(|g| g.id == id && g.fits(kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct Board;
    impl MarketState for Board {
        fn wallet(&self) -> String {
            "Your silver: 120 Drakes".into()
        }
        fn road(&self) -> Vec<String> {
            vec![]
        }
        fn read(&self, q: &MarketQuery) -> MarketRead {
            let row = MarketRow {
                name: "Iron Ingot".into(),
                units: 40,
                cols: vec!["3 Drakes each".into()],
                ..MarketRow::default()
            };
            match q.view {
                MarketView::Goods => MarketRead::Rows(vec![]),
                _ => MarketRead::Rows(vec![row]),
            }
        }
        fn total(&self) -> Option<u64> {
            Some(643)
        }
        fn families(&self, _view: MarketView) -> Vec<String> {
            vec!["Metals".into(), "Cloth".into()]
        }
        fn qualities(&self) -> Vec<String> {
            vec!["Fine".into()]
        }
        fn gold_ok(&self) -> bool {
            false
        }
        fn query(&self, _view: MarketView) -> String {
            String::new()
        }
        fn ask(&self, _row: usize, units: u32) -> (String, bool) {
            (format!("Buy {units}?"), true)
        }
        fn sections(&self, _view: MarketView) -> Vec<MarketSection> {
            vec![]
        }
        fn catalogue(&self) -> Vec<(String, String)> {
            vec![("ore:iron".into(), "Iron Ore (tier 1)".into()), ("ore:silver".into(), "Silver Ore (tier 2)".into())]
        }
    }

    #[test]
    fn post_form_steps_and_posts() {
        let mut t =
            MarketTab { q: MarketQuery { view: MarketView::Orders, ..MarketQuery::default() }, ..Default::default() };
        assert_eq!(t.press(&Board, Act::Post), MarketIntent::None);
        assert_eq!(t.post, Some(PostDraft::default()));
        t.step(&Board, Act::PostMaterial, 1);
        t.step(&Board, Act::PostUnits, 1);
        t.step(&Board, Act::PostPrice, 1);
        t.step(&Board, Act::PostPrice, 1);
        assert_eq!(
            t.press(&Board, Act::PostSend),
            MarketIntent::PostOrder { material: "ore:silver".into(), units: 2, price: 3 }
        );
        let (v, acts) = t.view(&Board);
        assert!(acts.contains(&Act::PostSend) && v.rows.iter().any(|r| r.label == "Silver each"));
        t.press(&Board, Act::Post);
        assert_eq!(t.post, None);
    }

    const Y: fn(usize) -> f64 = |r| CONTENT[1] + r as f64 * ROW_H + 2.0;
    const RIGHT: f64 = CONTENT[0] + CONTENT[2] - 4.0;

    #[test]
    fn part_buy_picks_steps_and_buys() {
        let mut t = MarketTab::default();
        // wallet, Search, Family, Tier, head, the row
        assert_eq!(t.click(&Board, CONTENT[0] + 10.0, Y(1)), MarketIntent::EditQuery);
        assert_eq!(t.click(&Board, CONTENT[0] + 10.0, Y(5)), MarketIntent::None);
        assert_eq!((t.picked, t.units), (Some(0), PICK_UNITS));
        // the row, its words, Units, the ask, Buy, Report
        t.click(&Board, RIGHT, Y(7));
        assert_eq!(t.units, 21);
        t.click(&Board, CONTENT[0] + CONTENT[2] - 50.0, Y(7));
        t.click(&Board, CONTENT[0] + CONTENT[2] - 50.0, Y(7));
        assert_eq!(t.units, 19);
        assert_eq!(t.click(&Board, RIGHT, Y(9)), MarketIntent::Buy { row: 0, units: 19 });
        assert_eq!(t.click(&Board, RIGHT, Y(10)), MarketIntent::Report(0));
        // the row's stock fell under the units picked: Buy sends what the bar showed
        t.units = 500;
        assert_eq!(t.click(&Board, RIGHT, Y(9)), MarketIntent::Buy { row: 0, units: 40 });
    }

    #[test]
    fn filters_and_views_ask_a_read() {
        let mut t = MarketTab::default();
        let MarketIntent::Read(q) = t.click(&Board, RIGHT, Y(2)) else { panic!() };
        assert_eq!(q.family, Some(0));
        let MarketIntent::Read(q) = t.click(&Board, RIGHT - 50.0, Y(2)) else { panic!() };
        assert_eq!(q.family, None);
        let MarketIntent::Read(q) = t.click(&Board, RIGHT - 50.0, Y(3)) else { panic!() };
        assert_eq!(q.tier, 7);
        // the rail: Materials, Crafted, Auctions, Goods, Orders, My listings, History
        let MarketIntent::Read(q) = t.click(&Board, 10.0, 15.0 + 3.0 * 11.0 + 2.0) else { panic!() };
        assert_eq!((q.view, q.tier), (MarketView::Goods, 0));
        // Goods: wallet, Family, Order, the empty words, the page line, Previous, Next
        assert_eq!(t.click(&Board, RIGHT, Y(5)), MarketIntent::None);
        let MarketIntent::Read(q) = t.click(&Board, RIGHT, Y(6)) else { panic!() };
        assert_eq!(q.page, 1);
    }

    #[test]
    fn words() {
        assert_eq!(arrival_text(0.0, 10.0), "arrived");
        assert_eq!(arrival_text(100.0 + 61.0, 100.0), "2 minutes");
        assert_eq!(arrival_text(5400.0, 0.0), "2 hours");
        assert_eq!(ago_text(0.0, 30.0), "just now");
        assert_eq!(ago_text(0.0, 2.0 * 86_400.0 + 5.0), "2 days ago");
        assert_eq!(plural(1200, "hour"), "1,200 hours");
        assert_eq!(page_count(0, 643), 7);
        assert_eq!(page_line(1, 7, 643), "Page 2 of 7 · 643 in all");
        assert_eq!(page_line(0, 2, 1234), "Page 1 of 2 · 1,234 in all");
        assert_eq!(wrapped("aa bb cc", 5), vec!["aa bb", "cc"]);
    }
}
