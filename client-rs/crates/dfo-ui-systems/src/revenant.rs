//! The revenants (`src/ui/revenant`): the Revenants page of the pause window (`src/ui/revenant/revenantPage.js`), the HUD's typed cards
//! (`src/ui/revenant/revenantCard.js`) and the fate side of the kneeling window (`src/ui/revenant/revenantFateView.js`), on the page kit and the card.
//!
//! The words a record alone decides (when it comes, its deeds, its scars, what it learned, its lair, its wrath) are
//! ported here. The lines that read the feud's tables (its will, last stand, flight, wounds, ambition, signature, art,
//! band) are the revenant rules': the caller hands them ready in [`Revenant::rule_lines`]. Portraits are not drawn: the
//! page and the card show the rank's numeral in their place.

use dfo_ui::native::native_metrics;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::card::{draw_card, CardLine};
use crate::questlines::{fold_view, para, TEXT_W_FULL};

/// `REVENANT_MAX`, `REVENANT_MAX_RANK`, `REVENANT_MIN_RENOWN` (`src/systems/revenant/revenant.js`), `WRATH_MAX`
/// (`src/systems/revenant/revenantFeud.js`).
pub const REVENANT_MAX: usize = 3;
pub const REVENANT_MAX_RANK: i32 = 5;
pub const REVENANT_MIN_RENOWN: u32 = 10;
pub const WRATH_MAX: i32 = 3;

/// `revenantRankNumeral`.
pub fn rank_numeral(rank: i32) -> &'static str {
    ["", "I", "II", "III", "IV", "V"][rank.clamp(0, REVENANT_MAX_RANK) as usize]
}

/// `agoWords(minute, now)`.
pub fn ago_words(minute: f64, now: f64) -> String {
    let days = ((now - minute).max(0.0) / 1440.0).floor() as i64;
    match days {
        d if d <= 0 => "today".into(),
        1 => "yesterday".into(),
        d => format!("{d} days ago"),
    }
}

fn plural(n: i64, one: &str) -> String {
    format!("{n} {}", if n == 1 { one.to_string() } else { format!("{one}s") })
}

fn times(n: u32) -> String {
    match n {
        1 => "once".into(),
        2 => "twice".into(),
        n => format!("{n} times"),
    }
}

/// When a living revenant comes: the tag beside its name and the line under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Come {
    pub tag: String,
    pub line: String,
    pub waiting: bool,
}

/// A revenant record as the page reads it (`revenantsFor(player)`'s rows), plus the lines the feud's rules write.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Revenant {
    pub id: String,
    pub name: String,
    pub rank: i32,
    /// `kindName(mobileType)`.
    pub kind: String,
    pub trait_word: Option<String>,
    pub elite: bool,
    /// The personality's label and blurb (`PERSONALITIES`).
    pub mood: Option<(String, String)>,
    pub defeated: bool,
    pub fate: Option<String>,
    pub defeated_at: Option<f64>,
    /// Sworn: the companion's state ("with", "resting", "away") and loyalty with its label.
    pub sworn: Option<(String, Option<(i32, String)>)>,
    pub kills: u32,
    pub escapes: u32,
    pub returns: u32,
    pub out: bool,
    pub dread: bool,
    pub due_at: f64,
    pub lair: Option<String>,
    pub lair_known: bool,
    /// `trailWarm` and `trailHours`: recovering in its lair this many hours.
    pub trail_hours: Option<u32>,
    pub scars: Vec<String>,
    pub learned: Vec<String>,
    /// The pieces it took, by the names the pack shows.
    pub took: Vec<String>,
    pub wrath: i32,
    pub weak_known: i32,
    /// `WEAK_NAMES[weak]` and `WEAK_HINTS[weaknessKind(weak)]`.
    pub weak_name: Option<String>,
    pub weak_hint: Option<String>,
    /// Its will, last stand, flight, wounds, ambition, blood, tears, signature, art and band, in the page's order.
    pub rule_lines: Vec<String>,
    /// The last deeds: `(deed, ally felled, escaped unbroken, minute)`.
    pub history: Vec<(String, Option<String>, bool, f64)>,
}

/// `comeWords(r, now, held)`.
pub fn come_words(r: &Revenant, now: f64, held: bool) -> Come {
    let c = |tag: &str, line: String, waiting| Come { tag: tag.into(), line, waiting };
    if r.dread && !held {
        let lair = r.lair.clone().unwrap_or_default();
        return c("The Dread", format!("It waits for you in {lair} and will not come to you again. Go to it."), false);
    }
    if r.out {
        return c("Abroad", "Out in the world, looking for you.".into(), false);
    }
    if held {
        return c("Held", format!("It will not come for you before Renown {REVENANT_MIN_RENOWN}."), true);
    }
    if let Some(h) = r.trail_hours {
        let lair = r.lair.clone().unwrap_or_default();
        let hours = if h == 1 { "1 hour".to_string() } else { format!("{h} hours") };
        return c("Weakened", format!("Recovering in {lair}, whole again in {hours}. Find it there."), false);
    }
    let left = r.due_at - now;
    if left <= 0.0 {
        return c("Hunting", "Hunting you. It may appear on any road.".into(), false);
    }
    let days = (left / 1440.0).round() as i64;
    let line = if days >= 1 {
        format!("It will come for you in about {}.", plural(days, "day"))
    } else {
        "It will come for you within the day.".into()
    };
    c("Biding", line, true)
}

/// `deedWords`.
pub fn deed_words(r: &Revenant) -> String {
    let mut parts = Vec::new();
    if r.kills > 0 {
        parts.push(format!("killed you {}", times(r.kills)));
    }
    if r.escapes > 0 {
        parts.push(format!("escaped you {}", times(r.escapes)));
    }
    if r.returns > 0 {
        parts.push(format!("came back {}", times(r.returns)));
    }
    let s = parts.join(", ");
    let mut c = s.chars();
    match c.next() {
        Some(f) => format!("{}{}.", f.to_uppercase(), c.as_str()),
        None => String::new(),
    }
}

/// `historyWords`.
pub fn history_words(deed: &str, ally: Option<&str>, unbroken: bool) -> String {
    if let (Some(a), "felled") = (ally.filter(|a| !a.is_empty()), deed) {
        return format!("felled {a}");
    }
    if deed == "fled" && unbroken {
        return "escaped unbroken".into();
    }
    match deed {
        "slew" => "killed you",
        "fled" => "escaped",
        "returned" => "came back",
        "fell" => "fell",
        "yielded" => "yielded",
        "executed" => "executed",
        "spared" => "spared",
        "released" => "released",
        "felled" => "felled your companion",
        "routed" => "routed you",
        "festered" => "grew bolder",
        "deserted" => "deserted you",
        "betrayed" => "betrayed you",
        "laststand" => "made its last stand",
        "ascended" => "became the Dread",
        other => return other.into(),
    }
    .into()
}

fn scar_word(k: &str) -> Option<&'static str> {
    Some(match k {
        "blade" => "blades",
        "blunt" => "blunt weapons",
        "axe" => "axes",
        "h2h" => "fists",
        "arrow" => "arrows",
        "fire" => "fire",
        "frost" => "frost",
        "shock" => "shock",
        "poison" => "poison",
        "magic" => "magic",
        "other" => "strange blows",
        "silver" => "silver",
        "mixed" => "many ways",
        "staggered" => "staggered",
        "dodged" => "outmanoeuvred",
        "back" => "struck from behind",
        "night" => "fought by night",
        _ => return None,
    })
}

/// `scarWords`: newest first, each once.
pub fn scar_words(scars: &[String]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for w in scars.iter().rev().filter_map(|s| scar_word(s)) {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    if out.is_empty() {
        String::new()
    } else {
        format!("Scarred by {}.", out.join(", "))
    }
}

/// `ADAPT_NAMES` and `ADAPT_EFFECTS`: an adaptation's name and what it does to me.
pub fn adapt(id: &str) -> Option<(&'static str, &'static str)> {
    Some(match id {
        "mailed" => ("Mailed", "your blades bite less"),
        "braced" => ("Braced", "your blunt blows bite less; it stands firmer"),
        "hewnHard" => ("Hewn-hard", "your axes bite less"),
        "unflinching" => ("Unflinching", "your fists bite less"),
        "arrowWise" => ("Arrow-wise", "your arrows bite less; it closes fast"),
        "fireproof" => ("Fireproof", "it shrugs off fire"),
        "rimebound" => ("Rimebound", "it shrugs off frost"),
        "grounded" => ("Grounded", "it shrugs off shock"),
        "venomBlooded" => ("Venom-blooded", "it shrugs off poison"),
        "spellScarred" => ("Spell-scarred", "it shrugs off magic"),
        "silverScarred" => ("Silver-scarred", "silver no longer doubles on it"),
        "steadfast" => ("Steadfast", "it stands firmer; its blows often cannot be broken"),
        "patient" => ("Patient", "it tracks you, feints and times its swings"),
        "watchful" => ("Watchful", "it is never caught unaware"),
        "relentless" => ("Relentless", "it is faster, and never gives up the hunt"),
        "nightStalker" => ("Night-stalker", "it comes only by night, and strikes harder in the dark"),
        _ => return None,
    })
}

/// `learnedWords`.
pub fn learned_words(learned: &[String]) -> String {
    let names: Vec<&str> = learned.iter().filter_map(|a| adapt(a).map(|x| x.0)).collect();
    if names.is_empty() {
        String::new()
    } else {
        format!("Learned: {}.", names.join(", "))
    }
}

/// `learnedChips`' effects line: "Mailed - your blades bite less. ...".
pub fn learned_effects(learned: &[String]) -> String {
    learned.iter().filter_map(|a| adapt(a)).map(|(n, e)| format!("{n} - {e}.")).collect::<Vec<_>>().join(" ")
}

/// `tookWords`.
pub fn took_words(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => format!("Took: your {one}. Take it back from it."),
        [rest @ .., last] => format!("Took: your {} and {last}. Take them back from it.", rest.join(", ")),
    }
}

/// `festerPips`: `(filled, of, words)`.
pub fn fester_pips(wrath: i32) -> (i32, i32, String) {
    let w = wrath.clamp(0, WRATH_MAX);
    let words = if w > 0 {
        format!("Festering: {w} of {WRATH_MAX}. It grows stronger the longer you leave it.")
    } else {
        String::new()
    };
    (w, WRATH_MAX, words)
}

/// `weaknessWords`.
pub fn weakness_words(r: &Revenant) -> String {
    match (r.weak_known, &r.weak_name) {
        (k, Some(n)) if k >= 2 => format!("Weakness: {n}."),
        (1, _) => format!("Weakness: {}.", r.weak_hint.as_deref().unwrap_or("Something")),
        _ => "Weakness: unknown.".into(),
    }
}

/// `lairWords`.
pub fn lair_words(r: &Revenant, held: bool) -> String {
    match (&r.lair, r.lair_known, held) {
        (None, ..) => "Lair: none. It roams.".into(),
        (Some(l), true, true) => format!("Lair: {l}."),
        (Some(_), false, true) => "Lair: unknown.".into(),
        (Some(l), true, false) => format!("Lair: {l}, marked on your map."),
        (Some(_), false, false) => "Lair: unknown. Nearby towns may have heard of it.".into(),
    }
}

/// `pluralKind`: "an Orc", "two Orcs", "three Thieves".
pub fn plural_kind(name: &str, n: u32) -> String {
    let lower = name.to_lowercase();
    if n == 1 {
        let an = lower.starts_with(['a', 'e', 'i', 'o', 'u']);
        return format!("{} {name}", if an { "an" } else { "a" });
    }
    let consonant_y = lower.ends_with('y') && !lower[..lower.len() - 1].ends_with(['a', 'e', 'i', 'o', 'u']);
    let many = if lower.ends_with("fish") {
        name.to_string()
    } else if lower.ends_with('f') {
        format!("{}ves", &name[..name.len() - 1])
    } else if consonant_y && lower.len() > 1 {
        format!("{}ies", &name[..name.len() - 1])
    } else if ["s", "sh", "ch", "x"].iter().any(|e| lower.ends_with(e)) {
        format!("{name}es")
    } else {
        format!("{name}s")
    };
    let count = match n {
        2 => "two".to_string(),
        3 => "three".to_string(),
        n => n.to_string(),
    };
    format!("{count} {many}")
}

fn fate_word(f: Option<&str>) -> &'static str {
    match f {
        Some("executed") => "Executed",
        Some("released") => "Released",
        _ => "Fell",
    }
}

/// The page's rows of one revenant (`row`).
pub fn revenant_rows(font: &Font, r: &Revenant, now: f64, held: bool, width: f64) -> Vec<Row> {
    let mut rows = Vec::new();
    let fallen = r.defeated;
    let come = (!fallen && r.sworn.is_none()).then(|| come_words(r, now, held));
    let tag = match (&come, &r.sworn) {
        (Some(c), _) => vec![Cell::Text(c.tag.clone())],
        (None, Some(_)) => vec![Cell::Text("Sworn".into())],
        _ => vec![],
    };
    rows.push(Row {
        label: format!("[{}] {}", rank_numeral(r.rank), r.name),
        tone: Tone::Title,
        cells: tag,
        selected: false,
    });
    let mut sub: Vec<String> = Vec::new();
    if let Some((label, _)) = &r.mood {
        sub.push(label.clone());
    }
    sub.push(format!("Rank {}", rank_numeral(r.rank)));
    sub.push(r.kind.clone());
    if let Some(t) = r.trait_word.as_ref().filter(|t| !t.is_empty()) {
        let mut c = t.chars();
        sub.push(c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default());
    }
    if r.elite {
        sub.push("Elite".into());
    }
    rows.push(Row::note(sub.join(" \u{b7} ")));
    let mut text = |s: &str, tone: Tone| {
        if !s.is_empty() {
            rows.extend(para(font, s, tone, width));
        }
    };
    if let Some((_, blurb)) = &r.mood {
        text(blurb, Tone::Note);
    }
    if let Some((state, loyalty)) = &r.sworn {
        text(
            match state.as_str() {
                "with" => "Sworn to you, at your side.",
                "resting" => "Sworn to you, recovering from a fall.",
                _ => "Sworn to you, away until you call it.",
            },
            Tone::Plain,
        );
        if let Some((n, label)) = loyalty {
            text(&format!("Loyalty: {n} - {label}."), Tone::Plain);
        }
        return rows;
    }
    text(&deed_words(r), Tone::Bad);
    let come_line = if fallen {
        format!("{} {}.", fate_word(r.fate.as_deref()), ago_words(r.defeated_at.unwrap_or(now), now))
    } else {
        come.map(|c| c.line).unwrap_or_default()
    };
    text(&come_line, Tone::Plain);
    if !fallen {
        text(&scar_words(&r.scars), Tone::Note);
        text(&learned_words(&r.learned), Tone::Plain);
        text(&learned_effects(&r.learned), Tone::Note);
        text(&weakness_words(r), Tone::Good);
        for l in &r.rule_lines {
            text(l, Tone::Plain);
        }
        text(&lair_words(r, held), Tone::Plain);
        text(&took_words(&r.took), Tone::Bad);
        text(&fester_pips(r.wrath).2, Tone::Bad);
    }
    let hist = &r.history[r.history.len().saturating_sub(5)..];
    for (deed, ally, unbroken, at) in hist {
        text(&format!("{}, {}", history_words(deed, ally.as_deref(), *unbroken), ago_words(*at, now)), Tone::Dim);
    }
    rows
}

/// The Revenants page's state.
pub trait RevenantsState {
    fn revenants(&self) -> Vec<Revenant>;
    /// The game minute (`ownMinutes`).
    fn now(&self) -> f64;
    /// `revenantHeld()`: Renown under the gate.
    fn held(&self) -> bool;
    /// `revenantOn()`: Loot rarity is on.
    fn on(&self) -> bool;
}

/// `drawRevenantsPage`: the living (ranked, then soonest), the sworn, the fallen (latest first).
pub fn revenants_view(font: &Font, s: &dyn RevenantsState) -> PageView {
    let w = TEXT_W_FULL;
    let (now, held) = (s.now(), s.held());
    let all = s.revenants();
    let mut living: Vec<&Revenant> = all.iter().filter(|r| !r.defeated && r.sworn.is_none()).collect();
    dfo_js::sort_by(&mut living, |a, b| {
        if b.rank != a.rank {
            f64::from(b.rank) - f64::from(a.rank)
        } else {
            a.due_at - b.due_at
        }
    });
    let mut sworn: Vec<&Revenant> = all.iter().filter(|r| r.sworn.is_some() && !r.defeated).collect();
    sworn.sort_by_key(|r| std::cmp::Reverse(r.rank));
    let mut fallen: Vec<&Revenant> = all.iter().filter(|r| r.defeated).collect();
    dfo_js::sort_by(&mut fallen, |a, b| b.defeated_at.unwrap_or(0.0) - a.defeated_at.unwrap_or(0.0));
    let hunting = living.iter().filter(|r| !r.dread).count();
    let mut rows = Vec::new();
    if living.is_empty() {
        let lead = if all.is_empty() { "No foe has earned your name yet." } else { "None hunts you now." };
        let how = if held {
            format!("From Renown {REVENANT_MIN_RENOWN}, an elite or champion marked Unquiet that escapes you, or kills you, will remember you and come back for you.")
        } else {
            "An elite or champion marked Unquiet that escapes you, or kills you, will remember you and come back for you."
                .into()
        };
        let line = if s.on() { format!("{lead} {how}") } else { "Revenants need Loot rarity, which is off.".into() };
        rows.extend(para(font, &line, Tone::Note, w));
    }
    for r in living {
        rows.extend(revenant_rows(font, r, now, held, w));
    }
    if !sworn.is_empty() {
        rows.push(Row::title("Sworn to you"));
        for r in sworn {
            rows.extend(revenant_rows(font, r, now, held, w));
        }
    }
    if !fallen.is_empty() {
        rows.push(Row::title("Fallen"));
        for r in fallen {
            rows.extend(revenant_rows(font, r, now, held, w));
        }
    }
    PageView { title: format!("Revenants ({hunting} of {REVENANT_MAX})"), rows, ..PageView::default() }
}

/// The page as a window: scroll and close.
#[derive(Debug, Default)]
pub struct RevenantsPage {
    page: Page,
}

impl RevenantsPage {
    /// `true` when the press closes the page.
    pub fn click(&mut self, s: &dyn RevenantsState, font: &Font, vx: f64, vy: f64) -> bool {
        self.page.hit(&revenants_view(font, s), vx, vy) == Some(PageHit::Close)
    }
    pub fn key_down(&mut self, s: &dyn RevenantsState, font: &Font, code: &str) -> bool {
        self.page.key(&revenants_view(font, s), code);
        code == "Escape"
    }
    pub fn wheel(&mut self, s: &dyn RevenantsState, font: &Font, dir: i32) {
        self.page.scroll_by(&revenants_view(font, s), dir);
    }
    pub fn draw(&mut self, out: &mut Quads, s: &dyn RevenantsState, width: f64, height: f64, font: &Font) {
        self.page.draw(out, &fold_view(revenants_view(font, s)), width, height, font);
    }
}

// ---- the HUD's cards (src/ui/revenant/revenantCard.js) ----

pub const REVENANT_CARDS_MAX: usize = 2;
pub const REVENANT_TYPE_CPS: f64 = 42.0;
pub const REVENANT_SLIDE_MS: f64 = 260.0;

/// `revenantHoldMs`: a beat, and a little more for a longer line.
pub fn revenant_hold_ms(text: &str) -> f64 {
    (2600.0 + 38.0 * text.chars().count() as f64).clamp(3500.0, 7500.0)
}

/// A voice event (`src/systems/revenant/revenantVoice.js`): who speaks and what.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VoiceEvent {
    pub id: Option<String>,
    pub kind: String,
    pub kicker: String,
    pub name: String,
    pub rank: i32,
    pub sub: Option<String>,
    pub mood: Option<String>,
    pub speech: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct Card {
    ev: VoiceEvent,
    full: String,
    typed: f64,
    left_ms: f64,
    out_ms: Option<f64>,
}

/// The card stack: newest on top, two at most; each types its words, holds, then slides out.
#[derive(Debug, Default)]
pub struct RevenantCards {
    cards: Vec<Card>,
}

impl RevenantCards {
    /// `showRevenantCard`; `still` (reduced motion) types the words at once.
    pub fn show(&mut self, ev: VoiceEvent, still: bool) {
        if let Some(id) = &ev.id {
            for c in self.cards.iter_mut().filter(|c| c.ev.id.as_ref() == Some(id) && c.out_ms.is_none()) {
                c.out_ms = Some(REVENANT_SLIDE_MS);
            }
        }
        let full =
            ev.speech.as_ref().filter(|s| !s.is_empty()).map_or(String::new(), |s| format!("\u{201c}{s}\u{201d}"));
        let hold = revenant_hold_ms(&format!("{full} {}", ev.body.as_deref().unwrap_or("")));
        let typed = if still { full.chars().count() as f64 } else { 0.0 };
        self.cards.insert(0, Card { ev, full, typed, left_ms: hold, out_ms: None });
        for c in self.cards.iter_mut().skip(REVENANT_CARDS_MAX).filter(|c| c.out_ms.is_none()) {
            c.out_ms = Some(REVENANT_SLIDE_MS);
        }
    }

    /// One frame: type, hold, slide out; a hidden HUD keeps the clock still. Answers the cards standing.
    pub fn tick(&mut self, dt_ms: f64, hidden: bool) -> usize {
        if !hidden {
            for c in &mut self.cards {
                let len = c.full.chars().count() as f64;
                if let Some(o) = &mut c.out_ms {
                    *o -= dt_ms;
                } else if c.typed < len {
                    c.typed = (c.typed + REVENANT_TYPE_CPS * dt_ms / 1000.0).min(len);
                } else {
                    c.left_ms -= dt_ms;
                    if c.left_ms <= 0.0 {
                        c.out_ms = Some(REVENANT_SLIDE_MS);
                    }
                }
            }
            self.cards.retain(|c| c.out_ms.is_none_or(|o| o > 0.0));
        }
        self.cards.len()
    }

    /// The cards down the right edge; a sliding card moves off to the right.
    pub fn draw(&self, out: &mut Quads, width: f64, height: f64, font: &Font) {
        let m = native_metrics(width, height);
        let mut y = 40.0;
        for c in &self.cards {
            let shown: String = c.full.chars().take(c.typed as usize).collect();
            let sub: Vec<String> = [
                c.ev.mood.clone(),
                (c.ev.rank > 0).then(|| format!("Rank {}", rank_numeral(c.ev.rank))),
                c.ev.sub.clone().filter(|s| !s.is_empty()),
            ]
            .into_iter()
            .flatten()
            .collect();
            let mut lines = vec![
                CardLine::new(&c.ev.kicker, Tone::Bad),
                CardLine::new(&c.ev.name, Tone::Title),
                CardLine::new(sub.join(" \u{b7} "), Tone::Note),
                CardLine::new(shown, Tone::Plain),
            ];
            if let Some(b) = &c.ev.body {
                lines.push(CardLine::new(b, Tone::Note));
            }
            let lines = crate::superdungeon::wrap_card(font, lines, 130.0);
            let slide = c.out_ms.map_or(0.0, |o| 140.0 * (1.0 - o / REVENANT_SLIDE_MS));
            let r = draw_card(out, m, font, 186.0 + slide, y, 130.0, &lines);
            y += r[3] + 3.0;
        }
    }
}

// ---- the fate side (src/ui/revenant/revenantFateView.js) ----

/// One option of `fateModel`: kill or spare.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FateOption {
    pub id: String,
    pub title: String,
    pub label: String,
    pub detail: String,
    pub key: String,
    pub confirm: String,
    pub verb: String,
    pub disabled: bool,
}

/// The kneeling revenant's fate (`src/systems/revenant/revenantFate.js fateModel`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fate {
    pub name: String,
    pub sub: String,
    pub mood: Option<String>,
    pub speech: Option<String>,
    pub body: Option<String>,
    pub options: Vec<FateOption>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FateRequest {
    None,
    Pick(Option<String>),
    Choose(String),
    /// Escape with nothing picked: leave it kneeling (the window's own close).
    Leave,
}

/// `fateKeys`' foot line.
pub fn fate_keys_line(f: &Fate) -> String {
    f.options
        .iter()
        .filter(|o| !o.disabled)
        .map(|o| format!("{} {}", o.key, o.label.to_lowercase()))
        .chain(["Esc leave it kneeling".to_string()])
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// `fateColumn` and `fateKey`: pick an option (a second press confirms), then confirm or step back.
#[derive(Debug, Default)]
pub struct FateWindow {
    pub picked: Option<String>,
    page: Page,
}

impl FateWindow {
    fn view(&self, f: &Fate, font: &Font) -> (PageView, usize) {
        let w = TEXT_W_FULL;
        let mut rows = vec![Row::note(
            [f.mood.clone(), Some(f.sub.clone())]
                .into_iter()
                .flatten()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" \u{b7} "),
        )];
        if let Some(s) = &f.speech {
            rows.extend(para(font, &format!("\u{201c}{s}\u{201d}"), Tone::Plain, w));
        } else if let Some(b) = &f.body {
            rows.extend(para(font, b, Tone::Plain, w));
        }
        let first = rows.len();
        for o in &f.options {
            let on = self.picked.as_deref() == Some(o.id.as_str());
            rows.push(Row {
                label: format!("{} - {}", o.title, o.label),
                tone: if o.disabled { Tone::Dim } else { Tone::Title },
                cells: vec![Cell::Text(o.key.clone())],
                selected: on,
            });
            rows.extend(para(font, &o.detail, Tone::Note, w));
        }
        if let Some(o) = f.options.iter().find(|o| self.picked.as_deref() == Some(o.id.as_str()) && !o.disabled) {
            rows.extend(para(font, &o.confirm, Tone::Plain, w));
            rows.push(Row::plain(
                "",
                vec![
                    Cell::Button { label: o.verb.clone(), enabled: true },
                    Cell::Button { label: "Back".into(), enabled: true },
                ],
            ));
        }
        (PageView { title: f.name.clone(), rows, foot: fate_keys_line(f), ..PageView::default() }, first)
    }

    fn pick(&mut self, id: &str) -> FateRequest {
        if self.picked.as_deref() == Some(id) {
            FateRequest::Choose(id.into())
        } else {
            self.picked = Some(id.into());
            FateRequest::Pick(self.picked.clone())
        }
    }

    pub fn click(&mut self, f: &Fate, font: &Font, vx: f64, vy: f64) -> FateRequest {
        let (v, _) = self.view(f, font);
        let last = v.rows.len().saturating_sub(1);
        match self.page.hit(&v, vx, vy) {
            Some(PageHit::Close) => FateRequest::Leave,
            Some(PageHit::Cell { row, cell, .. }) if row == last && self.picked.is_some() => {
                if cell == 0 {
                    FateRequest::Choose(self.picked.clone().unwrap())
                } else {
                    self.picked = None;
                    FateRequest::Pick(None)
                }
            }
            Some(PageHit::Row(r)) | Some(PageHit::Cell { row: r, .. }) => {
                match f.options.iter().find(|o| v.rows[r].label == format!("{} - {}", o.title, o.label)) {
                    Some(o) if !o.disabled => self.pick(&o.id.clone()),
                    _ => FateRequest::None,
                }
            }
            _ => FateRequest::None,
        }
    }

    /// `fateKey`: an option's key picks (again confirms), Enter confirms, Escape steps out of a pick or leaves.
    pub fn key_down(&mut self, f: &Fate, key: &str) -> FateRequest {
        let k = key.to_lowercase();
        if let Some(o) = f.options.iter().find(|o| o.key.to_lowercase() == k && !o.disabled) {
            return self.pick(&o.id.clone());
        }
        match (k.as_str(), &self.picked) {
            ("enter", Some(p)) => FateRequest::Choose(p.clone()),
            ("escape", Some(_)) => {
                self.picked = None;
                FateRequest::Pick(None)
            }
            ("escape", None) => FateRequest::Leave,
            _ => FateRequest::None,
        }
    }

    pub fn draw(&mut self, out: &mut Quads, f: &Fate, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(f, font);
        self.page.draw(out, &fold_view(v), width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(ago_words(0.0, 1440.0 * 3.5), "3 days ago");
        assert_eq!(ago_words(100.0, 50.0), "today");
        let r = Revenant { kills: 2, escapes: 1, due_at: 1440.0 * 2.0, ..Default::default() };
        assert_eq!(deed_words(&r), "Killed you twice, escaped you once.");
        assert_eq!(come_words(&r, 0.0, false).line, "It will come for you in about 2 days.");
        assert_eq!(come_words(&r, 0.0, true).tag, "Held");
        assert_eq!(scar_words(&["fire".into(), "blade".into(), "fire".into()]), "Scarred by fire, blades.");
        assert_eq!(
            took_words(&["sword".into(), "ring".into(), "cloak".into()]),
            "Took: your sword, ring and cloak. Take them back from it."
        );
        assert_eq!(plural_kind("Orc", 1), "an Orc");
        assert_eq!(plural_kind("Thief", 3), "three Thieves");
        assert_eq!(plural_kind("Harpy", 2), "two Harpies");
        assert_eq!(plural_kind("Witch", 2), "two Witches");
        assert_eq!(history_words("felled", Some("Lys"), false), "felled Lys");
        assert_eq!(fester_pips(5).0, 3);
        assert_eq!(revenant_hold_ms(""), 3500.0);
    }

    #[test]
    fn cards_type_hold_and_go() {
        let mut c = RevenantCards::default();
        c.show(VoiceEvent { speech: Some("Hi".into()), ..Default::default() }, false);
        c.tick(1000.0, false); // the four letters typed
        assert_eq!(c.cards[0].typed, 4.0);
        c.tick(3500.0, false);
        assert!(c.cards[0].out_ms.is_some());
        c.tick(300.0, false);
        assert_eq!(c.tick(0.0, false), 0);
        for _ in 0..3 {
            c.show(VoiceEvent::default(), true);
        }
        assert_eq!(c.cards.iter().filter(|c| c.out_ms.is_none()).count(), REVENANT_CARDS_MAX);
    }

    #[test]
    fn fate_keys() {
        let f = Fate {
            options: vec![
                FateOption { id: "kill".into(), key: "K".into(), label: "Execute".into(), ..Default::default() },
                FateOption {
                    id: "spare".into(),
                    key: "S".into(),
                    label: "Spare".into(),
                    disabled: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let mut w = FateWindow::default();
        assert_eq!(w.key_down(&f, "s"), FateRequest::None);
        assert_eq!(w.key_down(&f, "k"), FateRequest::Pick(Some("kill".into())));
        assert_eq!(w.key_down(&f, "K"), FateRequest::Choose("kill".into()));
        assert_eq!(w.key_down(&f, "Escape"), FateRequest::Pick(None));
        assert_eq!(w.key_down(&f, "Escape"), FateRequest::Leave);
        assert_eq!(fate_keys_line(&f), "K execute \u{b7} Esc leave it kneeling");
    }
}
