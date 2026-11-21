//! The port's window at the helm, ported from `src/ui/naval/navalYardWindow.js` onto the page kit: the shipwright's
//! tab (her hull, canvas, hands and fire barrels, Repair all, the provisions), the harbourmaster's tab (the board,
//! the contracts held, the letters; past the Veil the quay's talk, the charts, Wanted and the season's captains) and
//! the exchange's tab (each good's prices and the hold's share).
//!
//! Every price, count and refusal comes in on the state, as the host's offer reckons it; the window words and lays
//! them out. Departure: "Repair what you can afford" takes the purse's share (`paid`) from the offer instead of
//! reckoning it from the row prices.

use dfo_ui::page::Page;
use dfo_ui::text::Font;

use super::{gold, thousands, ActPage, RAILED_LABEL_W};
use crate::kit::{Cell, PageHit, Row, Tone};

struct Words {
    label: &'static str,
    verb: &'static str,
    done: &'static str,
    unit: (&'static str, &'static str),
}

fn words(id: &str) -> Option<Words> {
    let w = |label, verb, done, unit| Some(Words { label, verb, done, unit });
    match id {
        "hull" => w("Hull", "Mend", "Hull repaired", ("point", "points")),
        "sail" => w("Canvas", "Mend", "Sails repaired", ("yard", "yards")),
        "crew" => w("Hands", "Hire", "Hands hired", ("man", "men")),
        "barrels" => w("Fire barrels", "Buy", "Fire barrels stowed", ("barrel", "barrels")),
        "stores" => w("Carpenter's stores", "Buy", "Stores loaded into the hold", ("store", "stores")),
        "grog" => w("Grog", "Stand a round", "A round for the crew", ("", "")),
        _ => None,
    }
}

/// SHIP-CREW's spirits in a word.
pub fn spirits_word(m: f64) -> &'static str {
    if m >= 85.0 {
        "roaring"
    } else if m >= 65.0 {
        "high"
    } else if m >= 45.0 {
        "steady"
    } else if m >= 25.0 {
        "low"
    } else {
        "grim"
    }
}

/// Her state at the quay.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShipNow {
    pub hull: f64,
    pub max_hull: f64,
    pub sail: f64,
    pub max_sail: f64,
    pub crew: i64,
    pub max_crew: i64,
    pub barrels: i64,
    pub wrecked: bool,
}

/// One row of the yard's offer (src/systems/naval/navalYard.js yardOffer): what is wanting, a piece's price, how many the purse pays
/// for and what they cost, and what making the row whole costs. Provisions add `have` and `drunk`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OfferRow {
    pub id: String,
    pub missing: i64,
    pub price: f64,
    pub afford: i64,
    pub cost: f64,
    pub whole: f64,
    pub have: f64,
    pub drunk: bool,
}

/// The yard's offer: the purse, the rows, and what the purse pays of the whole bill.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct YardOffer {
    pub gold: f64,
    pub rows: Vec<OfferRow>,
    pub paid: f64,
}

/// A contract on the harbourmaster's board.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Contract {
    pub id: String,
    pub title: String,
    pub words: String,
    pub pay: String,
    pub term: String,
    pub standing: String,
    pub can: bool,
    pub why: String,
}

/// A contract held.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Held {
    pub id: String,
    pub title: String,
    pub progress: String,
    pub left: String,
    pub pay: String,
}

/// A letter a rank buys: held (by the crown named), or for sale.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Letter {
    pub held_by: Option<String>,
    pub can: bool,
    pub days: String,
    pub why: String,
    pub price: String,
    /// The Admiralty's: it sells at this port.
    pub open: bool,
}

/// The Bay's harbourmaster (src/scenes/harbourOffice.js model).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BayOffice {
    pub port: String,
    pub crown: String,
    pub hunted: bool,
    pub rank: String,
    pub standing: String,
    pub board: Vec<Contract>,
    pub held: Vec<Held>,
    pub marque: Option<Letter>,
    pub admiralty: Option<Letter>,
}

/// A chart of these waters for sale past the Veil.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartSale {
    pub fresh: i64,
    pub can: bool,
    pub why: String,
    pub price: f64,
}

/// A wanted captain.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WantedRow {
    pub id: String,
    pub name: String,
    pub kills: i64,
    pub bounty: f64,
}

/// SEA-BOUNTY's model (src/scenes/seaBountyHost.js office).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wanted {
    pub asking: bool,
    pub busy: bool,
    pub purse: Option<f64>,
    pub rows: Vec<WantedRow>,
    pub posts: Vec<f64>,
    pub owed: f64,
    pub refund: f64,
    pub mine: f64,
    pub prizes: i64,
    pub back: i64,
    pub line: Option<(String, bool)>,
}

/// SEA-SEASON's model (src/scenes/seaSeasonHost.js office): each list `(name, figure)`; `mine_*` `(rank, figure)`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Season {
    pub asking: bool,
    pub season: i64,
    pub days_left: i64,
    pub deep: Vec<(String, f64)>,
    pub legends: Vec<(String, f64)>,
    pub mine_deep: Option<(i64, f64)>,
    pub mine_legends: Option<(i64, f64)>,
    pub last_deep: Option<(String, f64)>,
    pub last_legends: Option<(String, f64)>,
    pub line: Option<(String, bool)>,
}

/// An Eltheric freeport's harbourmaster (src/scenes/etherHost.js office).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EtherOffice {
    pub port: String,
    pub waters: String,
    pub charted: i64,
    pub rumours: Vec<String>,
    pub chart: Option<ChartSale>,
    pub wanted: Option<Wanted>,
    pub season: Option<Season>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Office {
    Bay(BayOffice),
    Ether(EtherOffice),
}

/// One good at the exchange; crew's row (`id == "crew"`) reads `whole`, `room`, `spare` and `why` too.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Good {
    pub id: String,
    pub name: String,
    /// `makes`, `wants` or `neither`.
    pub stand: String,
    pub sells: i64,
    pub sell: f64,
    pub buys: i64,
    pub buy: f64,
    pub unit: String,
    pub units: String,
    pub have: i64,
    pub exotic: bool,
    pub whole: i64,
    pub room: i64,
    pub spare: i64,
    pub why: String,
}

/// The exchange (src/scenes/harbourOffice.js exchange).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Exchange {
    pub port: String,
    pub weight: Option<f64>,
    pub room: Option<f64>,
    pub gold: f64,
    /// The port town's economy band in words (townBandWord), online.
    pub band: Option<String>,
    pub rows: Vec<Good>,
}

/// The host's yard model (src/scenes/naval/navalHost.js yardModel).
pub trait YardState {
    fn name(&self) -> String;
    fn ship(&self) -> ShipNow;
    fn offer(&self) -> YardOffer;
    /// Her provisions' rows (stores, grog), apart from her needs.
    fn provisions(&self) -> Vec<OfferRow>;
    /// A ship with a stern that rolls fire barrels.
    fn has_barrels(&self) -> bool;
    fn office(&self) -> Option<Office>;
    fn exchange(&self) -> Option<Exchange>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum YardTab {
    #[default]
    Yard,
    Office,
    Trade,
}

/// What the window asks of the app.
#[derive(Debug, Clone, PartialEq)]
pub enum YardRequest {
    Buy(String),
    BuyAll,
    BuyProvision(String),
    /// A tab shown; the harbourmaster's means the quay's talk is heard.
    Tab(YardTab),
    TakeContract(String),
    GiveUp(String),
    BuyMarque,
    BuyChart,
    BuyCarrack,
    Collect,
    CollectPrizes,
    Reclaim,
    Post {
        id: String,
        name: String,
        gold: f64,
    },
    /// Buy `n` of a good at the exchange.
    ExBuy(String, i64),
    /// Sell `n` of a good; `None` sells all.
    ExSell(String, Option<i64>),
    Exit(String),
}

/// One yard row's words.
#[derive(Debug, Clone, PartialEq)]
pub struct YardRowText {
    pub id: String,
    pub label: String,
    pub state: String,
    pub press: String,
    pub can: bool,
}

/// `yardText`'s words.
#[derive(Debug, Clone, PartialEq)]
pub struct YardText {
    pub title: String,
    pub sub: String,
    pub lede: String,
    pub rows: Vec<YardRowText>,
    pub provisions: Vec<YardRowText>,
    pub whole: Option<String>,
    pub can_whole: bool,
}

pub fn yard_text(s: &dyn YardState) -> YardText {
    let o = s.offer();
    let sh = s.ship();
    let have = |id: &str| match id {
        "hull" => format!("{} of {}", sh.hull.floor(), sh.max_hull),
        "sail" => format!("{} of {}", sh.sail.floor(), sh.max_sail),
        "crew" => format!("{} of {}", sh.crew, sh.max_crew),
        _ => format!("{} aboard", sh.barrels),
    };
    let shown = |r: &OfferRow| match r.id.as_str() {
        "sail" => sh.max_sail > 0.0,
        "crew" => sh.max_crew > 0,
        "barrels" => s.has_barrels(),
        _ => true,
    };
    let mut bill = 0.0;
    let rows = o
        .rows
        .iter()
        .filter(|r| shown(r))
        .filter_map(|r| {
            let w = words(&r.id)?;
            bill += r.whole;
            Some(YardRowText {
                id: r.id.clone(),
                label: w.label.into(),
                state: if r.missing == 0 {
                    format!("{} - whole", have(&r.id))
                } else {
                    format!("{} - {} needed at {} each", have(&r.id), r.missing, gold(r.price))
                },
                press: if r.missing == 0 {
                    "Whole".into()
                } else if r.afford == 0 {
                    format!("{} - {} each", w.verb, gold(r.price))
                } else if r.afford == r.missing {
                    format!("{} all - {}", w.verb, gold(r.cost))
                } else {
                    format!("{} {} - {}", w.verb, r.afford, gold(r.cost))
                },
                can: r.missing > 0 && r.afford > 0,
            })
        })
        .collect();
    let provisions = s
        .provisions()
        .iter()
        .filter_map(|r| {
            let w = words(&r.id)?;
            let stores = r.id == "stores";
            let state = if stores {
                if r.missing == 0 {
                    format!("{} in the hold. Stores are full", r.have)
                } else {
                    format!("{} in the hold - {} more at {} each", r.have, r.missing, gold(r.price))
                }
            } else if r.drunk {
                format!("Crew spirits are {}, and they've had today's round", spirits_word(r.have))
            } else if r.missing == 0 {
                "Crew spirits are as high as they go".into()
            } else {
                format!("Crew spirits are {}. A round costs {}", spirits_word(r.have), gold(r.price))
            };
            let press = if r.missing == 0 {
                if stores {
                    "Full".into()
                } else if r.drunk {
                    "Tomorrow".into()
                } else {
                    "No need".into()
                }
            } else if r.afford == 0 {
                format!("{} - {}{}", w.verb, gold(r.price), if stores { " each" } else { "" })
            } else if r.id == "grog" {
                format!("{} - {}", w.verb, gold(r.cost))
            } else {
                format!("{} {} - {}", w.verb, r.afford, gold(r.cost))
            };
            Some(YardRowText {
                id: r.id.clone(),
                label: w.label.into(),
                state,
                press,
                can: r.missing > 0 && r.afford > 0,
            })
        })
        .collect();
    YardText {
        title: "The shipwright".into(),
        sub: format!("{} - your purse: {}", s.name(), gold(o.gold)),
        lede: if bill == 0.0 {
            "The ship is in full repair. There is nothing to fix.".into()
        } else if sh.wrecked {
            format!("The ship came in wrecked. The shipwright can fully repair it for {}.", gold(bill))
        } else {
            format!("The shipwright can fully repair it for {}.", gold(bill))
        },
        rows,
        provisions,
        whole: if bill == 0.0 {
            None
        } else if o.paid >= bill || o.paid <= 0.0 {
            Some(format!("Repair all - {}", gold(bill)))
        } else {
            Some(format!("Repair what you can afford - {}", gold(o.paid)))
        },
        can_whole: o.paid > 0.0,
    }
}

/// An office row: its title, words, the dim extra, and its press (`None`: read, never pressed).
#[derive(Debug, Clone, PartialEq)]
pub struct OfficeRow {
    pub id: String,
    pub title: String,
    pub words: String,
    pub extra: String,
    pub press: Option<String>,
    pub can: bool,
}

/// `officeText` (and `etherOfficeText`): the harbourmaster's words.
#[derive(Debug, Clone, PartialEq)]
pub struct OfficeText {
    pub lede: String,
    pub board_head: [String; 2],
    pub letters_head: [String; 2],
    pub board: Vec<OfficeRow>,
    pub held: Vec<OfficeRow>,
    pub letters: Vec<OfficeRow>,
    pub ether: bool,
    pub wanted: Option<WantedText>,
    pub season: Option<SeasonText>,
}

fn an(word: &str) -> &'static str {
    if word.chars().next().is_some_and(|c| "aeiouAEIOU".contains(c)) {
        "an"
    } else {
        "a"
    }
}

pub fn office_text(o: &Office) -> OfficeText {
    match o {
        Office::Bay(o) => {
            let lede = if o.hunted {
                format!(
                    "{} - {}'s harbormaster. Your notoriety in these waters is too high for any favors.",
                    o.port, o.crown
                )
            } else {
                let rank =
                    if o.rank == "Unsworn" { "Unsworn".to_string() } else { format!("{} {}", an(&o.rank), o.rank) };
                format!(
                    "{} - {}'s harbormaster. You are {rank} of {} (standing {}).",
                    o.port, o.crown, o.crown, o.standing
                )
            };
            let board = o
                .board
                .iter()
                .map(|b| {
                    let terms = format!("{} - {} - {}", b.pay, b.term, b.standing);
                    OfficeRow {
                        id: b.id.clone(),
                        title: b.title.clone(),
                        words: b.words.clone(),
                        extra: if b.can || b.why.is_empty() { terms } else { format!("{terms} - {}", b.why) },
                        press: Some("Take".into()),
                        can: b.can,
                    }
                })
                .collect();
            let held = o
                .held
                .iter()
                .map(|h| OfficeRow {
                    id: h.id.clone(),
                    title: h.title.clone(),
                    words: h.progress.clone(),
                    extra: format!("{} - {}", h.left, h.pay),
                    press: Some("Give up".into()),
                    can: true,
                })
                .collect();
            let mut letters = Vec::new();
            let letter = |id: &str, title: &str, words: String, press: String, can| OfficeRow {
                id: id.into(),
                title: title.into(),
                words,
                extra: String::new(),
                press: Some(press),
                can,
            };
            match &o.marque {
                Some(Letter { held_by: Some(c), .. }) => letters.push(letter(
                    "marque",
                    "Letter of marque",
                    format!("You sail under {c}'s letter."),
                    "Held".into(),
                    false,
                )),
                Some(m) => letters.push(letter(
                    "marque",
                    "Letter of marque",
                    if m.can {
                        format!("{}'s commission against its rivals' shipping for {}.", o.crown, m.days)
                    } else {
                        m.why.clone()
                    },
                    format!("Buy - {}", m.price),
                    m.can,
                )),
                None => {}
            }
            if let Some(a) = &o.admiralty {
                if a.open || a.can {
                    letters.push(letter(
                        "admiralty",
                        "The Admiralty's carrack",
                        if a.can {
                            "Only an Admiralty sells a carrack. The title goes to your Fleet.".into()
                        } else {
                            a.why.clone()
                        },
                        format!("Buy - {}", a.price),
                        a.can,
                    ));
                } else {
                    letters.push(letter(
                        "admiralty",
                        "The Admiralty's carrack",
                        a.why.clone(),
                        "Commodores only".into(),
                        false,
                    ));
                }
            }
            OfficeText {
                lede,
                board_head: ["The board".into(), "today's contracts".into()],
                letters_head: ["Letters".into(), "a rank's favours".into()],
                board,
                held,
                letters,
                ether: false,
                wanted: None,
                season: None,
            }
        }
        Office::Ether(o) => {
            let lede = format!(
                "{} - a freeport of the Eltheric Ocean, in {}. No crown's writ runs past the Veil, and no crown's favors. Your charts hold {} {}.",
                o.port,
                o.waters,
                o.charted,
                if o.charted == 1 { "isle" } else { "isles" }
            );
            let board = o
                .rumours
                .iter()
                .enumerate()
                .map(|(i, r)| OfficeRow {
                    id: format!("rumour:{i}"),
                    title: "Talk on the quay".into(),
                    words: r.clone(),
                    extra: String::new(),
                    press: None,
                    can: false,
                })
                .collect();
            let letters = o
                .chart
                .iter()
                .map(|c| OfficeRow {
                    id: "chart".into(),
                    title: "A chart of these waters".into(),
                    words: if c.fresh > 0 {
                        format!(
                            "{} {} your charts do not hold, marked on them.{}",
                            c.fresh,
                            if c.fresh == 1 { "isle" } else { "isles" },
                            if c.can { String::new() } else { format!(" {}", c.why) }
                        )
                    } else {
                        c.why.clone()
                    },
                    extra: String::new(),
                    press: Some(format!("Buy - {}", gold(c.price))),
                    can: c.can,
                })
                .collect();
            OfficeText {
                lede,
                board_head: ["The quay's talk".into(), "the legends of these waters".into()],
                letters_head: ["Charts".into(), "the harbormaster's".into()],
                board,
                held: Vec::new(),
                letters,
                ether: true,
                wanted: o.wanted.as_ref().map(wanted_text),
                season: o.season.as_ref().map(season_text),
            }
        }
    }
}

/// A press beside a wanted row.
#[derive(Debug, Clone, PartialEq)]
pub struct Post {
    pub label: String,
    pub can: bool,
    pub gold: f64,
}

/// A collect line (owed, refund, prizes, back).
#[derive(Debug, Clone, PartialEq)]
pub struct Collect {
    pub title: String,
    pub words: String,
    pub press: String,
    pub can: bool,
}

/// `wantedText`'s words.
#[derive(Debug, Clone, PartialEq)]
pub struct WantedText {
    pub head: [String; 2],
    pub lede: String,
    pub rows: Vec<(WantedRow, String, Vec<Post>)>,
    pub owed: Option<Collect>,
    pub refund: Option<Collect>,
    pub mine: Option<String>,
    pub prizes: Option<Collect>,
    pub back: Option<Collect>,
    pub line: Option<(String, bool)>,
}

fn pieces(n: i64) -> String {
    format!("{n} {}", if n == 1 { "piece" } else { "pieces" })
}

pub fn wanted_text(w: &Wanted) -> WantedText {
    let rows: Vec<(WantedRow, String, Vec<Post>)> = w
        .rows
        .iter()
        .map(|r| {
            let kills = match r.kills {
                0 => "No kills at sea of late".to_string(),
                1 => "1 kill at sea".to_string(),
                n => format!("{n} kills at sea"),
            };
            let words = format!("{kills} - {} gold on their head", thousands(r.bounty));
            let posts = w
                .posts
                .iter()
                .map(|&n| Post {
                    label: format!("Post {}", thousands(n)),
                    can: !w.busy && w.purse.is_none_or(|p| p >= n),
                    gold: n,
                })
                .collect();
            (r.clone(), words, posts)
        })
        .collect();
    let collect = |title: &str, words: String, press: &str| Collect {
        title: title.into(),
        words,
        press: press.into(),
        can: !w.busy,
    };
    WantedText {
        head: ["Wanted".into(), "the open sea's killers".into()],
        lede: if w.asking {
            "The harbormaster is reading the board...".into()
        } else if !rows.is_empty() {
            "Gold posted on a captain's head is paid to whoever ends them at sea: a death at their hand, or a wreck at their guns. Each post is your own gold.".into()
        } else {
            "No captain of the open sea is wanted.".into()
        },
        rows,
        owed: (w.owed > 0.0).then(|| {
            collect(
                "Bounties owed you",
                format!("{} gold for the wanted captains you ended at sea.", thousands(w.owed)),
                "Collect",
            )
        }),
        refund: (w.refund > 0.0).then(|| {
            collect(
                "Bounties returned",
                format!("{} gold you posted on captains who are gone, back to you.", thousands(w.refund)),
                "Collect",
            )
        }),
        mine: (w.mine > 0.0).then(|| format!("A bounty of {} gold stands on your own head.", thousands(w.mine))),
        prizes: (w.prizes > 0).then(|| {
            collect(
                "Prizes taken at sea",
                format!("{} from wrecks you boarded, held for you.", pieces(w.prizes)),
                "Collect",
            )
        }),
        back: (w.back > 0).then(|| {
            collect(
                "Your hold's goods",
                format!("{} of your hold, never collected by the captain who boarded you.", pieces(w.back)),
                "Reclaim",
            )
        }),
        line: w.line.clone(),
    }
}

/// An English ordinal: 1st, 2nd, 3rd, 4th, 11th, 22nd.
pub fn ordinal(n: i64) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// A season list: its head, its `(rank, line)` rows, and the words when it is empty.
pub type SeasonList = (String, Vec<(String, String)>, String);

/// `seasonText`'s words: its lists each `(title, rows, none)`.
#[derive(Debug, Clone, PartialEq)]
pub struct SeasonText {
    pub head: [String; 2],
    pub lede: String,
    pub lists: Vec<SeasonList>,
    pub line: Option<(String, bool)>,
}

pub fn season_text(s: &Season) -> SeasonText {
    let leagues = |n: f64| format!("{} {}", thousands(n), if n == 1.0 { "league" } else { "leagues" });
    let legends = |n: f64| format!("{} {}", thousands(n), if n == 1.0 { "legend" } else { "legends" });
    let rows = |list: &[(String, f64)], w: &dyn Fn(f64) -> String| {
        list.iter().enumerate().map(|(i, (name, n))| (format!("{}. {name}", i + 1), w(*n))).collect::<Vec<_>>()
    };
    let mine = [
        s.mine_deep.map(|(r, n)| format!("You are {} for the deepest voyage ({}).", ordinal(r), leagues(n))),
        s.mine_legends.map(|(r, n)| format!("You are {} for legends ended ({}).", ordinal(r), legends(n))),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let last = [
        s.last_deep.as_ref().map(|(who, n)| format!("Last season's deepest voyage: {who} ({}).", leagues(*n))),
        s.last_legends.as_ref().map(|(who, n)| format!("Last season's most legends ended: {who} ({}).", legends(*n))),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    SeasonText {
        head: [
            "The season's captains".into(),
            if s.asking || s.season == 0 {
                String::new()
            } else {
                format!("Season {} - {} {} left", s.season, s.days_left, if s.days_left == 1 { "day" } else { "days" })
            },
        ],
        lede: if s.asking {
            "The harbormaster is reading the season's boards...".into()
        } else {
            ["Every captain of the realm, this season: how far past the Veil they have sailed, and how many of the six legends they have sunk or taken.".to_string(), mine, last]
                .into_iter()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        },
        lists: if s.asking {
            Vec::new()
        } else {
            vec![
                (
                    "Deepest voyages".into(),
                    rows(&s.deep, &leagues),
                    "No captain has sailed past the Veil this season.".into(),
                ),
                (
                    "Legends ended".into(),
                    rows(&s.legends, &legends),
                    "No legend has been sunk or taken this season.".into(),
                ),
            ]
        },
        line: s.line.clone(),
    }
}

/// An exchange row's words.
#[derive(Debug, Clone, PartialEq)]
pub struct GoodText {
    pub id: String,
    pub title: String,
    pub words: String,
    pub extra: String,
    pub can_buy: bool,
    pub can_sell: bool,
}

/// `exchangeText`: the lede and each good's row.
pub fn exchange_text(x: &Exchange) -> (String, Vec<GoodText>) {
    let room = match x.room {
        None => String::new(),
        Some(r) if r > 0.0 => format!(" (room for {r} kg more)"),
        Some(_) => " (the ship can't carry any more)".into(),
    };
    let band = x.band.as_ref().map(|b| format!(" Port economy: {b}. Exchange prices follow it.")).unwrap_or_default();
    let lede = match x.weight {
        None => format!("{}'s exchange. Trade from the helm, into the hold.{band}", x.port),
        Some(w) => format!(
            "{}'s exchange. The hold carries {} kg of goods{room}. You have {}.{band}",
            x.port,
            super::js_round(w),
            gold(x.gold)
        ),
    };
    let rows = x
        .rows
        .iter()
        .map(|r| {
            let crew = r.id == "crew";
            let words = if crew {
                [
                    match r.stand.as_str() {
                        "makes" => "Sailors to spare here: cheap".to_string(),
                        "wants" => "Short of sailors here: dear".into(),
                        _ => "Sailors to be had here: the usual price".into(),
                    },
                    if r.sells > 0 {
                        format!("buy at {} gold a man ({} left today)", thousands(r.sell), r.sells)
                    } else {
                        "none to sign on today".into()
                    },
                    if r.buys > 0 {
                        format!("sell at {} gold ({} wanted)", thousands(r.buy), r.buys)
                    } else {
                        "none wanted today".into()
                    },
                ]
                .join(" - ")
            } else {
                [
                    match r.stand.as_str() {
                        "makes" => "Made here: cheap",
                        "wants" => "Wanted here: dear",
                        _ => "",
                    }
                    .to_string(),
                    if r.sells > 0 {
                        format!("buy at {} a {} ({} left today)", gold(r.sell), r.unit, r.sells)
                    } else if r.exotic {
                        "not sold here".into()
                    } else {
                        "none to buy today".into()
                    },
                    if r.buys > 0 {
                        format!("sell at {} ({} wanted)", gold(r.buy), r.buys)
                    } else {
                        "none wanted today".into()
                    },
                ]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" - ")
            };
            let extra = if crew {
                [
                    format!("Aboard: {} of {} crew", r.have, r.whole),
                    if r.spare <= 0 && r.buys > 0 { r.why.clone() } else { String::new() },
                ]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" - ")
            } else if r.have > 0 {
                format!("In the hold: {} {}", r.have, if r.have == 1 { &r.unit } else { &r.units })
            } else {
                String::new()
            };
            GoodText {
                id: r.id.clone(),
                title: r.name.clone(),
                words,
                extra,
                can_buy: if crew {
                    r.sells > 0 && r.room > 0 && x.gold >= r.sell
                } else {
                    r.sells > 0 && x.weight.is_some()
                },
                can_sell: if crew { r.spare > 0 && r.buys > 0 } else { r.have > 0 && r.buys > 0 },
            }
        })
        .collect();
    (lede, rows)
}

/// What a yard press did (src/systems/naval/navalYard.js buy / buyAll).
#[derive(Debug, Clone, PartialEq)]
pub enum YardResult {
    All { ok: bool, cost: f64, whole: bool },
    One { id: String, ok: bool, n: i64, cost: f64, short: Option<f64> },
}

/// `yardNote`: what a press did, in a line, and whether it warns.
pub fn yard_note(r: &YardResult) -> Option<(String, bool)> {
    match r {
        YardResult::All { ok: false, .. } => Some(("You can't afford anything here.".into(), true)),
        YardResult::All { cost, whole: true, .. } => Some((format!("Fully repaired for {}.", gold(*cost)), false)),
        YardResult::All { cost, .. } => {
            Some((format!("The yard repaired what you could afford: {}.", gold(*cost)), false))
        }
        YardResult::One { id, ok, n, cost, short } => {
            let w = words(id)?;
            if !ok {
                return short.map(|s| (format!("Not enough gold. It costs {} each.", gold(s)), true));
            }
            let unit = if id == "grog" {
                "the crew's spirits lifted".to_string()
            } else {
                format!("{n} {}", if *n == 1 { w.unit.0 } else { w.unit.1 })
            };
            Some((format!("{}: {unit} for {}.", w.done, gold(*cost)), false))
        }
    }
}

/// The first words of a press ("Mend all - 120 gold" -> "Mend all"): its button's label.
fn button_word(press: &str) -> String {
    press.split(" - ").next().unwrap_or(press).to_string()
}

/// The yard window: its tab, its page's scroll and the last press's note.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct YardWindow {
    pub tab: YardTab,
    pub page: Page,
    pub note: Option<(String, bool)>,
}

impl YardWindow {
    pub fn say(&mut self, note: Option<(String, bool)>) {
        self.note = note;
    }

    fn tabs(s: &dyn YardState) -> Vec<YardTab> {
        let mut t = vec![YardTab::Yard];
        if s.office().is_some() {
            t.push(YardTab::Office);
        }
        if s.exchange().is_some() {
            t.push(YardTab::Trade);
        }
        t
    }

    pub fn build(&mut self, s: &dyn YardState, font: &Font) -> ActPage<YardRequest> {
        let tabs = Self::tabs(s);
        if !tabs.contains(&self.tab) {
            self.tab = YardTab::Yard;
        }
        let w = RAILED_LABEL_W;
        let mut p = ActPage::default();
        p.view.tabs = tabs
            .iter()
            .map(|t| match t {
                YardTab::Yard => "Shipwright",
                YardTab::Office => "Harbormaster",
                YardTab::Trade => "Exchange",
            })
            .map(String::from)
            .collect();
        p.view.tab = tabs.iter().position(|&t| t == self.tab).unwrap_or(0);
        let y = yard_text(s);
        p.view.title = y.title.clone();
        p.row(Row::note(y.sub.clone()));
        if let Some((n, warn)) = &self.note {
            p.text(font, n, if *warn { Tone::Bad } else { Tone::Good }, w);
        }
        let press_rows = |p: &mut ActPage<YardRequest>, label: &str, state: &str, press: &str, can: bool, req| {
            p.row(Row::title(label));
            p.text(font, state, Tone::Plain, w);
            p.button(press, button_word(press), can, req);
        };
        match self.tab {
            YardTab::Yard => {
                p.text(font, &y.lede, Tone::Plain, w);
                p.row(Row {
                    cells: vec![Cell::Text("as much as you can afford".into())],
                    ..Row::title("Repairs and supplies")
                });
                for r in &y.rows {
                    press_rows(&mut p, &r.label, &r.state, &r.press, r.can, YardRequest::Buy(r.id.clone()));
                }
                if let Some(whole) = &y.whole {
                    p.button(whole.clone(), button_word(whole), y.can_whole, YardRequest::BuyAll);
                }
                if !y.provisions.is_empty() {
                    p.row(Row { cells: vec![Cell::Text("for the voyage".into())], ..Row::title("Provisions") });
                    for r in &y.provisions {
                        press_rows(
                            &mut p,
                            &r.label,
                            &r.state,
                            &r.press,
                            r.can,
                            YardRequest::BuyProvision(r.id.clone()),
                        );
                    }
                }
            }
            YardTab::Office => {
                p.view.title = "The harbormaster".into();
                let o = s.office().expect("the office tab stands only with an office");
                let ot = office_text(&o);
                p.text(font, &ot.lede, Tone::Plain, w);
                let office_rows =
                    |p: &mut ActPage<YardRequest>, rows: &[OfficeRow], req: &dyn Fn(&OfficeRow) -> YardRequest| {
                        for r in rows {
                            p.row(Row { label: r.title.clone(), tone: Tone::Plain, ..Row::default() });
                            p.text(font, &r.words, Tone::Plain, w);
                            if !r.extra.is_empty() {
                                p.text(font, &r.extra, Tone::Dim, w);
                            }
                            if let Some(press) = &r.press {
                                p.button(press.clone(), button_word(press), r.can, req(r));
                            }
                        }
                    };
                let [a, b] = &ot.board_head;
                p.row(Row { cells: vec![Cell::Text(b.clone())], ..Row::title(a.clone()) });
                if ot.board.is_empty() {
                    let none = if ot.ether {
                        "Nobody on the quay has a tale today."
                    } else {
                        "Nothing more on the board today."
                    };
                    p.row(Row { label: none.into(), tone: Tone::Dim, ..Row::default() });
                }
                office_rows(&mut p, &ot.board, &|r| YardRequest::TakeContract(r.id.clone()));
                if let Some(wt) = &ot.wanted {
                    p.row(Row { cells: vec![Cell::Text(wt.head[1].clone())], ..Row::title(wt.head[0].clone()) });
                    let lede =
                        [Some(wt.lede.clone()), wt.mine.clone()].into_iter().flatten().collect::<Vec<_>>().join(" ");
                    p.text(font, &lede, Tone::Plain, w);
                    for (c, req) in [
                        (&wt.owed, YardRequest::Collect),
                        (&wt.refund, YardRequest::Collect),
                        (&wt.prizes, YardRequest::CollectPrizes),
                        (&wt.back, YardRequest::Reclaim),
                    ] {
                        if let Some(c) = c {
                            p.row(Row { label: c.title.clone(), ..Row::default() });
                            p.text(font, &c.words, Tone::Plain, w);
                            p.button("", c.press.clone(), c.can, req);
                        }
                    }
                    for (r, words, posts) in &wt.rows {
                        p.row(Row { label: r.name.clone(), ..Row::default() });
                        p.text(font, words, Tone::Plain, w);
                        let cells =
                            posts.iter().map(|q| Cell::Button { label: q.label.clone(), enabled: q.can }).collect();
                        let acts = posts
                            .iter()
                            .map(|q| {
                                q.can.then(|| YardRequest::Post {
                                    id: r.id.clone(),
                                    name: r.name.clone(),
                                    gold: q.gold,
                                })
                            })
                            .collect();
                        p.push(Row::plain("", cells), acts);
                    }
                    if let Some((l, warn)) = &wt.line {
                        p.text(font, l, if *warn { Tone::Bad } else { Tone::Good }, w);
                    }
                }
                if let Some(st) = &ot.season {
                    p.row(Row { cells: vec![Cell::Text(st.head[1].clone())], ..Row::title(st.head[0].clone()) });
                    p.text(font, &st.lede, Tone::Plain, w);
                    for (title, rows, none) in &st.lists {
                        p.row(Row { label: title.clone(), tone: Tone::Dim, ..Row::default() });
                        if rows.is_empty() {
                            p.row(Row::plain(none.clone(), vec![]));
                        }
                        for (t, words) in rows {
                            p.row(Row::plain(t.clone(), vec![Cell::Text(words.clone())]));
                        }
                    }
                    if let Some((l, warn)) = &st.line {
                        p.text(font, l, if *warn { Tone::Bad } else { Tone::Good }, w);
                    }
                }
                if !ot.held.is_empty() {
                    p.row(Row { cells: vec![Cell::Text("under way".into())], ..Row::title("Your contracts") });
                    office_rows(&mut p, &ot.held, &|r| YardRequest::GiveUp(r.id.clone()));
                }
                if !ot.letters.is_empty() {
                    let [a, b] = &ot.letters_head;
                    p.row(Row { cells: vec![Cell::Text(b.clone())], ..Row::title(a.clone()) });
                    office_rows(&mut p, &ot.letters, &|r| match r.id.as_str() {
                        "marque" => YardRequest::BuyMarque,
                        "chart" => YardRequest::BuyChart,
                        _ => YardRequest::BuyCarrack,
                    });
                }
            }
            YardTab::Trade => {
                p.view.title = "The exchange".into();
                let x = s.exchange().expect("the trade tab stands only with an exchange");
                let (lede, rows) = exchange_text(&x);
                p.text(font, &lede, Tone::Plain, w);
                p.row(Row { cells: vec![Cell::Text("today's prices".into())], ..Row::title("The exchange") });
                for r in rows {
                    p.row(Row { label: r.title.clone(), ..Row::default() });
                    p.text(font, &r.words, Tone::Plain, w);
                    if !r.extra.is_empty() {
                        p.text(font, &r.extra, Tone::Dim, w);
                    }
                    let crew = r.id == "crew";
                    let sell_last = if crew { "Sell 10" } else { "Sell all" };
                    let b = |label: &str, can| Cell::Button { label: label.into(), enabled: can };
                    let cells = vec![
                        b("Buy 1", r.can_buy),
                        b("Buy 10", r.can_buy),
                        b("Sell 1", r.can_sell),
                        b(sell_last, r.can_sell),
                    ];
                    let id = r.id.clone();
                    let acts = vec![
                        r.can_buy.then(|| YardRequest::ExBuy(id.clone(), 1)),
                        r.can_buy.then(|| YardRequest::ExBuy(id.clone(), 10)),
                        r.can_sell.then(|| YardRequest::ExSell(id.clone(), Some(1))),
                        r.can_sell.then(|| YardRequest::ExSell(id.clone(), if crew { Some(10) } else { None })),
                    ];
                    p.push(Row::plain("", cells), acts);
                }
            }
        }
        p.view.foot = "Leave".into();
        p
    }

    /// A press: a tab switches (and clears the note), the X leaves, a cell asks.
    pub fn press(&mut self, s: &dyn YardState, built: &ActPage<YardRequest>, hit: PageHit) -> Option<YardRequest> {
        match hit {
            PageHit::Close => Some(YardRequest::Exit("close".into())),
            PageHit::Tab(i) => {
                let t = *Self::tabs(s).get(i)?;
                self.tab = t;
                self.note = None;
                self.page.scroll = 0;
                Some(YardRequest::Tab(t))
            }
            _ => built.request(hit),
        }
    }

    pub fn key(&mut self, built: &ActPage<YardRequest>, code: &str) -> Option<YardRequest> {
        if code == "Escape" {
            return Some(YardRequest::Exit("close".into()));
        }
        self.page.key(&built.view, code);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinals() {
        assert_eq!(ordinal(1), "1st");
        assert_eq!(ordinal(12), "12th");
        assert_eq!(ordinal(22), "22nd");
        assert_eq!(ordinal(103), "103rd");
    }

    #[test]
    fn notes() {
        let r = YardResult::One { id: "crew".into(), ok: true, n: 1, cost: 40.0, short: None };
        assert_eq!(yard_note(&r).unwrap().0, "Hands hired: 1 man for 40 gold.");
        assert_eq!(button_word("Mend all - 1,200 gold"), "Mend all");
    }
}
