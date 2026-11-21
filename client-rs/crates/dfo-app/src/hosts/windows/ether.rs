//! The Eltheric Ocean's captain doors (src/scenes/etherHost.js): the waters at a pixel, the legend who may come, the
//! harbourmaster's office (its rumours and its chart's offer) and the chart's word. The ledger the doors read is the
//! captain's as the world said it ([`Ledger`]); a chart bought, a strand gathered and a legend's purse are asked of the
//! world, never minted here. The chart window is dfo-ui-world's `etherchart`.

use std::collections::{HashMap, HashSet};

use dfo_arena::wild::ether::{ether_band_index, in_ether, in_veil, VEIL_X};
use dfo_rulesc::systems::naval::ether_ships::{
    legend_abroad, legend_at, legend_by_id, legend_sails, rumour_of, Legend, LEGENDS,
};
use dfo_sysb::naval::captain_ledger::ETHER_CHARTED_MAX;

use super::{ask, WinOut};
use crate::panels::PanelId;

pub const SCREEN: &str = "ether";

pub const UNPORTED: &[(&str, &str)] = &[];

/// etherHost.js SIGHT_PX: an isle comes onto the charts within this many map pixels of the ship (Chebyshev).
pub const SIGHT_PX: i32 = 3;
/// HARVEST_REACH_PX, HARVEST_CASKS, STRAND_YIELD (by band), HARVEST_DAYS, STRAND_SITE.
pub const HARVEST_REACH_PX: i32 = 1;
pub const HARVEST_CASKS: u32 = 3;
pub const STRAND_YIELD: [f64; 4] = [2.0, 3.0, 4.0, 6.0];
pub const HARVEST_DAYS: f64 = 7.0;
pub const STRAND_SITE: &str = "strand:";
/// PAPERS_CHANCE, PAPERS_PX, PAPERS_SALT: a corsair's papers hold a chart of her waters.
pub const PAPERS_CHANCE: f64 = 0.25;
pub const PAPERS_PX: i32 = 30;
pub const PAPERS_SALT: u32 = 0x9a9e;
/// ethericSea.js ETHER_GOODS: the goods a wild isle may bear.
pub const ETHER_GOODS: [&str; 3] = ["etheramber", "starglass", "voidsilk"];

/// A chart of a port's waters: every isle within this many pixels of it (`CHART_BUY_PX`).
pub const CHART_BUY_PX: i32 = 40;

pub const ETHER_SEA_TITLE: &str = "The Eltheric Ocean";
/// A map pixel's metres over a league's (`LEAGUE_PX`'s inverse).
const LEAGUE_PX: f64 = 4828.0 / 819.2;
/// The bands' names, shallow to deep (`BANDS[].name`).
pub const BAND_NAMES: [&str; 4] = ["the Shallows", "the Reaches", "the Deep Aether", "the Abyss"];
/// A chart of a port's waters: its base price and this more a band deeper (`CHART_BUY_PRICE`).
pub const CHART_BUY_PRICE: (f64, f64) = (150.0, 75.0);

/// The captain's ledger as the world said it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    pub charted: HashSet<String>,
    /// The day each legend was ended.
    pub legend_days: HashMap<String, f64>,
    /// The legends heard of, in the order heard.
    pub heard: Vec<String>,
    // pkg-winrows-ether2
    /// The day each wild isle's strand was last gathered (`harvested`).
    pub harvested: HashMap<String, f64>,
}

/// The waters at a map pixel.
#[derive(Clone, Debug, PartialEq)]
pub struct Waters {
    pub band: usize,
    pub band_name: &'static str,
    pub depth: f64,
    pub veil: bool,
}

/// The harbourmaster's chart offer.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartOffer {
    pub price: f64,
    pub fresh: usize,
    pub can: bool,
    pub why: String,
}

fn gold(n: f64) -> String {
    dfo_economy::market::gold_text(n.round())
}

/// `etherDepthAt`: leagues west of the Veil (0 in it and east of it).
pub fn depth_at(px: f64) -> f64 {
    (VEIL_X - px).max(0.0) / LEAGUE_PX
}

#[derive(Default)]
pub struct EtherHost {
    pub ledger: Ledger,
    // pkg-winrows-ether2
    /// The world's day (`deps.day()`), the purse (`deps.gold()`) and the freeport stood at (name, pixel), as the client
    /// feeds them.
    pub day: f64,
    pub purse: f64,
    pub port: Option<(String, i32, i32)>,
    /// The legend who may come here and now (`legendHere`, the naval host's `where`), this frame.
    pub legend: Option<&'static Legend>,
    /// The isles this page charted and the strands it gathered (key, day) before the save says so: the ledger is the
    /// save's, read again each frame.
    pub seen: HashSet<String>,
    pub gathered: HashMap<String, f64>,
}

// pkg-winrows-ether2
/// A strand within reach (`sites`): the naval host's site.
#[derive(Clone, Debug, PartialEq)]
pub struct Strand {
    pub id: String,
    pub px: i32,
    pub py: i32,
    pub n: u32,
}

/// ethericSea.js isleOfCell's `good`: a wild isle's good, its cell's stream's eighth draw (after chance, kind, radius,
/// peak, the two of its centre and its climate); `band` the cell's band index.
pub fn isle_good(cx: i32, cy: i32) -> Option<(&'static str, usize)> {
    use dfo_terrain::ether::{isle_of_cell, Kind, CELL_PX, X0};
    isle_of_cell(cx, cy).filter(|i| i.kind == Kind::Wild)?;
    let mut r = dfo_sysb::js::mulberry32(dfo_terrain::ether::ether_hash(&[cx, cy, 1]));
    for _ in 0..7 {
        r();
    }
    let g = ETHER_GOODS[(r() * 3.0).floor() as usize % 3];
    Some((g, ether_band_index(f64::from(X0 + cx * CELL_PX) + f64::from(CELL_PX) / 2.0)))
}

/// The cell of an isle's `"cx,cy"` key.
fn cell_of(key: &str) -> Option<(i32, i32)> {
    let (a, b) = key.split_once(',')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

impl EtherHost {
    /// `waters(px, py)`: the band, its name, the depth in leagues and whether it is the Veil; None off the sea.
    pub fn waters(px: f64, py: f64) -> Option<Waters> {
        if !in_ether(px, py) {
            return None;
        }
        let band = ether_band_index(px);
        Some(Waters { band, band_name: BAND_NAMES[band], depth: depth_at(px), veil: in_veil(px, py) })
    }

    fn ended(&self, id: &str) -> Option<f64> {
        self.ledger.legend_days.get(id).copied()
    }

    /// `legendHere`: the haunt's legend if she sails and is abroad at this hour.
    pub fn legend_here(&self, px: f64, py: f64, day: f64, night: bool) -> Option<&'static Legend> {
        let l = in_ether(px, py).then(|| legend_at(px, py)).flatten()?;
        (legend_sails(self.ended(l.id), day) && legend_abroad(Some(l), night)).then_some(l)
    }

    // pkg-winrows-ether2
    /// `sight(px, py)`: the isles within SIGHT_PX not yet charted, each said ("Land ho!") and asked of the world, whose
    /// ledger charts them and keeps the deepest.
    // CLIENT-DECIDES: which isles are fresh, for the line only; the world's `sight` charts them.
    pub fn sight(&mut self, px: i32, py: i32) -> WinOut {
        if !in_ether(f64::from(px), f64::from(py)) {
            return WinOut::default();
        }
        let near = crate::online::ether::isles_near(px, py, SIGHT_PX);
        let fresh: Vec<_> = near
            .into_iter()
            .filter(|i| !self.ledger.charted.contains(&i.key) && self.seen.insert(i.key.clone()))
            .collect();
        if fresh.is_empty() {
            return WinOut::default();
        }
        let (x, y) = (px.to_string(), py.to_string());
        WinOut {
            says: fresh.iter().map(|i| Self::land_ho(&i.name, &i.kind)).collect(),
            intents: vec![ask(SCREEN, "sight", &[&x, &y])],
            ..Default::default()
        }
    }

    fn bare(&self, key: &str) -> bool {
        let d = self.ledger.harvested.get(key).into_iter().chain(self.gathered.get(key)).copied().reduce(f64::max);
        d.is_some_and(|d| self.day - d < HARVEST_DAYS)
    }

    /// `sites(px, py)`: the wild isles' strands within HARVEST_REACH_PX that are not bare.
    pub fn sites(&self, px: i32, py: i32) -> Vec<Strand> {
        if !in_ether(f64::from(px), f64::from(py)) {
            return Vec::new();
        }
        let near = crate::online::ether::isles_near(px, py, HARVEST_REACH_PX);
        near.into_iter()
            .filter(|i| i.kind == "wild" && cell_of(&i.key).and_then(|(x, y)| isle_good(x, y)).is_some())
            .filter(|i| !self.bare(&i.key))
            .map(|i| Strand {
                id: format!("{STRAND_SITE}{}", i.key),
                px: i.px as i32,
                py: i.py as i32,
                n: HARVEST_CASKS,
            })
            .collect()
    }

    /// `gather(siteId)`: a strand's cask hauled - its good minted (tradeGoods.js mintGood, STRAND_YIELD by the isle's
    /// band), the strand bare from its first cask, the line said. The cask is the world's: asked, and the minted stack
    /// answered for the naval host to float.
    pub fn gather(&mut self, site: &str) -> (Vec<dfo_items::Item>, WinOut) {
        let Some(key) = site.strip_prefix(STRAND_SITE) else { return (Vec::new(), WinOut::default()) };
        let Some(((good, band), isle)) =
            cell_of(key).and_then(|(x, y)| isle_good(x, y)).zip(crate::online::ether::isle_by_key(key))
        else {
            return (Vec::new(), WinOut::default());
        };
        if !self.bare(key) {
            self.gathered.insert(key.into(), self.day);
        }
        let n = STRAND_YIELD.get(band).copied().unwrap_or(STRAND_YIELD[0]);
        let g = dfo_sea::cargo::good_by_id(good);
        let unit = g.map_or("", |g| if n == 1.0 { g.unit } else { g.units });
        let name = g.map_or(String::new(), |g| g.name.to_lowercase());
        let text = format!("{n} {unit} of {name} from the strand of {}.", isle.name);
        let items = dfo_sea::cargo::mint_good(crate::itemart::rules(), good, n).into_iter().collect();
        (items, WinOut { says: vec![text], intents: vec![ask(SCREEN, "gather", &[site])], ..Default::default() })
    }

    /// `papers(cls, seed, px, py)`: a corsair's papers, on PAPERS_CHANCE of her seed's stream, hold a chart of her
    /// waters (every isle within PAPERS_PX): the new ones counted and said; the world's ledger charts them.
    pub fn papers(&mut self, pirate: bool, seed: u32, px: i32, py: i32) -> (usize, WinOut) {
        if !pirate || !in_ether(f64::from(px), f64::from(py)) {
            return (0, WinOut::default());
        }
        let mut r = dfo_sysb::js::mulberry32(seed ^ PAPERS_SALT);
        if r() >= PAPERS_CHANCE {
            return (0, WinOut::default());
        }
        let near = crate::online::ether::isles_near(px, py, PAPERS_PX);
        let n = near
            .into_iter()
            .filter(|i| !self.ledger.charted.contains(&i.key) && self.seen.insert(i.key.clone()))
            .count();
        if n == 0 {
            return (0, WinOut::default());
        }
        let (x, y, sd) = (px.to_string(), py.to_string(), seed.to_string());
        let isles = if n == 1 { "isle" } else { "isles" };
        let says = vec![format!("Among the ship's papers is a chart of these waters: {n} {isles} marked on yours.")];
        (n, WinOut { says, intents: vec![ask(SCREEN, "papers", &[&sd, &x, &y])], ..Default::default() })
    }

    /// `office(port)`: the freeport harbourmaster's tab (its waters, rumours, charts and the chart's offer) at the port
    /// stood at, else None.
    pub fn office(&self) -> Option<dfo_ui_world::naval::yard::EtherOffice> {
        let (name, px, py) = self.port.clone()?;
        if !in_ether(f64::from(px), f64::from(py)) {
            return None;
        }
        let o = self.chart_offer_at((px, py), self.purse);
        Some(dfo_ui_world::naval::yard::EtherOffice {
            port: name,
            waters: Self::office_waters(f64::from(px)),
            charted: self.ledger.charted.len() as i64,
            rumours: self.rumours((f64::from(px), f64::from(py)), self.day),
            chart: Some(dfo_ui_world::naval::yard::ChartSale {
                fresh: o.fresh as i64,
                can: o.can,
                why: o.why,
                price: o.price,
            }),
            ..Default::default()
        })
    }

    /// The frame's doors: the legend here (`legendHere`) and the isles sighted (`sight`) at my pixel.
    pub fn frame(&mut self, at: Option<(i32, i32)>, night: bool) -> WinOut {
        let Some((x, y)) = at else {
            self.legend = None;
            return WinOut::default();
        };
        self.legend = self.legend_here(f64::from(x), f64::from(y), self.day, night);
        self.sight(x, y)
    }

    /// The yard's Buy Chart press (`buyChart(port)`) at the port stood at.
    pub fn buy_chart_here(&self) -> WinOut {
        let Some((name, px, py)) = self.port.clone() else { return WinOut::default() };
        let o = self.chart_offer_at((px, py), self.purse);
        self.buy_chart(&name, &o)
    }

    /// `legendEnded`'s line: taken or sunk, with her purse when the hoard is this page's to say (`held`: the realm's
    /// home holds the yard, and its own word pays).
    pub fn legend_ended_line(id: &str, board: bool, held: bool) -> Option<String> {
        let l = legend_by_id(id)?;
        let act = if board { "taken" } else { "sunk" };
        Some(if held {
            format!("{} is {act}! {ETHER_SEA_TITLE} will speak of this.", l.name)
        } else {
            format!(
                "{} is {act}! {ETHER_SEA_TITLE} will speak of this. {} from the captain's hoard.",
                l.name,
                gold(l.purse)
            )
        })
    }

    /// `rumours(port)`: each legend's line from a port's pixel.
    pub fn rumours(&self, port: (f64, f64), day: f64) -> Vec<String> {
        LEGENDS.iter().map(|l| rumour_of(l, port, self.ended(l.id), day)).collect()
    }

    /// `chartOffer(port)`: `isles` the keys within the chart's reach of the port, `purse` the gold.
    pub fn chart_offer(&self, port_px: f64, isles: &[String], purse: f64) -> ChartOffer {
        let price = CHART_BUY_PRICE.0 + CHART_BUY_PRICE.1 * ether_band_index(port_px) as f64;
        let new: Vec<&String> = isles.iter().filter(|k| !self.ledger.charted.contains(*k)).collect();
        let room = ETHER_CHARTED_MAX.saturating_sub(self.ledger.charted.len());
        let fresh = new.len().min(room);
        let why = if new.is_empty() {
            "Every isle in these waters is already on your charts.".to_string()
        } else if room == 0 {
            "Your charts can hold no more isles.".into()
        } else if purse < price {
            format!("You need {}.", gold(price))
        } else {
            String::new()
        };
        ChartOffer { price, fresh, can: fresh > 0 && purse >= price, why }
    }

    /// `chartOffer(port)` over the sea's own isles: those within CHART_BUY_PX of the port's pixel.
    pub fn chart_offer_at(&self, port: (i32, i32), purse: f64) -> ChartOffer {
        let keys: Vec<String> =
            crate::online::ether::isles_near(port.0, port.1, CHART_BUY_PX).into_iter().map(|i| i.key).collect();
        self.chart_offer(f64::from(port.0), &keys, purse)
    }

    /// The captain's ledger as the save holds it (`modData.Captain.ether`: charted, heard, legends' days).
    pub fn ledger_of(save: Option<&serde_json::Value>) -> Ledger {
        let e = save.and_then(|s| s.pointer("/modData/Captain/ether"));
        let strs = |k: &str| -> Vec<String> {
            let a = e.and_then(|e| e.get(k)).and_then(serde_json::Value::as_array);
            a.into_iter().flatten().filter_map(serde_json::Value::as_str).map(String::from).collect()
        };
        let days = e.and_then(|e| e.get("legends")).and_then(serde_json::Value::as_object);
        let harvested = e.and_then(|e| e.get("harvested")).and_then(serde_json::Value::as_object);
        Ledger {
            harvested: harvested.into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect(),
            charted: strs("charted").into_iter().collect(),
            heard: strs("heard"),
            legend_days: days.into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect(),
        }
    }

    /// `buyChart(port)`: refused with the offer's why, else asked of the world.
    pub fn buy_chart(&self, port: &str, offer: &ChartOffer) -> WinOut {
        if !offer.can {
            return WinOut { says: vec![offer.why.clone()], ..Default::default() };
        }
        WinOut { intents: vec![ask(SCREEN, "buyChart", &[port])], ..Default::default() }
    }

    /// The bought chart's line.
    pub fn chart_bought(n: usize) -> String {
        format!(
            "The harbormaster unrolls a chart of these waters: {n} {} marked on yours.",
            if n == 1 { "isle" } else { "isles" }
        )
    }

    /// `office(port)`'s waters line.
    pub fn office_waters(port_px: f64) -> String {
        let d = depth_at(port_px);
        format!("{}, {} leagues past the Veil", BAND_NAMES[ether_band_index(port_px)], d.round())
    }

    /// The office shown: every legend's haunt heard on the quay.
    pub fn hear_all(&mut self) {
        for l in &LEGENDS {
            if !self.ledger.heard.iter().any(|h| h == l.id) {
                self.ledger.heard.push(l.id.into());
            }
        }
    }

    /// The chart opened (ETHER: the map keys past the Veil).
    pub fn open_chart(&self) -> WinOut {
        WinOut { opens: vec![PanelId::EtherChart], ..Default::default() }
    }

    /// `sight`'s line for an isle newly charted.
    pub fn land_ho(name: &str, kind: &str) -> String {
        let mut c = name.chars();
        let up = c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str());
        let what = match kind {
            "port" => " - a port",
            "ruin" => " - a ruin",
            _ => "",
        };
        format!("Land ho! {up}{what}. It is on your charts.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_waters_deepen_west_of_the_veil() {
        assert!(EtherHost::waters(300.0, 300.0).is_none(), "the Bay is no sea of the aether");
        let veil = EtherHost::waters(VEIL_X, -5000.0).expect("the Veil");
        assert!(veil.veil && veil.depth == 0.0 && veil.band == 0);
        let deep = EtherHost::waters(200.0, -5000.0).expect("far west");
        assert_eq!(deep.band_name, "the Abyss");
    }

    #[test]
    fn the_chart_offer_says_why_it_cannot_be_had() {
        let mut h = EtherHost::default();
        let isles = vec!["a".to_string(), "b".into()];
        let o = h.chart_offer(VEIL_X, &isles, 10.0);
        assert_eq!((o.price, o.fresh, o.can), (150.0, 2, false));
        assert_eq!(o.why, "You need 150 gold.");
        assert_eq!(h.buy_chart("Veilhaven", &o).says, vec![o.why.clone()]);
        h.ledger.charted.extend(isles.iter().cloned());
        assert!(h.chart_offer(VEIL_X, &isles, 1e6).why.starts_with("Every isle"));
        assert_eq!(
            EtherHost::chart_bought(1),
            "The harbormaster unrolls a chart of these waters: 1 isle marked on yours."
        );
    }

    #[test]
    fn veilhavens_offer_counts_the_seas_own_isles() {
        let save = serde_json::json!({ "modData": { "Captain": { "ether": { "charted": ["800,249"], "legends": { "wake": 3 } } } } });
        let h = EtherHost { ledger: EtherHost::ledger_of(Some(&save)), ..Default::default() };
        assert_eq!(h.ledger.legend_days.get("wake"), Some(&3.0));
        let near = crate::online::ether::isles_near(8068, -5185, CHART_BUY_PX).len();
        let o = h.chart_offer_at((8068, -5185), 1e6);
        assert_eq!(o.fresh, near - 1, "Veilhaven is charted already");
    }

    // pkg-winrows-ether2
    #[test]
    fn a_wild_isles_good_is_its_cells_eighth_draw() {
        // ethericSea.js isleOfCell(cx, cy).good and .band over these cells
        for (cx, cy, good, band) in
            [(695, 30, "voidsilk", 3), (696, 30, "etheramber", 3), (703, 30, "voidsilk", 3), (717, 30, "starglass", 3)]
        {
            assert_eq!(isle_good(cx, cy), Some((good, band)), "{cx},{cy}");
        }
        assert_eq!(isle_good(800, 249), None, "Veilhaven is a port");
    }

    #[test]
    fn a_strand_is_gathered_once_a_week_and_sight_charts_once() {
        let mut h = EtherHost { day: 10.0, ..Default::default() };
        let isle = crate::online::ether::isle_by_key("695,30").expect("a wild isle");
        let (x, y) = (isle.px as i32, isle.py as i32);
        let sites = h.sites(x, y);
        assert_eq!(sites.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), vec!["strand:695,30"]);
        let (items, out) = h.gather("strand:695,30");
        assert_eq!(out.says, vec![format!("6 bolts of voidsilk from the strand of {}.", isle.name)]);
        assert_eq!(out.intents, vec![ask(SCREEN, "gather", &["strand:695,30"])]);
        assert!(items.len() <= 1);
        assert!(h.sites(x, y).is_empty(), "bare for HARVEST_DAYS");
        h.day = 17.0;
        assert_eq!(h.sites(x, y).len(), 1);
        assert!(h.gather("nope").0.is_empty());
        let seen = h.sight(x, y);
        assert!(seen.says.iter().any(|s| s.starts_with("Land ho!")) && seen.intents.len() == 1);
        assert!(h.sight(x, y).says.is_empty(), "said once");
        assert!(h.sight(300, 300).intents.is_empty(), "the Bay is no sea of the aether");
    }

    #[test]
    fn the_office_and_the_papers() {
        let mut h = EtherHost { purse: 1e6, port: Some(("Veilhaven".into(), 8068, -5185)), ..Default::default() };
        let o = h.office().expect("a freeport");
        assert_eq!((o.port.as_str(), o.rumours.len()), ("Veilhaven", LEGENDS.len()));
        assert!(o.chart.as_ref().is_some_and(|c| c.can && c.fresh > 0));
        assert_eq!(h.buy_chart_here().intents, vec![ask(SCREEN, "buyChart", &["Veilhaven"])]);
        // a seed whose stream's first draw falls under PAPERS_CHANCE
        let seed = (0..100u32).find(|s| dfo_sysb::js::mulberry32(s ^ PAPERS_SALT)() < PAPERS_CHANCE).expect("a seed");
        assert_eq!(h.papers(false, seed, 8068, -5185).0, 0, "only a corsair's");
        let (n, out) = h.papers(true, seed, 8068, -5185);
        assert!(n > 0 && out.says[0].starts_with("Among the ship's papers"));
        h.port = None;
        assert!(h.office().is_none());
    }

    #[test]
    fn a_legend_ended_is_said_and_its_rumours_stand() {
        let id = LEGENDS[0].id;
        let line = EtherHost::legend_ended_line(id, false, false).expect("a legend");
        assert!(line.contains("is sunk!") && line.contains("from the captain's hoard."));
        assert!(!EtherHost::legend_ended_line(id, true, true).expect("a legend").contains("hoard"));
        let mut h = EtherHost::default();
        assert_eq!(h.rumours((VEIL_X, -5000.0), 3.0).len(), LEGENDS.len());
        h.hear_all();
        assert_eq!(h.ledger.heard.len(), LEGENDS.len());
        assert_eq!(
            EtherHost::land_ho("the Sepulchre", "ruin"),
            "Land ho! The Sepulchre - a ruin. It is on your charts."
        );
    }
}
