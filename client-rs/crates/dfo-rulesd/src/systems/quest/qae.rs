//! `src/systems/quest/questActionsExtension.js`: Quest Actions Extension's four actions (the Foraging quests' lines) -
//! their parse, as .NET's unanchored alternation matches, and what each does: the seconds a RaiseTime raises, the
//! fatigue a ReducePlayerFatigue leaves, the count PlayerPossesses waits for, and PlayerHandsover's take (pack first,
//! then the wagon's own).
//!
//! The quest machine runs them; the host raises the time and owns the items, so `handsover` works on its lists.

use dfo_items::equip::group_number;
use dfo_travel::forage_loot::{raise_time_seconds, reduce_fatigue_by};

/// One of the four, as parsed.
#[derive(Clone, Debug, PartialEq)]
pub enum QaeAction {
    RaiseTime { hours: f64, minutes: f64, hours_to: f64, minutes_to: f64, saying_id: f64 },
    ReducePlayerFatigue { percent: f64, amount: f64 },
    PlayerPossesses { number_of_items: f64, item_class: f64, item_sub_class: f64 },
    PlayerHandsover { number_of_items: f64, item_class: f64, item_sub_class: f64 },
}

enum Tok {
    Lit(&'static str),
    Num(&'static str),
}
use Tok::{Lit, Num};

// RaiseTime.cs's pattern has THREE alternatives: a missing `|` glued its second and third lines together.
const RAISE_TIME: [&[Tok]; 3] = [
    &[Lit("raise time to "), Num("hoursTo"), Lit(":"), Num("minutesTo"), Lit(" saying "), Num("sayingID")],
    &[
        Lit("raise time to "),
        Num("hoursTo"),
        Lit(":"),
        Num("minutesTo"),
        Lit("raise time by "),
        Num("hours"),
        Lit(":"),
        Num("minutes"),
        Lit(" saying "),
        Num("sayingID"),
    ],
    &[Lit("raise time by "), Num("hours"), Lit(":"), Num("minutes")],
];
const REDUCE_FATIGUE: [&[Tok]; 2] =
    [&[Lit("reduce player fatigue by "), Num("percent")], &[Lit("reduce player fatigue on "), Num("amount")]];
const POSSESSES: [&[Tok]; 1] = [&[
    Lit("player possesses "),
    Num("numberOfItems"),
    Lit(" items class "),
    Num("itemClass"),
    Lit(" subclass "),
    Num("itemSubClass"),
]];
const HANDSOVER: [&[Tok]; 1] = [&[
    Lit("player handsover "),
    Num("numberOfItems"),
    Lit(" items class "),
    Num("itemClass"),
    Lit(" subclass "),
    Num("itemSubClass"),
]];

type Groups = Vec<(&'static str, f64)>;

fn match_at(s: &str, at: usize, toks: &[Tok]) -> Option<Groups> {
    let mut i = at;
    let mut groups = Vec::new();
    for t in toks {
        match t {
            Lit(l) => {
                if !s[i..].starts_with(l) {
                    return None;
                }
                i += l.len();
            }
            // \d+ is greedy and every literal after one starts with no digit, so the longest run is the match.
            Num(name) => {
                let n = s[i..].bytes().take_while(u8::is_ascii_digit).count();
                if n == 0 {
                    return None;
                }
                groups.push((*name, s[i..i + n].parse::<f64>().ok()?));
                i += n;
            }
        }
    }
    Some(groups)
}

/// The leftmost position any alternative matches at, and there the first that does.
fn match_alternatives(alts: &[&[Tok]], s: &str) -> Option<Groups> {
    (0..=s.len()).filter(|&i| s.is_char_boundary(i)).find_map(|i| alts.iter().find_map(|a| match_at(s, i, a)))
}

fn group(g: &Groups, name: &str) -> Option<f64> {
    g.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// The action a quest line says, or `None` (RaiseTime refuses a line whose four numbers are all zero).
pub fn parse_qae(source: &str) -> Option<QaeAction> {
    if let Some(g) = match_alternatives(&RAISE_TIME, source) {
        let clamp = |v: Option<f64>, hi: f64| v.map_or(0.0, |v| v.max(0.0).min(hi));
        let (hours, minutes) = (clamp(group(&g, "hours"), f64::INFINITY), clamp(group(&g, "minutes"), f64::INFINITY));
        let (hours_to, minutes_to) = (clamp(group(&g, "hoursTo"), 23.0), clamp(group(&g, "minutesTo"), 59.0));
        let saying_id = group(&g, "sayingID").unwrap_or(0.0);
        return (hours + minutes + hours_to + minutes_to != 0.0).then_some(QaeAction::RaiseTime {
            hours,
            minutes,
            hours_to,
            minutes_to,
            saying_id,
        });
    }
    if let Some(g) = match_alternatives(&REDUCE_FATIGUE, source) {
        return Some(QaeAction::ReducePlayerFatigue {
            percent: group(&g, "percent").unwrap_or(0.0),
            amount: group(&g, "amount").unwrap_or(0.0),
        });
    }
    let items = |g: Groups| Some((group(&g, "numberOfItems")?, group(&g, "itemClass")?, group(&g, "itemSubClass")?));
    if let Some((n, c, s)) = match_alternatives(&POSSESSES, source).and_then(items) {
        return Some(QaeAction::PlayerPossesses { number_of_items: n, item_class: c, item_sub_class: s });
    }
    if let Some((n, c, s)) = match_alternatives(&HANDSOVER, source).and_then(items) {
        return Some(QaeAction::PlayerHandsover { number_of_items: n, item_class: c, item_sub_class: s });
    }
    None
}

/// RaiseTime's seconds: `by` H:MM, or to H:MM from the sky's time of day (today, else tomorrow); 0 for none.
pub fn raise_time_update(hours: f64, minutes: f64, hours_to: f64, minutes_to: f64, sky_seconds: f64) -> f64 {
    if minutes + hours > 0.0 {
        return raise_time_seconds(hours, minutes);
    }
    if minutes_to + hours_to > 0.0 {
        let now = (sky_seconds / 60.0).floor();
        let current = 60.0 * (now % 60.0) + 3600.0 * ((now / 60.0).floor() % 24.0);
        let desired = 60.0 * minutes_to + 3600.0 * hours_to;
        return if desired >= current { desired - current } else { desired - current + 86400.0 };
    }
    0.0
}

/// ReducePlayerFatigue's fatigue left: `by` a percent of the maximum or `on` a raw amount, at least 1, at most the
/// maximum.
pub fn reduce_fatigue_update(percent: f64, amount: f64, current: f64, max: f64) -> f64 {
    let mut fatigue = 0.0;
    if percent > 0.0 {
        fatigue = reduce_fatigue_by(current, max, percent);
    }
    if amount > 0.0 {
        fatigue = current - amount;
    }
    crate::js::min(max, crate::js::max(1.0, fatigue))
}

/// The item fields the actions read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QaeItem {
    pub group: Option<String>,
    pub template_index: f64,
    pub quest_item: bool,
    pub stack_count: Option<f64>,
    /// `timeForItemToDisappear`: a summoned item's, non-zero.
    pub time_to_disappear: f64,
}

fn group_of(name: &str) -> Option<f64> {
    if name == "None" {
        return Some(-1.0);
    }
    group_number(name).map(f64::from)
}

/// `searchNonQuest`: the indices of a class and subclass's items, quest items left out.
fn search(list: &[QaeItem], class: f64, sub: f64) -> Vec<usize> {
    (0..list.len())
        .filter(|&i| {
            let it = &list[i];
            it.group.as_deref().and_then(group_of) == Some(class) && it.template_index == sub && !it.quest_item
        })
        .collect()
}

/// `lengthOrStackCount`: a stack counts its size, anything else 1, a summoned item nothing.
pub fn length_or_stack_count<'a>(items: impl IntoIterator<Item = &'a QaeItem>) -> f64 {
    items
        .into_iter()
        .filter(|it| it.time_to_disappear == 0.0)
        .map(|it| it.stack_count.filter(|&s| s > 1.0).unwrap_or(1.0))
        .sum()
}

fn held(list: &[QaeItem], class: f64, sub: f64) -> (Vec<usize>, f64) {
    let idx = search(list, class, sub);
    let n = length_or_stack_count(idx.iter().map(|&i| &list[i]));
    (idx, n)
}

/// PlayerPossesses: the pack and the wagon together hold the number.
pub fn possesses(pack: &[QaeItem], wagon: &[QaeItem], number: f64, class: f64, sub: f64) -> bool {
    held(pack, class, sub).1 + held(wagon, class, sub).1 >= number
}

/// `removeNFromList`: whole items or stacks, then part of a stack, until `amount` are gone.
fn remove_n(storage: &mut Vec<QaeItem>, items: &[usize], amount: f64) {
    let mut removed = 0.0;
    let mut gone = vec![false; storage.len()];
    for &i in items {
        if removed >= amount {
            break;
        }
        let stack = storage[i].stack_count.unwrap_or(1.0);
        if stack > 1.0 && stack > amount - removed {
            storage[i].stack_count = Some(stack - (amount - removed));
            removed = amount;
        } else {
            gone[i] = true;
            removed += if stack > 1.0 { stack } else { 1.0 };
        }
    }
    let mut k = 0;
    storage.retain(|_| {
        k += 1;
        !gone[k - 1]
    });
}

/// PlayerHandsover: takes the number from the pack first and the rest from the wagon; nothing (false) unless all of
/// it is held. True: done, the action completes.
pub fn handsover(pack: &mut Vec<QaeItem>, wagon: &mut Vec<QaeItem>, number: f64, class: f64, sub: f64) -> bool {
    let (in_pack_idx, in_pack) = held(pack, class, sub);
    let (in_wagon_idx, in_wagon) = held(wagon, class, sub);
    if in_pack + in_wagon < number {
        return false;
    }
    let from_pack = crate::js::min(number, in_pack);
    let from_wagon = number - from_pack;
    if from_pack > 0.0 {
        remove_n(pack, &in_pack_idx, from_pack);
    }
    if from_wagon > 0.0 {
        remove_n(wagon, &in_wagon_idx, from_wagon);
    }
    true
}
