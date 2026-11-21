//! Project Legacy's host in the world (src/scenes/legacyHost.js `createLegacyHost`, the Succession's window as
//! src/scenes/world.js `openLegacySuccession` stands it). The rules are dfo_tail::legacy::host's (the merge, the
//! fall's Succession, the estate, the remains, the words); this is the wiring: the line adopted from the store and the
//! save (`adopt` / `mergeFamily`), the slow tick's estate and remains (`tick`), the waiting fall's window, and its
//! presses sent as intents. The line's record, the death and the birth are the realm's: the client asks, it never
//! writes the record (CLIENT-DECIDES only where marked).

use dfo_tail::legacy::family::{current_of, full_name_of, is_alive};
use dfo_tail::legacy::host::{estate_due, fall_outcome, mark_estate_paid, merge_family, remains_to_stand, text};
use dfo_tail::legacy::jsv::{self, g};
use dfo_tail::legacy::leaf::house_word;
use dfo_ui_systems::legacy::{Heir, Succession};
use serde_json::Value;

use super::feed::{LegacyLine, WindowRows};
use super::{ask, WinOut};
use crate::panels::PanelId;

/// The screen the line's own asks go out on.
pub const SCREEN: &str = "legacy";
/// The Succession window's screen (panels::systems `Succession`'s presses).
pub const SUCCESSION: &str = "succession";

pub const UNPORTED: &[(&str, &str)] = &[
    ("legacy", "src/scenes/legacyHost.js:onDeath"),
    ("legacy", "src/scenes/legacyHost.js:decideDeath"),
    ("legacy", "src/scenes/legacyHost.js:raise"),
    ("legacy", "src/scenes/legacyHost.js:entomb"),
    ("legacy", "src/scenes/legacyHost.js:takeDeeds"),
    ("legacy", "src/scenes/legacyHost.js:remainsStep"),
    ("legacy", "src/scenes/legacyHost.js:layToRest"),
    ("legacy", "src/scenes/legacyHost.js:weddingStep"),
    ("legacy", "src/scenes/legacyHost.js:childrenStep"),
    ("legacy", "src/scenes/legacyHost.js:passMantle"),
    ("legacy", "src/scenes/legacyHost.js:onBorn"),
    ("legacy", "src/scenes/legacyHost.js:topicRows"),
    ("legacy", "src/scenes/legacyHost.js:newsFor"),
    ("legacy", "src/scenes/legacyHost.js:found"),
];

#[derive(Default)]
pub struct LegacyHost {
    /// The line played on (`family`), as merged at the load.
    pub family: Option<Value>,
    /// The character this page plays (`cid`), whose grants the save holds.
    pub cid: Option<String>,
    /// The waiting fall's window, for the panels' feed (`feed.succession`).
    pub succession: Option<Succession>,
    /// The remains the world stands this tick: (row id, feet) (src/scenes/legacyRemainsStand.js `frame`).
    pub stand: Vec<(Value, [f64; 3])>,
}

impl LegacyHost {
    /// `adopt(rec)` at a load: the store's copy and the save's as one (`mergeFamily(stored, saved, cid)`).
    pub fn adopt(&mut self, l: &LegacyLine) {
        let f = merge_family(l.stored.as_ref(), l.saved.as_ref(), l.cid.as_deref());
        self.family = (!f.is_null()).then_some(f);
        self.cid = l.cid.clone();
        self.succession = None;
        self.stand.clear();
    }

    /// `tick()`'s wiring: the line heard from the load, then the waiting fall's window, or the one played's estate and
    /// the remains to stand.
    pub fn frame(&mut self, rows: &dyn WindowRows) -> WinOut {
        if let Some(l) = rows.legacy_line() {
            self.adopt(&l);
        }
        let mut out = WinOut::default();
        if !rows.legacy_on() {
            return out;
        }
        let Some(family) = self.family.as_mut() else { return out };
        // `if (family.pending) return { fall: fallOutcome() }`: the Succession stands until it is answered
        if jsv::truthy(g(Some(family), "pending")) {
            if self.succession.is_none() {
                let fall = fall_outcome(family, rows.legacy_settings().as_ref());
                if !fall.is_null() {
                    self.succession = Some(succession_of(family, &fall));
                    out.opens.push(PanelId::Succession);
                }
            }
            return out;
        }
        self.succession = None;
        let Some(p) = current_of(family) else { return out };
        // `playedHere(p)`: the member is the character this page plays
        let played = self.cid.is_some() && jsv::str_of(g(Some(p), "characterId")) == self.cid.as_deref();
        if !is_alive(Some(p)) || !played {
            return out;
        }
        // `payEstateOf(p)`
        let (due, pieces) = estate_due(p);
        if due > 0.0 || !pieces.is_empty() {
            let ix = jsv::person_ix(family, g(Some(family), "currentId")).expect("current");
            mark_estate_paid(jsv::person_mut(family, ix));
            dfo_tail::legacy::family::touch(family);
            if due > 0.0 {
                out.says.push(text::estate(due));
                // CLIENT-DECIDES: the due is read from the line the page holds; the realm pays it out of its own copy.
                out.intents.push(ask(SCREEN, "payEstate", &[&due.to_string()]));
            }
            if !pieces.is_empty() {
                for it in &pieces {
                    let name = jsv::str_of(g(g(Some(it), "heirloom"), "base"))
                        .or(jsv::str_of(g(Some(it), "name")))
                        .unwrap_or("an heirloom");
                    out.says.push(text::bequest(name));
                }
                out.intents.push(ask(SCREEN, "giveItems", &[&Value::Array(pieces).to_string()]));
            }
        }
        // src/scenes/legacyRemainsStand.js `frame`: the rows lying where the world can stand them
        let rem = jsv::list(Some(family), "remains").to_vec();
        self.stand = remains_to_stand(&rem, &|place| place.and_then(|pl| rows.legacy_feet(pl)).map(|f| f.to_vec()));
        out
    }

    /// The Succession window's press: src/scenes/world.js `openLegacySuccession`'s `choose(key)` -> `succeed(choice)`,
    /// and its end -> `endLine()`. Asked of the realm; the window shuts on the next frame's line.
    pub fn press(&mut self, verb: &str, key: &str) -> WinOut {
        if self.family.is_none() {
            return WinOut::default();
        }
        let valid = |k: &str| self.succession.as_ref().is_some_and(|s| s.choices.iter().any(|c| c.key == k));
        match verb {
            "Choose" if valid(key) => WinOut { intents: vec![ask(SCREEN, "succeed", &[key])], ..Default::default() },
            "Choose" => WinOut { says: vec!["That one cannot take up the name now.".into()], ..Default::default() },
            "End" => WinOut { intents: vec![ask(SCREEN, "endLine", &[])], ..Default::default() },
            _ => WinOut::default(),
        }
    }
}

/// `legacyFullName(p)` (src/scenes/world.js).
fn full_name(p: &Value) -> String {
    full_name_of(&jsv::s_raw(g(Some(p), "given")), jsv::str_of(g(Some(p), "surname")).unwrap_or(""))
}

/// `legacyHouse(fam, the)` (src/scenes/world.js).
fn house(fam: &Value, the: &str) -> String {
    let w = house_word(g(Some(fam), "surname"));
    if w.is_empty() {
        format!("{the} house")
    } else {
        format!("{the} house of {w}")
    }
}

/// src/scenes/world.js `openLegacySuccession(out)`'s window, of the waiting fall `fall` (`fallOutcome()`).
// shortcut: each heir's sub line names no identity (world.js `legacyIdentity`, the Family tab's identityLine), and no
// past save's line is said; upgrade when the Family tab's identity line is ported.
pub fn succession_of(fam: &Value, fall: &Value) -> Succession {
    let fallen = g(Some(fall), "fallen").cloned().unwrap_or_default();
    let given = jsv::s_raw(g(Some(&fallen), "given"));
    let mut choices: Vec<Heir> = jsv::list(Some(fall), "choices")
        .iter()
        .map(|p| Heir {
            key: format!("p{}", jsv::s_raw(g(Some(p), "id"))),
            name: full_name(p),
            sub: if jsv::truthy(g(Some(p), "characterId")) {
                "They pick up where they left off".into()
            } else {
                "Sets out from the family seat".into()
            },
            act: format!("Carry on as {}", jsv::s_raw(g(Some(p), "given"))),
            why: None,
            confirm: None,
        })
        .collect();
    let newborn = jsv::truthy(g(Some(fall), "newborn"));
    if newborn {
        choices.push(Heir {
            key: "newborn".into(),
            name: format!("A child of {given}"),
            sub: format!("Born of the blood and raised in {}, a new heir comes of age", house(fam, "the")),
            act: "Raise an heir".into(),
            why: None,
            confirm: None,
        });
    }
    let died = g(Some(&fallen), "died").filter(|d| jsv::truthy(Some(d)));
    let title = match died {
        None => format!("{} retires to keep the house", full_name(&fallen)),
        Some(d) if jsv::str_of(g(Some(d), "cause")) == Some("years") => {
            format!("{} has died of their years", full_name(&fallen))
        }
        Some(_) => format!("{} has fallen", full_name(&fallen)),
    };
    let mut lines = vec![
        if died.is_none() {
            format!("{given} has carried the house long enough. The mantle passes on.")
        } else if newborn {
            "You died. Your descendant will take your place.".into()
        } else if !choices.is_empty() {
            "You died. One of your house will take your place.".into()
        } else {
            "You died without a descendant.".into()
        },
        if choices.is_empty() {
            format!(
                "There is no one left of {}. The line ends here, and its tree is kept in the Hall of Ancestors.",
                house(fam, "the")
            )
        } else {
            format!("{} goes on. Who carries the line now?", house(fam, "The"))
        },
    ];
    let estate = jsv::n(g(Some(fall), "estate"));
    if estate > 0.0 && !choices.is_empty() {
        lines.push(format!("The estate of {estate} gold passes to whoever takes up the name."));
    }
    let end_label = if choices.is_empty() { "The line ends" } else { "Let the line end" };
    Succession {
        title,
        lines,
        choices,
        end: Some((end_label.into(), "Yes, let the line end".into())),
        acts: Vec::new(),
        kin: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::RefCell;

    struct Rows {
        line: RefCell<Option<LegacyLine>>,
    }
    impl WindowRows for Rows {
        fn legacy_on(&self) -> bool {
            true
        }
        fn legacy_line(&self) -> Option<LegacyLine> {
            self.line.borrow_mut().take()
        }
        fn legacy_feet(&self, place: &Value) -> Option<[f64; 3]> {
            Some([jsv::n(g(Some(place), "x")), 0.0, 1.0])
        }
    }

    fn line(f: Value) -> Rows {
        Rows { line: RefCell::new(Some(LegacyLine { stored: Some(f), saved: None, cid: Some("c1".into()) })) }
    }

    fn person(id: i64, given: &str, cid: Option<&str>) -> Value {
        json!({ "id": id, "kind": "member", "given": given, "surname": "Sentinel", "characterId": cid })
    }

    #[test]
    fn the_estate_and_the_bequest_are_paid_once_as_legacy_host_says() {
        let mut a = person(1, "Ada", Some("c1"));
        a["estate"] = json!(120);
        a["bequest"] = json!([{ "name": "Ring", "heirloom": { "base": "Silver Ring" } }]);
        let f = json!({ "id": "L1", "rev": 3, "model": "bloodline", "surname": "Sentinel", "currentId": 1,
            "people": [a], "remains": [{ "id": "r9", "state": "lying", "items": [{}], "place": { "x": 4 } }] });
        let mut h = LegacyHost::default();
        let rows = line(f);
        let out = h.frame(&rows);
        assert_eq!(
            out.says,
            vec![
                "The estate left you a letter of credit for 120 gold.".to_string(),
                "Your elder's bequest is yours: Silver Ring.".to_string(),
            ]
        );
        assert_eq!(out.intents[0], ask(SCREEN, "payEstate", &["120"]));
        assert_eq!(h.stand, vec![(json!("r9"), [4.0, 0.0, 1.0])]);
        assert!(h.frame(&rows).says.is_empty(), "paid once");
    }

    #[test]
    fn a_waiting_fall_stands_the_succession_and_its_choice_is_asked() {
        let mut fallen = person(1, "Ada", Some("c1"));
        fallen["died"] = json!({ "at": 5, "cause": "fell" });
        let f = json!({ "id": "L1", "rev": 1, "model": "bloodline", "surname": "Sentinel", "currentId": 1,
            "pending": { "fallenId": 1, "estate": 40 }, "people": [fallen, person(2, "Bren", None)] });
        let mut h = LegacyHost::default();
        let out = h.frame(&line(f));
        assert_eq!(out.opens, vec![PanelId::Succession]);
        let s = h.succession.clone().expect("window");
        assert_eq!(s.title, "Ada Sentinel has fallen");
        assert_eq!(s.choices[0].key, "p2");
        assert_eq!(s.choices[0].act, "Carry on as Bren");
        assert!(s.lines.contains(&"The estate of 40 gold passes to whoever takes up the name.".to_string()));
        assert_eq!(h.press("Choose", "p2").intents, vec![ask(SCREEN, "succeed", &["p2"])]);
        assert!(h.press("Choose", "p7").intents.is_empty());
        assert_eq!(h.press("End", "").intents, vec![ask(SCREEN, "endLine", &[])]);
    }
}
