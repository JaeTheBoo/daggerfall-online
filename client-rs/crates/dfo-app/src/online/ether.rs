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
    ChartWord { px: at.0, py: at.1, yaw: at.2, charted, home, legends, stats, pvp: true, ..Default::default() }
}

/// seaVenturesHost.js `chartWord(now)` (with `eventsWord`): the open sea's marks on the chart at the shared clock
/// `now_ms` while the sea is `live` - the day's vaults (seaVaults.js seaVaultPicks over the relay's day), the Aether storm
/// blowing and the treasure fleet under way (seaEvents.js stormAt/stormEye, fleetAt/fleetPlace), `down` the hub's word
/// on a sailing whose flagship is sunk.
// shortcut: a vault's padlock and crows (the hub's `_wdunLocks`, `_wdunCrows`) read none; feed them when the hub's
// hall words reach the chart.
pub fn sea_marks(mut w: ChartWord, now_ms: f64, live: bool, down: impl Fn(f64) -> bool) -> ChartWord {
    use dfo_rulesc::systems::sea::events::{fleet_at, fleet_place, storm_at, storm_eye};
    use dfo_rulesc::systems::sea::vaults::{sea_vault_picks, Ruin};
    use dfo_ui_world::etherchart::{Fleet, Storm, Vault};
    w.pvp = live;
    let ruin_of = |cx: i32, cy: i32| {
        let i = isle_of_cell(cx, cy).filter(|i| i.kind == Kind::Ruin)?;
        Some(Ruin { px: f64::from(i.px), py: f64::from(i.py), name: isle_name(cx, cy, i.kind) })
    };
    let day = (now_ms / dfo_wire::relay::limits::WDUN_DAY_MS as f64).floor();
    w.vaults = if live { sea_vault_picks(day, &ruin_of) } else { Vec::new() }
        .into_iter()
        .map(|v| Vault { name: v.name, x: v.x, y: v.y, locked: false, crows: false })
        .collect();
    w.storm = storm_at(now_ms).map(|s| {
        let (x, y) = storm_eye(&s, now_ms);
        Storm { x, y, r: s.r }
    });
    w.fleet = fleet_at(now_ms).map(|f| {
        let (x, y, yaw) = fleet_place(&f, now_ms);
        Fleet { x, y, yaw, sunk: down(f.n), name: f.name.clone(), from: f.from, to: f.to }
    });
    w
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
        // etherChartWindow.js ISLE-TRADE: a port's good of the Bay off its pixel's key (tradeGoods.js isleGood)
        good: (i.kind == Kind::Port).then(|| port_good(i.px, i.py)).flatten(),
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

/// The chart's state for the window.
pub struct Chart(pub ChartWord);

impl EtherChartState for Chart {
    fn word(&self) -> ChartWord {
        self.0.clone()
    }
    /// etherChartWindow.js ETHER-OW: the Overworld door stands (travelView.js TRAVEL_VIEW_BUTTON); its press is the
    /// windows' (`hosts/windows/ether.rs` overworld).
    fn overworld_shown(&self) -> bool {
        true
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
        assert_eq!(haven.good, port_good(8068, -5185), "a port makes its good of the Bay");
        assert!(haven.good.is_some() && isle_by_key("707,37").and_then(|i| i.good).is_none(), "a wild isle none");
    }

    #[test]
    fn isles_near_veilhaven_nearest_first() {
        let near = isles_near(8068, -5185, 40);
        assert_eq!(near.first().map(|i| i.key.as_str()), Some("800,249"));
        assert!(near.iter().all(|i| (i.px - 8068.0).abs().max((i.py + 5185.0).abs()) <= 40.0));
        assert!(isles_near(200, 150, 40).is_empty(), "the Bay has no isles");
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
        assert!(Chart(empty).overworld_shown());
    }

    #[test]
    fn the_open_sea_marks_its_vaults_storm_and_fleet() {
        use dfo_rulesc::systems::sea::events::{fleet_at, storm_at};
        // seaVenturesHost.js chartWord: live, the day's vaults; the storm and the fleet by the clock
        let now =
            (0..400).map(|h| 1.8e12 + f64::from(h) * 9e5).find(|t| storm_at(*t).is_some() && fleet_at(*t).is_some());
        let now = now.expect("a moment with a storm and a fleet");
        let w = sea_marks(chart_word(None, (0.0, 0.0, 0.0), 0.0), now, true, |_| true);
        assert!(w.pvp && !w.vaults.is_empty() && w.storm.is_some());
        assert!(w.vaults.iter().all(|v| v.x < 8000.0 && v.y < 0.0), "the vaults lie past the Bay");
        assert!(w.fleet.as_ref().is_some_and(|f| f.sunk && !f.name.is_empty()));
        let off = sea_marks(chart_word(None, (0.0, 0.0, 0.0), 0.0), now, false, |_| false);
        assert!(!off.pvp && off.vaults.is_empty());
    }
}
