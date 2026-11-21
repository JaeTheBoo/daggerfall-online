//! The skies past the Firmament, fed online (pkg-panels-acct): the sworn revenant's stars
//! (src/ui/revenantStarsWindow.js `mountRevenantStarsWindow` over dfo-tail's revenantStars.js law) for `feed.sky`, and
//! the captain's (src/ui/captainTreeWindow.js over the save's `modData.Captain` ledger record) for `feed.captain`.

use dfo_tail::revenant::stars as rs;
use dfo_ui_desk::sky::{tone_grave, tone_life, tone_main, SkyLore, SkyStar, SkyState, SkyTone, SkyWords};
use dfo_ui_world::firmament::{NodeKind, StatLine};
use serde_json::{json, Value};

use dfo_scenerules::ui::top::revenant_stars_window as words;

fn line(k: &str, v: f64) -> StatLine {
    StatLine { text: words::rvn_star_stat_words(k, v), neg: v < 0.0 || k == "bold", capped: false }
}

fn ids(v: &[String]) -> Value {
    json!(v)
}

fn owned(v: Vec<&'static str>) -> Vec<String> {
    v.into_iter().map(String::from).collect()
}

/// revenantCompanions.js `swornStarsRefusal`: why its sky may not change now (no longer sworn, or away on a mission).
fn sworn_stars_refusal(r: &Value) -> Option<String> {
    if r.get("sworn") != Some(&Value::Bool(true)) {
        return Some("It is no longer sworn to you.".into());
    }
    (dfo_tail::revenant::companions::state_of(Some(r)) == "errand")
        .then(|| "It's away on a mission. Set its stars when it returns.".into())
}

/// A sworn revenant's sky (`mountRevenantStarsWindow`'s descriptor) over its record in the revenant book.
pub struct RvnSky {
    record: Value,
    stars: Vec<SkyStar>,
    edges: Vec<(String, String)>,
}

impl RvnSky {
    /// Every sworn revenant's sky in the book's list, by its id (firmamentOver.js:revenantStarsOver opens one by id).
    pub fn all(list: &[Value]) -> Vec<(String, RvnSky)> {
        let sworn = list.iter().filter(|r| r.get("sworn") == Some(&Value::Bool(true)));
        sworn.map(|r| (r.get("id").and_then(Value::as_str).unwrap_or("").to_string(), RvnSky::of(r.clone()))).collect()
    }

    /// One revenant record's sky.
    pub fn of(record: Value) -> RvnSky {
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
        RvnSky { record, stars, edges }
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
        words::RVN_SKY_EDGE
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
        words::rvn_star_name(id)
    }
    /// `rvnStarKindWords`.
    fn kind_words(&self, id: &str) -> String {
        let star = rs::star_of(id).map(|s| json!({ "kind": s.kind, "sec": s.sec }));
        words::rvn_star_kind_words(star.as_ref())
    }
    /// `rvnStarLines`.
    fn stat_lines(&self, id: &str) -> Vec<StatLine> {
        rs::star_of(id).map_or_else(Vec::new, |s| s.stats.iter().map(|(k, v)| line(k, *v)).collect())
    }
    /// `rvnSkySummary`, with the side panel's "none" line when nothing is taken.
    fn summary(&self, held: &[String]) -> Vec<StatLine> {
        let lines: Vec<StatLine> = words::rvn_sky_summary(Some(&ids(held)))
            .into_iter()
            .map(|l| StatLine { text: l.text, neg: l.neg, capped: false })
            .collect();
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
        words::rvn_star_refusal(Some(&ids(held)), id, points as f64)
    }
    /// revenantStarsWindow.js tones: the road verdigris, the Grave its own violet, the rest the main brass.
    fn tone(&self, id: &str) -> SkyTone {
        match rs::star_of(id).map(|s| s.sec) {
            Some("road") => tone_life(),
            Some("grave") => tone_grave(),
            _ => tone_main(),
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
            // rvnArtNote: its art (born, awakened or the one Awakened Art would teach), then the price of a change
            notes: [
                words::rvn_art_note(Some(&self.record)),
                "Changing its stars is free, but not while it's away. Its health and damage change at once.".into(),
                sworn_stars_refusal(&self.record).unwrap_or_default(),
            ]
            .into_iter()
            .filter(|n| !n.is_empty())
            .collect(),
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

#[cfg(test)]
mod stars_tests {
    use super::*;

    #[test]
    fn the_stars_speak_the_window_words_and_its_refusal() {
        let list = [json!({ "id": "r1", "name": "Grushnak", "sworn": true, "mobileType": 7, "companion": {} })];
        let all = RvnSky::all(&list);
        assert_eq!(all.len(), 1);
        let sky = RvnSky::of(list[0].clone());
        assert_eq!(sky.name("b_hp1"), "Grave-Cold Flesh");
        assert_eq!(sky.tone("g_pow1"), tone_grave());
        assert_eq!(sky.tone("b_hp1"), tone_main());
        assert_eq!(sky.kind_words("oath"), "Starting star");
        assert_eq!(sky.refusal(&["oath".into()], "nowhere", 3).as_deref(), Some("Unknown star."));
        assert_eq!(sworn_stars_refusal(&json!({ "sworn": false })).as_deref(), Some("It is no longer sworn to you."));
        assert_eq!(sworn_stars_refusal(&list[0]), None);
    }

    #[test]
    fn a_companions_stars_open_its_own_sky() {
        let list = [
            json!({ "id": "r1", "name": "Grushnak", "sworn": true, "mobileType": 7, "companion": {} }),
            json!({ "id": "r2", "name": "Velka", "sworn": true, "mobileType": 7, "companion": {} }),
        ];
        let rvn_skies = RvnSky::all(&list).into_iter().map(|(id, s)| (id, Box::new(s) as _)).collect();
        let feed = crate::panels::feed::Feed { rvn_skies, ..Default::default() };
        assert_eq!(feed.sky_now().map(|s| s.label()).as_deref(), Some("Grushnak's Stars"));
        *feed.sky_pick.borrow_mut() = Some("r2".into());
        assert_eq!(feed.sky_now().map(|s| s.label()).as_deref(), Some("Velka's Stars"));
    }
}
