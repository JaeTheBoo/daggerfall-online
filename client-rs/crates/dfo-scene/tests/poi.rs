//! The POI editor matches the JS (conformance/assets/poi.mjs): the UV session's weld, seams, islands and UV vertices;
//! the projections, the LSCM unwrap, the packing and the density; a UV editor script with its undo; the unwrap
//! worker's answer; poiEdit's transforms, Euler angles, keys, names and working set; the gizmo's handles, picks and
//! drags; the thumbnail's pixels and PNG bytes. Everything matches to the bit (libm is fdlibm, as V8's Math is).
//! Without the fixture each test passes empty.
// 0.7071068 is the JS script's own literal, not a constant to name.
#![allow(clippy::approx_constant)]

use dfo_scene::poi::edit::{self as pe, At, PartSpec, PoiEdit, PoiSel};
use dfo_scene::poi::gizmo::{self as gz, DragResult, Gizmo, GizmoMode, Handle, Snap};
use dfo_scene::poi::thumb::{self as th, Alpha, ThumbImage, ThumbMaterial, ThumbPiece, UvXform, Wrap};
use dfo_scene::poi::unwrap_client::UnwrapJob;
use dfo_scene::poi::uv_edit::{Projection, UvEdit, UvMode, UV_UNDO_BYTES};
use dfo_scene::poi::uv_mesh::{self as um, UnwrapOpts, UvSession, UvTransform};
use dfo_scene::poi::{PoiMesh, Submesh};
use serde_json::{json, Value};

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/poi.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

fn fnv(b: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &x in b {
        h = (h ^ x as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// Two JSON values alike: numbers equal as doubles, the rest equal.
fn close(a: &Value, b: &Value, at: &str) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!(x == y, "{at}: {x} vs {y}");
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{at}: lengths");
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                close(p, q, &format!("{at}[{i}]"));
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            let mut kx: Vec<_> = x.keys().collect();
            let mut ky: Vec<_> = y.keys().collect();
            kx.sort();
            ky.sort();
            assert_eq!(kx, ky, "{at}: keys");
            for k in kx {
                close(&x[k], &y[k], &format!("{at}.{k}"));
            }
        }
        _ => assert_eq!(a, b, "{at}"),
    }
}

fn mesh_of(v: &Value) -> PoiMesh {
    let fl = |k: &str| v[k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect::<Vec<f32>>();
    PoiMesh {
        positions: fl("positions"),
        normals: fl("normals"),
        uvs: fl("uvs"),
        indices: v["indices"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect(),
        submeshes: v["submeshes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| Submesh {
                start: s["start"].as_u64().unwrap() as usize,
                count: s["count"].as_u64().unwrap() as usize,
            })
            .collect(),
    }
}
fn hash_mesh(m: &PoiMesh) -> Value {
    let wide = m.positions.len() / 3 > 65535;
    let idx: Vec<u8> = if wide {
        m.indices.iter().flat_map(|x| x.to_le_bytes()).collect()
    } else {
        m.indices.iter().flat_map(|x| (*x as u16).to_le_bytes()).collect()
    };
    json!({
        "positions": fnv(&f32_bytes(&m.positions)), "normals": fnv(&f32_bytes(&m.normals)), "uvs": fnv(&f32_bytes(&m.uvs)),
        "indices": fnv(&idx), "wide": wide,
        "submeshes": m.submeshes.iter().map(|s| json!({"start": s.start, "count": s.count})).collect::<Vec<_>>(),
        "vertices": m.positions.len() / 3,
    })
}
fn seams_sorted(s: &UvSession) -> Vec<String> {
    let mut v: Vec<String> = s.seams.iter().map(|(a, b)| format!("{a}_{b}")).collect();
    v.sort();
    v
}
fn all(s: &UvSession) -> Vec<usize> {
    (0..s.faces).collect()
}
fn meshes(fx: &Value) -> Vec<(String, PoiMesh)> {
    ["cube", "grid", "split", "cylinder", "sphere"]
        .iter()
        .map(|n| (n.to_string(), mesh_of(&fx["meshes"][*n])))
        .collect()
}

#[test]
fn sessions_weld_seams_and_islands() {
    let Some(fx) = fixture() else { return };
    for (name, m) in meshes(&fx) {
        let want = &fx["sessions"][&name];
        let s = UvSession::new(&m, 1e-5);
        let half: Vec<usize> = all(&s).into_iter().filter(|f| f % 2 == 0).collect();
        let vx = um::uv_vertices(&s, None);
        let got = json!({
            "welded": s.welded, "edges": s.edge_key_of.len(), "seams": seams_sorted(&s),
            "islands": um::islands_of(&s, None), "islandsHalf": um::islands_of(&s, Some(&half)),
            "uvIslands": um::uv_islands_of(&s, None), "uvIslandsHalf": um::uv_islands_of(&s, Some(&half)),
            "uvVertices": { "islandOf": vx.island_of, "vertOf": vx.vert_of, "start": vx.start, "corners": vx.corners },
            "vertexCorners": um::uv_vertex_corners(&s, 4, None),
            "bounds": um::uv_bounds(&s, &um::corners_of(&half)),
            "centre": um::uv_centre(&s, &um::corners_of(&half)),
            "density": um::texel_density(&s, &all(&s), 256.0, 128.0),
            "mesh": hash_mesh(&um::mesh_from_session(&s)),
        });
        close(&got, want, &format!("sessions.{name}"));
    }
}

#[test]
fn tools_project_unwrap_pack_and_size() {
    let Some(fx) = fixture() else { return };
    for (name, m) in meshes(&fx) {
        let want = &fx["tools"][&name];
        let run = |tool: &str, f: &dyn Fn(&mut UvSession) -> Value| {
            let mut s = UvSession::new(&m, 1e-5);
            let r = f(&mut s);
            let got = json!({ "r": r, "uv": s.corner_uv, "mesh": hash_mesh(&um::mesh_from_session(&s)) });
            close(&got, &want[tool], &format!("tools.{name}.{tool}"));
        };
        let centre = [0.1, 0.9, -0.2];
        run("transform", &|s| {
            let op = UvTransform { mv: [0.25, -0.5], turn: 33.0, scale: [1.5, 0.75], pivot: None };
            um::transform_corners(s, &um::corners_of(&[0, 1, 2]), &op);
            Value::Null
        });
        run("planarY", &|s| {
            um::project_planar(s, &all(&*s), [0.0, 1.0, 0.0]);
            Value::Null
        });
        run("planarTilt", &|s| {
            um::project_planar(s, &all(&*s), [0.3, 0.8, -0.5]);
            Value::Null
        });
        run("box", &|s| {
            um::project_box(s, &all(&*s));
            Value::Null
        });
        run("cylinder", &|s| {
            um::project_cylinder(s, &all(&*s), [0.0, 1.0, 0.0], centre);
            Value::Null
        });
        run("cylinderX", &|s| {
            um::project_cylinder(s, &all(&*s), [1.0, 0.2, 0.0], [0.0; 3]);
            Value::Null
        });
        run("sphere", &|s| {
            um::project_sphere(s, &all(&*s), centre);
            Value::Null
        });
        run("unwrap", &|s| json!(um::unwrap_lscm(s, &all(&*s), UnwrapOpts::default())));
        run("unwrapHalf", &|s| {
            let f: Vec<usize> = all(s).into_iter().filter(|f| f % 3 != 0).collect();
            json!(um::unwrap_lscm(s, &f, UnwrapOpts::default()))
        });
        run("pack", &|s| {
            um::unwrap_lscm(s, &all(&*s), UnwrapOpts::default());
            let isl = um::uv_islands_of(s, None);
            json!(um::pack_islands(s, &isl, 0.01, true))
        });
        run("packBox", &|s| {
            um::project_box(s, &all(&*s));
            let isl = um::uv_islands_of(s, None);
            json!(um::pack_islands(s, &isl, 0.02, false))
        });
        run("packTight", &|s| {
            let isl = um::islands_of(s, None);
            json!(um::pack_islands(s, &isl, 0.4, true))
        });
        run("density", &|s| {
            um::project_box(s, &all(&*s));
            let isl = um::uv_islands_of(s, None);
            um::set_texel_density(s, &isl, 64.0, 256.0, 256.0);
            json!(um::texel_density(s, &all(s), 256.0, 256.0))
        });
    }
    let mut s = UvSession::new(&mesh_of(&fx["meshes"]["cylinder"]), 1e-5);
    s.seams.clear();
    let (a, b) = (s.weld[0], s.weld[17]);
    let cut = um::set_seam(&mut s, a, b, true);
    let faces = all(&s);
    let pieces = um::unwrap_lscm(&mut s, &faces, UnwrapOpts::default());
    close(&json!({ "cut": cut, "pieces": pieces, "uv": s.corner_uv }), &fx["tools"]["cutCylinder"], "cutCylinder");
}

#[test]
fn hulls_and_turns() {
    let Some(fx) = fixture() else { return };
    for (i, h) in fx["hulls"].as_array().unwrap().iter().enumerate() {
        let pts: Vec<[f64; 2]> =
            h["pts"].as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect();
        close(&json!({ "pts": pts, "hull": um::hull2(&pts), "turn": um::min_area_turn(&pts) }), h, &format!("hull{i}"));
    }
}

#[test]
fn the_uv_editor_script() {
    let Some(fx) = fixture() else { return };
    for run in fx["uvEdit"].as_array().unwrap() {
        let name = run["name"].as_str().unwrap();
        if name == "bytes" {
            let mut ed = UvEdit::new(&mesh_of(&fx["meshes"]["grid"]), 0, 2000);
            for _ in 0..3 {
                ed.transform(UvTransform { mv: [0.1, 0.0], ..Default::default() });
            }
            let got = json!([{ "undo": ed.can_undo(), "bytes": ed.undo_bytes(), "changed": ed.changed(),
                "undos": [ed.undo(), ed.undo()] }]);
            close(&got, &run["log"], "uvEdit.bytes");
            continue;
        }
        let mut ed = UvEdit::new(&mesh_of(&fx["meshes"][name]), 0, UV_UNDO_BYTES);
        let mut log = Vec::new();
        let mut snap = |ed: &mut UvEdit, op: &str, r: Value| {
            let mut sel = ed.selection();
            sel.sort();
            let mut corners = ed.selected_corners();
            corners.sort();
            log.push(json!({ "op": op, "r": r, "sel": sel, "corners": corners, "uv": ed.session.corner_uv,
                "undo": ed.can_undo(), "redo": ed.can_redo(), "bytes": ed.undo_bytes(), "changed": ed.changed(),
                "seams": seams_sorted(&ed.session) }));
        };
        snap(&mut ed, "open", Value::Null);
        let r = json!(ed.pick(0.3, 0.6, 0.05, false));
        snap(&mut ed, "pick", r);
        let r = json!(ed.pick(0.8, 0.2, 0.05, true));
        snap(&mut ed, "pickAdd", r);
        let r = json!(ed.transform(UvTransform { mv: [0.1, 0.05], turn: 20.0, scale: [1.2, 0.9], pivot: None }));
        snap(&mut ed, "transform", r);
        let r = json!(ed.flip(true));
        snap(&mut ed, "flipU", r);
        ed.set_mode(UvMode::Vertex);
        let r = json!(ed.pick(1.0, 1.0, 0.1, false));
        snap(&mut ed, "pickV", r);
        ed.begin();
        ed.drag(UvTransform { mv: [0.2, 0.1], ..Default::default() });
        ed.drag(UvTransform { mv: [0.3, -0.1], ..Default::default() });
        let r = json!(ed.end());
        snap(&mut ed, "dragEnd", r);
        ed.set_mode(UvMode::Edge);
        ed.box_select(-0.1, -0.1, 1.1, 0.5, false);
        snap(&mut ed, "boxE", Value::Null);
        let r = json!(ed.seams(true));
        snap(&mut ed, "seamsOn", r);
        let r = json!(ed.undo());
        snap(&mut ed, "undoSeams", r);
        let r = json!(ed.redo());
        snap(&mut ed, "redoSeams", r);
        ed.set_mode(UvMode::Island);
        ed.box_select(0.0, 0.0, 0.6, 0.6, false);
        snap(&mut ed, "boxI", Value::Null);
        let r = json!(ed.unwrap());
        snap(&mut ed, "unwrap", r);
        let r = json!(ed.pack(0.03, true));
        snap(&mut ed, "pack", r);
        ed.clear();
        let r = json!(ed.project(Projection::Cylinder, [0.0, 1.0, 0.0]));
        snap(&mut ed, "projectCyl", r);
        let r = json!(ed.project(Projection::Box, [0.0, 1.0, 0.0]));
        snap(&mut ed, "projectBox", r);
        let r = json!(ed.project(Projection::Z, [0.0, 1.0, 0.0]));
        snap(&mut ed, "projectZ", r);
        let r = json!(ed.fit());
        snap(&mut ed, "fit", r);
        let r = json!(ed.density(128.0, 128.0));
        snap(&mut ed, "density", r);
        let r = json!(ed.set_density(32.0, 128.0, 128.0));
        snap(&mut ed, "setDensity", r);
        ed.set_mode(UvMode::Face);
        ed.select_all();
        snap(&mut ed, "selectAll", Value::Null);
        let r = json!(ed.undo());
        snap(&mut ed, "undo1", r);
        let r = json!(ed.undo());
        snap(&mut ed, "undo2", r);
        let r = json!(ed.redo());
        snap(&mut ed, "redo1", r);
        close(&Value::Array(log), &run["log"], &format!("uvEdit.{name}"));
        close(&hash_mesh(&ed.result()), &run["result"], &format!("uvEdit.{name}.result"));
    }
}

#[test]
fn the_unwrap_job_answers_as_the_worker() {
    let Some(fx) = fixture() else { return };
    let job = UnwrapJob {
        mesh: mesh_of(&fx["meshes"]["sphere"]),
        faces: (0..50).map(|i| i * 2).collect(),
        seams: vec![(0, 1), (1, 2)],
    };
    let r = job.run();
    let got = json!([{ "corners": r.corners, "uvs": r.uvs, "pieces": r.pieces, "triangles": r.triangles }]);
    close(&got, &fx["worker"], "worker");
    // laid into an editor as one step
    let mut ed = UvEdit::new(&job.mesh, 0, UV_UNDO_BYTES);
    let j = ed.unwrap_job().expect("free");
    assert!(ed.busy() && !ed.flip(true));
    assert_eq!(ed.land(&j.run()), j.run().pieces);
    assert!(!ed.busy() && ed.can_undo());
}

fn v3(v: &Value) -> [f64; 3] {
    std::array::from_fn(|i| v[i].as_f64().unwrap())
}

#[test]
fn edits_transforms_names_and_steps() {
    let Some(fx) = fixture() else { return };
    let e = &fx["edits"];
    let quats = [
        [0.0, 0.0, 0.0, 1.0],
        [0.3, 0.1, -0.2, 0.9],
        [0.7071068, 0.0, 0.0, 0.7071068],
        [0.0, 0.7071068, 0.0, 0.7071068],
        [0.5, 0.5, 0.5, 0.5],
        [0.5, -0.5, 0.5, 0.5],
        [-0.2, 0.4, 0.1, -0.8],
    ];
    let eulers = [
        [0.0, 0.0, 0.0],
        [10.0, 20.0, 30.0],
        [90.0, 45.0, 0.0],
        [-90.0, 10.0, 5.0],
        [359.99, 180.0, 270.5],
        [45.0, 405.0, -30.0],
    ];
    close(&json!(quats.map(pe::tidy_quat)), &e["tidyQuats"], "tidyQuats");
    close(&json!(quats.map(|q| pe::euler_of_quat(pe::tidy_quat(q)))), &e["eulerOf"], "eulerOf");
    close(&json!(eulers.map(pe::quat_of_euler)), &e["quatOf"], "quatOf");
    close(&json!(eulers.map(|x| pe::euler_of_quat(pe::quat_of_euler(x)))), &e["roundTrip"], "roundTrip");
    for (i, c) in e["places"].as_array().unwrap().iter().enumerate() {
        let (p, d) = (&c["p"], v3(&c["d"]));
        let mut q = p.clone();
        pe::move_place(&mut q, d);
        let mut r = p.clone();
        pe::rotate_place(&mut r, [0.0, 1.0, 0.0], 37.5);
        pe::rotate_place(&mut r, [1.0, 0.5, 0.0], -12.0);
        let mut s = p.clone();
        pe::scale_place(&mut s, 1.2345678);
        let got = json!({ "p": p, "d": d, "moved": q, "turned": r, "sized": s, "metres": pe::map_metres_of(p) });
        close(&got, c, &format!("places{i}"));
    }
    let place = json!({ "px": 1, "py": 2, "x": 3, "z": 4, "y": 5, "r": pe::quat_of_euler([10.0, 50.0, 0.0]), "s": 2 });
    let part = json!({ "key": "a", "t": [1, 2, 3], "r": [0, 0, 0, 1], "s": [1, 1, 1] });
    for (i, c) in e["parts"].as_array().unwrap().iter().enumerate() {
        let d = v3(&c["d"]);
        let mut q = part.clone();
        pe::move_part(&place, &mut q, d);
        pe::rotate_part(&place, &mut q, [0.0, 0.0, 1.0], 30.0);
        pe::scale_part(&mut q, [2.0, -0.5, 0.0001]);
        let got = json!({ "d": d, "part": q, "worldQuat": pe::part_world_quat(&place, &q),
            "worldOffset": pe::part_world_offset(&place, &q), "toPlace": pe::world_to_place(&place, d) });
        close(&got, c, &format!("parts{i}"));
    }
    let doc = json!({ "parts": [{ "key": "tower" }, { "key": "tower-2" }, { "key": "part" }] });
    for k in e["keys"].as_array().unwrap() {
        assert_eq!(pe::unique_key(&doc, k["w"].as_str().unwrap()), k["k"].as_str().unwrap(), "key of {}", k["w"]);
    }
    for n in e["names"].as_array().unwrap() {
        assert_eq!(pe::law_name(n["n"].as_str().unwrap(), pe::POI_NAME_MAX), n["out"].as_str().unwrap(), "{}", n["n"]);
    }
    let np = pe::new_part(
        &json!({ "parts": [{ "key": "crate" }] }),
        &PartSpec {
            mesh: "abc".into(),
            submeshes: 2,
            name: "Crate".into(),
            materials: vec![json!({ "alpha": "blend" })],
            t: [1.23456789, 0.0, -2.0],
            r: [0.0, 0.3, 0.0, 0.9],
            s: [1.0, 2.0, 3.0],
        },
    );
    close(&np, &e["newPart"], "newPart");
    let at = At { px: 5, py: 6, x: 900.0, z: -10.0, y: 2.00004, name: " My  POI ".into() };
    let new_doc = pe::new_poi_doc("poi-x", &at);
    close(&new_doc, &e["newDoc"], "newDoc");
    close(&pe::new_light([0.123456789, 2.0, -1.0]), &e["newLight"], "newLight");

    // the working set: the same script
    let mut n: u32 = 0;
    let rand = Box::new(move || {
        std::array::from_fn(|_| {
            n = (n * 37 + 11) & 255;
            n as u8
        })
    });
    let mut ed = PoiEdit::new(rand, pe::POI_UNDO_DEPTH);
    let mut log = Vec::new();
    let sel_json = |s: Option<&PoiSel>| match s {
        None => Value::Null,
        Some(s) => json!({ "id": s.id, "part": s.part, "light": s.light }),
    };
    let mut snap = |ed: &PoiEdit, op: &str, r: Value| {
        let ids = ed.ids();
        log.push(json!({ "op": op, "r": r, "ids": ids, "sel": sel_json(ed.selection()), "undo": ed.can_undo(),
            "redo": ed.can_redo(), "undoLabel": ed.undo_label(), "redoLabel": ed.redo_label(),
            "dirty": ids.iter().map(|id| ed.dirty(id)).collect::<Vec<_>>(),
            "docs": ids.iter().map(|id| ed.doc_of(id).cloned()).collect::<Vec<_>>(),
            "entries": ids.iter().map(|id| { let e = ed.entry_of(id).unwrap();
                json!({ "saved": e.saved.is_some(), "base": e.base, "rev": e.rev, "state": e.state }) }).collect::<Vec<_>>(),
            "dragging": ed.dragging() }));
    };
    ed.open("poi-live", &new_doc, None, Some(7), Some(7), "live");
    snap(&ed, "open", Value::Null);
    let mut fill = |d: &mut Value| {
        let p = pe::new_part(d, &PartSpec { mesh: "m".into(), submeshes: 1, ..Default::default() });
        d["parts"].as_array_mut().unwrap().push(p);
    };
    let at = At { px: 1, py: 1, x: 10.0, z: 10.0, y: 0.0, name: "New".into() };
    let id = ed.create(&at, Some(&mut fill), None);
    snap(&ed, "create", json!(id));
    let sel = PoiSel { id: id.clone(), part: Some("part".into()), light: None };
    let r = ed.edit(&id, "move", |d| pe::move_place(&mut d["place"], [5.0, 1.0, 5.0]), Some(Some(sel)));
    snap(&ed, "edit", json!(r));
    let r = ed.edit(&id, "nothing", |_| {}, None);
    snap(&ed, "editNothing", json!(r));
    ed.begin("poi-live", "drag");
    ed.preview(|d| pe::move_place(&mut d["place"], [1.0, 0.0, 0.0]));
    ed.preview(|d| pe::move_place(&mut d["place"], [2.0, 0.0, 0.0]));
    snap(&ed, "dragging", Value::Null);
    let r = ed.commit();
    snap(&ed, "commit", json!(r));
    let r = ed.undo();
    snap(&ed, "undo", json!(r));
    let r = ed.undo();
    snap(&ed, "undo2", json!(r));
    let r = ed.redo();
    snap(&ed, "redo", json!(r));
    ed.mark_saved(&id, Some(3), "draft", None, None, false);
    snap(&ed, "saved", Value::Null);
    let r = ed.remove(&id, "remove");
    snap(&ed, "remove", json!(r));
    for op in ["undoRemove", "undoCreate", "undoCreate2"] {
        let r = ed.undo();
        snap(&ed, op, json!(r));
    }
    let r = ed.redo();
    snap(&ed, "redoCreate", json!(r));
    ed.select(Some(PoiSel { id: "poi-live".into(), part: Some("gone".into()), light: Some(3) }));
    snap(&ed, "selectGone", Value::Null);
    ed.close("poi-live");
    snap(&ed, "close", Value::Null);
    close(&Value::Array(log), &e["log"], "edits.log");
}

fn handle_of(s: &str) -> Handle {
    match s {
        "x" => Handle::X,
        "y" => Handle::Y,
        "z" => Handle::Z,
        "xy" => Handle::Xy,
        "yz" => Handle::Yz,
        "xz" => Handle::Xz,
        "view" => Handle::View,
        _ => Handle::All,
    }
}
fn mode_of(s: &str) -> GizmoMode {
    match s {
        "move" => GizmoMode::Move,
        "turn" => GizmoMode::Turn,
        _ => GizmoMode::Size,
    }
}
fn drag_json(r: Option<DragResult>) -> Value {
    match r {
        None => Value::Null,
        Some(DragResult::Move(m)) => json!({ "move": m }),
        Some(DragResult::Turn { axis, deg }) => json!({ "turn": { "axis": axis, "deg": deg } }),
        Some(DragResult::Size(s)) => json!({ "size": s }),
    }
}

#[test]
fn gizmo_handles_picks_and_drags() {
    let Some(fx) = fixture() else { return };
    let g = &fx["gizmos"];
    let c = [2.0, 1.0, 3.0];
    let fov = 1.0471975511965976;
    for s in g["shapes"].as_array().unwrap() {
        let (v, l) = (v3(&s["v"]), s["L"].as_f64().unwrap());
        let ax: [[f64; 3]; 3] = std::array::from_fn(|i| v3(&s["ax"][i]));
        let mode = mode_of(s["mode"].as_str().unwrap());
        close(&json!(gz::gizmo_size([0.0, 2.0, -5.0], v, c, fov, 720.0, gz::POI_GIZMO_PX)), &s["L"], "size");
        let shape: Vec<Value> = gz::gizmo_shape(mode, c, &ax, l, v)
            .iter()
            .map(|h| {
                let kind = format!("{:?}", h.kind).to_lowercase();
                let segs: Vec<f64> = h.segs.iter().flat_map(|s| s.iter().flatten().copied()).collect();
                json!({ "handle": h.handle.name(), "kind": kind, "hidden": h.hidden, "segs": segs })
            })
            .collect();
        close(&Value::Array(shape), &s["shape"], "shape");
    }
    for p in g["picks"].as_array().unwrap() {
        let (v, mode) = (v3(&p["v"]), mode_of(p["mode"].as_str().unwrap()));
        let ax: [[f64; 3]; 3] = std::array::from_fn(|i| v3(&p["ax"][i]));
        let l = gz::gizmo_size([0.0, 2.0, -5.0], v, c, fov, 720.0, gz::POI_GIZMO_PX);
        let px = gz::gizmo_size([0.0, 2.0, -5.0], v, c, fov, 720.0, 1.0);
        let giz = Gizmo { mode, c, axes: ax, l, view_dir: v, px_world: px };
        let h = gz::pick_handle(&giz, v3(&p["o"]), v3(&p["d"]), gz::POI_GIZMO_PICK_PX);
        assert_eq!(json!(h.map(|h| h.name())), p["handle"], "pick {p}");
    }
    for d in g["drags"].as_array().unwrap() {
        let (v, mode, l) = (v3(&d["v"]), mode_of(d["mode"].as_str().unwrap()), d["L"].as_f64().unwrap());
        let ax: [[f64; 3]; 3] = std::array::from_fn(|i| v3(&d["ax"][i]));
        let giz = Gizmo { mode, c, axes: ax, l, view_dir: v, px_world: 0.0 };
        let s = gz::begin_gizmo_drag(&giz, handle_of(d["handle"].as_str().unwrap()), v3(&d["o"]), v);
        let o2 = v3(&d["o2"]);
        let got = json!({ "mode": d["mode"], "v": v, "ax": ax, "handle": d["handle"], "o": d["o"], "o2": o2, "L": l,
            "begun": s.is_some(),
            "free": s.as_ref().map_or(Value::Null, |s| drag_json(gz::drag_result(s, o2, v, None))),
            "snapped": s.as_ref().map_or(Value::Null, |s| drag_json(gz::drag_result(s, o2, v, Some(Snap { mv: 0.25, turn: 15.0, size: 0.1 })))) });
        close(&got, d, "drag");
    }
    let rp = [
        gz::ray_plane([0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]),
        gz::ray_plane([0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, -5.0], [0.0, 0.0, 1.0]),
        gz::ray_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]),
    ];
    close(&json!(rp), &g["rayPlane"], "rayPlane");
    let seg = |a: [f64; 3], b: [f64; 3]| {
        let (dist, t, s) = gz::ray_segment([0.0; 3], [0.0, 0.0, 1.0], a, b);
        json!({ "dist": dist, "t": t, "s": s })
    };
    let rs = [
        seg([1.0, -1.0, 5.0], [1.0, 1.0, 5.0]),
        seg([1.0, 0.0, -5.0], [1.0, 0.0, -3.0]),
        seg([1.0, 0.0, 2.0], [1.0, 0.0, 8.0]),
    ];
    close(&json!(rs), &g["raySegment"], "raySegment");
}

#[test]
fn thumbnails_draw_and_write_as_the_js() {
    let Some(fx) = fixture() else { return };
    let t = &fx["thumbs"];
    let pic = ThumbImage { width: 4, height: 4, data: (0..64u32).map(|i| ((i * 53 + 17) & 255) as u8).collect() };
    let cube = mesh_of(&fx["meshes"]["cube"]);
    let split = mesh_of(&fx["meshes"]["split"]);
    let pieces = vec![
        ThumbPiece {
            mesh: cube.clone(),
            t: [0.0; 3],
            r: [0.0, 0.0, 0.0, 1.0],
            s: [1.0; 3],
            materials: vec![ThumbMaterial { color: [0.8, 0.4, 0.2, 1.0], ..Default::default() }],
        },
        ThumbPiece {
            mesh: cube,
            t: [1.4, 0.2, 0.0],
            r: pe::quat_of_euler([10.0, 35.0, 5.0]),
            s: [0.6, 1.2, 0.6],
            materials: vec![ThumbMaterial {
                picture: Some(pic.clone()),
                wrap: [Wrap::Repeat, Wrap::Mirror],
                uv: Some(UvXform { offset: [0.1, 0.2], scale: [2.0, 1.5], rotation: 0.3 }),
                ..Default::default()
            }],
        },
        ThumbPiece {
            mesh: split,
            t: [-1.0, -0.6, 0.5],
            r: [0.0, 0.0, 0.0, 1.0],
            s: [0.3, 0.3, -0.3],
            materials: vec![
                ThumbMaterial {
                    color: [0.2, 0.9, 0.3, 0.5],
                    alpha: Alpha::Blend,
                    two_sided: true,
                    ..Default::default()
                },
                ThumbMaterial {
                    picture: Some(pic),
                    alpha: Alpha::Cutout,
                    cutoff: 0.4,
                    wrap: [Wrap::Clamp, Wrap::Clamp],
                    ..Default::default()
                },
            ],
        },
    ];
    for want in t["renders"].as_array().unwrap() {
        let size = want["size"].as_u64().unwrap() as usize;
        let img = th::render_thumb(&pieces, size);
        let alpha: u64 = img.data.iter().skip(3).step_by(4).map(|&a| a as u64).sum();
        let png = th::encode_png(&img);
        let got =
            json!({ "size": size, "data": fnv(&img.data), "alphaSum": alpha, "png": fnv(&png), "pngBytes": png.len() });
        close(&got, want, &format!("thumb{size}"));
    }
    assert_eq!(json!(fnv(&th::render_thumb(&[], 8).data)), t["empty"]);
    let e = th::thumb_eye();
    close(&json!({ "f": e.f, "right": e.right, "up": e.up }), &t["eye"], "eye");
    let (key, fill) = th::thumb_lights();
    close(&json!(key), &t["key"], "key");
    close(&json!(fill), &t["fill"], "fill");
    let tiny = ThumbImage { width: 3, height: 2, data: (0..24u32).map(|i| (i * 10) as u8).collect() };
    assert_eq!(json!(th::encode_png(&tiny)), t["tinyPng"]);
    // the PNG reads back as the picture it was made from
    let dec = png::Decoder::new(std::io::Cursor::new(th::encode_png(&tiny)));
    let mut reader = dec.read_info().expect("a PNG");
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut buf).expect("a frame");
    assert_eq!(buf, tiny.data);
}
