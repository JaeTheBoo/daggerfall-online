//! The Imperial City's prebuild posts against the JS (conformance/dfo-rulesu/d_prebuild.mjs).
mod common;

use std::cell::RefCell;
use std::collections::HashSet;

use common::check;
use serde_json::{json, Value};

use dfo_hosts::land::town::{NEED_AHEAD, PREBUILD_REACH};
use dfo_rulesu::capital_prebuild::{slice_piece_keys, CapitalPrebuild, LookIn, PrebuildPost};

const SPAN: i32 = 25;
const R: i32 = (SPAN - 1) / 2;

fn px(v: &Value) -> [i32; 2] {
    [v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32]
}

fn posts(p: &[PrebuildPost]) -> Value {
    json!(p
        .iter()
        .map(|p| match p {
            PrebuildPost::Want(l) => json!(["want", l.iter().map(|s| json!([s.s, s.near])).collect::<Vec<_>>()]),
            PrebuildPost::Need(k) => json!(["need", k]),
            PrebuildPost::Dispose => json!(["dispose"]),
        })
        .collect::<Vec<_>>())
}

fn run(a: &[Value], want: &Value) -> Value {
    let centre = (!a[1].is_null()).then(|| [a[1]["px"].as_i64().unwrap() as i32, a[1]["py"].as_i64().unwrap() as i32]);
    let keys = &a[3];
    let had: RefCell<HashSet<String>> = RefCell::default();
    let mut current = None;
    let mut pb = CapitalPrebuild::default();
    let slice_on = |x: i32, y: i32| {
        let c = centre?;
        let (sx, sy) = (x - c[0] + R, y - c[1] + R);
        (sx >= 0 && sy >= 0 && sx < SPAN && sy < SPAN).then_some(sy * SPAN + sx)
    };
    // the JS's keys, handed as data, are slice_piece_keys' own
    let keys_of = |s: i32, near: bool| {
        let js: Vec<String> = keys[format!("{s}{}", if near { 'n' } else { 'f' })]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k.as_str().unwrap().to_string())
            .collect();
        assert_eq!(js, slice_piece_keys(s, near), "slice {s} near {near}");
        js
    };
    let has = |k: &str| had.borrow().contains(k);
    let mut out = Vec::new();
    for (n, op) in a[2].as_array().unwrap().iter().enumerate() {
        let w = LookIn { slice_on: &slice_on, keys_of: &keys_of, had: &has, current };
        let (got, p) = match op[0].as_str().unwrap() {
            "at" => {
                current = (!op[1].is_null()).then(|| px(&op[1]));
                (Value::Null, vec![])
            }
            "sweep" => (Value::Null, pb.sweep(current, centre)),
            "ready" => {
                let (r, p) =
                    pb.ready_to_build(&w, true, op[1].as_i64().unwrap() as i32, op[2].as_i64().unwrap() as i32);
                (json!(r), p)
            }
            "first" => {
                let mut q: Vec<[i32; 2]> = op[1].as_array().unwrap().iter().map(px).collect();
                let built: Vec<[i32; 2]> = op[2].as_array().unwrap().iter().map(px).collect();
                let (r, p) = pb.first_ready(&w, true, &mut q, |x, y| built.contains(&[x, y]));
                (json!([r, q]), p)
            }
            "land" | "letgo" => {
                // the JS's rolls land the pieces: its answer is the held and page sets after them
                let g = &want[n][0];
                let mut h = had.borrow_mut();
                h.clear();
                for k in g[0].as_array().unwrap().iter().chain(g[1].as_array().unwrap()) {
                    h.insert(k.as_str().unwrap().into());
                }
                (g.clone(), vec![])
            }
            "drop" => (Value::Null, pb.drop_all()),
            o => panic!("op {o}"),
        };
        out.push(json!([got, posts(&p), pb.heading, pb.looks(), pb.client]));
    }
    json!(out)
}

#[test]
fn the_prebuild_posts_as_the_js() {
    let all = common::cases("d_prebuild.json");
    check("d_prebuild.json", 1255, |name, a| match name {
        "consts" => json!([PREBUILD_REACH, NEED_AHEAD]),
        "slicePieceKeys" => {
            let (s, near) = (a[0].as_i64().unwrap() as i32, a[1].as_bool().unwrap());
            let k = slice_piece_keys(s, near);
            if s % 97 == 0 {
                json!(k)
            } else {
                let h = k.join("|").bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
                json!([k.len(), h])
            }
        }
        "run" => {
            let want = &all.iter().find(|c| c[1].as_array().unwrap() == a).unwrap()[2];
            run(a, want)
        }
        _ => panic!("unknown case {name}"),
    });
}
