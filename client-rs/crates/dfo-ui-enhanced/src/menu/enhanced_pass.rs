//! Ports `src/ui/enhanced/enhancedPass.js`: the shop's Folios (`passSection`) - the season's story and its stages, the
//! Aurum its deeds found today, two folio covers that open into a spread of pages, each item with its price and its
//! press (pressed twice to spend), and the stage's challenges. The shop window (src/ui/enhanced/enhancedShop.js) is another group's;
//! this section is drawn in the area it gives.
//!
//! Departures: the law (`src/net/battlePassLaw.js`) is the app's. What each item offers comes in as `ItemState` (the JS's
//! `passItemState`, worked out by the app from the account's card); this crate only says it. The covers are drawn as
//! the kit's tiles in the folio's leather and metal (the JS draws an SVG book); an item's picture is its name. The page
//! flip animation is not drawn. The panel words (`src/ui/passText.js` PASS_PANEL_TEXT) are copied here, English only.

use crate::kit::{Look, Rect, Role};
use crate::menu::parts::{act_w, meter, press, Act, Flow, Tone, ACT_H};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// `{n, number}` in English: thousands with commas.
pub fn num(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// `PASS_PANEL_TEXT`, the words this section says.
pub mod words {
    use super::num;
    pub const HOW: &str =
        "Spend Aurum on any item of an open page. Each page opens once you spend enough in its folio. The folios never close.";
    pub const FREE_LINE: &str = "Every registered account can buy from it.";
    pub const PREMIUM_LINE: &str = "Unlock it once with Aurum, then buy its items. It never expires.";
    pub const PREMIUM_OPEN: &str = "Unlocked. It is yours for good.";
    pub const FREE: &str = "Free";
    pub const UNLOCKED: &str = "Unlocked";
    pub const LOCKED: &str = "Locked";
    pub const OPEN: &str = "Open";
    pub const BACK: &str = "Back";
    pub const FOUND_LINE: &str = "Deeds find Aurum each day, up to a limit. Challenges pay their Aurum beside it.";
    pub const PAGE_FOLIO: &str = "Unlock this folio to open this page.";
    pub const BUY: &str = "Buy";
    pub const CONFIRM: &str = "Confirm";
    pub const BUYING: &str = "Buying...";
    pub const UNLOCKING: &str = "Unlocking...";
    pub const OWNED: &str = "Owned";
    pub const GET_AURUM: &str = "Get Aurum";
    pub const SIGN_IN: &str = "Sign in with a username to buy from the Folios.";
    pub const GUEST: &str = "A guest account cannot buy. Add a username from your profile first.";
    pub const READING: &str = "Reading your account...";
    pub const CLOSED: &str = "The Folios are not open yet.";
    pub const ITEM_CLOSED: &str = "Not on sale yet";
    pub const ITEM_GUEST: &str = "Needs a username";
    pub const ITEM_OUT: &str = "Sign in to buy";
    pub const CHALLENGES: &str = "This stage's challenges";
    pub const OVER: &str = "The season is over, and its challenges with it. Its folios stay open.";
    pub fn holds(n: i64) -> String {
        if n == 1 {
            "1 item".into()
        } else {
            format!("{n} items")
        }
    }
    pub fn owned(n: i64, m: i64) -> String {
        format!("{n} of {m} owned")
    }
    pub fn page(n: &str) -> String {
        format!("Page {n}")
    }
    pub fn page_locked(n: i64) -> String {
        format!("Spend {} more Aurum in this folio to open this page.", num(n))
    }
    pub fn spent(n: i64) -> String {
        format!("{} Aurum spent", num(n))
    }
    pub fn found(n: i64, max: i64) -> String {
        format!("Aurum found today: {} of {}", num(n), num(max))
    }
    pub fn unlock(n: i64) -> String {
        format!("Unlock for {} Aurum", num(n))
    }
    pub fn unlock_confirm(n: i64) -> String {
        format!("Confirm: {} Aurum", num(n))
    }
    pub fn price(n: i64) -> String {
        format!("{} Aurum", num(n))
    }
    pub fn short(n: i64) -> String {
        format!("You need {} more Aurum", num(n))
    }
    pub fn soon(day: &str) -> String {
        format!("The Folios open on {day}.")
    }
    pub fn item_soon(day: &str) -> String {
        format!("Opens {day}")
    }
    pub fn stage_until(day: &str) -> String {
        format!("Until {day}")
    }
    pub fn stage_ended(day: &str) -> String {
        format!("Ended {day}")
    }
    pub fn challenge_pay(n: i64) -> String {
        format!("+{} Aurum", num(n))
    }
}

/// `PASS_TRACKS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track {
    Free,
    Premium,
}

/// Why nobody can buy here (`passCannot`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cannot {
    Reading,
    Out,
    Guest,
    Closed,
}

/// The flow's facts `passCannot` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FlowFacts {
    pub loading: bool,
    pub signed_in: bool,
    pub handle: bool,
    pub pass_open: bool,
    pub aurum_open: bool,
}

/// `passCannot`.
pub fn pass_cannot(f: Option<FlowFacts>) -> Option<Cannot> {
    let Some(f) = f else { return Some(Cannot::Reading) };
    if f.loading {
        return Some(Cannot::Reading);
    }
    if !f.signed_in {
        return Some(Cannot::Out);
    }
    if !f.handle {
        return Some(Cannot::Guest);
    }
    if !f.pass_open || !f.aurum_open {
        return Some(Cannot::Closed);
    }
    None
}

/// `passLandingPage`: the first page with an item still to buy, else the first.
pub fn pass_landing_page(pages: &[Vec<String>], bought: &[String]) -> usize {
    pages.iter().position(|p| p.iter().any(|g| !bought.contains(g))).unwrap_or(0)
}

/// What an item (or the Gilded Folio's unlock) offers (`passItemState` / `passUnlockState`).
#[derive(Debug, Clone, PartialEq)]
pub enum ItemState {
    Held,
    Afford {
        price: i64,
    },
    Short {
        price: i64,
        need: i64,
    },
    /// Its page shut: `need` more spent in its folio opens it.
    Panel {
        need: i64,
    },
    /// The Gilded Folio not unlocked.
    Track,
    /// The season's folios not open yet, until the day said.
    Soon {
        day: String,
    },
    Cannot(Cannot),
}

impl ItemState {
    /// The words beside the press (`reasonOf` and the item's own line).
    pub fn words(&self) -> String {
        match self {
            ItemState::Held => words::OWNED.into(),
            ItemState::Short { need, .. } => words::short(*need),
            ItemState::Soon { day } => words::item_soon(day),
            ItemState::Cannot(Cannot::Closed) => words::ITEM_CLOSED.into(),
            ItemState::Cannot(Cannot::Guest) => words::ITEM_GUEST.into(),
            ItemState::Cannot(Cannot::Out) => words::ITEM_OUT.into(),
            ItemState::Panel { .. } | ItemState::Track => words::LOCKED.into(),
            _ => String::new(),
        }
    }
}

/// When a stage runs, from now.
#[derive(Debug, Clone, PartialEq)]
pub enum StageWhen {
    Done(String),
    Open(String),
    Soon(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassStage {
    pub numeral: String,
    pub name: String,
    pub when: StageWhen,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FolioCover {
    pub track: Track,
    pub name: String,
    pub items: i64,
    pub owned: i64,
    /// The Gilded Folio's unlock, until it is unlocked.
    pub unlock: Option<ItemState>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassItem {
    pub grant: String,
    pub name: String,
    pub kind: String,
    pub state: ItemState,
    pub worn: bool,
    /// A look (shown or hidden) rather than a piece worn.
    pub look: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassPage {
    pub numeral: String,
    /// `None` open; `Some(None)` shut until the folio is unlocked; `Some(Some(n))` until `n` more is spent.
    pub lock: Option<Option<i64>>,
    pub owned: Option<(i64, i64)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spread {
    pub track: Track,
    pub name: String,
    pub premium: bool,
    pub spent: Option<i64>,
    pub pages: Vec<PassPage>,
    pub page: usize,
    pub items: Vec<PassItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Challenge {
    pub what: String,
    pub n: i64,
    pub of: i64,
    pub aurum: i64,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PassData {
    pub season_name: String,
    pub season_look: String,
    pub stages: Vec<PassStage>,
    pub found: Option<(i64, i64)>,
    pub cannot: Option<Cannot>,
    /// The day the folios open, while they have not.
    pub soon: Option<String>,
    pub note: Option<String>,
    pub covers: Vec<FolioCover>,
    pub spread: Option<Spread>,
    pub challenges: Vec<Challenge>,
    pub over: bool,
    pub can_get_aurum: bool,
    /// The spend whose second press is waiting, and the one whose answer is out.
    pub armed: Option<String>,
    pub going: Option<String>,
    pub scroll: f64,
}

/// The unlock's spend id (the grant ids are the items').
pub const UNLOCK_ID: &str = "unlock";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PassRequest {
    OpenFolio(Track),
    Back,
    Page(usize),
    /// A spend's press: the first arms it, the second sends it (the app keeps which is armed).
    Spend(String),
    GetAurum,
    Wear(String),
}

/// Who-line under the head.
pub fn who_text(d: &PassData) -> String {
    match d.cannot {
        Some(Cannot::Reading) => words::READING.into(),
        Some(Cannot::Out) => words::SIGN_IN.into(),
        Some(Cannot::Guest) => words::GUEST.into(),
        Some(Cannot::Closed) => words::CLOSED.into(),
        None => d.soon.as_deref().map(words::soon).unwrap_or_default(),
    }
}

fn spend_act(d: &PassData, id: &str, w: [String; 3]) -> Act<PassRequest> {
    let going = d.going.as_deref() == Some(id);
    let armed = d.armed.as_deref() == Some(id);
    let [rest, confirm, busy] = w;
    let label = if going {
        busy
    } else if armed {
        confirm
    } else {
        rest
    };
    Act::primary(label, PassRequest::Spend(id.to_string())).on(armed).disabled(going)
}

/// The press an item offers, or none.
fn item_act(d: &PassData, it: &PassItem) -> Option<Act<PassRequest>> {
    match &it.state {
        // the shop's own wear words (src/ui/enhanced/enhancedShop.js actFor): a look Hide/Show, anything else Take off/Wear
        ItemState::Held => {
            let w = match (it.look, it.worn) {
                (true, true) => "Hide",
                (true, false) => "Show",
                (false, true) => "Take off",
                (false, false) => "Wear",
            };
            Some(Act::new(w, PassRequest::Wear(it.grant.clone())).on(it.worn))
        }
        ItemState::Afford { .. } => {
            Some(spend_act(d, &it.grant, [words::BUY.into(), words::CONFIRM.into(), words::BUYING.into()]))
        }
        ItemState::Short { .. } if d.can_get_aurum => Some(Act::new(words::GET_AURUM, PassRequest::GetAurum)),
        _ => None,
    }
}

/// The section in `area`.
pub fn sheet(v: &View, area: Rect, d: &PassData) -> Sheet<PassRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let mut f = Flow::new(area, d.scroll);
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    f.para(&mut s, v, &d.season_name, Face::Title, k.brass());
    f.para(&mut s, v, &d.season_look, Face::Small, k.dim());
    f.gap(8.0);
    // the stages, a chip each
    if !d.stages.is_empty() {
        if let Some(r) = f.take(lb + ls + 14.0, 10.0) {
            for (st, cell) in d.stages.iter().zip(r.columns(d.stages.len(), 6.0)) {
                let (when, on) = match &st.when {
                    StageWhen::Done(day) => (words::stage_ended(day), false),
                    StageWhen::Open(day) => (words::stage_until(day), true),
                    StageWhen::Soon(day) => (words::item_soon(day), false),
                };
                s.boxed(cell, Role::Chip, Look::on(on));
                let ink = if on { k.brass() } else { k.dim() };
                s.text(cell.x + 8.0, cell.y + 6.0, format!("{} {}", st.numeral, st.name), Face::Body, ink, Align::Left);
                s.text(cell.x + 8.0, cell.y + 8.0 + lb, when, Face::Small, k.dim(), Align::Left);
            }
        }
    }
    f.para(&mut s, v, words::HOW, Face::Small, k.dim());
    f.gap(8.0);
    if let Some((n, max)) = d.found {
        f.para(&mut s, v, &words::found(n, max), Face::Body, k.body());
        if let Some(r) = f.take(10.0, 6.0) {
            meter(&mut s, r, n as f64, max as f64, Tone::Gold.rgba());
        }
        f.para(&mut s, v, words::FOUND_LINE, Face::Small, k.dim());
    }
    let who = who_text(d);
    if !who.is_empty() {
        f.gap(6.0);
        f.para(&mut s, v, &who, Face::Small, k.tinted(c("#e8a49c")));
    }
    if let Some(n) = &d.note {
        f.para(&mut s, v, n, Face::Small, k.brass());
    }
    f.gap(12.0);
    match &d.spread {
        None => covers(&mut s, v, &mut f, d),
        Some(sp) => spread(&mut s, v, &mut f, d, sp),
    }
    // the stage's challenges
    f.gap(14.0);
    f.para(&mut s, v, &words::CHALLENGES.to_uppercase(), Face::Small, k.brass());
    for ch in &d.challenges {
        if let Some(r) = f.take(lb + 18.0, 4.0) {
            let pay = words::challenge_pay(ch.aurum);
            let count = format!("{} / {}", num(ch.n), num(ch.of));
            let pw = v.measure.width(Face::Small, &pay) + 12.0;
            let cw = v.measure.width(Face::Small, &count) + 12.0;
            let ink = if ch.done { k.dim() } else { k.body() };
            s.text(r.x, r.y, ch.what.clone(), Face::Body, ink, Align::Left);
            let bar = Rect::new(r.x, r.y + lb + 4.0, (r.w - pw - cw).max(40.0), 8.0);
            meter(
                &mut s,
                bar,
                ch.n as f64,
                ch.of as f64,
                if ch.done { Tone::Verdigris.rgba() } else { Tone::Gold.rgba() },
            );
            s.text(bar.right() + 8.0, r.y + lb, count, Face::Small, k.dim(), Align::Left);
            s.text(r.right(), r.y + lb, pay, Face::Small, k.brass(), Align::Right);
        }
    }
    if d.over {
        f.para(&mut s, v, words::OVER, Face::Small, k.dim());
    }
    s
}

fn folio_ink(t: Track) -> (&'static str, &'static str) {
    match t {
        Track::Free => ("#5a3818", "#c8954a"),
        Track::Premium => ("#4a1838", "#e8b84a"),
    }
}

fn covers(s: &mut Sheet<PassRequest>, v: &View, f: &mut Flow, d: &PassData) {
    let k = v.kit();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    let h = 120.0 + lb + 3.0 * ls + 20.0;
    let Some(row) = f.take(h, 10.0) else { return };
    for (cv, cell) in d.covers.iter().zip(row.columns(d.covers.len().max(1), 12.0)) {
        let (hide, metal) = folio_ink(cv.track);
        let look = v.look_at(cell);
        s.boxed(cell, Role::Tile, look);
        let book = Rect::new(cell.x + 12.0, cell.y + 12.0, 90.0_f64.min(cell.w / 3.0), 120.0);
        s.fill(book, c(hide));
        s.fill(book.inset(8.0), c(hide));
        let side = book.inset(6.0);
        s.fill(Rect::new(side.x, side.y, side.w, 2.0), c(metal));
        s.fill(Rect::new(side.x, side.bottom() - 2.0, side.w, 2.0), c(metal));
        s.fill(Rect::new(side.x, side.y, 2.0, side.h), c(metal));
        s.fill(Rect::new(side.right() - 2.0, side.y, 2.0, side.h), c(metal));
        s.fill(book.centre(28.0, 28.0).shift(0.0, -14.0), c(metal));
        let tx = book.right() + 14.0;
        let mut y = cell.y + 14.0;
        s.text(tx, y, cv.name.clone(), Face::Body, k.brass(), Align::Left);
        y += lb + 2.0;
        s.text(tx, y, words::holds(cv.items), Face::Small, k.dim(), Align::Left);
        y += ls;
        s.text(tx, y, words::owned(cv.owned, cv.items), Face::Small, k.dim(), Align::Left);
        y += ls;
        let state = match (cv.track, &cv.unlock) {
            (Track::Free, _) => words::FREE,
            (_, Some(_)) => words::LOCKED,
            _ => words::UNLOCKED,
        };
        s.text(tx, y, state, Face::Small, k.body(), Align::Left);
        s.text(tx, cell.bottom() - 12.0 - ls, words::OPEN.to_uppercase(), Face::Small, k.gold(), Align::Left);
        s.hit(Rect::new(cell.x, cell.y, cell.w, cell.h), PassRequest::OpenFolio(cv.track));
        // the Gilded Folio's unlock, under its cover
        if let Some(st) = &cv.unlock {
            let id = UNLOCK_ID;
            let act = match st {
                ItemState::Afford { price } => Some(spend_act(
                    d,
                    id,
                    [words::unlock(*price), words::unlock_confirm(*price), words::UNLOCKING.into()],
                )),
                ItemState::Short { .. } if d.can_get_aurum => Some(Act::new(words::GET_AURUM, PassRequest::GetAurum)),
                _ => None,
            };
            let line = st.words();
            let ux = tx;
            let uy = cell.bottom() - 12.0 - ls - ACT_H - 8.0;
            if let Some(a) = act {
                let w = act_w(v, &a.label).min(cell.right() - ux - 12.0);
                press(s, v, Rect::new(ux, uy, w, ACT_H), &a);
            } else if !line.is_empty() {
                s.text(ux, uy + 10.0, line, Face::Small, k.dim(), Align::Left);
            }
        }
    }
}

fn spread(s: &mut Sheet<PassRequest>, v: &View, f: &mut Flow, d: &PassData, sp: &Spread) {
    let k = v.kit();
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    if let Some(r) = f.take(ACT_H, 8.0) {
        let back = Act::new(words::BACK, PassRequest::Back);
        let bw = act_w(v, words::BACK);
        press(s, v, Rect::new(r.x, r.y, bw, ACT_H), &back);
        s.text(r.x + bw + 14.0, r.y + (ACT_H - lb) / 2.0, sp.name.clone(), Face::Body, k.brass(), Align::Left);
        if let Some(n) = sp.spent.filter(|_| sp.track == Track::Free || sp.premium) {
            s.text(r.right(), r.y + (ACT_H - ls) / 2.0, words::spent(n), Face::Small, k.dim(), Align::Right);
        }
    }
    let line = match sp.track {
        Track::Free => words::FREE_LINE,
        Track::Premium if sp.premium => words::PREMIUM_OPEN,
        Track::Premium => words::PREMIUM_LINE,
    };
    f.para(s, v, line, Face::Small, k.dim());
    f.gap(8.0);
    // the page tabs, with the turns either side
    if let Some(r) = f.take(ACT_H, 8.0) {
        let n = sp.pages.len();
        let prev = Act::new("<", PassRequest::Page(sp.page.saturating_sub(1))).disabled(sp.page == 0);
        let next = Act::new(">", PassRequest::Page((sp.page + 1).min(n.saturating_sub(1)))).disabled(sp.page + 1 >= n);
        press(s, v, Rect::new(r.x, r.y, ACT_H, ACT_H), &prev);
        press(s, v, Rect::new(r.right() - ACT_H, r.y, ACT_H, ACT_H), &next);
        let tabs = Rect::new(r.x + ACT_H + 8.0, r.y, r.w - 2.0 * ACT_H - 16.0, ACT_H);
        let narrow = tabs.w / n.max(1) as f64 <= 90.0;
        for (i, (p, cell)) in sp.pages.iter().zip(tabs.columns(n.max(1), 4.0)).enumerate() {
            let word = if narrow { p.numeral.clone() } else { words::page(&p.numeral) };
            s.button(v, cell, &word, Role::Tab, Look { on: i == sp.page, ..Look::REST }, PassRequest::Page(i));
            if p.lock.is_some() {
                s.fill(Rect::new(cell.right() - 10.0, cell.y + 4.0, 6.0, 6.0), c(crate::tones::tokens::DIM));
            }
        }
    }
    let Some(page) = sp.pages.get(sp.page) else { return };
    let state = match (&page.lock, page.owned) {
        (Some(None), _) => words::PAGE_FOLIO.to_string(),
        (Some(Some(n)), _) => words::page_locked(*n),
        (None, Some((n, m))) => words::owned(n, m),
        (None, None) => String::new(),
    };
    if let Some(r) = f.take(ls, 8.0) {
        s.text(r.x, r.y, words::page(&page.numeral).to_uppercase(), Face::Small, k.brass(), Align::Left);
        s.text(r.right(), r.y, state, Face::Small, k.dim(), Align::Right);
    }
    // the items, a grid of cards
    let cols = ((f.area.w + 12.0) / 200.0).floor().clamp(1.0, 4.0) as usize;
    let card_h = 64.0 + 16.0 + lb + ls + ACT_H + 28.0;
    for chunk in sp.items.chunks(cols) {
        let Some(row) = f.take(card_h, 12.0) else { continue };
        for (it, cell) in chunk.iter().zip(row.columns(cols, 12.0)) {
            s.boxed(cell, Role::Panel, Look { on: it.state == ItemState::Held, ..Look::REST });
            let pic = Rect::new(cell.x + (cell.w - 64.0) / 2.0, cell.y + 10.0, 64.0, 64.0);
            s.boxed(pic, Role::Well, Look::REST);
            if it.state == ItemState::Held {
                s.text(pic.right() - 6.0, pic.y + 4.0, "v", Face::Body, k.tinted(c("#9fe8b4")), Align::Right);
            }
            let mut y = pic.bottom() + 8.0;
            s.text(
                cell.x + cell.w / 2.0,
                y,
                crate::menu::parts::clip(v, Face::Body, &it.name, cell.w - 12.0),
                Face::Body,
                k.body(),
                Align::Centre,
            );
            y += lb;
            s.text(cell.x + cell.w / 2.0, y, it.kind.clone(), Face::Small, k.dim(), Align::Centre);
            y += ls + 6.0;
            let price = match &it.state {
                ItemState::Afford { price } | ItemState::Short { price, .. } => Some(*price),
                _ => None,
            };
            let act = item_act(d, it);
            match act {
                Some(a) => press(s, v, Rect::new(cell.x + 8.0, y, cell.w - 16.0, ACT_H), &a),
                None => s.text(cell.x + cell.w / 2.0, y + 10.0, it.state.words(), Face::Small, k.dim(), Align::Centre),
            }
            if let Some(p) = price {
                s.text(
                    cell.x + cell.w / 2.0,
                    cell.bottom() - 8.0 - ls,
                    words::price(p),
                    Face::Small,
                    k.brass(),
                    Align::Centre,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    fn sample(open: bool) -> PassData {
        PassData {
            season_name: "Season of Gears".into(),
            season_look: "Brass and steam.".into(),
            stages: vec![
                PassStage { numeral: "I".into(), name: "Spark".into(), when: StageWhen::Done("1 Nov".into()) },
                PassStage { numeral: "II".into(), name: "Gear".into(), when: StageWhen::Open("30 Nov".into()) },
            ],
            found: Some((40, 120)),
            cannot: None,
            soon: None,
            note: None,
            covers: vec![
                FolioCover { track: Track::Free, name: "The Brass Folio".into(), items: 12, owned: 3, unlock: None },
                FolioCover {
                    track: Track::Premium,
                    name: "The Gilded Folio".into(),
                    items: 12,
                    owned: 0,
                    unlock: Some(ItemState::Afford { price: 1200 }),
                },
            ],
            spread: open.then(|| Spread {
                track: Track::Free,
                name: "The Brass Folio".into(),
                premium: false,
                spent: Some(300),
                pages: vec![
                    PassPage { numeral: "I".into(), lock: None, owned: Some((1, 3)) },
                    PassPage { numeral: "II".into(), lock: Some(Some(200)), owned: None },
                ],
                page: 0,
                items: vec![
                    PassItem {
                        grant: "a".into(),
                        name: "Cog".into(),
                        kind: "Glyph".into(),
                        state: ItemState::Held,
                        worn: true,
                        look: false,
                    },
                    PassItem {
                        grant: "b".into(),
                        name: "Gear".into(),
                        kind: "Title".into(),
                        state: ItemState::Afford { price: 100 },
                        worn: false,
                        look: false,
                    },
                ],
            }),
            challenges: vec![Challenge { what: "Win duels".into(), n: 2, of: 5, aurum: 30, done: false }],
            over: false,
            can_get_aurum: true,
            armed: Some("b".into()),
            going: None,
            scroll: 0.0,
        }
    }

    #[test]
    fn helpers_match_the_js() {
        assert_eq!(num(1200), "1,200");
        assert_eq!(num(999), "999");
        assert_eq!(num(1_234_567), "1,234,567");
        let ok = FlowFacts { loading: false, signed_in: true, handle: true, pass_open: true, aurum_open: true };
        assert_eq!(pass_cannot(Some(ok)), None);
        assert_eq!(pass_cannot(None), Some(Cannot::Reading));
        assert_eq!(pass_cannot(Some(FlowFacts { aurum_open: false, ..ok })), Some(Cannot::Closed));
        assert_eq!(pass_cannot(Some(FlowFacts { handle: false, ..ok })), Some(Cannot::Guest));
        let pages = vec![vec!["a".to_string()], vec!["b".to_string(), "c".to_string()]];
        assert_eq!(pass_landing_page(&pages, &["a".into()]), 1);
        assert_eq!(pass_landing_page(&pages, &["a".into(), "b".into(), "c".into()]), 0);
    }

    #[test]
    fn covers_open_and_an_armed_buy_confirms() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let area = Rect::new(20.0, 20.0, 900.0, 2000.0);
        let s = sheet(&v, area, &sample(false));
        let reqs: Vec<_> = s.hits().into_iter().map(|(_, q)| q).collect();
        assert!(reqs.contains(&PassRequest::OpenFolio(Track::Premium)));
        assert!(reqs.contains(&PassRequest::Spend(UNLOCK_ID.into())));
        let s = sheet(&v, area, &sample(true));
        assert!(s.words().contains(&"Confirm"));
        let reqs: Vec<_> = s.hits().into_iter().map(|(_, q)| q).collect();
        assert!(reqs.contains(&PassRequest::Spend("b".into())));
        assert!(reqs.contains(&PassRequest::Wear("a".into())));
        assert!(!reqs.contains(&PassRequest::Page(0)) || reqs.contains(&PassRequest::Page(1)));
    }
}
