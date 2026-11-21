//! The rule parts of Project Legacy's host (`src/scenes/legacyHost.js`, `src/scenes/legacyRemainsStand.js`) and of
//! the line's realm copy (`src/systems/legacy/realmLine.js`): the merge of a store's copy and a save's, the waiting
//! fall's Succession, the remains a final death lays, the estate due, the remains the world stands, and the words.
//! The host's wiring (the world's deps, the death screen, the boot) and the realm line's queue are I/O and stay out.

use super::family::{
    full_name_of, newborn_allowed, person_name, read_family, successors, touch, LookLaw, MODEL_BLOODLINE,
};
use super::heirloom::{mark_heirloom, mint_remains_item, pick_heirloom, remains_gold_of, BLESSING_POINTS};
use super::jsv::{self, g, Value};
use super::leaf::house_word;
use super::revived::{take_revived, REZ_HOLD_S};
use super::store::{merge_facts, rekey_clashes};
use super::tables::HOUSES_PER_REGION;
use dfo_items::ItemRules;
use serde_json::json;

/// The reflexes a born member starts with.
pub const BORN_REFLEXES: f64 = 2.0;
/// How long an online death is held for a party's Resurrect, in milliseconds.
pub const REZ_HOLD_MS: f64 = REZ_HOLD_S * 1000.0;
/// The death quest's id prefix in the quest log, and its map ring's radius.
pub const LEGACY_QUEST_PREFIX: &str = "legacy:";
pub const LEGACY_RING_R: f64 = 1.5;
/// The remains' own picture (archive, record).
pub const REMAINS_FLAT: (i64, i64) = (254, 56);
/// Who stands the remains in a ground pool, and the line of light over them.
pub const REMAINS_STAND_OWNER: &str = "legacy";
pub const REMAINS_MARK_COLOUR: [f64; 3] = [0.93, 0.88, 0.7];
pub const REMAINS_MARK_H: f64 = 7.0;
pub const REMAINS_MARK_REACH: f64 = 60.0;

/// The realm line's tries of a stale write, and the refusals the same record would earn again.
pub const PUSH_TRIES: usize = 4;
pub const LINE_REFUSALS: [&str; 6] =
    ["body", "lineage-too-large", "lineage-model", "too-many-lineages", "lineage-law", "no-lineage"];

/// `LINE_REFUSALS.includes(error)`: a refusal the record itself earned - kept, said once, never sent again.
pub fn is_line_refusal(error: &str) -> bool {
    LINE_REFUSALS.contains(&error)
}

/// `mergeLines(mine, theirs)` (src/systems/legacy/realmLine.js): the device's copy and the service's as one - the newer by rev, the
/// other's facts taken in, the realm's ids standing.
pub fn merge_lines(mine: Option<&Value>, theirs: Option<&Value>, look_law: LookLaw) -> Value {
    let mut a = read_family(mine, look_law);
    let b = read_family(theirs, look_law);
    if a.is_null() || b.is_null() {
        return if a.is_null() { b } else { a };
    }
    rekey_clashes(&mut a, &b);
    let (ra, rb) = (jsv::n(g(Some(&a), "rev")), jsv::n(g(Some(&b), "rev")));
    let (mut base, other) = if rb > ra { (b, a) } else { (a, b) };
    merge_facts(&mut base, &other);
    jsv::set(&mut base, "rev", jsv::num(jsv::max(ra, rb)));
    base
}

/// `mergeFamily(stored, saved, cid)`: of two copies of one family, the one to play on - the store's world facts, the
/// save's grants to the character `cid` it is of.
pub fn merge_family(stored: Option<&Value>, saved: Option<&Value>, cid: Option<&str>) -> Value {
    let Some(saved) = saved.filter(|s| jsv::truthy(Some(s))) else { return stored.cloned().unwrap_or(Value::Null) };
    let Some(stored) =
        stored.filter(|s| jsv::truthy(Some(s)) && jsv::strict_eq(g(Some(s), "id"), g(Some(saved), "id")))
    else {
        return saved.clone();
    };
    let (rs, rv) = (jsv::n(g(Some(stored), "rev")), jsv::n(g(Some(saved), "rev")));
    let saved_base = rv > rs;
    let mut out = if saved_base { saved.clone() } else { stored.clone() };
    jsv::set(&mut out, "rev", jsv::num(jsv::max(rs, rv)));
    if saved_base {
        merge_facts(&mut out, stored);
    } else {
        let ss = g(Some(saved), "seat");
        if jsv::truthy(ss) && jsv::n0(g(ss, "at")) > jsv::n0(g(g(Some(&out), "seat"), "at")) {
            jsv::set(&mut out, "seat", ss.cloned().unwrap_or(Value::Null));
        }
        take_revived(&mut out, Some(saved));
    }
    let Some(cid) = cid.filter(|c| !c.is_empty()) else { return out };
    let me = jsv::list(Some(&out), "people").iter().position(|p| jsv::str_of(g(Some(p), "characterId")) == Some(cid));
    let Some(me) = me else { return out };
    let me_id = g(Some(&out["people"][me]), "id").cloned().unwrap_or(Value::Null);
    let sp = jsv::list(Some(saved), "people");
    let was = sp
        .iter()
        .find(|p| jsv::str_of(g(Some(p), "characterId")) == Some(cid))
        .or_else(|| sp.iter().find(|p| jsv::strict_eq(g(Some(p), "id"), Some(&me_id))));
    let paid = |k: &str| jsv::num(jsv::max(0.0, jsv::n0(g(was, k)).floor()));
    let deeds: Vec<Value> = jsv::arr(g(was, "deedsTaken")).iter().filter(|k| k.is_string()).cloned().collect();
    let p = jsv::person_mut(&mut out, me);
    jsv::set(p, "estatePaid", paid("estatePaid"));
    jsv::set(p, "bequestPaid", paid("bequestPaid"));
    jsv::set(p, "deedsTaken", Value::Array(deeds));
    let saved_rows = jsv::list(Some(saved), "remains");
    if let Some(Value::Array(rows)) = out.get_mut("remains") {
        for r in rows.iter_mut() {
            if !jsv::strict_eq(g(Some(r), "by"), Some(&me_id)) {
                continue;
            }
            match saved_rows.iter().find(|x| jsv::strict_eq(g(Some(x), "id"), g(Some(r), "id"))) {
                Some(s) => {
                    let items = g(Some(s), "items").filter(|v| !v.is_null()).cloned().unwrap_or(json!([]));
                    jsv::set(r, "items", items);
                    match g(Some(s), "state") {
                        Some(st) => jsv::set(r, "state", st.clone()),
                        None => jsv::del(r, "state"),
                    }
                    jsv::set(
                        r,
                        "restedAt",
                        g(Some(s), "restedAt").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null),
                    );
                    jsv::set(r, "found", json!(jsv::truthy(g(Some(s), "found"))));
                }
                None => {
                    let first = g(Some(r), "first").filter(|v| !v.is_null()).cloned().unwrap_or(json!([]));
                    jsv::set(r, "items", first);
                    jsv::set(r, "state", json!("lying"));
                    jsv::set(r, "restedAt", Value::Null);
                    jsv::set(r, "found", json!(false));
                }
            }
        }
    }
    out
}

/// `fallOutcome()`: the Succession the waiting fall offers - `{ kind: 'fall', fallen, estate, choices, newborn }` -
/// or null when no fall waits. `settings` the player's legacy settings.
pub fn fall_outcome(family: &Value, settings: Option<&Value>) -> Value {
    let pend = g(Some(family), "pending");
    let Some(fallen) = super::family::person_of(family, g(pend, "fallenId")).filter(|_| jsv::truthy(pend)) else {
        return Value::Null;
    };
    let fid = g(Some(fallen), "id");
    let choices: Vec<Value> =
        successors(family).into_iter().filter(|p| !jsv::strict_eq(g(Some(p), "id"), fid)).cloned().collect();
    json!({
        "kind": "fall",
        "fallen": fallen,
        "estate": jsv::i(g(pend, "estate")),
        "choices": choices,
        "newborn": !jsv::nullish(g(Some(fallen), "retired")) || newborn_allowed(Some(fallen), settings),
    })
}

/// `settlePending(heir)`: the waiting Succession answered by the person at `heir` - the estate and the bequest theirs.
/// Answers the fallen's id, for the killer's hunt (`hunt_heir`), or none when no fall waited.
pub fn settle_pending(family: &mut Value, heir: usize) -> Option<Value> {
    let pend = g(Some(family), "pending").filter(|p| jsv::truthy(Some(p)))?.clone();
    let pp = Some(&pend);
    let h = jsv::person_mut(family, heir);
    let estate = jsv::i(g(Some(h), "estate")) as f64 + jsv::i(g(pp, "estate")) as f64;
    jsv::set(h, "estate", jsv::num(estate));
    let mut beq: Vec<Value> = jsv::list(Some(h), "bequest").to_vec();
    beq.extend(jsv::list(pp, "bequest").iter().cloned());
    jsv::set(h, "bequest", Value::Array(beq));
    jsv::set(family, "pending", Value::Null);
    touch(family);
    g(pp, "fallenId").cloned()
}

/// `huntHeir(heir, fallen)`'s record: the revenant `foe` that ended the fallen named on their death and their remains.
pub fn hunt_heir(family: &mut Value, fallen_id: &Value, foe: &str) {
    let Some(ix) = jsv::person_ix(family, Some(fallen_id)) else { return };
    let p = jsv::person_mut(family, ix);
    if !jsv::truthy(g(Some(p), "died")) {
        return;
    }
    if let Some(d) = p.get_mut("died") {
        jsv::set(d, "by", json!(foe));
    }
    if let Some(Value::Array(rows)) = family.get_mut("remains") {
        for r in rows.iter_mut() {
            if jsv::strict_eq(g(Some(r), "of"), Some(fallen_id)) {
                jsv::set(r, "killer", json!(foe));
            }
        }
    }
}

/// `goldStack(n)` (src/systems/inventory.js): a pile of gold pieces.
pub fn gold_stack(rules: &ItemRules, n: f64) -> Value {
    let name = rules.book.of(Some(dfo_items::inventory::GOLD_TEMPLATE as f64)).and_then(|t| t.name.clone());
    json!({
        "group": "Currency",
        "templateIndex": dfo_items::inventory::GOLD_TEMPLATE,
        "name": name.unwrap_or_else(|| "Gold Pieces".into()),
        "value": 1,
        "stackCount": jsv::num(n),
    })
}

/// `remainsOf(p, d)`: the remains a final death lays where the fallen fell - their bones, the heirloom (a Bloodline at
/// `heirloom_chance`, an Enduring elder always) and a tenth of the purse. `d` the death (`at`, `place`, `gold`, `by`);
/// `items` what the fallen carried.
pub fn remains_of(
    rules: &ItemRules,
    family: &Value,
    p: &Value,
    d: &Value,
    heirloom_chance: f64,
    items: &[Value],
    rng: &mut dyn FnMut() -> f64,
) -> Value {
    let chance = if jsv::str_of(g(Some(family), "model")) == Some(MODEL_BLOODLINE) { heirloom_chance } else { 1.0 };
    let piece = if rng() < chance { pick_heirloom(rules, items) } else { None };
    let name = json!(person_name(p));
    let line = g(Some(family), "id").cloned().unwrap_or(Value::Null);
    let pid = g(Some(p), "id").cloned().unwrap_or(Value::Null);
    let gold = remains_gold_of(g(Some(d), "gold"));
    let mut list = vec![mint_remains_item(rules, &line, &pid, &name)];
    if let Some(piece) = piece {
        let house = g(Some(family), "surname").cloned().unwrap_or(Value::Null);
        list.push(mark_heirloom(rules, piece, &line, &house, &pid, &name));
    }
    if gold > 0.0 {
        list.push(gold_stack(rules, gold));
    }
    let nn = |k: &str| g(Some(d), k).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null);
    json!({
        "id": format!("r{}", jsv::s_raw(Some(&pid))),
        "of": pid,
        "name": name,
        "place": nn("place"),
        "items": list.clone(),
        "first": list,
        "killer": nn("by"),
        "at": g(Some(d), "at"),
        "state": "lying",
        "by": null,
        "found": false,
    })
}

/// `payEstateOf(p)`'s due: the estate's gold not yet paid, and the bequest's pieces not yet given.
pub fn estate_due(p: &Value) -> (f64, Vec<Value>) {
    let due = jsv::max(0.0, jsv::i(g(Some(p), "estate")) as f64 - jsv::i(g(Some(p), "estatePaid")) as f64);
    let all = jsv::list(Some(p), "bequest");
    // `slice(n)`: a negative paid count counts from the end
    let n = jsv::i(g(Some(p), "bequestPaid")) as i64;
    let from = if n < 0 { (all.len() as i64 + n).max(0) as usize } else { n as usize };
    let pieces = all.iter().skip(from).cloned().collect();
    (due, pieces)
}

/// `payEstateOf(p)`'s record: what was set aside marked paid.
pub fn mark_estate_paid(p: &mut Value) {
    jsv::set(p, "estatePaid", json!(jsv::i(g(Some(p), "estate"))));
    let n = jsv::list(Some(p), "bequest").len();
    jsv::set(p, "bequestPaid", json!(n));
}

/// The remains stand's want (src/scenes/legacyRemainsStand.js `frame`): each row still lying, with items, whose place
/// `feet_of` stands in the pool now - `(row id, feet)`.
pub fn remains_to_stand(
    rows: &[Value],
    feet_of: &dyn Fn(Option<&Value>) -> Option<Vec<f64>>,
) -> Vec<(Value, [f64; 3])> {
    let mut out: Vec<(Value, [f64; 3])> = Vec::new();
    for r in rows {
        if jsv::str_of(g(Some(r), "state")) != Some("lying") || jsv::list(Some(r), "items").is_empty() {
            continue;
        }
        let Some(f) = feet_of(g(Some(r), "place")) else { continue };
        if f.len() == 3 && f.iter().all(|x| x.is_finite()) {
            let id = g(Some(r), "id").cloned().unwrap_or(Value::Null);
            let feet = [f[0], f[1], f[2]];
            match out.iter_mut().find(|(k, _)| jsv::strict_eq(Some(k), Some(&id))) {
                Some(slot) => slot.1 = feet,
                None => out.push((id, feet)),
            }
        }
    }
    out
}

/// LEGACY_TEXT: the host's words, one home.
pub mod text {
    use super::*;
    fn house_or(sur: Option<&Value>, f: impl Fn(&str) -> String, none: &str) -> String {
        let h = house_word(sur);
        if h.is_empty() {
            none.into()
        } else {
            f(&h)
        }
    }
    pub fn founded(sur: Option<&Value>, model: &str) -> String {
        let who = house_or(sur, |h| format!("The house of {h}"), "Your house");
        let how = if model == MODEL_BLOODLINE {
            "a Bloodline, where every death is final"
        } else {
            "an Enduring line, where a death costs years"
        };
        format!("{who} is founded as {how}.")
    }
    pub fn seat(loc: &str) -> String {
        format!("{loc} is your family's seat.")
    }
    pub fn seat_moved(loc: &str) -> String {
        format!("The house moves its seat: {loc} is your family's seat.")
    }
    pub const SEAT_NOWHERE: &str =
        "To move the family seat, stand anywhere in another town, or at a home your family owns.";
    pub fn named(sur: Option<&Value>) -> String {
        format!("Your house takes its seat's name: the house of {}.", house_word(sur))
    }
    pub fn elder(name: &str, age: f64) -> String {
        format!(
            "{name} is {} and now an elder of the house. The years ahead are fewer than those behind.",
            jsv::num_str(age)
        )
    }
    pub fn born(name: &str, loc: &str) -> String {
        format!("{name} takes up the family's name in {loc}.")
    }
    pub fn hunted(foe: &str, given: &str) -> String {
        format!("{foe}, who ended {given}, will come for the house's heir.")
    }
    pub fn lore(given: &str, from: &str, to: &str) -> String {
        format!("Lore surname change: {given} chose {to} instead of {from}.")
    }
    pub const NO_HEIR: &str = "You died without a descendant.";
    pub const HEIR: &str = "You died. Your descendant will take your place.";
    pub const KIN: &str = "You died. One of your house will take your place.";
    pub fn dead_load(name: &str) -> String {
        format!("{name} is dead. Their story is the past.")
    }
    pub fn retired_load(name: &str) -> String {
        format!("{name} has passed the mantle on. Their story is the past.")
    }
    pub const FIGHT: &str = "Not while you are in a fight.";
    pub const UN_TOMBED: &str =
        "The realm has not recorded this death yet. It will try again before anyone carries on.";
    pub const PENDING: &str = "The house waits on its Succession.";
    pub const NOT_SAVED: &str = "Your game could not be saved here right now.";
    pub fn estate(n: f64) -> String {
        format!("The estate left you a letter of credit for {} gold.", jsv::num_str(n))
    }
    pub fn bequest(item: &str) -> String {
        format!("Your elder's bequest is yours: {item}.")
    }
    fn in_loc(loc: &str) -> String {
        if loc.is_empty() {
            String::new()
        } else {
            format!(" in {loc}")
        }
    }
    pub fn deed(loc: &str, given: &str) -> String {
        format!("{given}'s house{} passes to you. Its deed is yours now.", in_loc(loc))
    }
    pub fn deed_waits(loc: &str, given: &str) -> String {
        format!(
            "{given}'s house{} is waiting for you, but you already own {HOUSES_PER_REGION} houses in that region, as many as the bank allows. Sell one there to take it.",
            in_loc(loc)
        )
    }
    pub fn remains_name(name: &str) -> String {
        format!("The remains of {name}")
    }
    pub fn remains_found(name: &str) -> String {
        format!("You have found the remains of {name}.")
    }
    pub fn remains_taken(name: &str) -> String {
        format!("You carry the remains of {name}. Lay them to rest at a temple, or at the family's seat.")
    }
    pub fn remains_returned(name: &str) -> String {
        format!("The remains of {name} are no longer with you. They lie where {name} fell.")
    }
    pub fn rested(name: &str, skill: &str, gain: Option<f64>) -> String {
        let gain = gain.unwrap_or(BLESSING_POINTS);
        if gain > 0.0 {
            format!("{name} is laid to rest. Their blessing stays with you: +{} {skill}.", jsv::num_str(gain))
        } else {
            format!("{name} is laid to rest. Your {skill} is as blessed as the house's dead can make it.")
        }
    }
    pub fn attuned(item: &str, gen: f64) -> String {
        format!("{item} remembers the hand that carried it home (generation {}).", jsv::num_str(gen))
    }
    pub fn ended(sur: Option<&Value>) -> String {
        format!("{} goes on.", house_or(sur, |h| format!("The house of {h}"), "Your house"))
    }
    pub fn kin_slain(name: &str) -> String {
        format!("{name} is dead by your hand. The house will remember it.")
    }
    pub fn kin_killed(name: &str) -> String {
        format!("{name} has been killed. The house mourns.")
    }
    pub fn play_as(name: &str) -> String {
        format!("Play as {name}")
    }
    pub const NOT_NOW: &str = "Not now. The house has another matter to settle first.";
    pub const NOT_STORED: &str = "Your family's record could not be saved because the browser's storage refused it. Delete some old saves to free space, and it will be tried again.";
    pub fn not_born(given: &str) -> String {
        format!("{given}'s first day could not be saved here. Reload to start it again. Nothing of the house is lost.")
    }
    pub fn claimed(name: &str, by: &str) -> String {
        format!("{by} has taken up the search for {name}'s remains.")
    }
    pub fn retired_kin(given: &str) -> String {
        format!("{given} has passed the mantle on, and keeps the house now.")
    }
    pub fn minor(given: &str) -> String {
        format!("{given} is still a child. They come of age when the mantle passes to them.")
    }
    pub fn spouse_kin(given: &str) -> String {
        format!("{given} married into the house and cannot carry the line.")
    }
    pub fn wed_elsewhere(name: &str) -> String {
        format!("{name} is wed into the house already. Your betrothal is over.")
    }
    pub fn line_refused(why: &str) -> String {
        format!("The realm refused your family's record. {why} It is kept on this device instead.")
    }
    pub const RAISE_REFUSED: &str = "The realm will not let you rise. Your death stands.";
    pub const RAISE_UNHEARD: &str = "The realm did not hear the call that would raise you. Another may yet reach you.";
    /// The whole name a line says of a person (`fullNameOf(given, surname)`).
    pub fn name_of(given: &str, surname: &str) -> String {
        full_name_of(given, surname)
    }
}
