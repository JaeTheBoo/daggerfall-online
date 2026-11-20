//! The lines whose Succession waits, and the menu's door to answer it (`src/systems/legacy/waitingHouses.js`).

use super::family::{
    add_child, is_alive, newborn_allowed, person_name, person_of, roll_siblings, set_current, touch, Birth, LookLaw,
};
use super::jsv::{self, g, Value};
use super::store::{leave_birth, load_family, store_family, Storage};
use serde_json::json;

/// The town a member is born in when the line has no seat.
pub const DEFAULT_BIRTH_REGION: &str = "Daggerfall";
pub const DEFAULT_BIRTH_LOC: &str = "Daggerfall";

/// A line whose Succession waits: the family's index in the list, the fallen's and the heirs' indices in its people,
/// and whether a newborn heir may be raised.
#[derive(Clone, Debug, PartialEq)]
pub struct Waiting {
    pub family: usize,
    pub fallen: Option<usize>,
    pub heirs: Vec<usize>,
    pub newborn: bool,
}

fn newborn_offered(fallen: Option<&Value>, settings: Option<&Value>) -> bool {
    jsv::truthy(fallen) && (!jsv::nullish(g(fallen, "retired")) || newborn_allowed(fallen, settings))
}

/// `waitingHouses(families, { played, settings })`: every line whose fall is unanswered, and who may answer it.
/// `played(characterId)` whether a living character of the account plays them.
pub fn waiting_houses(families: &[Value], played: &dyn Fn(&str) -> bool, settings: Option<&Value>) -> Vec<Waiting> {
    let mut out = Vec::new();
    for (fi, family) in families.iter().enumerate() {
        let pend = g(Some(family), "pending");
        if !jsv::truthy(pend)
            || !jsv::nullish(g(Some(family), "ended"))
            || !g(Some(family), "people").is_some_and(Value::is_array)
        {
            continue;
        }
        let fid = g(pend, "fallenId");
        let people = jsv::list(Some(family), "people");
        let mut heirs: Vec<usize> = (0..people.len())
            .filter(|&i| {
                let p = &people[i];
                is_alive(Some(p))
                    && jsv::kind(p) == "member"
                    && jsv::nullish(g(Some(p), "retired"))
                    && !jsv::strict_eq(g(Some(p), "id"), fid)
            })
            .filter(|&i| {
                let cid = g(Some(&people[i]), "characterId");
                !(jsv::truthy(cid) && played(&jsv::s_raw(cid)))
            })
            .collect();
        heirs.sort_by(|&a, &b| {
            let d = jsv::i(g(Some(&people[a]), "gen")) as f64 - jsv::i(g(Some(&people[b]), "gen")) as f64;
            let d = if d == 0.0 { jsv::n(g(Some(&people[a]), "id")) - jsv::n(g(Some(&people[b]), "id")) } else { d };
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        let fallen = jsv::person_ix(family, fid);
        let newborn = newborn_offered(fallen.map(|i| &people[i]), settings);
        if !heirs.is_empty() || newborn {
            out.push(Waiting { family: fi, fallen, heirs, newborn });
        }
    }
    out
}

/// `spareLines(ids, rows)`: the account's lines no living realm character plays.
pub fn spare_lines(ids: &[String], rows: &[Value]) -> Vec<String> {
    let played: Vec<&Value> =
        rows.iter().filter_map(|r| g(Some(r), "lineage")).filter(|v| jsv::truthy(Some(v))).collect();
    ids.iter().filter(|id| !played.iter().any(|p| p.as_str() == Some(id.as_str()))).cloned().collect()
}

/// `spareFamilies({ rows, rowsOk, lineIds, load })`: the spare lines whose record the device holds, or none.
pub fn spare_families(
    rows: Option<&[Value]>,
    rows_ok: bool,
    line_ids: Option<&[String]>,
    load: &dyn Fn(&str) -> Value,
) -> Option<Vec<Value>> {
    let (Some(rows), true, Some(ids)) = (rows, rows_ok, line_ids.filter(|l| !l.is_empty())) else { return None };
    let fams: Vec<Value> = spare_lines(ids, rows).iter().map(|id| load(id)).filter(|f| jsv::truthy(Some(f))).collect();
    (!fams.is_empty()).then_some(fams)
}

/// `withoutLine(ids, id)`.
pub fn without_line(ids: Option<&[String]>, id: &str) -> Option<Vec<String>> {
    ids.map(|l| l.iter().filter(|x| *x != id).cloned().collect())
}

/// `houseWaitsTitle(family)`.
pub fn house_waits_title(family: Option<&Value>) -> String {
    let s = g(family, "surname");
    format!("The house of {} waits", if jsv::truthy(s) { jsv::s_raw(s) } else { "your family".into() })
}

/// `houseWaitsLine(family, fallen)`.
pub fn house_waits_line(family: Option<&Value>, fallen: Option<&Value>) -> String {
    let who = fallen.filter(|f| jsv::truthy(Some(f))).map_or("Its last member".into(), person_name);
    let how =
        if jsv::str_of(g(family, "model")) == Some("enduring") { "has died of their years" } else { "has fallen" };
    format!("{who} {how}, and the house's Succession was never answered. Choose who carries the line on.")
}

/// `heirButtonLabel(p)`.
pub fn heir_button_label(p: &Value) -> String {
    let minor = if jsv::truthy(g(Some(p), "minor")) { " (comes of age)" } else { "" };
    format!("Carry on as {}{minor}", person_name(p))
}

/// `newbornButtonLabel(fallen)`.
pub fn newborn_button_label(fallen: Option<&Value>) -> String {
    let given = g(fallen, "given");
    let name = if jsv::truthy(given) {
        given
    } else if jsv::truthy(g(fallen, "surname")) {
        g(fallen, "surname")
    } else {
        None
    };
    jsv::t("Raise a child of {name} as your heir", &[("name", json!(jsv::s(name)))])
}

fn fail(why: &str) -> Value {
    json!({ "ok": false, "why": why })
}

/// `takeUpLine({ storage, tab, familyId, personId, now, newborn, settings, rng })`: the Succession's choice made from
/// the menu. Answers `{ ok: true, family, heirId, place }` or `{ ok: false, why }`.
#[allow(clippy::too_many_arguments)]
pub fn take_up_line(
    storage: &mut dyn Storage,
    tab: &mut dyn Storage,
    family_id: &str,
    person_id: Option<&Value>,
    now: f64,
    newborn: bool,
    birth: &mut Birth,
    look_law: LookLaw,
) -> Value {
    let mut family = load_family(storage, family_id, look_law);
    if family.is_null() {
        return fail(
            "That house is not on this device. Play any character on this account online once, then try again.",
        );
    }
    let base = jsv::n(g(Some(&family), "rev"));
    let fallen_id = g(g(Some(&family), "pending"), "fallenId").cloned();
    let heir: Option<usize> = if newborn {
        let fallen = person_of(&family, fallen_id.as_ref());
        if !jsv::truthy(g(Some(&family), "pending")) || !newborn_offered(fallen, birth.settings) {
            return fail("No heir can be raised for that house.");
        }
        let fid = g(fallen, "id").cloned();
        let at = g(g(Some(&family), "pending"), "at").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0));
        birth.at = at;
        let (ix, _, _) = add_child(&mut family, fid.as_ref(), birth);
        let hid = g(Some(&family["people"][ix]), "id").cloned();
        roll_siblings(&mut family, hid.as_ref(), birth);
        Some(ix)
    } else {
        jsv::person_ix(&family, person_id)
    };
    let ok = heir.is_some_and(|h| {
        let p = &family["people"][h];
        is_alive(Some(p))
            && jsv::kind(p) == "member"
            && jsv::nullish(g(Some(p), "retired"))
            && !jsv::strict_eq(g(Some(p), "id"), fallen_id.as_ref())
    });
    let Some(h) = heir.filter(|_| ok) else { return fail("That member of the family cannot take up the line.") };
    let hp = jsv::person_mut(&mut family, h);
    jsv::set(hp, "minor", json!(false));
    jsv::set(hp, "characterId", Value::Null);
    let hid = g(Some(hp), "id").cloned().unwrap_or(Value::Null);
    set_current(&mut family, &hid);
    touch(&mut family);
    if store_family(storage, &mut family, Some(base), look_law).is_none() {
        return fail("The family record could not be saved on this device. Free some space and try again.");
    }
    let seat = g(Some(&family), "seat");
    let place = if jsv::truthy(g(seat, "region")) && jsv::truthy(g(seat, "loc")) {
        seat.cloned().unwrap_or(Value::Null)
    } else {
        json!({ "region": DEFAULT_BIRTH_REGION, "loc": DEFAULT_BIRTH_LOC })
    };
    let mut b = json!({
        "familyId": g(Some(&family), "id"),
        "personId": hid,
        "region": g(Some(&place), "region"),
        "loc": g(Some(&place), "loc"),
        "estate": 0,
    });
    if newborn {
        jsv::set(&mut b, "newborn", json!(true));
    }
    if !leave_birth(tab, &b, now) {
        return fail("The new heir could not be saved in this window. Try again.");
    }
    let mut pl = json!({ "region": g(Some(&place), "region"), "loc": g(Some(&place), "loc") });
    if jsv::is_int(g(Some(&place), "mapId")) {
        jsv::set(&mut pl, "mapId", g(Some(&place), "mapId").cloned().unwrap_or(Value::Null));
    }
    json!({ "ok": true, "family": family, "heirId": hid, "place": pl })
}
