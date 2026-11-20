//! src/systems/herbAct.js and src/systems/mineAct.js against the JS: conformance/fixtures/rulesf/d_acts.json.

mod common;

use dfo_rulesf::systems::herb_act::{self as herb, HerbAct, HerbInput, HerbKind, HerbOpts, HerbReport};
use dfo_rulesf::systems::mine_act::{self as mine, MineAct, Strike};
use serde_json::{json, Value};

/// The recorded dice, replayed in order.
fn replay(v: &Value) -> impl FnMut() -> f64 {
    let rolls: Vec<f64> = v.as_array().unwrap().iter().map(common::f).collect();
    let mut i = 0;
    move || {
        i += 1;
        rolls[i - 1]
    }
}

fn b(v: &Value) -> bool {
    *v == json!(true)
}

fn aim(v: &Value) -> Option<(f64, f64)> {
    v.is_object().then(|| (common::f(&v["yaw"]), common::f(&v["pitch"])))
}

/// `Number(dt) || 0` of a frame's dt.
fn dt(v: &Value) -> f64 {
    let x = common::f(v);
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

fn herb_case(a: &[Value]) -> Value {
    let o = &a[0];
    let kind = match o["kind"].as_str().unwrap() {
        "hand" => HerbKind::Hand,
        "steady" => HerbKind::Steady,
        _ => HerbKind::Basket,
    };
    let mut rng = replay(&a[2]);
    let mut act = HerbAct::new(HerbOpts {
        kind,
        band: common::f(&o["band"]),
        botanist: b(&o["botanist"]),
        master: b(&o["master"]),
        gentle: b(&o["gentle"]),
        wet: b(&o["wet"]),
        sky: 1.0,
    });
    let mut out = Vec::new();
    for f in a[1].as_array().unwrap() {
        if f[0] == json!("cancel") {
            act.cancel();
        } else {
            let i = &f[1];
            act.tick(
                dt(&f[0]),
                HerbInput {
                    held: b(&i["held"]),
                    attack: b(&i["attack"]),
                    view: (common::f(&i["view"]["yaw"]), common::f(&i["view"]["pitch"])),
                    pos: (common::f(&i["pos"]["x"]), common::f(&i["pos"]["z"])),
                },
                &mut rng,
            );
        }
        out.push(json!([
            act.t,
            act.done,
            act.cancelled,
            act.bruised,
            act.find,
            act.spot,
            act.showing,
            act.finds,
            act.gap,
            act.early,
            act.hits,
            act.progress()
        ]));
    }
    let report = match act.report() {
        None => Value::Null,
        Some(HerbReport::Finds(n)) => json!({ "finds": n }),
        Some(HerbReport::Pick { clean, bruised }) => json!({ "clean": clean, "bruised": bruised }),
    };
    json!({ "window": act.window, "glint": act.glint, "length": act.length, "out": out, "report": report })
}

fn mine_case(a: &[Value]) -> Value {
    let o = &a[0];
    let mut rng = replay(&a[2]);
    let mut act =
        MineAct::new(common::f(&o["tier"]), common::f(&o["band"]), b(&o["master"]), b(&o["gentle"]), &mut rng);
    let mut out = Vec::new();
    for f in a[1].as_array().unwrap() {
        if f[0] == json!("cancel") {
            act.cancel();
        } else {
            act.tick(common::f(&f[0]), b(&f[1]), aim(&f[2]), &mut rng);
        }
        let last = act.last.map(|l| if l == Strike::Glint { "glint" } else { "plain" });
        out.push(json!([
            act.points,
            act.strikes,
            act.glints,
            act.done,
            act.cancelled,
            act.glint,
            act.glint_left,
            act.swing,
            act.landed,
            last,
            act.progress(),
            act.swing_share(),
            act.lands_in()
        ]));
    }
    let report =
        act.report().map_or(Value::Null, |r| json!({ "strikes": r.strikes, "glints": r.glints, "clean": r.clean }));
    json!({ "need": act.need, "out": out, "report": report })
}

#[test]
fn acts_match_js() {
    common::check("d_acts.json", 100, |name, a| match name {
        "consts" => json!([herb::BASKET_SPOTS, mine::MINE_POINTS]),
        "aimOff" => {
            let p = [common::f(&a[1][0]), common::f(&a[1][1])];
            json!(mine::aim_off(aim(&a[0]), p))
        }
        "herb" => herb_case(a),
        "mine" => mine_case(a),
        _ => panic!("unknown case {name}"),
    });
}

/// src/systems/mineAct.js moveGlint and the strike: a NaN die names a glint `st.glint >= 0` never counts, and a die of 1 names
/// no point (the JS throws reading it; here the strike is plain, never a panic).
#[test]
fn an_odd_die_names_no_glint() {
    for die in [f64::NAN, 1.0] {
        let mut act = MineAct::new(1.0, 1.0, false, false, &mut || die);
        act.tick(0.01, true, Some((0.0, 0.0)), &mut || 0.5);
        assert_eq!(act.last, Some(Strike::Plain), "die {die}");
        assert_eq!(act.glints, 0.0, "die {die}");
    }
}
