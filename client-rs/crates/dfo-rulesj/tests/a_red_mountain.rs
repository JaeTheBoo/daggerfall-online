//! redMountain.js and ghostfence.js against the JS (conformance/dfo-rulesj/a_red_mountain.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesg::biomes::{AuthoredLand, Fit, DEFAULT_FIT};
use dfo_rulesj::ghostfence::{
    ghostfence_radius, sample_to_pixel, GhostfenceFrame, Px, CURTAIN_STEPS, GHOSTFENCE_PYLONS, GHOSTGATE_HALF,
};
use dfo_rulesj::red_mountain::{
    cone_grade, cone_profile, dir_of, red_mountain_crown, RedMountainFrame, RedMountainGround, CRATER_FLOOR_LIFT,
    RED_MOUNTAIN_REACH, RED_MOUNTAIN_TOP,
};

const FITS: [Fit; 2] = [DEFAULT_FIT, Fit { ox: 800.0, oy: 900.0, ppu: 18.0 }];

fn key(p: &Px) -> Value {
    format!("{},{}", p.0, p.1).into()
}
fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| num(*x)).collect())
}

#[test]
fn red_mountain_and_ghostfence_match_js() {
    let frames: Vec<(RedMountainFrame, RedMountainGround, GhostfenceFrame)> = FITS
        .iter()
        .map(|fit| {
            let rm = RedMountainFrame::stand(&AuthoredLand { fit: *fit }).unwrap();
            let g = rm.ground(|gx, gy| 30.0 + 0.001 * gx - 0.002 * gy);
            let h = GhostfenceFrame::new(&rm);
            (rm, g, h)
        })
        .collect();
    check("a_red_mountain.json", 4000, |name, a| {
        let fr = || &frames[f(&a[0]) as usize];
        let x = |i: usize| f(&a[i]);
        let pi = |i: usize| f(&a[i]) as i64;
        match name {
            "dirOf" => nums(&dir_of(x(0))),
            "coneProfile" => json!([num(cone_profile(x(0))), num(cone_grade(x(0)))]),
            "consts" => json!({ "reach": RED_MOUNTAIN_REACH, "floorLift": CRATER_FLOOR_LIFT, "top": RED_MOUNTAIN_TOP,
                "pylons": GHOSTFENCE_PYLONS, "half": GHOSTGATE_HALF, "steps": CURTAIN_STEPS }),
            "crown" => num(red_mountain_crown(x(0), x(1))),
            "fenceRadius" => num(ghostfence_radius(x(0), x(1))),
            "sampleToPixel" => {
                let p = sample_to_pixel(x(0), x(1));
                json!([p.0, p.1])
            }
            "frame" => {
                let rm = &fr().0;
                json!({ "cx": rm.cx, "cy": rm.cy, "bx": rm.bx, "by": rm.by, "reach": rm.reach,
                    "foyada": rm.foyada.iter().map(|l| json!({ "name": l.name, "pts": nums(&l.pts), "s": nums(&l.s),
                        "box": [l.x0, l.x1, l.y0, l.y1], "chunks": nums(&l.chunks) })).collect::<Vec<_>>() })
            }
            "ground" => {
                let g = &fr().1;
                json!({ "floor": g.floor, "chan": g.chan.iter().map(|c| nums(c)).collect::<Vec<_>>() })
            }
            "land" => num(fr().0.land(x(1), x(2), x(3), x(4), &fr().1)),
            "smooth" => num(fr().0.smooth(x(1), x(2))),
            "lavaBed" => fr().0.lava_bed(x(1), x(2)).into(),
            "lavaIn" => fr().0.lava_in(pi(1), pi(2)).into(),
            "fenceNear" => fr().2.near(x(1), x(2), x(3)).into(),
            "reaches" => fr().0.reaches(x(1), x(2), x(3), x(4)).into(),
            "px" => {
                let (rm, _, h) = fr();
                let (px, py) = (pi(1), pi(2));
                json!([
                    num(rm.top_near(x(1), x(2))),
                    num(rm.lift_at(x(1), x(2))),
                    num(rm.node_lift(x(1) + 0.25, x(2) + 0.75)),
                    rm.lava_in(px, py),
                    h.inside(px, py),
                    h.on(px, py),
                    h.shuts(px, py),
                    h.pylons_in(px, py),
                    h.beside(px, py)
                ])
            }
            "fence" => {
                let h = &fr().2;
                json!({ "cx": h.cx, "cy": h.cy, "n": h.n, "pts": nums(&h.pts), "tan": nums(&h.tan), "gate": h.gate,
                    "band": h.band.iter().map(key).collect::<Vec<_>>(), "open": h.open.iter().map(key).collect::<Vec<_>>(),
                    "byPixel": h.by_pixel.iter().map(|(k, v)| json!([key(k), v])).collect::<Vec<_>>(),
                    "runsBy": h.runs_by.iter().map(|(k, v)| json!([key(k), v])).collect::<Vec<_>>(),
                    "gatePixel": key(&h.gate_pixel), "box": [h.x0, h.x1, h.y0, h.y1] })
            }
            "roadBlocks" => {
                json!(fr().2.road_blocks().iter().map(|p| json!({ "x": p.0, "y": p.1 })).collect::<Vec<_>>())
            }
            "panel" => json!(fr().2.panel(pi(1) as usize)),
            "runCuts" => nums(&fr().2.run_cuts(pi(1) as usize)),
            "curtainPoint" => nums(&fr().2.curtain_point(pi(1) as usize, pi(2) as usize)),
            _ => panic!("unknown case {name}"),
        }
    });
}
