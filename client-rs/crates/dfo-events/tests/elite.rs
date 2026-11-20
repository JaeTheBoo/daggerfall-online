//! The Elite Breach and the elite foes held to the JS: every case of `conformance/fixtures/events/elite.json`.

mod common;
use common::{check, f, num};

use dfo_events::elite::{clock, floor, foes, frag, law, link, lords, pay, run, shape, span, spire, text, vestige};
use serde_json::{json, Map, Value};

const MIN_CASES: usize = 3200;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn opt_s(v: &Value) -> Option<&str> {
    v.as_str()
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}
fn pairs(v: &Value) -> Vec<(f64, f64)> {
    v.as_array().map(|a| a.iter().map(|p| (f(&p[0]), f(&p[1]))).collect()).unwrap_or_default()
}
fn obj(kv: Vec<(&str, Value)>) -> Value {
    Value::Object(kv.into_iter().map(|(k, v)| (k.to_string(), v)).collect::<Map<_, _>>())
}
fn nv(x: f64) -> Value {
    num(x)
}
fn nvs(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|x| num(*x)).collect())
}
fn strs(xs: &[&str]) -> Value {
    json!(xs)
}
fn opt_v<T>(o: Option<T>, g: impl FnOnce(T) -> Value) -> Value {
    o.map_or(Value::Null, g)
}

fn rec(v: &Value) -> law::BreachRec {
    let n = |k: &str| v.get(k).map_or(f64::NAN, f);
    law::BreachRec {
        opened_at: n("openedAt"),
        end_at: n("endAt"),
        why: v.get("why").and_then(Value::as_str).map(str::to_string),
        woke_at: n("wokeAt"),
    }
}
fn count(v: &Value) -> law::Count {
    law::Count { left: f(&v["left"]), at: f(&v["at"]) }
}
fn count_v(c: law::Count) -> Value {
    obj(vec![("left", nv(c.left)), ("at", nv(c.at))])
}
fn plan_v(p: &[law::HallPlan]) -> Value {
    Value::Array(p.iter().map(|h| json!({"kind": h.kind, "variant": h.variant, "twist": h.twist})).collect())
}
fn lord_v(l: &law::Lord) -> Value {
    let mut m = vec![
        ("key", json!(l.key)),
        ("name", json!(l.name)),
        ("epithet", json!(l.epithet)),
        ("band", json!(l.band)),
        ("mobile", json!(l.mobile)),
        ("scale", json!(l.scale)),
        ("el", json!(l.el)),
        ("ground", json!(l.ground)),
    ];
    if l.valk {
        m.push(("valk", json!(1)));
    }
    if l.fly {
        m.push(("fly", json!(1)));
    }
    m.push(("motif", json!(l.motif)));
    obj(m)
}
fn decree_v(d: &law::Decree) -> Value {
    let mut m = vec![
        ("id", json!(d.id)),
        ("key", json!(d.key)),
        ("fam", json!(d.fam)),
        ("name", json!(d.name)),
        ("line", json!(d.line)),
    ];
    if let Some(l) = d.law {
        m.push(("law", Value::Array(l.iter().map(|r| obj(r.iter().map(|(k, v)| (*k, json!(v))).collect())).collect())));
    }
    obj(m)
}
fn by_key<T>(keys: &[&str], g: impl Fn(&str) -> T, h: impl Fn(T) -> Value) -> Value {
    obj(keys.iter().map(|k| (*k, h(g(k)))).collect())
}

fn law_tables() -> Value {
    let name_keys = [
        "yard",
        "span",
        "proving",
        "rampart",
        "court",
        "athenaeum",
        "deepway",
        "brink",
        "scriptorium",
        "riftyard",
        "wellspring",
        "muster",
        "holdfast",
        "wellmouth",
        "siege",
        "fallingwall",
        "winch",
        "gauntlet",
        "forgebridge",
    ];
    let obj_keys = [
        "yard",
        "riftyard",
        "wellspring",
        "muster",
        "holdfast",
        "wellmouth",
        "rampart",
        "siege",
        "fallingwall",
        "winch",
        "gauntlet",
        "forgebridge",
        "span",
        "proving",
        "court",
        "athenaeum",
        "deepway",
        "brink",
        "scriptorium",
    ];
    let step_keys = [
        "drift", "beat", "riser", "crumble", "still", "ledge", "gust", "rail", "pend", "vent", "drop", "moon", "drum",
        "bone", "sink", "slag",
    ];
    obj(vec![
        (
            "bands",
            Value::Array(
                law::EG_BANDS
                    .iter()
                    .map(|b| json!({"key": b.key, "name": b.name, "aspect": b.aspect, "el": b.el}))
                    .collect(),
            ),
        ),
        ("bandNames", strs(&law::EG_BAND_NAMES)),
        ("kinds", strs(&law::EG_HALL_KINDS)),
        ("variants", json!({"yard": law::EG_YARD_VARIANTS, "rampart": law::EG_RAMPART_VARIANTS})),
        ("hallNames", by_key(&name_keys, law::eg_hall_name, |v| json!(v))),
        ("objectives", by_key(&obj_keys, law::eg_objective, |v| json!(v))),
        (
            "weights",
            Value::Array(
                law::EG_KIND_WEIGHTS
                    .iter()
                    .map(|w| json!({"yard": w[0], "rampart": w[1], "proving": w[2], "athenaeum": w[3]}))
                    .collect(),
            ),
        ),
        ("twists", strs(&law::EG_TWISTS)),
        ("twistOn", by_key(&law::EG_TWISTS, law::eg_twist_on, |v| json!(v))),
        ("twistNames", by_key(&law::EG_TWISTS, law::eg_twist_name, |v| json!(v))),
        ("twistLines", by_key(&law::EG_TWISTS, law::eg_twist_line, |v| json!(v))),
        ("lords", obj(law::EG_LORDS.iter().map(|l| (l.key, lord_v(l))).collect())),
        ("bandLords", json!(law::EG_BAND_LORDS)),
        ("valk", strs(&law::EG_VALKYNAZ)),
        (
            "champions",
            Value::Array(
                law::EG_CHAMPIONS
                    .iter()
                    .map(|c| json!({"key": c.key, "name": c.name, "sig": c.sig, "title": c.title}))
                    .collect(),
            ),
        ),
        ("decrees", Value::Array(law::EG_DECREES.iter().map(decree_v).collect())),
        ("families", strs(&law::EG_DECREE_FAMILIES)),
        ("proclamations", strs(&law::EG_PROCLAMATIONS)),
        ("xKeys", strs(&law::EG_LAW_X_KEYS)),
        ("step", by_key(&step_keys, law::eg_step, |v| v.map_or(Value::Null, |(w, d)| json!({"w": w, "d": d})))),
        ("bandPieces", json!(law::EG_BAND_PIECES)),
        ("brink", nvs(&law::EG_BRINK_HALLS)),
        ("openEnds", strs(&law::EG_OPEN_ENDS)),
        ("tollKinds", strs(&law::EG_TOLL_KINDS)),
        ("fragKits", strs(&law::EG_FRAG_KITS)),
    ])
}

fn law_consts() -> Value {
    use law::*;
    obj(vec![
        ("EG_SPEC", nv(EG_SPEC)),
        ("EG_ASCENT_LAW", nv(EG_ASCENT_LAW)),
        ("EG_WAYS_LAW", nv(EG_WAYS_LAW)),
        ("EG_HERO_LAW", nv(EG_HERO_LAW)),
        ("EG_DECREE_LAW", nv(EG_DECREE_LAW)),
        ("EG_PARTY_MAX", json!(EG_PARTY_MAX)),
        ("EG_GAME_MIN_MS", nv(EG_GAME_MIN_MS)),
        ("EG_RISE_MS", nv(EG_RISE_MS)),
        ("EG_SEALED_MS", nv(EG_SEALED_MS)),
        ("EG_ADMIT_MAX_MS", nv(EG_ADMIT_MAX_MS)),
        ("EG_COUNT_START_MS", nv(EG_COUNT_START_MS)),
        ("EG_REDOUBT_HOLD_MS", nv(EG_REDOUBT_HOLD_MS)),
        ("EG_COUNT_CAP_MS", nv(EG_COUNT_CAP_MS)),
        ("EG_LAST_WORD_MIN", nv(EG_LAST_WORD_MIN)),
        ("EG_LAST_WORD_MS", nv(EG_LAST_WORD_MS)),
        ("EG_REST_MS", nv(EG_REST_MS)),
        ("EG_CLOSING_COUNT_MS", nv(EG_CLOSING_COUNT_MS)),
        ("EG_ARRIVE_MAX_MS", nv(EG_ARRIVE_MAX_MS)),
        ("EG_GATHER_MS", nv(EG_GATHER_MS)),
        ("EG_CLOSING_FIGHT_MS", nv(EG_CLOSING_FIGHT_MS)),
        ("EG_CLOSING_SPAN_MS", nv(EG_CLOSING_SPAN_MS)),
        ("EG_DOOR_REACH_M", nv(EG_DOOR_REACH_M)),
        ("EG_LATE_HALLS", nv(EG_LATE_HALLS)),
        ("EG_LATE_ARRIVE_MS", nv(EG_LATE_ARRIVE_MS)),
        ("EG_TOLL_STEP", nv(EG_TOLL_STEP)),
        ("EG_TOLL_QUARTERS", nv(EG_TOLL_QUARTERS)),
        ("EG_TOLL_WAIVE_MS", nv(EG_TOLL_WAIVE_MS)),
        ("EG_WAKE_RING_MS", nv(EG_WAKE_RING_MS)),
        ("EG_CAST_BACK_LOSS", nv(EG_CAST_BACK_LOSS)),
        ("EG_CAST_BACK_FLOOR", nv(EG_CAST_BACK_FLOOR)),
        ("EG_VOID_Y", nv(EG_VOID_Y)),
        ("EG_ABSENT_TRIAL_MS", nv(EG_ABSENT_TRIAL_MS)),
        ("EG_HALL_PITCH", nv(EG_HALL_PITCH)),
        ("EG_HALL_LEN_MAX", nv(EG_HALL_LEN_MAX)),
        ("EG_PILLAR_UP_CM", nv(EG_PILLAR_UP_CM)),
        ("EG_PERCH_UP_CM", nv(EG_PERCH_UP_CM)),
        ("EG_SINK_LOW_CM", nv(EG_SINK_LOW_CM)),
        ("EG_WAYSTONE_EVERY_M", nv(EG_WAYSTONE_EVERY_M)),
        ("EG_WALL_FALL_AFTER_MS", nv(EG_WALL_FALL_AFTER_MS)),
        ("EG_WALL_FALL_MPS", nv(EG_WALL_FALL_MPS)),
        ("EG_BELT_MPS", nv(EG_BELT_MPS)),
        ("EG_VENT_WARN_MS", nv(EG_VENT_WARN_MS)),
        ("EG_VENT_FIRE_MS", nv(EG_VENT_FIRE_MS)),
        ("EG_VENT_PCT", nv(EG_VENT_PCT)),
        ("EG_LAW_UNIT", nv(EG_LAW_UNIT)),
        ("EG_DECREES_MAX", json!(EG_DECREES_MAX)),
        ("EG_OPEN", json!(EG_OPEN)),
        ("EG_FORK_FROM_C", nv(EG_FORK_FROM_C)),
        ("EG_ROAD", json!({"high": EG_ROAD_HIGH, "low": EG_ROAD_LOW, "side": EG_ROAD_SIDE})),
    ])
}

fn text_v() -> Value {
    use text::*;
    let (a, b) = ("A", "B");
    obj(vec![
        ("name", json!(NAME)),
        ("keyName", json!(KEY_NAME)),
        ("keyLine", json!(KEY_LINE)),
        ("cold", json!(COLD)),
        ("sky", json!(SKY)),
        ("near", json!(NEAR)),
        ("held", json!(HELD)),
        ("shut", json!(SHUT)),
        (
            "holds",
            json!({"busy": HOLDS_BUSY, "duel": HOLDS_DUEL, "siege": HOLDS_SIEGE, "enemies": HOLDS_ENEMIES, "journey": HOLDS_JOURNEY}),
        ),
        ("water", json!(WATER)),
        ("aboard", json!(ABOARD)),
        ("within", json!(within(a))),
        ("room", json!(ROOM)),
        ("startHall", json!(START_HALL)),
        ("startRedoubt", json!(start_redoubt(a, b))),
        ("stake", json!(stake(a))),
        ("without", json!(without(a))),
        ("questDue", json!(QUEST_DUE)),
        ("notStart", json!(not_start(a))),
        ("wager", json!(wager(a))),
        ("wagerDone", json!(WAGER_DONE)),
        ("wagerFamily", json!(WAGER_FAMILY)),
        ("wagerFull", json!(WAGER_FULL)),
        ("plaqueSub", json!(PLAQUE_SUB)),
        ("company", json!(company(a))),
        ("sight", json!(SIGHT)),
        ("rust", json!(RUST)),
        ("noKeys", json!(NO_KEYS)),
        ("guest", json!(GUEST)),
        ("opening", json!(OPENING)),
        ("call", json!(call(a))),
        ("answer", json!(answer(a))),
        ("sealed", json!(sealed(a))),
        ("opens", json!(OPENS)),
        ("late", json!(late(a))),
        ("outside", json!(outside(a))),
        ("indoors", json!(INDOORS)),
        ("gather", json!(gather(a, b))),
        ("wakes", json!(WAKES)),
        ("door", json!(DOOR)),
        ("pulled", json!(PULLED)),
        ("count", json!(count(a))),
        ("torn", json!(TORN)),
        ("falls", json!(falls(a))),
        ("fallen", json!(FALLEN)),
        ("castBack", json!(CAST_BACK)),
        ("redoubt", json!(redoubt(a))),
        ("redoubtSub", json!(redoubt_sub(a))),
        ("rest", json!(REST)),
        ("descend", json!(DESCEND)),
        ("wayHome", json!(WAY_HOME)),
        ("walkHome", json!(WALK_HOME)),
        ("ended", json!(ENDED)),
        ("rehearsal", json!(REHEARSAL)),
        ("rehearsalDone", json!(REHEARSAL_DONE)),
        ("noSave", json!(NO_SAVE)),
        ("noMap", json!(NO_MAP)),
        ("noRest", json!(NO_REST)),
        ("noRecall", json!(NO_RECALL)),
        ("noCompanions", json!(NO_COMPANIONS)),
        ("wagerNone", json!(wager(""))),
    ])
}

fn hall_specs() -> Vec<Value> {
    // the fixture's four hall specs, as the JS writes them (`floor.view` checks they read the same)
    let sq = json!([[-5, -5], [5, -5], [5, 5], [-5, 5]]);
    let concave = json!([[0, 0], [10, 0], [10, 10], [5, 3], [0, 10]]);
    vec![
        json!({"law": 9, "kind": "span", "fl": [{"t": "p", "poly": sq, "y": 0}, {"t": "d", "x": 20, "z": 0, "r": 4, "y": 5}, {"t": "l", "ax": 0, "az": 20, "bx": 10, "bz": 30, "hw": 1.5}],
            "arrive": {"x": 0, "z": -20, "r": 3}, "end": {"x": 0, "z": 40, "r": 3, "y": 2}, "islands": [{"x": 30, "z": 30, "r": 2, "y": 1}],
            "discs": [{"x": -20, "z": 0, "r": 2, "role": "pillar"}, {"x": -30, "z": 0, "r": 2}],
            "steps": [{"i": 0, "kind": "drift", "x": 0, "y": 0, "z": 50, "w": 3, "d": 2.4, "amp": 2, "period": 4, "phase": 0.5},
                {"i": 1, "kind": "rail", "x": 3, "y": 1, "z": 60, "w": 3, "d": 3, "amp": 1.5, "period": 3, "phase": 0},
                {"i": 2, "kind": "drum", "x": 0, "y": 2, "z": 70, "w": 3, "d": 3, "amp": 1, "period": 5, "phase": 1},
                {"i": 7, "kind": "drift", "x": 0, "y": 0, "z": 80, "w": 3, "d": 3, "amp": 1, "period": 2, "phase": 0}],
            "alcoves": [{"x": 5, "z": 1, "y": 0}], "x0": 1500, "variant": "fallingwall", "walk": {"z0": 3}}),
        json!({"v": 6, "kind": "yard", "fl": [{"t": "p", "poly": concave}, {"t": "d", "x": 0, "z": 0, "r": 6}], "arrive": {"x": 0, "z": 0, "r": 2}, "x0": 0}),
        json!({"law": 10, "kind": "court", "fl": [{"t": "d", "x": 0, "z": 0, "r": 12, "y": 0}, {"t": "d", "x": 0, "z": 0, "r": 5, "y": 6}],
            "discs": [{"x": 0, "z": 0, "r": 12, "y": 0}], "alcoves": [{"x": 0, "y": 0, "z": 12}, {"x": 11.7, "y": 0, "z": 2.6}, {"x": 3, "y": 5, "z": 11}],
            "frags": [{"cls": "chamber", "x": 0, "z0": -20, "z1": 20}], "end": {"x": 0, "z": 10, "r": 2}}),
        json!({"law": 10, "kind": "court", "fl": [], "discs": [{"x": 0, "z": 0, "r": 12, "y": 0}], "alcoves": [{"x": 11.7, "y": 0, "z": 2.6}]}),
    ]
}

fn piece_v(p: &shape::FightPiece) -> Value {
    match &p.kind {
        shape::PieceKind::Poly(poly) => json!({"t": "p", "poly": poly, "y": p.y}),
        shape::PieceKind::Disc { x, z, r } => json!({"t": "d", "x": x, "z": z, "r": r, "y": p.y}),
        shape::PieceKind::Lane { ax, az, bx, bz, hw } => {
            json!({"t": "l", "ax": ax, "az": az, "bx": bx, "bz": bz, "hw": hw, "y": p.y})
        }
    }
}
/// The view's pieces as the JS writes them: an added disc carries its role as `g`, and a piece's own `y` only when it has one.
fn view_v(spec: &Value, view: &[shape::FightPiece]) -> Value {
    let own = spec["fl"].as_array().cloned().unwrap_or_default();
    let mut out: Vec<Value> = own.clone();
    let mut extra: Vec<Value> = Vec::new();
    if spec["kind"] == "span" {
        for d in spec["islands"].as_array().into_iter().flatten() {
            extra.push(json!("island"));
            let _ = d;
        }
        for k in ["arrive", "end"] {
            if spec[k].is_object() {
                extra.push(json!("plate"));
            }
        }
    }
    for d in spec["discs"].as_array().into_iter().flatten() {
        if let Some(r @ ("pillar" | "winch")) = d["role"].as_str() {
            extra.push(json!(r));
        }
    }
    for (p, g) in view[own.len()..].iter().zip(extra) {
        let mut v = piece_v(p);
        v["g"] = g;
        out.push(v);
    }
    Value::Array(out)
}

fn hazard_part_v(p: &frag::HazardPart) -> Value {
    json!({"sh": p.sh.to_json(), "st": p.st, "k": num(p.k), "key": p.key, "pct": p.pct, "el": p.el, "aim": p.aim})
}

fn step_piece(st: &span::Step, t: f64) -> Value {
    let q = span::eg_piece_at(st, t);
    let slag = |k: f64| {
        let (stt, kk) = span::eg_slag_state(st, k, t);
        json!({"st": stt, "k": num(kk)})
    };
    let (tell, fire) = span::eg_vent_state(st, t);
    let pa = span::eg_pend_at(st, t);
    let hits: Vec<bool> = [[0.0, 1.0, 10.0], [2.0, 1.0, 8.7], [-2.5, 1.5, 8.7], [0.0, 3.0, 8.7], [0.0, -1.0, 8.7]]
        .iter()
        .map(|[x, y, z]| span::eg_pend_hits(st, t, *x, *y, *z, span::EG_PEND_BODY_H))
        .collect();
    let amp = if st.amp.is_nan() { 0.0 } else { st.amp };
    let per = if st.period.is_nan() { 0.0 } else { st.period };
    let ph = if st.phase.is_nan() { 0.0 } else { st.phase };
    json!([
        {"dx": num(q.dx), "dz": num(q.dz), "solid": q.solid},
        num(span::eg_beat_at(st, t)),
        slag(0.0),
        slag(1.0),
        num(span::eg_slag_x(st, 0.0)),
        num(span::eg_slag_x(st, 1.0)),
        {"tell": num(tell), "fire": fire},
        {"x": num(pa[0]), "z": num(pa[1])},
        hits,
        span::eg_in_vent_disc(st, 1.0, 10.5),
        span::eg_in_vent_disc(st, 2.0, 11.2),
        num(span::eg_tri_at(amp, per, ph, t)),
        num(span::eg_moon_beam_z(st, t)),
        num(span::eg_drift_dx(st, t)),
    ])
}

fn blow_order(a: &[Value]) -> Value {
    let blows: Vec<shape::Blow> = a[0].as_array().unwrap().iter().map(shape::Blow::from_json).collect();
    let me = a[1].as_array().map(|m| [f(&m[0]), f(&m[1])]);
    let lords = nums(&a[3]);
    let aimed = nums(&a[5]);
    let out =
        shape::eg_shape_order(&blows, me, f(&a[2]), &lords, a[4].as_u64().unwrap() as usize, |b| aimed.contains(&b.i));
    nvs(&out.iter().map(|b| b.i).collect::<Vec<_>>())
}

fn mates(v: &Value) -> Vec<vestige::Mate> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|m| vestige::Mate { sub: s(&m["sub"]).into(), vs: pairs(&m["vs"]), x: f(&m["x"]), z: f(&m["z"]) })
        .collect()
}

fn vestige_tables() -> Value {
    let v: Vec<Value> = vestige::EG_VESTIGES
        .iter()
        .map(|v| {
            let mut m = vec![
                ("id", json!(v.id)),
                ("key", json!(v.key)),
                ("fam", json!(v.fam)),
                ("name", json!(v.name)),
                ("v", nvs(&v.v)),
            ];
            if let Some(x) = v.x {
                m.push(("x", nvs(&x)));
            }
            m.push(("by", json!(v.by)));
            if let Some(a) = v.aura {
                m.push(("aura", json!(a)));
            }
            m.push(("line", json!([(v.line)(v.v[0]), (v.line)(v.v[1]), (v.line)(v.v[2])])));
            obj(m)
        })
        .collect();
    let fams = vestige::EG_V_FAMILIES;
    obj(vec![
        ("v", Value::Array(v)),
        (
            "m",
            Value::Array(
                vestige::EG_MASTERIES
                    .iter()
                    .map(|m| json!({"id": m.id, "key": m.key, "fam": m.fam, "name": m.name, "line": m.line}))
                    .collect(),
            ),
        ),
        ("cap", by_key(&fams, vestige::eg_capstone, |c| c.map_or(Value::Null, |(n, l)| json!({"name": n, "line": l})))),
        ("fam", by_key(&fams, vestige::eg_v_family_name, |v| json!(v))),
        (
            "acc",
            Value::Array(
                vestige::EG_ACCORDS
                    .iter()
                    .map(|a| json!({"key": a.key, "name": a.name, "a": a.a, "b": a.b, "line": a.line}))
                    .collect(),
            ),
        ),
        (
            "k",
            nvs(&[
                vestige::EG_HYMN_MS,
                vestige::EG_WALL_X,
                vestige::EG_ECHO_Q,
                vestige::EG_SPIREBRIDGE_ID,
                vestige::EG_BLOODIED_UNDER,
                vestige::EG_BUCKET_X_MAX,
            ]),
        ),
    ])
}

fn lords_tables() -> Value {
    let kinds: Vec<Value> = lords::EG_LEGION_KINDS
        .iter()
        .map(|k| json!({"id": k.id, "key": k.key, "name": k.name, "plural": k.plural, "r": k.r, "h": k.h, "speed": k.speed, "hpS": k.hp_s, "mob": k.mob, "scale": k.scale, "hover": k.hover}))
        .collect();
    obj(vec![
        ("obj", obj(lords::EG_OBJ.iter().enumerate().map(|(i, k)| (*k, json!(i))).collect())),
        ("keys", strs(&lords::EG_BOSS_KEYS)),
        (
            "k",
            json!([
                lords::EG_MARK_FIRE,
                lords::EG_MARK_FROST,
                lords::EG_TOUCH_X,
                lords::EG_DUEL_OPEN,
                lords::EG_ECLIPSE_NM
            ]),
        ),
        ("kind", obj(lords::EG_LEGION_KINDS.iter().map(|k| (k.key, json!(k.id))).collect())),
        ("kinds", Value::Array(kinds)),
        ("role", json!({"lord": lords::EG_ROLE_LORD, "add": lords::EG_ROLE_ADD, "obj": lords::EG_ROLE_OBJ})),
        ("fl", obj(lords::EG_FL.iter().map(|(k, b)| (*k, json!(b))).collect())),
        ("feint", json!(lords::EG_FEINT_AT)),
    ])
}

fn frag_tables() -> Value {
    let hz: Vec<(&str, Value)> = frag::EG_HAZARDS
        .iter()
        .map(|h| {
            let mut m = vec![("tell", json!(h.tell)), ("live", json!(h.live)), ("period", json!(h.period))];
            if h.key == "cascade" {
                m.push(("every", json!(h.every)));
                m.push(("rest", json!(h.rest)));
            }
            if h.key == "slag" {
                m.push(("crust", json!(h.crust)));
            }
            m.extend([("pct", json!(h.pct)), ("el", json!(h.el)), ("aim", json!(h.aim)), ("name", json!(h.name))]);
            if h.r > 0.0 {
                m.push(("r", json!(h.r)));
            }
            if h.brk > 0.0 {
                m.push(("brk", json!(h.brk)));
            }
            if h.mps > 0.0 {
                m.push(("mps", json!(h.mps)));
            }
            (h.key, obj(m))
        })
        .collect();
    let en: Vec<(&str, Value)> = frag::EG_ENGINES
        .iter()
        .map(|e| {
            let mut m =
                vec![("name", json!(e.name)), ("what", json!(e.what)), ("sh", json!(e.sh)), ("pct", json!(e.pct))];
            for (k, v) in [("flood", e.flood), ("stun", e.stun), ("lit", e.lit), ("lordStun", e.lord_stun)] {
                if let Some(v) = v {
                    m.push((k, json!(v)));
                }
            }
            if e.once {
                m.push(("once", json!(true)));
            }
            (e.key, obj(m))
        })
        .collect();
    let fr: Vec<(&str, Value)> = frag::EG_FRAGS
        .iter()
        .map(|k| (k.key, json!({"band": k.band, "name": k.name, "classes": k.classes, "reverb": k.reverb, "light": k.light, "engine": k.engine, "sign": k.sign})))
        .collect();
    obj(vec![
        ("hazards", obj(hz)),
        ("engines", obj(en)),
        ("frags", obj(fr)),
        ("reach", json!(frag::EG_ENGINE_REACH_M)),
        ("ring", json!(frag::EG_ECLIPSE_RING_M)),
        ("slag", json!({"w": frag::EG_SLAG_STEP.0, "d": frag::EG_SLAG_STEP.1})),
    ])
}

fn clock_session(walls: &[f64]) -> Value {
    let mut c = clock::EgClock::new();
    let mut log = Vec::new();
    let off = |c: &clock::EgClock| opt_v(c.offset(), num);
    for &w in walls {
        let q = c.due(w);
        log.push(json!(["due", w, q]));
        if let Some(q) = q {
            if q % 3 != 0 {
                log.push(json!(["heard", q, c.heard(q, 5e9 + w * 1.5, w + f64::from(q % 5) * 37.0)]));
            }
        }
        log.push(json!(["heard-stale", c.heard(999, 5.0, w)]));
        log.push(json!(["offset", off(&c)]));
        log.push(json!(["half", num(c.half_rtt())]));
    }
    for q in [3, 6, 9] {
        log.push(json!(["late", q, c.heard(q, 5e9, 46000.0)]));
    }
    log.push(json!(["nan", c.heard(11, f64::NAN, 40001.0)]));
    log.push(json!(["neg", c.heard(11, 1.0, 30000.0)]));
    Value::Array(log)
}

fn run_case(name: &str, a: &[Value]) -> Value {
    match name {
        "law.tables" => law_tables(),
        "law.consts" => law_consts(),
        "law.text" => text_v(),
        "law.room" => {
            let k = s(&a[0]);
            json!([law::is_eg_room(k), law::eg_breach_of_room(k), law::eg_room_key(k)])
        }
        "law.phase" => {
            let (r, now) = (rec(&a[0]), f(&a[1]));
            let t = law::eg_times(&r);
            json!([law::eg_phase(&r, now), law::eg_admits(&r, now), {"openedAt": num(t.opened_at), "risenAt": num(t.risen_at), "openAt": num(t.open_at),
                "admitUntil": num(t.admit_until), "lastWordAt": num(t.last_word_at)}])
        }
        "law.count" => {
            let (c, now) = (count(&a[0]), f(&a[1]));
            json!([
                num(law::eg_count_left(c, now)),
                count_v(law::eg_count_run(c, now)),
                count_v(law::eg_count_hold(c, now)),
                num(law::eg_count_over(c, now, 1e6)),
                count_v(law::eg_count_redoubt(c, now, 5e5, law::EG_REDOUBT_HOLD_MS)),
                count_v(law::eg_count_redoubt(c, now, 9e9, law::eg_redoubt_hold(1.0)))
            ])
        }
        "law.redoubtHold" => num(law::eg_redoubt_hold(f(&a[0]))),
        "law.countText" => json!(law::eg_count_text(f(&a[0]))),
        "law.hall" => {
            let h = f(&a[0]);
            json!([
                num(law::eg_circle_of_hall(h)),
                num(law::eg_slot_of_hall(h)),
                law::eg_is_court(h),
                num(law::eg_first_hall_of(h)),
                num(law::eg_start_hall(h)),
                law::eg_band_of_hall(h),
                law::eg_band_of_circle(h),
                num(law::eg_decree_count(h)),
                law::eg_decree_ranks_up(h),
                law::eg_proclamation_of(h),
                num(law::eg_slot_at(h * 100.0))
            ])
        }
        "law.slotAt" => num(law::eg_slot_at(f(&a[0]))),
        "law.variants" => json!(law::eg_variants_of(s(&a[0]), a[1].as_u64().unwrap() as usize)),
        "law.objective" => json!(law::eg_objective_of(opt_s(&a[0]), opt_s(&a[1]))),
        "law.decrees" => {
            let valid = law::valid_eg_decrees(&a[0]).map(|v| v.iter().map(|(i, r)| json!([i, r])).collect::<Vec<_>>());
            let geo =
                a[0].as_array().filter(|x| x.iter().all(Value::is_array)).map(|_| num(law::eg_geo_of(&pairs(&a[0]))));
            let p = law::eg_fight_profile(&a[0]);
            let prof = json!({"dc": p.dc.map(|d| d.iter().map(|(i, r)| json!([i, r])).collect::<Vec<_>>()), "key": p.key,
                "law": obj(p.law.iter().map(|(k, v)| (k.as_str(), json!(v))).collect())});
            json!([valid, geo, prof])
        }
        "law.plan" => {
            let (seed, c) = (f(&a[0]), a[1].as_i64().unwrap());
            json!([
                plan_v(&law::eg_circle_plan(seed, c, law::EG_SPEC)),
                plan_v(&law::eg_circle_plan(seed, c, 7.0)),
                law::eg_circle_of(seed, c, law::EG_SPEC),
                law::eg_boss_of(seed, c)
            ])
        }
        "law.tube" => json!(law::eg_tube_circle(f(&a[0]))),
        "law.seed" => json!(law::eg_seed(f(&a[0]), f(&a[1]))),
        "law.lordCard" => {
            let (n, e) = law::eg_lord_card(s(&a[0]));
            json!({"name": n, "epithet": e})
        }
        "law.sin" => {
            let d = f(&a[0]);
            json!([law::law_sin(d).map_or(json!("throw"), num), law::law_cos(d).map_or(json!("throw"), num)])
        }
        "law.isqrt" => num(law::law_isqrt(f(&a[0]))),
        "law.vent" | "law.inVent" => {
            let v = &a[0];
            let vent = law::Vent {
                x: f(&v["x"]),
                z: f(&v["z"]),
                d: f(&v["d"]),
                half_w: f(&v["halfW"]),
                cycle: f(&v["cycle"]),
                phase: f(&v["phase"]),
            };
            if name == "law.inVent" {
                return json!(law::eg_in_vent(&vent, f(&a[1]), f(&a[2])));
            }
            let st = law::eg_vent_at(&vent, f(&a[1]), f(&a[2]));
            json!({"st": st.st, "at": num(st.at), "k": num(st.k)})
        }
        "law.wall" => {
            num(law::eg_wall_fallen_z(a[0]["variant"].as_str(), a[0]["walk"]["z0"].as_f64(), f(&a[1]), f(&a[2])))
        }
        "floor.at" => {
            let raw = &hall_specs()[a[0].as_u64().unwrap() as usize];
            let sp = floor::HallFloors::from_json(raw);
            let (x, z, y) = (f(&a[1]), f(&a[2]), f(&a[3]));
            let view = floor::eg_fight_view(&sp);
            let idx = |g: Option<&shape::FightPiece>| {
                opt_v(g, |g| json!(view.iter().position(|p| std::ptr::eq(p, g)).unwrap()))
            };
            let ys = |v: Option<Vec<f64>>| opt_v(v, |v| nvs(&v));
            let first = |sh: Value| shape::Shape::from_json(&sh);
            let d3 = first(json!(["d", x, z, 3]));
            json!([
                floor::eg_on_fight(&sp, x, z, 0.0, y),
                floor::eg_on_fight(&sp, x, z, 1.0, y),
                floor::eg_on_fight(&sp, x, z, -1.0, y),
                floor::eg_fight_piece_at(&sp, x, z, 0.0, y),
                nvs(&floor::eg_keep_on_fight(&sp, x, z, 0.5, y)),
                nvs(&floor::eg_keep_on_fight(&sp, x, z, 0.0, y)),
                floor::eg_at_door(&sp, x, z, y, 0.0),
                floor::eg_at_door(&sp, x, z, y, 1.0),
                floor::eg_on_arrive(&sp, x, z, 1.0, y),
                num(floor::eg_feet_y(&sp, y)),
                num(floor::eg_storey_y(&view, x, y, z)),
                idx(floor::eg_ground_at(&view, x, y, z, 0.3)),
                idx(floor::eg_fight_floor_at(&view, x, if y.is_finite() { y } else { 0.0 }, z)),
                ys(floor::eg_stamp_floors(&sp, d3.as_ref(), y, 1.0)),
                ys(floor::eg_stamp_floors(&sp, first(json!(["l", x, z, 9, 9, 2])).as_ref(), y, 0.0)),
                ys(floor::eg_stamp_floors(&sp, Some(&shape::Shape::All), y, 1.0)),
                ys(floor::eg_stamp_floors(&sp, None, y, 1.0)),
                floor::eg_blow_lands_on(&sp, 0.0, false, d3.as_ref(), x, y, z),
                floor::eg_blow_lands_on(&sp, 6.0, false, first(json!(["d", 0, 0, 3])).as_ref(), x, y, z),
                floor::eg_blow_lands_on(&sp, 6.0, true, None, x, y, z),
                lords::eg_struck_off(&view_floors(&sp), &view, Some([30.0, f64::NAN, 30.0, 1.0]), x, y, z),
                lords::eg_struck_off(&view_floors(&sp), &view, None, x, y, z)
            ])
        }
        "floor.view" => {
            let raw = &hall_specs()[a[0].as_u64().unwrap() as usize];
            view_v(raw, &floor::eg_fight_view(&floor::HallFloors::from_json(raw)))
        }
        "floor.ringWalls" => {
            let sp = floor::HallFloors::from_json(&hall_specs()[a[0].as_u64().unwrap() as usize]);
            let d = floor::Disc { x: f(&a[1]["x"]), y: f(&a[1]["y"]), z: f(&a[1]["z"]), r: f(&a[1]["r"]), role: None };
            json!(floor::eg_ring_side_walls(&sp, &d, f(&a[2]), floor::EG_RING_WALL_SIDES)
                .iter()
                .map(|w| nvs(w))
                .collect::<Vec<_>>())
        }
        "floor.ride" => {
            let sp = floor::HallFloors::from_json(&hall_specs()[a[0].as_u64().unwrap() as usize]);
            let (x, y, z, t) = (f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]));
            let pl = floor::eg_ride_of(&sp, x, y, z, t);
            let at = |p: &[f64]| opt_v(floor::eg_ride_at(&sp, p, t), |v| nvs(&v));
            json!([opt_v(pl, |p| nvs(&p)), opt_v(pl, |p| at(&p)), at(&[7.0, 0.0, 0.0, 0.0]), at(&[3.0, 0.0, 0.0, 0.0])])
        }
        "floor.rim" => {
            let zones: Vec<floor::RimZone> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|q| floor::RimZone {
                    from: f(&q["from"]),
                    until: f(&q["until"]),
                    s: shape::Shape::from_json(&q["s"]),
                    y: q.get("y").map_or(f64::NAN, f),
                    kind: s(&q["kind"]).into(),
                })
                .collect();
            json!(floor::eg_rim_casts_back(&zones, f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4])))
        }
        "floor.trail" => {
            let tr: Vec<floor::TrailEntry> = a[0].as_array().unwrap().iter().map(nums).collect();
            let t = f(&a[1]);
            let e = |q: Option<&floor::TrailEntry>| opt_v(q, |q| nvs(q));
            json!([
                e(floor::eg_trail_at(&tr, t)),
                e(floor::eg_trail_after(&tr, t)),
                floor::eg_trail_near(&tr, t),
                floor::eg_trail_ready(&tr, t, t + 500.0),
                floor::eg_trail_ready(&tr, t, t + 900.0),
                e(floor::eg_trail_at(&[], t)),
                floor::eg_trail_ready(&[], t, t + 1.0)
            ])
        }
        "floor.consts" => json!({
            "EG_RING_DOOR": {"w": floor::EG_RING_DOOR.0, "h": floor::EG_RING_DOOR.1},
            "EG_HOLD": {"none": floor::EG_HOLD_NONE, "island": floor::EG_HOLD_ISLAND, "still": floor::EG_HOLD_STILL, "piece": floor::EG_HOLD_PIECE},
            "EG_POSE_WAIT_MS": floor::EG_POSE_WAIT_MS, "EG_POSE_NEAR_MS": floor::EG_POSE_NEAR_MS, "EG_TS_LAG_MAX_MS": floor::EG_TS_LAG_MAX_MS,
            "EG_TRAIL_MS": floor::EG_TRAIL_MS, "EG_RIDE_DOWN_M": floor::EG_RIDE_DOWN_M, "EG_RIDE_UP_M": floor::EG_RIDE_UP_M}),
        "shape.poly" => {
            let poly: Vec<[f64; 2]> = shape::poly_of(Some(&a[0]));
            let (x, z) = (f(&a[1]), f(&a[2]));
            json!([
                shape::eg_poly_in(&poly, x, z, 0.0),
                shape::eg_poly_in(&poly, x, z, 0.6),
                num(shape::eg_poly_edge_dist(&poly, x, z)),
                num(shape::eg_poly_dist(&poly, x, z)),
                nvs(&shape::eg_poly_keep(&poly, x, z, 0.0)),
                nvs(&shape::eg_poly_keep(&poly, x, z, 1.0))
            ])
        }
        "shape.one" => {
            let sh = shape::Shape::from_json(&a[0]);
            let sh = sh.as_ref();
            json!([
                shape::eg_stamp_ok(&a[0], 400.0),
                shape::eg_stamp_ok(&a[0], 1000.0),
                num(shape::eg_escape_m(sh)),
                num(shape::eg_width_of(sh)),
                shape::eg_width_ok(sh),
                num(shape::eg_windup_floor_ms(sh))
            ])
        }
        "shape.in" => json!(shape::eg_in_shape(shape::Shape::from_json(&a[0]).as_ref(), f(&a[1]), f(&a[2]))),
        "shape.cone" => num(shape::cone_inscribed(f(&a[0]), f(&a[1]))),
        "shape.errand" => num(shape::eg_errand_ms(f(&a[0]))),
        "shape.make" => {
            let (x, z, r) = (f(&a[0]), f(&a[1]), f(&a[2]));
            json!([
                shape::sh_disc(x, z, r).to_json(),
                shape::sh_lane(x, z, r, 4.444, 1.115).to_json(),
                shape::sh_lane_at(x, z, r, 10.0, 3.0).to_json(),
                shape::sh_cone(x, z, r * 4.0, 6.006, 89.5).to_json(),
                shape::sh_cone(x, z, -7.0, 6.0, 90.5).to_json(),
                shape::sh_ring(x, z, r, 9.999).to_json(),
                shape::sh_all().to_json(),
                shape::sh_out(&[[x, z, r], [1.0, 2.0, 3.333]]).to_json()
            ])
        }
        "shape.blowOf" => {
            let blows: Vec<shape::Blow> =
                a[0].as_array().unwrap().iter().map(|b| shape::eg_blow_of(&shape::Blow::from_json(b))).collect();
            let d3 = [shape::Shape::Disc { x: 0.0, z: 0.0, r: 3.0 }];
            json!([
                blows.iter().map(shape::Blow::to_json).collect::<Vec<_>>(),
                blows
                    .iter()
                    .map(|b| json!([shape::eg_blow_from(b), shape::eg_blow_outline_from(b)]))
                    .collect::<Vec<_>>(),
                shape::eg_chain_gap_ms(100.0, &d3),
                shape::eg_chain_gap_ms(5000.0, &[]),
                shape::eg_floor_windup(
                    10.0,
                    &[d3[0].clone(), shape::Shape::Lane { ax: 0.0, az: 0.0, bx: 1.0, bz: 1.0, w: 6.0 }],
                    false
                ),
                shape::eg_floor_windup(10.0, &d3, true)
            ])
        }
        "shape.verdict" => {
            let b = shape::Blow::from_json(&a[0]);
            let sub = (!a[4].is_null()).then_some(&a[4]);
            json!(shape::eg_blow_verdict(Some(&b), f(&a[1]), f(&a[2]), f(&a[3]), 400.0, sub))
        }
        "shape.verdictNone" => {
            let nan = shape::Blow::from_json(&json!({"at": "#num:NaN"}));
            json!([
                shape::eg_blow_verdict(None, 0.0, 0.0, 0.0, 400.0, None),
                shape::eg_blow_verdict(Some(&nan), 0.0, 0.0, 0.0, 400.0, None)
            ])
        }
        "shape.order" => blow_order(a),
        "shape.consts" => {
            use shape::*;
            json!([
                EG_ESCAPE_MPS,
                EG_REACT_S,
                EG_WIDTH_MIN,
                EG_SHAPES_DRAWN_MAX,
                EG_STAMPS_MAX,
                EG_BLOWS_MAX,
                EG_CHAIN_PAD_MS,
                EG_CHAIN_MIN_MS,
                EG_OUTLINE_MAX_MS
            ])
        }
        "clock.session" => clock_session(&nums(&a[0])),
        "link.consts" => json!([link::EG_FALLS_KEPT, link::EG_SAYS_KEPT, link::EG_GONE_KEPT]),
        "link.read" => {
            let (s, sub, now) = (&a[0], a[1].as_str().unwrap(), f(&a[2]));
            let (here, n) = link::eg_gather_of(s);
            json!({
                "held": link::eg_live_held(s), "count": link::eg_count_at(s, now), "member": link::eg_member_of(s, sub),
                "run": link::eg_run_of_member(s, sub), "living": link::eg_living_count(s), "gather": {"here": here, "n": n},
            })
        }
        "frag.tables" => frag_tables(),
        "frag.parts" => {
            let hz = frag::Hazard::from_json(&a[0]);
            let t = f(&a[1]);
            let parts = frag::eg_hazard_parts(&hz, t);
            let bites: Vec<Vec<bool>> = parts
                .iter()
                .map(|p| {
                    [[0.0, 0.0, 0.0], [1.0, 0.0, 2.0], [3.0, 0.5, 0.0], [5.0, 3.0, 5.0], [9.0, 0.0, 0.0]]
                        .iter()
                        .map(|[x, y, z]| frag::eg_hazard_bites(&hz, p, *x, *y, *z))
                        .collect()
                })
                .collect();
            let wisp = a[0].get("path").map(|_| nvs(&frag::eg_wisp_at(&hz, t)));
            let ecl = (hz.kind == "eclipse")
                .then(|| json!(frag::eg_eclipse_shafts(&hz, t).iter().map(|q| nvs(q)).collect::<Vec<_>>()));
            json!([
                parts.iter().map(hazard_part_v).collect::<Vec<_>>(),
                bites,
                wisp,
                num(frag::eg_mist_at(&hz, t)),
                ecl
            ])
        }
        "span.piece" => step_piece(&span::Step::from_json(&a[0]), f(&a[1])),
        "span.consts" => {
            use span::*;
            json!([
                EG_PEND_REACH,
                EG_PEND_HALF,
                EG_BODY_R,
                EG_SINK_GONE_M,
                EG_SLAG_CRUST_S,
                EG_SLAG_SPOUTS,
                EG_SINK_MPS,
                EG_CRUMBLE_KINDS,
                EG_VENT_R,
                EG_VENT_TELL_S,
                EG_PEND_CLEAR_MIN,
                EG_SLAG_WARN_S,
                EG_DROP_WALL_H,
                EG_BEAT_CYCLE_S,
                EG_BEAT_SOLID_S,
                EG_BEAT_BLINK_S,
                EG_CRUMBLE_DELAY_S,
                EG_SPAN_RUN_MPS
            ])
        }
        "pay.w" => {
            let w = f(&a[0]);
            json!([
                pay::eg_valk_redoubt(w),
                num(pay::eg_spoils_passes(w)),
                num(pay::eg_panoply_in(w)),
                num(pay::eg_legendary_share(w)),
                num(pay::eg_embers_of(w, true)),
                num(pay::eg_embers_of(w, false))
            ])
        }
        "pay.seed" => {
            let (seed, pass) = (f(&a[0]), f(&a[1]));
            json!([
                pay::eg_pass_seed(seed, pass),
                pay::eg_panoply_draw(seed, pass),
                pay::eg_panoply_hit(seed, 5.0, pass),
                pay::eg_panoply_hit(seed, 7.0, pass)
            ])
        }
        "pay.spoilsSeed" => json!(pay::eg_spoils_seed(f(&a[0]), a[1].as_str())),
        "pay.consts" => json!([
            pay::EG_PAY_MARKS,
            pay::EG_PANOPLY_PITY,
            pay::EG_PANOPLY_VALK_IN,
            pay::EG_VALK_KEY_ODDS,
            pay::EG_SINK_EMBERS,
            pay::EG_LORD_ARM_IN,
            pay::EG_PANOPLY_KEYS,
            pay::eg_panoply_ids(),
            pay::EG_WAGER_MAX,
            pay::EG_START_DEEPEST,
            pay::EG_WAGER_FAMILY_OF
        ]),
        "start.from" => nvs(&pay::eg_starts_from(&nums(&a[0]), f(&a[1]))),
        "start.may" => {
            let st = a[0].as_array().map(|_| nums(&a[0]));
            json!(pay::eg_may_start(st.as_deref(), f(&a[1])))
        }
        "start.wager" => {
            let ids = a[0].as_array().map(|_| nums(&a[0]));
            let wg = ids.clone().unwrap_or_default();
            json!([
                opt_v(pay::eg_wager_of(ids.as_deref()), |v| nvs(&v)),
                pay::eg_wager_takes(&wg, 15.0),
                pay::eg_wager_takes(&wg, 0.0)
            ])
        }
        "might.purse" => num(pay::eg_purse_x(if a[0].is_null() { f64::NAN } else { f(&a[0]) })),
        "vestige.tables" => vestige_tables(),
        "vestige.of" => {
            let vs = pairs(&a[0]);
            let keys = ["stoneskin", "bastion", "oath", "featherstep", "rally", "searing", "nope", "standard"];
            let all: Vec<Vec<(f64, f64)>> = [
                json!([]),
                json!([[0, 1]]),
                json!([[11, 2], [3, 1], [20, 3]]),
                json!([[5, 3], [6, 1], [8, 2], [16, 3], [19, 1]]),
                json!([[0, 1], [1, 2], [2, 3], [4, 1]]),
                json!([[21, 1], [12, 2]]),
                json!([[99, 1], [5, 4]]),
                json!([[13, 1], [9, 2], [23, 1], [22, 3]]),
            ]
            .iter()
            .map(pairs)
            .collect();
            let cards: Vec<Value> = [0.0, 3.0, 4.0, 5.0, 11.0, 26.0, 27.0, 100.0, 104.0, 105.0, -1.0]
                .iter()
                .map(|c| {
                    let (n, l, fam) = vestige::eg_card_text(*c, &vs);
                    json!({"name": n, "line": l, "fam": fam})
                })
                .collect();
            json!([
                keys.iter()
                    .map(|k| json!([num(vestige::eg_rank_of(&vs, k)), num(vestige::eg_v_of(&vs, k))]))
                    .collect::<Vec<_>>(),
                vestige::eg_resonance(&vs),
                num(vestige::eg_declared_x(&vs)),
                num(run::eg_cast_back_cost(&vs)),
                cards,
                all.iter()
                    .map(|o| vestige::eg_accords_of(&vs, o).iter().map(|a| a.key).collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            ])
        }
        "vestige.cardAccords" => {
            let co: Vec<(String, Vec<(f64, f64)>)> = vec![
                ("Ana".into(), vec![(20.0, 1.0)]),
                ("Bo".into(), vec![(13.0, 2.0), (21.0, 1.0)]),
                ("Cy".into(), vec![(4.0, 1.0), (3.0, 1.0)]),
            ];
            json!(vestige::eg_card_accords(f(&a[0]), &pairs(&a[1]), &co)
                .iter()
                .map(|c| json!({"key": c.key, "name": c.name, "with": c.with}))
                .collect::<Vec<_>>())
        }
        "vestige.hymn" => json!(vestige::eg_hymn_of(&mates(&a[0]))),
        "vestige.mates" => json!(vestige::eg_accord_mates(&mates(&a[0]), s(&a[1]), s(&a[2]), s(&a[3]) == "b")),
        "lords.look" => {
            let (k, pt) = (s(&a[0]), f(&a[1]));
            let (m, sc) = lords::eg_boss_look(k, pt);
            let phases: Vec<Vec<Value>> = [2.0, 3.0, 4.0, 1.0, 2.5]
                .iter()
                .map(|ph| {
                    [0.0, 5.0, 10.0, 14.0, 15.0]
                        .iter()
                        .map(|c| opt_v(lords::eg_lord_phase(k, *ph, *c), |(n, o)| json!({"name": n, "order": o})))
                        .collect()
                })
                .collect();
            json!([{"mobile": m, "scale": sc}, lords::eg_boss_name(k, pt), phases])
        }
        "lords.ttk" => num(lords::eg_ttk_ref(f(&a[0]))),
        "lords.moon" => {
            let t = f(&a[0]);
            let m = |x, z, r| json!(lords::moon_shafts(x, z, r, t).iter().map(|q| nvs(q)).collect::<Vec<_>>());
            json!([m(1.0, 2.0, None), m(-3.0, 4.0, Some(7.0))])
        }
        "lords.markynaz" => {
            let d = a[0].clone();
            json!(lords::eg_markynaz_decree(|k| d.get(k).is_some_and(|v| f(v) > 0.0), f(&a[1])))
        }
        "lords.tables" => lords_tables(),
        "lords.kindLook" => {
            let l = lords::eg_kind_look(f(&a[0]), f(&a[1]));
            json!({"mobile": l.mobile, "scale": l.scale, "hover": l.hover, "name": l.name, "plural": l.plural})
        }
        "run.tables" => json!({
            "cantrips": run::EG_CANTRIPS.iter().map(|c| json!({"id": c.id, "key": c.key, "name": c.name, "line": c.line})).collect::<Vec<_>>(),
            "tides": by_key(&["erupts", "feud", "warband", "hungering"], run::eg_tide_name, |v| json!(v)),
            "annals": run::EG_ANNALS.iter().map(|(t, l)| json!([t, l])).collect::<Vec<_>>(),
            "found": run::EG_ANNALS_FOUND,
            "k": [run::EG_DOWN_MS, run::EG_LIFELINE_UNDER, run::EG_LIFELINE_LOOK_MS, run::EG_PING_MS, run::EG_HEAL_WORD_MS, run::EG_LIFELINE_MS, run::EG_TOUCH_M,
                run::EG_RESPITE_STEP_MS, run::EG_SILENCE_MS, run::EG_VOID_MAX_S, run::EG_BEAT_TRIAL_MS]
        }),
        "run.lifeline" => num(run::eg_lifeline_min(f(&a[0]))),
        "run.twist" => json!(run::eg_twist_shown(a[0].as_str(), &pairs(&a[1]))),
        "run.strata" => {
            let st: Vec<&str> = a[0].as_array().unwrap().iter().map(s).collect();
            json!(run::eg_strata_second(&st, s(&a[1]), f(&a[2])))
        }
        "run.rcId" => json!(run::eg_rc_id(s(&a[0]["b"]), s(&a[0]["q"]), a[0].get("w").map_or(f64::NAN, f))),
        n if n.starts_with("foes.") => foes_case(n, a),
        n if n.starts_with("spire.") => spire_case(n, a),
        _ => panic!("no case {name}"),
    }
}

fn view_floors(sp: &floor::HallFloors) -> floor::HallFloors {
    floor::HallFloors { fl: floor::eg_fight_view(sp), ..sp.clone() }
}

#[test]
fn elite_matches_js() {
    check("elite.json", MIN_CASES, run_case);
}

const FOES: &str = r#"[{"level":5,"maxHealth":100},{"level":2,"maxHealth":100},{"level":9,"maxHealth":0,"damageScale":2},{"level":9,"mobileType":146,"maxHealth":50},
{"level":9,"team":"PlayerAlly","maxHealth":50},{"level":9,"maxHealth":33,"healthMult":2,"damageScale":-1},{"level":9,"maxHealth":40,"eliteFoe":true},
{"level":4,"maxHealth":77,"armorValues":[5,50,100],"armor":3,"minMetalToHit":4}]"#;

fn foe(i: &Value) -> foes::Foe {
    let all: Value = serde_json::from_str(FOES).unwrap();
    let v = &all[i.as_u64().unwrap() as usize];
    let o = |k: &str| v.get(k).map(f);
    foes::Foe {
        level: o("level").unwrap_or(f64::NAN),
        mobile_type: o("mobileType").unwrap_or(f64::NAN),
        team: v["team"].as_str().unwrap_or("").into(),
        mobile_team: String::new(),
        max_health: o("maxHealth").unwrap_or(f64::NAN),
        health: o("health").unwrap_or(f64::NAN),
        health_mult: o("healthMult"),
        damage_scale: o("damageScale"),
        elite_foe: v["eliteFoe"] == true,
        armor_values: v.get("armorValues").map(nums),
        armor: o("armor"),
        min_metal_to_hit: o("minMetalToHit"),
        ..foes::Foe::default()
    }
}

fn foe_v(e: &foes::Foe, raw: &Value) -> Value {
    let all: Value = serde_json::from_str(FOES).unwrap();
    let base = &all[raw.as_u64().unwrap() as usize];
    let mut m = Map::new();
    let mut put = |k: &str, v: Value| {
        m.insert(k.into(), v);
    };
    put("level", nv(e.level));
    if base.get("mobileType").is_some() {
        put("mobileType", nv(e.mobile_type));
    }
    if !e.team.is_empty() {
        put("team", json!(e.team));
    }
    put("maxHealth", nv(e.max_health));
    if !e.health.is_nan() {
        put("health", nv(e.health));
    }
    if let Some(x) = e.health_mult {
        put("healthMult", nv(x));
    }
    if let Some(x) = e.damage_scale {
        put("damageScale", nv(x));
    }
    if e.elite_foe {
        put("eliteFoe", json!(true));
    }
    if let Some(n) = &e.raid_leader {
        put("raidLeader", json!(n));
    }
    if e.colossus {
        put("colossus", json!(true));
    }
    if let Some(sz) = e.staff_boss {
        put("staffBoss", nv(sz));
    }
    if e.event_foe {
        put("eventFoe", json!(true));
    }
    if let Some(x) = e.min_metal_to_hit {
        put("minMetalToHit", nv(x));
    }
    if let Some(x) = &e.armor_values {
        put("armorValues", nvs(x));
    }
    if let Some(x) = e.armor {
        put("armor", nv(x));
    }
    Value::Object(m)
}

fn foes_case(name: &str, a: &[Value]) -> Value {
    match name {
        "foes.promote" => {
            let o = &a[1];
            let b = |k: &str, d: bool| o.get(k).and_then(Value::as_bool).unwrap_or(d);
            let base = foe(&a[0]);
            let mut e = base.clone();
            let ok = foes::promote_elite_foe(
                &mut e,
                b("own", true),
                b("eliteDungeon", false),
                b("superDungeon", false),
                b("checkLevel", true),
            );
            json!([
                ok,
                foe_v(&e, &a[0]),
                foes::elite_size(&e),
                foes::elite_eligible(&base, true),
                foes::elite_eligible(&base, false)
            ])
        }
        "foes.leader" => {
            let own = a[1].as_bool().unwrap();
            let base = foe(&a[0]);
            let (mut r, mut c) = (base.clone(), base.clone());
            foes::promote_raid_leader(&mut r, own, "Vex");
            foes::promote_colossus(&mut c, own, "Big");
            let size = |s: Option<(f64, f64)>| opt_v(s, |(w, h)| json!({"w": w, "h": h}));
            json!([
                foe_v(&r, &a[0]),
                foe_v(&c, &a[0]),
                foes::elite_size(&r),
                foes::elite_size(&c),
                size(foes::elite_corpse_size(Some((2.0, 3.0)), &c)),
                size(foes::elite_corpse_size(Some((2.0, 3.0)), &base))
            ])
        }
        "foes.staff" => {
            let o = &a[2];
            let mut e = foe(&a[0]);
            let n = |k: &str, d: f64| o.get(k).map_or(d, f);
            foes::promote_staff_boss(
                &mut e,
                a[1].as_bool().unwrap(),
                n("sizePct", 200.0),
                n("healthX", foes::STAFF_BOSS_HEALTH_MULT),
                n("hp", 0.0),
            );
            json!([foe_v(&e, &a[0]), foes::elite_size(&e)])
        }
        "foes.hash" => {
            let parts: Vec<&str> = a[0].as_array().unwrap().iter().map(s).collect();
            json!(foes::elite_hash(&parts))
        }
        "foes.rng" => {
            let mut r = foes::elite_rng(a[0].as_u64().unwrap() as u32);
            json!([r(), r(), r(), r()])
        }
        "foes.pick" => {
            let o = &a[1];
            let levels = nums(&a[3]);
            let df: Vec<foes::DungeonFoe> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .zip(levels)
                .map(|(e, l)| foes::DungeonFoe {
                    allied: e["allied"] == true,
                    passive: e["reaction"] == "passive",
                    champion: e.get("champion").is_some_and(|c| !c.is_null()),
                    kind_level: l,
                })
                .collect();
            let mut p = foes::pick_dungeon_elites(
                &df,
                s(&a[0]),
                o.get("elite").and_then(Value::as_bool).unwrap_or(true),
                o.get("count").map(f),
            );
            let n = p.len();
            p.sort_by_key(|q| q.i);
            json!([n, p.iter().map(|q| json!([q.i, q.seed])).collect::<Vec<_>>()])
        }
        "foes.overworld" => {
            json!(foes::roll_overworld_elite(f(&a[0]), foes::elite_renown_open(a[1] == true, f(&a[2]))))
        }
        "foes.renown" => json!(foes::elite_renown_open(a[0] == true, f(&a[1]))),
        "foes.glow" => {
            let (el, sb, t, ph) = (a[0] == true, a[1] == true, f(&a[2]), f(&a[3]));
            let g = foes::elite_glow(el, sb, t, ph);
            let mut b = foes::BatchGlow::default();
            foes::set_batch_elite_glow(&mut b, g, t * 99.0);
            let mut c = foes::BatchGlow::default();
            foes::mark_elite_corpse_batch(&mut c, ph / 3.0, sb);
            json!([g, {"glow": b.glow, "pad": b.pad, "time": b.time}, {"glow": c.glow, "pad": c.pad}])
        }
        "foes.staffHit" => {
            let (d, m, n) = (f(&a[0]), f(&a[1]), f(&a[2]));
            json!([
                foes::staff_boss_hit(d, m, n),
                foes::staff_boss_taken(d, m, n, false),
                foes::staff_boss_taken(d, m, n, true)
            ])
        }
        "foes.consts" => {
            use foes::*;
            json!([
                ELITE_FOE_HEALTH_MULT,
                ELITE_FOE_DAMAGE_MULT,
                ELITE_FOE_SIZE,
                ELITE_FOE_OVERWORLD_CHANCE,
                ELITE_FOE_PREFIX,
                ELITE_FOE_MIN_LEVEL,
                ELITE_FOE_MIN_RENOWN,
                ELITE_FOE_PAD,
                ELITE_CORPSE_GLOW,
                ELITE_CORPSE_PAD,
                RAID_LEADER_SIZE,
                COLOSSUS_HEALTH,
                STAFF_BOSS_GLOW,
                STAFF_BOSS_SPELL_TAKEN,
                STAFF_BOSS_FIGHTERS_MAX,
                STAFF_BOSS_MIN_METAL,
                STAFF_BOSS_ARMOR
            ])
        }
        "foes.allowed" => {
            json!([foes::elites_allowed(true, false, false), foes::elites_allowed(false, true, false), true, false])
        }
        _ => panic!("no case {name}"),
    }
}

fn key_items(pi: &Value) -> Vec<spire::KeyItem> {
    let k = |t: f64, g: &str, n: Option<f64>| spire::KeyItem { template_index: t, group: g.into(), stack_count: n };
    let packs = [
        vec![],
        vec![k(575.0, "UselessItems2", Some(3.0))],
        vec![k(575.0, "UselessItems2", None)],
        vec![k(575.0, "UselessItems2", Some(2.0)), k(1.0, "x", None), k(575.0, "UselessItems2", Some(1.0))],
        vec![k(575.0, "Other", Some(4.0)), k(9.0, "UselessItems2", None)],
    ];
    packs[pi.as_u64().unwrap() as usize].clone()
}

fn spire_case(name: &str, a: &[Value]) -> Value {
    match name {
        "spire.spoilsOf" => opt_v(spire::eg_spoils_of(s(&a[0])), |(b, w)| json!({"b": b, "w": w})),
        "spire.gold" => num(spire::eg_spoils_gold(f(&a[0]), f(&a[1]))),
        "spire.seedOf" => json!(spire::eg_spoils_seed_of(a[0].as_f64(), a[1].as_f64())),
        "spire.reliquary" => {
            let (seed, i, w) = (f(&a[0]), f(&a[1]), f(&a[2]));
            json!([spire::eg_reliquary_seed(seed, i), spire::eg_reliquary_panoply(seed, w, i)])
        }
        "spire.grant" => {
            let (c, d) = (&a[0], &a[1]);
            let g = spire::eg_reliquary_grant(
                c["q"].as_str(),
                c["c"].as_f64(),
                c["b"].as_str(),
                d["seed"].as_f64(),
                &nums(&d["rl"]),
            );
            opt_v(g, |g| json!({"day": g.day, "text": g.text, "n": g.rl.len()}))
        }
        "spire.text" => {
            let r = spire::WEIR_KEY_LAW_ROW;
            json!([
                spire::SPOILS_SPILLED,
                spire::SPOILS_GATHERED,
                spire::spoils_granted("A"),
                spire::spoils_gold_only("A"),
                spire::spoils_opened(1.0),
                spire::spoils_opened(3.0),
                spire::SPOILS_GUEST,
                spire::SPOILS_RECOVERED,
                spire::eg_spoils_day("ab", "5"),
                {"store": spire::EG_SPOILS_KEYS.0, "day": spire::EG_SPOILS_KEYS.1},
                spire::EG_EMBERS_MAX,
                spire::EG_RELIQUARY_PANOPLY_X,
                spire::EG_ORRERY_SALT,
                spire::EG_STONE_REACH_M,
                spire::WEIR_KEY_TEMPLATE,
                {"index": r.index, "baseWeight": r.base_weight, "hitPoints": r.hit_points, "basePrice": r.base_price, "rarity": r.rarity, "bound": r.bound,
                    "stackable": r.stackable, "packOnly": r.pack_only},
                spire::EG_FIND_FOUND,
                {"duckDb": spire::EG_MIX_DUCK_DB, "duckMs": spire::EG_MIX_DUCK_MS, "addGapMs": spire::EG_MIX_ADD_GAP_MS, "barksPerKind": spire::EG_MIX_BARKS_PER_KIND,
                    "peerDb": spire::EG_MIX_PEER_DB, "watchfirePitch": spire::EG_MIX_WATCHFIRE_PITCH},
                spire::EG_CRITICAL,
                spire::SPIRE_END_MS,
                spire::SPIRE_COUNT_WARN_MS,
                spire::SPIRE_WAKE_MS,
                spire::EG_SCORE_BAND_MOTIFS.iter().map(|m| m.iter().map(|(n, b)| json!([n, b])).collect::<Vec<_>>()).collect::<Vec<_>>(),
                spire::EG_LONG_STEP_S
            ])
        }
        "spire.orrery" => {
            opt_v(spire::spire_orrery_slot(f(&a[0]), a[1].as_str(), f(&a[2]), f(&a[3])), |(sl, lo, hi)| {
                json!([sl, lo, hi])
            })
        }
        "spire.stone" => json!([spire::spire_stone_name(f(&a[0])), spire::spire_stone_words(f(&a[0]), f(&a[1]))]),
        "spire.holderBlow" => num(spire::eg_holder_blow(&pairs(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), a[4] == true)),
        "spire.holder" => {
            let mut h = spire::SpireHolder::new(pairs(&a[0]), "ab", 3.0, a[1] == true);
            let (w, r, c) = (h.crumble_wait(), h.weave_ready(), h.rallying_cry());
            let news: Vec<Value> = h.take_news().iter().map(|(k, _)| json!({"k": k})).collect();
            json!([num(w), r, c, news])
        }
        "spire.keysHeld" => num(spire::weir_keys_held(&key_items(&a[0]))),
        "spire.restack" => {
            let mut items = key_items(&a[0]);
            let ch = spire::restack_weir_keys(&mut items, f(&a[1]), 0.0);
            json!([ch, items.iter().map(|i| json!([i.template_index, i.group, i.stack_count])).collect::<Vec<_>>()])
        }
        "spire.fold" => {
            let mut lists = vec![
                key_items(&a[0]),
                vec![spire::KeyItem { template_index: 575.0, group: "UselessItems2".into(), stack_count: Some(7.0) }],
            ];
            let n = spire::fold_stray_weir_keys(&mut lists);
            json!([n, lists.iter().map(Vec::len).collect::<Vec<_>>()])
        }
        "spire.findAsks" => json!(spire::eg_find_asks(a[0] == true, a[1].as_str(), a[2] == true)),
        "spire.tier" => {
            let l = &a[0];
            json!(spire::dungeon_tier(l["hasDungeon"] == true, l["superTier"] == true, l["elite"] == true))
        }
        "spire.db" => num(spire::eg_db_gain(f(&a[0]))),
        "spire.sting" => json!(spire::eg_sting_wanted(s(&a[0]), f(&a[1]), f(&a[2]))),
        _ => panic!("no case {name}"),
    }
}
