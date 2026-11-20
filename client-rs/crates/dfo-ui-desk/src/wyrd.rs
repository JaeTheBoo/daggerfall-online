//! The Wyrd Sister's window (`src/ui/wyrdWindow.js`): the Witches' Festival's wares for Soul Cakes, in four parts.
//! The insignia (title, aura, profile icons, and the two the festival gives plus the Starwarden), the Wyrd's Raiment,
//! the Iliac Hand and the Hearth Offering. A row: its name and kind, its price, one press (Buy, Wear or Take off)
//! that says why it cannot when it cannot. A row pressed shows its card under it.
//!
//! What the account holds, the sale and the wearing are the host's (scenes/witchesHost.js,
//! systems/festival/festivalClient.js), read through [`WyrdState`]; presses answer [`WyrdRequest`]s. The wares and
//! words are dfo-trades' festival module. The rows are drawn on the page kit, so the insignia's signs and the
//! pieces' pictures are not drawn.

use dfo_society::guild_words::{English, Words};
use dfo_trades::festival::words::{
    cakes_text, festival_name, festival_night_text, festival_refusal_text, finds_today_full_text, finds_today_text,
    vendor_office,
};
use dfo_trades::festival::{account_ware, festival_wares, HEARTHKEEPER_GIVEN, SOULCAKE_TAKEN};
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::{wrap_text, Font};

/// The window's parts, each heading and line.
pub const PARTS: [(&str, &str, &str); 4] = [
    ("insignia", "Insignia", "Account-wide. Kept for good."),
    ("raiment", "The Wyrd's Raiment", "An Aetheric set of nine. Bound to you."),
    ("cards", "The Iliac Hand", "Festival cards. Never in a pack."),
    ("offering", "Hearth Offering", "Set it out at your own door."),
];

fn part_of(kind: &str, account: bool) -> &'static str {
    match kind {
        _ if account => "insignia",
        "piece" => "raiment",
        "card" => "cards",
        _ => "offering",
    }
}

fn kind_word(kind: &str) -> &'static str {
    match kind {
        "title" => "Title",
        "aura" => "Aura",
        _ => "Profile icon",
    }
}

fn insignia_what(kind: &str) -> &'static str {
    match kind {
        "title" => "Worn over your name, for every player to see.",
        "aura" => "A ring of witchfire and candles at your feet.",
        _ => "Shown in your portrait in place of your face.",
    }
}

/// What the account holds.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Held {
    pub cakes: Option<i64>,
    /// The account wares held, by id.
    pub wares: Vec<String>,
    pub given: Option<i64>,
    pub taken: Option<i64>,
}

/// What is worn of each kind, and the wardrobe's titles.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Worn {
    pub title: Option<String>,
    pub aura: Option<String>,
    pub icon: Option<String>,
    pub titles: Vec<String>,
}

/// The day's finds (CAKE-CAP-SAID).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Today {
    pub found: Option<i64>,
    pub max: i64,
    pub full: bool,
    /// When more are found, worded in the player's clock.
    pub reset: String,
}

/// One row (`wyrdRows`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WyrdRow {
    pub id: String,
    pub part: &'static str,
    pub kind: String,
    pub key: String,
    pub price: Option<u32>,
    pub name: String,
    pub owned: bool,
    pub worn: bool,
    /// How an earned insignia is earned.
    pub earned: Option<String>,
    pub progress: Option<String>,
}

/// The host (witchesHost.js through wyrdDoor.js).
pub trait WyrdState {
    fn held(&self) -> Held;
    fn worn(&self) -> Worn;
    /// Why the festival is not played here (festivalShut's code: a guest, offline, closed), or `None`.
    fn shut(&self) -> Option<String>;
    fn last_day(&self) -> String;
    fn night(&self) -> bool;
    fn today(&self) -> Option<Today>;
    /// An insignia's name (the badge tables'), or a minted ware's piece name.
    fn name(&self, kind: &str, key: &str) -> String;
    /// A ware's card lines: a piece's rarity lines and its set, a card's rules, the offering's words.
    fn card_lines(&self, id: &str) -> Vec<String>;
}

/// `wyrdRows`: each ware with its part and name, and the festival's gifts placed before the first non-insignia row.
pub fn wyrd_rows(held: &Held, worn: &Worn, name: &dyn Fn(&str, &str) -> String) -> Vec<WyrdRow> {
    let wearing = |kind: &str, key: &str| {
        let w = match kind {
            "title" => &worn.title,
            "aura" => &worn.aura,
            _ => &worn.icon,
        };
        w.as_deref() == Some(key)
    };
    let mut rows: Vec<WyrdRow> = festival_wares()
        .into_iter()
        .map(|w| {
            let account = account_ware(Some(&w));
            WyrdRow {
                part: part_of(w.kind, account),
                kind: w.kind.into(),
                key: w.key.into(),
                price: Some(w.price),
                name: name(w.kind, w.key),
                owned: account && held.wares.contains(&w.id),
                worn: account && wearing(w.kind, w.key),
                id: w.id,
                ..WyrdRow::default()
            }
        })
        .collect();
    let gift = |kind: &str, key: &str, have: Option<i64>, need: i64, how: &str, counted: bool| WyrdRow {
        id: format!("earned:{key}"),
        part: "insignia",
        kind: kind.into(),
        key: key.into(),
        price: None,
        name: name(kind, key),
        owned: have.is_some_and(|h| h >= need),
        worn: wearing(kind, key),
        earned: Some(how.into()),
        progress: counted.then(|| format!("{}/{need}", have.map_or("?".to_string(), |h| h.min(need).to_string()))),
    };
    let star = Some(i64::from(worn.titles.iter().any(|t| t == "starwarden")));
    let gifts = [
        gift(
            "title",
            "hearthkeeper",
            held.given,
            HEARTHKEEPER_GIVEN as i64,
            "Earned when others take Soul Cakes from your offerings.",
            true,
        ),
        gift("title", "starwarden", star, 1, "Earned on The Thirteenth of Frostfall.", false),
        gift(
            "icon",
            "soulcake",
            held.taken,
            SOULCAKE_TAKEN as i64,
            "Earned by taking Soul Cakes from others' offerings.",
            true,
        ),
    ];
    let at = rows.iter().position(|r| r.part != "insignia").unwrap_or(rows.len());
    rows.splice(at..at, gifts);
    rows
}

/// `wyrdPress`: the press a row shows, and why it cannot be pressed.
pub fn wyrd_press(w: &dyn Words, row: &WyrdRow, cakes: Option<i64>, shut: Option<&str>) -> (String, Option<String>) {
    if row.worn {
        return ("Take off".into(), None);
    }
    if row.owned {
        return ("Wear".into(), None);
    }
    if let Some(how) = &row.earned {
        return (row.progress.clone().unwrap_or("Not yet".into()), Some(how.clone()));
    }
    let need = i64::from(row.price.unwrap_or(0)) - cakes.unwrap_or(0);
    if shut.is_some() {
        return ("Buy".into(), Some(festival_refusal_text(w, shut)));
    }
    if cakes.is_some() && need > 0 {
        return (format!("{need} more"), Some(festival_refusal_text(w, Some("cakes"))));
    }
    ("Buy".into(), None)
}

/// What the window asks of the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WyrdRequest {
    /// Buy a ware by id.
    Buy(String),
    /// Wear or take off an insignia (the row's kind and key; `on` false takes it off).
    Wear {
        kind: String,
        key: String,
        on: bool,
    },
    Close,
}

#[derive(Debug, Clone, PartialEq)]
enum Press {
    Pick(String),
    Act(String),
    Refuse(String),
}

/// The window's own state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WyrdWindow {
    pub page: Page,
    pub picked: Option<String>,
    /// The ware whose press is out with the host.
    pub pending: Option<String>,
    pub note: Option<(String, bool)>,
    /// The pending press wears or takes off (it says nothing of its own on success).
    pending_wear: bool,
    acts: Vec<Vec<Option<Press>>>,
}

impl WyrdWindow {
    pub fn build(&mut self, s: &dyn WyrdState, font: &Font) -> PageView {
        let w = &English;
        let held = s.held();
        let shut = s.shut();
        let rows = wyrd_rows(&held, &s.worn(), &|k, key| s.name(k, key));
        let mut v = PageView { title: vendor_office(w), ..PageView::default() };
        let mut all: Vec<Vec<Option<Press>>> = Vec::new();
        let mut push = |v: &mut PageView, row: Row, acts: Vec<Option<Press>>| {
            v.rows.push(row);
            all.push(acts);
        };
        let purse = held.cakes.map_or("Soul Cakes: ?".into(), |n| cakes_text(w, n as f64));
        push(
            &mut v,
            Row::plain(format!("{} - until {}.", festival_name(w), s.last_day()), vec![Cell::Text(purse)]),
            vec![],
        );
        if s.night() {
            push(&mut v, Row::note(festival_night_text(w)), vec![]);
        }
        if let Some(d) = s.today().filter(|d| d.found.is_some()) {
            let line = if d.full {
                finds_today_full_text(w, d.max as f64, &d.reset)
            } else {
                finds_today_text(w, d.found.unwrap_or(0) as f64, d.max as f64)
            };
            push(&mut v, Row::note(line), vec![]);
        }
        let told = self.note.clone().or(shut.as_ref().map(|c| (festival_refusal_text(w, Some(c)), false)));
        v.foot = told.map(|t| t.0).unwrap_or_default();
        for (part, head, line) in PARTS {
            push(&mut v, Row::title(head), vec![]);
            push(&mut v, Row::note(line), vec![]);
            for r in rows.iter().filter(|r| r.part == part) {
                let (label, why) = wyrd_press(w, r, held.cakes, shut.as_deref());
                let label = if self.pending.as_deref() == Some(&r.id) { "...".to_string() } else { label };
                let price = if r.worn {
                    "Worn".to_string()
                } else if r.owned {
                    "Owned".to_string()
                } else {
                    r.price.map(|p| cakes_text(w, p as f64)).unwrap_or_default()
                };
                let kind = match part {
                    "insignia" => kind_word(&r.kind),
                    "offering" => line,
                    _ => head,
                };
                let free = self.pending.is_none() || self.pending.as_deref() == Some(&r.id);
                let act = match &why {
                    Some(why) => Press::Refuse(why.clone()),
                    None => Press::Act(r.id.clone()),
                };
                let on = self.picked.as_deref() == Some(&r.id);
                push(
                    &mut v,
                    Row {
                        selected: on,
                        tone: if r.worn || r.owned { Tone::Good } else { Tone::Plain },
                        ..Row::plain(
                            format!("{} ({kind})", r.name),
                            vec![Cell::Text(price), Cell::Button { label, enabled: free }],
                        )
                    },
                    vec![Some(Press::Pick(r.id.clone())), free.then_some(act)],
                );
                if on {
                    let lines: Vec<String> = if part == "insignia" {
                        let kept = r.earned.clone().unwrap_or("One per account, kept for good.".into());
                        vec![insignia_what(&r.kind).into(), kept]
                    } else {
                        s.card_lines(&r.id)
                    };
                    for l in lines {
                        for t in wrap_text(&font.fnt, &l, 220.0) {
                            push(&mut v, Row { label: format!("  {t}"), tone: Tone::Dim, ..Row::default() }, vec![]);
                        }
                    }
                }
            }
        }
        self.acts = all;
        v
    }

    /// A press on the built page.
    pub fn press(&mut self, s: &dyn WyrdState, hit: PageHit) -> Option<WyrdRequest> {
        let (row, cell) = match hit {
            PageHit::Close => return Some(WyrdRequest::Close),
            PageHit::Row(row) => (row, 0),
            PageHit::Cell { row, cell, .. } => (row, cell),
            _ => return None,
        };
        // the label answers the row's pick; the press is the row's last cell
        let act = self.acts.get(row)?.get(if cell == 1 { 1 } else { 0 })?.clone()?;
        match act {
            Press::Pick(id) => {
                self.picked = Some(id);
                None
            }
            Press::Refuse(why) => {
                self.note = Some((why, false));
                None
            }
            Press::Act(id) => {
                if self.pending.is_some() {
                    return None;
                }
                self.picked = Some(id.clone());
                let rows = wyrd_rows(&s.held(), &s.worn(), &|k, key| s.name(k, key));
                let r = rows.into_iter().find(|r| r.id == id)?;
                self.pending = Some(id.clone());
                self.pending_wear = r.owned || r.worn;
                Some(if r.owned || r.worn {
                    WyrdRequest::Wear { kind: r.kind, key: r.key, on: !r.worn }
                } else {
                    WyrdRequest::Buy(id)
                })
            }
        }
    }

    /// The host's answer to the pending press: its words (a bought ware says so when the host says nothing).
    pub fn answered(&mut self, s: &dyn WyrdState, ok: bool, text: &str) {
        let Some(id) = self.pending.take() else { return };
        let rows = wyrd_rows(&s.held(), &s.worn(), &|k, key| s.name(k, key));
        let name = rows.iter().find(|r| r.id == id).map(|r| r.name.clone()).unwrap_or_default();
        let wearable = self.pending_wear;
        let said = if !text.is_empty() {
            text.to_string()
        } else if ok && !wearable {
            format!("Bought: {name}.")
        } else if ok {
            String::new()
        } else {
            "The Wyrd cannot hear you right now.".into()
        };
        self.note = (!said.is_empty()).then_some((said, ok));
    }

    /// Escape (the overlay's back) leaves.
    pub fn key(&self, code: &str) -> Option<WyrdRequest> {
        (code == "Escape").then_some(WyrdRequest::Close)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(k: &str, key: &str) -> String {
        format!("{k}:{key}")
    }

    #[test]
    fn the_gifts_stand_after_the_bought_insignia() {
        let held = Held { cakes: Some(10), wares: vec!["title:witchwarden".into()], given: Some(30), taken: None };
        let worn = Worn { title: Some("witchwarden".into()), ..Worn::default() };
        let rows = wyrd_rows(&held, &worn, &name);
        let ids: Vec<&str> = rows.iter().take(8).map(|r| r.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "title:witchwarden",
                "aura:witchfire",
                "icon:tallowskull",
                "icon:twinmoons",
                "icon:wyrdcauldron",
                "earned:hearthkeeper",
                "earned:starwarden",
                "earned:soulcake"
            ]
        );
        assert!(rows[0].owned && rows[0].worn);
        assert_eq!(rows[5].progress.as_deref(), Some("25/25"));
        assert!(rows[5].owned);
        assert_eq!(rows[7].progress.as_deref(), Some("?/10"));
        assert_eq!(rows[6].progress, None);
    }

    #[test]
    fn presses_say_why_they_cannot() {
        let w = &English;
        let row = WyrdRow { price: Some(40), ..WyrdRow::default() };
        assert_eq!(wyrd_press(w, &row, Some(15), None).0, "25 more");
        assert!(wyrd_press(w, &row, Some(15), None).1.is_some());
        assert_eq!(wyrd_press(w, &row, Some(50), None), ("Buy".into(), None));
        assert!(wyrd_press(w, &row, Some(50), Some("offline")).1.is_some());
        let worn = WyrdRow { worn: true, owned: true, ..WyrdRow::default() };
        assert_eq!(wyrd_press(w, &worn, None, None), ("Take off".into(), None));
    }
}
