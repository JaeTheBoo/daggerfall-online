//! The tavern's regulars at Iliac Hand (`src/systems/iliac/iliacPatrons.js`): a regular's deck, built from the starter
//! deck by his temper and the tavern's grade off his own seed, and his play, found by trying each play on a copy of the
//! game and judging the board as his seat sees it.
//!
//! CLIENT-DECIDES: the regulars play offline on the device (`src/systems/iliac/iliacPatrons.js:242` patronPlays) and the card a beaten
//! one pays is drawn here (`src/systems/iliac/iliacPatrons.js:269` forfeitCard); a server would have to run the evening to own them.

use serde_json::Value;

use super::cards::{card_by_id, iliac_cards, starter_deck, tier_rank, Card};
use super::hand::{
    commit_plays, deck_valid, iliac_view, legal_plays, plays_json, plays_refusal, powers, reveal, view_powers,
    GameState, Play, ILIAC_COPIES_MAX, ILIAC_LEGENDARY_COPIES_MAX, ILIAC_TURNS,
};
use super::tanh::tanh;
use crate::js::{imul, round, to_number};

/// `src/systems/iliac/iliacPatrons.js ILIAC_GRADE_BANDS`.
pub const ILIAC_GRADE_BANDS: [f64; 2] = [7.0, 13.0];
/// `src/systems/iliac/iliacPatrons.js GRADE_SLIP`.
pub const GRADE_SLIP: [f64; 3] = [0.25, 0.1, 0.0];
/// `src/systems/iliac/iliacPatrons.js GRADE_SWAPS`.
pub const GRADE_SWAPS: [usize; 3] = [6, 3, 2];
/// `src/systems/iliac/iliacPatrons.js ILIAC_THINK_TRIALS`.
pub const ILIAC_THINK_TRIALS: usize = 64;
/// `src/systems/iliac/iliacPatrons.js ILIAC_TEMPER_NAMES` (Hold'em's names: `TEMPERS_AGREE`).
pub const ILIAC_TEMPER_NAMES: [&str; 3] = ["tight", "loose", "bluffer"];
/// `src/systems/iliac/iliacPatrons.js TEMPERS_AGREE`.
pub const TEMPERS_AGREE: bool = true;

/// `src/systems/iliac/iliacPatrons.js GRADE_TIERS`: the tiers a grade's decks are drawn from and the most of each.
pub const GRADE_TIERS: [&[(&str, usize)]; 3] = [
    &[("common", 30), ("magic", 30)],
    &[("common", 30), ("magic", 30), ("rare", 3)],
    &[("common", 30), ("magic", 30), ("rare", 4), ("legendary", 2), ("aetheric", 1)],
];

fn cap(grade: usize, tier: &str) -> Option<usize> {
    GRADE_TIERS[grade].iter().find(|x| x.0 == tier).map(|x| x.1)
}

/// One temper's deck and play (`src/systems/iliac/iliacPatrons.js ILIAC_TEMPERS`).
#[derive(Debug)]
pub struct Temper {
    /// The tags he builds round.
    pub tags: &'static [&'static str],
    /// The spells he favours.
    pub spells: &'static [&'static str],
    /// How close a holding's margin is weighed.
    pub scale: f64,
    /// His liking for power on the board.
    pub greed: f64,
    /// The turns he holds his hand to one play.
    pub hold: i64,
    /// His liking for a veiled holding.
    pub veil: f64,
}

/// `src/systems/iliac/iliacPatrons.js ILIAC_TEMPERS`, by name (`tight` for one it does not know).
pub fn temper_of(name: &str) -> &'static Temper {
    static TIGHT: Temper = Temper {
        tags: &["knight", "temple", "priest", "guild", "noble"],
        spells: &["heal", "recall", "turn-undead", "banish-daedra"],
        scale: 3.0,
        greed: 0.0,
        hold: 0,
        veil: 0.0,
    };
    static LOOSE: Temper = Temper {
        tags: &["beast", "orc", "giant", "were", "warrior", "centaur", "sea"],
        spells: &["fireball", "shock", "frostbite"],
        scale: 5.0,
        greed: 0.04,
        hold: 0,
        veil: 0.0,
    };
    static BLUFFER: Temper = Temper {
        tags: &["undead", "vampire", "daedra", "thief", "assassin", "atronach", "fey"],
        spells: &["animate-dead", "shock", "recall"],
        scale: 3.0,
        greed: 0.01,
        hold: 2,
        veil: 0.35,
    };
    match name {
        "loose" => &LOOSE,
        "bluffer" => &BLUFFER,
        _ => &TIGHT,
    }
}

/// `src/systems/iliac/iliacPatrons.js TEMPER_UPGRADES`.
pub fn temper_upgrades(name: &str) -> &'static [&'static str] {
    match name {
        "loose" => &["hircine", "werewolf", "orc-shaman", "dragonling"],
        "bluffer" => &["mehrunes-dagon", "daedroth", "daedra-seducer", "wraith"],
        _ => &["azura", "knight-of-the-flame", "king-gothryd"],
    }
}

// shortcut: private copy of src/systems/bossCards.js:BOSS_CARD_IDS and src/net/festivalLaw.js:FESTIVAL_CARD_IDS (dfo-trades
// festival holds the latter), dedupe at merge.
const BOSS_IDS: [&str; 22] = [
    "valkynaz-ruhn",
    "sethrakul",
    "brass-remnant",
    "eg-grath",
    "eg-spellmaster",
    "eg-armsmaster",
    "eg-ilthys",
    "eg-cairnkeeper",
    "eg-twins",
    "eg-morvayn",
    "eg-dusk",
    "eg-stalker",
    "eg-seyth",
    "eg-colossus",
    "eg-wyrm",
    "eg-garoth",
    "warlock",
    "thaumaturge",
    "glenmoril-witch",
    "demonologist",
    "tales-and-tallows",
    "spectre-of-lysandus",
];

/// `src/systems/iliac/iliacPatrons.js iliacGrade`: the tavern's grade by its building's quality (0 a village, 1 a town, 2 a city).
pub fn iliac_grade(quality: &Value) -> u8 {
    let n = to_number(Some(quality));
    let n = if n.is_nan() || n == 0.0 { 1.0 } else { n };
    let q = round(n).clamp(1.0, 20.0);
    if q <= ILIAC_GRADE_BANDS[0] {
        0
    } else if q <= ILIAC_GRADE_BANDS[1] {
        1
    } else {
        2
    }
}

/// `src/systems/iliac/iliacPatrons.js seededUnit`: mulberry32, a [0, 1) source off a seed.
pub fn seeded_unit(seed: f64) -> impl FnMut() -> f64 {
    let mut a = crate::js::to_uint32(seed);
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let t = a as i32;
        let t = imul(f64::from(t ^ ((t as u32) >> 15) as i32), f64::from(t | 1));
        let t = t ^ t.wrapping_add(imul(f64::from(t ^ ((t as u32) >> 7) as i32), f64::from(t | 61)));
        f64::from((t ^ ((t as u32) >> 14) as i32) as u32) / 4_294_967_296.0
    }
}

fn grade_of(grade: f64) -> usize {
    crate::js::to_int32(grade).clamp(0, 2) as usize
}

fn card(id: &str) -> &'static Card {
    card_by_id(id).expect("a regular's cards are the catalog's")
}

/// `src/systems/iliac/iliacPatrons.js patronDeck`: a regular's thirty ids, sorted; the same seed, temper and grade build the same deck.
pub fn patron_deck(seed: f64, temper: &str, grade: f64) -> Vec<String> {
    let g = grade_of(grade);
    let tp = if ILIAC_TEMPER_NAMES.contains(&temper) { temper } else { "tight" };
    let t = temper_of(tp);
    let mut u = seeded_unit(seed);
    let mut deck: Vec<String> = starter_deck().to_vec();
    let mut fixed: Vec<usize> = Vec::new();
    let mut count: Vec<(String, i64)> = Vec::new();
    let mut tiers: Vec<(String, i64)> = Vec::new();
    fn bump(v: &mut Vec<(String, i64)>, k: &str, d: i64) {
        match v.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1 += d,
            None => v.push((k.to_string(), d)),
        }
    }
    fn get(v: &[(String, i64)], k: &str) -> i64 {
        v.iter().find(|x| x.0 == k).map_or(0, |x| x.1)
    }
    for id in &deck {
        bump(&mut count, id, 1);
        bump(&mut tiers, &card(id).tier, 1);
    }
    let room = |count: &[(String, i64)], tiers: &[(String, i64)], c: &Card| {
        let most =
            if tier_rank(&c.tier) >= tier_rank("legendary") { ILIAC_LEGENDARY_COPIES_MAX } else { ILIAC_COPIES_MAX };
        get(count, &c.id) < most as i64 && get(tiers, &c.tier) < cap(g, &c.tier).unwrap_or(0) as i64
    };
    let swap = |deck: &mut Vec<String>,
                fixed: &mut Vec<usize>,
                count: &mut Vec<(String, i64)>,
                tiers: &mut Vec<(String, i64)>,
                at: usize,
                id: &str| {
        let was = deck[at].clone();
        bump(count, &was, -1);
        bump(tiers, &card(&was).tier, -1);
        bump(count, id, 1);
        bump(tiers, &card(id).tier, 1);
        deck[at] = id.to_string();
        fixed.push(at);
    };
    let ups: Vec<&str> = temper_upgrades(tp)
        .iter()
        .copied()
        .filter(|id| match g {
            2 => true,
            1 => card(id).kind != "prince",
            _ => false,
        })
        .collect();
    let ups: Vec<&str> = if g == 1 { ups.into_iter().take(2).collect() } else { ups };
    for id in ups {
        let c = card(id);
        if !room(&count, &tiers, c) {
            continue;
        }
        let mut at = None;
        let mut cost = c.cost;
        while cost >= 1 && at.is_none() {
            at = deck
                .iter()
                .enumerate()
                .position(|(i, x)| !fixed.contains(&i) && card(x).cost == cost && card(x).kind != "spell");
            cost -= 1;
        }
        if let Some(at) = at {
            swap(&mut deck, &mut fixed, &mut count, &mut tiers, at, id);
        }
    }
    let pool: Vec<&Card> = iliac_cards()
        .iter()
        .filter(|c| c.kind == "unit" || c.kind == "spell")
        .filter(|c| c.tier != "artifact" && cap(g, &c.tier).is_some() && !BOSS_IDS.contains(&c.id.as_str()))
        .collect();
    let weight = |c: &Card| {
        if c.kind == "spell" {
            if t.spells.contains(&c.id.as_str()) {
                3.0
            } else {
                0.3
            }
        } else if c.tags.iter().any(|x| t.tags.contains(&x.as_str())) {
            6.0
        } else {
            1.0
        }
    };
    let mut order: Vec<usize> = (0..deck.len()).filter(|i| !fixed.contains(i)).collect();
    for i in (1..order.len()).rev() {
        let j = (u() * (i + 1) as f64).floor() as usize;
        order.swap(i, j);
    }
    for &at in order.iter().take(GRADE_SWAPS[g]) {
        let was = card(&deck[at]);
        let open: Vec<&Card> = pool
            .iter()
            .copied()
            .filter(|c| {
                c.cost == was.cost
                    && c.id != was.id
                    && room(&count, &tiers, c)
                    && (c.kind == "spell") == (was.kind == "spell")
            })
            .collect();
        if open.is_empty() {
            continue;
        }
        let w: Vec<f64> = open.iter().map(|c| weight(c)).collect();
        let mut r = u() * w.iter().fold(0.0, |a, b| a + b);
        let mut k = 0;
        while k < open.len() - 1 && r >= w[k] {
            r -= w[k];
            k += 1;
        }
        let id = open[k].id.clone();
        swap(&mut deck, &mut fixed, &mut count, &mut tiers, at, &id);
    }
    deck.sort();
    deck
}

/// `src/systems/iliac/iliacPatrons.js boardScore` on a view's numbers: each holding's `[p0, p1]` power as seat `p` sees it, whether the
/// game is over, and its turn.
pub fn board_score(power: &[[i64; 2]], over: bool, turn: i64, p: usize, t: &Temper) -> f64 {
    let (mut s, mut held, mut mine) = (0.0, 0, 0.0);
    for hd in power {
        let m = (hd[p] - hd[1 - p]) as f64;
        s += tanh(m / t.scale);
        if m > 0.0 {
            held += 1;
        }
        mine += hd[p] as f64;
    }
    s += t.greed * mine;
    if over || turn > ILIAC_TURNS {
        s += if held >= 2 { 4.0 } else { 0.0 };
    }
    s
}

/// `boardScore` on an `iliacView` value.
pub fn board_score_view(view: &Value, p: usize, t: &Temper) -> f64 {
    let power: Vec<[i64; 2]> = view["holdings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|h| [h["power"][0].as_i64().unwrap_or(0), h["power"][1].as_i64().unwrap_or(0)])
        .collect();
    let over = crate::js::truthy(view.get("over"));
    board_score(&power, over, view["turn"].as_i64().unwrap_or(0), p, t)
}

fn veils(st: &GameState, h: usize) -> bool {
    card_by_id(&st.holdings[h].id).is_some_and(|c| c.fx.iter().any(|f| f.on == "ongoing" && f.verb == "veil"))
}

fn trial(st: &GameState, p: usize, plays: &[Play], t: &Temper) -> f64 {
    let mut copy = st.clone();
    copy.players[1 - p].plays = None;
    if commit_plays(&mut copy, p, plays).is_some() || commit_plays(&mut copy, 1 - p, &[]).is_some() {
        return f64::NEG_INFINITY;
    }
    reveal(&mut copy);
    let veiled: Vec<i64> =
        st.holdings.iter().flat_map(|hd| hd.sides[1 - p].iter().filter(|x| x.down).map(|x| x.uid)).collect();
    for hd in &mut copy.holdings {
        for x in &mut hd.sides[1 - p] {
            if veiled.contains(&x.uid) {
                x.down = true;
            }
        }
    }
    let pw = powers(&copy);
    let mut s = board_score(&view_powers(&copy, &pw, p as f64), copy.over, copy.turn, p, t);
    for x in plays {
        if t.veil != 0.0 && x.holding < st.holdings.len() && x.holding < copy.holdings.len() {
            s += if veils(st, x.holding) { t.veil } else { 0.0 };
        }
    }
    s
}

/// `src/systems/iliac/iliacPatrons.js patronPlays`: a regular's plays for this turn, a play at a time; `unit` is the table's [0, 1)
/// source, drawn only for a slip.
pub fn patron_plays(st: &GameState, p: usize, temper: &str, grade: f64, unit: &mut dyn FnMut() -> f64) -> Vec<Play> {
    let t = temper_of(temper);
    let slip = GRADE_SLIP[grade_of(grade)];
    let most = if t.hold != 0 && st.turn <= t.hold { 1 } else { usize::MAX };
    let mut chosen: Vec<Play> = Vec::new();
    let mut best = trial(st, p, &[], t);
    let mut trials = 1;
    while chosen.len() < most && trials < ILIAC_THINK_TRIALS {
        let used: Vec<usize> = chosen.iter().map(|x| x.card).collect();
        let mut options: Vec<(Vec<Play>, f64)> = Vec::new();
        for one in legal_plays(st, p) {
            if used.contains(&one.card) {
                continue;
            }
            let mut next = chosen.clone();
            next.push(one);
            if plays_refusal(Some(st), p as f64, &plays_json(&next)).is_some() {
                continue;
            }
            trials += 1;
            if trials > ILIAC_THINK_TRIALS {
                break;
            }
            let score = trial(st, p, &next, t);
            options.push((next, score));
        }
        let mut better: Vec<(Vec<Play>, f64)> = options.into_iter().filter(|o| o.1 > best + 1e-9).collect();
        dfo_js::sort_by(&mut better, |a, b| b.1 - a.1);
        if better.is_empty() {
            break;
        }
        let k = if slip > 0.0 && better.len() > 1 && unit() < slip {
            1 + (unit() * (better.len() - 1) as f64).floor() as usize
        } else {
            0
        };
        let pick = better.swap_remove(k);
        chosen = pick.0;
        best = pick.1;
    }
    chosen
}

/// `src/systems/iliac/iliacPatrons.js forfeitCard`: the card a beaten regular pays, drawn off the table's source.
pub fn forfeit_card(deck: &Value, unit: &mut dyn FnMut() -> f64) -> Value {
    match deck.as_array() {
        Some(d) if !d.is_empty() => {
            let i = (unit() * d.len() as f64).floor() as usize % d.len();
            d[i].clone()
        }
        _ => Value::Null,
    }
}

/// `src/systems/iliac/iliacPatrons.js patronDeckSound`: the rules' law, and no tier past the grade's.
pub fn patron_deck_sound(deck: &Value, grade: f64) -> bool {
    if deck_valid(deck).is_some() {
        return false;
    }
    let g = grade_of(grade);
    let mut by: Vec<(String, usize)> = Vec::new();
    for id in deck.as_array().into_iter().flatten().filter_map(Value::as_str) {
        let t = card(id).tier.clone();
        match by.iter_mut().find(|x| x.0 == t) {
            Some(x) => x.1 += 1,
            None => by.push((t, 1)),
        }
    }
    by.iter().all(|(t, n)| cap(g, t).unwrap_or(0) >= *n)
}

/// `iliacView` at seat `p`, the view a regular judges by (kept for callers that score a view).
pub fn patron_view(st: &GameState, p: usize) -> Value {
    iliac_view(st, p as f64)
}
