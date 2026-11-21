//! `src/systems/courtActs.js`: the court's two acts (`arrest`, `plea`) where the server holds the legal standing. The
//! home hands each its word: the seat the court sits at (`at`), the crime it kept (`c`, `cs`), the trial it opened
//! (`t`), a seed (`r`) and `lh` to say it holds the standing. The judge runs the court on the save the home holds.
//!
//! The client's own run sets no place reader (src/systems/actPlace.js), so every path of both rules ends refused: a court with no
//! readable seat has no region. The home's book is laid on the sheet first (src/systems/lawActs.js bookOnSheet). What the client keeps is the act it asks (`PLEAS`) and the court's answer it shows
//! (`CourtTold`). The court itself (src/systems/court.js startCourt, pleas, guildRescue; src/systems/standing.js) is the server's and is not
//! ported here.

use dfo_rulesc::net::realm::law_book::{law_map_of, law_trial_of};
use dfo_sysa::law_acts::law_home_said;
use dfo_sysb::sw::standing::SEVERE_PUNISHMENT_BANISHED;
use serde_json::{json, Value};

use super::act_place::js_num;
use super::card::card_pack_acts::ActAnswer;
use crate::js;

/// `COURT_RELEASE_MINUTES`: four hours on every release (ReleaseFromPrison's RaiseTime).
pub const COURT_RELEASE_MINUTES: f64 = 240.0;
/// `PLEAS`: guilty, Not Guilty by debate (Etiquette), Not Guilty by a lie (Streetwise).
pub const PLEAS: [(&str, f64); 3] = [("guilty", 0.0), ("debate", 1.0), ("lie", 2.0)];

const REFUSED: &str = "The realm refused this change. Try again later.";

/// `courtArrest(entity, a)` as the client runs it: refused. Without the home's word (`lawHomeSaid`) the act is
/// refused at once; with it, the home's book is laid on the sheet ([`book_on_sheet`]), then no reader places the seat,
/// so the region is none and the act is refused.
pub fn court_arrest(entity: &mut Value, a: &Value) -> ActAnswer {
    if law_home_said(a) {
        book_on_sheet(entity, a);
    }
    ActAnswer { ok: false, text: REFUSED.into() }
}

/// `courtPlea(entity, a)` as the client runs it: refused. A lawful trial (`t`), the home's word and a plea `p` it
/// knows lay the home's book on the sheet first, as `court_arrest` does.
pub fn court_plea(entity: &mut Value, a: &Value) -> ActAnswer {
    let plea = a.get("p").and_then(Value::as_f64);
    if law_home_said(a) && law_trial_of(a.get("t")).is_some() && PLEAS.iter().any(|(_, p)| Some(*p) == plea) {
        book_on_sheet(entity, a);
    }
    ActAnswer { ok: false, text: REFUSED.into() }
}

/// src/systems/lawActs.js `bookOnSheet(entity, a)`: the home's book laid on `entity`. Its pardons, penances and warnings (`pd`,
/// `pn`, `wr`) replace the sheet's, and each banishment it keeps (`bn`) that ends past the world's minute `wn` bans
/// the region the sheet holds (src/systems/standing.js banish) until that end.
pub fn book_on_sheet(entity: &mut Value, a: &Value) {
    let Some(e) = entity.as_object_mut() else { return };
    // src/systems/standing.js standingOf: the five maps made objects
    if !e.get("standing").is_some_and(|s| s.is_object() || s.is_array()) {
        e.insert("standing".into(), json!({}));
    }
    if let Some(s) = e.get_mut("standing").and_then(Value::as_object_mut) {
        for k in ["challengeAt", "graceUntil", "penance", "pardons", "warned"] {
            if !s.get(k).is_some_and(|v| v.is_object() || v.is_array()) {
                s.insert(k.into(), json!({}));
            }
        }
        for (k, from) in [("pardons", "pd"), ("penance", "pn"), ("warned", "wr")] {
            s.insert(k.into(), law_map_of(a.get(from)).unwrap_or_else(|| json!({})));
        }
    }
    let wn = js::to_number(a.get("wn"));
    let Some(Value::Object(bn)) = law_map_of(a.get("bn")) else { return };
    for (r, end) in bn {
        let end = js::to_number(Some(&end));
        if !(end > wn) {
            continue;
        }
        let rc = match e.get_mut("regionConditions") {
            Some(Value::Array(l)) => r.parse::<usize>().ok().filter(|i| i.to_string() == r).and_then(|i| l.get_mut(i)),
            Some(Value::Object(m)) => m.get_mut(&r),
            _ => None,
        };
        let Some(rc) = rc.filter(|v| js::truthy(Some(v))) else { continue };
        let Some(o) = rc.as_object_mut() else { continue };
        let flags = dfo_js::to_int32(js::to_number(o.get("severePunishmentFlags")));
        o.insert("severePunishmentFlags".into(), json!(flags | SEVERE_PUNISHMENT_BANISHED));
        o.insert("banishedUntil".into(), js_num(end));
    }
}

/// The court's answer (`court` on the act's answer) as the page shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CourtTold {
    /// The outcome: `rescued`, `warned`, `free`, `prison`, `released`, `banished`, `executed`; empty for a trial opened.
    pub o: String,
    /// The crime charged, the punishment's type, the fine, the days, the standing before.
    pub c: Option<f64>,
    pub y: Option<f64>,
    pub f: Option<f64>,
    pub d: Option<f64>,
    pub fr: Option<f64>,
    /// A guild rescue's text id.
    pub x: Option<f64>,
    /// The minutes the court spends (a sentence's days and the release's hours).
    pub m: Option<f64>,
    /// The court's region.
    pub rg: Option<f64>,
    /// A banishment's end on the world's calendar.
    pub bu: Option<f64>,
}

/// The `court` record of an answer, or None when the answer carries none.
pub fn court_told(answer: &Value) -> Option<CourtTold> {
    let c = answer.get("court").filter(|c| c.is_object())?;
    let n = |k: &str| c.get(k).and_then(Value::as_f64);
    Some(CourtTold {
        o: c.get("o").and_then(Value::as_str).unwrap_or_default().into(),
        c: n("c"),
        y: n("y"),
        f: n("f"),
        d: n("d"),
        fr: n("fr"),
        x: n("x"),
        m: n("m"),
        rg: n("rg"),
        bu: n("bu"),
    })
}
