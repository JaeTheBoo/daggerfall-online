//! The Eltheric chart's word online (src/scenes/etherHost.js `chart`): the ship's pixel and heading, the isles the
//! captain's ledger has charted, the legends heard of and the log's counts, all read from the save's captain ledger
//! (`modData.Captain`, systems/naval/captainLedger.js restoreSaveData). The chart window is dfo-ui-world's.

use dfo_rulesc::systems::naval::ether_ships::{haunt_of, legend_by_id, legend_sails};
use dfo_terrain::ether::{ether_hash, isle_of_cell, Kind, HAVEN_CELL};
use dfo_ui_world::etherchart::{ChartWord, EtherChartState, Isle, Legend, Stats};
use serde_json::Value;

const VEILHAVEN_NAME: &str = "Veilhaven";
const NAME_HEADS: [&str; 40] = [
    "Ael", "Vael", "Syr", "Oru", "Mir", "Thal", "Ves", "Ish", "Cael", "Nym", "Ery", "Lun", "Zeph", "Ora", "Sar", "Ith",
    "Quel", "Xan", "Eth", "Ul", "Kor", "Bel", "Dra", "Hal", "Ost", "Rhy", "Tor", "Vey", "Wen", "Aur", "Cyr", "Fen",
    "Gal", "Ione", "Jor", "Mael", "Nor", "Pell", "Sel", "Tey",
];
const NAME_MIDS: [&str; 12] = ["a", "e", "i", "o", "u", "ae", "ar", "el", "in", "or", "ul", "ys"];
const NAME_TAILS: [&str; 30] = [
    "dra", "mere", "sol", "veth", "oria", "anth", "is", "el", "yne", "ara", "ond", "ith", "ael", "orn", "esse", "ivar",
    "oth", "una", "ys", "ent", "alis", "ume", "ior", "ast", "en", "wyn", "mor", "thas", "rel", "gard",
];
const ADJ: [&str; 16] = [
    "Weeping",
    "Glass",
    "Silent",
    "Drowned",
    "Burning",
    "Pale",
    "Hollow",
    "Singing",
    "Starlit",
    "Broken",
    "Twin",
    "Black",
    "Amber",
    "Moonless",
    "Shivering",
    "Lantern",
];
const ROCK: [&str; 10] = ["Stack", "Teeth", "Rocks", "Spire", "Fang", "Skerry", "Crag", "Needles", "Anvil", "Crown"];
const RUIN: [&str; 6] = ["Grave", "Barrow", "Hollow", "Tomb", "Sepulchre", "Vault"];

fn kind_word(k: Kind) -> &'static str {
    match k {
        Kind::Port => "port",
        Kind::Wild => "wild",
        Kind::Ruin => "ruin",
        Kind::Rock => "rock",
    }
}

/// ethericSea.js `isleName`: an isle's name off its cell's seed, by its kind's forms.
pub fn isle_name(cx: i32, cy: i32, kind: Kind) -> String {
    let seed = ether_hash(&[cx, cy, 1]);
    let mut r = dfo_sysb::js::mulberry32(ether_hash(&[seed as i32, 7]));
    let mut pick = |n: usize| (r() * n as f64).floor() as usize % n;
    let mut root = String::from(NAME_HEADS[pick(NAME_HEADS.len())]);
    if pick(2) == 0 {
        root += NAME_MIDS[pick(NAME_MIDS.len())];
    }
    root += NAME_TAILS[pick(NAME_TAILS.len())];
    let (adj, rock, ruin) = (ADJ[pick(ADJ.len())], ROCK[pick(ROCK.len())], RUIN[pick(RUIN.len())]);
    let n = &root;
    match kind {
        Kind::Port => [
            format!("Port {n}"),
            format!("{n}haven"),
            format!("{n} Landing"),
            format!("{n}'s Anchorage"),
            format!("{n}mouth"),
        ][pick(5)]
        .clone(),
        Kind::Wild => {
            [n.clone(), format!("{n} Isle"), format!("the Isle of {n}"), format!("the {adj} Isle")][pick(4)].clone()
        }
        Kind::Ruin => {
            [format!("the Isle of {n}"), format!("{n}'s {ruin}"), format!("Old {n}"), format!("the {ruin} of {n}")]
                [pick(4)]
            .clone()
        }
        Kind::Rock => [format!("the {adj} {rock}"), format!("{n} {rock}")][pick(2)].clone(),
    }
}

/// The chart's word from the save (`save` the entity, None before it is read) at the ship's map pixel and heading, on
/// the world's day.
pub fn chart_word(save: Option<&Value>, at: (f64, f64, f64), day: f64) -> ChartWord {
    let cap = save.and_then(|s| s.pointer("/modData/Captain"));
    let ether = cap.and_then(|c| c.get("ether"));
    let charted: Vec<Isle> = (ether.and_then(|e| e.get("charted")).and_then(Value::as_array).into_iter().flatten())
        .filter_map(Value::as_str)
        .filter_map(isle_by_key)
        .collect();
    let heard = ether.and_then(|e| e.get("heard")).and_then(Value::as_array);
    let ended = |id: &str| ether.and_then(|e| e.pointer(&format!("/legends/{id}"))).and_then(Value::as_f64);
    let legends = (heard.into_iter().flatten())
        .filter_map(Value::as_str)
        .filter_map(legend_by_id)
        .map(|l| {
            let (px, py) = haunt_of(l);
            Legend { name: l.name.into(), sails: legend_sails(ended(l.id), day), night: l.trait_ == "night", px, py }
        })
        .collect();
    let log = cap.and_then(|c| c.get("log"));
    let whole = |v: Option<&Value>| v.and_then(Value::as_f64).filter(|n| n.is_finite()).map_or(0, |n| n.floor() as i64);
    let stats = Stats {
        charted: charted.len() as i64,
        deepest: whole(log.and_then(|l| l.get("deepest"))),
        crossings: whole(ether.and_then(|e| e.get("crossings"))),
        legends: log.and_then(|l| l.get("legends")).and_then(Value::as_array).map_or(0, |a| a.len() as i64),
    };
    let home = isle_by_key(&format!("{},{}", HAVEN_CELL.0, HAVEN_CELL.1)).unwrap_or_default();
    // the open sea's peace ring stands while the session is live, as `live()` reads; its marks are [`Events`]'
    ChartWord { px: at.0, py: at.1, yaw: at.2, charted, home, legends, stats, pvp: true, ..Default::default() }
}

/// The open sea's marks on the chart (seaVenturesHost.js `chartWord` and `eventsWord`).
pub trait Events {
    /// The day's vaults (seaVaultPicks over the sea's ruins), the storm blowing (its eye now, its reach) and the
    /// treasure fleet under way (its place, heading and route), at `now_ms` on the shared clock.
    fn with_events(self, now_ms: f64, day: f64) -> ChartWord;
}

impl Events for ChartWord {
    // shortcut: no padlock or crows on a vault (the hub's `_wdunLocks` and `_wdunCrows` are not read online), and a
    // fleet reads under way until the hub's word is read here (seaVentures `down`). Read the hub's book when it lands.
    fn with_events(self, now_ms: f64, day: f64) -> ChartWord {
        use dfo_rulesc::systems::sea::events::{fleet_at, fleet_place, storm_at, storm_eye};
        use dfo_rulesc::systems::sea::vaults::{sea_vault_picks, Ruin};
        use dfo_ui_world::etherchart::{Fleet, Storm, Vault};
        let ruin_of = |cx: i32, cy: i32| {
            let i = isle_of_cell(cx, cy).filter(|i| i.kind == Kind::Ruin)?;
            Some(Ruin { px: f64::from(i.px), py: f64::from(i.py), name: isle_name(cx, cy, i.kind) })
        };
        let vaults = (sea_vault_picks(day, &ruin_of).into_iter())
            .map(|v| Vault { name: v.name, x: v.x, y: v.y, locked: false, crows: false })
            .collect();
        let storm = storm_at(now_ms).map(|s| {
            let (x, y) = storm_eye(&s, now_ms);
            Storm { x, y, r: s.r }
        });
        let fleet = fleet_at(now_ms).map(|f| {
            let (x, y, yaw) = fleet_place(&f, now_ms);
            Fleet { x, y, yaw, sunk: false, name: f.name.clone(), from: f.from, to: f.to }
        });
        ChartWord { vaults, storm, fleet, ..self }
    }
}

/// ethericSea.js `isleByKey`: the isle of a `"cx,cy"` key, as the chart draws it.
pub fn isle_by_key(key: &str) -> Option<Isle> {
    let (a, b) = key.split_once(',')?;
    let (cx, cy) = (a.parse().ok()?, b.parse().ok()?);
    let i = isle_of_cell(cx, cy)?;
    let name = if (cx, cy) == HAVEN_CELL { VEILHAVEN_NAME.into() } else { isle_name(cx, cy, i.kind) };
    Some(Isle {
        key: key.into(),
        name,
        kind: kind_word(i.kind).into(),
        px: f64::from(i.px),
        py: f64::from(i.py),
        r: i.r,
        // makeIsle's `good`: a wild isle's Eltheric good
        good: i.good.map(|g| dfo_terrain::ether::ETHER_GOODS[g].to_string()),
    })
}

/// ethericSea.js `islesNear`: the isles whose centres lie within `reach` pixels (Chebyshev) of a pixel, nearest first.
pub fn isles_near(x: i32, y: i32, reach: i32) -> Vec<Isle> {
    use dfo_terrain::ether::{CELL_PX, X0, Y0};
    let cell = |x: i32, y: i32| ((x - X0).div_euclid(CELL_PX), (y - Y0).div_euclid(CELL_PX));
    let ((c0, r0), (c1, r1)) = (cell(x - reach, y - reach), cell(x + reach, y + reach));
    let mut out = Vec::new();
    for cy in r0..=r1 {
        for cx in c0..=c1 {
            let Some(i) = isle_by_key(&format!("{cx},{cy}")) else { continue };
            if (i.px - f64::from(x)).abs().max((i.py - f64::from(y)).abs()) <= f64::from(reach) {
                out.push(i);
            }
        }
    }
    let d = |i: &Isle| (i.px - f64::from(x)).hypot(i.py - f64::from(y));
    out.sort_by(|a, b| d(a).total_cmp(&d(b)));
    out
}

/// tradeGoods.js `goodById(isleGood({ key: "px,py" }))`'s name: the good of the Bay an isle's port makes.
pub fn port_good(px: i32, py: i32) -> Option<String> {
    let port = dfo_sea::cargo::Port { key: format!("{px},{py}"), crown: None, ether: true };
    dfo_sea::cargo::good_by_id(dfo_sea::cargo::isle_good(&port)).map(|g| g.name.to_string())
}

/// The captain's ledger as the save holds it (`modData.Captain.ether`: `charted`, `legends`, `heard`).
pub fn ledger_of(save: Option<&Value>) -> crate::hosts::windows::ether::Ledger {
    let ether = save.and_then(|s| s.pointer("/modData/Captain/ether"));
    let strs = |k: &str| -> Vec<String> {
        let list = ether.and_then(|e| e.get(k)).and_then(Value::as_array);
        list.into_iter().flatten().filter_map(Value::as_str).map(String::from).collect()
    };
    let days = ether.and_then(|e| e.get("legends")).and_then(Value::as_object);
    crate::hosts::windows::ether::Ledger {
        charted: strs("charted").into_iter().collect(),
        legend_days: days.into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect(),
        heard: strs("heard"),
    }
}

/// ethericSea.js islesNear's keys (`"cx,cy"`) within `reach` pixels of a pixel, nearest first.
pub fn isle_keys_near(px: f64, py: f64, reach: f64) -> Vec<String> {
    dfo_terrain::ether::isles_near(px, py, reach).into_iter().map(|((cx, cy), _)| format!("{cx},{cy}")).collect()
}

/// captainLedger.js `chartIsle` over each key, in order: the keys newly charted on the save's ledger (none past
/// ETHER_CHARTED_MAX).
// shortcut: the log's `islands` note (ledger.note) is not kept here.
fn chart_isles(save: &mut Value, keys: &[String]) -> Vec<String> {
    use dfo_sysb::naval::captain_ledger::ETHER_CHARTED_MAX;
    let list = &mut save["modData"]["Captain"]["ether"]["charted"];
    if !list.is_array() {
        *list = serde_json::json!([]);
    }
    let Some(list) = list.as_array_mut() else { return Vec::new() };
    let mut fresh = Vec::new();
    for k in keys {
        if list.len() >= ETHER_CHARTED_MAX || list.iter().any(|c| c.as_str() == Some(k)) {
            continue;
        }
        list.push(Value::String(k.clone()));
        fresh.push(k.clone());
    }
    fresh
}

/// etherHost.js `sight`: every isle within SIGHT_PX of the ship charted on the save's ledger, each new one's "Land
/// ho!" line answered. Off the sea, none.
// shortcut: the deepest the captain has gone (`L.deepest`, the season's figure) is not kept here.
pub fn sight(save: &mut Value, px: f64, py: f64) -> Vec<String> {
    if !dfo_terrain::ether::in_ether(px.floor() as i32, py.floor() as i32) {
        return Vec::new();
    }
    let fresh = chart_isles(save, &isle_keys_near(px, py, SIGHT_PX));
    (fresh.iter().filter_map(|k| isle_by_key(k)))
        .map(|i| crate::hosts::windows::ether::EtherHost::land_ho(&i.name, &i.kind))
        .collect()
}

/// etherHost.js `buyChart(port)`: the offer judged again on the save; bought, the price taken from the purse's coin
/// and every isle within CHART_BUY_PX charted. Answers the line said.
// CLIENT-DECIDES (etherHost.js `pay`, `chartIsle`): the JS page pays and charts on its own save, which the realm's
// checkpoint then carries; the same is done to this client's save.
// shortcut: the price comes off `goldPieces` alone (deductGold's letters of credit are not drawn).
pub fn buy_chart(save: &mut Value, port_px: f64, port_py: f64) -> String {
    use crate::hosts::windows::ether::EtherHost;
    let host = EtherHost { ledger: ledger_of(Some(save)) };
    let keys = isle_keys_near(port_px, port_py, CHART_BUY_PX);
    let purse = save["goldPieces"].as_f64().unwrap_or(0.0);
    let offer = host.chart_offer(port_px, &keys, purse);
    if !offer.can {
        return offer.why;
    }
    save["goldPieces"] = serde_json::json!(purse - offer.price);
    EtherHost::chart_bought(chart_isles(save, &keys).len())
}

/// etherHost.js `office(port)` over the save's ledger: the freeport at `at` (its isle's pixel), on the world's day.
pub fn office_of(save: Option<&Value>, port: &str, at: (f64, f64), day: f64) -> dfo_ui_world::naval::yard::EtherOffice {
    let host = crate::hosts::windows::ether::EtherHost { ledger: ledger_of(save) };
    let purse = save.and_then(|s| s["goldPieces"].as_f64()).unwrap_or(0.0);
    host.office(port, at, &isle_keys_near(at.0, at.1, CHART_BUY_PX), day, purse)
}

/// The office's `hear`: every legend's haunt heard on the quay, kept on the save's ledger (`heard`).
pub fn hear_all(save: &mut Value) {
    let heard = &mut save["modData"]["Captain"]["ether"]["heard"];
    if !heard.is_array() {
        *heard = serde_json::json!([]);
    }
    let Some(list) = heard.as_array_mut() else { return };
    for l in &dfo_rulesc::systems::naval::ether_ships::LEGENDS {
        if !list.iter().any(|h| h.as_str() == Some(l.id)) {
            list.push(Value::String(l.id.into()));
        }
    }
}

/// A wild isle's strand within reach (etherHost.js `sites`): the naval host's site.
#[derive(Clone, Debug, PartialEq)]
pub struct StrandSite {
    pub id: String,
    pub px: f64,
    pub py: f64,
    pub seed: u32,
    pub n: u32,
}

/// The day a strand was last gathered (captainLedger.js `gatheredDay`), off the save's `harvested`.
fn gathered_day(save: &Value, key: &str) -> Option<f64> {
    save.pointer("/modData/Captain/ether/harvested").and_then(|h| h.get(key)).and_then(Value::as_f64)
}

fn bare(save: &Value, key: &str, day: f64) -> bool {
    gathered_day(save, key).is_some_and(|d| day - d < HARVEST_DAYS)
}

/// etherHost.js `sites(px, py)`: the strands within HARVEST_REACH_PX of the ship, each a wild isle's that is not bare.
pub fn strand_sites(save: &Value, px: f64, py: f64, day: f64) -> Vec<StrandSite> {
    if !dfo_terrain::ether::in_ether(px.floor() as i32, py.floor() as i32) {
        return Vec::new();
    }
    (dfo_terrain::ether::isles_near(px, py, HARVEST_REACH_PX).into_iter())
        .filter(|((cx, cy), i)| i.good.is_some() && !bare(save, &format!("{cx},{cy}"), day))
        .map(|((cx, cy), i)| StrandSite {
            id: format!("{STRAND_SITE}{cx},{cy}"),
            px: f64::from(i.px),
            py: f64::from(i.py),
            seed: dfo_terrain::ether::ether_hash(&[cx, cy, 1]),
            n: HARVEST_CASKS,
        })
        .collect()
}

/// etherHost.js `gather(siteId)`: a strand's cask hauled, its good minted (STRAND_YIELD by the isle's band) and the
/// strand bare from its first cask (captainLedger.js `gathered` on the save). Answers the cask and its line.
// CLIENT-DECIDES (etherHost.js gather, mintGood): the JS page mints the cask on its own save; done the same here.
// shortcut: `harvested` is not trimmed to ETHER_HARVEST_KEEP.
pub fn gather(save: &mut Value, site: &str, day: f64) -> Option<(Value, String)> {
    let key = site.strip_prefix(STRAND_SITE)?;
    let (a, b) = key.split_once(',')?;
    let (cx, cy): (i32, i32) = (a.parse().ok()?, b.parse().ok()?);
    let good = dfo_terrain::ether::ETHER_GOODS[dfo_terrain::ether::isle_of_cell(cx, cy)?.good?];
    if !bare(save, key, day) {
        save["modData"]["Captain"]["ether"]["harvested"][key] = serde_json::json!(day.floor());
    }
    let x0 = f64::from(dfo_terrain::ether::X0 + cx * dfo_terrain::ether::CELL_PX);
    let band = dfo_arena::wild::ether::ether_band_index(x0 + f64::from(dfo_terrain::ether::CELL_PX) / 2.0);
    let n = STRAND_YIELD[band.min(STRAND_YIELD.len() - 1)];
    let g = dfo_sea::cargo::good_by_id(good)?;
    let item = dfo_sea::cargo::mint_good(crate::itemart::rules(), good, f64::from(n))?;
    let name = isle_by_key(key).map(|i| i.name).unwrap_or_default();
    let unit = if n == 1 { g.unit } else { g.units };
    Some((item.to_value(), format!("{n} {unit} of {} from the strand of {name}.", g.name.to_lowercase())))
}

/// etherHost.js `HARVEST_REACH_PX`, `HARVEST_CASKS`, `STRAND_YIELD`, `HARVEST_DAYS` and `STRAND_SITE`.
pub const HARVEST_REACH_PX: f64 = 1.0;
pub const HARVEST_CASKS: u32 = 3;
pub const STRAND_YIELD: [u32; 4] = [2, 3, 4, 6];
pub const HARVEST_DAYS: f64 = 7.0;
pub const STRAND_SITE: &str = "strand:";

/// etherHost.js `SIGHT_PX` and `CHART_BUY_PX`.
pub const SIGHT_PX: f64 = 3.0;
pub const CHART_BUY_PX: f64 = 40.0;

/// The chart's state for the window.
pub struct Chart(pub ChartWord);

impl EtherChartState for Chart {
    fn word(&self) -> ChartWord {
        self.0.clone()
    }
    // shortcut: the online build has no overworld view to lift into, so the chart's Overworld door stays down.
    fn overworld_shown(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_isles_are_named_as_the_sea_names_them() {
        // ethericSea.js isleByKey over these keys
        for (key, name, kind, px, py) in [
            ("800,249", "Veilhaven", "port", 8068.0, -5185.0),
            ("707,37", "the Drowned Isle", "wild", 7140.0, -7304.0),
            ("749,37", "Cyrysael Anvil", "rock", 7558.0, -7306.0),
            ("784,37", "the Barrow of Quelis", "ruin", 7909.0, -7306.0),
            ("700,74", "the Isle of Maelulume", "wild", 7069.0, -6935.0),
            ("749,74", "Aurelmere Isle", "wild", 7558.0, -6936.0),
            ("763,74", "the Grave of Ithyne", "ruin", 7698.0, -6935.0),
        ] {
            let i = isle_by_key(key).expect(key);
            assert_eq!((i.name.as_str(), i.kind.as_str(), i.px, i.py), (name, kind, px, py), "{key}");
        }
        assert!(isle_by_key("0,0").is_none() && isle_by_key("x").is_none());
        let haven = isle_by_key("800,249").expect("Veilhaven");
        // makeIsle's `good`: a wild isle's Eltheric good, none for a port (its good of the Bay is port_good's)
        assert!(haven.good.is_none() && port_good(8068, -5185).is_some(), "a port makes its good of the Bay");
        assert!(isle_by_key("707,37").and_then(|i| i.good).is_some(), "a wild isle bears an Eltheric good");
    }

    #[test]
    fn isles_near_veilhaven_nearest_first() {
        let near = isles_near(8068, -5185, 40);
        assert_eq!(near.first().map(|i| i.key.as_str()), Some("800,249"));
        assert!(near.iter().all(|i| (i.px - 8068.0).abs().max((i.py + 5185.0).abs()) <= 40.0));
        assert!(isles_near(200, 150, 40).is_empty(), "the Bay has no isles");
    }

    #[test]
    fn a_chart_bought_and_isles_sighted_are_charted_on_the_save() {
        let mut save = json!({ "goldPieces": 100, "modData": { "Captain": { "ether": { "charted": ["800,249"] } } } });
        assert_eq!(buy_chart(&mut save, 8068.0, -5185.0), "You need 150 gold.");
        save["goldPieces"] = json!(1000);
        // ethericSea.js islesNear(8068, -5185, 40): 20 isles, Veilhaven already charted
        assert_eq!(
            buy_chart(&mut save, 8068.0, -5185.0),
            "The harbormaster unrolls a chart of these waters: 19 isles marked on yours."
        );
        assert_eq!(save["goldPieces"], json!(850.0));
        assert_eq!(ledger_of(Some(&save)).charted.len(), 20);
        assert!(buy_chart(&mut save, 8068.0, -5185.0).starts_with("Every isle"));
        let mut fresh = json!({});
        assert_eq!(
            sight(&mut fresh, 7140.0, -7304.0),
            vec!["Land ho! The Drowned Isle. It is on your charts.".to_string()]
        );
        assert!(sight(&mut fresh, 7140.0, -7304.0).is_empty(), "charted once");
        assert!(sight(&mut fresh, 300.0, 300.0).is_empty(), "the Bay");
        assert_eq!(isle_by_key("707,37").unwrap().good.as_deref(), Some("voidsilk"));
        let o = office_of(Some(&save), "Veilhaven", (8068.0, -5185.0), 3.0);
        assert_eq!((o.charted, o.chart.map(|c| c.can)), (20, Some(false)));
        hear_all(&mut fresh);
        // ethericSea.js: 707,37 is a wild isle of voidsilk, the strand worked from its centre
        let sites = strand_sites(&fresh, 7140.0, -7304.0, 5.0);
        assert_eq!(sites.iter().map(|s| (s.id.as_str(), s.n)).collect::<Vec<_>>(), vec![("strand:707,37", 3)]);
        let (cask, line) = gather(&mut fresh, "strand:707,37", 5.0).expect("a cask");
        assert!(line.ends_with("of voidsilk from the strand of the Drowned Isle."), "{line}");
        assert_eq!(cask["stackCount"], json!(STRAND_YIELD[3]), "the Abyss's yield");
        assert!(strand_sites(&fresh, 7140.0, -7304.0, 11.0).is_empty(), "bare for HARVEST_DAYS");
        assert_eq!(strand_sites(&fresh, 7140.0, -7304.0, 12.0).len(), 1);
        assert_eq!(ledger_of(Some(&fresh)).heard.len(), dfo_rulesc::systems::naval::ether_ships::LEGENDS.len());
    }

    #[test]
    fn the_word_carries_the_days_vaults_and_the_events_on_the_shared_clock() {
        use dfo_rulesc::systems::sea::events::{fleet_at, storm_at};
        let w = chart_word(None, (8000.0, -5000.0, 0.0), 0.0).with_events(0.0, 20.0);
        assert!(!w.vaults.is_empty(), "the day's vaults stand");
        assert!(w.vaults.iter().all(|v| dfo_terrain::ether::in_ether(v.x as i32, v.y as i32)));
        // a moment the storm blows and one the fleet sails, off the schedule itself
        let mut t = 0.0;
        while storm_at(t).is_none() {
            t += 60_000.0;
        }
        assert!(w.storm.is_none() || storm_at(0.0).is_some());
        assert!(chart_word(None, (0.0, 0.0, 0.0), 0.0).with_events(t, 0.0).storm.is_some());
        let mut t = 0.0;
        while fleet_at(t).is_none() {
            t += 60_000.0;
        }
        let f = chart_word(None, (0.0, 0.0, 0.0), 0.0).with_events(t, 0.0).fleet.expect("under way");
        assert_eq!(f.name, fleet_at(t).unwrap().name);
    }

    #[test]
    fn the_word_reads_the_save_ledger() {
        let save = json!({ "modData": { "Captain": {
            "log": { "deepest": 14.7, "legends": ["Sorrow's Wake"] },
            "ether": { "charted": ["800,249", "707,37", "nope"], "heard": ["wake", "who"], "crossings": 3,
                       "legends": { "wake": 10 } }
        } } });
        let w = chart_word(Some(&save), (8000.0, -5000.0, 0.5), 11.0);
        assert_eq!(w.charted.len(), 2);
        assert_eq!(w.home.name, "Veilhaven");
        assert_eq!(w.stats, Stats { charted: 2, deepest: 14, crossings: 3, legends: 1 });
        assert_eq!(w.legends.len(), 1);
        assert!(!w.legends[0].sails, "ended yesterday: she has not risen");
        let empty = chart_word(None, (1.0, 2.0, 0.0), 0.0);
        assert!(empty.charted.is_empty() && empty.legends.is_empty() && empty.home.key == "800,249");
    }
}
