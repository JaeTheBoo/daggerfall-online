//! The Work tab's guild writs, guild contracts and commissions (src/ui/workTab.js createWorkTab), drawn with the
//! classic [`page`](dfo_ui::page) kit over [`work_cards`] (pkg-panels-trade), with its three forms (writForm,
//! contractForm, commissionForm). It opens from the Notice Board's Work tab; it reads the writs' list as it opens
//! (writBook.js list) and each act is an intent (screen `guildwork`, dfo-net ui/inbound_trade.rs work_route). Offline
//! a sample list stands in.

use dfo_intent::Player;
use dfo_ui::image::UiImage;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row};
use dfo_ui::{Quads, TexId};
use serde_json::{json, Value};

use super::trade_rules::work::{work_cards, work_forms, WorkPress, WorkSide, WORK_ARM_MS};
use super::{ask, Feed, Out, PCtx, PEv, Panel, PanelId};

/// src/net/writLaw.js CONTRACT_PAY_MAX, CONTRACT_DEEDS_MAX.
pub const CONTRACT_PAY_MAX: i64 = 50;
pub const CONTRACT_DEEDS_MAX: i64 = 500;
/// src/net/writLaw.js WRIT_UNITS_MAX (STORES_MAX).
pub const WRIT_UNITS_MAX: i64 = 9999;
/// src/net/writLaw.js COMMISSION_QUALITY's names.
const QUALITIES: [&str; 5] = ["Crude", "Standard", "Fine", "Superior", "Masterwork"];

/// What the Work tab's guild cards read beyond their own state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkFeed {
    /// The writs' list `data`, and how many lists were heard.
    pub data: Option<Value>,
    pub heard: u64,
    /// The last act's answer and how many were heard.
    pub said: Option<Value>,
    pub said_n: u64,
    /// The Stores' count of each material (`held`).
    pub held: Vec<(String, i64)>,
    pub region_names: Vec<String>,
    pub now_s: f64,
    /// The pack's pieces (the entity's `items`), for a commission's fill picker.
    pub pack: Vec<Value>,
}

/// The offline sample: one guild writ, one contract, one commission naming me.
pub fn sample() -> WorkFeed {
    WorkFeed {
        data: Some(json!({"writsOpen": true, "guild": {"id": "g1", "rank": 0, "mayPost": true, "marks": 5000},
            "contractPost": true,
            "guildWrits": [{"id": "w1", "state": "open", "material": "ore:iron", "left": 50, "units": 80, "pay": 3,
                "room": 20, "expiresAt": 90000, "guild": {"id": "g2", "name": "Smiths", "tag": "SM"}}],
            "contracts": [{"id": "k1", "state": "open", "pay": 20, "left": 4, "deeds": 5, "region": 17,
                "guild": {"id": "g2", "name": "Smiths"}}],
            "commissions": [{"id": "c1", "state": "open", "forMe": true, "recipe": "longsword", "quality": 2, "pay": 300}]})),
        heard: 1,
        said: None,
        said_n: 0,
        held: vec![("ore:iron".into(), 12)],
        region_names: vec![],
        now_s: 0.0,
        pack: vec![json!({"name": "Fine Longsword", "recipe": "longsword", "quality": 2, "provenance": "p1"})],
    }
}

pub fn make(id: PanelId, _f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    (id == PanelId::GuildWork).then(|| Box::new(Work::default()) as Box<dyn Panel>)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Writ,
    Contract,
    Commission,
}

/// A form's field the caller's text entry fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Material,
    Units,
    Pay,
    Deeds,
    Crafter,
    Recipe,
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Open(Form),
    Back,
    Press(WorkPress),
    Edit(Field),
    Quality,
    Post,
    Retry,
    /// A piece picked to fill the commission: (commission, provenance, wear).
    FillWith(String, String, i64),
}

/// src/scenes/marketPiecesHost.js commissionPieces: the pack's pieces that answer commission `c` (writLaw.js
/// commissionFilledBy over the piece's recipe and quality, worn whole), in the poster's named order (`eligible`), else
/// the least quality first: (name, provenance, quality, wear).
// shortcut: smithItems.js pieceOfRecipe falls back to the minted shape (group, template, material) for a piece that
// keeps no `recipe`; only the piece's own `recipe` is read. Equipped, locked or bound pieces are not told apart (the
// JS's `blocked` line). Upgrade with the smith mint on the client.
pub fn fill_pieces(pack: &[Value], c: &Value) -> Vec<(String, String, Option<i64>, i64)> {
    let named: Option<Vec<&str>> = c
        .get("eligible")
        .and_then(Value::as_array)
        .map(|l| l.iter().filter_map(|e| e.get("provenance").and_then(Value::as_str)).collect());
    let wear = |it: &Value| {
        // marketLaw.js wearOf: per mille of the piece's condition, whole (WEAR_WHOLE) with no condition
        let max = it.get("maxCondition").and_then(Value::as_f64).unwrap_or(0.0);
        if max <= 0.0 {
            return 1000;
        }
        let cur = it.get("currentCondition").and_then(Value::as_f64).unwrap_or(0.0).max(0.0);
        ((cur / max).min(1.0) * 1000.0).floor() as i64
    };
    let mut out: Vec<(String, String, Option<i64>, i64)> = pack
        .iter()
        .filter_map(|it| {
            let prov = it.get("provenance").and_then(Value::as_str)?;
            if named.as_ref().is_some_and(|n| !n.contains(&prov)) {
                return None;
            }
            let piece = json!({ "recipe": it.get("recipe"), "quality": it.get("quality") });
            let w = wear(it);
            (dfo_rulesk::commission::commission_filled_by(c, Some(&piece)) && w == 1000).then(|| {
                let name = super::trade_rules::names::piece_name(it);
                (name, prov.to_string(), it.get("quality").and_then(Value::as_i64), w)
            })
        })
        .collect();
    match &named {
        Some(n) => out.sort_by_key(|p| n.iter().position(|x| *x == p.1)),
        None => out.sort_by_key(|p| p.2.unwrap_or(0)),
    }
    out
}

fn commission_of<'a>(fd: &'a WorkFeed, id: &str) -> Option<&'a Value> {
    fd.data
        .as_ref()?
        .get("commissions")?
        .as_array()?
        .iter()
        .find(|x| x.get("id").and_then(Value::as_str) == Some(id))
}

/// workTab.js fresh(): the forms' drafts.
#[derive(Debug, Clone, PartialEq)]
struct Drafts {
    material: String,
    units: i64,
    pay: i64,
    c_pay: i64,
    deeds: i64,
    crafter: String,
    recipe: String,
    quality: usize,
    m_pay: i64,
}

impl Default for Drafts {
    fn default() -> Self {
        Drafts {
            material: "log:oak".into(),
            units: 100,
            pay: 1,
            c_pay: 20,
            deeds: 10,
            crafter: String::new(),
            recipe: String::new(),
            quality: 2,
            m_pay: 100,
        }
    }
}

#[derive(Default)]
struct Work {
    page: Page,
    form: Option<Form>,
    d: Drafts,
    /// A delivery's units typed, by writ (workTab.js `st.supply`).
    supply: Vec<(String, i64)>,
    /// The Decline pressed once: (commission, when ms) (workTab.js `st.arm`).
    arm: Option<(String, f64)>,
    asked: bool,
    said_seen: u64,
    word: Option<String>,
    editing: Option<Field>,
    /// The fill picker open on a commission (workTab.js fillNodes' select).
    picking: Option<String>,
}

fn int_of(text: &str, lo: i64, hi: i64, was: i64) -> i64 {
    text.trim().parse::<i64>().map_or(was, |n| n.clamp(lo, hi))
}

impl Work {
    fn cards_rows(&self, fd: &WorkFeed, now_ms: f64, push: &mut impl FnMut(Row, Act)) {
        let Some(data) = &fd.data else {
            push(Row::note("Reading the writs..."), Act::None);
            return;
        };
        let held = |m: &str| fd.held.iter().find(|(k, _)| k == m).map_or(0, |(_, n)| *n);
        // countName and the recipe's name: the catalogue's (profItems.js materialCountLabel, recipeLaw.js RECIPES)
        let count = |m: &str, n: f64| super::trade_rules::names::material_count_name(m, n);
        let region = |r: f64| fd.region_names.get(r as usize).cloned().unwrap_or_else(|| "a region".into());
        let recipe = |r: &str| super::trade_rules::names::recipe_name(r);
        let pieces = |c: &Value| fill_pieces(&fd.pack, c).len();
        let side = WorkSide {
            held: &held,
            count_name: &count,
            region_name_of: &region,
            recipe_name: &recipe,
            pieces_for: &pieces,
            now_s: fd.now_s,
            armed: self.arm.as_ref().map(|(id, at)| (id.as_str(), *at)),
            now_ms,
        };
        for f in work_forms(data) {
            let form = match f {
                "Post a guild writ" => Form::Writ,
                "Post a guild contract" => Form::Contract,
                _ => Form::Commission,
            };
            push(Row::plain(f, vec![Cell::Button { label: "Open".into(), enabled: true }]), Act::Open(form));
        }
        let cards = work_cards(data, &side);
        if cards.is_empty() {
            push(Row::note("No guild writs, contracts or commissions in this region."), Act::None);
        }
        for c in cards {
            push(Row::title(c.title.clone()), Act::None);
            push(Row::plain(c.need.clone(), vec![]), Act::None);
            push(Row::note(format!("{} - {}", c.pay_line, c.left)), Act::None);
            if !c.note.is_empty() {
                push(Row::note(c.note.clone()), Act::None);
            }
            for p in c.presses {
                let label = match &p {
                    WorkPress::Deliver { id, most } => {
                        let n = self.supply.iter().find(|(w, _)| w == id).map_or(*most, |(_, n)| *n.min(most));
                        format!("Deliver {n}")
                    }
                    WorkPress::Withdraw { .. } | WorkPress::WithdrawContract { .. } | WorkPress::Cancel { .. } => {
                        "Withdraw".into()
                    }
                    WorkPress::Fill { .. } => "Fill".into(),
                    WorkPress::Decline { armed: true, .. } => "Decline - press again".into(),
                    WorkPress::Decline { .. } => "Decline".into(),
                };
                push(Row::plain(String::new(), vec![Cell::Button { label, enabled: true }]), Act::Press(p));
            }
        }
    }

    fn form_rows(&self, f: Form, push: &mut impl FnMut(Row, Act)) {
        let edit = |l: String, field: Field| {
            (Row::plain(l, vec![Cell::Button { label: "Edit".into(), enabled: true }]), Act::Edit(field))
        };
        let d = &self.d;
        push(Row::plain("Back to the work", vec![Cell::Button { label: "Back".into(), enabled: true }]), Act::Back);
        let rows = match f {
            Form::Writ => {
                push(Row::title("Post a guild writ"), Act::None);
                vec![
                    edit(format!("Material: {}", d.material), Field::Material),
                    edit(format!("Units: {}", d.units), Field::Units),
                    edit(format!("Pay a unit: {}", d.pay), Field::Pay),
                ]
            }
            Form::Contract => {
                push(Row::title("Post a guild contract"), Act::None);
                vec![
                    edit(format!("Pay a defender: {} (1 to {CONTRACT_PAY_MAX})", d.c_pay), Field::Pay),
                    edit(format!("Defenders: {} (1 to {CONTRACT_DEEDS_MAX})", d.deeds), Field::Deeds),
                ]
            }
            Form::Commission => {
                push(Row::title("Commission a piece"), Act::None);
                let who = if d.crafter.is_empty() { "the crafter's name".to_string() } else { d.crafter.clone() };
                vec![
                    edit(format!("Crafter: {who}"), Field::Crafter),
                    edit(format!("Recipe: {}", d.recipe), Field::Recipe),
                    (Row::plain("Quality", vec![Cell::Step(QUALITIES[d.quality].into())]), Act::Quality),
                    edit(format!("Pay: {}", d.m_pay), Field::Pay),
                ]
            }
        };
        for (r, a) in rows {
            push(r, a);
        }
        let ready = f != Form::Commission || (!d.crafter.trim().is_empty() && !d.recipe.is_empty());
        let label = if f == Form::Commission { "Commission" } else { "Post" };
        push(Row::plain(String::new(), vec![Cell::Button { label: label.into(), enabled: ready }]), Act::Post);
    }

    fn view(&self, fd: &WorkFeed, now_ms: f64) -> (PageView, Vec<Act>) {
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        match (&self.picking, self.form) {
            (Some(id), _) => Self::picker_rows(fd, id, &mut push),
            (None, Some(f)) => self.form_rows(f, &mut push),
            (None, None) => self.cards_rows(fd, now_ms, &mut push),
        }
        if fd.data.is_none() && self.asked {
            push(
                Row::plain(String::new(), vec![Cell::Button { label: "Try again".into(), enabled: true }]),
                Act::Retry,
            );
        }
        let foot = self.word.clone().unwrap_or_default();
        (PageView { title: "Guild work".into(), tabs: vec![], tab: 0, rows, foot }, acts)
    }

    /// workTab.js fillNodes: the pieces that answer it, each `name (quality)`, picked to Fill; or why none.
    fn picker_rows(fd: &WorkFeed, id: &str, push: &mut impl FnMut(Row, Act)) {
        let c = commission_of(fd, id).cloned().unwrap_or(Value::Null);
        let poster = c.get("poster").and_then(Value::as_str);
        push(
            Row::title(match poster {
                Some(p) => format!("The piece to fill {p}{} commission with", if p.ends_with('s') { "'" } else { "'s" }),
                None => "The piece to fill its poster's commission with".into(),
            }),
            Act::None,
        );
        let list = fill_pieces(&fd.pack, &c);
        if list.is_empty() {
            push(Row::note("You carry no unworn piece you made for it."), Act::None);
        }
        for (name, prov, q, wear) in list {
            let label = match q.and_then(|q| QUALITIES.get(q as usize)) {
                Some(qn) => format!("{name} ({qn})"),
                None => name,
            };
            push(
                Row::plain(label, vec![Cell::Button { label: "Fill".into(), enabled: true }]),
                Act::FillWith(id.to_string(), prov, wear),
            );
        }
        push(Row::plain(String::new(), vec![Cell::Button { label: "Back".into(), enabled: true }]), Act::Back);
    }

    fn material_of(fd: &WorkFeed, writ: &str) -> String {
        fd.data
            .as_ref()
            .and_then(|d| d.get("guildWrits"))
            .and_then(Value::as_array)
            .and_then(|l| l.iter().find(|x| x.get("id").and_then(Value::as_str) == Some(writ)))
            .and_then(|x| x.get("material"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    }

    fn press(&mut self, p: WorkPress, fd: &WorkFeed, now_ms: f64) -> Out {
        let send = |verb: &str, args: Vec<String>| Out::Send(ask(PanelId::GuildWork, verb, args));
        match p {
            WorkPress::Deliver { id, most } => {
                let n = self.supply.iter().find(|(w, _)| *w == id).map_or(most, |(_, n)| (*n).min(most));
                let m = Self::material_of(fd, &id);
                send("Deliver", vec![id, n.to_string(), m])
            }
            WorkPress::Withdraw { id } => send("Withdraw", vec![id]),
            WorkPress::WithdrawContract { id } => send("WithdrawContract", vec![id]),
            WorkPress::Cancel { id } => send("Cancel", vec![id]),
            WorkPress::Fill { id } => {
                (self.picking, self.page) = (Some(id), Page::default());
                Out::None
            }
            // workTab.js declineButton: the first press arms it, the second (within WORK_ARM_MS) sends it
            WorkPress::Decline { id, armed } => {
                if armed {
                    self.arm = None;
                    send("Decline", vec![id])
                } else {
                    self.arm = Some((id, now_ms));
                    let _ = WORK_ARM_MS;
                    Out::None
                }
            }
        }
    }

    fn post(&self) -> Out {
        let d = &self.d;
        let send = |verb: &str, args: Vec<String>| Out::Send(ask(PanelId::GuildWork, verb, args));
        match self.form {
            Some(Form::Writ) => send("PostWrit", vec![d.material.clone(), d.units.to_string(), d.pay.to_string()]),
            Some(Form::Contract) => send("PostContract", vec![d.c_pay.to_string(), d.deeds.to_string()]),
            Some(Form::Commission) => send(
                "Commission",
                vec![d.crafter.trim().to_string(), d.recipe.clone(), d.quality.to_string(), d.m_pay.to_string()],
            ),
            None => Out::None,
        }
    }

    fn read(&mut self) -> Out {
        self.asked = true;
        Out::Send(ask(PanelId::GuildWork, "Read", vec![]))
    }
}

impl Panel for Work {
    fn id(&self) -> PanelId {
        PanelId::GuildWork
    }

    fn frame(&mut self, _dt: f64, c: &PCtx) -> Out {
        let Some(fd) = c.feed.work.as_deref() else { return Out::None };
        if fd.said_n > self.said_seen {
            self.said_seen = fd.said_n;
            // workTab.js act: the act's word; the list read again on success
            let a = fd.said.clone().unwrap_or(Value::Null);
            let ok = a.get("ok") == Some(&Value::Bool(true));
            let fill = a.pointer("/data/fill");
            self.word = Some(if let (true, Some(f)) = (ok, fill) {
                // workTab.js guildWritCard's Deliver word: what the delivery paid
                let n = |k: &str| f.get(k).and_then(Value::as_f64).unwrap_or(0.0);
                format!("Delivered: {}.", super::trade_rules::work::paid_text(n("pay"), n("tax")))
            } else if ok {
                "Done.".into()
            } else {
                dfo_net::account::account_refusal_text(a.get("error").and_then(Value::as_str).unwrap_or("server"))
                    .to_string()
            });
            if ok {
                self.form = None;
                return self.read();
            }
        }
        if !self.asked {
            return self.read();
        }
        Out::None
    }

    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let sample_feed = sample();
        let fd = c.feed.work.as_deref().unwrap_or(&sample_feed).clone();
        let now_ms = c.now * 1000.0;
        let (v, acts) = self.view(&fd, now_ms);
        let back = || if c.feed.notice.is_some() { Out::Open(PanelId::Notice) } else { Out::Close };
        let hit = match ev {
            PEv::Key { code: "Escape", .. } if self.form.is_some() || self.picking.is_some() => {
                (self.form, self.picking) = (None, None);
                return Out::None;
            }
            PEv::Key { code: "Escape", .. } => return back(),
            PEv::Key { code, .. } => self.page.key(&v, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.page.hit(&v, x, y),
            PEv::Wheel { dy, .. } => {
                self.page.scroll_by(&v, PEv::dir(dy));
                None
            }
            _ => None,
        };
        let (row, dir) = match hit {
            Some(PageHit::Close) => return back(),
            Some(PageHit::Row(r)) => (r, 0),
            Some(PageHit::Cell { row, dir, .. }) => (row, dir),
            _ => return Out::None,
        };
        match acts[row].clone() {
            Act::Open(f) => {
                (self.form, self.page) = (Some(f), Page::default());
                Out::None
            }
            Act::Back => {
                (self.form, self.picking, self.page) = (None, None, Page::default());
                Out::None
            }
            Act::Press(p) => self.press(p, &fd, now_ms),
            Act::Edit(f) => {
                self.editing = Some(f);
                let d = &self.d;
                let (label, value) = match (f, self.form) {
                    (Field::Material, _) => ("Material key", d.material.clone()),
                    (Field::Units, _) => ("Units", d.units.to_string()),
                    (Field::Pay, Some(Form::Contract)) => ("Pay a defender", d.c_pay.to_string()),
                    (Field::Pay, Some(Form::Commission)) => ("Pay", d.m_pay.to_string()),
                    (Field::Pay, _) => ("Pay a unit", d.pay.to_string()),
                    (Field::Deeds, _) => ("Defenders", d.deeds.to_string()),
                    (Field::Crafter, _) => ("Crafter", d.crafter.clone()),
                    (Field::Recipe, _) => ("Recipe", d.recipe.clone()),
                };
                Out::Field { tag: "work", label: label.into(), value }
            }
            Act::Quality => {
                let q = self.d.quality as i32 + if dir == 0 { 1 } else { dir };
                self.d.quality = q.rem_euclid(QUALITIES.len() as i32) as usize;
                Out::None
            }
            Act::Post => self.post(),
            Act::Retry => self.read(),
            // writBook.js fulfil({ region, commission, provenance, wear }, piece)
            Act::FillWith(id, prov, wear) => {
                self.picking = None;
                Out::Send(ask(PanelId::GuildWork, "Fill", vec![id, prov, wear.to_string()]))
            }
            Act::None => Out::None,
        }
    }

    // workTab.js forms' inputs: each number kept within its bounds (intOf). CLIENT-DECIDES: the bounds only
    // shape the draft; the service decides whether the post stands.
    fn answered(&mut self, _tag: &'static str, text: String, _c: &PCtx) -> Out {
        let d = &mut self.d;
        match (self.editing.take(), self.form) {
            (Some(Field::Material), _) => d.material = text.trim().to_string(),
            (Some(Field::Units), _) => d.units = int_of(&text, 1, WRIT_UNITS_MAX, d.units),
            (Some(Field::Pay), Some(Form::Contract)) => d.c_pay = int_of(&text, 1, CONTRACT_PAY_MAX, d.c_pay),
            (Some(Field::Pay), Some(Form::Commission)) => {
                d.m_pay = int_of(&text, 1, dfo_economy::market::MARKET_PRICE_MAX as i64, d.m_pay)
            }
            // shortcut: writPayMax (the material's own cap) is the catalogue's; the service refuses past it.
            (Some(Field::Pay), _) => d.pay = int_of(&text, 1, i64::MAX, d.pay),
            (Some(Field::Deeds), _) => d.deeds = int_of(&text, 1, CONTRACT_DEEDS_MAX, d.deeds),
            (Some(Field::Crafter), _) => d.crafter = text.chars().take(24).collect(),
            (Some(Field::Recipe), _) => d.recipe = text.trim().to_string(),
            _ => {}
        }
        Out::None
    }

    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let sample_feed = sample();
        let fd = c.feed.work.as_deref().unwrap_or(&sample_feed);
        let (v, _) = self.view(fd, c.now * 1000.0);
        self.page.draw(q, &v, c.w, c.h, c.font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_cards_and_a_form_post() {
        let fd = sample();
        let mut w = Work::default();
        let (v, acts) = w.view(&fd, 0.0);
        assert!(v.rows.iter().any(|r| r.label.contains("needs 50 more")));
        assert!(acts.contains(&Act::Open(Form::Contract)));
        // a decline arms first
        let out = w.press(WorkPress::Decline { id: "c1".into(), armed: false }, &fd, 10.0);
        assert!(matches!(out, Out::None) && w.arm.is_some());
        w.form = Some(Form::Contract);
        assert!(matches!(w.post(), Out::Send(_)));
        assert_eq!(int_of("900", 1, CONTRACT_DEEDS_MAX, 10), 500);
    }
}
