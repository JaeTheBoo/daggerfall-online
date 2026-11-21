//! The recap's numbers as the breach's director counts them (`src/net/eliteGates/egTally.js`): each member's part in a
//! Court (its damage chart at the lord's fall) and each member's damage and healing over the whole breach. The breach
//! record is the JSON the director keeps; these laws change it in place as the JS does.

use serde_json::{json, Map, Value};

use dfo_events::gate::brain::{heal_ref, HEAL_DEPTH_X, HEAL_REFILL_S};

use crate::js::{to_int32, to_number, truthy};
use crate::net::v::{num, round};

/// `EG_TALLY_ROWS`: the most rows a chart or a tally carries.
pub const EG_TALLY_ROWS: usize = 8;
const T_D: usize = 0;
const T_L: usize = 1;
const T_H: usize = 2;
const T_B: usize = 3;
const T_F: usize = 4;
const T_HL: usize = 5;

/// `whole`: `Math.max(0, Math.round(v || 0))`.
fn whole(v: Option<&Value>) -> f64 {
    let x = if truthy(v) { to_number(v) } else { 0.0 };
    crate::js::max(0.0, round(x))
}

fn add(v: &mut Value, k: &str, by: f64) {
    if let Value::Object(m) = v {
        let was = match m.get(k) {
            None | Some(Value::Null) => 0.0,
            x => to_number(x),
        };
        m.insert(k.into(), num(was + by));
    }
}

/// `rowOf`: the member's row of the chart, made empty on first use. None when `tl` is no object.
fn row_of<'a>(f: &'a mut Value, sub: &str) -> Option<&'a mut Vec<Value>> {
    let tl = f.get_mut("tl")?.as_object_mut()?;
    let r = tl.entry(sub).or_insert(Value::Null);
    if r.is_null() {
        *r = json!([0, 0, 0, 0, 0, 0]);
    }
    r.as_array_mut()
}

/// Sets cell `i` of a row to `with(its value)`.
fn bump(r: &mut [Value], i: usize, with: impl Fn(f64) -> f64) {
    if let Some(slot) = r.get_mut(i) {
        *slot = num(with(to_number(Some(slot))));
    }
}

/// `egTallyWake`: a Court's fight lays its chart.
pub fn eg_tally_wake(f: Option<&mut Value>, kind: &str) {
    if let Some(Value::Object(m)) = f {
        if kind == "court" {
            m.insert("tl".into(), Value::Object(Map::new()));
        }
    }
}

/// `egTallyBlow`: a blow the director believed (`got`, on a lord's body when `lord`).
pub fn eg_tally_blow(m: Option<&mut Value>, f: Option<&mut Value>, sub: &str, got: f64, lord: bool) {
    let Some(m) = m.filter(|m| truthy(Some(m))) else { return };
    if !(got > 0.0) || !got.is_finite() {
        return;
    }
    add(m, "dt", got);
    let Some(f) = f.filter(|f| truthy(f.get("tl"))) else { return };
    let Some(r) = row_of(f, sub) else { return };
    bump(r, T_D, |x| x + got);
    if lord {
        bump(r, T_L, |x| x + got);
    }
    bump(r, T_H, |x| x + 1.0);
    bump(r, T_B, |x| crate::js::max(x, got));
}

/// `egTallyFall`: a member fell in the hall, counted on a Court's chart.
pub fn eg_tally_fall(f: Option<&mut Value>, sub: &str) {
    let Some(f) = f.filter(|f| truthy(f.get("tl"))) else { return };
    if let Some(r) = row_of(f, sub) {
        bump(r, T_F, |x| x + 1.0);
    }
}

fn finite_or(v: Option<&Value>, d: f64) -> f64 {
    v.and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(d)
}

/// `egTallyHeal`: what companions' spells healed in `sub` (`pairs` of `[healer, points]`), believed within `sub`'s
/// heal bucket and credited to each healer in the breach. Answers the points believed.
pub fn eg_tally_heal(b: &mut Value, sub: &str, pairs: &Value, now: f64) -> f64 {
    let Some(m) = b.get("mem").and_then(|mm| mm.get(sub)).filter(|m| truthy(Some(m))) else { return 0.0 };
    if !truthy(m.get("in")) || truthy(m.get("forsaken")) || truthy(b.get("end")) {
        return 0.0;
    }
    let Some(pairs) = pairs.as_array() else { return 0.0 };
    let r = heal_ref(to_number(m.get("lv")));
    let depth = HEAL_DEPTH_X * r;
    let hb_at = finite_or(m.get("hbAt"), now);
    let mut hb = crate::js::min(
        depth,
        finite_or(m.get("hb"), depth) + (crate::js::max(0.0, now - hb_at) / 1000.0) * (r / HEAL_REFILL_S),
    );
    let mut all = 0.0;
    let mut credits: Vec<(String, f64)> = Vec::new();
    for p in pairs {
        let by = crate::js::template_string(p.get(0));
        let n = p.get(1).and_then(Value::as_f64).unwrap_or(f64::NAN);
        let q = b.get("mem").and_then(|mm| mm.get(&by)).filter(|q| truthy(Some(q)));
        if !q.is_some_and(|q| truthy(q.get("in")))
            || (by == sub && p.get(0).is_some_and(Value::is_string))
            || !n.is_finite()
            || !(n > 0.0)
        {
            continue;
        }
        let got = crate::js::max(0.0, crate::js::min(n, hb));
        if !(got > 0.0) {
            continue;
        }
        hb -= got;
        credits.push((by, got));
        all += got;
    }
    if let Some(m) = b.get_mut("mem").and_then(|mm| mm.get_mut(sub)).and_then(Value::as_object_mut) {
        m.insert("hb".into(), num(hb));
        m.insert("hbAt".into(), num(now));
    }
    for (by, got) in credits {
        if let Some(q) = b.get_mut("mem").and_then(|mm| mm.get_mut(&by)) {
            add(q, "ht", got);
        }
        if let Some(f) = b.get_mut("F").filter(|f| truthy(f.get("tl"))) {
            if let Some(r) = row_of(f, &by) {
                bump(r, T_HL, |x| x + got);
            }
        }
    }
    all
}

/// `egChartOf`: the Court's chart at its lord's fall, `[sub, level, dealt, on the lord, blows, heaviest, falls,
/// healed]` rows, most dealt first. Empty outside a Court.
pub fn eg_chart_of(b: Option<&Value>) -> Value {
    let Some(b) = b else { return json!([]) };
    let Some(f) = b.get("F").filter(|f| truthy(f.get("tl"))) else { return json!([]) };
    let tl = &f["tl"];
    let mem = &b["mem"];
    let order: Vec<String> = b
        .get("co")
        .and_then(Value::as_array)
        .map(|co| co.iter().map(|c| crate::js::template_string(c.get("sub"))).collect())
        .unwrap_or_default();
    let live = |s: &str| {
        let m = &mem[s];
        truthy(m.get("in")) && truthy(m.get("alive")) && !truthy(m.get("home"))
    };
    let mut rows: Vec<Vec<Value>> = Vec::new();
    for s in &order {
        if !truthy(mem.get(s)) || !(truthy(tl.get(s)) || live(s)) {
            continue;
        }
        let zero = json!([0, 0, 0, 0, 0, 0]);
        let r = match tl.get(s) {
            None | Some(Value::Null) => &zero,
            Some(r) => r,
        };
        let g = |k: usize| r.get(k);
        let lv = crate::js::max(1.0, f64::from(to_int32(to_number(mem[s].get("lv")))));
        rows.push(vec![
            json!(s),
            num(lv),
            num(whole(g(T_D))),
            num(whole(g(T_L))),
            num(f64::from(to_int32(to_number(g(T_H))))),
            num(whole(g(T_B))),
            num(f64::from(to_int32(to_number(g(T_F))))),
            num(whole(g(T_HL))),
        ]);
    }
    // ties in the company's order: indexOf finds a sub's first place
    let first = |s: &Value| order.iter().position(|o| Some(o.as_str()) == s.as_str()).unwrap_or(usize::MAX);
    dfo_js::sort_by(&mut rows, |a, b| {
        ({
            let d = to_number(b.get(2)) - to_number(a.get(2));
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| first(&a[0]).cmp(&first(&b[0])))
        }) as i8 as f64
    });
    Value::Array(rows.into_iter().take(EG_TALLY_ROWS).map(Value::Array).collect())
}

/// `egTalliesOf`: every entrant in the company's order, `[sub, dealt, healed]`.
pub fn eg_tallies_of(b: Option<&Value>) -> Value {
    let Some(b) = b else { return json!([]) };
    let mem = &b["mem"];
    let rows = b.get("co").and_then(Value::as_array).into_iter().flatten().filter_map(|c| {
        let sub = crate::js::template_string(c.get("sub"));
        let m = mem.get(&sub)?;
        truthy(m.get("in")).then(|| json!([sub, num(whole(m.get("dt"))), num(whole(m.get("ht")))]))
    });
    Value::Array(rows.take(EG_TALLY_ROWS).collect())
}
