//! Holds `dfo_actors::nav` to the JS navmesh: replays every case `conformance/actors/nav.mjs` recorded. Each bake
//! is rebaked from its own soup; the shipped form, the landed anchors and every path match bit for bit.

mod common;
use common::*;
use dfo_actors::nav::bake::*;
use dfo_actors::nav::mesh::*;
use dfo_actors::nav::raster::triangles_to_colliders;

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(n).collect()
}
fn v3(v: &Value) -> [f64; 3] {
    [n(&v[0]), n(&v[1]), n(&v[2])]
}
fn opt_f(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(n(v))
    }
}

fn check_cols(what: &str, got: &[Collider], want: &Value) {
    let want = want.as_array().unwrap();
    assert_eq!(got.len(), want.len(), "{what}: box count");
    for (g, w) in got.iter().zip(want) {
        for (k, x) in [("x0", g.x0), ("x1", g.x1), ("z0", g.z0), ("z1", g.z1), ("top", g.top)] {
            check(&format!("{what} {k}"), x, &w[k]);
        }
        check(&format!("{what} bottom"), g.bottom.unwrap(), &w["bottom"]);
        assert_eq!(g.no_nav_top, w["noNavTop"].as_bool().unwrap(), "{what} noNavTop");
    }
}

fn check_path(what: &str, got: Option<Vec<[f64; 3]>>, want: &Value) {
    match got {
        None => assert!(want.is_null(), "{what}: got no path, JS {want}"),
        Some(pts) => {
            let w = want.as_array().unwrap_or_else(|| panic!("{what}: got {pts:?}, JS null"));
            assert_eq!(pts.len(), w.len(), "{what}: waypoint count {pts:?} vs {want}");
            for (k, (p, q)) in pts.iter().zip(w).enumerate() {
                for c in 0..3 {
                    check(&format!("{what} pt {k}.{c}"), p[c], &q[c]);
                }
            }
        }
    }
}

fn collider(v: &Value) -> Collider {
    let f = |k: &str| v.get(k).map(n).unwrap_or(f64::NAN);
    let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    Collider {
        x0: f("x0"),
        x1: f("x1"),
        z0: f("z0"),
        z1: f("z1"),
        top: f("top"),
        bottom: v.get("bottom").map(n),
        ramp: b("ramp").then(|| Ramp { along_x: v["axis"] == "x", y_lo: f("yLo"), y_hi: f("yHi") }),
        obb: v.get("obb").map(|o| Obb {
            cx: n(&o["cx"]),
            cz: n(&o["cz"]),
            cs: n(&o["cs"]),
            sn: n(&o["sn"]),
            hu: n(&o["hu"]),
            hw: n(&o["hw"]),
        }),
        ray_only: b("rayOnly"),
        no_nav_top: b("noNavTop"),
    }
}

#[test]
fn nav_matches_js() {
    let cases = load("nav");
    let mut counts = std::collections::BTreeMap::new();
    for (ci, c) in cases.iter().enumerate() {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        *counts.entry(f).or_insert(0) += 1;
        let what = format!("#{ci} {f}");
        match f {
            "raster" => {
                let idx: Vec<u32> = nums(&a["idx"]).iter().map(|&x| x as u32).collect();
                let got = triangles_to_colliders(&nums(&a["pos"]), &idx, n(&a["cs"]), n(&a["maxSlope"]));
                check_cols(&what, &got, r);
            }
            "empty" => assert_eq!(triangles_to_colliders(&[], &[], AGENT.cs, AGENT.max_slope).len() as f64, n(r)),
            "bake" => bake_case(&what, a, r),
            "arena" => arena_case(&what, a, r),
            "input" => {
                let (c, s) = (n(&a["c"]), n(&a["sn"]));
                let mut buckets = vec![
                    SoupBucket { tris: vec![[[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [0.0, 0.2, 1.0]]], t: None, r: None },
                    SoupBucket {
                        tris: vec![
                            [[0.1, 0.2, 0.3], [1.7, -0.4, 0.2], [0.3, 0.9, 1.1]],
                            [[2.0, 2.0, 2.0], [3.0, 2.0, 2.0], [2.0, 2.0, 3.0]],
                        ],
                        t: Some([100.1, -3.3, 7.7]),
                        r: Some([c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c]),
                    },
                ];
                if !a["exclude"].as_bool().unwrap() {
                    buckets.push(SoupBucket {
                        tris: vec![[[5.0, 5.0, 5.0], [6.0, 5.0, 5.0], [5.0, 5.0, 6.0]]],
                        t: None,
                        r: None,
                    });
                }
                let got = nav_input_from_buckets(&buckets);
                let wp = nums(&r["positions"]);
                assert_eq!(got.positions.len(), wp.len());
                for (k, (g, w)) in got.positions.iter().zip(&wp).enumerate() {
                    assert!(same(*g, *w), "{what} pos {k}: {g} vs {w}");
                }
                assert_eq!(got.indices.iter().map(|&i| i as f64).collect::<Vec<_>>(), nums(&r["indices"]));
                check(&what, got.min_y, &r["minY"]);
                check(&what, got.max_y, &r["maxY"]);
                assert_eq!(got.tris as f64, n(&r["tris"]));
            }
            "degenerate" => {
                assert_eq!(bake_is_degenerate(n(&a[0]) as usize, n(&a[1]) as usize), r.as_bool().unwrap(), "{what}")
            }
            "cacheKey" => {
                let anchors: Vec<[f64; 3]> =
                    a["anchors"].as_array().map(|l| l.iter().map(v3).collect()).unwrap_or_default();
                let anchor = if a["anchor"].is_null() { None } else { Some(v3(&a["anchor"])) };
                let got =
                    nav_cache_key("dun:1204685", 1234, n(&a["minY"]), n(&a["maxY"]), SOUP_AGENT, anchor, &anchors);
                assert_eq!(got, r.as_str().unwrap(), "{what}");
            }
            _ => panic!("unknown case {f}"),
        }
    }
    eprintln!("nav cases: {counts:?}");
}

fn bake_case(what: &str, a: &Value, r: &Value) {
    let name = a["name"].as_str().unwrap();
    let what = format!("{what} {name}");
    let positions = nums(&a["positions"]);
    let indices: Vec<u32> = nums(&a["indices"]).iter().map(|&x| x as u32).collect();
    let min_y = n(&a["minY"]);
    let anchor = v3(&a["anchor"]);
    let anchors: Vec<[f64; 3]> = a["anchors"].as_array().unwrap().iter().map(v3).collect();
    let input = SoupInput { positions, indices, min_y, max_y: f64::NAN, tris: 0 };
    let (baked, bake) = bake_here(&input, anchor, &anchors, SOUP_AGENT).expect("bakes");

    let st = &r["stats"];
    assert_eq!(bake.stats.tris as f64, n(&st["tris"]), "{what} tris");
    assert_eq!(bake.stats.boxes as f64, n(&st["boxes"]), "{what} boxes");
    assert_eq!(bake.stats.cells as f64, n(&st["cells"]), "{what} cells");
    assert_eq!(bake.stats.polys as f64, n(&st["polys"]), "{what} polys");

    let wb = &r["baked"];
    let wv = nums(&wb["v"]);
    assert_eq!(baked.v.len(), wv.len(), "{what} verts");
    for (k, (g, w)) in baked.v.iter().zip(&wv).enumerate() {
        assert!(same(*g, *w), "{what} v[{k}]: {g} vs {w}");
    }
    let wp: Vec<Vec<usize>> =
        wb["p"].as_array().unwrap().iter().map(|p| nums(p).iter().map(|&x| x as usize).collect()).collect();
    assert_eq!(baked.p, wp, "{what} polys");
    assert_eq!(baked.reg.iter().map(|&x| x as f64).collect::<Vec<_>>(), nums(&wb["reg"]), "{what} reg");
    assert_eq!(baked.walk.iter().map(|&x| x as f64).collect::<Vec<_>>(), nums(&wb["walk"]), "{what} walk");
    check(&what, baked.xmin, &wb["xmin"]);
    check(&what, baked.zmin, &wb["zmin"]);
    assert_eq!((baked.nx as f64, baked.nz as f64), (n(&wb["nx"]), n(&wb["nz"])));

    let mut all = vec![anchor];
    all.extend(&anchors);
    all.push([anchor[0], anchor[1] + 5.0, anchor[2]]);
    let landed = land_anchors(&bake.chf, &all, ANCHOR_Y_TOLERANCE);
    let wl = r["landed"].as_array().unwrap();
    assert_eq!(landed.len(), wl.len(), "{what} landed");
    for (g, w) in landed.iter().zip(wl) {
        check(&what, g.x, &w["x"]);
        check(&what, g.y.unwrap(), &w["y"]);
        check(&what, g.z, &w["z"]);
    }

    let nav = hydrate_here(&baked, bake.cols.clone(), min_y).expect("hydrates");
    for (k, q) in r["paths"].as_array().unwrap().iter().enumerate() {
        check_path(&format!("{what} path {k}"), find_path(&nav, v3(&q["s"]), v3(&q["g"])), &q["p"]);
    }
    let fresh = bake.nav().expect("fresh nav");
    for (k, q) in r["fresh"].as_array().unwrap().iter().enumerate() {
        check_path(&format!("{what} fresh {k}"), find_path(&fresh, v3(&q["s"]), v3(&q["g"])), &q["p"]);
        check_path(&format!("{what} navPath {k}"), nav_path(Some(&fresh), v3(&q["s"]), v3(&q["g"])), &q["p2"]);
    }
    for (k, q) in r["reach"].as_array().unwrap().iter().enumerate() {
        let t = reachable_from(&nav, v3(&q["from"]));
        match (&t, q["r"].as_array()) {
            (None, None) => {}
            (Some(t), Some(want)) => {
                for (p, w) in q["pts"].as_array().unwrap().iter().zip(want) {
                    assert_eq!(t.test(v3(p)), w.as_bool().unwrap(), "{what} reach {k} at {p}");
                }
            }
            _ => panic!("{what} reach {k}: got {}, JS {}", t.is_some(), q["r"]),
        }
    }
    for l in r["linear"].as_array().unwrap() {
        assert_eq!(locate_poly_linear(&nav, n(&l[0]), n(&l[1])) as f64, n(&l[2]), "{what} linear {l}");
    }
}

fn arena_case(what: &str, a: &Value, r: &Value) {
    let what = format!("{what} {}", a["gname"]);
    let cols: Vec<Collider> = a["cols"].as_array().unwrap().iter().map(collider).collect();
    let ground = if a["ground"].is_null() {
        None
    } else {
        Some(Ground { at: n(&a["ground"]["at"]), min: opt_f(&a["ground"]["min"]) })
    };
    let holes: Vec<Hole> = a["holes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| Hole { x0: n(&h["x0"]), x1: n(&h["x1"]), z0: n(&h["z0"]), z1: n(&h["z1"]) })
        .collect();
    let nav = build_nav(&cols, AGENT, &holes, ground).expect("solid");
    assert_eq!((nav.nx as f64, nav.nz as f64), (n(&r["nx"]), n(&r["nz"])), "{what} grid");
    check(&what, nav.ny, &r["ny"]);
    check(&what, nav.ymin, &r["ymin"]);
    for (i, (g, w)) in nav.cells.iter().zip(r["cells"].as_array().unwrap()).enumerate() {
        let w = w.as_array().unwrap();
        assert_eq!(g.len(), w.len(), "{what} cell {i}");
        for (s, ws) in g.iter().zip(w) {
            check(&what, s.smin, &ws[0]);
            check(&what, s.smax, &ws[1]);
            assert_eq!(s.walkable, n(&ws[2]) == 1.0, "{what} cell {i} walkable");
        }
    }
    let mut chf = build_compact(&nav, AGENT);
    build_regions(
        &mut chf,
        &RegionOpts { anchors: Some(vec![Anchor { x: 1.0, y: Some(0.0), z: 1.0 }]), ..RegionOpts::default() },
    );
    assert_eq!(chf.nreg as f64, n(&r["nreg"]), "{what} nreg");
    build_contours(&mut chf, None);
    let wc = r["contours"].as_array().unwrap();
    assert_eq!(chf.contours.len(), wc.len(), "{what} contours");
    for (g, w) in chf.contours.iter().zip(wc) {
        assert_eq!(g.reg as f64, n(&w["reg"]));
        assert_eq!(g.hole, w["hole"].as_bool().unwrap());
        assert_eq!(g.raw_len as f64, n(&w["raw"]));
        let flat: Vec<f64> = g.verts.iter().flat_map(|v| [v.x, v.z, v.y, v.rn as f64]).collect();
        let wv = nums(&w["v"]);
        assert_eq!(flat.len(), wv.len(), "{what} contour verts");
        for (x, y) in flat.iter().zip(&wv) {
            assert!(same(*x, *y), "{what} contour {x} vs {y}");
        }
    }
    build_poly_mesh(&mut chf, None, None);
    build_poly_mesh_detail(&mut chf, ColliderSet::new(cols));
    let mesh = chf.mesh.as_ref().unwrap();
    let wv = nums(&r["verts"]);
    let flat: Vec<f64> = mesh.verts.iter().flat_map(|v| [v.x, v.z, v.y]).collect();
    assert_eq!(flat.len(), wv.len(), "{what} mesh verts");
    for (k, (x, y)) in flat.iter().zip(&wv).enumerate() {
        assert!(same(*x, *y), "{what} mesh vert {k}: {x} vs {y}");
    }
    let polys: Vec<Vec<f64>> = mesh
        .polys
        .iter()
        .map(|p| std::iter::once(p.reg as f64).chain(p.verts.iter().map(|&v| v as f64)).collect())
        .collect();
    let wp: Vec<Vec<f64>> = r["polys"].as_array().unwrap().iter().map(nums).collect();
    assert_eq!(polys, wp, "{what} polys");
    let neis: Vec<Vec<f64>> = mesh.polys.iter().map(|p| p.neis.iter().map(|&q| q as f64).collect()).collect();
    let wn: Vec<Vec<f64>> = r["neis"].as_array().unwrap().iter().map(nums).collect();
    assert_eq!(neis, wn, "{what} neis");
    let q = Nav::from_compact(&chf).unwrap();
    for (k, p) in r["paths"].as_array().unwrap().iter().enumerate() {
        check_path(&format!("{what} path {k}"), find_path(&q, v3(&p["s"]), v3(&p["g"])), &p["p"]);
    }
}

#[test]
fn bad_soups_never_panic() {
    let tri = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| vec![a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]];
    let soups = [
        tri([f64::INFINITY, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        tri([-1e12, 0.0, -1e12], [1e12, 0.0, -1e12], [0.0, 0.0, 1e12]),
        tri([0.0, f64::NAN, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        tri([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        vec![],
    ];
    for s in soups {
        let idx: Vec<u32> = (0..(s.len() / 3) as u32).chain([7, 8, u32::MAX]).collect();
        for floor in [0.0, f64::NAN, f64::NEG_INFINITY] {
            if let Some(b) = bake_soup(&s, &idx, floor, [0.2, 0.0, 0.2], &[[f64::NAN, 0.0, 0.0]], SOUP_AGENT) {
                if let Some(nav) = b.nav() {
                    let _ = find_path(&nav, [0.2, 0.0, 0.2], [f64::NAN, f64::INFINITY, -1.0]);
                    let _ = reachable_from(&nav, [0.1, 0.0, 0.1]).map(|r| r.test([f64::NAN; 3]));
                }
            }
        }
    }
    let bad = Baked {
        v: vec![0.0, 0.0, 0.0],
        stride: 3,
        p: vec![vec![0, 5, 1]],
        reg: vec![],
        walk: vec![],
        cs: 0.25,
        xmin: 0.0,
        zmin: 0.0,
        nx: 1,
        nz: 1,
        nvp: 6,
    };
    assert!(hydrate_baked_nav(&bad, ColliderSet::new(vec![]), None).is_none());
    assert!(build_nav(
        &[Collider { x0: 0.0, x1: 1e9, z0: 0.0, z1: 1e9, top: 1.0, ..Collider::default() }],
        AGENT,
        &[],
        None
    )
    .is_none());
}
