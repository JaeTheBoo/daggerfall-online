//! The Elite Breach's screens, ported from `src/ui/eliteGates/`: the boards window (egBoardWindow.js), the start
//! window (egStartPanel.js over egStartWindow.js's rows), the tracker over the world and the breach's panel and
//! recap (egHud.js), the Spire's own HUD and the fall (egSpireHud.js), the party rows (egParty.js), the danger
//! palettes (egAccess.js) and the arch's ink on the held map (egArchMapMark.js).
//!
//! The JS models read the breach's state `E` through the Spire's rule tables (egLaw.js, egLink.js, egVestige.js).
//! Those tables are the rules crate's, so it builds each model's answer ([`EgHud`], [`SpireHud`], [`StartModel`],
//! [`PanelModel`], [`Recap`], [`BoardView`]) and this module draws it and turns presses into requests. What reads
//! only its arguments is ported here: the clocks and words ([`eg_count_text`], [`eg_board_clock`],
//! [`eg_rank_text`], [`eg_board_line`], [`eg_recap_member_line`], [`eg_names_text`]), the party rows
//! ([`eg_party_rows`]), the fall ([`eg_fall_model`]), the door marker ([`eg_door_marker`]), the form factor, the pad
//! and touch maps and the palettes. egBeats.js (sounds and chat lines a beat plays) and egKit.js (CSS) have no window
//! of their own; their words the windows need are in [`pres`].
//!
//! Departures: the DOM panels are dfo-ui's page kit (title bar, rows, foot) in the kit's brass, not egKit's stone;
//! the sigils (SVG) are drawn as their names; no animation.

// The models keep the JS's `!(a >= b)` tests: they read NaN (a missing time) the way the JS does.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::canvas::hex;
use crate::gate::{js_round, title_card_model, Beat, Hud};
use crate::kit::{Cell, PageHit, PageView, Row, Tone};

// ── Words ────────────────────────────────────────────────────────────────────────────────────────────────────

/// egLaw.js EG_TEXT: the words the windows say.
pub mod text {
    pub const NAME: &str = "Elite Breach";
    pub const START_HALL: &str = "Hall 1";
    pub fn start_redoubt(w: i64, band: &str) -> String {
        format!("Redoubt {w} - {band}")
    }
    pub fn stake(n: i64) -> String {
        format!("Weir Keys: {n}. One will be staked.")
    }
    pub const QUEST_DUE: &str = "A quest falls due before the breach can close.";
    pub fn wager(names: &str) -> String {
        if names.is_empty() {
            "The Wager: none".into()
        } else {
            format!("The Wager: {names}")
        }
    }
    pub const WAGER_DONE: &str = "Done";
    pub const WAGER_FAMILY: &str = "The Wager takes one decree from each family.";
    pub const WAGER_FULL: &str = "The Wager takes three decrees at most.";
    pub const NO_KEYS: &str = "You hold no Weir Key.";
    pub fn call(opener: &str) -> String {
        format!("{opener} opens an Elite Breach.")
    }
    pub fn answer(left: &str) -> String {
        format!("Answer the call - {left}")
    }
    pub fn sealed(left: &str) -> String {
        format!("The breach opens in {left}.")
    }
    pub const FALLEN: &str = "The Spire will not take you back.";
}

/// egBeats.js EG_PRES_TEXT, the words the windows read.
pub mod pres {
    pub const HELD: &str = "Held";
    pub const LAST_WHY: &str = "the last word";
    pub fn decrees(n: i64) -> String {
        if n == 1 {
            "1 decree".into()
        } else {
            format!("{n} decrees")
        }
    }
    pub fn standing(k: i64, n: i64) -> String {
        format!("{k} of {n}")
    }
    pub fn reliquaries(n: i64) -> String {
        format!("Reliquaries {n}")
    }
    pub fn absent(s: i64) -> String {
        format!("Absent - {s}s")
    }
    pub const RECALL_SPENT: &str = "Last life";
    pub const HIGH_ROAD: &str = "High Road";
    pub const LOW_ROAD: &str = "Low Road";
    pub mod touch {
        pub const PREV: &str = "\u{2039} Watch";
        pub const NEXT: &str = "Watch \u{203A}";
        pub const FORSAKE: &str = "Forsake";
        pub const HOME: &str = "Walk home";
        pub const BRIDGE: &str = "Spirebridge";
    }
    pub mod pad {
        pub const CHOOSE: &str = "Choose";
        pub const TAKE: &str = "Take";
        pub const NO: &str = "No";
        pub const WATCH: &str = "Watch another";
        pub const FORSAKE: &str = "Forsake (hold)";
        pub const CLOSE: &str = "Close";
        pub const BRIDGE: &str = "Spirebridge";
    }
    pub const RECAP_HEAD: &str = "The breach is over";
    pub fn recap_time(t: &str) -> String {
        format!("From the first wake: {t}")
    }
    pub fn recap_left(k: &str) -> &str {
        match k {
            "home" => "walked home",
            "forsaken" => "forsook it",
            "fallen" => "fell",
            "standing" => "stood to the end",
            "away" => "was not there",
            _ => k,
        }
    }
    pub fn recap_recall(k: &str) -> &str {
        match k {
            "held" => "recall kept",
            "spent" => "recall spent",
            _ => k,
        }
    }
    pub fn recap_reliquaries(n: i64) -> String {
        format!("Reliquaries opened: {n}")
    }
    pub const RECAP_ACCORDS: &str = "Accords";
    pub const RECAP_CAPSTONES: &str = "Capstones";
    pub const RECAP_CLOSE: &str = "Press Enter to close.";
    pub fn recap_share(s: &str) -> String {
        format!("{s} of the damage")
    }
    pub fn recap_healed(n: &str) -> String {
        format!("{n} healed")
    }
    pub fn board_descent(bracket: &str, rank: &str) -> String {
        format!("The Descent, {bracket}: {rank}")
    }
    pub fn board_depths(rank: &str) -> String {
        format!("The Depths: {rank}")
    }
    pub fn board_bracket(k: &str) -> Option<&'static str> {
        match k {
            "alone" => Some("Alone"),
            "few" => Some("the Few"),
            "company" => Some("the Company"),
            _ => None,
        }
    }
}

/// egHud.js EG_PANEL_TEXT.
pub mod panel_text {
    pub const OFFER: &str = "Choose a Vestige";
    pub fn offer_many(n: i64) -> String {
        format!("Choose {n} Vestiges")
    }
    pub const WORD: &str = "The company decides";
    pub fn surplus(n: i64) -> String {
        format!("Surplus {n}")
    }
    pub fn surplus_card(n: i64) -> String {
        format!("Spend a Surplus: a fourth card ({n} left)")
    }
    pub const SURPLUS_REROLL: &str = "Spend a Surplus: draw new cards";
    pub const MAJORITY: &str = "The majority of those who answer decides.";
    pub const CIRCLES: &str = "Circles";
    pub const COMPANY: &str = "Company";
    pub const VESTIGES: &str = "Vestiges";
    pub const NOTE_KEYS: &str = "1-6 to choose, Y for Ready, R for a respite";
    pub const NOTE_RECAP: &str = "Press Enter to close.";
}

pub const EG_MARK_NAMES: [&str; 9] =
    ["The Scent", "Soul-mark", "Fire-touched", "Frost-touched", "Chained", "Caged", "Challenged", "Hunted", "Bound"];
pub const EG_NUMERALS: [&str; 9] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII"];

fn numeral(n: i64) -> String {
    usize::try_from(n).ok().and_then(|i| EG_NUMERALS.get(i)).map_or_else(|| n.to_string(), |s| s.to_string())
}

/// egLaw.js egCountText: `m:ss`, the seconds rounded up.
pub fn eg_count_text(ms: f64) -> String {
    let s = (ms / 1000.0).ceil().max(0.0) as i64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// `egBoardClock`: a run's time, `h:mm:ss` past an hour.
pub fn eg_board_clock(secs: f64) -> String {
    let s = if secs.is_finite() { secs.floor().max(0.0) as i64 } else { 0 };
    let (h, m, x) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{x:02}")
    } else {
        format!("{m}:{x:02}")
    }
}

/// `egRankText`: 1st, 2nd, 3rd, 11th ...
pub fn eg_rank_text(n: f64) -> String {
    let k = if n.is_finite() { n.floor().max(1.0) as i64 } else { 1 };
    let t = k % 100;
    let suf =
        if (11..=13).contains(&t) { "th" } else { ["th", "st", "nd", "rd"].get((k % 10) as usize).unwrap_or(&"th") };
    format!("{k}{suf}")
}

/// `egBoardLine`: the recap's line for the board a run reached (`k` "descent" or "depths", `br` the bracket).
pub fn eg_board_line(k: &str, br: &str, rank: i64) -> String {
    if rank < 1 {
        return String::new();
    }
    match (k, pres::board_bracket(br)) {
        ("descent", Some(b)) => pres::board_descent(b, &eg_rank_text(rank as f64)),
        ("depths", _) => pres::board_depths(&eg_rank_text(rank as f64)),
        _ => String::new(),
    }
}

/// `egNamesText`: "A", "A and B", "A, B and C".
pub fn eg_names_text(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// One member of the breach's company (`E.co[i]`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Member {
    pub sub: String,
    pub name: String,
    /// Their numeral's number.
    pub n: i64,
    pub alive: bool,
    pub home: bool,
    /// In the breach now.
    pub inside: bool,
    pub witness: bool,
    pub forsaken: bool,
    pub falls: i64,
    /// Their recall still held.
    pub recall: bool,
}

/// `egCompanyRows`: a line a member: numeral, name, " *" on a last life, and their state.
pub fn eg_company_rows(co: &[Member]) -> String {
    co.iter()
        .map(|c| {
            let state = if c.forsaken {
                " (forsaken)"
            } else if c.home {
                " - home"
            } else if c.witness {
                " - watching"
            } else if !c.alive {
                " - fallen"
            } else {
                ""
            };
            let crack = if c.alive && !c.home && !c.recall { " *" } else { "" };
            format!("{} {}{crack}{state}", numeral(c.n), c.name)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A recap's member line's facts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecapMember {
    pub numeral: String,
    pub name: String,
    pub falls: i64,
    /// "held" or "spent".
    pub recall: String,
    /// "home", "forsaken", "fallen", "standing" or "away".
    pub left: String,
    /// Their share of the damage, when the room counted it.
    pub share: Option<String>,
    pub healed: Option<f64>,
}

/// `egRecapMemberLine` in the recap's own words.
pub fn eg_recap_member_line(m: &RecapMember) -> String {
    let falls = if m.falls == 1 { "1 fall".to_string() } else { format!("{} falls", m.falls) };
    let mut s =
        format!("{} {} - {}, {falls}, {}", m.numeral, m.name, pres::recap_left(&m.left), pres::recap_recall(&m.recall));
    if let Some(share) = &m.share {
        s += &format!(" - {}", pres::recap_share(share));
        if let Some(h) = m.healed.filter(|h| *h > 0.0) {
            s += &format!(", {}", pres::recap_healed(&crate::gate::chart_number(h)));
        }
    }
    s
}

// ── The party rows (egParty.js) ──────────────────────────────────────────────────────────────────────────────

/// egLaw.js EG_ABSENT_TRIAL_MS: how long a member may stand outside a trial's hall.
pub const EG_ABSENT_TRIAL_MS: f64 = 180_000.0;
/// EG_ROW_SIGILS: the marks a row names, by mark kind.
pub const EG_ROW_SIGILS: [(i64, &str); 2] = [(2, "Fire-touched"), (3, "Frost-touched")];
/// EG_ROW_MARKS.
pub mod row_marks {
    pub const WITNESS: &str = "\u{25C9}";
    pub const HOME: &str = "\u{2229}";
    pub const MEMENTO: &str = "\u{2022}";
    pub const FALL: &str = "\u{2020}";
}

/// `egFallsText`.
pub fn eg_falls_text(n: i64) -> String {
    if n == 1 {
        "1 fall".into()
    } else {
        format!("{n} falls")
    }
}

/// What a party row reads besides the member: the stage, the hall's wake, marks and Mementos.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PartyIn {
    /// The breach is in a trial (`E.sg === 'trial'`).
    pub trial: bool,
    /// The hall's wake (`E.hw`), 0 before it.
    pub hall_woke: f64,
    /// The fight's marks: (member, kind, until).
    pub marks: Vec<(String, i64, f64)>,
    /// Mementos: (whose, carried by).
    pub mementos: Vec<(String, Option<String>)>,
}

/// A party row as egPartyRows answers it.
#[derive(Debug, Clone, PartialEq)]
pub struct PartyRow {
    pub numeral: String,
    /// "alive", "fallen", "witness", "home" or "forsaken".
    pub state: &'static str,
    pub recall: bool,
    pub cracked: bool,
    pub memento: bool,
    pub carries: bool,
    /// Time left outside the hall and its share.
    pub absent: Option<(f64, f64)>,
    pub road: &'static str,
    pub sigils: Vec<&'static str>,
    pub falls: i64,
    pub label: String,
}

/// `egPartyRows`: each member's row, by member. `absent` is when each was first seen outside the trial's hall,
/// `roads` the road each stands on (0 high, 1 low).
pub fn eg_party_rows(
    co: &[Member],
    e: &PartyIn,
    now: f64,
    absent: &[(String, f64)],
    roads: &[(String, i64)],
) -> Vec<(String, PartyRow)> {
    let mut kinds: Vec<i64> = roads.iter().map(|r| r.1).filter(|r| *r == 0 || *r == 1).collect();
    kinds.sort();
    kinds.dedup();
    let split = kinds.len() > 1;
    co.iter()
        .map(|c| {
            let state = if c.forsaken {
                "forsaken"
            } else if c.home {
                "home"
            } else if c.witness {
                "witness"
            } else if !c.alive {
                "fallen"
            } else {
                "alive"
            };
            let since0 =
                (e.trial && state == "alive").then(|| absent.iter().find(|a| a.0 == c.sub).map(|a| a.1)).flatten();
            let since = since0.map(|s| s.max(if e.hall_woke > 0.0 { e.hall_woke } else { s }));
            let left = since.map_or(0.0, |s| (EG_ABSENT_TRIAL_MS - (now - s).max(0.0)).max(0.0));
            let road = if split { roads.iter().find(|r| r.0 == c.sub).map(|r| r.1) } else { None };
            let road = match road {
                Some(0) => pres::HIGH_ROAD,
                Some(1) => pres::LOW_ROAD,
                _ => "",
            };
            let mut keys: Vec<i64> = Vec::new();
            for m in e.marks.iter().filter(|m| m.0 == c.sub && m.2 > now) {
                if EG_ROW_SIGILS.iter().any(|s| s.0 == m.1) && !keys.contains(&m.1) {
                    keys.push(m.1);
                }
            }
            let sigils: Vec<&'static str> =
                keys.iter().filter_map(|k| EG_ROW_SIGILS.iter().find(|s| s.0 == *k).map(|s| s.1)).collect();
            let cracked = !c.recall && state == "alive";
            let falls = c.falls.max(0);
            let absent = since.map(|_| (left, js_round(left / EG_ABSENT_TRIAL_MS * 1000.0) / 1000.0));
            let mut parts = vec![format!("{} {}", numeral(c.n), c.name)];
            if state != "alive" {
                parts.push(state.into());
            }
            if falls > 0 {
                parts.push(eg_falls_text(falls));
            }
            if cracked {
                parts.push(pres::RECALL_SPENT.into());
            }
            if since.is_some() {
                parts.push(pres::absent((left / 1000.0).ceil() as i64));
            }
            parts.push(road.into());
            parts.extend(sigils.iter().map(|s| s.to_string()));
            let label = parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(", ");
            let row = PartyRow {
                numeral: numeral(c.n),
                state,
                recall: c.recall,
                cracked,
                memento: e.mementos.iter().any(|q| q.0 == c.sub),
                carries: e.mementos.iter().any(|q| q.1.as_deref() == Some(c.sub.as_str())),
                absent,
                road,
                sigils,
                falls,
                label,
            };
            (c.sub.clone(), row)
        })
        .collect()
}

// ── Accessibility (egAccess.js) ──────────────────────────────────────────────────────────────────────────────

/// A danger palette: the telegraphs' danger, safety and hazard colours, its keyline width and hatch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DangerPalette {
    pub key: &'static str,
    pub name: &'static str,
    pub danger: [f64; 3],
    pub safety: [f64; 3],
    pub hazard: [f64; 3],
    pub keyline: u8,
    pub hatch: u8,
}

pub const EG_DANGER_PALETTES: [DangerPalette; 4] = [
    DangerPalette {
        key: "standard",
        name: "Standard",
        danger: [1.0, 0.24, 0.28],
        safety: [1.0, 0.82, 0.38],
        hazard: [0.95, 0.95, 1.0],
        keyline: 1,
        hatch: 0,
    },
    DangerPalette {
        key: "contrast",
        name: "High contrast",
        danger: [1.0, 0.15, 0.75],
        safety: [1.0, 0.95, 0.7],
        hazard: [0.2, 0.95, 1.0],
        keyline: 2,
        hatch: 1,
    },
    DangerPalette {
        key: "deutan",
        name: "Deutan-Protan",
        danger: [0.62, 0.32, 1.0],
        safety: [1.0, 0.86, 0.2],
        hazard: [1.0, 1.0, 1.0],
        keyline: 1,
        hatch: 0,
    },
    DangerPalette {
        key: "tritan",
        name: "Tritan",
        danger: [1.0, 0.12, 0.2],
        safety: [0.25, 0.9, 0.85],
        hazard: [1.0, 1.0, 1.0],
        keyline: 1,
        hatch: 0,
    },
];
pub const EG_FILL_MIN: f64 = 0.5;
pub const EG_FILL_MAX: f64 = 1.0;

/// `egPaletteOf`: the palette by key, Standard when unknown.
pub fn eg_palette_of(key: &str) -> &'static DangerPalette {
    EG_DANGER_PALETTES.iter().find(|p| p.key == key).unwrap_or(&EG_DANGER_PALETTES[0])
}

/// `egFillOf`: the telegraphs' fill share within its bounds, whole when it is not a number.
pub fn eg_fill_of(v: Option<f64>) -> f64 {
    v.filter(|n| n.is_finite()).map_or(EG_FILL_MAX, |n| n.clamp(EG_FILL_MIN, EG_FILL_MAX))
}

/// EG_CVD: the colour-vision simulation matrices (linear RGB).
pub const EG_CVD: [(&str, [f64; 9]); 3] = [
    ("protan", [0.152286, 1.052583, -0.204868, 0.114503, 0.786281, 0.099216, -0.003882, -0.048116, 1.051998]),
    ("deutan", [0.367322, 0.860646, -0.227968, 0.280085, 0.672501, 0.047413, -0.01182, 0.04294, 0.968881]),
    ("tritan", [1.255528, -0.076749, -0.178779, -0.078411, 0.930809, 0.147602, 0.004733, 0.691367, 0.3039]),
];

/// `egCvd`: an sRGB colour as CIELAB, seen with colour vision `kind` (`None` for full sight).
pub fn eg_cvd(rgb: [f64; 3], kind: Option<&str>) -> [f64; 3] {
    let lin = |c: f64| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    let mut l = rgb.map(lin);
    if let Some(m) = kind.and_then(|k| EG_CVD.iter().find(|c| c.0 == k)).map(|c| c.1) {
        l = [0, 1, 2].map(|i| (m[i * 3] * l[0] + m[i * 3 + 1] * l[1] + m[i * 3 + 2] * l[2]).clamp(0.0, 1.0));
    }
    let x = 0.4124 * l[0] + 0.3576 * l[1] + 0.1805 * l[2];
    let y = 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
    let z = 0.0193 * l[0] + 0.1192 * l[1] + 0.9505 * l[2];
    let f = |t: f64| if t > 216.0 / 24389.0 { t.cbrt() } else { (24389.0 / 27.0 * t + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(x / 0.95047), f(y), f(z / 1.08883));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// `egCvdDistance`: two colours' CIELAB distance as `kind` sees them.
pub fn eg_cvd_distance(a: [f64; 3], b: [f64; 3], kind: Option<&str>) -> f64 {
    let (p, q) = (eg_cvd(a, kind), eg_cvd(b, kind));
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

/// egArchMapMark.js: an Elite Breach's arch on the held map, the gate's ring's twin in gold.
pub const EG_ARCH_RING_RGB: u32 = 0xffd56a;
/// `rgba(255, 213, 106, 0.18)`.
pub const EG_ARCH_FILL: [f64; 4] = [1.0, 213.0 / 255.0, 106.0 / 255.0, 0.18];
pub const EG_ARCH_LEGEND_TEXT: &str = "Elite Breach";

// ── The Spire's form factors, pad and touch (egSpireHud.js) ──────────────────────────────────────────────────

pub const EG_PHONE_SHORT_PX: f64 = 560.0;

/// `egFormFactor`: "desktop", or a phone held "upright" or "sideways".
pub fn eg_form_factor(w: f64, h: f64) -> &'static str {
    if !(w.min(h) <= EG_PHONE_SHORT_PX) {
        "desktop"
    } else if h >= w {
        "upright"
    } else {
        "sideways"
    }
}

/// EG_LAYOUTS: per form factor, whether the decrees fold, the lord bar's height, the Reliquaries in the chip, the
/// standing count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpireLayout {
    pub fold: bool,
    pub lord_h: f64,
    pub rel_in_chip: bool,
    pub standing: bool,
}

pub fn eg_layout(ff: &str) -> SpireLayout {
    match ff {
        "upright" => SpireLayout { fold: true, lord_h: 30.0, rel_in_chip: true, standing: false },
        "sideways" => SpireLayout { fold: true, lord_h: 44.0, rel_in_chip: false, standing: false },
        _ => SpireLayout { fold: false, lord_h: 30.0, rel_in_chip: false, standing: true },
    }
}

pub const EG_CHIP_GOLD_MS: f64 = 10.0 * 60_000.0;
pub const EG_CHIP_RED_MS: f64 = 2.0 * 60_000.0;
pub const EG_CHIP_PULSE_MS: f64 = 30_000.0;

/// The count chip's tone for the time shown: gold with time to spare, white, then red.
pub fn eg_chip_tone(shown: f64) -> &'static str {
    if shown > EG_CHIP_GOLD_MS {
        "gold"
    } else if shown >= EG_CHIP_RED_MS {
        "white"
    } else {
        "red"
    }
}

pub const EG_HUD_LOW_MS: f64 = 2.0 * 60_000.0;
pub const EG_HUD_PULSE_MS: f64 = 30_000.0;
pub const EG_HUD_GOLD_MS: f64 = 10.0 * 60_000.0;

/// egHudModel's `countCls`: "" at the end, "held" while the count holds, then by the time shown.
pub fn eg_hud_count_class(ended: bool, held: bool, shown: f64) -> &'static str {
    if ended {
        ""
    } else if held {
        "held"
    } else if shown < EG_HUD_PULSE_MS {
        "pulse"
    } else if shown < EG_HUD_LOW_MS {
        "low"
    } else if shown > EG_HUD_GOLD_MS {
        "gold"
    } else {
        ""
    }
}

pub const EG_DOOR_AHEAD_RAD: f64 = 0.6;

/// `egDoorMarker`'s answer: the bearing, whether the door is ahead, the marker's screen share and the distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorMarker {
    pub rel: f64,
    pub ahead: bool,
    pub x: f64,
    pub y: f64,
    pub dist: f64,
}

/// `egDoorMarker`: where on the screen the way down's marker stands, from me at `(mx, mz)` facing `yaw`.
pub fn eg_door_marker(mx: f64, mz: f64, door_x: f64, door_z: f64, yaw: f64) -> DoorMarker {
    let (dx, dz) = (door_x - mx, door_z - mz);
    let (fx, fz, rx, rz) = (yaw.sin(), yaw.cos(), yaw.cos(), -yaw.sin());
    let rel = (dx * rx + dz * rz).atan2(dx * fx + dz * fz);
    let ahead = rel.abs() <= EG_DOOR_AHEAD_RAD;
    let x = if ahead { 0.5 + 0.4 * (rel / EG_DOOR_AHEAD_RAD) } else { 0.5 + 0.46 * rel.sin() };
    let y = if ahead { 0.14 } else { 0.5 - 0.42 * rel.cos() };
    DoorMarker {
        rel,
        ahead,
        x: js_round(x * 1000.0) / 1000.0,
        y: js_round(y * 1000.0) / 1000.0,
        dist: js_round(dx.hypot(dz)),
    }
}

/// `egPingLabel`.
pub fn eg_ping_label(left: f64) -> String {
    if left > 0.0 {
        format!("Ping {}s", (left / 1000.0).ceil())
    } else {
        "Ping".into()
    }
}

/// A touch button's id and label.
pub type TouchButton = (&'static str, String);

/// `egTouchButtons`: the buttons a touch screen shows inside the Spire.
pub fn eg_touch_buttons(witness: bool, rest: bool, bridge: bool, ping: f64) -> Vec<TouchButton> {
    use pres::touch as t;
    if witness {
        return vec![
            ("prev", t::PREV.into()),
            ("next", t::NEXT.into()),
            ("ping", eg_ping_label(ping)),
            ("forsake", t::FORSAKE.into()),
        ];
    }
    if rest {
        return vec![("home", t::HOME.into())];
    }
    if bridge {
        return vec![("bridge", t::BRIDGE.into())];
    }
    Vec::new()
}

/// What the pad's d-pad does inside the Spire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadAct {
    Close,
    Focus(i32),
    Take,
    No,
    Watch(i32),
    Ping,
    Forsake,
    Bridge,
}

/// Which of the Spire's windows the pad is serving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PadUp {
    pub recap: bool,
    pub panel: bool,
    pub witness: bool,
    pub bridge: bool,
}

/// `egPadAct`: a d-pad `dir` ("up", "down", "left", "right") pressed as `kind` ("tap", "hold", "release").
pub fn eg_pad_act(dir: &str, kind: &str, o: PadUp) -> Option<PadAct> {
    if kind == "release" {
        return None;
    }
    if o.recap && kind == "tap" {
        return Some(PadAct::Close);
    }
    if o.panel && kind == "tap" {
        return Some(match dir {
            "left" => PadAct::Focus(-1),
            "right" => PadAct::Focus(1),
            "up" => PadAct::Take,
            _ => PadAct::No,
        });
    }
    if o.witness {
        if kind == "tap" && (dir == "left" || dir == "right") {
            return Some(PadAct::Watch(if dir == "left" { -1 } else { 1 }));
        }
        if kind == "tap" && dir == "up" {
            return Some(PadAct::Ping);
        }
        if kind == "hold" && dir == "down" {
            return Some(PadAct::Forsake);
        }
    }
    if o.bridge && !o.panel && !o.witness && kind == "tap" && dir == "up" {
        return Some(PadAct::Bridge);
    }
    None
}

// ── The fall (egSpireHud.js) ─────────────────────────────────────────────────────────────────────────────────

pub const EG_FALL_SINK_MS: f64 = 1200.0;
pub const EG_FALL_CARD_MS: f64 = 2500.0;
pub const EG_FALL_DITHER_MS: f64 = 600.0;
pub const EG_FALL_MS: f64 = EG_FALL_SINK_MS + EG_FALL_CARD_MS + EG_FALL_DITHER_MS;
pub const EG_FALL_SINK_M: f64 = 1.2;
pub const EG_FALL_SAT: f64 = 0.2;
pub const EG_FALL_DITHER_STEPS: f64 = 4.0;
const BAYER2: [(u8, u8); 4] = [(0, 0), (1, 1), (1, 0), (0, 1)];

/// A member's fall, as the room hands it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Fall {
    pub at: f64,
    /// Lying down, a raise to come.
    pub down: bool,
    /// No recall left.
    pub fin: bool,
    pub lost: i64,
}

/// The fall's card.
#[derive(Debug, Clone, PartialEq)]
pub struct FallCard {
    pub main: String,
    pub sub: String,
    pub lost: String,
    pub alpha: f64,
}

/// `egFallModel`'s answer: the phase, the eye's sink in metres, the saturation, whose eye, the dither veil, the card.
#[derive(Debug, Clone, PartialEq)]
pub struct FallModel {
    pub phase: &'static str,
    pub sink: f64,
    pub sat: f64,
    pub eye: &'static str,
    pub veil: f64,
    pub card: Option<FallCard>,
}

/// `egFallModel`: the fall over EG_FALL_MS from its time, `still` for reduced motion; `None` outside it.
pub fn eg_fall_model(fall: &Fall, now: f64, still: bool) -> Option<FallModel> {
    let u = now - fall.at;
    if !(u >= 0.0) || u >= EG_FALL_MS || !fall.at.is_finite() {
        return None;
    }
    let (s, c) = (EG_FALL_SINK_MS, EG_FALL_SINK_MS + EG_FALL_CARD_MS);
    let k = (u / s).min(1.0);
    let phase = if u < s {
        "sink"
    } else if u < c {
        "card"
    } else {
        "dither"
    };
    let mut sat = if still { EG_FALL_SAT } else { 1.0 - (1.0 - EG_FALL_SAT) * k };
    let (mut eye, mut veil) = ("fall", 0.0);
    if phase == "dither" {
        let d = (u - c) / EG_FALL_DITHER_MS;
        if still || d >= 0.5 {
            eye = "witness";
            sat = 1.0;
        }
        if !still {
            veil = js_round((if d < 0.5 { d * 2.0 } else { (1.0 - d) * 2.0 }) * EG_FALL_DITHER_STEPS)
                / EG_FALL_DITHER_STEPS;
        }
    }
    let beat = Beat {
        kind: "fall".into(),
        at: fall.at + s,
        until: fall.at + c + EG_FALL_DITHER_MS / 2.0,
        main: if fall.down { "Down".into() } else { "Fallen".into() },
        sub: if fall.down {
            "A party member can raise you. Enter: give up.".into()
        } else if fall.fin {
            text::FALLEN.into()
        } else {
            "The next Redoubt can call you back.".into()
        },
        ..Beat::default()
    };
    let card = title_card_model(&beat, now).map(|m| FallCard {
        main: m.main,
        sub: m.sub,
        lost: if fall.lost > 0 { format!("Reliquaries lost: {}", fall.lost) } else { String::new() },
        alpha: m.alpha,
    });
    Some(FallModel {
        phase,
        sink: if still { 0.0 } else { js_round(EG_FALL_SINK_M * (1.0 - (1.0 - k).powi(3)) * 1000.0) / 1000.0 },
        sat: js_round(sat * 1000.0) / 1000.0,
        eye,
        veil,
        card,
    })
}

/// `egDitherCells`: the Bayer cells a 2x2 tile darkens at dither `level`.
pub fn eg_dither_cells(level: f64) -> &'static [(u8, u8)] {
    &BAYER2[..(js_round(level * EG_FALL_DITHER_STEPS).clamp(0.0, 4.0) as usize)]
}

/// `drawEgFall`: the dither veil over the screen (8-pixel Bayer tiles) and the fall's card. The sink and the
/// saturation are the renderer's.
pub fn draw_eg_fall(out: &mut Quads, font: &Font, hud: Hud, m: &FallModel) {
    let cells = eg_dither_cells(m.veil);
    if cells.len() >= 4 {
        hud.rect(out, 0.0, 0.0, hud.w, hud.h, [0.0, 0.0, 0.0, 1.0]);
    } else if !cells.is_empty() {
        let t = 4.0;
        let mut y = 0.0;
        while y < hud.h {
            let mut x = 0.0;
            while x < hud.w {
                for (cx, cy) in cells {
                    hud.rect(out, x + *cx as f64 * t, y + *cy as f64 * t, t, t, [0.0, 0.0, 0.0, 1.0]);
                }
                x += 2.0 * t;
            }
            y += 2.0 * t;
        }
    }
    if let Some(c) = &m.card {
        let tc = crate::gate::TitleCard {
            key: String::new(),
            kicker: String::new(),
            main: c.main.clone(),
            sub: if c.lost.is_empty() { c.sub.clone() } else { format!("{} {}", c.sub, c.lost) },
            color: Some([0.9, 0.85, 0.75]),
            alpha: c.alpha,
            fresh: false,
        };
        crate::gate::draw_title_card(out, font, hud, &tc);
    }
}

// ── The tracker over the world (egHud.js drawEgHud) ──────────────────────────────────────────────────────────

/// `egHudModel`'s answer: the tracker's lines.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EgHud {
    pub kicker: String,
    pub title: String,
    pub count: String,
    /// "", "held", "pulse", "low" or "gold" ([`eg_hud_count_class`]).
    pub count_cls: String,
    pub line: String,
    pub sub: String,
    pub company: String,
    pub run: String,
    pub dec: String,
    pub mark: String,
}

const BRASS: u32 = 0xe8c473;
const STONE_TEXT: u32 = 0xe9e4d9;
const STONE_DIM: u32 = 0x9a9486;
const STONE_BG: [f64; 4] = [0.09, 0.08, 0.07, 0.86];
const STONE_EDGE: [f64; 4] = [0.75, 0.6, 0.33, 0.6];

/// `drawEgHud`: the tracker card at the screen's right, under the minimap's place. Answers its bottom.
pub fn draw_eg_hud(out: &mut Quads, font: &Font, hud: Hud, m: &EgHud) -> f64 {
    let w = hud.css(300.0);
    let x = hud.w - w - hud.css(12.0);
    let wrap = (w - hud.css(16.0)) / hud.u / 0.85;
    let mut lines: Vec<(String, f64, [f64; 4])> = Vec::new();
    lines.push((m.kicker.to_uppercase(), 0.75, hex(STONE_DIM, 1.0)));
    for l in dfo_ui::text::wrap_text(&font.fnt, &m.title, wrap / 1.1 * 0.85) {
        lines.push((l, 1.0, hex(BRASS, 1.0)));
    }
    if !m.count.is_empty() {
        let c = match m.count_cls.as_str() {
            "pulse" | "low" => hex(0xff6a50, 1.0),
            "gold" => hex(BRASS, 1.0),
            "held" => hex(0xe8c473, 1.0),
            _ => hex(STONE_TEXT, 1.0),
        };
        lines.push((m.count.clone(), 1.4, c));
    }
    for (t, c) in
        [(&m.line, STONE_TEXT), (&m.sub, STONE_DIM), (&m.run, STONE_DIM), (&m.dec, STONE_DIM), (&m.mark, 0xff9a7a)]
    {
        for p in t.split('\n').filter(|p| !p.is_empty()) {
            for l in dfo_ui::text::wrap_text(&font.fnt, p, wrap) {
                lines.push((l, 0.85, hex(c, 1.0)));
            }
        }
    }
    for p in m.company.split('\n').filter(|p| !p.is_empty()) {
        lines.push((p.into(), 0.85, hex(STONE_TEXT, 1.0)));
    }
    let lh = |s: f64| hud.line_h(font, s) + hud.u;
    let h = lines.iter().map(|l| lh(l.1)).sum::<f64>() + hud.css(14.0);
    let mut y = hud.css(120.0);
    hud.rect(out, x, y, w, h, STONE_BG);
    hud.frame(out, [x, y, w, h], 1.0, STONE_EDGE);
    y += hud.css(7.0);
    for (t, s, c) in lines {
        hud.text(out, font, &hud.fit(font, &t, s, w - hud.css(16.0)), x + hud.css(8.0), y, s, c);
        y += lh(s);
    }
    y + hud.css(7.0)
}

// ── The Spire's HUD (egSpireHud.js drawEgSpireHud) ───────────────────────────────────────────────────────────

/// The count chip (`egCountChip`'s answer).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CountChip {
    pub text: String,
    /// "gold", "white" or "red" ([`eg_chip_tone`]).
    pub tone: String,
    pub held: bool,
    pub seal: bool,
}

/// A lord's bar in a Court.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LordBar {
    pub name: String,
    pub frac: f64,
    pub phase: String,
    pub ward: bool,
}

/// `egLordLine`: the lord's name, phase and ward.
pub fn eg_lord_line(l: &LordBar) -> String {
    let mut s = l.name.clone();
    if !l.phase.is_empty() {
        s += &format!(" - {}", l.phase);
    }
    if l.ward {
        s += &format!(" - {}", crate::gate::boss_text::WARDED);
    }
    s
}

/// `egSpireHudModel`'s answer, the parts this module draws.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpireHud {
    pub ff: String,
    pub chip: Option<CountChip>,
    pub rel: String,
    pub standing: String,
    pub potion: String,
    pub recall: String,
    pub dec: Vec<String>,
    pub dec_fold: String,
    pub fold_open: bool,
    pub objective: String,
    pub progress: String,
    pub stage: String,
    pub marks_said: String,
    pub eclipse: String,
    pub lord: Option<LordBar>,
    pub lord2: Option<LordBar>,
    pub gain: Option<String>,
    pub door: Option<DoorMarker>,
    pub touch: Vec<TouchButton>,
}

/// What a press on the Spire's HUD asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpireRequest {
    /// A touch button by its id ("prev", "next", "ping", "forsake", "home", "bridge").
    Touch(&'static str),
    /// The folded decrees opened or shut.
    ToggleDecrees,
}

/// The Spire's HUD: its drawn buttons, kept for the hit test.
#[derive(Debug, Clone, Default)]
pub struct SpireHudView {
    buttons: Vec<([f64; 4], SpireRequest)>,
}

impl SpireHudView {
    /// Draws the chip and its lines at the top centre, the lords' bars under it, the objective at the left, the
    /// door's marker and the touch buttons at the bottom right.
    pub fn draw(&mut self, out: &mut Quads, font: &Font, hud: Hud, m: &SpireHud) {
        self.buttons.clear();
        let mut y = hud.css(12.0);
        if let Some(c) = &m.chip {
            let color = match c.tone.as_str() {
                "gold" => hex(BRASS, 1.0),
                "red" => hex(0xff4a3a, 1.0),
                _ => hex(STONE_TEXT, 1.0),
            };
            let glyph = if c.seal {
                "* "
            } else if c.held {
                "|| "
            } else {
                ""
            };
            let text = format!("{glyph}{}", c.text);
            let tw = hud.text_w(font, &text, 1.6) + hud.css(24.0);
            let x = (hud.w - tw) / 2.0;
            let h = hud.line_h(font, 1.6) + hud.css(8.0);
            hud.rect(out, x, y, tw, h, STONE_BG);
            hud.frame(out, [x, y, tw, h], 1.0, if c.held { hex(0x8fb4ff, 0.8) } else { STONE_EDGE });
            hud.text_c(out, font, &text, hud.w / 2.0, y + hud.css(4.0), 1.6, color);
            y += h + hud.u;
        }
        let side: Vec<&str> = [m.rel.as_str(), m.standing.as_str(), m.recall.as_str(), m.potion.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        if !side.is_empty() {
            hud.text_c(out, font, &side.join("  -  "), hud.w / 2.0, y, 0.85, hex(STONE_DIM, 1.0));
            y += hud.line_h(font, 0.85) + hud.u * 2.0;
        }
        if !m.dec_fold.is_empty() && !m.fold_open {
            let tw = hud.text_w(font, &m.dec_fold, 0.85) + hud.css(12.0);
            let r = [(hud.w - tw) / 2.0, y, tw, hud.line_h(font, 0.85) + hud.u * 2.0];
            hud.rect(out, r[0], r[1], r[2], r[3], STONE_BG);
            hud.frame(out, r, 1.0, STONE_EDGE);
            hud.text_c(out, font, &m.dec_fold, hud.w / 2.0, y + hud.u, 0.85, hex(BRASS, 1.0));
            self.buttons.push((r, SpireRequest::ToggleDecrees));
            y += r[3] + hud.u;
        } else if !m.dec.is_empty() {
            hud.text_c(out, font, &m.dec.join(" - "), hud.w / 2.0, y, 0.85, hex(BRASS, 1.0));
            y += hud.line_h(font, 0.85) + hud.u * 2.0;
        }
        for l in [&m.lord, &m.lord2].into_iter().flatten() {
            let w = hud.css(380.0).min(hud.w * 0.8);
            let x = (hud.w - w) / 2.0;
            hud.text_c(out, font, &eg_lord_line(l).to_uppercase(), hud.w / 2.0, y, 1.0, hex(BRASS, 1.0));
            y += hud.line_h(font, 1.0) + hud.u;
            let th = hud.css(10.0);
            hud.rect(out, x, y, w, th, [20.0 / 255.0, 4.0 / 255.0, 2.0 / 255.0, 0.72]);
            hud.rect(out, x + 1.0, y + 1.0, (w - 2.0) * l.frac.clamp(0.0, 1.0), th - 2.0, hex(0xc81e0c, 1.0));
            let edge = if l.ward { [1.0, 220.0 / 255.0, 130.0 / 255.0, 0.95] } else { STONE_EDGE };
            hud.frame(out, [x, y, w, th], 1.0, edge);
            y += th + hud.u * 3.0;
        }
        // the left column: objective, progress, eclipse, marks, stage
        let lw = hud.css(320.0);
        let wrap = lw / hud.u / 0.9;
        let mut ly = hud.h * 0.3;
        for (t, c) in [
            (&m.objective, hex(BRASS, 1.0)),
            (&m.progress, hex(STONE_TEXT, 1.0)),
            (&m.eclipse, hex(0xff9a7a, 1.0)),
            (&m.marks_said, hex(0xff9a7a, 1.0)),
            (&m.stage, hex(STONE_TEXT, 1.0)),
        ] {
            for l in dfo_ui::text::wrap_text(&font.fnt, t, wrap).into_iter().filter(|l| !l.is_empty()) {
                hud.text(out, font, &l, hud.css(14.0), ly, 0.9, c);
                ly += hud.line_h(font, 0.9) + hud.u;
            }
        }
        if let Some(g) = &m.gain {
            hud.text_c(out, font, g, hud.w / 2.0, hud.h * 0.4, 1.4, hex(BRASS, 1.0));
        }
        if let Some(d) = &m.door {
            let (dx, dy) = (d.x * hud.w, d.y * hud.h);
            let k = hud.css(10.0);
            hud.rect(out, dx - k / 2.0, dy - k / 2.0, k, k, hex(0xe8c473, 0.9));
            hud.text_c(out, font, &format!("{} m", d.dist), dx, dy + k, 0.8, hex(0xe8c473, 1.0));
        }
        let mut bx = hud.w - hud.css(12.0);
        let bh = hud.line_h(font, 1.0) + hud.css(12.0);
        for (id, label) in m.touch.iter().rev() {
            let bw = hud.text_w(font, label, 1.0) + hud.css(20.0);
            bx -= bw;
            let r = [bx, hud.h - bh - hud.css(14.0), bw, bh];
            hud.rect(out, r[0], r[1], r[2], r[3], STONE_BG);
            hud.frame(out, r, 1.0, STONE_EDGE);
            hud.text_c(out, font, label, bx + bw / 2.0, r[1] + hud.css(6.0), 1.0, hex(STONE_TEXT, 1.0));
            self.buttons.push((r, SpireRequest::Touch(id)));
            bx -= hud.css(8.0);
        }
    }

    /// The button under window `(x, y)`.
    pub fn hit(&self, x: f64, y: f64) -> Option<SpireRequest> {
        self.buttons.iter().find(|(r, _)| crate::kit::in_rect(*r, x, y)).map(|(_, q)| q.clone())
    }
}

// ── The boards window (egBoardWindow.js) ─────────────────────────────────────────────────────────────────────

pub const EG_BOARD_TABS: [&str; 6] = ["alone", "few", "company", "depths", "deepest", "runs"];

/// EG_BOARD_TAB_TEXT.
pub fn eg_board_tab_text(tab: &str) -> &'static str {
    match tab {
        "alone" => "The Descent: Alone",
        "few" => "The Descent: The Few",
        "company" => "The Descent: The Company",
        "depths" => "The Depths",
        "deepest" => "The Deepest Redoubts",
        _ => "Your last runs",
    }
}

/// EG_BOARD_TEXT.
pub mod board_text {
    pub const TITLE: &str = "The Boards of the Spire";
    pub const READING: &str = "Reading the boards...";
    pub fn failed(why: &str) -> String {
        format!("The boards cannot be read now ({why}).")
    }
    pub fn season(n: Option<i64>, day: Option<i64>) -> String {
        let q = |v: Option<i64>| v.map_or("?".to_string(), |v| v.to_string());
        format!("Season {}, day {}.", q(n), q(day))
    }
    pub const NO_DESCENT: &str = "No company has gone down this season.";
    pub const NO_DEPTHS: &str = "No hall has been cleared this season.";
    pub const NO_DEEPEST: &str = "No Redoubt has been taken yet.";
    pub const UNFALLEN: &str = "unfallen";
    pub const WAGERED: &str = "wagered";
    pub fn proclamation(name: &str, line: &str) -> String {
        if line.is_empty() {
            format!("This week's Proclamation: {name}")
        } else {
            format!("This week's Proclamation: {name} - {line}")
        }
    }
    pub fn best(h: i64, t: f64) -> String {
        format!("Your best: Hall {h} - {}", super::eg_board_clock(t))
    }
    pub const NO_BEST: &str = "Your best: no descent yet this season.";
    pub const NO_RUNS: &str = "No run is kept on this device yet.";
}

/// A board's row as egBoardView answers it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardRow {
    pub rank: String,
    pub who: String,
    pub sub: String,
    pub val: String,
    pub you: bool,
    pub flame: bool,
}

/// `egBoardView`'s answer for one tab.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardView {
    pub season: String,
    pub note: String,
    pub rows: Vec<BoardRow>,
    pub pinned: Option<BoardRow>,
    pub foot: Vec<String>,
}

/// What the boards window reads: the tab's view (the rules crate builds it with egBoardView over the account's
/// boards; [`board_text::READING`] while they load).
pub trait BoardState {
    fn view(&self, tab: &str) -> BoardView;
}

/// What a press on the boards window asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardRequest {
    /// Read this tab's board (the JS's `onTab`).
    Tab(&'static str),
    Close,
}

/// The boards window: the six tabs on the rail, the tab's rows.
#[derive(Debug, Clone, Default)]
pub struct EgBoardWindow {
    pub tab: usize,
    pub page: crate::kit::Page,
}

impl EgBoardWindow {
    pub fn page_view(&self, s: &dyn BoardState, font: &Font) -> PageView {
        let tab = EG_BOARD_TABS[self.tab.min(EG_BOARD_TABS.len() - 1)];
        let v = s.view(tab);
        let mut rows = vec![Row::title(eg_board_tab_text(tab))];
        if !v.season.is_empty() {
            rows.push(Row::note(v.season.clone()));
        }
        if !v.note.is_empty() {
            rows.push(Row::note(v.note.clone()));
        }
        let line = |r: &BoardRow| {
            let flame = if r.flame { format!(" - {}", board_text::UNFALLEN) } else { String::new() };
            let mut row =
                Row::plain(format!("{} {}{flame}", r.rank, r.who).trim().to_string(), vec![Cell::Text(r.val.clone())]);
            row.selected = r.you;
            let sub = (!r.sub.is_empty()).then(|| Row { tone: Tone::Dim, ..Row::note(format!("   {}", r.sub)) });
            (row, sub)
        };
        for r in &v.rows {
            let (a, b) = line(r);
            rows.push(a);
            rows.extend(b);
        }
        if let Some(p) = &v.pinned {
            rows.push(Row::note("..."));
            let (a, b) = line(p);
            rows.push(a);
            rows.extend(b);
        }
        rows.extend(v.foot.iter().map(|f| Row::note(f.clone())));
        let n = rows.len();
        let (rows, _) = wrap_rows(font, rows, vec![Vec::<()>::new(); n], true);
        PageView {
            title: board_text::TITLE.into(),
            tabs: EG_BOARD_TABS.iter().map(|t| short_tab(t).to_string()).collect(),
            tab: self.tab,
            rows,
            foot: String::new(),
        }
    }

    /// A press at virtual `(vx, vy)`.
    pub fn press(&mut self, s: &dyn BoardState, font: &Font, vx: f64, vy: f64) -> Option<BoardRequest> {
        let v = self.page_view(s, font);
        match self.page.hit(&v, vx, vy)? {
            PageHit::Close => Some(BoardRequest::Close),
            PageHit::Tab(i) => {
                self.tab = i;
                self.page.scroll = 0;
                Some(BoardRequest::Tab(EG_BOARD_TABS[i]))
            }
            _ => None,
        }
    }

    /// Escape closes; the arrows scroll.
    pub fn key(&mut self, s: &dyn BoardState, font: &Font, code: &str) -> Option<BoardRequest> {
        if code == "Escape" {
            return Some(BoardRequest::Close);
        }
        let v = self.page_view(s, font);
        self.page.key(&v, code);
        None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn BoardState, w: f64, h: f64, font: &Font) {
        let v = self.page_view(s, font);
        self.page.draw(out, &v, w, h, font);
    }
}

/// The rail's short names for the board tabs (the rail is 72 pixels).
fn short_tab(tab: &str) -> &'static str {
    match tab {
        "alone" => "Alone",
        "few" => "The Few",
        "company" => "Company",
        "depths" => "Depths",
        "deepest" => "Deepest",
        _ => "Last runs",
    }
}

// ── The start window (egStartPanel.js over egStartWindow.js) ─────────────────────────────────────────────────

/// EG_START_TEXT.
pub mod start_text {
    pub fn keys(n: i64) -> String {
        format!("Weir Keys: {n}")
    }
    pub const STAKE: &str = "Opening the breach stakes one Weir Key.";
    pub const REHEARSE_FREE: &str = "You can still rehearse Halls 1-5, free, once a day.";
    pub const WHERE: &str = "Where to start";
    pub fn without(names: &str) -> String {
        format!("Without {names}")
    }
    pub const WAGER_RULE: &str =
        "Up to three decrees, one from each family, for the whole breach. A wagered breach ranks on the Depths board only.";
    pub fn wager_count(n: usize, max: usize) -> String {
        format!("{n} of {max}")
    }
    pub const WAGER_SHOW: &str = "Show decrees";
    pub const WAGER_HIDE: &str = "Hide decrees";
    pub const OPEN: &str = "Open the breach";
    pub const PICK_FIRST: &str = "Choose where to start first.";
    pub const REHEARSE: &str = "Rehearse Halls 1-5";
    pub const BOARDS: &str = "Boards";
    pub const CANCEL: &str = "Cancel";
}

pub const EG_START_TICK: &str = "+";
pub const EG_START_CROSS: &str = "x";
/// EG_WAGER_FAMILY_WORDS, in the families' order.
pub const EG_WAGER_FAMILIES: [(&str, &str); 5] = [
    ("blows", "the blows"),
    ("legion", "the legion"),
    ("ground", "the ground"),
    ("covenant", "the Covenant"),
    ("lord", "the lord"),
];
/// egStartLaw.js EG_WAGER_MAX.
pub const EG_WAGER_MAX: usize = 3;

/// A place to start (`egStartModel().starts[i]`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartTile {
    pub ew: i64,
    pub name: String,
    pub band: String,
    /// Each companion's name and whether they may start here (none when alone).
    pub marks: Vec<(String, bool)>,
    pub missing: Vec<String>,
}

/// A decree of the Wager.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Decree {
    pub id: i64,
    pub name: String,
    pub line: String,
    pub held: bool,
}

/// `egStartModel`'s answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StartModel {
    pub keys: i64,
    pub quest_due: bool,
    pub rehearsal: bool,
    pub board: bool,
    pub starts: Vec<StartTile>,
    pub wager: Vec<i64>,
    /// Each family's key, words and decrees.
    pub families: Vec<(String, String, Vec<Decree>)>,
}

/// What the start window reads: the model, and the refusal the last Wager press drew (egWagerToggle's `why`).
pub trait StartState {
    fn model(&self) -> StartModel;
    fn why(&self) -> String {
        String::new()
    }
}

/// What a press on the start window asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartRequest {
    /// Open the breach from Redoubt `ew` (0 the first hall), with the model's Wager.
    Open {
        ew: i64,
    },
    /// Toggle a decree in the Wager (the rules answer egWagerToggle's new Wager or its refusal).
    ToggleDecree(i64),
    Rehearse,
    Boards,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StartAct {
    Pick(i64),
    Decree(i64),
    Fold,
    Open,
    Rehearse,
    Boards,
    Cancel,
}

/// The start window: where to start, the Wager by family, and the buttons.
#[derive(Debug, Clone, Default)]
pub struct EgStartWindow {
    pub pick: Option<i64>,
    pub wager_open: bool,
    pub page: crate::kit::Page,
    why: String,
    acts: Vec<Vec<StartAct>>,
}

impl EgStartWindow {
    pub fn page_view(&mut self, s: &dyn StartState, font: &Font) -> PageView {
        let m = s.model();
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |row: Row, a: Vec<StartAct>| {
            rows.push(row);
            acts.push(a);
        };
        push(Row::note(if m.keys > 0 { start_text::STAKE } else { text::NO_KEYS }), vec![]);
        if m.keys <= 0 && m.rehearsal {
            push(Row::note(start_text::REHEARSE_FREE), vec![]);
        }
        if m.quest_due {
            push(Row { tone: Tone::Bad, ..Row::note(text::QUEST_DUE) }, vec![]);
        }
        if m.keys > 0 {
            push(Row::title(start_text::WHERE), vec![]);
            for t in &m.starts {
                let marks: String =
                    t.marks.iter().map(|(_, c)| if *c { EG_START_TICK } else { EG_START_CROSS }).collect();
                let label = format!(
                    "{} - {}{}",
                    t.name,
                    t.band,
                    if marks.is_empty() { String::new() } else { format!(" [{marks}]") }
                );
                let on = self.pick == Some(t.ew);
                let mut row = Row::plain(label, vec![Cell::Toggle(on)]);
                row.selected = on;
                push(row, vec![StartAct::Pick(t.ew)]);
                if !t.missing.is_empty() {
                    push(Row { tone: Tone::Dim, ..Row::note(start_text::without(&eg_names_text(&t.missing))) }, vec![]);
                }
            }
            let held: Vec<String> = m
                .families
                .iter()
                .flat_map(|f| f.2.iter())
                .filter(|d| m.wager.contains(&d.id))
                .map(|d| d.name.clone())
                .collect();
            push(
                Row::plain(
                    text::wager(&held.join(", ")),
                    vec![
                        Cell::Text(start_text::wager_count(m.wager.len(), EG_WAGER_MAX)),
                        Cell::Button { label: if self.wager_open { "Hide" } else { "Show" }.into(), enabled: true },
                    ],
                ),
                vec![StartAct::Fold, StartAct::Fold],
            );
            if self.wager_open {
                push(Row::note(start_text::WAGER_RULE), vec![]);
                for (_, words, decrees) in &m.families {
                    push(Row::title(capitalise(words)), vec![]);
                    for d in decrees {
                        push(
                            Row::plain(format!("{} - {}", d.name, d.line), vec![Cell::Toggle(d.held)]),
                            vec![StartAct::Decree(d.id)],
                        );
                    }
                }
            }
        }
        let mut buttons = Vec::new();
        let mut bacts = Vec::new();
        if m.keys > 0 {
            buttons.push(Cell::Button { label: "Open".into(), enabled: true });
            bacts.push(StartAct::Open);
        }
        if m.rehearsal {
            buttons.push(Cell::Button { label: "Rehearse".into(), enabled: true });
            bacts.push(StartAct::Rehearse);
        }
        if m.board {
            buttons.push(Cell::Button { label: start_text::BOARDS.into(), enabled: true });
            bacts.push(StartAct::Boards);
        }
        buttons.push(Cell::Button { label: start_text::CANCEL.into(), enabled: true });
        bacts.push(StartAct::Cancel);
        push(Row::plain("", buttons), bacts);
        let (rows, acts) = wrap_rows(font, rows, acts, false);
        self.acts = acts;
        let why = s.why();
        PageView {
            title: format!("{} - {}", text::NAME, start_text::keys(m.keys)),
            tabs: Vec::new(),
            tab: 0,
            rows,
            foot: if !self.why.is_empty() { self.why.clone() } else { why },
        }
    }

    pub fn press(&mut self, s: &dyn StartState, font: &Font, vx: f64, vy: f64) -> Option<StartRequest> {
        let v = self.page_view(s, font);
        let act = match self.page.hit(&v, vx, vy)? {
            PageHit::Close => StartAct::Cancel,
            PageHit::Row(r) => *self.acts.get(r)?.first()?,
            PageHit::Cell { row, cell, .. } => *self.acts.get(row)?.get(cell).or(self.acts.get(row)?.first())?,
            _ => return None,
        };
        self.why.clear();
        match act {
            StartAct::Pick(ew) => {
                self.pick = Some(ew);
                None
            }
            StartAct::Decree(id) => Some(StartRequest::ToggleDecree(id)),
            StartAct::Fold => {
                self.wager_open = !self.wager_open;
                None
            }
            StartAct::Open => match self.pick {
                Some(ew) => Some(StartRequest::Open { ew }),
                None => {
                    self.why = start_text::PICK_FIRST.into();
                    None
                }
            },
            StartAct::Rehearse => Some(StartRequest::Rehearse),
            StartAct::Boards => Some(StartRequest::Boards),
            StartAct::Cancel => Some(StartRequest::Cancel),
        }
    }

    pub fn key(&mut self, s: &dyn StartState, font: &Font, code: &str) -> Option<StartRequest> {
        if code == "Escape" {
            return Some(StartRequest::Cancel);
        }
        let v = self.page_view(s, font);
        self.page.key(&v, code);
        None
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn StartState, w: f64, h: f64, font: &Font) {
        let v = self.page_view(s, font);
        self.page.draw(out, &v, w, h, font);
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A page row's label cut into rows that fit (a row with cells keeps its one line); a continuation row is
/// indented and answers nothing.
fn wrap_rows<T>(font: &Font, rows: Vec<Row>, acts: Vec<Vec<T>>, tabs: bool) -> (Vec<Row>, Vec<Vec<T>>) {
    let content =
        if tabs { dfo_ui::page::CONTENT[2] } else { dfo_ui::page::CONTENT[0] + dfo_ui::page::CONTENT[2] - 4.0 };
    let (mut out, mut out_acts) = (Vec::new(), Vec::new());
    for (row, a) in rows.into_iter().zip(acts) {
        let w = content - 8.0 - if row.tone == Tone::Title { 0.0 } else { 4.0 };
        if !row.cells.is_empty() || dfo_ui::text::measure_text(&font.fnt, &row.label) <= w {
            out.push(row);
            out_acts.push(a);
            continue;
        }
        let lines = dfo_ui::text::wrap_text(&font.fnt, &row.label, w - 8.0);
        let mut a = Some(a);
        for (i, l) in lines.into_iter().enumerate() {
            let label = if i == 0 { l } else { format!("  {l}") };
            out.push(Row { label, ..row.clone() });
            out_acts.push(a.take().unwrap_or_default());
        }
    }
    (out, out_acts)
}

// ── The breach's panel: the Vestige offer and the company's questions (egHud.js drawEgPanel) ─────────────────

/// An offered card (`egPanelModel().offer.cards[i]`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OfferCard {
    /// Its key, 1..6.
    pub key: i64,
    pub name: String,
    pub line: String,
    pub accord: String,
    pub completes: String,
}

/// A question the company answers (`asks[i]`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ask {
    pub q: String,
    pub title: String,
    pub line: String,
    pub opts: Vec<String>,
    pub left: f64,
    /// My vote, an option's index.
    pub mine: Option<usize>,
    /// Votes an option.
    pub tally: Vec<i64>,
}

/// `egPanelModel`'s answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PanelModel {
    pub cards: Vec<OfferCard>,
    /// How many cards to take.
    pub n: i64,
    pub surplus: i64,
    pub asks: Vec<Ask>,
}

/// What a press on the panel asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelRequest {
    /// Take the card with this key.
    Take(i64),
    /// Vote option `opt` on question `q`.
    Vote {
        q: String,
        opt: usize,
    },
    /// Spend a Surplus on a fourth card, or on new cards.
    SurplusCard,
    SurplusReroll,
}

#[derive(Debug, Clone, PartialEq)]
enum PanelAct {
    Take(i64),
    Vote(String, usize),
    Card,
    Reroll,
}

/// The panel over the Spire's screen.
#[derive(Debug, Clone, Default)]
pub struct EgPanel {
    pub page: crate::kit::Page,
    acts: Vec<Vec<PanelAct>>,
}

impl EgPanel {
    pub fn page_view(&mut self, m: &PanelModel, font: &Font) -> PageView {
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let title = if m.cards.is_empty() {
            panel_text::WORD.to_string()
        } else if m.n > 1 {
            panel_text::offer_many(m.n)
        } else {
            panel_text::OFFER.to_string()
        };
        for c in &m.cards {
            rows.push(Row::plain(
                format!("{}. {}", c.key, c.name),
                vec![Cell::Button { label: "Take".into(), enabled: true }],
            ));
            acts.push(vec![PanelAct::Take(c.key)]);
            for t in [&c.line, &c.accord, &c.completes].into_iter().filter(|t| !t.is_empty()) {
                rows.push(Row::note(format!("   {t}")));
                acts.push(vec![]);
            }
        }
        if m.surplus > 0 && !m.cards.is_empty() {
            rows.push(Row::plain(
                panel_text::surplus_card(m.surplus),
                vec![Cell::Button { label: "Spend".into(), enabled: true }],
            ));
            acts.push(vec![PanelAct::Card]);
            rows.push(Row::plain(
                panel_text::SURPLUS_REROLL,
                vec![Cell::Button { label: "Spend".into(), enabled: true }],
            ));
            acts.push(vec![PanelAct::Reroll]);
        }
        for a in &m.asks {
            rows.push(Row::title(format!("{} - {}", a.title, crate::elitegates::eg_count_text(a.left))));
            acts.push(vec![]);
            if !a.line.is_empty() {
                rows.push(Row::note(a.line.clone()));
                acts.push(vec![]);
            }
            for (i, o) in a.opts.iter().enumerate() {
                let n = a.tally.get(i).copied().unwrap_or(0);
                let mut row = Row::plain(o.clone(), vec![Cell::Text(n.to_string()), Cell::Toggle(a.mine == Some(i))]);
                row.selected = a.mine == Some(i);
                rows.push(row);
                acts.push(vec![PanelAct::Vote(a.q.clone(), i)]);
            }
        }
        if !m.asks.is_empty() {
            rows.push(Row::note(panel_text::MAJORITY));
            acts.push(vec![]);
        }
        let (rows, acts) = wrap_rows(font, rows, acts, false);
        self.acts = acts;
        PageView {
            title,
            tabs: Vec::new(),
            tab: 0,
            rows,
            foot: if m.surplus > 0 { panel_text::surplus(m.surplus) } else { panel_text::NOTE_KEYS.into() },
        }
    }

    fn act(a: &PanelAct) -> PanelRequest {
        match a {
            PanelAct::Take(k) => PanelRequest::Take(*k),
            PanelAct::Vote(q, o) => PanelRequest::Vote { q: q.clone(), opt: *o },
            PanelAct::Card => PanelRequest::SurplusCard,
            PanelAct::Reroll => PanelRequest::SurplusReroll,
        }
    }

    pub fn press(&mut self, m: &PanelModel, font: &Font, vx: f64, vy: f64) -> Option<PanelRequest> {
        let v = self.page_view(m, font);
        let row = match self.page.hit(&v, vx, vy)? {
            PageHit::Row(r) | PageHit::Cell { row: r, .. } => r,
            _ => return None,
        };
        self.acts.get(row)?.first().map(Self::act)
    }

    /// The keys: 1-6 take a card, Y answers Ready, R asks for a respite.
    pub fn key(&mut self, m: &PanelModel, font: &Font, code: &str) -> Option<PanelRequest> {
        if let Some(d) = code.strip_prefix("Digit").and_then(|d| d.parse::<i64>().ok()) {
            return m.cards.iter().any(|c| c.key == d).then_some(PanelRequest::Take(d));
        }
        let vote = |q: &str| {
            m.asks
                .iter()
                .find(|a| a.q == q)
                .map(|a| PanelRequest::Vote { q: a.q.clone(), opt: a.opts.len().saturating_sub(1) })
        };
        match code {
            "KeyY" => vote("ready"),
            "KeyR" => vote("respite"),
            _ => {
                let v = self.page_view(m, font);
                self.page.key(&v, code);
                None
            }
        }
    }

    pub fn draw(&mut self, out: &mut Quads, m: &PanelModel, w: f64, h: f64, font: &Font) {
        let v = self.page_view(m, font);
        self.page.draw(out, &v, w, h, font);
    }
}

// ── The recap (egHud.js egRecapModel's card) ─────────────────────────────────────────────────────────────────

/// `egRecapModel`'s answer, the parts the card shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recap {
    pub title: String,
    pub time: String,
    pub why_text: String,
    pub circles: Vec<String>,
    pub members: Vec<RecapMember>,
    pub vestiges: Vec<String>,
    pub capstones: Vec<String>,
    pub accords: Vec<String>,
    pub opened: i64,
    pub board: String,
}

/// What a press on the recap asks: it only closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecapRequest {
    Close,
}

/// The recap's page.
#[derive(Debug, Clone, Default)]
pub struct EgRecap {
    pub page: crate::kit::Page,
}

impl EgRecap {
    pub fn page_view(r: &Recap, font: &Font) -> PageView {
        let mut rows = vec![Row::title(r.title.clone()), Row::note(pres::recap_time(&r.time))];
        if !r.why_text.is_empty() {
            rows.push(Row::note(r.why_text.clone()));
        }
        if !r.board.is_empty() {
            rows.push(Row { tone: Tone::Good, ..Row::note(r.board.clone()) });
        }
        if r.opened > 0 {
            rows.push(Row::note(pres::recap_reliquaries(r.opened)));
        }
        let mut section = |title: &str, items: Vec<String>| {
            if !items.is_empty() {
                rows.push(Row::title(title));
                rows.extend(items.into_iter().map(|i| Row::plain(i, vec![])));
            }
        };
        section(panel_text::CIRCLES, r.circles.clone());
        section(panel_text::COMPANY, r.members.iter().map(eg_recap_member_line).collect());
        section(panel_text::VESTIGES, r.vestiges.clone());
        section(pres::RECAP_CAPSTONES, r.capstones.clone());
        section(pres::RECAP_ACCORDS, r.accords.clone());
        let n = rows.len();
        let (rows, _) = wrap_rows(font, rows, vec![Vec::<()>::new(); n], false);
        PageView { title: pres::RECAP_HEAD.into(), tabs: Vec::new(), tab: 0, rows, foot: pres::RECAP_CLOSE.into() }
    }

    pub fn press(&mut self, r: &Recap, font: &Font, vx: f64, vy: f64) -> Option<RecapRequest> {
        let v = Self::page_view(r, font);
        (self.page.hit(&v, vx, vy)? == PageHit::Close).then_some(RecapRequest::Close)
    }

    pub fn key(&mut self, r: &Recap, font: &Font, code: &str) -> Option<RecapRequest> {
        if matches!(code, "Enter" | "NumpadEnter" | "Escape") {
            return Some(RecapRequest::Close);
        }
        let v = Self::page_view(r, font);
        self.page.key(&v, code);
        None
    }

    pub fn draw(&mut self, out: &mut Quads, r: &Recap, w: f64, h: f64, font: &Font) {
        let v = Self::page_view(r, font);
        self.page.draw(out, &v, w, h, font);
    }
}

/// The arrival card a hall shows on waking (egArrivalCard's answer, faded by [`title_card_model`]).
pub fn draw_eg_arrival(out: &mut Quads, font: &Font, hud: Hud, card: &crate::gate::TitleCard) {
    let c = crate::gate::TitleCard { color: card.color.or(Some([0.91, 0.77, 0.45])), ..card.clone() };
    crate::gate::draw_title_card(out, font, hud, &c);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clocks_and_ranks() {
        assert_eq!(eg_board_clock(59.9), "0:59");
        assert_eq!(eg_board_clock(3725.0), "1:02:05");
        assert_eq!(eg_rank_text(1.0), "1st");
        assert_eq!(eg_rank_text(12.0), "12th");
        assert_eq!(eg_rank_text(23.0), "23rd");
        assert_eq!(eg_count_text(61_001.0), "1:02");
    }

    #[test]
    fn names_join_with_and() {
        let n = |v: &[&str]| eg_names_text(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(n(&["A"]), "A");
        assert_eq!(n(&["A", "B", "C"]), "A, B and C");
    }

    #[test]
    fn the_start_window_asks_where_first() {
        struct S;
        impl StartState for S {
            fn model(&self) -> StartModel {
                StartModel {
                    keys: 1,
                    starts: vec![StartTile { ew: 0, name: "Hall 1".into(), ..StartTile::default() }],
                    ..StartModel::default()
                }
            }
        }
        let font = Font {
            fnt: dfo_assets::fnt::FntFile {
                fixed_width: 4,
                fixed_height: 7,
                glyphs: vec![
                    dfo_assets::fnt::FntGlyph { width: 4, data: Vec::new() };
                    dfo_assets::fnt::FNT_GLYPH_COUNT
                ],
            },
            tex: dfo_ui::TexId(0),
        };
        let mut w = EgStartWindow::default();
        let v = w.page_view(&S, &font);
        let open_row = v.rows.len() - 1;
        let y = dfo_ui::page::CONTENT[1] + open_row as f64 * dfo_ui::page::ROW_H + 5.0;
        // the Open button is the first of the last row's two cells
        let x = dfo_ui::page::CONTENT[0] + dfo_ui::page::CONTENT[2]
            - 2.0
            - 2.0 * (dfo_ui::page::CELL_W + dfo_ui::page::CELL_GAP)
            + 10.0;
        assert_eq!(w.press(&S, &font, x, y), None);
        assert_eq!(w.page_view(&S, &font).foot, start_text::PICK_FIRST);
        let pick_y = dfo_ui::page::CONTENT[1] + 2.0 * dfo_ui::page::ROW_H + 5.0;
        assert_eq!(w.press(&S, &font, 100.0, pick_y), None);
        assert_eq!(w.pick, Some(0));
        assert_eq!(w.press(&S, &font, x, y), Some(StartRequest::Open { ew: 0 }));
    }
}
