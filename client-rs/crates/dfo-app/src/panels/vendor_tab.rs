//! The Notice Board's Vendors tab and a trader's stall (src/ui/vendor/vendorTab.js createVendorTab), drawn with the
//! classic [`page`](dfo_ui::page) kit over [`VendorTabState`] (pkg-panels-trade). The tab reads the region's traders
//! as it opens (vendorHost.js vendorBoardHost.read), a stall its trader's stock; the answer comes back through the
//! feed ([`VendorsFeed`], filled online from `NetWorld::trade.vendors`). Offline a sample answer stands in.

use dfo_intent::Player;
use dfo_ui::image::UiImage;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::{Quads, TexId};
use serde_json::{json, Value};

use super::trade_rules::vendor::{stock_tip, VendorMode, VendorTabState, VendorTabView};
use super::{ask, Feed, Out, PCtx, PEv, Panel, PanelId};

/// What the Vendors tab reads beyond its own state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorsFeed {
    /// The last traders' read answer (`{ ok, data, error }`) and how many answers were heard.
    pub answer: Option<Value>,
    pub heard: u64,
    /// The stall open (`vendor`, `own`, the window's head), None for the board's tab.
    pub stall: Option<(String, bool, String)>,
    /// The region's name (the board's head).
    pub region: String,
    pub now_s: f64,
    /// The stall's purse in gold, None where gold is not online.
    pub purse: Option<i64>,
    /// The waypoint's `map:buildingKey`.
    pub waypoint: Option<String>,
    /// The pack's goods as the stall's Put up form offers them (tradePack.js createMarketGoods goods).
    pub goods: Vec<Good>,
    /// vendorHost.js `_townOfMapId`: each town's name by its map id (MAPS.BSA's locations).
    pub towns: std::sync::Arc<std::collections::HashMap<u32, String>>,
}

/// One pack piece the Put up form lists: its pick (its index in the save's `items`), name, why it may not go (the
/// List form's words), and its record as the trade's wire carries it (JSON).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Good {
    pub pick: usize,
    pub name: String,
    pub why: Option<String>,
    pub wire: String,
}

/// marketLaw.js storesForm's set: every mined, cut and gathered material with a template, as `group:index` or
/// `*:index` (the foods left out), from the professions' registry (nodeLaw.js material).
pub fn stores_forms() -> &'static dfo_economy::market::StoresForms {
    static FORMS: std::sync::OnceLock<dfo_economy::market::StoresForms> = std::sync::OnceLock::new();
    FORMS.get_or_init(|| {
        use dfo_trades::professions::materials as m;
        let herbs = m::PLANT_GROUPS
            .iter()
            .flat_map(|(g, _)| m::plant_group_templates(g).iter().map(move |t| format!("{g}:{t}")));
        m::mined_keys()
            .into_iter()
            .map(str::to_string)
            .chain(herbs)
            .filter_map(|k| m::material(&k))
            .filter_map(|s| {
                let t = s.template_index?;
                Some(s.group.map_or_else(|| format!("*:{t}"), |g| format!("{g}:{t}")))
            })
            .collect()
    })
}

/// tradePack.js createMarketGoods goods(): the pack's pieces not kept by the market or a writ (pieceKept), each with
/// its refusal: goodRefusal's, `shape` where the wire's clamp (pack.wire: wholeLot over validLootList) will not carry
/// it, else the loaded wagon (packTradeRefusal, WAGON_LOADED_MARKET_WORDS). The wire record is the clamped one.
pub fn goods_of(items: &[Value], wagon_items: usize, kept: &dyn Fn(&str) -> bool) -> Vec<Good> {
    use dfo_economy::trade_modes::{wagon_loaded_held, whole_lot, WAGON_LOADED_MARKET_WORDS};
    let rules = crate::itemart::rules();
    let pack: Vec<dfo_items::Item> =
        items.iter().map(|v| dfo_items::Item::from_value(v).unwrap_or_else(|| dfo_items::Item::new("", -1))).collect();
    items
        .iter()
        .enumerate()
        .filter(|(_, it)| it.is_object() && !it["provenance"].as_str().is_some_and(kept))
        .map(|(pick, it)| {
            let lot = whole_lot(rules, &Value::Array(vec![it.clone()]), &dfo_items::law::NoArena);
            let clamped = lot.as_ref().and_then(|l| l.first());
            let why = dfo_economy::market::good_refusal(stores_forms(), it).or(clamped.is_none().then_some("shape"));
            let loaded = why.is_none() && wagon_loaded_held(&pack, pick, wagon_items);
            let why = why
                .map(|w| dfo_economy::market::good_refusal_words(w).unwrap_or(w).to_string())
                .or(loaded.then(|| WAGON_LOADED_MARKET_WORDS.to_string()));
            let wire = clamped.map_or_else(|| dfo_net::js::stringify(it), |c| dfo_items::js::stringify(&c.to_value()));
            Good { pick, name: super::trade_rules::names::piece_name(it), why, wire }
        })
        .collect()
}

/// The offline sample: two traders' pieces.
pub fn sample() -> VendorsFeed {
    VendorsFeed {
        answer: Some(json!({"ok": true, "data": {"rows": [
            {"id": "s1", "item": {"name": "Steel Longsword"}, "price": 240, "owner": "Aldric", "map": 1, "buildingKey": 3, "expiresAt": 2_000_000},
            {"id": "s2", "item": {"name": "Leather Cuirass"}, "price": 65, "owner": "Mirel", "map": 1, "buildingKey": 7, "expiresAt": 600_000}
        ]}})),
        heard: 1,
        stall: None,
        region: "Daggerfall".into(),
        now_s: 0.0,
        purse: Some(500),
        waypoint: None,
        goods: Vec::new(),
        towns: std::sync::Arc::new([(1, "Daggerfall".to_string())].into_iter().collect()),
    }
}

pub fn make(id: PanelId, _f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    (id == PanelId::Vendors).then(|| Box::new(Vendors::default()) as Box<dyn Panel>)
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Search,
    Pick(String),
    Press(String),
    Retry,
    Put(usize),
}

#[derive(Default)]
struct Vendors {
    st: VendorTabState,
    page: Page,
    seq: u64,
    applied: u64,
    asked: bool,
    /// The good whose price the form asks (vendorTab.js put form).
    putting: Option<Good>,
}

/// vendorHost.js `vendorNameOf`: tradePack.js goodName, the record as the pack names it (itemLongName), else 'a piece'.
// shortcut: the wire's clamp (goodItemOf) is not run first; the record is named as it came
fn name_of(i: Option<&Value>) -> String {
    match i.filter(|i| i.is_object()) {
        Some(i) => super::trade_rules::names::piece_name(i),
        None => "a piece".into(),
    }
}

/// vendorHost.js `vendorTownOf(map)`: `_townOfMapId.get(map >>> 0)?.name || 'a town'`.
fn town_of(towns: &std::collections::HashMap<u32, String>, m: f64) -> String {
    towns.get(&(m as i64 as u32)).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| "a town".into())
}

/// MAPS.BSA's towns by map id, read once (vendorHost.js `_townOfMapId`).
// shortcut: the Bay's MAPS rows only (BAY-OWN); the places past the Bay join when worldPlaces reaches dfo-app
pub fn town_names() -> std::sync::Arc<std::collections::HashMap<u32, String>> {
    static T: std::sync::OnceLock<std::sync::Arc<std::collections::HashMap<u32, String>>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let read = || -> Option<std::collections::HashMap<u32, String>> {
            let (m, c, p) = (
                super::arena2_read("MAPS.BSA")?,
                super::arena2_read("CLIMATE.PAK")?,
                super::arena2_read("POLITIC.PAK")?,
            );
            let maps = dfo_assets::maps::MapsFile::new(&m, &c, &p).ok()?;
            let rows = dfo_scene::build::all_locations(&maps);
            Some(rows.into_iter().map(|l| (l.map_table_data.map_id as u32, l.name)).collect())
        };
        std::sync::Arc::new(read().unwrap_or_default())
    })
    .clone()
}

fn mode_of(fd: &VendorsFeed) -> VendorMode {
    match &fd.stall {
        Some((_, own, _)) => VendorMode::Stall { own: *own },
        None => VendorMode::Board,
    }
}

impl Vendors {
    fn feed<'a>(c: &'a PCtx, sample_feed: &'a VendorsFeed) -> &'a VendorsFeed {
        c.feed.vendors.as_deref().unwrap_or(sample_feed)
    }

    fn model(&self, fd: &VendorsFeed) -> VendorTabView {
        let refusal = |e: &str| dfo_net::account::account_refusal_text(e).to_string();
        self.st.view(
            mode_of(fd),
            fd.now_s,
            &name_of,
            &|m| town_of(&fd.towns, m),
            fd.purse,
            fd.waypoint.as_deref(),
            false,
            &refusal,
        )
    }

    /// vendorTab.js body() as page rows, each with its act.
    fn view(&self, fd: &VendorsFeed) -> (PageView, Vec<Act>) {
        let v = self.model(fd);
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        if !v.tip.is_empty() {
            push(Row::note(v.tip.clone()), Act::None);
        }
        if matches!(mode_of(fd), VendorMode::Board) {
            let q =
                if self.st.query.is_empty() { "Search item, owner or town".to_string() } else { self.st.query.clone() };
            push(Row::plain(q, vec![Cell::Button { label: "Find".into(), enabled: true }]), Act::Search);
        }
        if !v.head.is_empty() {
            push(Row { label: v.head.join(" / "), tone: Tone::Dim, ..Row::default() }, Act::None);
        }
        for r in &v.rows {
            let mut row = Row::plain(r.name.clone(), vec![Cell::Text(r.price.clone())]);
            row.selected = r.picked;
            push(row, Act::Pick(r.id.clone()));
            push(Row::note(format!("{} - {}", r.quality, r.where_)), Act::Pick(r.id.clone()));
            if let Some((words, label, go)) = &r.ask {
                if !words.is_empty() {
                    push(Row::note(words.clone()), Act::None);
                }
                push(
                    Row::plain(String::new(), vec![Cell::Button { label: label.clone(), enabled: *go }]),
                    Act::Press(r.id.clone()),
                );
            }
        }
        if !v.note.is_empty() {
            push(Row::note(v.note.clone()), Act::None);
        }
        if v.retry {
            push(
                Row::plain(String::new(), vec![Cell::Button { label: "Try again".into(), enabled: true }]),
                Act::Retry,
            );
        }
        if v.put_up {
            push(Row::note(stock_tip()), Act::None);
            if fd.goods.is_empty() {
                push(Row::note(super::trade_rules::vendor::words::PACK_EMPTY), Act::None);
            }
            for (i, g) in fd.goods.iter().enumerate() {
                match &g.why {
                    Some(why) => {
                        push(Row { label: format!("{} - {why}", g.name), tone: Tone::Dim, ..Row::default() }, Act::None)
                    }
                    None => push(
                        Row::plain(g.name.clone(), vec![Cell::Button { label: "Put up".into(), enabled: true }]),
                        Act::Put(i),
                    ),
                }
            }
        }
        let title = match &fd.stall {
            Some((_, _, head)) => head.clone(),
            None => format!("Vendors - {}", fd.region),
        };
        (PageView { title, tabs: vec![], tab: 0, rows, foot: String::new() }, acts)
    }

    /// The read the tab opens with (and its Try again): the board's region, or the stall's stock.
    fn read(&mut self, fd: &VendorsFeed) -> Out {
        self.seq = self.st.reading();
        self.applied = fd.heard;
        match &fd.stall {
            Some((vendor, _, _)) => Out::Send(ask(PanelId::Vendors, "Stock", vec![vendor.clone()])),
            None => Out::Send(ask(PanelId::Vendors, "Read", vec![])),
        }
    }
}

impl Panel for Vendors {
    fn id(&self) -> PanelId {
        PanelId::Vendors
    }

    fn frame(&mut self, _dt: f64, c: &PCtx) -> Out {
        let sample_feed = sample();
        let fd = Self::feed(c, &sample_feed);
        if c.feed.vendors.is_none() {
            // offline: the sample is the answer
            if self.st.data.is_none() {
                let seq = self.st.reading();
                self.st.heard(seq, fd.answer.as_ref().unwrap_or(&Value::Null));
            }
            return Out::None;
        }
        if !self.asked {
            self.asked = true;
            return self.read(fd);
        }
        if fd.heard > self.applied {
            self.applied = fd.heard;
            if let Some(a) = &fd.answer {
                self.st.heard(self.seq, a);
            }
        }
        Out::None
    }

    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        let sample_feed = sample();
        let fd = Self::feed(c, &sample_feed).clone();
        let (v, acts) = self.view(&fd);
        let back = || if c.feed.notice.is_some() { Out::Open(PanelId::Notice) } else { Out::Close };
        let hit = match ev {
            PEv::Key { code: "Escape", .. } => return back(),
            PEv::Key { code, .. } => self.page.key(&v, code),
            PEv::Down { v: Some((x, y)), right: false, .. } => self.page.hit(&v, x, y),
            PEv::Wheel { dy, .. } => {
                self.page.scroll_by(&v, PEv::dir(dy));
                None
            }
            _ => None,
        };
        let row = match hit {
            Some(PageHit::Close) => return back(),
            Some(PageHit::Row(r)) | Some(PageHit::Cell { row: r, .. }) => r,
            _ => return Out::None,
        };
        match acts[row].clone() {
            Act::Search => Out::Field { tag: "find", label: "Find".into(), value: self.st.query.clone() },
            Act::Pick(id) => {
                self.st.pick(&id);
                Out::None
            }
            Act::Press(id) => {
                let verb = match mode_of(&fd) {
                    VendorMode::Board => "Waypoint",
                    VendorMode::Stall { own: true } => "TakeBack",
                    VendorMode::Stall { own: false } => "Buy",
                };
                Out::Send(ask(PanelId::Vendors, verb, vec![id]))
            }
            Act::Retry => self.read(&fd),
            Act::Put(i) => match fd.goods.get(i) {
                Some(g) => {
                    self.putting = Some(g.clone());
                    Out::Field { tag: "price", label: "Price in gold".into(), value: String::new() }
                }
                None => Out::None,
            },
            Act::None => Out::None,
        }
    }

    fn answered(&mut self, tag: &'static str, text: String, _c: &PCtx) -> Out {
        if tag == "price" {
            // vendorPut(vendor, item, price): a whole price of one gold or more
            let (Some(g), Ok(price)) = (self.putting.take(), text.trim().parse::<i64>()) else { return Out::None };
            if price < 1 {
                return Out::None;
            }
            return Out::Send(ask(PanelId::Vendors, "Put", vec![g.pick.to_string(), price.to_string(), g.wire]));
        }
        self.st.search(&text);
        Out::None
    }

    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let sample_feed = sample();
        let fd = Self::feed(c, &sample_feed);
        let (v, _) = self.view(fd);
        self.page.draw(q, &v, c.w, c.h, c.font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_board_draws_its_rows_and_a_pick_shows_its_ask() {
        let fd = sample();
        let mut p = Vendors::default();
        let seq = p.st.reading();
        p.st.heard(seq, fd.answer.as_ref().unwrap());
        let (v, acts) = p.view(&fd);
        assert!(v.rows.iter().any(|r| r.label == "Steel Longsword"));
        p.st.pick("s1");
        let (v2, acts2) = p.view(&fd);
        assert!(v2.rows.len() > v.rows.len());
        assert!(acts2.contains(&Act::Press("s1".into())));
        assert!(acts.contains(&Act::Search));
    }
}
