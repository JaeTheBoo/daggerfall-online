//! The skies past the Firmament, fed online (pkg-panels-acct): the sworn revenant's stars
//! (src/ui/revenantStarsWindow.js `mountRevenantStarsWindow` over dfo-tail's revenantStars.js law) for `feed.sky`, and
//! the captain's (src/ui/captainTreeWindow.js over the save's `modData.Captain` ledger record) for `feed.captain`.

use dfo_tail::revenant::stars as rs;
use dfo_ui_desk::sky::{tone_life, tone_main, SkyLore, SkyStar, SkyState, SkyTone, SkyWords};
use dfo_ui_world::firmament::{NodeKind, StatLine};
use serde_json::{json, Value};

/// `RVN_SKY_EDGE`.
const RVN_SKY_EDGE: f64 = 820.0;

/// revenantStarsWindow.js NAMES: a star's name, its id where none is written (`rvnStarName`).
fn star_name(id: &str) -> String {
    let n = match id {
        "oath" => "The Oath",
        "b_hp1" => "Grave-Cold Flesh",
        "b_hp2" => "Knitting Bones",
        "b_iron" => "Iron Sinew",
        "b_hp3" => "Hollow Heart",
        "b_deathless" => "Deathless",
        "b_bl1" => "Old Grudge",
        "b_bl2" => "Remembered Wounds",
        "b_relent" => "Relentless",
        "b_bl3" => "Killing Edge",
        "b_rage" => "Bloodrage",
        "g_pow1" => "Grave Whisper",
        "g_pow2" => "Cold Breath",
        "g_focus" => "Dark Focus",
        "g_pow3" => "Deep Well",
        "g_pact" => "Grave Pact",
        "g_hst1" => "Quick Hands",
        "g_hst2" => "Short Breath",
        "g_rite" => "Swift Rite",
        "g_hst3" => "Ready Word",
        "g_wake" => "Awakened Art",
        "r_odd1" => "Road-Wise",
        "r_haul1" => "Deep Pockets",
        "r_far" => "Far-Walker",
        "r_haul2" => "Keen Eye",
        "r_fortune" => "Fortune's Road",
        "r_loy1" => "Bound Word",
        "r_rest1" => "Quick to Mend",
        "r_bound" => "Oathbound",
        "r_rest2" => "Tireless",
        "r_vigil" => "Undying Vigil",
        _ => id,
    };
    n.into()
}

fn aspect(sec: &str) -> &str {
    match sec {
        "blade" => "The Blade",
        "grave" => "The Grave",
        "road" => "The Road",
        s => s,
    }
}

fn pct(a: f64) -> String {
    format!("{}%", (a * 100.0).round())
}

/// `rvnStarStatWords(key, v)`.
fn stat_words(key: &str, v: f64) -> String {
    let sign = if v > 0.0 {
        "+"
    } else if v < 0.0 {
        "-"
    } else {
        ""
    };
    let a = v.abs();
    match key {
        "health" => format!("Health {sign}{}", pct(a)),
        "blows" => format!("Damage {sign}{}", pct(a)),
        "art" => format!("Art strength {sign}{}", pct(a)),
        "haste" => format!("Its art can be used again {} sooner", pct(a)),
        "awaken" => "Learns an art of its kind, if it was born without one".into(),
        "bold" => "Brings back nothing if it returns hurt".into(),
        "odds" => format!("Mission odds {sign}{}", pct(a * dfo_tail::revenant::errands::ODDS_PER)),
        "haul" => format!("Mission gold and materials {sign}{}", pct(a)),
        "road" if v >= 0.0 => format!("Missions {} shorter", pct(a)),
        "road" => format!("Missions {} longer", pct(a)),
        "loyal" => format!("Loyalty losses {} smaller", pct(a)),
        "rest" => format!("Rests {} shorter", pct(a)),
        k => format!("{k} {sign}{}", pct(a)),
    }
}

fn line(k: &str, v: f64) -> StatLine {
    StatLine { text: stat_words(k, v), neg: v < 0.0 || k == "bold", capped: false }
}

fn ids(v: &[String]) -> Value {
    json!(v)
}

fn owned(v: Vec<&'static str>) -> Vec<String> {
    v.into_iter().map(String::from).collect()
}

/// A sworn revenant's sky (`mountRevenantStarsWindow`'s descriptor) over its record in the revenant book.
pub struct RvnSky {
    record: Value,
    stars: Vec<SkyStar>,
    edges: Vec<(String, String)>,
}

impl RvnSky {
    /// The first sworn revenant of the book's list, or none.
    // CLIENT-DECIDES: the JS opens one sworn revenant's sky by its id from the revenant page; the feed holds one sky,
    // the first sworn one listed.
    pub fn of(list: &[Value]) -> Option<RvnSky> {
        let record = list.iter().find(|r| r.get("sworn") == Some(&Value::Bool(true)))?.clone();
        let kind = |k: &str| match k {
            "start" => NodeKind::Start,
            "notable" => NodeKind::Notable,
            "keystone" => NodeKind::Keystone,
            _ => NodeKind::Small,
        };
        let stars = rs::stars()
            .iter()
            .map(|s| SkyStar { id: s.id.into(), kind: kind(s.kind), x: s.pos[0], y: s.pos[1] })
            .collect();
        let edges = rs::star_edges().into_iter().map(|(a, b)| (a.into(), b.into())).collect();
        Some(RvnSky { record, stars, edges })
    }

    /// `rvnStarsOf(record)`: level, xp, next and points.
    fn reading(&self) -> Value {
        rs::stars_of(Some(&self.record))
    }
}

impl SkyState for RvnSky {
    fn label(&self) -> String {
        format!("{}'s Stars", self.record.get("name").and_then(Value::as_str).unwrap_or(""))
    }
    fn stars(&self) -> &[SkyStar] {
        &self.stars
    }
    fn edges(&self) -> &[(String, String)] {
        &self.edges
    }
    fn edge(&self) -> f64 {
        RVN_SKY_EDGE
    }
    fn seed(&self) -> u32 {
        31337
    }
    fn start(&self) -> String {
        "oath".into()
    }
    fn held(&self, h: &[String], points: i64) -> Vec<String> {
        let p = if points == i64::MAX { f64::INFINITY } else { points as f64 };
        owned(rs::held_stars(Some(&ids(h)), p))
    }
    fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>> {
        rs::way_to(Some(&ids(held)), id).map(owned)
    }
    fn takes_back(&self, held: &[String], id: &str) -> Vec<String> {
        owned(rs::takes_back(Some(&ids(held)), id))
    }
    /// AUDIT RVN-STARS S20: a record no longer sworn has no points to set.
    fn points(&self) -> i64 {
        self.reading().get("points").and_then(Value::as_i64).unwrap_or(0)
    }
    /// swornStarsBook `tree`: the companion's stars, else the Oath.
    fn committed(&self) -> Vec<String> {
        match self.record.pointer("/companion/stars").and_then(Value::as_array) {
            Some(a) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
            None => vec!["oath".into()],
        }
    }
    fn name(&self, id: &str) -> String {
        star_name(id)
    }
    /// `rvnStarKindWords`.
    fn kind_words(&self, id: &str) -> String {
        let Some(s) = rs::star_of(id) else { return String::new() };
        let kind = match s.kind {
            "start" => return "Starting star".into(),
            "keystone" => "keystone",
            "notable" => "notable",
            _ => "star",
        };
        format!("{} · {kind}", aspect(s.sec))
    }
    /// `rvnStarLines`.
    fn stat_lines(&self, id: &str) -> Vec<StatLine> {
        rs::star_of(id).map_or_else(Vec::new, |s| s.stats.iter().map(|(k, v)| line(k, *v)).collect())
    }
    /// `rvnSkySummary`, with the side panel's "none" line when nothing is taken.
    fn summary(&self, held: &[String]) -> Vec<StatLine> {
        let s = rs::star_stats(Some(&ids(held)));
        let lines: Vec<StatLine> =
            rs::STAR_STATS.iter().filter(|k| s.get(k) != 0.0).map(|k| line(k, s.get(k))).collect();
        if lines.is_empty() {
            return vec![StatLine {
                text: "No stars taken yet. Start next to the Oath.".into(),
                neg: false,
                capped: false,
            }];
        }
        lines
    }
    /// `rvnStarRefusal`.
    fn refusal(&self, held: &[String], id: &str, points: i64) -> Option<String> {
        rs::star_of(id)?;
        let h = owned(rs::held_stars(Some(&ids(held)), f64::INFINITY));
        if h.iter().any(|x| x == id) {
            return None;
        }
        let way = rs::way_to(Some(&ids(&h)), id).unwrap_or_default();
        if way.is_empty() {
            return Some("This star isn't connected to any star it has taken.".into());
        }
        let left = points - (h.len() as i64 - 1);
        if way.len() as i64 > left {
            let need = way.len();
            let unit = if need == 1 { "point" } else { "points" };
            return Some(format!(
                "Reaching this star costs {need} {unit}. It has {}. It gets one point per level after the first, and \
                 one per rank past the first.",
                left.max(0)
            ));
        }
        None
    }
    // shortcut: the Grave's own violet tone (GRAVE_TONE) is drawn in the Firmament's main tone. Upgrade when SkyTone
    // takes a third ring.
    fn tone(&self, id: &str) -> SkyTone {
        if rs::star_of(id).is_some_and(|s| s.sec == "road") {
            tone_life()
        } else {
            tone_main()
        }
    }
    fn chips(&self, pending: &[String]) -> Vec<String> {
        let c = self.reading();
        let points = self.points();
        let left = points - (pending.len() as i64 - 1);
        let of = match c.get("next").and_then(Value::as_f64) {
            None => "max".to_string(),
            Some(next) => {
                format!("{} of {} XP", c.get("xp").and_then(Value::as_f64).unwrap_or(0.0).round(), next.round())
            }
        };
        vec![
            format!("Level {} {of}", c.get("level").and_then(Value::as_i64).unwrap_or(1)),
            format!("* {} of {points}", left.max(0)),
        ]
    }
    fn figures(&self) -> Vec<(String, f64, f64)> {
        vec![("THE BLADE".into(), 0.0, -700.0), ("THE GRAVE".into(), 606.0, 350.0), ("THE ROAD".into(), -606.0, 350.0)]
    }
    fn words(&self) -> SkyWords {
        SkyWords {
            forget: "Discard changes".into(),
            forgot: "Changes discarded.".into(),
            accept: "Accept".into(),
            summary: "Summary".into(),
            home: "Oath".into(),
            close: "Close".into(),
            hint: "Click a star to take it and the stars on the way to it - Right-click to remove - Drag to pan - \
                   Scroll to zoom - H: back to the Oath"
                .into(),
            unaccepted: "You have unaccepted changes. Press Accept to keep them, or close again to discard them."
                .into(),
            set: "Stars saved.".into(),
            start_tip: "Every sworn revenant starts with the Oath. Take a star next to it.".into(),
            back: "Right-click to remove.".into(),
            no_points: Some(
                "It gains one point for each level after the first. It earns experience from fights won at your side \
                 and from missions."
                    .into(),
            ),
        }
    }
    fn accept_n(&self, n: usize) -> String {
        format!("Accept ({n})")
    }
    fn back_many(&self, n: usize) -> String {
        if n == 1 {
            "Right-click to remove it and the star after it.".into()
        } else {
            format!("Right-click to remove it and the {n} stars after it.")
        }
    }
    fn take(&self, n: usize) -> String {
        format!("Click to take: {n} {}.", if n == 1 { "point" } else { "points" })
    }
    // shortcut: rvnArtNote (revenantArts.js artOf/drawArt/taughtArt) and swornStarsRefusal are not said.
    fn lore(&self) -> SkyLore {
        SkyLore {
            head: Some("What its stars do".into()),
            parts: vec![
                ("The Blade".into(), "Its body: health and damage.".into()),
                (
                    "The Grave".into(),
                    "Its art: how strong it is, how often it can use it, and an art for a revenant born without one."
                        .into(),
                ),
                ("The Road".into(), "Missions and loyalty: mission odds, loot, travel time, loyalty and rest.".into()),
            ],
            notes: vec![
                "Changing its stars is free, but not while it's away. Its health and damage change at once.".into()
            ],
        }
    }
}

/// The captain's sky from the save's ledger record (captainLedger.js `restoreSaveData`: `modData.Captain`'s log and
/// tree, the tree held as the law and the log allow).
pub fn captain_of(e: &Value, accepted: Option<&[String]>) -> Option<dfo_ui_desk::captain::CaptainSkyData> {
    use dfo_sysb::naval::captain_tree as ct;
    let r = e.pointer("/modData/Captain")?;
    let log = r.get("log").cloned().unwrap_or(Value::Null);
    let c = ct::captain_of(&log);
    let info =
        dfo_ui_desk::captain::CaptainInfo { xp: c.xp, level: c.level as i64, points: c.points as i64, next: c.next };
    // captainLedger setTree: the accepted tree over the ledger's, held by the same law
    let accepted = accepted.map(|a| json!(a));
    let tree = ct::held_stars(accepted.as_ref().or(r.get("tree")).unwrap_or(&json!(["helm"])), c.points as f64);
    Some(crate::panels::desk::captain_data(info, tree.into_iter().map(String::from).collect()))
}
