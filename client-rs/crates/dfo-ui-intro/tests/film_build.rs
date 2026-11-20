//! `build_film_data` held to the JS's own film (conformance/intro-film.dump.mjs writes it to the git-ignored
//! conformance/fixtures/assets/intro-film/): every array byte for byte and the layout's numbers. Without the dump the
//! test passes and says so, since the dump is never committed.
use dfo_ui_intro::film_build::build_film_data;
use serde_json::Value;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/intro-film");

fn f32_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// How many f32s differ and the largest difference, for the report when bytes do not match.
fn f32_diff(got: &[f32], want: &[u8]) -> String {
    let want: Vec<f32> = want.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let (mut n, mut max, mut first) = (0, 0f32, None);
    for (i, (a, b)) in got.iter().zip(&want).enumerate() {
        if a.to_bits() != b.to_bits() {
            n += 1;
            max = max.max((a - b).abs());
            first.get_or_insert((i, *a, *b));
        }
    }
    format!("len {} vs {}, {n} differ, max {max}, first {first:?}", got.len(), want.len())
}

#[test]
fn the_film_is_the_js_film() {
    let read = |n: &str| std::fs::read(format!("{DATA}/{n}"));
    let Ok(meta) = read("meta.json") else {
        eprintln!("skipped: no dump at {DATA} (run node client-rs/conformance/intro-film.dump.mjs)");
        return;
    };
    let m: Value = serde_json::from_slice(&meta).unwrap();
    let d = build_film_data();
    let mut bad = Vec::new();
    for (name, got, is_f32) in [
        ("landmark-positions.f32", f32_bytes(&d.landmark_positions), Some(&d.landmark_positions)),
        ("landmark-normals.f32", f32_bytes(&d.landmark_normals), Some(&d.landmark_normals)),
        ("landmark-uvs.f32", f32_bytes(&d.landmark_uvs), Some(&d.landmark_uvs)),
        ("landmark-material.u8", d.landmark_material.clone(), None),
        ("landmark-indices.u32", d.landmark_indices.iter().flat_map(|x| x.to_le_bytes()).collect(), None),
        ("buildings.f32", f32_bytes(&d.buildings), Some(&d.buildings)),
        ("trees.f32", f32_bytes(&d.trees), Some(&d.trees)),
        ("ground.u8", d.ground.clone(), None),
        ("plan.u8", d.plan.clone(), None),
        ("field-rgba.u8", d.field_rgba.clone(), None),
        ("field-border.u8", d.field_border.clone(), None),
    ] {
        let want = read(name).unwrap();
        if got != want {
            let how = match is_f32 {
                Some(v) => f32_diff(v, &want),
                None => {
                    let n = got.iter().zip(&want).filter(|(a, b)| a != b).count();
                    format!("len {} vs {}, {n} bytes differ", got.len(), want.len())
                }
            };
            bad.push(format!("{name}: {how}"));
        }
    }
    let lay = &m["layout"];
    let num = |v: &Value| v.as_f64().unwrap();
    let nums = |v: &Value| v.as_array().unwrap().iter().map(num).collect::<Vec<_>>();
    let checks: [(&str, Vec<f64>, Vec<f64>); 14] = [
        ("buildingCount", vec![d.building_count as f64], vec![num(&m["buildingCount"])]),
        ("cells", vec![d.cells as f64], vec![num(&lay["cells"])]),
        ("cellM", vec![d.cell_m], vec![num(&lay["cellM"])]),
        ("groundSpan", vec![d.ground_span], vec![num(&lay["groundSpan"])]),
        ("roofs", d.roofs.concat(), lay["roofs"].as_array().unwrap().iter().flat_map(nums).collect()),
        ("field", vec![d.field_w as f64, d.field_h as f64], vec![num(&m["field"]["w"]), num(&m["field"]["h"])]),
        ("farGround", d.far_ground.to_vec(), nums(&m["farGround"])),
        ("picture", d.picture.to_vec(), nums(&m["picture"])),
        (
            "unitM byteM shore",
            vec![d.unit_m, d.byte_m, d.shore],
            vec![num(&m["unitM"]), num(&m["byteM"]), num(&m["shore"])],
        ),
        ("ic", d.ic.to_vec(), nums(&m["ic"])),
        ("rivers", d.rivers.concat(), m["rivers"].as_array().unwrap().iter().flat_map(nums).collect()),
        ("cities", d.cities.concat(), m["cities"].as_array().unwrap().iter().flat_map(nums).collect()),
        ("centre", d.land.centre.to_vec(), nums(&m["centre"])),
        ("span", d.land.span.to_vec(), nums(&m["span"])),
    ];
    for (name, got, want) in checks {
        if got != want {
            bad.push(format!("{name}: {got:?} vs {want:?}"));
        }
    }
    assert!(bad.is_empty(), "the film differs from the JS's:\n{}", bad.join("\n"));
}
