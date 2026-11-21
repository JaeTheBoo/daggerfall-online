//! The player guild's window (`src/ui/guild`: the Shop page, the Ranks page, the join requests and the logo card),
//! drawn with the classic [`page`](crate::page) kit in place of the social panel's DOM.
//!
//! The service holds every rule (prices, who may buy, the rank powers, the logo review): [`GuildState`] hands each
//! page's view as the guild book reads it, and a press answers a [`GuildIntent`] for the caller to send. The window
//! keeps its page, its scroll and the armed Buy (every silver spend asks a second press, as the JS's `arm`).
//! Departures: the wares' pictures (the guild's own heraldry art) and the logo's preview are not drawn; a rank's name
//! is edited in a box the caller opens.

use crate::page::{Cell, Page, PageHit, PageView, Row, Tone};
use crate::text::Font;
use crate::Quads;

/// One ware of the Shop.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ware {
    pub key: String,
    pub name: String,
    /// The guild's furniture (paid from the treasury) rather than the account's own.
    pub for_hall: bool,
    /// `guildWareState`: owned, or how many the hall owns.
    pub state: String,
    /// `marksText(price)`.
    pub price: String,
    /// The account already holds it.
    pub held: bool,
    /// `guildWareWhy`: why Buy is shut, none when it is open.
    pub why: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShopView {
    pub open: bool,
    pub marks: i64,
    pub guild_marks: i64,
    pub wares: Vec<Ware>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RanksView {
    pub names: Vec<String>,
    /// Members at each rank.
    pub counts: Vec<usize>,
    /// The guildmaster edits names and powers.
    pub master: bool,
    /// Each editable power: its key, its name (`guildPowerName`) and which ranks hold it (rank 0, the master,
    /// holds all and is not drawn).
    pub powers: Vec<(String, String, Vec<bool>)>,
    pub can_add: bool,
    pub can_remove: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LogoView {
    /// The approved logo's picture once read (guildLogoPage.js `pic(guildLogoSrc(v.logo))`).
    pub picture: Option<crate::hud::Art>,
    /// What stands: none, under review, approved, refused.
    pub state: String,
    pub can_send: bool,
    pub can_withdraw: bool,
    pub can_take_down: bool,
}

/// How many rows the logo's picture stands on.
pub const LOGO_ROWS: usize = 5;

/// The guild book's reads.
pub trait GuildState {
    fn guild_name(&self) -> String;
    /// The Shop, or the line to show while it is read or cannot be.
    fn shop(&self) -> Result<ShopView, String>;
    fn ranks(&self) -> RanksView;
    /// The characters asking to join, and whether the reader's rank may answer.
    fn requests(&self) -> (Vec<String>, bool);
    fn logo(&self) -> LogoView;
    /// The window's foot: the last refusal or confirmation the service answered.
    fn foot(&self) -> String {
        String::new()
    }
}

/// `guildPowerName`.
pub fn guild_power_name(p: &str) -> &str {
    match p {
        "invite" => "Invite and answer requests",
        "remove" => "Remove lower ranks",
        "promote" => "Promote and demote",
        "deposit" => "Put into the treasuries",
        "withdraw" => "Take from the treasuries",
        "vaultGrant" => "Set vault access",
        "shop" => "Buy hall furniture",
        "logo" => "Send a guild logo",
        "hallEntry" => "Choose who enters the hall",
        "decorate" => "Decorate the hall",
        "notes" => "Take down board notes",
        other => other,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GuildPage {
    #[default]
    Shop,
    Ranks,
    Requests,
    Logo,
}

pub const PAGES: [(GuildPage, &str); 4] = [
    (GuildPage::Shop, "Shop"),
    (GuildPage::Ranks, "Ranks"),
    (GuildPage::Requests, "Requests"),
    (GuildPage::Logo, "Logo"),
];

#[derive(Debug, Clone, PartialEq)]
pub enum GuildIntent {
    None,
    Close,
    Page(GuildPage),
    /// The second press on a ware's Buy.
    Buy(String),
    /// The shop could not be read: ask again.
    ReadShop,
    RenameRank(usize),
    AddRank,
    RemoveRank,
    /// Give or take `power` from rank `rank` (1-based past the master).
    TogglePower {
        power: String,
        rank: usize,
    },
    Answer {
        index: usize,
        accept: bool,
    },
    PickLogo,
    WithdrawLogo,
    TakeDownLogo,
}

/// What each drawn row stands for.
#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Ware(String),
    ReadShop,
    Rank(usize),
    AddRemove,
    Power(String, usize),
    Request(usize),
    Logo,
}

#[derive(Debug, Default)]
pub struct GuildWindow {
    pub page: GuildPage,
    armed: Option<String>,
    kit: Page,
}

impl GuildWindow {
    fn view(&self, s: &dyn GuildState) -> (PageView, Vec<Act>) {
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        match self.page {
            GuildPage::Shop => match s.shop() {
                Err(line) => {
                    push(Row::title("Guild Shop"), Act::None);
                    push(Row::plain(line, vec![Cell::Button { label: "Again".into(), enabled: true }]), Act::ReadShop);
                }
                Ok(shop) => {
                    push(Row::title("Guild Shop"), Act::None);
                    if shop.open {
                        push(Row::plain("Your silver", vec![Cell::Text(shop.marks.to_string())]), Act::None);
                        push(Row::plain("Silver treasury", vec![Cell::Text(shop.guild_marks.to_string())]), Act::None);
                    } else {
                        push(Row::note("Silver is closed."), Act::None);
                    }
                    for (hall, title) in [(false, "For you"), (true, "For the hall")] {
                        let wares: Vec<&Ware> = shop.wares.iter().filter(|w| w.for_hall == hall).collect();
                        if wares.is_empty() {
                            continue;
                        }
                        push(Row::title(title), Act::None);
                        for w in wares {
                            let cell = if w.held && !w.for_hall {
                                Cell::Text("Owned".into())
                            } else if self.armed.as_deref() == Some(w.key.as_str()) {
                                Cell::Button { label: format!("Sure? {}", w.price), enabled: w.why.is_none() }
                            } else {
                                Cell::Button { label: "Buy".into(), enabled: w.why.is_none() }
                            };
                            let label = format!("{} - {}", w.name, w.price);
                            push(Row::plain(label, vec![cell]), Act::Ware(w.key.clone()));
                            push(Row::note(w.state.clone()), Act::None);
                            // the JS gives the reason on the Buy button; here it is its own line, so it is not cut
                            if let Some(y) = &w.why {
                                push(Row::note(y.clone()), Act::None);
                            }
                        }
                    }
                }
            },
            GuildPage::Ranks => {
                let r = s.ranks();
                push(Row::title("Ranks"), Act::None);
                for (i, name) in r.names.iter().enumerate() {
                    let n = r.counts.get(i).copied().unwrap_or(0);
                    let label = format!("{}. {name} - {n} {}", i + 1, if n == 1 { "member" } else { "members" });
                    let cells =
                        if r.master { vec![Cell::Button { label: "Rename".into(), enabled: true }] } else { vec![] };
                    push(Row::plain(label, cells), Act::Rank(i));
                }
                if r.master {
                    let cells = vec![
                        Cell::Button { label: "Add".into(), enabled: r.can_add },
                        Cell::Button { label: "Take".into(), enabled: r.can_remove },
                    ];
                    push(Row::plain("", cells), Act::AddRemove);
                }
                push(Row::title("What each rank may do"), Act::None);
                // One block per rank keeps a single toggle a row, so eight ranks still fit the width.
                for (rank, name) in r.names.iter().enumerate().skip(1) {
                    push(Row::plain(name.clone(), vec![]), Act::None);
                    for (key, power, held) in &r.powers {
                        let on = held.get(rank - 1).copied().unwrap_or(false);
                        let row = Row {
                            label: format!("  {power}"),
                            tone: if r.master { Tone::Plain } else { Tone::Dim },
                            cells: vec![Cell::Toggle(on)],
                            selected: false,
                        };
                        push(row, Act::Power(key.clone(), rank));
                    }
                }
            }
            GuildPage::Requests => {
                let (asks, may) = s.requests();
                push(Row::title("Join requests"), Act::None);
                if asks.is_empty() {
                    push(Row::note("Nobody is asking to join."), Act::None);
                }
                for (i, who) in asks.into_iter().enumerate() {
                    let cells = vec![
                        Cell::Button { label: "Take in".into(), enabled: may },
                        Cell::Button { label: "Refuse".into(), enabled: may },
                    ];
                    push(Row::plain(who, cells), Act::Request(i));
                }
            }
            GuildPage::Logo => {
                let l = s.logo();
                push(Row::title("Guild logo"), Act::None);
                // guildLogoPage.js: the approved logo's picture over its words, LOGO_ROWS rows tall
                if l.picture.is_some() {
                    for _ in 0..LOGO_ROWS {
                        push(Row::plain("", Vec::new()), Act::None);
                    }
                }
                push(Row::note(l.state), Act::None);
                let cells = vec![
                    Cell::Button { label: "Send".into(), enabled: l.can_send },
                    Cell::Button { label: "Withdraw".into(), enabled: l.can_withdraw },
                    Cell::Button { label: "Take down".into(), enabled: l.can_take_down },
                ];
                push(Row::plain("", cells), Act::Logo);
            }
        }
        let view = PageView {
            title: s.guild_name(),
            tabs: PAGES.iter().map(|p| p.1.to_string()).collect(),
            tab: PAGES.iter().position(|p| p.0 == self.page).unwrap_or(0),
            rows,
            foot: s.foot(),
        };
        (view, acts)
    }

    pub fn click(&mut self, s: &dyn GuildState, vx: f64, vy: f64) -> GuildIntent {
        let (v, acts) = self.view(s);
        let hit = self.kit.hit(&v, vx, vy);
        let armed = self.armed.take();
        match hit {
            Some(PageHit::Close) => GuildIntent::Close,
            Some(PageHit::Tab(i)) => {
                (self.page, self.kit) = (PAGES[i].0, Page::default());
                GuildIntent::Page(self.page)
            }
            Some(PageHit::Cell { row, cell, .. }) => match &acts[row] {
                Act::Ware(key) if armed.as_ref() == Some(key) => GuildIntent::Buy(key.clone()),
                Act::Ware(key) => {
                    self.armed = Some(key.clone());
                    GuildIntent::None
                }
                Act::ReadShop => GuildIntent::ReadShop,
                Act::Rank(i) => GuildIntent::RenameRank(*i),
                Act::AddRemove if cell == 0 => GuildIntent::AddRank,
                Act::AddRemove => GuildIntent::RemoveRank,
                Act::Power(p, rank) if s.ranks().master => GuildIntent::TogglePower { power: p.clone(), rank: *rank },
                Act::Request(i) => GuildIntent::Answer { index: *i, accept: cell == 0 },
                Act::Logo => {
                    [GuildIntent::PickLogo, GuildIntent::WithdrawLogo, GuildIntent::TakeDownLogo][cell.min(2)].clone()
                }
                _ => GuildIntent::None,
            },
            _ => GuildIntent::None,
        }
    }

    pub fn key_down(&mut self, s: &dyn GuildState, code: &str) -> GuildIntent {
        if code == "Escape" {
            if self.armed.take().is_some() {
                return GuildIntent::None;
            }
            return GuildIntent::Close;
        }
        let (v, _) = self.view(s);
        self.kit.key(&v, code);
        GuildIntent::None
    }

    pub fn wheel(&mut self, s: &dyn GuildState, dir: i32) {
        let (v, _) = self.view(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn GuildState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s);
        let m = self.kit.draw(out, &v, width, height, font);
        // the logo's picture on its rows (the first after the page's title), square, while they are in view
        let pic = s.logo().picture.filter(|_| self.page == GuildPage::Logo);
        if let Some(art) = pic.filter(|_| self.kit.scroll <= 1) {
            let side = LOGO_ROWS as f64 * crate::page::ROW_H;
            let y = crate::page::CONTENT[1] + (1 - self.kit.scroll) as f64 * crate::page::ROW_H;
            let dst = [crate::page::CONTENT[0] + 4.0, y, side, side];
            crate::native::draw_img_crop(out, art, m, [0.0, 0.0, art.w, art.h], dst);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page::{CONTENT, ROW_H};

    struct Hall;
    impl GuildState for Hall {
        fn guild_name(&self) -> String {
            "The Red Hand".into()
        }
        fn shop(&self) -> Result<ShopView, String> {
            let ware = |key: &str, why: Option<&str>| Ware {
                key: key.into(),
                name: key.into(),
                price: "40 silver".into(),
                why: why.map(Into::into),
                ..Ware::default()
            };
            Ok(ShopView {
                open: true,
                marks: 50,
                guild_marks: 0,
                wares: vec![ware("crest", None), ware("sails", Some("short"))],
            })
        }
        fn ranks(&self) -> RanksView {
            RanksView {
                names: vec!["Master".into(), "Member".into(), "Novice".into()],
                counts: vec![1, 3, 0],
                master: true,
                powers: vec![("invite".into(), "Invite".into(), vec![true, false])],
                can_add: true,
                can_remove: false,
            }
        }
        fn requests(&self) -> (Vec<String>, bool) {
            (vec!["Hlaalu".into()], true)
        }
        fn logo(&self) -> LogoView {
            LogoView { can_send: true, ..LogoView::default() }
        }
    }

    fn row_y(r: usize) -> f64 {
        CONTENT[1] + r as f64 * ROW_H + 2.0
    }
    const RIGHT: f64 = CONTENT[0] + CONTENT[2] - 4.0;

    #[test]
    fn buy_asks_twice_and_a_shut_ware_answers_nothing() {
        let mut w = GuildWindow::default();
        // title, two purse rows, "For you", crest, its note, sails, its note
        assert_eq!(w.click(&Hall, RIGHT, row_y(4)), GuildIntent::None);
        assert_eq!(w.click(&Hall, RIGHT, row_y(4)), GuildIntent::Buy("crest".into()));
        assert_eq!(w.click(&Hall, RIGHT, row_y(6)), GuildIntent::None);
        assert_eq!(w.click(&Hall, RIGHT, row_y(4)), GuildIntent::None); // armed again, not bought
        assert_eq!(w.key_down(&Hall, "Escape"), GuildIntent::None); // Escape disarms first
        assert_eq!(w.key_down(&Hall, "Escape"), GuildIntent::Close);
    }

    #[test]
    fn ranks_and_requests_answer_their_cells() {
        let mut w = GuildWindow::default();
        assert_eq!(w.click(&Hall, 10.0, 15.0 + 11.0 + 2.0), GuildIntent::Page(GuildPage::Ranks));
        assert_eq!(w.click(&Hall, RIGHT, row_y(2)), GuildIntent::RenameRank(1));
        // title, three ranks, Add/Take, the powers' title, then "Member" and its power, "Novice" and its power
        assert_eq!(w.click(&Hall, RIGHT, row_y(7)), GuildIntent::TogglePower { power: "invite".into(), rank: 1 });
        assert_eq!(w.click(&Hall, RIGHT, row_y(9)), GuildIntent::TogglePower { power: "invite".into(), rank: 2 });
        w.page = GuildPage::Requests;
        assert_eq!(w.click(&Hall, RIGHT, row_y(1)), GuildIntent::Answer { index: 0, accept: false });
        assert_eq!(guild_power_name("vaultGrant"), "Set vault access");
    }

    #[test]
    fn the_logo_stands_over_its_words_and_buttons() {
        struct Pictured;
        impl GuildState for Pictured {
            fn guild_name(&self) -> String {
                Hall.guild_name()
            }
            fn shop(&self) -> Result<ShopView, String> {
                Hall.shop()
            }
            fn ranks(&self) -> RanksView {
                Hall.ranks()
            }
            fn requests(&self) -> (Vec<String>, bool) {
                Hall.requests()
            }
            fn logo(&self) -> LogoView {
                let picture = Some(crate::hud::Art { tex: crate::TexId(1), w: 128.0, h: 128.0 });
                LogoView { can_take_down: true, picture, ..LogoView::default() }
            }
            fn foot(&self) -> String {
                String::new()
            }
        }
        let mut w = GuildWindow { page: GuildPage::Logo, ..GuildWindow::default() };
        // title, the picture's rows, the words, then Send
        assert_eq!(w.click(&Pictured, RIGHT, row_y(1)), GuildIntent::None, "a press on the picture does nothing");
        assert_eq!(w.click(&Pictured, RIGHT - 1.0, row_y(1 + LOGO_ROWS + 1)), GuildIntent::TakeDownLogo);
        let (v, _) = w.view(&Pictured);
        assert_eq!(v.rows.len(), 1 + LOGO_ROWS + 2);
    }
}
