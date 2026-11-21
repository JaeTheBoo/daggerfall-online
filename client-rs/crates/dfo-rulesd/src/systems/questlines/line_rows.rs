//! The questlines window's words and rows: `opensWords` (`src/systems/questlines/qlLines.js`) and the runner's `rows` and
//! `waitingWords` (`src/systems/questlines/qlLineRunner.js`).
//!
//! dfo-quest's layer keeps the lines' records and claims; this reads them as the window does. A line's title, lead,
//! giver and step titles are English here, as dfo-quest keeps them (the host translates them by key). The quests a
//! step stands on and the gate's answers come from the host: `step_quest(name)` (the step's quest running or
//! scheduled, and whether it is set aside) and a `LineProbe`.

use std::collections::BTreeMap;

use dfo_quest::questlines::layer::{Claim, LineRecord};
use dfo_quest::questlines::lines::{
    event_holds, line_by_id, line_opens, line_service_of, unmet_needs, witness_of, Line, LineProbe, Need, QL_LINES,
};
use serde::Serialize;
use serde_json::Value;

/// `REVENANT_MIN_RENOWN` (src/systems/revenant/revenant.js): the Renown a revenant comes at.
pub const REVENANT_MIN_RENOWN: i64 = 10;

/// A step's need, in words (`NEED_WORDS`).
pub fn need_words(n: Need) -> String {
    match n {
        Need::LootRarity => "with Loot rarity on".into(),
        Need::KingsGambit => "with The King\u{2019}s Gambit on".into(),
        Need::Naval => "with Naval Combat on".into(),
        Need::Renown => format!("at Renown {REVENANT_MIN_RENOWN}"),
        Need::Starfall => "during the Witches\u{2019} Festival".into(),
    }
}

/// `opensWords`: what a line still waits on, in words ("Opens ..."), or `None` when nothing stands in its way.
/// `step`: the step a begun line stands at, else its first. `gate` false reads the line with no gate of its own (the
/// runner's waiting line asks only the step's needs).
fn words(l: &Line, p: &dyn LineProbe, step: usize, gate: bool) -> Option<String> {
    let o = &l.opens;
    let mut parts: Vec<String> = Vec::new();
    if gate {
        if let Some(level) = o.level.filter(|lv| p.level() < *lv) {
            parts.push(format!("at level {level}"));
        }
        if let Some(after) = o.after.filter(|a| !p.line_done(a)) {
            parts.push(format!("after {}", line_by_id(after).map_or(after, |a| a.title)));
        }
        if o.online && !p.online() {
            parts.push("online".into());
        } else if o.account && !p.registered() {
            parts.push("with a registered account".into());
        }
    }
    let mut needs: Vec<Need> = Vec::new();
    if gate && !event_holds(l, p) {
        needs.extend(o.event);
    }
    for n in unmet_needs(l, step, p) {
        if !needs.contains(&n) {
            needs.push(n);
        }
    }
    parts.extend(needs.into_iter().map(need_words));
    (!parts.is_empty()).then(|| format!("Opens {}.", parts.join(", ")))
}

/// `opensWords`.
pub fn opens_words(l: &Line, p: &dyn LineProbe, step: usize) -> Option<String> {
    words(l, p, step, true)
}

/// `waitingWords`: what a begun line waits on (the window's "Continues ..." or "Opens ..." line), or `None`.
pub fn waiting_words(l: &Line, rec: &LineRecord, p: &dyn LineProbe) -> Option<String> {
    if rec.done {
        return None;
    }
    if l.opens.online && !p.online() {
        return Some("Continues online.".into());
    }
    if l.opens.account && !p.registered() {
        return Some("Continues with a registered account.".into());
    }
    if !unmet_needs(l, rec.step, p).is_empty() {
        return words(l, p, rec.step, false);
    }
    rec.stalled.then(|| "Its next step could not begin here: it will be offered again.".into())
}

/// One step of a row.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StepRow {
    /// The step's quest.
    pub quest: &'static str,
    /// Its title.
    pub title: &'static str,
    /// `done`, `current` or `next`.
    pub state: &'static str,
    /// The service witnesses it.
    pub witnessed: bool,
    /// The service witnessed it.
    pub seen: bool,
    /// Done, not yet witnessed.
    pub unseen: bool,
    /// Its outcome's text.
    pub outcome: Option<Value>,
    /// The service's refusal of its claim while the claim waits.
    pub refused: Option<String>,
}

/// One row of the window (`rows()`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LineRow {
    /// The line.
    pub id: &'static str,
    /// Its group.
    pub group: &'static str,
    /// Its title.
    pub title: &'static str,
    /// Its lead.
    pub lead: &'static str,
    /// Its giver.
    pub giver: &'static str,
    /// `done`, `running`, `waiting`, `retry`, `shelved` or `offered`.
    pub state: &'static str,
    /// Its steps.
    pub steps: Vec<StepRow>,
    /// What it waits on, for a waiting or retried line.
    pub opens: Option<String>,
    /// The last step's outcome text, once done.
    pub outcome: Option<Value>,
    /// The title the service pays.
    pub honour: Option<&'static str>,
    /// Where else a line not begun is offered.
    pub post: Option<&'static str>,
}

/// A line's lead and giver (English).
pub fn lead_and_giver(id: &str) -> Option<(&'static str, &'static str)> {
    WORDS.iter().find(|w| w.0 == id).map(|w| (w.1, w.2))
}

fn outcome_text(rec: &LineRecord, i: usize) -> Option<Value> {
    rec.outcomes.get(&i.to_string()).and_then(|o| o.get("text")).filter(|t| !t.is_null()).cloned()
}

/// `rows()`: every line begun or on offer. `step_quest(name)`: `Some(set_aside)` when the step's quest runs or is
/// scheduled; `refused(line, step)`: the service's refusal of a waiting claim (`refused_in` reads the layer's).
pub fn rows(
    lines: &BTreeMap<String, LineRecord>,
    p: &dyn LineProbe,
    step_quest: &dyn Fn(&str) -> Option<bool>,
    refused: &dyn Fn(&str, usize) -> Option<String>,
) -> Vec<LineRow> {
    QL_LINES
        .iter()
        .filter(|l| lines.contains_key(l.id) || line_opens(l, p))
        .map(|l| {
            let rec = lines.get(l.id);
            let step_shelved =
                rec.filter(|r| !r.done).and_then(|r| l.steps.get(r.step)).and_then(|s| step_quest(s.quest));
            let shelved = step_shelved == Some(true);
            let running = step_shelved == Some(false);
            let aside = shelved && rec.is_some_and(|r| r.aside);
            let first_shelved =
                rec.is_some_and(|r| !r.done && r.step == 0 && !r.aside && step_quest(l.steps[0].quest) == Some(true));
            let offered = rec.is_none() || first_shelved;
            let steps = l
                .steps
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let state = match rec {
                        _ if offered => "next",
                        Some(r) if r.done || i < r.step => "done",
                        Some(r) if i == r.step && (running || shelved) => "current",
                        _ => "next",
                    };
                    let said = rec.and_then(|r| r.claims.get(&i.to_string())).map(String::as_str);
                    let witnessed = witness_of(l.id, i).is_some();
                    StepRow {
                        quest: s.quest,
                        title: s.title,
                        state,
                        witnessed,
                        seen: said == Some("witnessed"),
                        unseen: state == "done" && witnessed && said != Some("witnessed"),
                        outcome: rec.and_then(|r| outcome_text(r, i)),
                        refused: refused(l.id, i),
                    }
                })
                .collect();
            let state = match rec {
                _ if offered => "offered",
                Some(r) if r.done => "done",
                _ if running => "running",
                _ if shelved && !aside => "shelved",
                Some(r) if r.retry => "retry",
                _ => "waiting",
            };
            let (lead, giver) = lead_and_giver(l.id).unwrap_or(("", ""));
            LineRow {
                id: l.id,
                group: l.group,
                title: l.title,
                lead,
                giver,
                state,
                steps,
                opens: match rec {
                    Some(r) if state == "waiting" || state == "retry" => waiting_words(l, r, p),
                    _ => None,
                },
                outcome: rec.filter(|r| r.done).and_then(|r| outcome_text(r, l.steps.len().saturating_sub(1))),
                honour: line_service_of(l.id).map(|s| s.title),
                post: if rec.is_none() && (l.post != Some("board") || p.online()) { l.post } else { None },
            }
        })
        .collect()
}

/// The layer's waiting claims' refusals, for `rows`: the first claim of the line and step that holds one.
pub fn refused_in(pending: &[Claim]) -> impl Fn(&str, usize) -> Option<String> + '_ {
    move |line, step| {
        pending
            .iter()
            .find(|c| c.line == line && c.step == step && c.refused.as_deref().is_some_and(|r| !r.is_empty()))
            .and_then(|c| c.refused.clone())
    }
}

/// Each line's lead and giver (English), by id.
const WORDS: [(&str, &str, &str); 15] = [
    ("burningDoors", "Someone is opening Dagon’s Breaches on purpose. A Master Conjurer of the Mages Guild wants to know who, and how.", "Ysolde Marnhel, Master Conjurer of the Mages Guild of Wayrest"),
    ("covensHoard", "Dagon’s covens hoard the Battlespire’s keys in the deep places. Their champions glow gold.", "Ysolde Marnhel, Master Conjurer of the Mages Guild of Wayrest"),
    ("weirRoad", "The Battlespire fell in 3E 398. One of its last class of Battlemages has never stopped living that year.", "Corvane Tull, Battlemage of the Spire’s last class"),
    ("hourThatWasNot", "The priests of Akatosh feel a wound in time under the Bay, and brass where there should be stone.", "Prior Anselm Vey of the Order of the Hour"),
    ("skyKetch", "Every ten hours a Rourken airship appears over Daggerfall. An antiquarian from Sentinel wants to know why.", "Imrah Bel-Tavir, Antiquarian of Sentinel"),
    ("oldCoil", "Sentinel’s sailors say the World-Skin was shed once, and that what was shed still swims.", "Hamid al-Rasheen, a packet captain of Sentinel"),
    ("thirteenthFrostfall", "At the Witches’ Festival the covens sing stars out of the sky. A witch of Glenmoril wants to know why.", "Morwen, a Wyrd Sister of Glenmoril"),
    ("introCrafts", "A crafter who works for the court wants an apprentice who can find their own materials.", "a court crafter"),
    ("introGear", "An armorer offers to show you what a good piece of gear can still be made into.", "an armorer"),
    ("introSea", "A harbormaster needs a captain. Any captain. Even you.", "a harbormaster"),
    ("introRoad", "A stable master knows a merchant yard that pays well for a wagon’s load, if someone will haul it.", "a stable master"),
    ("introTables", "A tavern regular is looking for someone new to lose to. Or, better, to beat.", "a tavern regular"),
    ("introArena", "The Arena’s Herald is calling for new blood, and pays the first purse in advance of glory.", "the Arena’s Herald"),
    ("introBay", "A captain of the watch has more trouble than soldiers: raiders on the roads, and the dead who will not lie down.", "a captain of the watch"),
    ("introFirmament", "An astrologer insists your fortune is written on the Firmament, and that you can write the rest yourself.", "an astrologer"),
];
