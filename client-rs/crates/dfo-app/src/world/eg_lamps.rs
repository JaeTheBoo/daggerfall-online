//! The circle's lamps (`src/world/eliteGates/egHall.js` egCircleLights) from the halls' specs as the relay rows them:
//! each disc's lamps on its ruin column's fixture (dfo-scene's ring plan) or round its rim, the walkway's pairs, a
//! Drop's wall lamp and each fragment's own lights, then held to EG_LAMP_BUDGET (at most 12 within 40 m of any lamp).

use dfo_events::elite::frag::eg_frag;
use dfo_hosts::events::eg_look_draw::{eg_to_dungeon, Lamp};
use dfo_scene::elite::ruin::hall::HallIn;
use dfo_scene::elite::ruin::law::ruin_law;
use dfo_scene::elite::ruin::plan::disc_lamps;
use dfo_scene::elite::ruin::spec::Spec;
use dfo_scene::elite::ruin::{band_of_hall, ruin_columns, ruin_lamp_tint};
use serde_json::Value;

/// EG_LAMP: height over the floor, colours, the walkway's pitch.
const LAMP_H: f64 = 2.6;
const LAMP_COLOR: [f64; 3] = [1.0, 0.78, 0.42];
const LAMP_LAVA: [f64; 3] = [1.0, 0.45, 0.12];
const LAMP_MOON: [f64; 3] = [0.62, 0.7, 1.0];
const LAMP_PITCH: f64 = 24.0;
/// EG_DROP_LAMP.
const DROP_H: f64 = 4.5;
const DROP_OFF: f64 = 1.5;
/// EG_LAMP_BUDGET.
const BUDGET_N: usize = 12;
const BUDGET_R: f64 = 40.0;

/// spreadRank: a ring's lamps in the order they keep their place, each as far round from those before as it can.
fn spread_rank(k: usize, n: usize) -> usize {
    let mut order = vec![0];
    let mut step = n;
    while order.len() < n {
        for j in (0..n).step_by(step.max(1)) {
            if !order.contains(&j) {
                order.push(j);
            }
        }
        step = step.div_ceil(2);
    }
    order.iter().position(|&j| j == k).unwrap_or(usize::MAX)
}

fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}

/// egCircleLights over `specs` (each hall's spec, the wire's JSON). A spec the ruin's reader refuses lights only its
/// rim, walkway, drops and fragments.
pub fn eg_circle_lights(specs: &[Value]) -> Vec<Lamp> {
    let mut out: Vec<(Lamp, usize)> = Vec::new();
    for v in specs {
        let mut lamp = |at: [f64; 3], color: [f64; 3], rank: usize| out.push((Lamp { at, color }, rank));
        let tint = ruin_lamp_tint(band_of_hall(num(v, "h")));
        let typed: Option<Spec> = serde_json::from_value(v.clone()).ok();
        let plan = typed.as_ref().map(|spec| {
            let hin = HallIn { spec, niches: vec![], along: None, route_len: None };
            ruin_columns(&hin, &ruin_law(spec, &hin.niches), false)
        });
        for (i, d) in v["discs"].as_array().into_iter().flatten().enumerate() {
            let n = disc_lamps(d["role"].as_str().unwrap_or(""));
            for k in 0..n {
                let a = (k as f64 / n as f64) * std::f64::consts::TAU + std::f64::consts::FRAC_PI_4;
                let rank = 1 + spread_rank(k, n);
                match plan.as_ref().and_then(|p| p.lamp(i, k)) {
                    Some(on) => {
                        lamp(eg_to_dungeon(v, on.at[0], on.at[1], on.at[2]), ruin_lamp_tint(on.band), rank);
                    }
                    None => {
                        let (r, y) = (num(d, "r") - 1.0, num(d, "y") + LAMP_H);
                        let at = eg_to_dungeon(v, num(d, "x") + a.cos() * r, y, num(d, "z") + a.sin() * r);
                        lamp(at, tint, rank);
                    }
                }
            }
        }
        if let Some(w) = v.get("walk").filter(|w| w.is_object()) {
            let mut z = num(w, "z0") + 8.0;
            while z < num(w, "z1") {
                for s in [-1.0, 1.0] {
                    lamp(eg_to_dungeon(v, s * (num(w, "halfW") + 0.3), LAMP_H, z), tint, 7);
                }
                z += LAMP_PITCH;
            }
        }
        for s in v["steps"].as_array().into_iter().flatten() {
            if s["kind"] == "drop" {
                let at =
                    eg_to_dungeon(v, num(s, "x"), num(s, "y") + DROP_H, num(s, "z") + num(s, "d") / 2.0 - DROP_OFF);
                lamp(at, LAMP_COLOR, 0);
            }
        }
        // shortcut: Lamp carries no range, so a fragment's 10 m and the moon's 18 m light at the circle's 14 m; give
        // Lamp a range when the halos draw them apart.
        for l in v["lights"].as_array().into_iter().flatten() {
            let (x, y, z) = (l[0].as_f64().unwrap_or(0.0), l[1].as_f64().unwrap_or(0.0), l[2].as_f64().unwrap_or(0.0));
            let kit = v["frags"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|q| z >= num(q, "z0") - 1.0 && z <= num(q, "z1") + 1.0);
            let color = match l[3].as_str() {
                Some("lava") => LAMP_LAVA,
                Some("moon") => LAMP_MOON,
                _ => kit.and_then(|q| q["kit"].as_str()).and_then(eg_frag).map_or(LAMP_COLOR, |f| f.light),
            };
            lamp(eg_to_dungeon(v, x, y, z), color, 0);
        }
    }
    budget(out)
}

/// THE LAMPS' BUDGET, kept greedily in rank order (then laid order): a lamp goes when it or a kept neighbour within
/// BUDGET_R would count more than BUDGET_N.
fn budget(out: Vec<(Lamp, usize)>) -> Vec<Lamp> {
    let mut order: Vec<usize> = (0..out.len()).collect();
    order.sort_by_key(|&i| (out[i].1, i));
    let mut near: Vec<Option<usize>> = vec![None; out.len()];
    let mut kept: Vec<usize> = Vec::new();
    let dist =
        |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    for i in order {
        let by: Vec<usize> = kept.iter().copied().filter(|&j| dist(out[j].0.at, out[i].0.at) <= BUDGET_R).collect();
        if by.len() + 1 > BUDGET_N || by.iter().any(|&j| near[j].unwrap_or(0) + 1 > BUDGET_N) {
            continue;
        }
        for &j in &by {
            near[j] = Some(near[j].unwrap_or(0) + 1);
        }
        near[i] = Some(by.len() + 1);
        kept.push(i);
    }
    out.into_iter().enumerate().filter(|(i, _)| near[*i].is_some()).map(|(_, (l, _))| l).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn spread_rank_is_the_js_order() {
        // six: laid 0, 3, 2, 4, 1, 5
        let ranks: Vec<usize> = (0..6).map(|k| spread_rank(k, 6)).collect();
        assert_eq!(ranks, [0, 4, 2, 1, 3, 5]);
        assert_eq!((spread_rank(0, 1), spread_rank(1, 2)), (0, 1));
    }

    #[test]
    fn a_court_is_lit_and_the_budget_holds_twelve_near() {
        let hall = json!({ "h": 3, "x0": 0, "seed": 7, "kind": "court",
            "discs": [{ "x": 0, "z": 0, "y": 0, "r": 14, "role": "court" }],
            "walk": { "z0": 14, "z1": 200, "halfW": 2.5 },
            "steps": [], "lights": [[0, 1, 30, "lava"]] });
        let lamps = eg_circle_lights(&[hall]);
        assert!(lamps.len() >= 6, "the court's six at least: {}", lamps.len());
        assert!(lamps.iter().any(|l| l.color == LAMP_LAVA));
        for l in &lamps {
            let near = lamps.iter().filter(|m| {
                ((m.at[0] - l.at[0]).powi(2) + (m.at[1] - l.at[1]).powi(2) + (m.at[2] - l.at[2]).powi(2)).sqrt()
                    <= BUDGET_R
            });
            assert!(near.count() <= BUDGET_N);
        }
    }
}

#[cfg(test)]
mod js {
    /// egHall.js egCircleLights over `--scene elite`'s hall (its body run with egCircleSpecs answering that hall),
    /// each value to 3 places: the court's six on its ruin's fixtures, the isle's six round its rim.
    const JS: [[f64; 6]; 12] = [
        [40.308, 4.078, 33.078, 1.0, 0.76, 0.4],
        [18.101, 4.155, 40.297, 1.0, 0.76, 0.4],
        [9.662, 4.275, 29.871, 1.0, 0.76, 0.4],
        [13.933, 4.032, 13.933, 1.0, 0.76, 0.4],
        [29.871, 3.966, 9.662, 1.0, 0.76, 0.4],
        [41.538, 4.187, 21.329, 1.0, 0.76, 0.4],
        [27.721, 2.6, 61.721, 1.0, 0.76, 0.4],
        [24.824, 2.6, 62.498, 1.0, 0.76, 0.4],
        [22.702, 2.6, 60.376, 1.0, 0.76, 0.4],
        [23.479, 2.6, 57.479, 1.0, 0.76, 0.4],
        [26.376, 2.6, 56.702, 1.0, 0.76, 0.4],
        [28.498, 2.6, 58.824, 1.0, 0.76, 0.4],
    ];

    #[test]
    fn the_sample_circles_lamps_are_the_js_lamps() {
        let c = crate::world::scenes::sample_circle();
        let got: Vec<[f64; 6]> = c
            .lamps
            .iter()
            .map(|l| {
                [l.at[0], l.at[1], l.at[2], l.color[0], l.color[1], l.color[2]].map(|x| (x * 1000.0).round() / 1000.0)
            })
            .collect();
        assert_eq!(got, JS);
    }
}
