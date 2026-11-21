//! The captain's page and star sky words (`src/ui/captainPage.js`, `src/ui/captainTreeWindow.js`): a crown's perks in
//! words, the standing and level meters, each star's kind and stat lines, and the sky's summary. The ledger and the
//! tree are dfo-sysb's ports of `src/systems/naval/captainLedger.js` and `src/systems/naval/captainTree.js`.

use dfo_actors::poi::text::format_number;
use dfo_sysb::naval::captain_ledger::{next_rank_of, CROWN_RANKS};
use dfo_sysb::naval::captain_tree::{star_stats, xp_for_level, CAPTAIN_STATS};
use serde_json::{json, Value};

use crate::js::{max, min, num_v, number_to_string, round, t, truthy};

fn pc(x: f64) -> String {
    format!("{}%", number_to_string(round(x * 100.0)))
}

/// `perkWords(p)`: a rank's perks (`yard`, `pay`, `offers`, `marque`, `admiralty`, `seasoned`, `relief`) in words.
pub fn perk_words(p: &Value) -> String {
    if !truthy(Some(p)) {
        return String::new();
    }
    let n = |k: &str| crate::js::to_number(p.get(k));
    let on = |k: &str| truthy(p.get(k));
    let mut out = Vec::new();
    if on("yard") {
        out.push(format!("the shipwright's repairs and powder {} off", pc(n("yard"))));
    }
    if on("pay") || on("offers") {
        let offers = if on("offers") {
            let o = n("offers");
            format!(", {} more {} a day", number_to_string(o), if o == 1.0 { "offer" } else { "offers" })
        } else {
            String::new()
        };
        out.push(format!("the harbor board pays {} more{offers}", pc(n("pay"))));
    }
    for (k, w) in [
        ("marque", "a letter of marque"),
        ("admiralty", "the Admiralty's Carrack"),
        ("seasoned", "seasoned hands hired"),
        ("relief", "its navy always answers you"),
    ] {
        if on(k) {
            out.push(w.to_string());
        }
    }
    out.join(" - ")
}

/// A meter: how far, of how much, and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct Meter {
    pub now: f64,
    pub max: f64,
    pub label: String,
}

/// `standingMeter(standing, rank)`: the way from the rank's floor to the next rank (`rank` its index and floor).
pub fn standing_meter(standing: f64, rank: usize, at: f64) -> Meter {
    let floor = if at.is_finite() { at } else { min(0.0, standing) };
    match CROWN_RANKS.get(rank + 1) {
        Some(next) => Meter {
            now: max(0.0, standing - floor),
            max: next.at - floor,
            label: format!("{} to {}", number_to_string(next_rank_of(standing).map_or(0.0, |(_, w)| w)), next.title),
        },
        None => Meter { now: 1.0, max: 1.0, label: "The highest rank".into() },
    }
}

/// `levelMeter(stars)`: the way through the captain's level (`stars` the tree's `{ level, xp, next }`).
pub fn level_meter(stars: &Value) -> Option<Meter> {
    if !truthy(Some(stars)) {
        return None;
    }
    let level = num_v(stars.get("level")).unwrap_or(f64::NAN);
    let xp = num_v(stars.get("xp")).unwrap_or(f64::NAN);
    let floor = xp_for_level(level);
    let Some(next) = stars.get("next").filter(|n| !n.is_null()).map(|n| num_v(Some(n)).unwrap_or(f64::NAN)) else {
        return Some(Meter { now: 1.0, max: 1.0, label: t("captain.page.top", "Maximum level", &json!({})) });
    };
    Some(Meter {
        now: max(0.0, xp - floor),
        max: max(1.0, next - floor),
        label: t(
            "captain.page.toNext",
            "{n} XP to level {level}",
            &json!({ "n": format_number(max(0.0, next - xp)), "level": level + 1.0 }),
        ),
    })
}

/// `NAMES[id]()`: a star's name; None for an id the sky does not hold.
pub fn star_name(id: &str) -> Option<String> {
    let (k, en) = match id {
        "helm" => ("helm", "The Helm"),
        "m_way1" => ("mWay1", "Trimmed Sheets"),
        "m_way2" => ("mWay2", "Full and By"),
        "m_clean" => ("mClean", "Clean Bottom"),
        "m_way3" => ("mWay3", "Studding Sails"),
        "m_wind" => ("mWind", "Master of the Wind"),
        "m_oar1" => ("mOar1", "Stroke Oar"),
        "m_turn1" => ("mTurn1", "Lee Helm"),
        "m_quick" => ("mQuick", "Quick in Stays"),
        "m_oar2" => ("mOar2", "Double-Banked Oars"),
        "m_hold1" => ("mHold1", "Tight Stowage"),
        "m_hold2" => ("mHold2", "Dunnage and Ballast"),
        "m_deep" => ("mDeep", "Deep Hold"),
        "m_trade1" => ("mTrade1", "Harbor Bargains"),
        "m_prince" => ("mPrince", "Merchant Prince"),
        "m_hull1" => ("mHull1", "Doubled Planking"),
        "m_rep1" => ("mRep1", "Carpenter's Mate"),
        "m_oak" => ("mOak", "Heart of Oak"),
        "m_hull2" => ("mHull2", "Copper Sheathing"),
        "m_iron" => ("mIron", "Ironsides"),
        "c_rel1" => ("cRel1", "Gun Drill"),
        "c_rel2" => ("cRel2", "Powder Monkeys"),
        "c_drill" => ("cDrill", "Smart Gun Crews"),
        "c_harm1" => ("cHarm1", "Double-Shotted"),
        "c_line" => ("cLine", "Ship of the Line"),
        "c_aim1" => ("cAim1", "Gun Captain"),
        "c_aim2" => ("cAim2", "Quoin and Handspike"),
        "c_long" => ("cLong", "Long Shot"),
        "c_harm2" => ("cHarm2", "Between Wind and Water"),
        "c_shot1" => ("cShot1", "The Shot Locker"),
        "c_grape" => ("cGrape", "Canister and Grape"),
        "c_chain" => ("cChain", "Bar and Chain"),
        "c_hot" => ("cHot", "Hot Shot Furnace"),
        "c_board1" => ("cBoard1", "Boarding Pikes"),
        "c_ram1" => ("cLines", "Long Lines"),
        "c_irons" => ("cIrons", "Grappling Irons"),
        "c_board2" => ("cBoard2", "Cutlass Drill"),
        "c_creed" => ("cCreed", "Boarders Away"),
        _ => return None,
    };
    Some(t(&format!("captain.star.{k}"), en, &json!({})))
}

/// `starKindWords(star)`: "The Master · notable"; the start star its own words.
pub fn star_kind_words(kind: &str, sec: &str) -> String {
    if kind == "start" {
        return t("captain.kind.start", "Starting star", &json!({}));
    }
    let half = if sec == "master" {
        t("captain.half.master", "The Master", &json!({}))
    } else {
        t("captain.half.commander", "The Commander", &json!({}))
    };
    let k = match kind {
        "keystone" => t("captain.kind.keystone", "keystone", &json!({})),
        "notable" => t("captain.kind.notable", "notable", &json!({})),
        _ => t("captain.kind.small", "star", &json!({})),
    };
    format!("{half} · {k}")
}

fn stat_label(key: &str) -> Option<String> {
    let en = match key {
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
    };
    Some(t(&format!("captain.stat.{key}"), en, &json!({})))
}

/// `starStatWords(key, v)`: a stat's line, "Gun damage +6%"; boarders a count; reload quicker or slower.
pub fn star_stat_words(key: &str, v: f64) -> String {
    let sign = if v > 0.0 {
        "+"
    } else if v < 0.0 {
        "-"
    } else {
        ""
    };
    let a = v.abs();
    let pct = format!("{}%", number_to_string(round(a * 100.0)));
    if key == "reload" {
        return if v >= 0.0 {
            t("captain.stat.reloadQuick", "Guns reload {n} faster", &json!({ "n": pct }))
        } else {
            t("captain.stat.reloadSlow", "Guns reload {n} slower", &json!({ "n": pct }))
        };
    }
    let n = if key == "boarders" { format!("{sign}{}", number_to_string(round(a))) } else { format!("{sign}{pct}") };
    format!("{} {n}", stat_label(key).unwrap_or_else(|| key.to_string()))
}

/// `skySummary(held)`: every stat the held stars move, in the tree's order: (key, line, a loss).
pub fn sky_summary(held: &Value) -> Vec<(&'static str, String, bool)> {
    let s = star_stats(held);
    CAPTAIN_STATS
        .iter()
        .zip(s)
        .filter(|(_, v)| *v != 0.0 && !v.is_nan())
        .map(|(k, v)| (*k, star_stat_words(k, v), v < 0.0))
        .collect()
}
