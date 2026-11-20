//! Every ARCH3D.BSA mesh decodes to the same points, UVs and faces as src/formats/arch3dFile.js (conformance/assets/arch3d.mjs).
mod common;
use dfo_assets::arch3d::Arch3dFile;

fn f32_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

#[test]
fn every_mesh_matches_the_js_reader() {
    let Some((arena2, fx)) = common::fixture("arch3d") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let bytes = common::read_arena2(&arena2, "ARCH3D.BSA");
    let mut f = Arch3dFile::new(&bytes).unwrap();
    let want = fx["meshes"].as_array().unwrap();
    assert_eq!(f.count(), want.len());
    let mut failures = Vec::new();
    for (i, w) in want.iter().enumerate() {
        let id = f.record_id(i);
        assert_eq!(id as u64, w["id"].as_u64().unwrap(), "#{i}");
        let got = f.mesh(i);
        if !w["ok"].as_bool().unwrap() {
            if got.is_ok() {
                failures.push(format!("#{i} id {id}: JS failed, Rust decoded"));
            }
            continue;
        }
        let m = match got {
            Ok(m) => m,
            Err(e) => {
                failures.push(format!("#{i} id {id}: Rust failed: {e}"));
                continue;
            }
        };
        let (mut verts, mut uvs, mut faces) = (Vec::new(), Vec::new(), Vec::<i32>::new());
        for sm in &m.sub_meshes {
            faces.extend([
                sm.texture_archive as i32,
                sm.texture_record as i32,
                sm.total_triangles as i32,
                sm.planes.len() as i32,
            ]);
            for p in &sm.planes {
                faces.extend([p.points.len() as i32, p.uv_generation_method as i32]);
                for q in &p.points {
                    verts.extend([q.x, q.y, q.z, q.nx, q.ny, q.nz]);
                    uvs.extend([q.u, q.v]);
                }
            }
        }
        let f3 = |k: &str| -> [f32; 3] { std::array::from_fn(|j| w[k][j].as_f64().unwrap() as f32) };
        let got = (
            m.object_id as u64,
            m.radius,
            m.size,
            m.centre,
            m.total_vertices as u64,
            m.total_triangles as u64,
            m.sub_meshes.len() as u64,
            common::fnv(&f32_bytes(&verts)),
            common::fnv(&f32_bytes(&uvs)),
            common::fnv(&faces.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()),
        );
        let expect = (
            w["objectId"].as_u64().unwrap(),
            w["radius"].as_f64().unwrap() as f32,
            f3("size"),
            f3("centre"),
            w["totalVertices"].as_u64().unwrap(),
            w["totalTriangles"].as_u64().unwrap(),
            w["subMeshes"].as_u64().unwrap(),
            w["vertices"].as_str().unwrap().to_string(),
            w["uvs"].as_str().unwrap().to_string(),
            w["faces"].as_str().unwrap().to_string(),
        );
        if got != expect {
            failures.push(format!("#{i} id {id}: {got:?} != {expect:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} meshes differ:\n{}",
        failures.len(),
        want.len(),
        failures[..failures.len().min(20)].join("\n")
    );
}
