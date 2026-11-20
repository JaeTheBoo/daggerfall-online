//! `src/systems/courtActs.js`: the court's two acts (`arrest`, `plea`) where the server holds the legal standing. The
//! home hands each its word: the seat the court sits at (`at`), the crime it kept (`c`, `cs`), the trial it opened
//! (`t`), a seed (`r`) and `lh` to say it holds the standing. The judge runs the court on the save the home holds.
//!
//! The client's own run sets no place reader (actPlace.js), so every path of both rules ends refused: a court with no
//! readable seat has no region. What the client keeps is the act it asks (`PLEAS`) and the court's answer it shows
//! (`CourtTold`). The court itself (court.js startCourt, pleas, guildRescue; standing.js) is the server's and is not
//! ported here.

use serde_json::Value;

use super::card::card_pack_acts::ActAnswer;

/// `COURT_RELEASE_MINUTES`: four hours on every release (ReleaseFromPrison's RaiseTime).
pub const COURT_RELEASE_MINUTES: f64 = 240.0;
/// `PLEAS`: guilty, Not Guilty by debate (Etiquette), Not Guilty by a lie (Streetwise).
pub const PLEAS: [(&str, f64); 3] = [("guilty", 0.0), ("debate", 1.0), ("lie", 2.0)];

const REFUSED: &str = "The realm refused this change. Try again later.";

/// `courtArrest(entity, a)` as the client runs it: refused. Without the home's word (`lawHomeSaid`) the act is
/// refused at once; with it, no reader places the seat, so the region is none and the act is refused.
pub fn court_arrest(_a: &Value) -> ActAnswer {
    ActAnswer { ok: false, text: REFUSED.into() }
}

/// `courtPlea(entity, a)` as the client runs it: refused, for the same reason as `court_arrest`.
pub fn court_plea(a: &Value) -> ActAnswer {
    court_arrest(a)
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
