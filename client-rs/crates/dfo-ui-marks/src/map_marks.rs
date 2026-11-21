//! The world map's and the compass's marks past quests: the raids (`src/ui/eventMapMarks.js`: a town under attack,
//! its tip, the tip's place beside the pointer), the fissures (`src/ui/fissureMapMark.js`, read as raid marks with their
//! heart), the sea serpent's ink (`src/ui/serpentMapMark.js`), the gathering nodes and fires on the compass
//! (`src/ui/nodeMarks.js`), the boats (`src/ui/boatMarks.js`) and the ore tip (`src/ui/oreMapTip.js`).
//!
//! Whether a raid is on, how many it must drive off, the ore tables, a region's signature and a fact's witnesses are
//! the rules' (src/systems/raidingParties.js, src/net/nodeLaw.js): the host hands their answers in. The marks are words, colours and
//! points; the map and compass draw them.

use crate::quest::Tip;

pub const RAID_MARK_CSS: &str = "#d8284b";
pub const RAID_LEGEND_TEXT: &str = "Town under attack";
pub const RAID_TIP_TITLE: &str = "Raiding Party";
pub const TIP_LINES_MAX: usize = 5;
pub const TIP_TEXT_MAX: usize = 80;
pub const SEAT_TIP_TEXT_MAX: usize = 160;
pub const TOWN_TIP_LINES_MAX: usize = 7;
pub const RAID_HIT_PX: f64 = 16.0;

/// `clockText`: a minute of the day as "HH:MM".
pub fn clock_text(minute: f64) -> String {
    let m = ((minute.floor() as i64 % 1440) + 1440) % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// `raidPartyWord`: the party's kind, capitalised (0 knights, 1 bandits, else orcs).
pub fn raid_party_word(kind: i32) -> &'static str {
    match kind {
        1 => "Bandits",
        0 => "Knights",
        _ => "Orcs",
    }
}

/// A raid as the map shows it: the rules decided it is on; `killed` and `target` already in deaths (a Standard's
/// count multiplied), the relay's count preferred where it has one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RaidView {
    pub key: String,
    pub px: i64,
    pub py: i64,
    pub town: String,
    pub region: String,
    pub kind: i32,
    pub killed: i64,
    pub target: i64,
    pub end_minute: f64,
    /// The end in the player's own time ("7:40 pm"), when the host knows it.
    pub local_end: Option<String>,
}

/// A map mark: its key, pixel, label and tip.
#[derive(Debug, Clone, PartialEq)]
pub struct MapMark {
    pub key: String,
    pub px: i64,
    pub py: i64,
    pub label: String,
    pub tip: Option<Tip>,
    /// A fissure's heart.
    pub heart: bool,
}

/// `raidMapMarks`.
pub fn raid_map_marks(raids: &[RaidView]) -> Vec<MapMark> {
    raids
        .iter()
        .map(|r| {
            let town = if r.town.is_empty() { "A town".to_string() } else { r.town.clone() };
            let mut lines = vec![
                if r.region.is_empty() { town.clone() } else { format!("{town}, {}", r.region) },
                format!("{} attacking", raid_party_word(r.kind)),
            ];
            if r.killed > 0 && r.target > 0 {
                lines.push(format!("{} of {} driven off", r.killed.min(r.target), r.target));
            }
            lines.push(match &r.local_end {
                Some(l) => format!("Withdraws at {l} your time"),
                None => format!("Withdraws at {}", clock_text(r.end_minute)),
            });
            MapMark {
                key: r.key.clone(),
                px: r.px,
                py: r.py,
                label: format!("{town} - under attack"),
                tip: Some(Tip { title: RAID_TIP_TITLE.into(), lines }),
                heart: false,
            }
        })
        .collect()
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// `readTip`: a tip held to its limits; none without a title.
pub fn read_tip(tip: &Tip, text_max: usize, lines_max: usize) -> Option<Tip> {
    let title = cut(&tip.title, TIP_TEXT_MAX);
    if title.is_empty() {
        return None;
    }
    let lines = tip.lines.iter().take(lines_max).map(|l| cut(l, text_max)).filter(|l| !l.is_empty()).collect();
    Some(Tip { title, lines })
}

/// `tipKey`.
pub fn tip_key(tip: Option<&Tip>) -> String {
    tip.map_or(String::new(), |t| format!("{}\n{}", t.title, t.lines.join("\n")))
}

/// `readRaidMarksIn` (and `readFissureMarksIn`): the marks inside the frame `[x0, y0, w, h]`, held to their limits.
pub fn read_marks_in(marks: &[MapMark], frame: [i64; 4]) -> Vec<MapMark> {
    let [x0, y0, w, h] = frame;
    marks
        .iter()
        .filter(|m| m.px >= x0 && m.py >= y0 && m.px < x0 + w && m.py < y0 + h)
        .map(|m| MapMark {
            label: cut(&m.label, TIP_TEXT_MAX),
            tip: m.tip.as_ref().and_then(|t| read_tip(t, TIP_TEXT_MAX, TIP_LINES_MAX)),
            ..m.clone()
        })
        .collect()
}

/// `raidMarksKey` / `fissureMarksKey`.
pub fn marks_key(marks: &[MapMark]) -> String {
    marks
        .iter()
        .map(|m| format!("{}@{},{}|{}|{}", m.key, m.px, m.py, m.label, tip_key(m.tip.as_ref())))
        .collect::<Vec<_>>()
        .join(";")
}

/// `placeTip`: a `w` x `h` tip beside the point `(x, y)`, flipped and clamped to stay `edge` inside the view.
pub fn place_tip((x, y): (f64, f64), (w, h): (f64, f64), (vw, vh): (f64, f64), gap: f64, edge: f64) -> (f64, f64) {
    let (mut left, mut top) = (x + gap, y + gap);
    if left + w > vw - edge {
        left = x - gap - w;
    }
    if top + h > vh - edge {
        top = y - gap - h;
    }
    (left.min(vw - edge - w).max(edge), top.min(vh - edge - h).max(edge))
}

pub const FISSURE_BRASS_CSS: &str = "#d9a441";
pub const FISSURE_AETHER_CSS: &str = "#6cc8ff";
pub const SERPENT_RING_MAP_CSS: &str = "#3fd6c6";
pub const SERPENT_FILL_CSS: &str = "rgba(40, 200, 185, 0.14)";
pub const SERPENT_LEGEND_TEXT: &str = "Sea serpent";

/// `NODE_MARK_CSS` and the fire's and motherlode's: a node's colour by profession (mining's for an unknown one).
pub fn node_mark_css(profession: &str) -> &'static str {
    match profession {
        "herbalism" => "#e586ec",
        "logging" => "#d4e157",
        "hunting" => "#ff6f91",
        "fishing" => "#5ec8ff",
        "fire" => "#ffd000",
        "motherlode" => "#00e5c8",
        _ => "#d9894a",
    }
}

/// `nodeMarkRgb`.
pub fn node_mark_rgb(profession: &str) -> [f64; 3] {
    let n = u32::from_str_radix(&node_mark_css(profession)[1..], 16).unwrap_or(0);
    [((n >> 16) & 255) as f64 / 255.0, ((n >> 8) & 255) as f64 / 255.0, (n & 255) as f64 / 255.0]
}

pub const FIRE_MARK_REACH: f64 = 120.0;
pub const NODE_MARK_FAR_DIM: f64 = 0.45;

/// `nodeMarkAlpha`: a mark dims with distance, to 0.55 at its reach.
pub fn node_mark_alpha(d: f64, reach: f64) -> f64 {
    1.0 - NODE_MARK_FAR_DIM * (if reach > 0.0 { d / reach } else { 0.0 }).clamp(0.0, 1.0)
}

/// A point on the compass: its world x and z, its mark's kind and its alpha.
#[derive(Debug, Clone, PartialEq)]
pub struct CompassPoint {
    pub xz: [f64; 2],
    pub mark: String,
    pub a: f64,
}

/// A node the host found near: where it is, its profession, its distance and its reach.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeNear {
    pub at: [f64; 3],
    pub profession: String,
    pub d: f64,
    pub reach: f64,
}

/// `nodeCompassPoints`: the animals (hunting, full), then the nodes last-first; `None` when there are none.
pub fn node_compass_points(marks: &[NodeNear], animals: &[[f64; 2]]) -> Option<Vec<CompassPoint>> {
    let mut out: Vec<CompassPoint> =
        animals.iter().map(|v| CompassPoint { xz: *v, mark: "hunting".into(), a: 1.0 }).collect();
    for m in marks.iter().rev() {
        out.push(CompassPoint { xz: [m.at[0], m.at[2]], mark: m.profession.clone(), a: node_mark_alpha(m.d, m.reach) });
    }
    (!out.is_empty()).then_some(out)
}

/// `withFireMarks`: the fires within reach of the feet, before the other points.
pub fn with_fire_marks(
    points: Option<Vec<CompassPoint>>,
    fires: &[[f64; 3]],
    feet: [f64; 3],
    reach: f64,
) -> Option<Vec<CompassPoint>> {
    let mut out: Vec<CompassPoint> = fires
        .iter()
        .filter_map(|f| {
            let d = (f[0] - feet[0]).hypot(f[2] - feet[2]);
            (d <= reach).then(|| CompassPoint { xz: [f[0], f[2]], mark: "fire".into(), a: node_mark_alpha(d, reach) })
        })
        .collect();
    if out.is_empty() {
        return points;
    }
    out.extend(points.unwrap_or_default());
    Some(out)
}

pub const BOAT_MARK_CSS: &str = "#20e0b0";
pub const BOAT_MARK_RGB: [f64; 4] = [0x20 as f64 / 255.0, 0xe0 as f64 / 255.0, 0xb0 as f64 / 255.0, 1.0];
pub const BOAT_MARK_NEAR_M: f64 = 12.0;
pub const BOAT_PIXEL_SLACK_M: f64 = 120.0;
/// The compass's boat glyph: 7 wide, each row's runs (start, length).
pub const BOAT_GLYPH_W: u32 = 7;
pub const BOAT_GLYPH_ROWS: [(u32, u32); 5] = [(3, 1), (3, 2), (3, 3), (0, 7), (1, 5)];
/// The map's boat glyph (14 x 12): a sail and a hull.
pub const BOAT_GLYPH_PATH: &str = "M7 1 L12 8 H7 Z M1 8.5 H13 L10.5 11.5 H3.5 Z";

/// A boat as the marks read it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoatView {
    /// Its live position (x, z), when it has one.
    pub pos: Option<[f64; 2]>,
    /// Its object is out in the world (not stowed).
    pub active: bool,
    pub inside: bool,
    /// Where it was left: its map pixel's world corner (x, z), from the world's `pixelTranslation`.
    pub pixel_corner: Option<[f64; 2]>,
}

/// `boatMarkAt`: the live boat where it floats; one left behind at its live place if that is still on its pixel
/// (with slack), else the pixel's middle.
pub fn boat_mark_at(b: &BoatView, terrain_size: f64) -> Option<[f64; 2]> {
    if b.active && !b.inside {
        return b.pos;
    }
    let [x0, z0] = b.pixel_corner?;
    if let (Some(p), false) = (b.pos, b.inside) {
        let s = BOAT_PIXEL_SLACK_M;
        if p[0] >= x0 - s && p[0] <= x0 + terrain_size + s && p[1] >= z0 - s && p[1] <= z0 + terrain_size + s {
            return Some(p);
        }
    }
    Some([x0 + terrain_size / 2.0, z0 + terrain_size / 2.0])
}

/// `boatCompassPoints`: every boat but the one sailed (`current`), not under the feet.
pub fn boat_compass_points(
    boats: &[BoatView],
    current: Option<usize>,
    feet: [f64; 3],
    terrain_size: f64,
) -> Option<Vec<[f64; 2]>> {
    let out: Vec<[f64; 2]> = boats
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != current)
        .filter_map(|(_, b)| boat_mark_at(b, terrain_size))
        .filter(|p| (p[0] - feet[0]).hypot(p[1] - feet[2]) >= BOAT_MARK_NEAR_M)
        .collect();
    (!out.is_empty()).then_some(out)
}

/// What the ore tip reads from the node law for one map pixel.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OreFacts {
    /// The climate's own vein table, as ore words ("Iron", ...).
    pub own: Vec<String>,
    pub dungeons: Vec<String>,
    /// The province is Cyrodiil (every ore).
    pub cyrodiil: bool,
    /// The province's own ore: its owner's name and the ore's word.
    pub own_ore: Option<(String, String)>,
    /// The region's name, for a rich region without an own ore.
    pub region_name: Option<String>,
    /// How many times the veins a rich province holds (1 plain).
    pub richness: u32,
    /// The ores held back until the ground is witnessed (words).
    pub held: Vec<String>,
    /// The ores only witnessed dungeons hold here (words).
    pub deep: Vec<String>,
    /// There is a witness fact for this ground, and whether it is confirmed.
    pub fact: bool,
    pub confirmed: bool,
    /// How many witnesses confirm ground.
    pub witness_count: u32,
}

pub const ORE_TIP_TITLE: &str = "Ore here";

/// `orList`: "a", "a or b", "a, b or c".
pub fn or_list(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        _ => format!("{} or {}", words[..words.len() - 1].join(", "), words[words.len() - 1]),
    }
}

/// `oreMapTip`'s lines.
pub fn ore_map_tip(f: &OreFacts) -> Tip {
    let mut lines = vec![format!("Veins: {}", f.own.join(", ")), format!("Dungeons: {}", f.dungeons.join(", "))];
    let times = if f.richness > 1 { format!(" ({}x the veins)", f.richness) } else { String::new() };
    if f.cyrodiil {
        lines.push(format!("Cyrodiil holds every province's ores and metals{times}"));
    } else if let Some((owner, ore)) = &f.own_ore {
        lines.push(format!("{owner}'s own ore: {ore}{times}"));
    } else if !times.is_empty() {
        lines.push(format!("{}{times}", f.region_name.clone().unwrap_or_default()));
    }
    let held: Vec<String> = if f.held.len() > 3 { vec!["its richest ores".into()] } else { f.held.clone() };
    let deep_word = (!f.deep.is_empty()).then(|| format!("{} in witnessed dungeons", or_list(&f.deep)));
    let with_deep = |ground: String| match &deep_word {
        Some(d) => format!("{ground}; {d}"),
        None => ground,
    };
    let rule = format!("Witnessed once {} players with accounts at least a week old gather here", f.witness_count);
    if f.fact && f.confirmed {
        lines.push(with_deep("Witnessed ground: every vein can appear here".into()));
    } else if held.is_empty() {
        if f.deep.is_empty() {
            lines.push("No vein here needs witnesses".into());
        } else {
            lines.push(format!("{} only in witnessed dungeons", or_list(&f.deep)));
            lines.push(rule);
        }
    } else {
        let ground = if f.fact {
            format!("Not yet witnessed: no {} here yet", or_list(&held))
        } else {
            format!("{} only on witnessed ground", or_list(&held))
        };
        lines.push(with_deep(ground));
        lines.push(rule);
    }
    Tip { title: ORE_TIP_TITLE.into(), lines }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_raid_mark_reads_as_the_js() {
        let r = RaidView {
            key: "r1".into(),
            px: 3,
            py: 4,
            town: "Wayrest".into(),
            region: "Wayrest".into(),
            kind: 1,
            killed: 30,
            target: 20,
            end_minute: 1440.0 * 3.0 + 605.0,
            local_end: None,
        };
        let m = &raid_map_marks(&[r])[0];
        assert_eq!(m.label, "Wayrest - under attack");
        assert_eq!(
            m.tip.as_ref().unwrap().lines,
            ["Wayrest, Wayrest", "Bandits attacking", "20 of 20 driven off", "Withdraws at 10:05"]
        );
        assert_eq!(read_marks_in(&raid_map_marks(&[]), [0, 0, 1, 1]).len(), 0);
        assert_eq!(place_tip((950.0, 10.0), (100.0, 40.0), (960.0, 600.0), 16.0, 8.0), (834.0, 26.0));
        assert_eq!(clock_text(-1.0), "23:59");
    }

    #[test]
    fn nodes_fires_and_boats() {
        assert_eq!(node_mark_css("nope"), "#d9894a");
        assert!((node_mark_alpha(60.0, 120.0) - 0.775).abs() < 1e-12);
        let pts = node_compass_points(
            &[NodeNear { at: [1.0, 0.0, 2.0], profession: "mining".into(), d: 0.0, reach: 10.0 }],
            &[[5.0, 5.0]],
        )
        .unwrap();
        assert_eq!((pts[0].mark.as_str(), pts[1].xz), ("hunting", [1.0, 2.0]));
        let with =
            with_fire_marks(Some(pts), &[[0.0, 0.0, 0.0], [500.0, 0.0, 0.0]], [0.0; 3], FIRE_MARK_REACH).unwrap();
        assert_eq!((with.len(), with[0].mark.as_str()), (3, "fire"));
        let left = BoatView { pos: Some([1000.0, 1000.0]), pixel_corner: Some([0.0, 0.0]), ..Default::default() };
        assert_eq!(boat_mark_at(&left, 100.0), Some([50.0, 50.0]));
        let near = BoatView { pos: Some([150.0, 10.0]), ..left.clone() };
        assert_eq!(boat_mark_at(&near, 100.0), Some([150.0, 10.0]));
        assert!(boat_compass_points(&[near], None, [150.0, 0.0, 10.0], 100.0).is_none());
    }

    #[test]
    fn the_ore_tip() {
        let w = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let f = OreFacts {
            own: w(&["Iron", "Copper"]),
            dungeons: w(&["Silver"]),
            own_ore: Some(("High Rock".into(), "Tin".into())),
            richness: 2,
            held: w(&["Mithril", "Adamantium"]),
            deep: w(&["Ebony"]),
            witness_count: 5,
            ..Default::default()
        };
        assert_eq!(
            ore_map_tip(&f).lines,
            [
                "Veins: Iron, Copper",
                "Dungeons: Silver",
                "High Rock's own ore: Tin (2x the veins)",
                "Mithril or Adamantium only on witnessed ground; Ebony in witnessed dungeons",
                "Witnessed once 5 players with accounts at least a week old gather here"
            ]
        );
        assert_eq!(or_list(&w(&["a", "b", "c"])), "a, b or c");
    }
}
