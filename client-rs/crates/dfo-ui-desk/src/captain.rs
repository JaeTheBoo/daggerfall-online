//! The captain's stars (`src/ui/captainTreeWindow.js`): the captain's sky as the [sky window](crate::sky) draws it,
//! its words, its tones and its wheel. The Master, to the left, in the Firmament's life-ring verdigris; the
//! Commander, to the right, in its battle-ring brass.
//!
//! Nothing here decides what may be set. The sky's stars, lines and the captain's level come in as plain data
//! ([`CaptainSkyData`]) and the law (`src/systems/naval/captainTree.js`: what is held, the way to a star, what taking one
//! back takes with it, the stars' sums) is asked through [`CaptainLaw`], which the world fills.

use dfo_ui_world::firmament::{NodeKind, StatLine};
use dfo_ui_world::naval::thousands;

use crate::sky::{tone_life, tone_main, SkyLore, SkyStar, SkyState, SkyTone, SkyWords, StartPicture};

/// The sky's own edge: the outer keystones and the halves' names.
pub const CAPTAIN_SKY_EDGE: f64 = 720.0;

/// A star of the captain's sky, as `CAPTAIN_STARS` lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptainStar {
    pub id: String,
    /// `helm`, `master` or `commander`.
    pub sec: String,
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
    /// Its stats as `CAPTAIN_STATS` keys and shares (a count for `boarders`).
    pub stats: Vec<(String, f64)>,
}

/// The captain's standing (`captainOf`): experience, level, star points, and the experience of the next level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaptainInfo {
    pub xp: f64,
    pub level: i64,
    pub points: i64,
    pub next: Option<f64>,
}

/// What the world hands the window: the sky, the captain, and the ledger's tree.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptainSkyData {
    pub stars: Vec<CaptainStar>,
    /// Every line, `(a, b)` once each (`CAPTAIN_EDGES`).
    pub edges: Vec<(String, String)>,
    pub captain: CaptainInfo,
    /// The ledger's tree (`ledger.tree()`).
    pub committed: Vec<String>,
}

/// The captain tree's law (`src/systems/naval/captainTree.js`), filled by the world.
pub trait CaptainLaw {
    /// `heldStars(ids, points)`: `ids` made whole within `points` (`i64::MAX` for no limit).
    fn held(&self, ids: &[String], points: i64) -> Vec<String>;
    /// `wayTo`: the stars on the shortest way to `id`, or `None` where none joins.
    fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>>;
    /// `takesBack`: `id` and every star joined to the Helm only through it.
    fn takes_back(&self, held: &[String], id: &str) -> Vec<String>;
    /// `starStats`: the sky's sums, in `CAPTAIN_STATS` order.
    fn star_stats(&self, held: &[String]) -> Vec<(String, f64)>;
}

/// Each star's name - its id where none is written.
pub fn star_name(id: &str) -> String {
    let n = match id {
        "helm" => "The Helm",
        "m_way1" => "Trimmed Sheets",
        "m_way2" => "Full and By",
        "m_clean" => "Clean Bottom",
        "m_way3" => "Studding Sails",
        "m_wind" => "Master of the Wind",
        "m_oar1" => "Stroke Oar",
        "m_turn1" => "Lee Helm",
        "m_quick" => "Quick in Stays",
        "m_oar2" => "Double-Banked Oars",
        "m_hold1" => "Tight Stowage",
        "m_hold2" => "Dunnage and Ballast",
        "m_deep" => "Deep Hold",
        "m_trade1" => "Harbor Bargains",
        "m_prince" => "Merchant Prince",
        "m_hull1" => "Doubled Planking",
        "m_rep1" => "Carpenter's Mate",
        "m_oak" => "Heart of Oak",
        "m_hull2" => "Copper Sheathing",
        "m_iron" => "Ironsides",
        "c_rel1" => "Gun Drill",
        "c_rel2" => "Powder Monkeys",
        "c_drill" => "Smart Gun Crews",
        "c_harm1" => "Double-Shotted",
        "c_line" => "Ship of the Line",
        "c_aim1" => "Gun Captain",
        "c_aim2" => "Quoin and Handspike",
        "c_long" => "Long Shot",
        "c_harm2" => "Between Wind and Water",
        "c_shot1" => "The Shot Locker",
        "c_grape" => "Canister and Grape",
        "c_chain" => "Bar and Chain",
        "c_hot" => "Hot Shot Furnace",
        "c_board1" => "Boarding Pikes",
        // the ram's star; its id is the save's
        "c_ram1" => "Long Lines",
        "c_irons" => "Grappling Irons",
        "c_board2" => "Cutlass Drill",
        "c_creed" => "Boarders Away",
        _ => return id.to_string(),
    };
    n.to_string()
}

/// What a star is, as its card says it: "The Master · notable".
pub fn star_kind_words(star: Option<&CaptainStar>) -> String {
    let Some(s) = star else { return String::new() };
    if s.kind == NodeKind::Start {
        return "Starting star".into();
    }
    let half = if s.sec == "master" { "The Master" } else { "The Commander" };
    let kind = match s.kind {
        NodeKind::Keystone => "keystone",
        NodeKind::Notable => "notable",
        _ => "star",
    };
    format!("{half} · {kind}")
}

fn stat_label(key: &str) -> Option<&'static str> {
    Some(match key {
        "way" => "Speed under sail",
        "oars" => "Speed under oars",
        "turn" => "Turning speed",
        "cargo" => "Cargo capacity",
        "hull" => "Hull and sail strength",
        "repair" => "Crew repair speed",
        "trade" => "Better exchange prices",
        "harm" => "Gun damage",
        "reload" => "Gun reload speed",
        "aim" => "Gun accuracy",
        "grape" => "Grapeshot crew damage",
        "chain" => "Chain shot sail damage",
        "heated" => "Heated shot fire chance",
        "boarders" => "Boarding party size",
        "reach" => "Grapple reach",
        _ => return None,
    })
}

/// JS `Math.round` (halves up).
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// A stat's line: "Speed under sail +6%"; boarders a count, the reload quicker or slower.
pub fn star_stat_words(key: &str, v: f64) -> String {
    let sign = if v > 0.0 {
        "+"
    } else if v < 0.0 {
        "-"
    } else {
        ""
    };
    let a = v.abs();
    let pct = js_round(a * 100.0);
    if key == "reload" {
        return format!("Guns reload {pct}% {}", if v >= 0.0 { "faster" } else { "slower" });
    }
    let n = if key == "boarders" { format!("{sign}{}", js_round(a)) } else { format!("{sign}{pct}%") };
    format!("{} {n}", stat_label(key).unwrap_or(key))
}

/// A star's lines: its stats in words, a price (a stat under 0) marked.
pub fn star_lines(star: Option<&CaptainStar>) -> Vec<StatLine> {
    star.map_or(Vec::new(), |s| {
        s.stats.iter().map(|(k, v)| StatLine { text: star_stat_words(k, *v), neg: *v < 0.0, capped: false }).collect()
    })
}

/// The window's sky: the world's data and the law it asks.
pub struct CaptainSky<'a> {
    pub data: CaptainSkyData,
    pub law: &'a dyn CaptainLaw,
    stars: Vec<SkyStar>,
}

impl<'a> CaptainSky<'a> {
    pub fn new(data: CaptainSkyData, law: &'a dyn CaptainLaw) -> CaptainSky<'a> {
        let stars = data.stars.iter().map(|s| SkyStar { id: s.id.clone(), kind: s.kind, x: s.x, y: s.y }).collect();
        CaptainSky { data, law, stars }
    }

    fn star(&self, id: &str) -> Option<&CaptainStar> {
        self.data.stars.iter().find(|s| s.id == id)
    }
}

impl SkyState for CaptainSky<'_> {
    fn label(&self) -> String {
        "The Captain's Stars".into()
    }
    fn stars(&self) -> &[SkyStar] {
        &self.stars
    }
    fn edges(&self) -> &[(String, String)] {
        &self.data.edges
    }
    fn edge(&self) -> f64 {
        CAPTAIN_SKY_EDGE
    }
    fn seed(&self) -> u32 {
        17101
    }
    fn start(&self) -> String {
        "helm".into()
    }
    fn held(&self, ids: &[String], points: i64) -> Vec<String> {
        self.law.held(ids, points)
    }
    fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>> {
        self.law.way_to(held, id)
    }
    fn takes_back(&self, held: &[String], id: &str) -> Vec<String> {
        self.law.takes_back(held, id)
    }
    fn points(&self) -> i64 {
        self.data.captain.points
    }
    fn committed(&self) -> Vec<String> {
        self.data.committed.clone()
    }
    fn name(&self, id: &str) -> String {
        star_name(id)
    }
    fn kind_words(&self, id: &str) -> String {
        star_kind_words(self.star(id))
    }
    fn stat_lines(&self, id: &str) -> Vec<StatLine> {
        star_lines(self.star(id))
    }
    /// `skySummary`; with nothing taken, the side panel's "none" line.
    fn summary(&self, held: &[String]) -> Vec<StatLine> {
        let lines: Vec<StatLine> = self
            .law
            .star_stats(held)
            .into_iter()
            .filter(|(_, v)| *v != 0.0)
            .map(|(k, v)| StatLine { text: star_stat_words(&k, v), neg: v < 0.0, capped: false })
            .collect();
        if lines.is_empty() {
            return vec![StatLine {
                text: "No stars taken yet. Start next to the Helm.".into(),
                neg: false,
                capped: false,
            }];
        }
        lines
    }
    /// `starRefusal`: why `id` cannot be set now, in words; `None` when it can.
    fn refusal(&self, held: &[String], id: &str, points: i64) -> Option<String> {
        if self.star(id).is_none() {
            return Some("Unknown star.".into());
        }
        let h = self.law.held(held, i64::MAX);
        if h.iter().any(|x| x == id) {
            return None;
        }
        let way = self.law.way_to(&h, id).unwrap_or_default();
        if way.is_empty() {
            return Some("This star isn't connected to any of your stars.".into());
        }
        let left = points - (h.len() as i64 - 1);
        if way.len() as i64 > left {
            let need = way.len();
            let unit = if need == 1 { "point" } else { "points" };
            return Some(format!(
                "Reaching this star costs {need} {unit}. You have {}. You get one point per captain level after the first.",
                left.max(0)
            ));
        }
        None
    }
    fn tone(&self, id: &str) -> SkyTone {
        if self.star(id).is_some_and(|s| s.sec == "master") {
            tone_life()
        } else {
            tone_main()
        }
    }
    fn chips(&self, pending: &[String]) -> Vec<String> {
        let c = self.data.captain;
        let left = c.points - (pending.len() as i64 - 1);
        let of = match c.next {
            None => "max".to_string(),
            Some(next) => format!("{} of {} XP", thousands(c.xp), thousands(next)),
        };
        vec![format!("Level {} {of}", c.level), format!("* {} of {}", left.max(0), c.points)]
    }
    fn figures(&self) -> Vec<(String, f64, f64)> {
        vec![("THE MASTER".into(), -440.0, -660.0), ("THE COMMANDER".into(), 440.0, -660.0)]
    }
    fn words(&self) -> SkyWords {
        SkyWords {
            forget: "Discard changes".into(),
            forgot: "Changes discarded.".into(),
            accept: "Accept".into(),
            summary: "Summary".into(),
            home: "Helm".into(),
            close: "Close".into(),
            hint: "Click a star to take it and the stars on the way to it - Right-click to remove - Drag to pan - \
                   Scroll to zoom - H: back to the Helm"
                .into(),
            unaccepted: "You have unaccepted changes. Press Accept to keep them, or close again to discard them."
                .into(),
            set: "Stars saved. They apply to all of your ships.".into(),
            start_tip: "Everyone starts with the Helm. Take a star next to it.".into(),
            back: "Right-click to remove.".into(),
            no_points: Some(
                "You gain one point for each captain level after the first. Earn experience at sea: sink or capture \
                 a ship, finish a contract, or simply sail."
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
        let mut notes = vec!["Stars apply to all of your ships. Removing or changing stars is free.".to_string()];
        if self.data.captain.level < 3 {
            notes.push(
                "From level 3, shipwrights can refit a ship past grade III with Steel. Each later metal, up to \
                 Daedric, needs a higher level."
                    .into(),
            );
        }
        SkyLore {
            head: Some("What your stars do".into()),
            parts: vec![
                ("The Master".into(), "Seamanship: sails, oars, steering, cargo, trade and repairs.".into()),
                (
                    "The Commander".into(),
                    "Combat: gun reload and accuracy, grapeshot, chain shot and heated shot, and boarding.".into(),
                ),
            ],
            notes,
        }
    }
    fn start_picture(&self) -> StartPicture {
        StartPicture::Helm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky::SkyWindow;

    /// A line Helm - a - b, one point each; the master half on `a`.
    struct Line;
    impl CaptainLaw for Line {
        fn held(&self, ids: &[String], _: i64) -> Vec<String> {
            let mut v = vec!["helm".to_string()];
            v.extend(["m_way1", "c_rel1"].iter().filter(|k| ids.iter().any(|i| i == *k)).map(|k| k.to_string()));
            v
        }
        fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>> {
            match id {
                "m_way1" => Some(vec![id.into()]),
                "c_rel1" if held.iter().any(|h| h == "m_way1") => Some(vec![id.into()]),
                "c_rel1" => Some(vec!["m_way1".into(), id.into()]),
                _ => None,
            }
        }
        fn takes_back(&self, _: &[String], id: &str) -> Vec<String> {
            vec![id.into()]
        }
        fn star_stats(&self, held: &[String]) -> Vec<(String, f64)> {
            let n = held.iter().filter(|h| *h == "m_way1").count() as f64;
            vec![("way".into(), 0.03 * n), ("reload".into(), 0.0), ("boarders".into(), -1.0)]
        }
    }

    fn data(points: i64, level: i64) -> CaptainSkyData {
        let st = |id: &str, sec: &str, kind, x| CaptainStar {
            id: id.into(),
            sec: sec.into(),
            kind,
            x,
            y: 0.0,
            stats: vec![("way".into(), 0.03)],
        };
        CaptainSkyData {
            stars: vec![
                st("helm", "helm", NodeKind::Start, 0.0),
                st("m_way1", "master", NodeKind::Small, -100.0),
                st("c_rel1", "commander", NodeKind::Notable, 100.0),
            ],
            edges: vec![("helm".into(), "m_way1".into()), ("m_way1".into(), "c_rel1".into())],
            captain: CaptainInfo { xp: 1234.0, level, points, next: Some(2500.0) },
            committed: vec!["helm".into()],
        }
    }

    #[test]
    fn stat_words_keep_the_js_forms() {
        assert_eq!(star_stat_words("way", 0.06), "Speed under sail +6%");
        assert_eq!(star_stat_words("oars", -0.12), "Speed under oars -12%");
        assert_eq!(star_stat_words("boarders", 2.0), "Boarding party size +2");
        assert_eq!(star_stat_words("reload", 0.1), "Guns reload 10% faster");
        assert_eq!(star_stat_words("reload", -0.05), "Guns reload 5% slower");
        assert_eq!(star_stat_words("odd", 0.5), "odd +50%");
        assert_eq!(star_name("c_ram1"), "Long Lines");
        assert_eq!(star_name("nope"), "nope");
    }

    #[test]
    fn kinds_tones_and_chips() {
        let law = Line;
        let s = CaptainSky::new(data(1, 2), &law);
        assert_eq!(s.kind_words("helm"), "Starting star");
        assert_eq!(s.kind_words("c_rel1"), "The Commander · notable");
        assert_eq!(s.kind_words("m_way1"), "The Master · star");
        assert_eq!(s.tone("m_way1"), tone_life());
        assert_eq!(s.tone("c_rel1"), tone_main());
        assert_eq!(s.chips(&["helm".into()]), vec!["Level 2 1,234 of 2,500 XP", "* 1 of 1"]);
        assert_eq!(s.lore().notes.len(), 2, "the ore note under level 3");
        assert_eq!(CaptainSky::new(data(4, 5), &law).lore().notes.len(), 1);
    }

    #[test]
    fn refusals_say_why() {
        let law = Line;
        let s = CaptainSky::new(data(1, 2), &law);
        let h = vec!["helm".to_string()];
        assert_eq!(s.refusal(&h, "m_way1", 1), None);
        assert_eq!(
            s.refusal(&h, "c_rel1", 1).as_deref(),
            Some("Reaching this star costs 2 points. You have 1. You get one point per captain level after the first.")
        );
        assert_eq!(s.refusal(&h, "ghost", 1).as_deref(), Some("Unknown star."));
    }

    #[test]
    fn summary_drops_zeroes_and_says_none() {
        let law = Line;
        let s = CaptainSky::new(data(1, 2), &law);
        let l = s.summary(&["helm".into(), "m_way1".into()]);
        assert_eq!(
            l.iter().map(|l| (l.text.as_str(), l.neg)).collect::<Vec<_>>(),
            vec![("Speed under sail +3%", false), ("Boarding party size -1", true)]
        );
    }

    #[test]
    fn the_window_takes_through_the_law() {
        let law = Line;
        let s = CaptainSky::new(data(2, 3), &law);
        let mut w = SkyWindow::new(&s, 1280.0, 720.0, false);
        w.take(&s, "c_rel1");
        assert_eq!(w.pending, vec!["helm", "m_way1", "c_rel1"]);
        assert_eq!(s.start_picture(), StartPicture::Helm);
        let img = w.paint_sky(&s);
        assert_eq!((img.width, img.height), (1280, 720));
    }
}
