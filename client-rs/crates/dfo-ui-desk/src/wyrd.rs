//! The Wyrd Sister's window (`src/ui/wyrdWindow.js`): the Witches' Festival's wares for Soul Cakes, in four parts.
//! The insignia (title, aura, profile icons, and the two the festival gives plus the Starwarden), the Wyrd's Raiment,
//! the Iliac Hand and the Hearth Offering. A row: its name and kind, its price, one press (Buy, Wear or Take off)
//! that says why it cannot when it cannot. A row pressed shows its card under it.
//!
//! What the account holds, the sale and the wearing are the host's (src/scenes/witchesHost.js,
//! src/systems/festival/festivalClient.js), read through [`WyrdState`]; presses answer [`WyrdRequest`]s. The wares and
//! words are dfo-trades' festival module. The rows are drawn on the page kit, so the insignia's signs and the
//! pieces' pictures are not drawn.

use crate::plus::{self, bevel, line_top, px};
use dfo_society::guild_words::{English, Words};
use dfo_trades::festival::words::{
    cakes_text, festival_name, festival_night_text, festival_refusal_text, finds_today_full_text, finds_today_text,
    vendor_office,
};
use dfo_trades::festival::{account_ware, festival_wares, HEARTHKEEPER_GIVEN, SOULCAKE_TAKEN};
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;
use dfo_ui_world::canvas::hex;
use dfo_ui_world::gate::Hud;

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

/// The host (src/scenes/witchesHost.js through src/ui/wyrdDoor.js).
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

/// The Plus window's measures (src/ui/wyrdWindow.js WYRD_CSS), in CSS px.
pub const WYRD_W: f64 = 930.0;
pub const WYRD_H: f64 = 560.0;
/// A ware row's pitch, its sign's side, and its press box.
pub const ROW_PITCH: f64 = 66.0;
pub const SIGN: f64 = 44.0;
const PRESS: [f64; 2] = [148.0, 46.0];
const GREEN: u32 = 0x7dd654;

/// Where the drawn window's presses fall: window-pixel rects and the page hit each answers.
pub type WyrdHits = Vec<([f64; 4], PageHit)>;

/// The window's border box at the screen's middle (window pixels).
pub fn wyrd_rect(w: f64, h: f64) -> [f64; 4] {
    let hud = Hud::new(w, h);
    let (ww, wh) = (hud.css(WYRD_W), hud.css(WYRD_H));
    [((w - ww) / 2.0).round(), ((h - wh) / 2.0).round(), ww, wh]
}

/// A ware row's sign and press boxes for a row whose top is `y` in the window `win`.
pub fn row_boxes(hud: &Hud, win: [f64; 4], y: f64) -> ([f64; 4], [f64; 4]) {
    let k = |v: f64| hud.css(v);
    let sign = [win[0] + k(33.0), y + k(1.0), k(SIGN), k(SIGN)];
    let press = [win[0] + win[2] - k(32.0 + PRESS[0]), y, k(PRESS[0]), k(PRESS[1])];
    (sign, press)
}

/// An insignia's sign: a green-rimmed plate with its mark (a title's letter, an aura's ring, an icon's dark disc).
fn sign(hud: &Hud, out: &mut Quads, font: &Font, r: [f64; 4], kind: &str, name: &str) {
    let k = |v: f64| hud.css(v);
    hud.rect(out, r[0], r[1], r[2], r[3], hex(0x10200c, 1.0));
    hud.rect(out, r[0], r[1], r[2], r[3] / 2.0, hex(0x0c1909, 1.0));
    hud.frame(out, r, k(2.0), hex(GREEN, 1.0));
    let (cx, cy) = (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
    let mark = hex(0x82d859, 1.0);
    match kind {
        "title" => {
            let l: String = name.chars().take(1).collect::<String>().to_uppercase();
            let ty = cy - hud.line_h(font, px(20.0)) / 2.0;
            hud.text_c(out, font, &l, cx, ty, px(20.0), mark);
        }
        "aura" => {
            // a ring in four bars and four corner steps
            let (o, t) = (k(14.0), k(3.0));
            hud.rect(out, cx - k(7.0), cy - o, k(14.0), t, mark);
            hud.rect(out, cx - k(7.0), cy + o - t, k(14.0), t, mark);
            hud.rect(out, cx - o, cy - k(7.0), t, k(14.0), mark);
            hud.rect(out, cx + o - t, cy - k(7.0), t, k(14.0), mark);
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                hud.rect(out, cx + dx * k(9.5) - t / 2.0, cy + dy * k(9.5) - t / 2.0, t, t, mark);
            }
        }
        _ => {
            let d = k(32.0);
            hud.rect(out, cx - d / 2.0 + k(4.0), cy - d / 2.0, d - k(8.0), d, hex(0x1c1d33, 1.0));
            hud.rect(out, cx - d / 2.0, cy - d / 2.0 + k(4.0), d, d - k(8.0), hex(0x1c1d33, 1.0));
        }
    }
}

impl WyrdWindow {
    /// The window in the Plus dress: the framed head (the green name, the festival's line, the night's purple line,
    /// the purse chip and Close), then each part's green head and line over its ware rows (a sign, the name and kind,
    /// the price, the press box), a picked row's card lines under it. Answers where its presses fall;
    /// [`WyrdWindow::hit_at`] turns a point into the [`PageHit`] that [`WyrdWindow::press`] takes. Call it after
    /// [`WyrdWindow::build`], which it reads.
    pub fn draw(&self, out: &mut Quads, font: &Font, s: &dyn WyrdState, built: &PageView, w: f64, h: f64) -> WyrdHits {
        let hud = Hud::new(w, h);
        let k = |v: f64| hud.css(v);
        let words = &English;
        let mut hits: WyrdHits = Vec::new();
        let win = wyrd_rect(w, h);
        let [x0, y0, ww, wh] = win;
        plus::window_frame(&hud, out, win);
        hud.rect(out, x0 + 5.0, y0 + 5.0, ww - 10.0, k(81.0), hex(0x17191d, 1.0));
        hud.rect(out, x0 + 5.0, y0 + k(86.0), ww - 10.0, wh - 10.0 - k(81.0), hex(0x0e1014, 1.0));
        hud.rect(out, x0 + 5.0, y0 + k(86.0), ww - 10.0, k(2.0), hex(plus::RING, 1.0));
        hud.rect(out, x0 + 5.0, y0 + k(88.0), ww - 10.0, 1.0, hex(0x363532, 1.0));
        let left = x0 + k(22.0);
        hud.text(out, font, &built.title.to_uppercase(), left, y0 + k(21.0), px(19.0), hex(0xd5f9b0, 1.0));
        let held = s.held();
        let mut ly = y0 + k(46.0);
        if let Some(r) = built.rows.first() {
            hud.text(out, font, &r.label, left, ly, px(12.0), hex(0xb9ab93, 1.0));
            ly += k(16.0);
        }
        if s.night() {
            hud.text(out, font, &festival_night_text(words), left, ly, px(12.0), hex(0xb56bf0, 1.0));
        }
        // the purse chip and Close
        let close = [x0 + ww - k(21.0 + 85.0), y0 + k(23.0), k(85.0), k(46.0)];
        bevel(&hud, out, close, plus::BUTTON);
        hud.rect(out, close[0] + k(2.0), close[1] + k(2.0), close[2] - k(4.0), k(2.0), hex(0x2e3137, 1.0));
        let ty = line_top(&hud, font, close[1], 46.0, px(14.0));
        hud.text_c(out, font, "Close", close[0] + close[2] / 2.0, ty, px(14.0), hex(0xb9b2a1, 1.0));
        hits.push((close, PageHit::Close));
        let purse = held.cakes.map_or("Soul Cakes: ?".into(), |n| cakes_text(words, n as f64));
        let pw = (hud.text_w(font, &purse, px(12.0)) + k(26.0)).max(k(115.0));
        let chip = [close[0] - k(14.0) - pw, y0 + k(33.0), pw, k(26.0)];
        hud.rect(out, chip[0], chip[1], chip[2], chip[3], hex(0x1a291a, 1.0));
        hud.frame(out, chip, 1.0, hex(0x2e6628, 1.0));
        let ty = line_top(&hud, font, chip[1], 26.0, px(12.0));
        hud.text_c(out, font, &purse, chip[0] + pw / 2.0, ty, px(12.0), hex(0xf6e2b8, 1.0));

        // the body: the brass rule, then each part
        hud.rect(out, left, y0 + k(108.0), ww - k(44.0), 1.0, hex(0x453d2e, 1.0));
        let foot = y0 + wh - k(5.0);
        let rows = wyrd_rows(&held, &s.worn(), &|kd, key| s.name(kd, key));
        let shut = s.shut();
        let mut y = y0 + k(122.0);
        let price_x = x0 + ww - k(315.0);
        for (part, head, line) in PARTS {
            if y + k(30.0) > foot {
                break;
            }
            hud.text(out, font, &head.to_uppercase(), left + k(10.0), y, px(11.0), hex(GREEN, 1.0));
            hud.text(out, font, line, left + k(10.0), y + k(16.0), px(10.0), hex(0xb9ab93, 1.0));
            y += k(45.0);
            for r in rows.iter().filter(|r| r.part == part) {
                if y + k(PRESS[1]) > foot {
                    break;
                }
                let Some(ri) = self.acts.iter().position(|a| a.first() == Some(&Some(Press::Pick(r.id.clone()))))
                else {
                    continue;
                };
                let (sg, press) = row_boxes(&hud, win, y);
                if part == "insignia" {
                    sign(&hud, out, font, sg, &r.kind, &r.name);
                } else {
                    hud.rect(out, sg[0], sg[1], sg[2], sg[3], hex(0x14161a, 1.0));
                    hud.frame(out, sg, k(2.0), hex(0x5a5446, 1.0));
                }
                let earned_locked = r.earned.is_some() && !r.owned;
                let nc = hex(if earned_locked { 0xa69d90 } else { 0xe8dcc6 }, 1.0);
                let tx = sg[0] + sg[2] + k(15.0);
                hud.text(out, font, &r.name, tx, y + k(10.0), px(13.0), nc);
                let kind = match part {
                    "insignia" => kind_word(&r.kind),
                    "offering" => line,
                    _ => head,
                };
                hud.text(out, font, kind, tx, y + k(26.0), px(10.0), hex(0xb9ab93, 1.0));
                let price = if r.worn {
                    "Worn".to_string()
                } else if r.owned {
                    "Owned".to_string()
                } else {
                    r.price.map(|p| cakes_text(words, p as f64)).unwrap_or_default()
                };
                hud.text(out, font, &price, price_x, y + k(17.0), px(11.0), hex(0xf6e2b8, 1.0));
                let (label, _) = wyrd_press(words, r, held.cakes, shut.as_deref());
                let label = if self.pending.as_deref() == Some(&r.id) { "...".to_string() } else { label };
                hud.rect(out, press[0], press[1], press[2], press[3], hex(0x0d0f14, 1.0));
                hud.frame(out, press, 1.0, hex(0x2e2d2a, 1.0));
                let ty = line_top(&hud, font, press[1], PRESS[1], px(13.0));
                hud.text(out, font, &label, press[0] + k(20.0), ty, px(13.0), hex(0x9c937d, 1.0));
                hits.push(([left, y, press[0] - left, k(SIGN)], PageHit::Row(ri)));
                hits.push((press, PageHit::Cell { row: ri, cell: 1, dir: 0 }));
                y += k(52.0);
                // a picked row's card lines
                for l in built.rows.iter().skip(ri + 1).take_while(|l| l.label.starts_with("  ")) {
                    if y + k(14.0) <= foot {
                        hud.text(out, font, l.label.trim_start(), tx, y, px(11.0), hex(0xb9ab93, 1.0));
                    }
                    y += k(14.0);
                }
                hud.rect(out, left, y, ww - k(44.0), 1.0, hex(0x07080b, 1.0));
                hud.rect(out, left, y + 1.0, ww - k(44.0), 1.0, hex(0x1a1a1c, 1.0));
                y += k(ROW_PITCH - 52.0);
            }
        }
        if !built.foot.is_empty() && y + k(16.0) <= foot {
            hud.text(out, font, &built.foot, left, y + k(4.0), px(11.0), hex(0xe59a8e, 1.0));
        }
        hits
    }

    /// The press under window `(x, y)` on the drawn window, the topmost first.
    pub fn hit_at(hits: &WyrdHits, x: f64, y: f64) -> Option<PageHit> {
        hits.iter().rev().find(|(r, _)| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]).map(|h| h.1)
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

    struct Fest;
    impl WyrdState for Fest {
        fn held(&self) -> Held {
            Held { cakes: Some(12), ..Held::default() }
        }
        fn worn(&self) -> Worn {
            Worn::default()
        }
        fn shut(&self) -> Option<String> {
            None
        }
        fn last_day(&self) -> String {
            "the 2nd of Evening Star".into()
        }
        fn night(&self) -> bool {
            true
        }
        fn today(&self) -> Option<Today> {
            None
        }
        fn name(&self, k: &str, key: &str) -> String {
            name(k, key)
        }
        fn card_lines(&self, _: &str) -> Vec<String> {
            Vec::new()
        }
    }

    #[test]
    fn the_plus_rows_keep_the_js_measures_and_press_through() {
        let hud = Hud::new(960.0, 600.0);
        let win = wyrd_rect(960.0, 600.0);
        assert_eq!(win, [15.0, 20.0, 930.0, 560.0]);
        let (sg, press) = row_boxes(&hud, win, 187.0);
        assert_eq!(sg, [48.0, 188.0, 44.0, 44.0]);
        assert_eq!(press, [765.0, 187.0, 148.0, 46.0]);
        let mut wy = WyrdWindow::default();
        let built = wy.build(&Fest, &crate::test_font());
        let hits = wy.draw(&mut Vec::new(), &crate::test_font(), &Fest, &built, 960.0, 600.0);
        // the first ware's rows stand 66 apart; its press asks for the ware's cakes it lacks
        let presses: Vec<[f64; 4]> =
            hits.iter().filter(|(_, h)| matches!(h, PageHit::Cell { .. })).map(|(r, _)| *r).collect();
        assert_eq!(presses[1][1] - presses[0][1], 66.0);
        let hit = WyrdWindow::hit_at(&hits, presses[0][0] + 1.0, presses[0][1] + 1.0).unwrap();
        assert_eq!(wy.press(&Fest, hit), None);
        assert!(wy.note.as_ref().is_some_and(|n| !n.1), "a press that cannot says why");
        assert_eq!(WyrdWindow::hit_at(&hits, 880.0, 60.0), Some(PageHit::Close));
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
