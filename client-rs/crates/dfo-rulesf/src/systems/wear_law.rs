//! What a character wears, by the law its page and the game server both read: `src/systems/wearLaw.js` wornOf,
//! unnamedSlots, wornKey, wearSlots, wearVerdict, wornPieces and layWorn's moves.
//!
//! The page tells its game server each worn set (the intent); the server judges it and lays it on its own sheet, and
//! the page lays back the set the server holds. wearVerdict is the client's prediction of the server's judgement. The
//! equip rules it reads (getEquipSlot, mayHold, getItemHands, isForbiddenEquip) are dfo-items `equip`. layWorn's act
//! runs through the equip table's own unequip and equip (src/systems/equip.js, with its folds); here it is the list of moves in
//! the order the JS makes them, for the host to make.

use dfo_items::equip::{slot, Career, Hands};
use dfo_items::item::Item;
use dfo_items::ItemRules;

/// src/characters/equipTable.js `BOW_HAND_TEMPLATES`: the short and the long bow.
const BOW_HAND_TEMPLATES: [i64; 2] = [129, 130];
/// src/characters/weapons.js `WEAPONS.Arrow`.
const ARROW_TEMPLATE: i64 = 131;
/// The hands, the right first.
const HANDS: [i32; 2] = [slot::RIGHT_HAND, slot::LEFT_HAND];

/// src/net/realm/pieceBookShape.js `PIECE_UID_RE`: sixteen lower-case hex digits.
fn uid_ok(u: &str) -> bool {
    u.len() == 16 && u.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// A piece's id when it carries one the book names.
fn named(it: &Item) -> Option<&str> {
    it.str("uid").filter(|u| uid_ok(u))
}

fn is_bow(it: &Item) -> bool {
    BOW_HAND_TEMPLATES.iter().any(|&t| it.is_template(t))
}

/// Whether `a` is the piece `b`: both carry the same id (a worn single split off its stack keeps the stack's id).
fn same(a: Option<&Item>, b: Option<&Item>) -> bool {
    match (a.and_then(named), b.and_then(named)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// A pack's pieces by id, a worn one ahead of another with its id: (id, index into the pack).
fn pieces_by_id(items: &[Item]) -> Vec<(String, usize)> {
    let mut by: Vec<(String, usize)> = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let Some(u) = named(it) else { continue };
        let worn = it.get("equipSlot").is_some_and(|v| !v.is_null());
        match by.iter_mut().find(|(k, _)| k == u) {
            Some(row) if worn => row.1 = i,
            Some(_) => {}
            None => by.push((u.to_string(), i)),
        }
    }
    by
}

fn find(by: &[(String, usize)], uid: &str) -> Option<usize> {
    by.iter().find(|(k, _)| k == uid).map(|(_, i)| *i)
}

/// `wornOf(entity)`: each piece of the equip table that carries an id, with its slot, in slot order.
pub fn worn_of(table: &[Option<Item>]) -> Vec<(String, i32)> {
    table
        .iter()
        .enumerate()
        .filter_map(|(s, it)| it.as_ref().and_then(named).map(|u| (u.to_string(), s as i32)))
        .collect()
}

/// `unnamedSlots(entity)`: the slots holding a piece with no id.
pub fn unnamed_slots(table: &[Option<Item>]) -> Vec<i32> {
    table
        .iter()
        .enumerate()
        .filter(|(_, it)| it.as_ref().is_some_and(|it| named(it).is_none()))
        .map(|(s, _)| s as i32)
        .collect()
}

/// `wornKey(worn, keep)`: one string for a worn set and its unnamed slots.
pub fn worn_key(worn: &[(String, i32)], keep: &[i32]) -> String {
    let w: Vec<String> = worn.iter().map(|(u, s)| format!("{u}@{s}")).collect();
    let k: Vec<String> = keep.iter().map(i32::to_string).collect();
    format!("{}|{}", w.join(","), k.join(","))
}

/// `wearSlots(item)`: the slots a piece may be worn in - a weapon's hands by the hand law (a bow either hand, an
/// arrow none), else the slot or the pair its rule names.
pub fn wear_slots(rules: &ItemRules, item: &Item) -> Vec<i32> {
    if item.in_group("Weapons") {
        if item.is_template(ARROW_TEMPLATE) {
            return Vec::new();
        }
        if is_bow(item) {
            return HANDS.to_vec();
        }
        return HANDS.into_iter().filter(|&h| rules.may_hold(item, h, false)).collect();
    }
    let mut probe: Vec<Option<Item>> = vec![None; slot::COUNT];
    let first = rules.equip_slot(&probe, item, false);
    if first == slot::NONE {
        return Vec::new();
    }
    probe[first as usize] = Some(item.clone());
    let second = rules.equip_slot(&probe, item, false);
    if second == first {
        vec![first]
    } else {
        vec![first, second]
    }
}

/// A piece held in the right hand that holds both: a two-handed weapon, or a bow.
fn holds_both(rules: &ItemRules, it: &Item) -> bool {
    it.in_group("Weapons") && (is_bow(it) || rules.item_hands(it, false) == Hands::Both)
}

/// `wearVerdict`'s answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WearVerdict {
    /// The set is wearable: each slot's piece, by its index in the pack.
    Ok(Vec<(i32, usize)>),
    /// Refused: 'slot', 'hands' or 'forbidden'.
    No(&'static str),
    /// Pieces the pack does not hold, by id.
    Unheld(Vec<String>),
}

/// `wearVerdict(entity, worn)`: each piece the pack's own (by id), each in a slot its rule allows and no two in one,
/// nothing in the left hand beside a piece held in both, and no piece put on that the class may not wear (a piece
/// worn already passes that).
pub fn wear_verdict(
    rules: &ItemRules,
    items: &[Item],
    table: &[Option<Item>],
    career: Option<&Career>,
    worn: &[(String, i32)],
) -> WearVerdict {
    let by = pieces_by_id(items);
    let mut by_slot: Vec<(i32, usize)> = Vec::new();
    let mut unheld = Vec::new();
    for (uid, s) in worn {
        let Some(i) = find(&by, uid) else {
            unheld.push(uid.clone());
            continue;
        };
        let it = &items[i];
        if by_slot.iter().any(|(k, _)| k == s) || !wear_slots(rules, it).contains(s) {
            return WearVerdict::No("slot");
        }
        let worn_now = table.iter().any(|w| same(w.as_ref(), Some(it)));
        if !worn_now && career.is_some_and(|c| rules.is_forbidden_equip(c, it)) {
            return WearVerdict::No("forbidden");
        }
        by_slot.push((*s, i));
    }
    if !unheld.is_empty() {
        return WearVerdict::Unheld(unheld);
    }
    let at = |s: i32| by_slot.iter().find(|(k, _)| *k == s).map(|(_, i)| *i);
    if at(slot::RIGHT_HAND).is_some_and(|i| holds_both(rules, &items[i])) && at(slot::LEFT_HAND).is_some() {
        return WearVerdict::No("hands");
    }
    WearVerdict::Ok(by_slot)
}

/// `wornPieces(entity, worn)`: the pieces a worn set names, by slot (the first for a slot), unjudged.
pub fn worn_pieces(items: &[Item], worn: &[(String, i32)]) -> Vec<(i32, usize)> {
    let by = pieces_by_id(items);
    let mut out: Vec<(i32, usize)> = Vec::new();
    for (uid, s) in worn {
        if let Some(i) = find(&by, uid) {
            if !out.iter().any(|(k, _)| k == s) {
                out.push((*s, i));
            }
        }
    }
    out
}

/// One move of `layWorn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WearMove {
    /// Unequip the slot.
    Off(i32),
    /// Equip the pack's piece at this index into the slot.
    On(usize, i32),
}

/// `layWorn(entity, bySlot, keep)`'s moves, in order: each named piece not in its slot of the set comes off (unless
/// its slot is kept), then each piece of the set goes on, the left hand before the right (a piece worn elsewhere
/// comes off its old slot first; what the equip act pushes out, dfo-items `wear_leavers`, it pushes itself). Answers
/// the moves (none when nothing moves) and the table after them.
pub fn lay_worn_moves(
    rules: &ItemRules,
    items: &[Item],
    table: &[Option<Item>],
    by_slot: &[(i32, usize)],
    keep: &[i32],
) -> (Vec<WearMove>, Vec<Option<Item>>) {
    let mut moves = Vec::new();
    let mut t: Vec<Option<Item>> = table.to_vec();
    let of = |s: i32| by_slot.iter().find(|(k, _)| *k == s).map(|(_, i)| &items[*i]);
    for (s, cell) in t.iter_mut().enumerate() {
        let si = s as i32;
        if cell.as_ref().and_then(named).is_none() || keep.contains(&si) || same(of(si), cell.as_ref()) {
            continue;
        }
        moves.push(WearMove::Off(si));
        *cell = None;
    }
    let mut order: Vec<(i32, usize)> = by_slot.to_vec();
    let r = slot::RIGHT_HAND;
    dfo_js::sort_by(&mut order, |a, b| {
        if a.0 == r {
            1.0
        } else if b.0 == r {
            -1.0
        } else {
            f64::from(a.0 - b.0)
        }
    });
    for (s, i) in order {
        let it = &items[i];
        if same(t.get(s as usize).and_then(Option::as_ref), Some(it)) {
            continue;
        }
        // where this piece stands now: its own mark, or the slot the moves above put it in
        let worn_at = t.iter().position(|w| same(w.as_ref(), Some(it)));
        if let Some(old) = worn_at {
            moves.push(WearMove::Off(old as i32));
            t[old] = None;
        }
        for l in rules.wear_leavers(&t, it, s, false) {
            if let Some(cell) = t.get_mut(l as usize) {
                *cell = None;
            }
        }
        moves.push(WearMove::On(i, s));
        if let Some(cell) = t.get_mut(s as usize) {
            *cell = Some(it.clone());
        }
    }
    (moves, t)
}
