//! Hunting's trace act and the Recall anchor against the JS: conformance/fixtures/sysb/sw_trace.json. The trace's
//! runs draw the same line and aims off mulberry32 as conformance/sysb/sw_trace.mjs.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::js::mulberry32;
use dfo_sysb::sw::teleport_anchor as ta;
use dfo_sysb::sw::trace_act::{to_line, Aim, TraceAct};

fn run(seed: u32) -> Value {
    let mut r = mulberry32(seed);
    let tier = (r() * 7.0).floor();
    let rank = (r() * 120.0).floor();
    let band = 0.5 + r();
    let gentle = r() < 0.15;
    let mut act = TraceAct::new(tier, rank, band, gentle, &mut r);
    let mut out = vec![json!(act.points.len())];
    let mut yaw = -7.0 + (r() - 0.5) * 2.0;
    for _ in 0..90 {
        if act.done {
            break;
        }
        let dt = [0.016, 0.05, 0.1, 0.4, f64::NAN][(r() * 5.0).floor() as usize];
        let held = r() < 0.93;
        yaw += r() * 0.6;
        let near =
            act.points.iter().fold(act.points[0], |b, p| if (p[0] - yaw).abs() < (b[0] - yaw).abs() { *p } else { b });
        let aim = if r() < 0.03 { None } else { Some(Aim { yaw, pitch: near[1] + (r() - 0.5) * 2.0 }) };
        act.tick(dt, held, aim);
        if r() < 0.004 {
            act.cancel();
        }
        out.push(json!([num(act.progress()), act.reached, act.tracing, num(act.slips), num(act.t)]));
    }
    out.push(act.report().map_or(Value::Null, |p| {
        json!({ "score": num(p.score), "clean": p.clean, "torn": p.torn, "seconds": num(p.seconds), "slips": num(p.slips) })
    }));
    Value::Array(out)
}

#[test]
fn sw_trace_matches_js() {
    check("sw_trace.json", 160, |name, a| match name {
        "toLine" => {
            let pts: Vec<[f64; 2]> = a[2].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect();
            num(to_line(f(&a[0]), f(&a[1]), &pts))
        }
        "traceAct" => run(f(&a[0]) as u32),
        "makeAnchor" => ta::make_anchor(&a[0], None),
        "teleportPlan" => {
            json!([ta::anchor_context_of(&a[0]), ta::is_same_interior(&a[0], &a[1]), ta::teleport_plan(&a[0], &a[1])])
        }
        _ => panic!("unknown case {name}"),
    });
}
