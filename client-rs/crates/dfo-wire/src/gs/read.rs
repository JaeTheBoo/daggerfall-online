//! The JS readers of the game server's frames, line for line: each answers whether its JS answers a value (true) or
//! null (false). The names are the JS's without `readGs`. `in` is the one whose output the Rust side keeps
//! ([`super::up::read_input_batch`]): the server replays it.
//!
//! Two laws stay the JS's: a claim's room word past its `k` and `bq` (roomLoot.js validRoomWord, the item law under
//! it) and a loot or kit frame's pieces (loot.js validLootList, wire.js validLookItem), which the client filters and
//! never refuses a frame over. See `conformance/gs.fixture.mjs` FOREIGN.

use super::js::*;
use super::other::*;
use super::*;
use serde_json::Value;

type V<'a> = Option<&'a Value>;

fn coords(v: V, n: usize, most: f64, inclusive: bool) -> bool {
    array(v).is_some_and(|a| {
        a.len() == n
            && a.iter().all(|c| {
                num(Some(c)).is_some_and(|x| {
                    if inclusive {
                        x.abs() <= most
                    } else {
                        x.abs() < most
                    }
                })
            })
    })
}
/// `[x, y, z]` with every coordinate finite and inside COORD_MAX.
fn point3(v: V) -> bool {
    coords(v, 3, COORD_MAX, false)
}
fn in_range(v: V, lo: f64, hi: f64) -> bool {
    count(v) && num(v).is_some_and(|n| n >= lo && n <= hi)
}
fn below(v: V, hi: f64) -> bool {
    count(v) && num(v).is_some_and(|n| n < hi)
}
/// `v != null && v !== 1`: a flag that is there and is not 1.
fn bad_flag(v: V) -> bool {
    !nullish(v) && !is(v, 1.0)
}
fn uint32(v: V) -> bool {
    integer(v) && num(v).is_some_and(|n| (0.0..=4_294_967_295.0).contains(&n))
}
fn encounter_number(v: V) -> bool {
    in_range(v, 1.0, FOE_SEQ_MAX)
}
fn cast_number(v: V) -> bool {
    nullish(v) || (count(v) && num(v).is_some_and(|n| n <= GS_CAST_N_MAX))
}
fn swing_number(v: V) -> bool {
    nullish(v) || in_range(v, 1.0, 65535.0)
}
fn served_foe_of(i: V, xs: V) -> bool {
    (nullish(xs) || is(xs, 1.0))
        && count(i)
        && if is(xs, 1.0) {
            in_range(i, 1.0, FOE_SEQ_MAX)
        } else {
            below(i, GS_FOES_MAX)
        }
}
fn served_foe(f: &Value) -> bool {
    served_foe_of(get(f, "i"), get(f, "xs"))
}
/// wire.js `whoIdOf({ id })`: `/^[A-Za-z0-9_-]{4,40}$/`.
pub(crate) fn who_id(v: V) -> bool {
    string(v).is_some_and(|s| {
        run_of(s, 4, 40, |c| {
            c.is_ascii_alphanumeric() || c == '_' || c == '-'
        })
    })
}
fn item_id(v: V) -> bool {
    string(v).is_some_and(hex16)
}
fn spell_index(v: V) -> bool {
    below(v, GS_SPELL_INDEX_MAX)
}
fn amount(v: V) -> bool {
    num(v).is_some_and(|n| (0.0..GS_VIT_MOST).contains(&n))
}

// ---------------------------------------------------------------- the client's frames, as the server reads them

/// `readInputBatch`'s checks; [`super::up::read_input_batch`] builds the batch on them.
pub(crate) fn input_batch(f: &Value) -> bool {
    let frames = array(get(f, "f"));
    let Some(frames) = frames.filter(|a| a.len() <= IN_FRAMES_MAX) else {
        return false;
    };
    if !point3(get(f, "p")) {
        return false;
    }
    if !nullish(get(f, "w")) && !finite(get(f, "w")) {
        return false;
    }
    if !nullish(get(f, "n")) && !count(get(f, "n")) {
        return false;
    }
    for entry in frames {
        let Some(e) = entry
            .as_array()
            .filter(|e| e.len() == 6 && e.iter().all(|x| x.is_number()))
        else {
            return false;
        };
        let dt = e[0].as_f64().unwrap_or(-1.0);
        let bits = Some(&e[5]);
        if dt < 0.0 || !integer(bits) || !num(bits).is_some_and(|b| (0.0..256.0).contains(&b)) {
            return false;
        }
    }
    let o = get(f, "o");
    if !nullish(o) && !coords(o, 4, 1.001, true) {
        return false;
    }
    let j = get(f, "j");
    if !nullish(j)
        && !array(j).is_some_and(|j| {
            j.len() <= frames.len() && j.iter().all(|i| below(Some(i), frames.len() as f64))
        })
    {
        return false;
    }
    let a = get(f, "a");
    if !nullish(a) && !num(a).is_some_and(|a| (0.0..1.0).contains(&a)) {
        return false;
    }
    let h = get(f, "h");
    nullish(h) || is(h, 0.0) || is(h, 1.0)
}

fn hit_hand(f: &Value) -> bool {
    let (w, u, bh) = (get(f, "w"), get(f, "u"), get(f, "bh"));
    if nullish(w) && nullish(u) && nullish(bh) {
        return true;
    }
    if !nullish(bh) {
        return is(bh, 1.0) && nullish(w) && nullish(u);
    }
    template_pair(w) && (nullish(u) || item_id(u))
}
/// `[template, material]` within SHOT_TEMPLATE_MAX and SHOT_MATERIAL_MAX.
fn template_pair(w: V) -> bool {
    array(w).is_some_and(|w| {
        w.len() == 2
            && count(Some(&w[0]))
            && num(Some(&w[0])).is_some_and(|n| n <= SHOT_TEMPLATE_MAX)
            && count(Some(&w[1]))
            && num(Some(&w[1])).is_some_and(|n| n <= SHOT_MATERIAL_MAX)
    })
}

fn swing_terms(f: &Value) -> bool {
    let (sw, oh, tc, tu) = (get(f, "sw"), get(f, "oh"), get(f, "tc"), get(f, "tu"));
    if !nullish(sw) && !below(sw, GS_SWING_WAYS.len() as f64) {
        return false;
    }
    if bad_flag(oh) {
        return false;
    }
    if !nullish(tc)
        && !string(tc).is_some_and(|s| !s.is_empty() && js_len(s) <= SHOT_TECHNIQUE_ID_MAX)
    {
        return false;
    }
    nullish(tu) || (!nullish(tc) && in_range(tu, 1.0, GS_PRESS_MAX))
}

/// `GS_PICK_DOOR`: `/^(?:act:\d{1,6}:\d{1,10}|door:\d{1,6})$/`.
pub(crate) fn pick_door(k: &str) -> bool {
    if let Some(rest) = k.strip_prefix("act:") {
        return pick_box(rest);
    }
    k.strip_prefix("door:").is_some_and(|n| digits(n, 1, 6))
}
/// `GS_PICK_BOX`: `/^\d{1,6}:\d{1,10}$/`.
pub(crate) fn pick_box(k: &str) -> bool {
    k.split_once(':')
        .is_some_and(|(a, b)| digits(a, 1, 6) && digits(b, 1, 10))
}
pub(crate) fn pick(f: &Value) -> bool {
    let Some(k) = string(get(f, "k")) else {
        return false;
    };
    let b = get(f, "b");
    if !in_range(get(f, "sn"), 0.0, GS_PICK_SNAPS_MAX) || (b.is_some() && !is(b, 1.0)) {
        return false;
    }
    if is(b, 1.0) {
        pick_box(k)
    } else {
        pick_door(k)
    }
}

pub(crate) fn hit(f: &Value) -> bool {
    if !served_foe(f) || !swing_number(get(f, "q")) {
        return false;
    }
    let kind = get(f, "kind");
    if !nullish(kind) && !among_str(kind, &GS_HIT_KINDS) {
        return false;
    }
    let dmg = get(f, "dmg");
    if !nullish(dmg) && !num(dmg).is_some_and(|d| d >= 0.0) {
        return false;
    }
    if !hit_hand(f) || !swing_terms(f) {
        return false;
    }
    let wy = get(f, "wy");
    if !nullish(wy) && !below(wy, GS_TOLD_WHY.len() as f64) {
        return false;
    }
    !bad_flag(get(f, "fl")) && !bad_flag(get(f, "qk"))
}

/// wire.js `eventTagOk`: `/^[A-Za-z0-9][A-Za-z0-9:._-]{0,39}$/`.
fn event_tag(v: V) -> bool {
    string(v).is_some_and(|s| {
        let mut c = s.chars();
        c.next().is_some_and(|c| c.is_ascii_alphanumeric())
            && run_of(c.as_str(), 0, 39, |c| {
                c.is_ascii_alphanumeric() || ":._-".contains(c)
            })
    })
}
fn mark(v: V) -> bool {
    in_range(v, 0.0, GS_STAND_MARK_MAX)
}

pub(crate) fn stand(f: &Value) -> bool {
    let g = |k| get(f, k);
    if !in_range(g("n"), 1.0, GS_STAND_NUMBER_MAX)
        || !in_range(g("m"), 0.0, GS_STAND_SPECIES_MAX)
        || !point3(g("p"))
    {
        return false;
    }
    if !nullish(g("y")) && !finite(g("y")) {
        return false;
    }
    if !nullish(g("g")) && !is(g("g"), 0.0) && !is(g("g"), 1.0) {
        return false;
    }
    if bad_flag(g("pc")) || bad_flag(g("ld")) {
        return false;
    }
    if !nullish(g("al")) {
        return stand_ally(f);
    }
    if ["z", "q", "wl", "cy"].iter().any(|k| bad_flag(g(k))) {
        return false;
    }
    let elite = is(g("z"), 1.0);
    // `bt` without `z`: a plain foe's traits, read apart and then taken off the frame
    let plain = !elite && !nullish(g("bt"));
    if plain && !(mark(g("bt")) && nullish(g("cp"))) {
        return false;
    }
    let bt = if plain { None } else { g("bt") };
    if [g("cp"), bt].iter().any(|v| !nullish(*v) && !mark(*v)) {
        return false;
    }
    if if elite {
        !nullish(g("cp"))
    } else {
        !nullish(bt)
    } {
        return false;
    }
    let rl = g("rl");
    if !nullish(rl) && !((is(rl, 1.0) || is(rl, 2.0)) && elite) {
        return false;
    }
    if !nullish(g("hm")) && !(is(g("hm"), 1.0) && is(rl, 1.0)) {
        return false;
    }
    let (sb, hp) = (g("sb"), g("hp"));
    if (!nullish(sb) || !nullish(hp))
        && !(is(sb, 1.0)
            && nullish(g("z"))
            && nullish(g("cp"))
            && in_range(hp, 1.0, GS_STAND_BOSS_HP_MAX))
    {
        return false;
    }
    if revenant(f) == Some(false) {
        return false;
    }
    let ek = g("ek");
    if !nullish(ek) && !event_tag(ek) {
        return false;
    }
    if !nullish(g("er")) && !(is(g("er"), 1.0) && !nullish(ek)) {
        return false;
    }
    let lv = g("lv");
    if !nullish(lv)
        && !(in_range(lv, 1.0, FOE_LEVEL_MAX)
            && ["z", "cp", "rl", "sb", "rv"].iter().all(|k| nullish(g(k))))
    {
        return false;
    }
    let sd = g("sd");
    nullish(sd) || (below(sd, GS_STAND_SIDES) && !is(sd, GS_STAND_SIDE_ALLY))
}

fn stand_ally(f: &Value) -> bool {
    let g = |k| get(f, k);
    if !is(g("al"), 1.0)
        || !is(g("ld"), 1.0)
        || ["z", "bt", "cp", "rl", "hm", "sb", "hp", "wl", "cy"]
            .iter()
            .any(|k| !nullish(g(k)))
    {
        return false;
    }
    if !nullish(g("sd")) || bad_flag(g("q")) {
        return false;
    }
    nullish(g("lv")) || in_range(g("lv"), 1.0, FOE_LEVEL_MAX)
}

fn mask_of(v: V, most: f64, kept: u32) -> bool {
    in_range(v, 1.0, most) && num(v).is_some_and(|n| (n as u64).count_ones() <= kept)
}

/// `readGsRevenant`: None where the frame names none, Some(false) for a bad one, Some(true) for one, with whether it
/// is a named one (`nm` 1) in [`revenant_named`].
fn revenant(f: &Value) -> Option<bool> {
    let rv = get(f, "rv");
    if nullish(rv) {
        return None;
    }
    let Some(r) = rv.filter(|v| v.is_object()) else {
        return Some(false);
    };
    if !nullish(get(f, "rl")) || !nullish(get(f, "sb")) {
        return Some(false);
    }
    let g = |k| get(r, k);
    let id_ok = string(g("id"))
        .is_some_and(|s| !s.is_empty() && js_len(s) <= GS_REV_ID_MAX && !has_control(s));
    if !id_ok || !in_range(g("rk"), 1.0, GS_REV_RANK_MAX) {
        return Some(false);
    }
    let rk = num(g("rk")).unwrap_or(0.0);
    let ok = (nullish(g("wr")) || in_range(g("wr"), 1.0, GS_REV_WRATH_MAX))
        && (nullish(g("wd")) || mask_of(g("wd"), GS_REV_WOUNDS_MASK, GS_REV_KEPT_MAX))
        && (nullish(g("ad"))
            || mask_of(
                g("ad"),
                GS_REV_LESSONS_MASK,
                (rk as u32).min(GS_REV_KEPT_MAX),
            ))
        && (nullish(g("wq")) || in_range(g("wq"), 0.0, GS_REV_WEAK_MAX))
        && (nullish(g("dr")) || (is(g("dr"), 1.0) && rk == GS_REV_RANK_MAX))
        && (nullish(g("nm"))
            || (is(g("nm"), 1.0) && nullish(g("wr")) && nullish(g("wd")) && nullish(g("dr"))));
    Some(ok)
}
fn revenant_named(f: &Value) -> bool {
    revenant(f) == Some(true) && is(get(get(f, "rv").unwrap_or(&Value::Null), "nm"), 1.0)
}

pub(crate) fn fate(f: &Value) -> bool {
    let k = get(f, "k");
    encounter_number(get(f, "i"))
        && (is(k, 1.0) || is(k, 2.0))
        && (nullish(get(f, "rk")) || in_range(get(f, "rk"), 1.0, GS_REV_RANK_MAX))
}
pub(crate) fn named(f: &Value) -> bool {
    encounter_number(get(f, "i")) && revenant_named(f)
}
pub(crate) fn led(f: &Value) -> bool {
    array(get(f, "f")).is_some_and(|rows| {
        !rows.is_empty()
            && rows.len() <= GS_LED_MAX
            && rows.iter().all(|r| {
                r.as_array().is_some_and(|r| {
                    r.len() == 5
                        && encounter_number(Some(&r[0]))
                        && r[1..]
                            .iter()
                            .all(|c| num(Some(c)).is_some_and(|x| x.abs() < COORD_MAX))
                })
            })
    })
}
pub(crate) fn staff(f: &Value) -> bool {
    match string(get(f, "k")) {
        Some("heal") => true,
        Some("god") => is(get(f, "on"), 0.0) || is(get(f, "on"), 1.0),
        _ => false,
    }
}
pub(crate) fn pull(f: &Value) -> bool {
    let named: Vec<&str> = ["id", "a", "nm"]
        .into_iter()
        .filter(|k| !nullish(get(f, k)))
        .collect();
    if named.len() != 1 {
        return false;
    }
    string(get(f, named[0])).is_some_and(|v| {
        !v.trim_matches(js_space).is_empty() && js_len(v) <= GS_PULL_NAME_MAX && !has_control(v)
    })
}
pub(crate) fn gone(f: &Value) -> bool {
    encounter_number(get(f, "i"))
}
pub(crate) fn swing(f: &Value) -> bool {
    let (i, at, fo, sh) = (get(f, "i"), get(f, "at"), get(f, "fo"), get(f, "sh"));
    if !nullish(fo) {
        return encounter_number(i)
            && nullish(at)
            && served_foe_of(fo, get(f, "xs"))
            && !bad_flag(sh);
    }
    if !nullish(at) {
        return encounter_number(i) && encounter_number(at) && num(at) != num(i) && !bad_flag(sh);
    }
    encounter_number(i)
}
pub(crate) fn ally(f: &Value) -> bool {
    served_foe(f)
        && in_range(get(f, "n"), 1.0, FOE_SEQ_MAX)
        && in_range(get(f, "m"), 0.0, FOE_TYPE_MAX)
        && point3(get(f, "f"))
}
pub(crate) fn ally_blow(f: &Value) -> bool {
    let (sh, sp) = (get(f, "sh"), get(f, "sp"));
    ally(f) && !bad_flag(sh) && !(!nullish(sh) && !nullish(sp)) && (nullish(sp) || spell_index(sp))
}
pub(crate) fn foe_cast(f: &Value) -> bool {
    let i = get(f, "i");
    if !encounter_number(i) || !spell_index(get(f, "sp")) {
        return false;
    }
    let rf = get(f, "rf");
    if bad_flag(rf) {
        return false;
    }
    let empty = Vec::new();
    let on = match get(f, "on") {
        None | Some(Value::Null) => &empty,
        Some(Value::Array(a)) => a,
        Some(_) => return false,
    };
    if on.len() > GS_FOE_CAST_ON_MAX
        || !on
            .iter()
            .all(|x| encounter_number(Some(x)) && num(Some(x)) != num(i))
        || !unique(on)
    {
        return false;
    }
    if is(rf, 1.0) && !on.is_empty() {
        return false;
    }
    let (me, ab) = (get(f, "me"), get(f, "ab"));
    if !nullish(me) {
        return is(me, 1.0) && on.is_empty() && nullish(rf) && nullish(ab);
    }
    nullish(ab) || (is(ab, 1.0) && nullish(rf))
}
pub(crate) fn charge(f: &Value) -> bool {
    encounter_number(get(f, "i"))
}

fn carried(part: V) -> bool {
    let Some(p) = part.filter(|p| object_like(Some(p))) else {
        return false;
    };
    let g = |k| get(p, k);
    in_range(g("r"), 0.0, 4.0)
        && in_range(g("e"), 0.0, 4.0)
        && array(g("f")).is_some_and(|rows| {
            !rows.is_empty()
                && rows.len() <= GS_CARRIED_EFFECTS_MAX
                && rows.iter().all(|r| {
                    r.as_array().is_some_and(|r| {
                        r.len() == SPELL_EFFECT_KEYS.len()
                            && r.iter().all(|n| {
                                integer(Some(n))
                                    && num(Some(n)).is_some_and(|n| n.abs() <= CARRIED_NUMBER_MAX)
                            })
                    })
                })
        })
}
fn used(part: V) -> bool {
    let Some(p) = part.filter(|p| object_like(Some(p))) else {
        return false;
    };
    let (u, place) = (get(p, "u"), get(p, "p"));
    if !spell_index(get(p, "s")) || nullish(u) == nullish(place) {
        return false;
    }
    if !nullish(u) {
        item_id(u)
    } else {
        below(place, GS_PACK_MAX)
    }
}

pub(crate) fn cast(f: &Value) -> bool {
    let g = |k| get(f, k);
    if !nullish(g("it")) && !nullish(g("on")) {
        return item_reached(f);
    }
    if !in_range(g("n"), 0.0, GS_CAST_N_MAX) || !uint32(g("h")) {
        return false;
    }
    let it = !nullish(g("it")) && used(g("it"));
    if !nullish(g("it")) && (!it || !nullish(g("k")) || !nullish(g("s")) || !nullish(g("m"))) {
        return false;
    }
    if !it && !below(g("k"), GS_BOOK_MAX) {
        return false;
    }
    let Some(aim) = array(g("d")).filter(|d| d.len() == 3 && d.iter().all(Value::is_number)) else {
        return false;
    };
    let [x, y, z] = [0, 1, 2].map(|i| aim[i].as_f64().unwrap_or(0.0));
    let len = js_hypot(&[x, y, z]);
    if !(len > 0.5 && len < 1.5) {
        return false;
    }
    if !nullish(g("e")) && !point3(g("e")) {
        return false;
    }
    if bad_flag(g("o")) {
        return false;
    }
    if !nullish(g("s")) && (!nullish(g("m")) || !spell_index(g("s"))) {
        return false;
    }
    if !nullish(g("m")) && !carried(g("m")) {
        return false;
    }
    if !nullish(g("a")) && !who_id(g("a")) {
        return false;
    }
    if bad_flag(g("rz")) {
        return false;
    }
    let on = g("on");
    let reached = nullish(on)
        || array(on).is_some_and(|on| {
            !on.is_empty()
                && on.len() <= GS_CAST_ON_MAX
                && on
                    .iter()
                    .all(|i| in_range(Some(i), 0.0, GS_LOOT_NUMBER_MAX))
                && unique(on)
        });
    reached && !(!nullish(on) && (!nullish(g("a")) || !nullish(g("o")) || it))
}
/// `readItemReached`: read as a book's cast at place 0, with the piece named in the place's stead.
fn item_reached(f: &Value) -> bool {
    if !used(get(f, "it"))
        || !nullish(get(f, "k"))
        || !nullish(get(f, "s"))
        || !nullish(get(f, "m"))
    {
        return false;
    }
    let mut book = f.clone();
    if let Some(o) = book.as_object_mut() {
        o.remove("it");
        o.insert("k".into(), Value::from(0));
    }
    cast(&book)
}
pub(crate) fn gift(f: &Value) -> bool {
    in_range(get(f, "n"), 0.0, GS_CAST_N_MAX)
        && array(get(f, "as")).is_some_and(|m| {
            !m.is_empty()
                && m.len() <= GS_GIFT_MATES_MAX
                && m.iter().all(|id| who_id(Some(id)))
                && unique(m)
        })
}
pub(crate) fn reflect(f: &Value) -> bool {
    served_foe(f) && spell_index(get(f, "sp"))
}

/// `readShotTechnique`: None for a bad part, else whether it is a Volley's fall (`c`) and whether it names its Volley (`v`).
fn shot_technique(part: V) -> Option<(bool, bool)> {
    let p = part.filter(|p| object_like(Some(p)))?;
    let g = |k| get(p, k);
    if !string(g("i")).is_some_and(|s| !s.is_empty() && js_len(s) <= SHOT_TECHNIQUE_ID_MAX) {
        return None;
    }
    if nullish(g("c")) && nullish(g("v")) {
        return (nullish(g("n")) && nullish(g("r")) && nullish(g("m")) && nullish(g("k")))
            .then_some((false, false));
    }
    if !in_range(g("n"), 1.0, GS_SHOT_SHAFTS_MAX) {
        return None;
    }
    let n = num(g("n")).unwrap_or(0.0);
    if !count(g("m")) || num(g("m")).unwrap_or(0.0) >= 2f64.powf(n) {
        return None;
    }
    if nullish(g("c")) {
        let ok = nullish(g("r"))
            && in_range(g("v"), 1.0, GS_SHOT_ID_MAX)
            && count(g("k"))
            && num(g("k")).unwrap_or(0.0) < n;
        return ok.then_some((false, true));
    }
    let ok = nullish(g("v"))
        && nullish(g("k"))
        && point3(g("c"))
        && num(g("r")).is_some_and(|r| (0.0..=1.0).contains(&r));
    ok.then_some((true, false))
}
pub(crate) fn shot(f: &Value) -> bool {
    let g = |k| get(f, k);
    if !in_range(g("n"), 1.0, GS_SHOT_ID_MAX) || !point3(g("o")) {
        return false;
    }
    let Some(d) = array(g("d")).filter(|d| d.len() == 3 && d.iter().all(Value::is_number)) else {
        return false;
    };
    let [x, y, z] = [0, 1, 2].map(|i| d[i].as_f64().unwrap_or(0.0));
    if (js_hypot(&[x, y, z]) - 1.0).abs() > AIM_LENGTH_SLACK {
        return false;
    }
    if !num(g("dr")).is_some_and(|d| d >= 0.0) || !template_pair(g("w")) {
        return false;
    }
    let technique = if nullish(g("tc")) {
        None
    } else {
        match shot_technique(g("tc")) {
            Some(t) => Some(t),
            None => return false,
        }
    };
    let (fall, volley) = technique.unwrap_or((false, false));
    if !nullish(g("on")) && (!in_range(g("on"), 0.0, GS_LOOT_NUMBER_MAX) || fall) {
        return false;
    }
    !(nullish(g("on")) && volley)
}
/// roomEncounters.js `readRestAsk` on the frame's `rs`.
pub(crate) fn rest(f: &Value) -> bool {
    let Some(rs) = get(f, "rs").filter(|v| v.is_object()) else {
        return false;
    };
    let g = |k| get(rs, k);
    let (lo, hi) = (num(g("lo")), num(g("hi")));
    integer(g("t"))
        && num(g("t")).is_some_and(|t| (0.0..=FOE_TYPE_MAX).contains(&t))
        && matches!((lo, hi), (Some(lo), Some(hi)) if lo >= 0.0 && hi >= lo && hi <= REST_ASK_BAND_MAX)
        && coords(g("f"), 3, REST_ASK_POS_MAX, true)
}

/// gsDeedLaw.js `MARK`: `/^[\w:.,|-]{1,96}$/`.
fn deed_mark(v: V) -> bool {
    string(v).is_some_and(|s| {
        run_of(s, 1, laws::DEED_MARK_MAX, |c| {
            word_char(c) || ":.,|-".contains(c)
        })
    })
}
/// `(v === undefined ? 0 : v)` is a count.
fn count_or_absent(v: V) -> bool {
    v.is_none() || count(v)
}
pub(crate) fn deed(f: &Value) -> bool {
    let g = |k| get(f, k);
    match string(g("k")) {
        Some("ci") => return below(g("x"), CREATE_ITEM_ROWS_LEN),
        Some("id") => {
            return array(g("u")).is_some_and(|u| {
                !u.is_empty()
                    && u.len() <= laws::DEED_IDENTIFY_MOST
                    && unique(u)
                    && u.iter().all(|x| item_id(Some(x)))
            })
        }
        Some("bs") => return bash(f),
        Some(k) if laws::DEED_KINDS.contains(&k) => {}
        _ => return false,
    }
    let k = string(g("k")).unwrap_or("");
    if !count_or_absent(g("q")) {
        return false;
    }
    let m = g("m");
    if m.is_some() && !deed_mark(m) {
        return false;
    }
    let xs_ok = |xs: V| xs.is_none() || is(xs, 1.0);
    match k {
        "tg" => count(g("i")) && xs_ok(g("xs")),
        "pp" if g("i").is_some() => count(g("i")) && xs_ok(g("xs")),
        "pp" => m.is_some(),
        "dr" => {
            m.is_some()
                && count_or_absent(g("sn"))
                && num(g("sn")).unwrap_or(0.0) <= laws::DEED_SNAPS_MAX
        }
        _ => count(g("c")) && among(g("o"), &laws::DEED_TONES) && (k == "pl" || m.is_some()),
    }
}
/// gsBashLaw.js `readGsBash`.
fn bash(f: &Value) -> bool {
    let g = |k| get(f, k);
    let flag = |v: V| v.is_none() || is(v, 0.0) || is(v, 1.0);
    count_or_absent(g("q"))
        && deed_mark(g("m"))
        && flag(g("o"))
        && flag(g("g"))
        && count_or_absent(g("lv"))
        && num(g("lv")).unwrap_or(0.0) <= laws::DEED_LOCK_MOST
}

/// `GS_LOOT_KEY`: `/^(loot|corpse|enc):(0|[1-9]\d{0,4})$/` on `String(k)`.
pub(crate) fn loot_key(v: V) -> bool {
    let s = js_string(v);
    let Some((kind, n)) = s.split_once(':') else {
        return false;
    };
    ["loot", "corpse", "enc"].contains(&kind)
        && (n == "0" || (digits(n, 1, 5) && !n.starts_with('0')))
}
/// roomLoot.js `validRoomId`: `/^[A-Za-z0-9_.:-]{3,80}$/`.
fn room_id(v: V) -> bool {
    string(v).is_some_and(|s| {
        run_of(s, 3, 80, |c| {
            c.is_ascii_alphanumeric() || "_.:-".contains(c)
        })
    })
}
/// `GS_SIGNATURE`: `/^[0-9a-z]{1,16}$/`.
fn signature(v: V) -> bool {
    string(v).is_some_and(|s| run_of(s, 1, 16, |c| c.is_ascii_digit() || c.is_ascii_lowercase()))
}
pub(crate) fn claim(f: &Value) -> bool {
    let Some(rec) = get(f, "w").filter(|w| object_like(Some(w))) else {
        return false;
    };
    if !string(get(rec, "k")).is_some_and(|_| loot_key(get(rec, "k"))) {
        return false;
    }
    // shortcut: the rest of the word is roomLoot.js validRoomWord's (the item law under it), not ported; port it
    // with the loot crate in phase 4
    let Some(bq) = get(rec, "bq") else {
        return true;
    };
    array(Some(bq)).is_some_and(|bq| {
        bq.len() <= ROOM_CLAIMS_MAX
            && bq.iter().all(|c| {
                truthy(Some(c))
                    && room_id(get(c, "id"))
                    && below(get(c, "bp"), LOOT_LIST_MAX)
                    && integer(get(c, "n"))
                    && num(get(c, "n")).is_some_and(|n| (1.0..=LOOT_STACK_MAX).contains(&n))
                    && get(c, "bh").is_none_or(|bh| signature(Some(bh)))
            })
    })
}

fn door_claim(c: &Value) -> bool {
    let Some(c) = c.as_array().filter(|c| c.len() == 3) else {
        return false;
    };
    if !below(Some(&c[0]), VIT_WORD_MAX) {
        return false;
    }
    let (code, n) = (Some(&c[1]), Some(&c[2]));
    if !integer(code) || !num(code).is_some_and(|c| (1.0..=door_step::MERCY).contains(&c)) {
        return false;
    }
    let code = num(code).unwrap_or(0.0);
    if code == door_step::MERCY {
        return is(n, 0.0);
    }
    if code == door_step::EVADE || code == door_step::SAVE {
        return integer(n)
            && num(n).is_some_and(|n| n >= 1.0 && n <= GS_GUARD_REGISTRIES.len() as f64);
    }
    num(n).is_some_and(|n| n > 0.0 && n < GS_VIT_MOST)
}
/// `x ?? []` held to a list of at most `most` entries each passing `ok`.
fn list_of(v: V, most: usize, ok: impl Fn(&Value) -> bool) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::Array(a)) => a.len() <= most && a.iter().all(ok),
        Some(_) => false,
    }
}
pub(crate) fn vit(f: &Value) -> bool {
    let g = |k| get(f, k);
    let pair = |v: V, most: V| (nullish(v) && nullish(most)) || (amount(v) && amount(most));
    if !in_range(g("n"), 1.0, VIT_WORD_MAX - 1.0) || !below(g("w"), VIT_WORD_MAX) {
        return false;
    }
    if !amount(g("h")) || !amount(g("hm")) || !pair(g("m"), g("mm")) || !pair(g("f"), g("fm")) {
        return false;
    }
    if bad_flag(g("rz")) || !cast_number(g("cv")) {
        return false;
    }
    let recipe = |k: &Value| {
        integer(Some(k))
            && num(Some(k))
                .is_some_and(|k| k != 0.0 && (-2_147_483_648.0..=2_147_483_647.0).contains(&k))
    };
    list_of(g("u"), DECLARES_PER_REPORT, |k| {
        among(Some(k), &DECLARE_POTIONS)
    }) && list_of(g("p"), DECLARES_PER_REPORT, recipe)
        && list_of(g("g"), GS_VIT_CLAIMS_MAX, door_claim)
        && list_of(g("it"), DECLARES_PER_REPORT, |k| {
            among(Some(k), &GS_VIT_ITEMS)
        })
        && list_of(g("pl"), DECLARES_PER_REPORT, |k| {
            among(Some(k), &GS_VIT_PLACES)
        })
        && !bad_flag(g("x"))
}

/// sheetSlice.js `wornListOk`: `[id, slot]` pairs, no id and no slot twice.
fn worn_list(v: V) -> bool {
    array(v).is_some_and(|worn| {
        worn.len() <= SHEET_WORN_MAX
            && worn.iter().all(|w| {
                w.as_array().is_some_and(|w| {
                    w.len() == 2 && item_id(Some(&w[0])) && in_range(Some(&w[1]), 0.0, SLOT_MAX)
                })
            })
            && unique(&worn.iter().map(|w| w[0].clone()).collect::<Vec<_>>())
            && unique(&worn.iter().map(|w| w[1].clone()).collect::<Vec<_>>())
    })
}
/// gsWear.js `readGsWear`.
pub(crate) fn wear(f: &Value) -> bool {
    if !in_range(get(f, "q"), 1.0, laws::GS_WEAR_N_MAX) || !worn_list(get(f, "worn")) {
        return false;
    }
    let empty = Vec::new();
    let keep = match get(f, "x") {
        None | Some(Value::Null) => &empty,
        Some(Value::Array(a)) => a,
        Some(_) => return false,
    };
    let slots_ok = keep.len() as f64 <= SLOT_MAX + 1.0
        && keep.iter().all(|s| in_range(Some(s), 0.0, SLOT_MAX))
        && unique(keep);
    let worn = array(get(f, "worn")).map_or(&empty, |w| w);
    slots_ok && !worn.iter().any(|w| keep.iter().any(|k| same(k, &w[1])))
}
pub(crate) fn files_differ(f: &Value) -> bool {
    array(get(f, "f")).is_some_and(|l| {
        !l.is_empty()
            && l.len() <= GS_MARKED_FILES.len()
            && l.iter().all(|n| among_str(Some(n), &GS_MARKED_FILES))
            && unique(l)
    })
}
/// gsTripLaw.js `readGsTrip`.
pub(crate) fn trip(f: &Value) -> bool {
    let pace = get(f, "f").unwrap_or(&Value::Null);
    let pace_ok = if get(f, "f").is_none() {
        true
    } else {
        among(Some(pace), &PACE_STEPS)
    };
    if !pace_ok {
        return false;
    }
    match get(f, "w") {
        None => true,
        w => array(w).is_some_and(|w| {
            !w.is_empty()
                && w.len() <= laws::TRIP_POINTS_MAX
                && w.iter()
                    .all(|p| coords(Some(p), 2, laws::TRIP_POINT_MAX_M, true))
        }),
    }
}

// ---------------------------------------------------------------- the server's frames, as the client reads them

pub(crate) fn fix(f: &Value) -> bool {
    in_range(get(f, "n"), 1.0, MAX_SAFE) && point3(get(f, "p"))
}
pub(crate) fn loot(f: &Value) -> bool {
    let short = |v: V, most: usize| match v {
        None | Some(Value::Null) => true,
        Some(Value::Array(a)) => a.len() <= most,
        Some(_) => false,
    };
    array(get(f, "l")).is_some_and(|l| l.len() <= GS_LOOT_WORDS_MAX)
        && short(get(f, "b"), GS_LOOT_WORDS_MAX)
        && short(get(f, "u"), GS_LOOT_WORDS_MAX)
        && short(get(f, "n"), GS_LOOT_WORDS_MAX)
        && short(get(f, "s"), GS_LOOT_BASES_A_FRAME)
}
pub(crate) fn blow(f: &Value) -> bool {
    served_foe(f)
        && swing_number(get(f, "q"))
        && swing_number(get(f, "sh"))
        && cast_number(get(f, "sp"))
        && num(get(f, "d")).is_some_and(|d| d >= 0.0)
}
pub(crate) fn maul(f: &Value) -> bool {
    let (i, at, d) = (get(f, "i"), get(f, "at"), get(f, "d"));
    let d_ok = num(d).is_some_and(|d| d >= 0.0);
    if !nullish(get(f, "fo")) {
        if !served_foe_of(get(f, "fo"), get(f, "xs")) || nullish(i) == nullish(at) {
            return false;
        }
        return encounter_number(if nullish(i) { at } else { i }) && d_ok;
    }
    encounter_number(i) && encounter_number(at) && num(at) != num(i) && d_ok
}
pub(crate) fn follow_up(f: &Value) -> bool {
    served_foe(f)
        && num(get(f, "d")).is_some_and(|d| d > 0.0 && d <= GS_HIT_DMG_MAX)
        && string(get(f, "w")).is_some_and(|w| !w.is_empty() && js_len(w) <= GS_FOLLOW_UP_WORD_MAX)
}
fn linger_list(v: V) -> bool {
    array(v).is_some_and(|l| {
        l.len() <= GS_LINGER.len()
            && l.iter().all(|r| {
                r.as_array().is_some_and(|r| {
                    r.len() == 2
                        && among(Some(&r[0]), &GS_LINGER)
                        && in_range(Some(&r[1]), 1.0, GS_FX_ROUNDS_MAX)
                })
            })
            && unique(&l.iter().map(|r| r[0].clone()).collect::<Vec<_>>())
    })
}
fn pool_taken(v: V) -> bool {
    nullish(v) || num(v).is_some_and(|n| n > 0.0 && n <= GS_FX_POOL_MAX)
}
fn word(f: &Value) -> bool {
    (nullish(get(f, "w")) || below(get(f, "w"), VIT_WORD_MAX))
        && (nullish(get(f, "ev")) || uint32(get(f, "ev")))
}
fn harm_spell(f: &Value) -> bool {
    let g = |k| get(f, k);
    let own = !nullish(g("bk")) || !nullish(g("bh"));
    let (rf, sp) = (g("rf"), g("sp"));
    if !nullish(rf) && (nullish(sp) || (!is(rf, 0.0) && !is(rf, 1.0))) {
        return false;
    }
    if nullish(sp) && !own {
        return true;
    }
    if !nullish(sp) && own {
        return false;
    }
    if !in_range(g("sl"), 1.0, FOE_LEVEL_MAX) {
        return false;
    }
    if !nullish(sp) {
        return spell_index(sp);
    }
    below(g("bk"), GS_BOOK_MAX) && uint32(g("bh"))
}
fn harm_said(f: &Value) -> bool {
    let sv = get(f, "sv");
    if nullish(sv) {
        return true;
    }
    if nullish(get(f, "sp")) || !nullish(get(f, "rf")) || !object_like(sv) {
        return false;
    }
    let sv = sv.unwrap_or(&Value::Null);
    below(get(sv, "o"), 64.0)
        && pool_taken(get(sv, "m"))
        && pool_taken(get(sv, "f"))
        && linger_list(get(sv, "fx"))
}
pub(crate) fn harm(f: &Value) -> bool {
    let g = |k| get(f, k);
    if !served_foe(f) || !num(g("dmg")).is_some_and(|d| d >= 0.0) {
        return false;
    }
    if !list_of(g("mh"), GS_HARM_HITS_MAX, |h| {
        num(Some(h)).is_some_and(|h| h > 0.0)
    }) {
        return false;
    }
    let poison = integer(g("pt"))
        && num(g("pt")).is_some_and(|p| (HIT_POISON_MIN..=HIT_POISON_MAX).contains(&p));
    if !nullish(g("pt")) && !poison {
        return false;
    }
    if !nullish(g("bp")) && !below(g("bp"), NUMBER_BODY_PARTS) {
        return false;
    }
    let k = g("k");
    if !nullish(k) && string(k) != Some("arrow") {
        return false;
    }
    harm_spell(f) && word(f) && harm_said(f)
}
pub(crate) fn fx(f: &Value) -> bool {
    linger_list(get(f, "l"))
        && pool_taken(get(f, "f"))
        && pool_taken(get(f, "m"))
        && (nullish(get(f, "dmg")) || in_range(get(f, "dmg"), 0.0, GS_HIT_DMG_MAX))
        && word(f)
}
pub(crate) fn vit_down(f: &Value) -> bool {
    let g = |k| get(f, k);
    if !below(g("w"), VIT_WORD_MAX) {
        return false;
    }
    if !nullish(g("d")) {
        return is(g("d"), 1.0) && nullish(g("c"));
    }
    let cut = |n: V| nullish(n) || num(n).is_some_and(|n| n > 0.0 && n < GS_VIT_MOST);
    if (!nullish(g("cm")) || !nullish(g("cf"))) && cut(g("c")) && cut(g("cm")) && cut(g("cf")) {
        return true;
    }
    num(g("c")).is_some_and(|c| c > 0.0 && c < GS_VIT_MOST)
}
pub(crate) fn gain(f: &Value) -> bool {
    let g = |k| get(f, k);
    let amount = |v: V| nullish(v) || in_range(v, 0.0, GS_GAIN_MAX);
    if !amount(g("h")) || !amount(g("f")) || !amount(g("m")) || !amount(g("rn")) {
        return false;
    }
    if !nullish(g("r")) && !among_str(g("r"), &GS_RIDERS) {
        return false;
    }
    if !nullish(g("rn")) && nullish(g("r")) {
        return false;
    }
    !(nullish(g("h")) && nullish(g("f")) && nullish(g("m")) && nullish(g("r")))
}
pub(crate) fn spell(f: &Value) -> bool {
    let n = get(f, "n");
    !nullish(n)
        && cast_number(n)
        && amount(get(f, "c"))
        && (nullish(get(f, "m")) || amount(get(f, "m")))
}
pub(crate) fn files(f: &Value) -> bool {
    array(get(f, "gf")).is_some_and(|l| {
        l.len() <= GS_MARKED_FILES.len()
            && l.iter().all(|p| {
                p.as_array().is_some_and(|p| {
                    p.len() == 2
                        && among_str(Some(&p[0]), &GS_MARKED_FILES)
                        && string(Some(&p[1])).is_some_and(hex16)
                })
            })
    })
}
pub(crate) fn calm(f: &Value) -> bool {
    served_foe(f) && in_range(get(f, "m"), 0.0, FOE_TYPE_MAX) && below(get(f, "s"), GS_SKILL_IDS)
}
pub(crate) fn worn(f: &Value) -> bool {
    if !in_range(get(f, "q"), 1.0, laws::GS_WEAR_N_MAX) {
        return false;
    }
    if is(get(f, "ok"), 1.0) {
        return true;
    }
    is(get(f, "ok"), 0.0)
        && below(get(f, "why"), laws::GS_WEAR_WHY.len() as f64)
        && worn_list(get(f, "worn"))
}
pub(crate) fn kit(f: &Value) -> bool {
    array(get(f, "k")).is_some_and(|l| {
        !l.is_empty()
            && l.len() <= laws::GS_KITS_MAX
            && l.iter().all(|e| {
                e.as_array().is_some_and(|e| {
                    e.len() == 2
                        && who_id(Some(&e[0]))
                        && (e[1].is_null()
                            || e[1].as_array().is_some_and(|r| r.len() <= MAX_LOOK_ITEMS))
                })
            })
    })
}
/// The deed answers: gsDeedLaw.js `readGsDeedAnswer` (pp), `readGsTongueAnswer` (tg), gsBashLaw.js `readGsBashAnswer` (bs).
pub(crate) fn deed_answer(f: &Value) -> bool {
    let g = |k| get(f, k);
    let zero_one = |v: V| is(v, 0.0) || is(v, 1.0);
    let no_ok = g("no").is_none() || is(g("no"), 1.0);
    if !count(g("q")) || !zero_one(g("ok")) || !no_ok {
        return false;
    }
    match string(g("k")) {
        Some("pp") => count_or_absent(g("g")) && num(g("g")).unwrap_or(0.0) <= 6.0,
        Some("tg") => is(g("no"), 1.0) || below(g("s"), laws::DEED_SKILL_SLOTS),
        Some("bs") => zero_one(g("n")),
        _ => false,
    }
}
