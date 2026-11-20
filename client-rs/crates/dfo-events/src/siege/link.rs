//! A battle as the page holds it and the HUD says it, ported from `src/net/siege/siegeLink.js`: the state, one word
//! of the referee folded in, the bar, the works, the sides, my own lines, the result card and the Honours' words.
//!
//! Each side's heraldry on the HUD (`siegeHudModel`'s `arms`, `fightArmed`) is src/net/heraldryLaw.js's reading, not in
//! this crate; the host adds it.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use super::referee::{
    is_siege_npc_id, siege_next_wave, siege_npc_at, siege_throne, siege_wave_ms, SIEGE_BANNER_NAMES, SIEGE_NPC_KINDS,
    SIEGE_SPECTATORS_MAX,
};
use crate::js::{grouped, num_str, JsMath};

/// One fighter on the roll call.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SiegeFighter {
    pub hp: f64,
    pub max: f64,
    pub down: bool,
    pub side: Option<&'static str>,
}
/// One of the relay's own fighters as the page holds it: where the field's frame said it stood at `at` and where it
/// walks, its vitality, its blow's landing, when a blow last met it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SiegeNpc {
    pub id: String,
    pub kind: String,
    pub hp: f64,
    pub max: f64,
    pub x: f64,
    pub z: f64,
    pub tx: f64,
    pub tz: f64,
    pub at: f64,
    pub down: bool,
    pub atk: f64,
    #[serde(rename = "hurtAt")]
    pub hurt_at: f64,
}
/// The battle's end: its result and the reached flag.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SiegeEnd {
    pub r: Value,
    pub a: Value,
}
/// The battle's state as the page holds it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SiegeState {
    pub banners: Vec<Value>,
    pub throne: f64,
    #[serde(rename = "startMs")]
    pub start_ms: f64,
    #[serde(rename = "endMs")]
    pub end_ms: f64,
    pub counts: Vec<f64>,
    pub roll: BTreeMap<String, SiegeFighter>,
    pub end: Option<SiegeEnd>,
    pub receipt: Option<Value>,
    pub no: Option<Value>,
    #[serde(rename = "heardAt")]
    pub heard_at: f64,
    #[serde(rename = "fellAt")]
    pub fell_at: BTreeMap<String, f64>,
    pub gate: Option<Vec<f64>>,
    pub ram: Option<Vec<f64>>,
    pub walls: f64,
    pub npcs: Vec<SiegeNpc>,
    pub revolt: bool,
}
/// Nothing heard yet.
pub fn siege_state_empty() -> SiegeState {
    SiegeState {
        banners: Vec::new(),
        throne: 0.0,
        start_ms: 0.0,
        end_ms: 0.0,
        counts: vec![0.0, 0.0, 0.0],
        roll: BTreeMap::new(),
        end: None,
        receipt: None,
        no: None,
        heard_at: 0.0,
        fell_at: BTreeMap::new(),
        gate: None,
        ram: None,
        walls: 0.0,
        npcs: Vec::new(),
        revolt: false,
    }
}
/// Where one of the relay's own fighters stands at `now`.
pub fn siege_npc_shown(n: &SiegeNpc, now: f64) -> [f64; 2] {
    siege_npc_at(&n.kind, n.x, n.z, n.tx, n.tz, n.at, now)
}
const SIDE: [Option<&str>; 3] = [None, Some("attack"), Some("defend")];

fn f(w: &Value, k: &str) -> f64 {
    w.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn idx(v: &Value, i: usize) -> f64 {
    v.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn nums(v: Option<&Value>) -> Option<Vec<f64>> {
    v.and_then(Value::as_array).map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect())
}
fn present(v: Option<&Value>) -> Option<&Value> {
    v.filter(|x| !x.is_null())
}

/// One word folded in: the roll call replaces every fighter's; one fighter's vitality, fall and rise move its own; the
/// field replaces the field; the end is said once, and a receipt once heard is kept.
pub fn fold_siege(s: &SiegeState, g: Option<&Value>, now: f64) -> SiegeState {
    let Some(g) = g.filter(|g| !g.is_null()) else { return s.clone() };
    let id = g.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let mut out = s.clone();
    match g.get("k").and_then(Value::as_str).unwrap_or("") {
        "st" => {
            out.roll = BTreeMap::new();
            for e in g.get("f").and_then(Value::as_array).into_iter().flatten() {
                let side = e.get(4).and_then(Value::as_f64).unwrap_or(0.0);
                let side =
                    if side >= 0.0 && side.fract() == 0.0 { SIDE.get(side as usize).copied().flatten() } else { None };
                let key = e.get(0).and_then(Value::as_str).unwrap_or("").to_string();
                out.roll.insert(key, SiegeFighter { hp: idx(e, 1), max: idx(e, 2), down: idx(e, 3) == 1.0, side });
            }
        }
        "hp" => {
            let (h, m) = (f(g, "h"), f(g, "m"));
            if is_siege_npc_id(&id) {
                for n in out.npcs.iter_mut().filter(|n| n.id == id) {
                    n.down = if h > 0.0 { n.down } else { true };
                    n.hurt_at = if h < n.hp { now } else { n.hurt_at };
                    n.hp = h;
                    n.max = m;
                }
            } else {
                let was = s.roll.get(&id);
                let down = if h > 0.0 { false } else { was.is_some_and(|w| w.down) };
                out.roll.insert(id, SiegeFighter { hp: h, max: m, down, side: was.and_then(|w| w.side) });
            }
        }
        "fell" => {
            if is_siege_npc_id(&id) {
                for n in out.npcs.iter_mut().filter(|n| n.id == id) {
                    let [x, z] = siege_npc_shown(n, now);
                    (n.x, n.z, n.tx, n.tz, n.at) = (x, z, x, z, now);
                    (n.hp, n.down, n.atk) = (0.0, true, 0.0);
                }
            } else {
                let was = s.roll.get(&id);
                let fighter = SiegeFighter {
                    hp: 0.0,
                    max: was.map_or(0.0, |w| w.max),
                    down: true,
                    side: was.and_then(|w| w.side),
                };
                out.roll.insert(id.clone(), fighter);
                out.fell_at.insert(id, now);
            }
        }
        "up" => {
            let was = s.roll.get(&id);
            let max = was.map_or(0.0, |w| w.max);
            out.roll.insert(id, SiegeFighter { hp: max, max, down: false, side: was.and_then(|w| w.side) });
        }
        "f" => {
            out.banners = g.get("b").and_then(Value::as_array).cloned().unwrap_or_default();
            out.throne = f(g, "th");
            out.start_ms = f(g, "s");
            out.end_ms = f(g, "e");
            out.counts = nums(g.get("n")).unwrap_or_default();
            out.gate = nums(present(g.get("g")));
            out.ram = nums(present(g.get("r")));
            out.walls = present(g.get("w")).map_or(0.0, |v| v.as_f64().unwrap_or(f64::NAN));
            out.npcs = g
                .get("np")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|e| {
                    let nid = e.get(0).and_then(Value::as_str).unwrap_or("").to_string();
                    let was = s.npcs.iter().find(|n| n.id == nid);
                    let (hp, max, down) = (idx(e, 2), idx(e, 3), idx(e, 8) == 1.0);
                    if let Some(w) = was.filter(|w| w.down && down) {
                        return SiegeNpc { hp, max, ..w.clone() };
                    }
                    let code = idx(e, 1);
                    let kind = if code >= 0.0 && code.fract() == 0.0 {
                        SIEGE_NPC_KINDS.get(code as usize).copied()
                    } else {
                        None
                    };
                    SiegeNpc {
                        id: nid,
                        kind: kind.unwrap_or("").to_string(),
                        hp,
                        max,
                        x: idx(e, 4),
                        z: idx(e, 5),
                        tx: idx(e, 6),
                        tz: idx(e, 7),
                        at: now,
                        down,
                        atk: idx(e, 9),
                        hurt_at: was.map_or(f64::NEG_INFINITY, |w| w.hurt_at),
                    }
                })
                .collect();
            out.revolt = f(g, "v") == 1.0;
        }
        "end" => {
            out.end = Some(SiegeEnd {
                r: g.get("r").cloned().unwrap_or(Value::Null),
                a: g.get("a").cloned().unwrap_or(Value::Null),
            });
            if let Some(rc) = present(g.get("rc")) {
                out.receipt = Some(rc.clone());
            }
        }
        "no" => out.no = g.get("m").cloned(),
        _ => return s.clone(),
    }
    out.heard_at = now;
    out
}

/// A guild as the HUD names it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SiegeGuild {
    pub name: Option<String>,
    pub tag: Option<String>,
}
/// The battle the HUD stands for: its seat, kind, tier and the two guilds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SiegeBattle {
    pub seat: String,
    pub kind: String,
    pub tier: String,
    pub attacker: Option<SiegeGuild>,
    pub defender: Option<SiegeGuild>,
}
fn tag_of(g: Option<&SiegeGuild>) -> String {
    match g {
        Some(SiegeGuild { tag: Some(t), .. }) if !t.is_empty() => t.clone(),
        Some(g) => g.name.clone().unwrap_or_default(),
        None => String::new(),
    }
}
fn name_of(g: Option<&SiegeGuild>) -> String {
    g.and_then(|g| g.name.clone()).unwrap_or_default()
}
/// mm:ss (h:mm:ss past the hour), never negative.
pub fn siege_clock_text(ms: f64) -> String {
    let t = 0f64.js_max((ms / 1000.0).ceil());
    let ss = format!("{:0>2}", num_str(t % 60.0));
    if t >= 3600.0 {
        format!("{}:{:0>2}:{ss}", num_str((t / 3600.0).floor()), num_str((t / 60.0).floor() % 60.0))
    } else {
        format!("{}:{ss}", num_str((t / 60.0).floor()))
    }
}
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
/// A banner's mark: `~` a banner being raised from the other side, its raise beside it.
pub fn banner_mark(b: &Value, att: Option<&SiegeGuild>, def: Option<&SiegeGuild>) -> String {
    let (held, raise, by) = (b.get(0), idx(b, 1), b.get(2));
    if truthy(by) && by != held && raise > 0.0 {
        return format!("~ {}/20", num_str(raise));
    }
    match held.and_then(Value::as_f64) {
        Some(1.0) => format!("^ {}", tag_of(att)),
        Some(2.0) => format!("o {}", tag_of(def)),
        _ => "-".into(),
    }
}
fn is_revolt(s: &SiegeState, battle: &SiegeBattle) -> bool {
    battle.kind == "revolt" || s.revolt
}
/// The bar: the title line and the banners' line.
pub fn siege_bar_lines(s: &SiegeState, battle: &SiegeBattle, now: f64) -> [String; 2] {
    let revolt = is_revolt(s, battle);
    let (att, def) = (battle.attacker.as_ref(), battle.defender.as_ref());
    let foe = if revolt { "THE RISING".to_string() } else { format!("{} <{}>", name_of(att), tag_of(att)) };
    let head = format!("{}   {} <{}>   vs   {foe}", battle.seat.to_uppercase(), name_of(def), tag_of(def));
    let clock = if s.start_ms == 0.0 || s.start_ms.is_nan() {
        String::new()
    } else if now < s.start_ms {
        format!("joined in {}", siege_clock_text(s.start_ms - now))
    } else {
        siege_clock_text(s.end_ms - now)
    };
    let title = format!("{head}   {clock}").trim_end().to_string();
    if revolt {
        return [title, siege_rising_line(s)];
    }
    let marks: Vec<String> = s
        .banners
        .iter()
        .enumerate()
        .map(|(i, b)| {
            format!(
                "{} [{}]",
                SIEGE_BANNER_NAMES.get(i).copied().unwrap_or("").to_uppercase(),
                banner_mark(b, att, def)
            )
        })
        .collect();
    let mut throne = String::new();
    if battle.kind == "siege" {
        let (need, hold_s) = siege_throne(&battle.tier);
        let held = s.banners.iter().filter(|b| b.get(0).and_then(Value::as_f64) == Some(1.0)).count() as f64;
        let pct = 100f64.js_min(((100.0 * s.throne) / hold_s).floor());
        let barred = s.gate.as_ref().is_some_and(|g| g.first().is_some_and(|&h| h > 0.0));
        throne = format!(
            "THRONE {}{}% ({} of {}{})",
            if held >= need && !barred { "OPEN " } else { "" },
            num_str(pct),
            num_str(need),
            s.banners.len(),
            if s.gate.is_some() { " + the Gatehouse" } else { "" }
        );
    }
    let line = if throne.is_empty() { marks.join("    ") } else { format!("{}    {throne}", marks.join("    ")) };
    [title, line]
}
/// A revolt's line: the Rebel Captain's vitality (or his fall) and the rebels still standing.
pub fn siege_rising_line(s: &SiegeState) -> String {
    let cap = s.npcs.iter().find(|n| n.kind == "captain");
    let rebels: Vec<&SiegeNpc> = s.npcs.iter().filter(|n| n.kind == "rebel").collect();
    let cap_text = match cap {
        None => "THE CAPTAIN".to_string(),
        Some(c) if c.down => "THE CAPTAIN HAS FALLEN".to_string(),
        Some(c) => format!("THE CAPTAIN {} / {}", num_str(c.hp), num_str(c.max)),
    };
    let up = rebels.iter().filter(|n| !n.down).count();
    format!("{cap_text}    REBELS {up} of {} stand", rebels.len())
}
/// The Barracks' guards standing; empty where the battle has none.
pub fn siege_guards_text(s: &SiegeState) -> String {
    let guards: Vec<&SiegeNpc> = s.npcs.iter().filter(|n| n.kind == "guard").collect();
    if guards.is_empty() {
        return String::new();
    }
    format!("GUARDS {} of {} stand", guards.iter().filter(|n| !n.down).count(), guards.len())
}
/// The works' line: the Gatehouse, the Ram, the Walls and the guards; empty where the battle has none.
pub fn siege_works_line(s: &SiegeState) -> String {
    let mut out = Vec::new();
    let at = |v: &Vec<f64>, i: usize| v.get(i).copied().unwrap_or(f64::NAN);
    if let Some(g) = &s.gate {
        out.push(if at(g, 0) > 0.0 {
            format!("GATEHOUSE {} / {}", grouped(at(g, 0)), grouped(at(g, 1)))
        } else {
            "GATEHOUSE BREACHED".into()
        });
        if at(g, 0) > 0.0 {
            if let Some(r) = &s.ram {
                let (hp, max, charge, left) = (at(r, 0), at(r, 1), at(r, 2), at(r, 3));
                let behind = if left > 0.0 { format!(" - {} more in the camp", num_str(left)) } else { String::new() };
                out.push(if max > 0.0 {
                    format!("RAM {} / {}  {}/10 s{behind}", grouped(hp), grouped(max), num_str(charge))
                } else {
                    format!("RAM coming at the next wave{behind}")
                });
            }
        }
    }
    if s.walls > 0.0 {
        out.push(format!("WALLS {}", num_str(s.walls)));
    }
    let guards = siege_guards_text(s);
    if !guards.is_empty() {
        out.push(guards);
    }
    out.join("    ")
}
/// Each side's fighters up and down, off the roll call.
pub fn siege_sides_line(s: &SiegeState, battle: &SiegeBattle) -> String {
    let (mut att, mut def) = ([0, 0], [0, 0]);
    for f in s.roll.values() {
        let n = match f.side {
            Some("attack") => &mut att,
            Some("defend") => &mut def,
            _ => continue,
        };
        n[usize::from(f.down)] += 1;
    }
    let d = format!("{}  {} up / {} down", tag_of(battle.defender.as_ref()), def[0], def[1]);
    if is_revolt(s, battle) {
        return d;
    }
    format!("{d}      {}  {} up / {} down", tag_of(battle.attacker.as_ref()), att[0], att[1])
}
/// This fighter's own lines (its vitality and, fallen, its wave) or the spectator's.
pub fn siege_self_lines(s: &SiegeState, me: &str, now: f64, tier: &str, watching: bool) -> Vec<String> {
    if watching {
        let n = s.counts.get(2).copied().unwrap_or(0.0);
        return vec![format!("Spectating - {} of {}", num_str(n), num_str(SIEGE_SPECTATORS_MAX))];
    }
    let Some(f) = s.roll.get(me) else { return Vec::new() };
    let bars = if f.max > 0.0 { crate::js::round((10.0 * f.hp) / f.max) } else { 0.0 };
    // shortcut: bars held to 0..10; the JS throws on a vitality past its whole, which the referee never sends.
    let bars = bars.clamp(0.0, 10.0) as usize;
    let mut out = vec![format!(
        "vitality  {}{}  {} / {}",
        "|".repeat(bars),
        ".".repeat(10 - bars),
        num_str(f.hp),
        num_str(f.max)
    )];
    if f.down {
        let wave = siege_wave_ms(tier, s.walls, f.side.unwrap_or(""));
        let next = siege_next_wave(s.fell_at.get(me).copied().unwrap_or(now), wave);
        out.push(format!("next wave in {} s", num_str(0f64.js_max(((next - now) / 1000.0).ceil()))));
    }
    out
}
/// The result card's title, in capitals.
pub fn siege_result_title(r: &str, battle: &SiegeBattle) -> String {
    let seat = battle.seat.to_uppercase();
    let d = name_of(battle.defender.as_ref()).to_uppercase();
    let a = name_of(battle.attacker.as_ref()).to_uppercase();
    match (battle.kind.as_str(), r) {
        ("tourney", "attack") => format!("{a} WINS THE TOURNEY FOR {seat}"),
        ("tourney", "defend") => format!("{d} WINS THE TOURNEY FOR {seat}"),
        ("tourney", _) => format!("A DEAD HEAT AT {seat} - THE GREATER INFLUENCE TAKES IT"),
        ("revolt", "defend") => format!("{d} PUTS DOWN THE REVOLT AT {seat}"),
        ("revolt", _) => format!("THE REVOLT STANDS - {seat} IS LOST TO {d}"),
        (_, "attack") => format!("{a} TAKES THE THRONE OF {seat}"),
        (_, "forfeit") => format!("{a} NEVER CAME - {d} HOLDS {seat}"),
        (_, "absent") => format!("NEITHER SIDE CAME - {d} KEEPS {seat}"),
        _ => format!("{d} HOLDS THE THRONE OF {seat}"),
    }
}
/// The card's second line: how long it ran, and each banner's mark at the end.
pub fn siege_result_line(s: &SiegeState) -> String {
    let from = if s.heard_at == 0.0 || s.heard_at.is_nan() { s.start_ms } else { s.heard_at };
    let t = 0f64.js_max(crate::js::round((from - s.start_ms) / 1000.0));
    let marks: Vec<String> = s
        .banners
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let m = match b.get(0).and_then(Value::as_f64) {
                Some(1.0) => "^",
                Some(2.0) => "o",
                _ => "-",
            };
            format!("{} {m}", SIEGE_BANNER_NAMES.get(i).copied().unwrap_or(""))
        })
        .collect();
    format!("{} minutes {} seconds.  {}", num_str((t / 60.0).floor()), num_str(t % 60.0), marks.join("  "))
        .trim_end()
        .to_string()
}
/// The card's words for a claim refused for good.
pub fn siege_claim_refusal(answer: &Value) -> &'static str {
    match answer.get("error").and_then(Value::as_str) {
        Some("honours-twice") => "Your Honors from this battle are claimed already.",
        Some("battle-none") => "No Honors this battle: the battle was void.",
        _ => "No Honors this battle: your receipt from it could not be read.",
    }
}
/// src/net/marksLaw.js `marksText`: an amount of silver in its words.
pub fn marks_text(n: f64) -> String {
    format!("{} silver", grouped(n))
}
fn js_number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) if s.trim().is_empty() => 0.0,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(f64::NAN),
        Some(_) => f64::NAN,
    }
}
/// The card's Honours line, once the service answered the claim (None or null: none earned).
pub fn siege_honour_line(honours: Option<&Value>) -> String {
    if let Some(Value::String(s)) = honours {
        return s.clone();
    }
    if !truthy(honours) {
        return "No Honors this battle: they are earned by standing half the battle or felling a foe.".into();
    }
    let h = honours.unwrap_or(&Value::Null);
    if truthy(h.get("spent")) {
        return "Your Honor: these two guilds' Honors were earned already this Season.".into();
    }
    format!(
        "Your Honor: {}, {} Renown, one Spoils of War roll",
        marks_text(js_number(h.get("marks"))),
        grouped(js_number(h.get("xp")))
    )
}
/// The card's word on Honours after a revolt.
pub const SIEGE_REVOLT_HONOUR: &str = "A revolt earns no Honors. Putting it down is its own reward.";

/// The result card.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SiegeCard {
    pub title: String,
    pub line: String,
    pub honour: String,
    pub claim: bool,
}
/// What the HUD says (its heraldry the host's to add).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SiegeHud {
    pub bar: [String; 2],
    pub works: String,
    pub sides: String,
    #[serde(rename = "self")]
    pub own: Vec<String>,
    pub card: Option<SiegeCard>,
}
/// What the HUD says: `honours` the service's answer to the claim (None: not yet asked), `claimable` a receipt is
/// kept to claim.
pub fn siege_hud_model(
    s: &SiegeState,
    battle: &SiegeBattle,
    me: &str,
    now: f64,
    watching: bool,
    honours: Option<&Value>,
    claimable: bool,
) -> SiegeHud {
    let card = s.end.as_ref().map(|end| SiegeCard {
        title: siege_result_title(end.r.as_str().unwrap_or(""), battle),
        line: siege_result_line(s),
        honour: if watching {
            String::new()
        } else if battle.kind == "revolt" {
            SIEGE_REVOLT_HONOUR.into()
        } else if honours.is_none() {
            if claimable {
                "Your receipt is saved. Claim it for your Honors.".into()
            } else {
                String::new()
            }
        } else {
            siege_honour_line(honours)
        },
        claim: !watching && honours.is_none() && claimable,
    });
    SiegeHud {
        bar: siege_bar_lines(s, battle, now),
        works: siege_works_line(s),
        sides: siege_sides_line(s, battle),
        own: siege_self_lines(s, me, now, &battle.tier, watching),
        card,
    }
}
