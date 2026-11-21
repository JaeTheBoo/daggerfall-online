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
use dfo_ui_world::naval::yard::{ChartSale, EtherOffice};

pub const SCREEN: &str = "ether";

pub const UNPORTED: &[(&str, &str)] = &[];

pub const ETHER_SEA_TITLE: &str = "The Eltheric Ocean";
/// A map pixel's metres over a league's (`LEAGUE_PX`'s inverse).
const LEAGUE_PX: f64 = 4828.0 / 819.2;
/// The bands' names, shallow to deep (`BANDS[].name`).
pub const BAND_NAMES: [&str; 4] = ["the Shallows", "the Reaches", "the Deep Aether", "the Abyss"];
/// A chart of a port's waters: its base price and this more a band deeper (`CHART_BUY_PRICE`).
pub const CHART_BUY_PRICE: (f64, f64) = (150.0, 75.0);
/// A chart of a port's waters: every isle within this many pixels of it (`CHART_BUY_PX`).
pub const CHART_BUY_PX: i32 = 40;

/// The captain's ledger as the world said it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    pub charted: HashSet<String>,
    /// The day each legend was ended.
    pub legend_days: HashMap<String, f64>,
    /// The legends heard of, in the order heard.
    pub heard: Vec<String>,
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
        let l = legend_at(px, py)?;
        (legend_sails(self.ended(l.id), day) && legend_abroad(Some(l), night)).then_some(l)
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
        Ledger {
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

    /// `office(port)`: an Eltheric freeport's harbourmaster's tab (navalYardWindow.js) at the port's pixel: its
    /// waters, the legends' rumours, the isles charted and the chart's offer over `isles` (islesNear's keys within
    /// CHART_BUY_PX). The Wanted and season sections are the sea hosts' to fill.
    pub fn office(&self, port: &str, at: (f64, f64), isles: &[String], day: f64, purse: f64) -> EtherOffice {
        let o = self.chart_offer(at.0, isles, purse);
        EtherOffice {
            port: port.into(),
            waters: Self::office_waters(at.0),
            charted: self.ledger.charted.len() as i64,
            rumours: self.rumours(at, day),
            chart: Some(ChartSale { fresh: o.fresh as i64, can: o.can, why: o.why, price: o.price }),
            wanted: None,
            season: None,
        }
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
        let office = h.office("Veilhaven", (VEIL_X, -5000.0), &isles, 3.0, 10.0);
        assert_eq!((office.port.as_str(), office.charted, office.rumours.len()), ("Veilhaven", 0, LEGENDS.len()));
        assert_eq!(office.chart.as_ref().map(|c| (c.fresh, c.can, c.price)), Some((2, false, 150.0)));
        assert_eq!(office.waters, "the Shallows, 0 leagues past the Veil");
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
        let h = EtherHost { ledger: EtherHost::ledger_of(Some(&save)) };
        assert_eq!(h.ledger.legend_days.get("wake"), Some(&3.0));
        let near = crate::online::ether::isles_near(8068, -5185, CHART_BUY_PX).len();
        let o = h.chart_offer_at((8068, -5185), 1e6);
        assert_eq!(o.fresh, near - 1, "Veilhaven is charted already");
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
