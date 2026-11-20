//! The jungle's trees and canopy against the JS (conformance/assets/jungle.mjs): the owner's files read, meshed,
//! measured, packed, and the canopy's light, hash for hash. Skips without the fixture.

use dfo_scene::jungle::canopy::{self, CanopyState};
use dfo_scene::jungle::models::{self as jm, PairHalf, PairSub, Picture, JUNGLE_SPECIES};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn u16s(v: &[u16]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

fn source(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/assets/jungle/source").join(name)
}
fn text(name: &str) -> String {
    std::fs::read_to_string(source(name)).expect("the owner's file")
}
fn picture(name: &str) -> (usize, usize, Vec<u8>) {
    let file = std::io::BufReader::new(std::fs::File::open(source(name)).expect("picture"));
    let mut r = png::Decoder::new(file).read_info().expect("png");
    let mut buf = vec![0; r.output_buffer_size().expect("size")];
    let info = r.next_frame(&mut buf).expect("frame");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width as usize, info.height as usize, buf)
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/jungle.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}
fn same(fx: &Value, path: &str, got: Value) {
    let want = fx.pointer(path).unwrap_or_else(|| panic!("fixture has no {path}"));
    assert_eq!(&got, want, "{path}");
}
fn mesh_row(vertices: &[f32], indices: &[u16], subs: Option<&[jm::Sub]>, min: [f64; 3], max: [f64; 3]) -> Value {
    let subs = subs.map(|s| s.iter().map(|s| json!([s.material, s.at, s.count])).collect::<Vec<_>>());
    json!({
        "vertexCount": vertices.len() / 8,
        "vertices": f32s(vertices),
        "indices": u16s(indices),
        "subs": subs,
        "box": f64s(&[min, max].concat()),
    })
}

#[test]
fn the_trees_match_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("jungle: no fixture, skipped");
        return;
    };
    let texts: Vec<(String, String)> = JUNGLE_SPECIES
        .iter()
        .map(|s| {
            let (o, m) = jm::jungle_files(s);
            (text(&o), text(&m))
        })
        .collect();
    let refs: Vec<(&str, &str)> = texts.iter().map(|(o, m)| (o.as_str(), m.as_str())).collect();
    let species = jm::read_jungle_species(&refs).expect("five trees");
    for (k, m) in species.meshes.iter().enumerate() {
        let (width, height, data) = picture(&species.pictures[k]);
        let pic = Picture { width, height, data: &data };
        let ms = jm::measure_tree(&m.vertices, &m.indices, &pic, 0.1);
        let mut n = 0;
        let mut pts = Vec::new();
        jm::each_drawn(&m.vertices, &m.indices, &pic, 0.25, 0, m.indices.len(), |x, y, z| {
            n += 1;
            if n <= 4000 {
                pts.extend([x, y, z]);
            }
        });
        let cover: Vec<f64> = jm::jungle_cover(k, 1.3).iter().flat_map(|c| [c.r, c.h, c.lift]).collect();
        let mut row = mesh_row(&m.vertices, &m.indices, None, m.min, m.max);
        let o = row.as_object_mut().unwrap();
        o.insert("root".into(), json!(f64s(&m.root)));
        o.insert("material".into(), json!(m.material));
        o.insert("picture".into(), json!(species.pictures[k]));
        o.insert("measures".into(), json!(f64s(&[ms.foot, ms.crown, ms.crown_from, ms.trunk, ms.height])));
        o.insert("drawn".into(), json!({ "count": n, "first": f64s(&pts) }));
        o.insert("cover".into(), json!(f64s(&cover)));
        let mut want = fx.pointer(&format!("/trees/{k}")).unwrap().clone();
        want.as_object_mut().unwrap().remove("subs");
        o.remove("subs");
        assert_eq!(row, want, "tree {k}");
    }
    for (i, f) in ["pine", "pine-1", "pine2"].iter().enumerate() {
        let m = jm::obj_mesh(&jm::parse_obj(&text(&format!("{f}.obj"))), 3.25, -1.5).unwrap();
        let mut row = mesh_row(&m.vertices, &m.indices, Some(&m.subs), m.min, m.max);
        let mtl: Vec<Value> =
            jm::parse_mtl(&text(&format!("{f}.mtl"))).into_iter().map(|(k, v)| json!([k, v.map_kd, v.map_d])).collect();
        row.as_object_mut().unwrap().insert("mtl".into(), json!(mtl));
        same(&fx, &format!("/pines/{i}"), row);
    }
    // the pack, with a pair's half: the first pine's mesh, its runs wearing the trees' pictures in turn
    let pm = jm::obj_mesh(&jm::parse_obj(&text("pine.obj")), 0.0, 0.0).unwrap();
    let pair = PairHalf {
        record: "pair-test".into(),
        subs: pm
            .subs
            .iter()
            .enumerate()
            .map(|(i, s)| PairSub { at: s.at, count: s.count, picture: species.pictures[i % 5].clone() })
            .collect(),
        vertices: pm.vertices,
        indices: pm.indices,
        min: pm.min,
        max: pm.max,
    };
    let p = jm::pack_jungle_trees(&species, &[pair]).unwrap();
    let meshes: Vec<Value> = p
        .meshes
        .iter()
        .map(|m| json!([m.name, m.vertex, m.vertices, m.index, m.subs, f64s(&[m.min, m.max].concat())]))
        .collect();
    let protos: Vec<Value> = p
        .protos
        .iter()
        .map(|q| json!([q.key, q.record, q.species, q.mesh, q.near_only, q.atlases, f64s(&q.size)]))
        .collect();
    same(
        &fx,
        "/pack",
        json!({
            "vertexBytes": p.vertex_bytes,
            "bin": fnv(&p.trees_bin),
            "meshes": meshes,
            "atlases": p.atlases.iter().map(|(k, a)| json!([k, a])).collect::<Vec<_>>(),
            "protos": protos,
        }),
    );
    let odd: Vec<Value> =
        jm::parse_mtl("newmtl a b\nmap_Kd -o 0 0 0 -clamp on bark tree.png\nmap_d -bm 1 x.png\n# c\nnewmtl c\n")
            .into_iter()
            .map(|(k, v)| json!([k, v.map_kd, v.map_d]))
            .collect();
    same(&fx, "/mtlOdd", json!(odd));
    let o = jm::parse_obj("v 1 2 3\nv 4 5 6 # c\nv 7 8 9\nvt 0.5\nvn 0 1 0\nf 1/1/1 2//1 -1 # tail\nf 1 2\n");
    let faces: Vec<Value> = o.faces.iter().map(|f| json!({ "corners": f.corners, "material": f.material })).collect();
    let pos = |v: &[f64]| v.iter().map(|&x| json!(x as i64)).collect::<Vec<_>>();
    same(&fx, "/objOdd/positions", json!(pos(&o.positions)));
    assert_eq!(o.uvs, [0.5, 0.0]);
    same(&fx, "/objOdd/faces", json!(faces));
}

#[test]
fn a_tree_of_two_materials_is_refused() {
    let o = jm::parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nusemtl a\nf 1 2 3\nusemtl b\nf 1 3 2\n");
    assert!(jm::jungle_mesh(&o).is_err());
    assert!(jm::read_jungle_species(&[]).is_err());
}

#[test]
fn the_canopy_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("jungle: no fixture, skipped");
        return;
    };
    let mut s: Vec<f64> = Vec::new();
    for d in [-50.0, 0.0, 120.0, 300.0, 599.0, 600.0, 900.0] {
        s.push(canopy::canopy_share(d));
    }
    for h in [f64::NAN, -5.0, 0.0, 80.0, 100.0, 135.0, 190.0, 400.0] {
        s.push(canopy::canopy_under(h));
    }
    let f = |v: &[f32]| v.iter().map(|&x| x as f64).collect::<Vec<_>>();
    for w in [0.0, 0.25, 0.6, 1.0, 1.4] {
        s.push(canopy::canopy_key(w));
        s.extend(f(&canopy::canopy_light([0.9, 0.7, 0.5], w, canopy::AMBIENT, canopy::TINT)));
        s.extend(f(&canopy::canopy_fog([0.4, 0.5, 0.6], w)));
        let leaves = canopy::canopy_leaves(w, [0.4, 0.5, 0.6]);
        s.extend(f(&leaves));
        let (scale, color) = canopy::canopy_moon(0.8, [0.6, 0.7, 0.9], w);
        s.push(scale);
        s.extend(color);
        let sky = canopy::canopy_water_sky([[0.2, 0.4, 0.8], [0.6, 0.7, 0.8]], Some(leaves));
        s.extend(sky[0]);
        s.extend(sky[1]);
    }
    same(&fx, "/canopy", json!(f64s(&s)));
    let mut st = CanopyState::default();
    let mut ws = Vec::new();
    for (dt, eye, target) in [
        (0.016, [0.0, 0.0, 0.0], 0.8),
        (0.5, [3.0, 0.0, 4.0], 1.0),
        (1.0, [10.0, 5.0, 10.0], 0.2),
        (0.1, [400.0, 0.0, 0.0], 0.6),
        (2.0, [401.0, 0.0, 0.0], 0.0),
        (30.0, [401.0, 0.0, 0.0], 0.0),
    ] {
        st.step(dt, eye, target);
        ws.push(st.w);
    }
    same(&fx, "/steps", json!(f64s(&ws)));
}
