//! src/ui/revenant/revenantPage.js `drawRevenantsPage`'s card, read off one revenant record: what the page's words
//! (dfo-ui-systems `revenant`) need beyond the name and counts - out or not, its lair, its trail, its scars, what it
//! learned and took, its wrath, its weakness, the rule lines in the page's order, its last deeds and a sworn one's
//! loyalty.

use dfo_tail::revenant::{arts, feud, kinds, record, unquiet};
use dfo_ui_systems::revenant::Revenant;
use serde_json::Value;

/// `tacticsSwitchOn()` (src/ai/tactics.js:tacticsSwitchOn): the settings' Enhanced AI row, `pref:enhancedAI`.
pub fn tactics_on() -> bool {
    let row = crate::store::law("feat:enhanced-ai");
    let store = crate::store::Store::open(crate::store::config_dir().as_deref());
    row.is_some_and(|l| store.raw(l).eq_ignore_ascii_case("true"))
}

fn n(r: &Value, k: &str) -> f64 {
    r.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn on(r: &Value, k: &str) -> bool {
    r.get(k) == Some(&Value::Bool(true))
}

/// The card's fields from record `r` at minute `now`; `held` is `revenantHeld()` (Renown under the gate).
pub fn card_of(r: &Value, now: f64, held: bool, tactics: bool) -> Revenant {
    let s = |k: &str| r.get(k).and_then(Value::as_str).map(str::to_string);
    let kind = r.get("mobileType").and_then(Value::as_i64).unwrap_or(-1);
    let mood = s("personality")
        .and_then(|p| dfo_tail::revenant::personality::personality(&p))
        .map(|p| (p.label.to_string(), p.blurb.to_string()));
    let sworn = on(r, "sworn").then(|| ("with".to_string(), loyalty(r)));
    let weak = s("weak").unwrap_or_default();
    let weak_known = n(r, "weakKnown") as i32;
    let rr = Some(r);
    Revenant {
        id: s("id").unwrap_or_default(),
        name: s("name").unwrap_or_default(),
        rank: n(r, "rank") as i32,
        kind: kinds::enemy_display_name(kind).unwrap_or("Foe").into(),
        trait_word: s("trait"),
        elite: on(r, "elite"),
        mood,
        defeated: on(r, "defeated"),
        fate: s("fate"),
        defeated_at: r.get("defeatedAt").and_then(Value::as_f64),
        sworn,
        kills: n(r, "kills") as u32,
        escapes: n(r, "escapes") as u32,
        returns: n(r, "returns") as u32,
        out: on(r, "out"),
        dread: on(r, "dread"),
        due_at: n(r, "dueAt"),
        lair: r.get("lair").and_then(|l| l.get("name")).and_then(Value::as_str).map(str::to_string),
        lair_known: on(r, "lairKnown"),
        trail_hours: unquiet::trail_warm(rr, now).then(|| unquiet::trail_hours(rr, now).max(0.0) as u32),
        scars: list(r, "scars").filter_map(|x| x.get("k").and_then(Value::as_str).map(str::to_string)).collect(),
        learned: list(r, "learned").filter_map(|x| x.as_str().map(str::to_string)).collect(),
        took: list(r, "took").map(taken_name).filter(|x| !x.is_empty()).collect(),
        wrath: n(r, "wrath") as i32,
        weak_known,
        weak_name: feud::weak_name(&weak).map(str::to_string),
        weak_hint: feud::weakness_kind(&weak).and_then(feud::weak_hint).map(str::to_string),
        rule_lines: rule_lines(r, now, held, tactics),
        history: list(r, "history")
            .map(|d| {
                let ally = d.get("ally").and_then(Value::as_str).filter(|a| !a.is_empty()).map(str::to_string);
                (d.get("deed").and_then(Value::as_str).unwrap_or("").to_string(), ally, on(d, "unbroken"), n(d, "at"))
            })
            .collect(),
    }
}

fn list<'a>(r: &'a Value, k: &str) -> impl Iterator<Item = &'a Value> {
    r.get(k).and_then(Value::as_array).into_iter().flatten()
}

/// `swornLoyaltyWords`' parts: the number and its word.
fn loyalty(r: &Value) -> Option<(i32, String)> {
    let v = r.get("companion").and_then(|c| c.get("loyalty")).filter(|v| v.as_f64().is_some_and(f64::is_finite))?;
    Some((v.as_f64().unwrap_or(0.0) as i32, feud::loyalty_label(Some(v)).to_string()))
}

/// revenant.js `takenName`: the piece by the name the pack shows, its article gone.
fn taken_name(it: &Value) -> String {
    let Some(item) = dfo_items::Item::from_value(it) else { return String::new() };
    let name = crate::itemart::rules().item_long_name(&item, Default::default());
    let low = name.to_ascii_lowercase();
    if low.starts_with("the ") {
        name[4..].trim_start().to_string()
    } else {
        name
    }
}

/// The page's rule lines in its order (drawRevenantsPage): its will, its last stand (the Dread's two), its flight, its
/// wounds, its ambition, its blood and its tears, its signature, its art and its band.
fn rule_lines(r: &Value, now: f64, held: bool, tactics: bool) -> Vec<String> {
    let rr = Some(r);
    let rank = n(r, "rank") as i32;
    let dread = on(r, "dread");
    let mut out = Vec::new();
    // willWords
    if !dread && feud::will_matters(rank) {
        out.push(
            "Its will must be broken. Strike its weakness, stagger it, or evade its blow at the last moment.".into(),
        );
    }
    // dreadStandLine / lastStandWords
    if dread {
        out.push(format!(
            "Last stands: twice in a fight it rises again, at {}% and at {}% of its health.",
            (feud::last_stand_health(rank) * 100.0).round(),
            (unquiet::DREAD_SECOND_STAND * 100.0).round()
        ));
    } else if rank >= feud::LAST_STAND_RANK {
        out.push(format!(
            "Last stand: once a fight it rises again, at {}% of its health.",
            (feud::last_stand_health(rank) * 100.0).round()
        ));
    }
    // craftLine
    if dread {
        out.push("At home it has nowhere to run: it never flees, and kneels at the end.".into());
    } else {
        match unquiet::revenant_craft(r.get("mobileType").and_then(Value::as_i64), rank).and_then(unquiet::craft_words)
        {
            Some(c) => out.push(format!("Its flight: {} - {}.", c.name, c.effect)),
            None => out.push(format!(
                "Its flight: it runs. From rank {} it will break away in its own way.",
                record::rank_numeral(unquiet::CRAFT_RANK)
            )),
        }
    }
    // woundLine
    let ws: Vec<_> =
        unquiet::sanitize_wounds(r.get("wounds")).iter().filter_map(|w| unquiet::wound_words(Some(w))).collect();
    if !ws.is_empty() {
        let line = format!(
            "Wounds you left: {}.",
            ws.iter().map(|w| format!("{} ({})", w.name, w.effect)).collect::<Vec<_>>().join(", ")
        );
        let heals = now.is_finite() && !dread && !on(r, "out") && !held;
        let days =
            if heals { unquiet::days_to_heal(r.get("woundDay"), (now / 1440.0).floor(), r.get("wounds")) } else { 0.0 };
        out.push(if days > 0.0 { format!("{line} {}", unquiet::heal_words(days)) } else { line });
    }
    // ambitionLine
    if !dread {
        let p = r.get("personality").and_then(Value::as_str);
        if let Some(a) = unquiet::ambition_words(unquiet::ambition_of(p)) {
            out.push(format!("Its ambition: {} - {}.", a.name, a.effect));
        }
    }
    // bloodLine, tearLine
    let below = rank < record::REVENANT_MAX_RANK;
    if n(r, "blood") as i32 >= 1 && below {
        out.push("If it kills you once more, or fells one more companion, it grows bolder.".into());
    }
    if n(r, "tears") as i32 >= 1 && below {
        out.push("If its will holds at your killing blow once more, it grows bolder.".into());
    }
    // signatureWords
    if let Some(line) = feud::signature_stamp(rr).as_ref().and_then(|s| signature_words(s, tactics)) {
        out.push(line);
    }
    // artWords
    if let Some(a) = arts::art_words(rr, None, tactics).filter(|a| !a.is_empty()) {
        out.push(a);
    }
    // bandWords
    if let Some(b) = band_words(r) {
        out.push(b);
    }
    out
}

const SIG_SHAPES: [(&str, &str); 6] = [
    ("slam", "an overhead slam"),
    ("sweep", "a sweeping arc"),
    ("lunge", "a lunge"),
    ("charge", "a charge"),
    ("leap", "a leap"),
    ("ring", "a ring about it"),
];
const PYRE_WORDS: [&str; 5] = ["fire", "frost", "poison", "shock", "magic"];

/// `signatureWords(sig)`.
fn signature_words(sig: &Value, tactics: bool) -> Option<String> {
    let name = sig.get("name").and_then(Value::as_str).filter(|x| !x.is_empty())?;
    let kind = sig.get("kind").and_then(Value::as_str).unwrap_or("");
    let what = if kind == "pyre" {
        let e = sig.get("element").and_then(Value::as_f64).map(|e| e as usize);
        Some(format!("a blast of {} at your feet", e.and_then(|e| PYRE_WORDS.get(e)).unwrap_or(&"magic")))
    } else {
        SIG_SHAPES.iter().find(|(k, _)| *k == kind).map(|(_, w)| w.to_string())
    };
    let iron = if on(sig, "iron") { ", unstoppable" } else { "" };
    let enhanced = if tactics { "" } else { " (with Enhanced AI)" };
    Some(format!("Signature: {name}{}{iron}{enhanced}.", what.map(|w| format!(" - {w}")).unwrap_or_default()))
}

/// `pluralKind(name, n)`.
fn plural_kind(name: &str, n: usize) -> String {
    if n == 1 {
        let an = name.chars().next().is_some_and(|c| "AEIOUaeiou".contains(c));
        return format!("{} {name}", if an { "an" } else { "a" });
    }
    let low = name.to_ascii_lowercase();
    let many = if low.ends_with("fish") {
        name.to_string()
    } else if low.ends_with('f') {
        format!("{}ves", &name[..name.len() - 1])
    } else if low.ends_with('y') && !low[..low.len() - 1].ends_with(['a', 'e', 'i', 'o', 'u']) {
        format!("{}ies", &name[..name.len() - 1])
    } else if ["s", "sh", "ch", "x"].iter().any(|e| low.ends_with(e)) {
        format!("{name}es")
    } else {
        format!("{name}s")
    };
    let count = ["", "a", "two", "three"].get(n).map_or(n.to_string(), |c| c.to_string());
    format!("{count} {many}")
}

/// `bandWords(r, kindName)`.
fn band_words(r: &Value) -> Option<String> {
    let name = feud::band_name(Some(r))?;
    let members = feud::band_members(Some(r), 1, None);
    let mut counts: Vec<(i64, usize)> = Vec::new();
    for m in members.as_array().into_iter().flatten() {
        let t = m.get("mobileType").and_then(Value::as_i64).unwrap_or(-1);
        match counts.iter_mut().find(|c| c.0 == t) {
            Some(c) => c.1 += 1,
            None => counts.push((t, 1)),
        }
    }
    if counts.is_empty() {
        return None;
    }
    let parts: Vec<String> = counts
        .iter()
        .map(|(t, n)| plural_kind(kinds::enemy_display_name(*t).map_or(t.to_string(), str::to_string).as_str(), *n))
        .collect();
    let list = match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => parts[0].clone(),
    };
    Some(format!("Band: rides with {list} - {name}."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_record_fills_the_cards_words() {
        let r = json!({ "id": "r1", "name": "Grushnak", "rank": 3, "mobileType": 7, "out": true,
            "lair": { "name": "Old Keep" }, "lairKnown": true, "scars": [{ "k": "fire" }], "learned": ["fireproof"],
            "wrath": 2, "weak": "silver", "weakKnown": 2, "history": [{ "deed": "fled", "unbroken": true, "at": 5 }],
            "sworn": true, "companion": { "loyalty": 80 } });
        let c = card_of(&r, 1440.0, false, true);
        assert!(c.out);
        assert_eq!(c.lair.as_deref(), Some("Old Keep"));
        assert_eq!(c.scars, ["fire"]);
        assert_eq!(c.learned, ["fireproof"]);
        assert_eq!(c.weak_name.as_deref(), Some("Silver"));
        assert_eq!(c.history, [("fled".to_string(), None, true, 5.0)]);
        assert_eq!(c.sworn.as_ref().and_then(|s| s.1.as_ref()).map(|l| l.0), Some(80));
        assert!(c.rule_lines.iter().any(|l| l.starts_with("Last stand: once a fight")));
        assert!(c.rule_lines.iter().any(|l| l.starts_with("Its flight:")));
    }

    #[test]
    fn kinds_are_counted_in_words() {
        assert_eq!(plural_kind("Orc", 1), "an Orc");
        assert_eq!(plural_kind("Thief", 2), "two Thieves");
        assert_eq!(plural_kind("Harpy", 3), "three Harpies");
    }
}
