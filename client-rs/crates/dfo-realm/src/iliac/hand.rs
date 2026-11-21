//! The rules of Iliac Hand (`src/net/iliac/iliacHand.js`): the effect language said and checked, the deck's law, a
//! new game off a 32-bit source, the plays a player may commit, the reveal, the result and a seat's view. The same
//! plays on the same source give the same game, event for event, as the JS.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use super::cards::{card_by_id, iliac_cards, iliac_locations, iliac_tags, tier_rank, Card, Fx};
use crate::js::num_to_string;

/// `src/net/iliac/iliacHand.js ILIAC_DECK_SIZE`.
pub const ILIAC_DECK_SIZE: usize = 30;
/// `src/net/iliac/iliacHand.js ILIAC_COPIES_MAX`.
pub const ILIAC_COPIES_MAX: usize = 2;
/// `src/net/iliac/iliacHand.js ILIAC_LEGENDARY_COPIES_MAX`.
pub const ILIAC_LEGENDARY_COPIES_MAX: usize = 1;
/// `src/net/iliac/iliacHand.js ILIAC_TURNS`.
pub const ILIAC_TURNS: i64 = 6;
/// `src/net/iliac/iliacHand.js ILIAC_MAGICKA_MAX`.
pub const ILIAC_MAGICKA_MAX: i64 = 10;
/// `src/net/iliac/iliacHand.js ILIAC_HAND_START`.
pub const ILIAC_HAND_START: usize = 4;
/// `src/net/iliac/iliacHand.js ILIAC_HAND_MAX`.
pub const ILIAC_HAND_MAX: usize = 7;
/// `src/net/iliac/iliacHand.js ILIAC_HOLDINGS`.
pub const ILIAC_HOLDINGS: usize = 3;
/// `src/net/iliac/iliacHand.js ILIAC_ROOM`.
pub const ILIAC_ROOM: i64 = 4;
/// `src/net/iliac/iliacHand.js ILIAC_RAND_DRAWS_MAX`: the most draws a deal may take.
pub const ILIAC_RAND_DRAWS_MAX: u32 = 100_000;
/// `src/net/iliac/iliacHand.js ILIAC_TRIGGERS`.
pub const ILIAC_TRIGGERS: [&str; 3] = ["reveal", "ongoing", "end"];
/// `src/net/iliac/iliacHand.js ILIAC_VERBS`.
pub const ILIAC_VERBS: [&str; 12] = [
    "buff",
    "weaken",
    "destroy",
    "move",
    "draw",
    "magicka",
    "summon",
    "transform",
    "room",
    "veil",
    "nospell",
    "discount",
];
/// `src/net/iliac/iliacHand.js ILIAC_TARGETS`.
pub const ILIAC_TARGETS: [&str; 7] = ["self", "here.mine", "here.theirs", "here.all", "all.mine", "all.theirs", "here"];
/// `src/net/iliac/iliacHand.js ILIAC_PICKS`.
pub const ILIAC_PICKS: [&str; 2] = ["weakest", "strongest"];

const TRIGGERED_VERBS: [&str; 8] = ["buff", "weaken", "destroy", "move", "draw", "magicka", "summon", "transform"];
const ONGOING_VERBS: [&str; 6] = ["buff", "weaken", "room", "veil", "nospell", "discount"];
const HOLDING_RULES: [&str; 3] = ["room", "veil", "nospell"];
const TARGETED: [&str; 5] = ["buff", "weaken", "destroy", "move", "transform"];
const OWN_TARGETS: [&str; 3] = ["self", "here.mine", "all.mine"];

// ── THE EFFECT LANGUAGE, SAID ──────────────────────────────────────────────────────────────────────────────────────

const NUMBER_WORDS: [&str; 5] = ["no", "a", "two", "three", "four"];

fn an(name: &str) -> String {
    if name.starts_with(['A', 'E', 'I', 'O', 'U']) {
        format!("an {name}")
    } else {
        format!("a {name}")
    }
}

fn plural_word(w: &str) -> String {
    let b = w.as_bytes();
    if w.ends_with('s') || w.ends_with('x') || w.ends_with("ch") || w.ends_with("sh") {
        format!("{w}es")
    } else if b.len() >= 2 && b[b.len() - 1] == b'y' && !b"aeiou".contains(&b[b.len() - 2]) {
        format!("{}ies", &w[..w.len() - 1])
    } else {
        format!("{w}s")
    }
}

fn plural(name: &str) -> String {
    let mut ws: Vec<String> = name.split(' ').map(str::to_string).collect();
    let of = ws.iter().position(|w| w == "of");
    let k = match of {
        Some(i) if i > 0 => i - 1,
        _ => ws.len() - 1,
    };
    ws[k] = plural_word(&ws[k]);
    ws.join(" ")
}

fn n_str(x: f64) -> String {
    num_to_string(x)
}

fn cost_words(cost: &[f64], one: bool) -> String {
    let (lo, hi) = (cost.first().copied().unwrap_or(f64::NAN), cost.get(1).copied().unwrap_or(f64::NAN));
    let verb = if one { "costs" } else { "cost" };
    let (l, h) = (n_str(lo), n_str(hi));
    if lo == hi {
        format!(" that {verb} {l}")
    } else if hi >= ILIAC_MAGICKA_MAX as f64 {
        format!(" that {verb} {l} or more")
    } else if lo <= 0.0 {
        format!(" that {verb} {h} or less")
    } else if hi == lo + 1.0 {
        format!(" that {verb} {l} or {h}")
    } else {
        format!(" that {verb} {l} to {h}")
    }
}

fn target_words(fx: &Fx) -> (String, bool) {
    if fx.to.as_deref() == Some("self") {
        return ("this".into(), true);
    }
    let one = fx.pick.is_some();
    let noun = fx.tag.as_ref().map_or("unit".to_string(), |t| format!("{t} unit")) + if one { "" } else { "s" };
    let cost = fx.cost.as_ref().map_or(String::new(), |c| cost_words(c, one));
    let p = fx.pick.as_ref().map_or(String::new(), |p| format!("{p} "));
    let words = match fx.to.as_deref() {
        Some("here.mine") if one => format!("your {p}{noun} here{cost}"),
        Some("here.mine") => format!("your {noun} here{cost}"),
        Some("here.theirs") if one => format!("the {p}enemy {noun} here{cost}"),
        Some("here.theirs") => format!("enemy {noun} here{cost}"),
        Some("here.all") if one => format!("the {p}{noun} here{cost}"),
        Some("here.all") => format!("{noun} here{cost}"),
        Some("all.mine") if one => format!("your {p}{noun}{cost}"),
        Some("all.mine") => format!("your {noun}{cost}"),
        Some("all.theirs") if one => format!("the {p}enemy {noun}{cost}"),
        Some("all.theirs") => format!("enemy {noun}{cost}"),
        Some("here") if one => format!("the {p}{noun} on each side here{cost}"),
        Some("here") => format!("{noun} here{cost}"),
        _ => "undefined".into(),
    };
    (words, one)
}

fn clause(fx: &Fx, kind: &str) -> String {
    let loc = kind == "location";
    let t = TARGETED.contains(&fx.verb.as_str()).then(|| target_words(fx));
    let tw = || t.clone().unwrap_or_default();
    let n = fx.n_or_1();
    let ns = n_str(n);
    match fx.verb.as_str() {
        "buff" | "weaken" => {
            let (w, one) = tw();
            let buff = fx.verb == "buff";
            match (fx.on == "ongoing", buff) {
                (true, true) => format!("{w} {} +{ns} power", if one { "has" } else { "have" }),
                (false, true) => format!("{w} {} +{ns} power", if one { "gains" } else { "gain" }),
                (true, false) => format!("{w} {} -{ns} power", if one { "has" } else { "have" }),
                (false, false) => format!("{w} {} {ns} power", if one { "loses" } else { "lose" }),
            }
        }
        "destroy" => format!("destroy {}", tw().0),
        "move" => format!("move {} to the next holding round the table with room", tw().0),
        "transform" => {
            let name = fx.card.as_deref().and_then(card_by_id).map_or("?", |c| c.name.as_str());
            format!("turn {} into {}", tw().0, an(name))
        }
        "summon" => {
            let name = fx.card.as_deref().and_then(card_by_id).map_or("?", |c| c.name.as_str());
            let many = if n == 1.0 {
                an(name)
            } else {
                let w = if n >= 0.0 && n.fract() == 0.0 && (n as usize) < NUMBER_WORDS.len() {
                    NUMBER_WORDS[n as usize].to_string()
                } else {
                    ns.clone()
                };
                format!("{w} {}", plural(name))
            };
            if loc {
                format!("its owner summons {many} here")
            } else {
                format!("summon {many} here")
            }
        }
        "draw" => {
            let cards = if n == 1.0 { "a card".to_string() } else { format!("{ns} cards") };
            if loc {
                format!("its owner draws {cards}")
            } else {
                format!("draw {cards}")
            }
        }
        "magicka" => {
            if loc {
                format!("its owner gains +{ns} magicka next turn")
            } else {
                format!("gain +{ns} magicka next turn")
            }
        }
        "room" => {
            let c = if n == 1.0 { "one card".to_string() } else { format!("{ns} cards") };
            format!("each side holds only {c} here")
        }
        "veil" => "cards here are played face down and unveiled when the game ends".into(),
        "nospell" => "spells cannot be played here".into(),
        "discount" => {
            let k = fx.kind.as_deref().unwrap_or("undefined");
            if loc {
                format!("{k}s played here cost {ns} less")
            } else {
                format!("your {k}s cost {ns} less")
            }
        }
        _ => "?".into(),
    }
}

fn lead(on: &str, kind: &str) -> &'static str {
    if on == "end" {
        return "End of turn: ";
    }
    if kind == "spell" {
        return "";
    }
    if kind == "location" {
        return if on == "reveal" { "After a card is revealed here, " } else { "" };
    }
    if on == "reveal" {
        "Reveal: "
    } else {
        "Ongoing: "
    }
}

fn join_and(xs: &[String]) -> String {
    if xs.len() < 3 {
        xs.join(" and ")
    } else {
        format!("{}, and {}", xs[..xs.len() - 1].join(", "), xs[xs.len() - 1])
    }
}

/// `src/net/iliac/iliacHand.js fxText`: a card's effect list in the player's words.
pub fn fx_text(fx: &[Fx], kind: &str) -> String {
    let mut out = Vec::new();
    let mut i = 0;
    while i < fx.len() {
        let on = fx[i].on.clone();
        let pre = lead(&on, kind);
        let mut group = Vec::new();
        loop {
            group.push(clause(&fx[i], kind));
            i += 1;
            if !(i < fx.len() && fx[i].on == on && (!pre.is_empty() || kind == "spell")) {
                break;
            }
        }
        let s = format!("{pre}{}", join_and(&group));
        let mut cs = s.chars();
        let first = cs.next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
        out.push(format!("{first}{}.", cs.as_str()));
    }
    out.join(" ")
}

fn str_in(v: Option<&Value>, set: &[&str]) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| set.contains(&s))
}

fn int_of(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| crate::js::is_integer(*x))
}

/// `src/net/iliac/iliacHand.js fxRefusal`: null (`None`) for a record of the language a card of `kind` may carry, else the word for
/// what is wrong.
pub fn fx_refusal(fx: &Value, kind: &str) -> Option<&'static str> {
    if !(fx.is_object() || fx.is_array()) {
        return Some("shape");
    }
    let g = |k: &str| fx.get(k);
    let loc = kind == "location";
    if !str_in(g("on"), &ILIAC_TRIGGERS) {
        return Some("trigger");
    }
    if !str_in(g("do"), &ILIAC_VERBS) {
        return Some("verb");
    }
    let on = g("on").and_then(Value::as_str).unwrap_or_default();
    let verb = g("do").and_then(Value::as_str).unwrap_or_default();
    let to = g("to").and_then(Value::as_str);
    let has = |k: &str| g(k).is_some();
    if !(if on == "ongoing" { &ONGOING_VERBS[..] } else { &TRIGGERED_VERBS[..] }).contains(&verb) {
        return Some("verb");
    }
    if kind == "spell" && on != "reveal" {
        return Some("trigger");
    }
    if HOLDING_RULES.contains(&verb) && !loc {
        return Some("verb");
    }
    if loc && on == "end" && (verb == "draw" || verb == "magicka") {
        return Some("verb");
    }
    if has("n") && !int_of(g("n")).is_some_and(|n| (1.0..=ILIAC_MAGICKA_MAX as f64).contains(&n)) {
        return Some("n");
    }
    if (verb == "room" || verb == "discount") && !has("n") {
        return Some("n");
    }
    let aims = TARGETED.contains(&verb);
    if aims {
        if !str_in(g("to"), &ILIAC_TARGETS) {
            return Some("target");
        }
        if loc != (to == Some("here")) {
            return Some("target");
        }
        if to == Some("self") && kind == "spell" {
            return Some("target");
        }
    } else if has("to") {
        return Some("target");
    }
    if verb == "move" && !str_in(g("to"), &OWN_TARGETS) {
        return Some("target");
    }
    if has("pick") && (!str_in(g("pick"), &ILIAC_PICKS) || !aims || on == "ongoing" || to == Some("self")) {
        return Some("pick");
    }
    let tags: Vec<&str> = iliac_tags().iter().map(String::as_str).collect();
    if has("tag") && (!str_in(g("tag"), &tags) || !aims || to == Some("self")) {
        return Some("tag");
    }
    if has("cost") {
        let ok = g("cost").and_then(Value::as_array).is_some_and(|c| {
            c.len() == 2
                && c.iter().all(|x| int_of(Some(x)).is_some())
                && c[0].as_f64() <= c[1].as_f64()
                && aims
                && to != Some("self")
        });
        if !ok {
            return Some("cost");
        }
    }
    if verb == "summon" || verb == "transform" {
        let c = super::cards::card_by_value(g("card"));
        if !c.is_some_and(|c| c.kind == "unit") {
            return Some("card");
        }
    } else if has("card") {
        return Some("card");
    }
    let bad_kind = if verb == "discount" { g("kind").and_then(Value::as_str) != Some("spell") } else { has("kind") };
    if bad_kind {
        return Some("kind");
    }
    if verb == "discount" && !loc && has("to") {
        return Some("target");
    }
    None
}

// ── THE DECK ───────────────────────────────────────────────────────────────────────────────────────────────────────

/// `src/net/iliac/iliacHand.js deckValid`: a deck's refusal (`size`, `unknown card`, `legendary`, `copies`), or `None`.
pub fn deck_valid(ids: &Value) -> Option<&'static str> {
    let Some(ids) = ids.as_array().filter(|a| a.len() == ILIAC_DECK_SIZE) else {
        return Some("size");
    };
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for id in ids {
        let Some(id) = id.as_str().filter(|s| iliac_cards().iter().any(|c| c.id == *s)) else {
            return Some("unknown card");
        };
        match counts.iter_mut().find(|c| c.0 == id) {
            Some(c) => c.1 += 1,
            None => counts.push((id, 1)),
        }
    }
    let legendary = tier_rank("legendary");
    for (id, k) in counts {
        let tier = card_by_id(id).map_or(-1, |c| tier_rank(&c.tier));
        if tier >= legendary && k > ILIAC_LEGENDARY_COPIES_MAX {
            return Some("legendary");
        }
        if k > ILIAC_COPIES_MAX {
            return Some("copies");
        }
    }
    None
}

// ── THE BOARD ──────────────────────────────────────────────────────────────────────────────────────────────────────

fn is_false(b: &bool) -> bool {
    !*b
}

/// One card of a game: in a deck, a hand, a discard or standing on the board.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Inst {
    /// Its id in this game.
    pub uid: i64,
    /// The catalog card it is.
    pub id: String,
    /// What triggers gave or took (a card on the board).
    #[serde(rename = "mod", default, skip_serializing_if = "Option::is_none")]
    pub modifier: Option<i64>,
    /// A summoned token (gone when destroyed).
    #[serde(default, skip_serializing_if = "is_false")]
    pub token: bool,
    /// Played face down to a veiled holding.
    #[serde(default, skip_serializing_if = "is_false")]
    pub down: bool,
    /// The card it was transformed into.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// Turned face up at the game's end.
    #[serde(default, skip_serializing_if = "is_false")]
    pub unveiled: bool,
}

impl Inst {
    fn plain(uid: i64, id: &str) -> Inst {
        Inst { uid, id: id.to_string(), ..Inst::default() }
    }

    /// The card it is now (`cardOf`: a transformed one is its new form).
    fn card(&self) -> &'static Card {
        card_by_id(self.form.as_deref().unwrap_or(&self.id)).expect("a game's cards are the catalog's")
    }
}

/// One holding between the players.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Holding {
    /// The location card.
    pub id: String,
    /// Each player's side, oldest first.
    pub sides: [Vec<Inst>; 2],
}

/// A committed play: a hand index to a holding.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Play {
    /// The index in the hand as it was committed.
    pub card: usize,
    /// The holding it goes to.
    pub holding: usize,
}

/// One player of a game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    /// His deck, top first.
    pub deck: Vec<Inst>,
    /// His hand.
    pub hand: Vec<Inst>,
    /// His discard.
    pub discard: Vec<Inst>,
    /// This turn's magicka.
    pub magicka: i64,
    /// Magicka given for next turn.
    pub bonus: i64,
    /// His committed plays this turn, or none yet.
    pub plays: Option<Vec<Play>>,
}

/// A game of Iliac Hand (`newGame`'s state).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    /// The turn, from 1.
    pub turn: i64,
    /// The game is over.
    pub over: bool,
    /// The next token's uid.
    pub next_uid: i64,
    /// The three holdings.
    pub holdings: Vec<Holding>,
    /// The two players.
    pub players: Vec<Player>,
    /// The deal's coin: who reveals first in a tie.
    #[serde(default)]
    pub coin: i64,
}

impl GameState {
    /// Whether a state read from loose JSON (a table's frame) can be played and viewed without a panic: three
    /// holdings and two players, every card the catalog's, every committed play inside the hand and the holdings.
    /// The JS throws on such a state; check this before handing a deserialized state to any rule here.
    pub fn well_formed(&self) -> bool {
        let known = |i: &Inst| card_by_id(&i.id).is_some() && i.form.as_deref().is_none_or(|f| card_by_id(f).is_some());
        self.holdings.len() == 3
            && self.players.len() == 2
            && self.holdings.iter().all(|h| card_by_id(&h.id).is_some() && h.sides.iter().flatten().all(known))
            && self.players.iter().all(|p| {
                p.deck.iter().chain(&p.hand).chain(&p.discard).all(known)
                    && p.plays.iter().flatten().all(|x| x.card < p.hand.len() && x.holding < 3)
            })
    }
}

type Ref = (usize, usize, usize);

fn holding_card(st: &GameState, h: usize) -> &'static Card {
    card_by_id(&st.holdings[h].id).expect("a holding is the catalog's")
}

fn holding_rule(st: &GameState, h: usize, verb: &str) -> Option<&'static Fx> {
    holding_card(st, h).fx.iter().find(|f| f.on == "ongoing" && f.verb == verb)
}

/// `src/net/iliac/iliacHand.js holdingRoomOf`: the cards one side of holding `h` stands.
pub fn holding_room_of(st: &GameState, h: usize) -> i64 {
    holding_rule(st, h, "room").and_then(|f| f.n).map_or(ILIAC_ROOM, |n| n as i64)
}

fn veiled(st: &GameState, h: usize) -> bool {
    holding_rule(st, h, "veil").is_some()
}

fn no_spells(st: &GameState, h: usize) -> bool {
    holding_rule(st, h, "nospell").is_some()
}

fn find(st: &GameState, uid: i64) -> Option<Ref> {
    for h in 0..ILIAC_HOLDINGS {
        for p in 0..2 {
            if let Some(i) = st.holdings[h].sides[p].iter().position(|x| x.uid == uid) {
                return Some((h, p, i));
            }
        }
    }
    None
}

fn inst(st: &GameState, r: Ref) -> &Inst {
    &st.holdings[r.0].sides[r.1][r.2]
}

fn inst_mut(st: &mut GameState, r: Ref) -> &mut Inst {
    &mut st.holdings[r.0].sides[r.1][r.2]
}

/// The turn's bookkeeping: the events said and the room held for plays still landing.
struct Turn {
    events: Vec<Value>,
    res: [[i64; 3]; 2],
}

fn free_room(st: &GameState, t: Option<&Turn>, p: usize, h: usize) -> i64 {
    holding_room_of(st, h) - st.holdings[h].sides[p].len() as i64 - t.map_or(0, |t| t.res[p][h])
}

fn side_refs(st: &GameState, h: usize, p: usize) -> Vec<Ref> {
    (0..st.holdings[h].sides[p].len()).map(|i| (h, p, i)).collect()
}

/// Where a record acts from: its source's owner (none for a holding), its holding, its source card.
#[derive(Clone, Copy)]
struct Ctx {
    p: Option<usize>,
    h: usize,
    uid: Option<i64>,
}

fn select(st: &GameState, ctx: Ctx, fx: &Fx, pw: Option<&BTreeMap<i64, i64>>) -> Vec<Ref> {
    if fx.to.as_deref() == Some("self") {
        return ctx.uid.and_then(|u| find(st, u)).filter(|r| !inst(st, *r).down).into_iter().collect();
    }
    let p = ctx.p.unwrap_or(0);
    let h = ctx.h;
    let all = |q: usize| (0..3).flat_map(|hh| side_refs(st, hh, q)).collect::<Vec<_>>();
    let groups: Vec<Vec<Ref>> = match fx.to.as_deref() {
        Some("here.mine") => vec![side_refs(st, h, p)],
        Some("here.theirs") => vec![side_refs(st, h, 1 - p)],
        Some("here.all") => vec![[side_refs(st, h, p), side_refs(st, h, 1 - p)].concat()],
        Some("all.mine") => vec![all(p)],
        Some("all.theirs") => vec![all(1 - p)],
        Some("here") => vec![side_refs(st, h, 0), side_refs(st, h, 1)],
        _ => vec![],
    };
    let fits = |x: &Inst| {
        if x.down {
            return false;
        }
        let c = x.card();
        fx.tag.as_ref().is_none_or(|t| c.tags.contains(t))
            && fx.cost.as_ref().is_none_or(|k| (c.cost as f64) >= k[0] && (c.cost as f64) <= k[1])
    };
    let kept: Vec<Vec<Ref>> =
        groups.into_iter().map(|g| g.into_iter().filter(|r| fits(inst(st, *r))).collect()).collect();
    let Some(pick) = fx.pick.as_deref() else {
        return kept.concat();
    };
    let pw = pw.expect("a pick reads the powers");
    let power = |r: &Ref| pw.get(&inst(st, *r).uid).copied().unwrap_or(0);
    kept.into_iter()
        .filter(|g| !g.is_empty())
        .map(|g| {
            let mut best = g[0];
            for r in &g {
                let better = if pick == "weakest" { power(r) < power(&best) } else { power(r) > power(&best) };
                if better {
                    best = *r;
                }
            }
            best
        })
        .collect()
}

/// `src/net/iliac/iliacHand.js powers`: every card's power now, by uid.
pub fn powers(st: &GameState) -> BTreeMap<i64, i64> {
    let mut pw = BTreeMap::new();
    for hd in &st.holdings {
        for side in &hd.sides {
            for x in side {
                pw.insert(x.uid, x.card().power + x.modifier.unwrap_or(0));
            }
        }
    }
    let apply = |pw: &mut BTreeMap<i64, i64>, ctx: Ctx, fx: &Fx| {
        if fx.on != "ongoing" || (fx.verb != "buff" && fx.verb != "weaken") {
            return;
        }
        let n = fx.n.unwrap_or(f64::NAN) as i64;
        for r in select(st, ctx, fx, None) {
            *pw.entry(inst(st, r).uid).or_insert(0) += if fx.verb == "buff" { n } else { -n };
        }
    };
    for (h, hd) in st.holdings.iter().enumerate() {
        for (p, side) in hd.sides.iter().enumerate() {
            for x in side {
                if !x.down && !x.unveiled {
                    for fx in &x.card().fx {
                        apply(&mut pw, Ctx { p: Some(p), h, uid: Some(x.uid) }, fx);
                    }
                }
            }
        }
    }
    for h in 0..ILIAC_HOLDINGS {
        for fx in &holding_card(st, h).fx {
            apply(&mut pw, Ctx { p: None, h, uid: None }, fx);
        }
    }
    for v in pw.values_mut() {
        *v = (*v).max(0);
    }
    pw
}

/// `src/net/iliac/iliacHand.js costOf`: what `card` costs player `p` at holding `h`, its discounts taken, never below 0.
pub fn cost_of(st: &GameState, p: usize, card: &Card, h: usize) -> i64 {
    let mut off = 0.0;
    let disc = |fx: &Fx| fx.on == "ongoing" && fx.verb == "discount" && fx.kind.as_deref() == Some(card.kind.as_str());
    for fx in &holding_card(st, h).fx {
        if disc(fx) {
            off += fx.n.unwrap_or(f64::NAN);
        }
    }
    for hd in &st.holdings {
        for x in &hd.sides[p] {
            if x.down {
                continue;
            }
            for fx in &x.card().fx {
                if disc(fx) {
                    off += fx.n.unwrap_or(f64::NAN);
                }
            }
        }
    }
    (card.cost as f64 - off).max(0.0) as i64
}

fn side_power(st: &GameState, pw: &BTreeMap<i64, i64>, h: usize, p: usize, seen: impl Fn(&Inst) -> bool) -> i64 {
    st.holdings[h].sides[p].iter().map(|x| if seen(x) { pw.get(&x.uid).copied().unwrap_or(0) } else { 0 }).sum()
}

/// `src/net/iliac/iliacHand.js revealOrder`: `[first, second]` this turn.
pub fn reveal_order(st: &GameState) -> [usize; 2] {
    let pw = powers(st);
    let total: Vec<i64> = (0..2).map(|p| (0..3).map(|h| side_power(st, &pw, h, p, |x| !x.down)).sum()).collect();
    if total[0] != total[1] {
        return if total[1] > total[0] { [1, 0] } else { [0, 1] };
    }
    let first = (st.coin + st.turn - 1).rem_euclid(2) as usize;
    [first, 1 - first]
}

// ── THE GAME ───────────────────────────────────────────────────────────────────────────────────────────────────────

fn draw_cards(st: &mut GameState, p: usize, n: i64) -> i64 {
    let pl = &mut st.players[p];
    let mut k = 0;
    while k < n && !pl.deck.is_empty() && pl.hand.len() < ILIAC_HAND_MAX {
        let c = pl.deck.remove(0);
        pl.hand.push(c);
        k += 1;
    }
    k
}

// shortcut: private copy of src/net/dice.js:drawBelow (dfo-arena holds another), dedupe at merge.
/// `src/net/dice.js drawBelow`: an unbiased draw in `0..m` off a 32-bit source.
pub fn draw_below(m: usize, rand32: &mut dyn FnMut() -> Option<u32>) -> Option<usize> {
    let m = m as u64;
    let limit = (1u64 << 32) - ((1u64 << 32) % m);
    loop {
        let x = u64::from(rand32()?);
        if x < limit {
            return Some((x % m) as usize);
        }
    }
}

// shortcut: private copy of src/net/card/cardLaw.js:shuffleDeck, dedupe at merge.
/// `src/net/card/cardLaw.js shuffleDeck`: a Fisher-Yates copy, from the top down.
pub fn shuffle<T: Clone>(rand32: &mut dyn FnMut() -> Option<u32>, deck: &[T]) -> Option<Vec<T>> {
    let mut d = deck.to_vec();
    for i in (1..d.len()).rev() {
        let j = draw_below(i + 1, rand32)?;
        d.swap(i, j);
    }
    Some(d)
}

/// `src/net/iliac/iliacHand.js newGame`: a new game off `source` (uniform 32-bit integers, as JS numbers), or `None` for one the law
/// refuses. `locations`, when given, names the three holdings.
pub fn new_game(decks: &Value, source: &mut dyn FnMut() -> f64, locations: Option<&Value>) -> Option<GameState> {
    let decks = decks.as_array().filter(|d| d.len() == 2)?;
    let mut draws = 0u32;
    let mut rand32 = || {
        let v = source();
        draws += 1;
        (crate::js::is_integer(v) && (0.0..=4_294_967_295.0).contains(&v) && draws <= ILIAC_RAND_DRAWS_MAX)
            .then_some(v as u32)
    };
    deal(decks, &mut rand32, locations)
}

fn deal(decks: &[Value], rand32: &mut dyn FnMut() -> Option<u32>, locations: Option<&Value>) -> Option<GameState> {
    if decks.iter().any(|d| deck_valid(d).is_some()) {
        return None;
    }
    let held: Vec<String> = if let Some(locs) = locations {
        let ids: Vec<&str> = iliac_locations().iter().map(|c| c.id.as_str()).collect();
        let a = locs.as_array().filter(|a| a.len() == ILIAC_HOLDINGS)?;
        let names: Vec<&str> = a.iter().map(|x| x.as_str().filter(|s| ids.contains(s))).collect::<Option<_>>()?;
        if names.iter().enumerate().any(|(i, n)| names[..i].contains(n)) {
            return None;
        }
        names.into_iter().map(str::to_string).collect()
    } else {
        let mut pool: Vec<String> = iliac_locations().iter().map(|c| c.id.clone()).collect();
        let mut held = Vec::new();
        for _ in 0..ILIAC_HOLDINGS {
            let i = draw_below(pool.len(), rand32)?;
            held.push(pool.remove(i));
        }
        held
    };
    let mut players = Vec::new();
    for (p, d) in decks.iter().enumerate() {
        let d: Vec<&str> = d.as_array()?.iter().filter_map(Value::as_str).collect();
        let order = shuffle(rand32, &(0..d.len()).collect::<Vec<_>>())?;
        let deck =
            order.iter().enumerate().map(|(k, &i)| Inst::plain((p * ILIAC_DECK_SIZE + k) as i64, d[i])).collect();
        players.push(Player { deck, hand: vec![], discard: vec![], magicka: 1, bonus: 0, plays: None });
    }
    let mut st = GameState {
        turn: 1,
        over: false,
        next_uid: 2 * ILIAC_DECK_SIZE as i64,
        holdings: held.into_iter().map(|id| Holding { id, sides: [vec![], vec![]] }).collect(),
        players,
        coin: 0,
    };
    st.coin = draw_below(2, rand32)? as i64;
    for p in 0..2 {
        draw_cards(&mut st, p, ILIAC_HAND_START as i64);
    }
    Some(st)
}

/// A play's index or holding as JS reads it (`Number.isInteger`): its value, which may be negative.
fn int_field(x: &Value, k: &str) -> Option<f64> {
    int_of(x.get(k))
}

/// `src/net/iliac/iliacHand.js playsRefusal`: why `player` may not commit `plays` now, or `None`.
pub fn plays_refusal(st: Option<&GameState>, player: f64, plays: &Value) -> Option<&'static str> {
    let st = match st {
        Some(s) if !s.over => s,
        _ => return Some("over"),
    };
    if player != 0.0 && player != 1.0 {
        return Some("player");
    }
    let p = player as usize;
    let pl = &st.players[p];
    if pl.plays.is_some() {
        return Some("committed");
    }
    let Some(plays) = plays.as_array().filter(|a| a.len() <= ILIAC_HAND_MAX) else {
        return Some("shape");
    };
    let mut seen: Vec<usize> = Vec::new();
    let mut units = [0i64; 3];
    let mut spend = 0;
    for x in plays {
        if !x.is_object() {
            return Some("shape");
        }
        let (Some(card), Some(holding)) = (int_field(x, "card"), int_field(x, "holding")) else {
            return Some("shape");
        };
        if card < 0.0 || card >= pl.hand.len() as f64 || seen.contains(&(card as usize)) {
            return Some("hand");
        }
        if holding < 0.0 || holding >= ILIAC_HOLDINGS as f64 {
            return Some("holding");
        }
        let (card, holding) = (card as usize, holding as usize);
        seen.push(card);
        let c = card_by_id(&pl.hand[card].id).expect("a hand's cards are the catalog's");
        if c.kind == "spell" {
            if no_spells(st, holding) {
                return Some("spell");
            }
        } else {
            units[holding] += 1;
        }
        spend += cost_of(st, p, c, holding);
    }
    if spend > pl.magicka {
        return Some("magicka");
    }
    (0..ILIAC_HOLDINGS).any(|h| units[h] > free_room(st, None, p, h)).then_some("room")
}

/// `src/net/iliac/iliacHand.js legalPlays`: every single play `player` could commit alone this turn.
pub fn legal_plays(st: &GameState, player: usize) -> Vec<Play> {
    if plays_refusal(Some(st), player as f64, &json!([])).is_some() {
        return vec![];
    }
    let mut out = Vec::new();
    for card in 0..st.players[player].hand.len() {
        for holding in 0..ILIAC_HOLDINGS {
            if plays_refusal(Some(st), player as f64, &json!([{ "card": card, "holding": holding }])).is_none() {
                out.push(Play { card, holding });
            }
        }
    }
    out
}

/// `legalPlays` as JSON.
pub fn plays_json(plays: &[Play]) -> Value {
    serde_json::to_value(plays).unwrap_or(Value::Null)
}

/// `src/net/iliac/iliacHand.js commit`: `player` commits his plays, hidden; `None`, or the refusal word (nothing changes).
pub fn commit(st: &mut GameState, player: f64, plays: &Value) -> Option<&'static str> {
    if let Some(no) = plays_refusal(Some(st), player, plays) {
        return Some(no);
    }
    let list = plays.as_array().map_or_else(Vec::new, |a| {
        a.iter()
            .map(|x| Play {
                card: int_field(x, "card").unwrap_or(0.0) as usize,
                holding: int_field(x, "holding").unwrap_or(0.0) as usize,
            })
            .collect()
    });
    st.players[player as usize].plays = Some(list);
    None
}

/// `commit` with typed plays.
pub fn commit_plays(st: &mut GameState, player: usize, plays: &[Play]) -> Option<&'static str> {
    commit(st, player as f64, &plays_json(plays))
}

fn remove_from_board(st: &mut GameState, r: Ref) {
    let x = st.holdings[r.0].sides[r.1].remove(r.2);
    if !x.token {
        st.players[r.1].discard.push(Inst::plain(x.uid, &x.id));
    }
}

fn act(st: &mut GameState, t: &mut Turn, ctx: Ctx, fx: &Fx, src: &Value) {
    let n = fx.n_or_1() as i64;
    let owner = ctx.p.unwrap_or(0);
    match fx.verb.as_str() {
        "buff" | "weaken" => {
            let pw = powers(st);
            for r in select(st, ctx, fx, fx.pick.as_ref().map(|_| &pw)) {
                let uid = inst(st, r).uid;
                let before = inst(st, r).modifier.unwrap_or(0);
                let take = if fx.verb == "weaken" { n.min(pw.get(&uid).copied().unwrap_or(0).max(0)) } else { n };
                if take == 0 {
                    continue;
                }
                inst_mut(st, r).modifier = Some(if fx.verb == "buff" { before + n } else { before - take });
                t.events.push(json!({ "t": fx.verb, "uid": uid, "n": take, "src": src }));
            }
        }
        "destroy" => {
            let pw = fx.pick.as_ref().map(|_| powers(st));
            let uids: Vec<i64> = select(st, ctx, fx, pw.as_ref()).iter().map(|r| inst(st, *r).uid).collect();
            for uid in uids {
                let Some(r) = find(st, uid) else { continue };
                let id = inst(st, r).id.clone();
                remove_from_board(st, r);
                t.events.push(json!({ "t": "destroy", "uid": uid, "id": id, "p": r.1, "holding": r.0, "src": src }));
            }
        }
        "move" => {
            let pw = fx.pick.as_ref().map(|_| powers(st));
            let uids: Vec<i64> = select(st, ctx, fx, pw.as_ref()).iter().map(|r| inst(st, *r).uid).collect();
            for uid in uids {
                let Some(r) = find(st, uid) else { continue };
                let to = (1..ILIAC_HOLDINGS)
                    .map(|k| (r.0 + k) % ILIAC_HOLDINGS)
                    .find(|&h| free_room(st, Some(&*t), r.1, h) > 0);
                let Some(to) = to else { continue };
                let x = st.holdings[r.0].sides[r.1].remove(r.2);
                st.holdings[to].sides[r.1].push(x);
                t.events.push(json!({ "t": "move", "uid": uid, "from": r.0, "to": to, "src": src }));
            }
        }
        "transform" => {
            let pw = fx.pick.as_ref().map(|_| powers(st));
            for r in select(st, ctx, fx, pw.as_ref()) {
                let x = inst_mut(st, r);
                x.form = fx.card.clone();
                x.modifier = Some(0);
                let uid = x.uid;
                t.events.push(json!({ "t": "transform", "uid": uid, "id": fx.card, "src": src }));
            }
        }
        "summon" => {
            let mut k = 0;
            while k < n && free_room(st, Some(&*t), owner, ctx.h) > 0 {
                let uid = st.next_uid;
                st.next_uid += 1;
                let id = fx.card.clone().unwrap_or_default();
                st.holdings[ctx.h].sides[owner].push(Inst {
                    uid,
                    id: id.clone(),
                    modifier: Some(0),
                    token: true,
                    ..Inst::default()
                });
                t.events.push(json!({ "t": "summon", "p": owner, "uid": uid, "id": id, "holding": ctx.h, "src": src }));
                k += 1;
            }
        }
        "draw" => {
            let k = draw_cards(st, owner, n);
            t.events.push(json!({ "t": "draw", "p": owner, "n": k, "src": src }));
        }
        "magicka" => {
            st.players[owner].bonus += n;
            t.events.push(json!({ "t": "magicka", "p": owner, "n": n, "src": src }));
        }
        _ => {}
    }
}

fn holding_reveal(st: &mut GameState, t: &mut Turn, p: usize, h: usize) {
    for fx in &holding_card(st, h).fx {
        if fx.on == "reveal" {
            act(st, t, Ctx { p: Some(p), h, uid: None }, fx, &json!({ "holding": h }));
        }
    }
}

fn resolve_play(st: &mut GameState, t: &mut Turn, p: usize, x: Inst, h: usize) {
    let card = card_by_id(&x.id).expect("a hand's cards are the catalog's");
    if card.kind == "spell" {
        t.events.push(json!({ "t": "play", "p": p, "uid": x.uid, "id": x.id, "holding": h, "kind": card.kind }));
        for fx in &card.fx {
            if fx.on == "reveal" {
                act(st, t, Ctx { p: Some(p), h, uid: None }, fx, &json!({ "uid": x.uid }));
            }
        }
        holding_reveal(st, t, p, h);
        t.events.push(json!({ "t": "spent", "p": p, "uid": x.uid, "id": x.id }));
        st.players[p].discard.push(x);
        return;
    }
    t.res[p][h] -= 1;
    if free_room(st, Some(&*t), p, h) <= 0 {
        t.events.push(json!({ "t": "fizzle", "p": p, "uid": x.uid, "holding": h }));
        st.players[p].hand.push(x);
        return;
    }
    let down = veiled(st, h);
    let b = Inst { uid: x.uid, id: x.id.clone(), modifier: Some(0), down, ..Inst::default() };
    st.holdings[h].sides[p].push(b);
    if down {
        t.events.push(json!({ "t": "play", "p": p, "uid": x.uid, "holding": h, "down": true }));
        return;
    }
    t.events.push(json!({ "t": "play", "p": p, "uid": x.uid, "id": x.id, "holding": h, "kind": card.kind }));
    for fx in &card.fx {
        if fx.on == "reveal" {
            act(st, t, Ctx { p: Some(p), h, uid: Some(x.uid) }, fx, &json!({ "uid": x.uid }));
        }
    }
    holding_reveal(st, t, p, h);
}

/// `src/net/iliac/iliacHand.js reveal`: once both players have committed, the turn resolves. Answers the events in order (none
/// while a player has yet to commit).
pub fn reveal(st: &mut GameState) -> Vec<Value> {
    if st.over || st.players[0].plays.is_none() || st.players[1].plays.is_none() {
        return vec![];
    }
    let order = reveal_order(st);
    let mut t = Turn { events: vec![json!({ "t": "order", "first": order[0], "turn": st.turn })], res: [[0; 3]; 2] };
    let mut landing: Vec<Vec<(Inst, usize)>> = Vec::new();
    for p in 0..2 {
        let pl = &mut st.players[p];
        let plays = pl.plays.clone().unwrap_or_default();
        let list: Vec<(Inst, usize)> = plays.iter().map(|x| (pl.hand[x.card].clone(), x.holding)).collect();
        let played: Vec<usize> = plays.iter().map(|x| x.card).collect();
        pl.hand = pl.hand.iter().enumerate().filter(|(i, _)| !played.contains(i)).map(|(_, c)| c.clone()).collect();
        for (x, h) in &list {
            if card_by_id(&x.id).is_some_and(|c| c.kind != "spell") {
                t.res[p][*h] += 1;
            }
        }
        landing.push(list);
    }
    for p in order {
        for (x, h) in std::mem::take(&mut landing[p]) {
            resolve_play(st, &mut t, p, x, h);
        }
    }
    let mut uids = Vec::new();
    for h in 0..ILIAC_HOLDINGS {
        for p in order {
            uids.extend(st.holdings[h].sides[p].iter().map(|x| x.uid));
        }
    }
    for uid in uids {
        let Some(at) = find(st, uid) else { continue };
        if inst(st, at).down {
            continue;
        }
        let fxs = inst(st, at).card().fx.clone();
        for fx in fxs.iter().filter(|f| f.on == "end") {
            let Some(r) = find(st, uid) else { break };
            act(st, &mut t, Ctx { p: Some(r.1), h: r.0, uid: Some(uid) }, fx, &json!({ "uid": uid }));
        }
    }
    for h in 0..ILIAC_HOLDINGS {
        for fx in &holding_card(st, h).fx {
            if fx.on == "end" {
                act(st, &mut t, Ctx { p: None, h, uid: None }, fx, &json!({ "holding": h }));
            }
        }
    }
    for pl in &mut st.players {
        pl.plays = None;
    }
    if st.turn >= ILIAC_TURNS {
        let mut cards = Vec::new();
        for (h, hd) in st.holdings.iter_mut().enumerate() {
            for (p, side) in hd.sides.iter_mut().enumerate() {
                for x in side.iter_mut().filter(|x| x.down) {
                    x.down = false;
                    x.unveiled = true;
                    cards.push(json!({ "uid": x.uid, "id": x.id, "p": p, "holding": h }));
                }
            }
        }
        if !cards.is_empty() {
            t.events.push(json!({ "t": "unveil", "cards": cards }));
        }
        st.over = true;
        t.events.push(json!({ "t": "over", "result": result(st) }));
        return t.events;
    }
    st.turn += 1;
    for pl in &mut st.players {
        pl.magicka = ILIAC_MAGICKA_MAX.min(st.turn + pl.bonus);
        pl.bonus = 0;
    }
    t.events.push(json!({ "t": "turn", "turn": st.turn, "magicka": [st.players[0].magicka, st.players[1].magicka] }));
    for p in order {
        let n = draw_cards(st, p, 1);
        t.events.push(json!({ "t": "drew", "p": p, "n": n }));
    }
    t.events
}

/// A game's result (`src/net/iliac/iliacHand.js result`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameResult {
    /// The winning seat, or a draw.
    pub winner: Option<usize>,
    /// Who holds each holding (none on a tie).
    pub held: Vec<Option<usize>>,
    /// Each player's power at each holding.
    pub power: Vec<Vec<i64>>,
    /// Each player's total power.
    pub total: Vec<i64>,
    /// `holdings`, `power` or `draw`.
    pub by: String,
}

/// `src/net/iliac/iliacHand.js result`: the game's result, or `None` while it is played.
pub fn game_result(st: &GameState) -> Option<GameResult> {
    if !st.over {
        return None;
    }
    let pw = powers(st);
    let power: Vec<Vec<i64>> = (0..2).map(|p| (0..3).map(|h| side_power(st, &pw, h, p, |_| true)).collect()).collect();
    let held: Vec<Option<usize>> = (0..3)
        .map(|h| match power[0][h].cmp(&power[1][h]) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            std::cmp::Ordering::Equal => None,
        })
        .collect();
    let total: Vec<i64> = power.iter().map(|r| r.iter().sum()).collect();
    let count = |p: usize| held.iter().filter(|x| **x == Some(p)).count();
    let (winner, by) = if count(0) >= 2 {
        (Some(0), "holdings")
    } else if count(1) >= 2 {
        (Some(1), "holdings")
    } else if total[0] != total[1] {
        (Some(if total[0] > total[1] { 0 } else { 1 }), "power")
    } else {
        (None, "draw")
    };
    Some(GameResult { winner, held, power, total, by: by.into() })
}

/// `result` as JSON (`null` while the game is played).
pub fn result(st: &GameState) -> Value {
    game_result(st).map_or(Value::Null, |r| serde_json::to_value(r).unwrap_or(Value::Null))
}

/// Each holding's power for each side as `viewer` sees it (`iliacView`'s `power`).
pub fn view_powers(st: &GameState, pw: &BTreeMap<i64, i64>, viewer: f64) -> Vec<[i64; 2]> {
    (0..ILIAC_HOLDINGS)
        .map(|h| {
            let f = |p: usize| side_power(st, pw, h, p, |x| !x.down || p as f64 == viewer);
            [f(0), f(1)]
        })
        .collect()
}

/// `src/net/iliac/iliacHand.js iliacView`: the game as `viewer` (0, 1; -1 a spectator) may see it.
pub fn iliac_view(st: &GameState, viewer: f64) -> Value {
    let pw = powers(st);
    let vp = view_powers(st, &pw, viewer);
    let card_view = |x: &Inst, p: usize| {
        if !x.down || p as f64 == viewer {
            let mut m = Map::new();
            m.insert("uid".into(), json!(x.uid));
            m.insert("id".into(), json!(x.id));
            m.insert("power".into(), pw.get(&x.uid).map_or(Value::Null, |v| json!(v)));
            m.insert("mod".into(), json!(x.modifier.unwrap_or(0)));
            if let Some(f) = &x.form {
                m.insert("form".into(), json!(f));
            }
            if x.token {
                m.insert("token".into(), json!(true));
            }
            if x.down {
                m.insert("down".into(), json!(true));
            }
            Value::Object(m)
        } else {
            json!({ "uid": x.uid, "down": true })
        }
    };
    let holdings: Vec<Value> = st
        .holdings
        .iter()
        .enumerate()
        .map(|(h, hd)| {
            json!({
                "id": hd.id,
                "room": holding_room_of(st, h),
                "sides": hd.sides.iter().enumerate().map(|(p, s)| s.iter().map(|x| card_view(x, p)).collect::<Vec<_>>()).collect::<Vec<_>>(),
                "power": vp[h],
            })
        })
        .collect();
    let plain = |c: &Inst| json!({ "uid": c.uid, "id": c.id });
    let players: Vec<Value> = st
        .players
        .iter()
        .enumerate()
        .map(|(p, pl)| {
            let mut m = Map::new();
            m.insert("handCount".into(), json!(pl.hand.len()));
            m.insert("deckCount".into(), json!(pl.deck.len()));
            m.insert("magicka".into(), json!(pl.magicka));
            m.insert("bonus".into(), json!(pl.bonus));
            m.insert("committed".into(), json!(pl.plays.is_some()));
            m.insert("discard".into(), Value::Array(pl.discard.iter().map(plain).collect()));
            if p as f64 == viewer {
                m.insert("hand".into(), Value::Array(pl.hand.iter().map(plain).collect()));
                m.insert("plays".into(), pl.plays.as_ref().map_or(Value::Null, |x| plays_json(x)));
            }
            Value::Object(m)
        })
        .collect();
    json!({
        "viewer": viewer_json(viewer),
        "turn": st.turn,
        "turns": ILIAC_TURNS,
        "over": st.over,
        "holdings": holdings,
        "players": players,
        "result": result(st),
    })
}

fn viewer_json(v: f64) -> Value {
    crate::js::num(v)
}

/// `powers` as JSON: `{uid: power}`.
pub fn powers_json(st: &GameState) -> Value {
    Value::Object(powers(st).into_iter().map(|(k, v)| (k.to_string(), json!(v))).collect())
}
