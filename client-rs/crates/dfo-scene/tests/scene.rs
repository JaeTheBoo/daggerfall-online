//! The Rust layout matches the JS one (conformance/assets/scene.mjs): every RDB and RMB block's placed models, flats
//! and ground tiles; the gate blocks' textures after the remap, lights and start marker; Arkbridge's blocks on their
//! grid; and each used model's arrays as dfMeshToModel builds them. Skips without ARENA2 or the fixture.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use dfo_assets::arch3d::Arch3dFile;
use dfo_assets::blocks::{BlocksFile, DfBlock};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_scene::build::{billboard_size, read_arena2};
use dfo_scene::climate::{self, Season};
use dfo_scene::mat::Mat4;
use dfo_scene::mesh::model_mesh;
use dfo_scene::rdb::{layout_rdb_block, Placed};
use dfo_scene::rmb::layout_rmb_block;
use serde_json::Value;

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

fn fixture() -> Option<(PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/scene.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

/// The archives, each read once (ART_PAL.COL, as the JS scenes load them).
struct Tex {
    arena2: PathBuf,
    palette: DfPalette,
    files: HashMap<u16, Option<Vec<u8>>>,
}

impl Tex {
    fn file(&mut self, archive: u16) -> Option<TextureFile<'_>> {
        let arena2 = self.arena2.clone();
        let bytes = self.files.entry(archive).or_insert_with(|| read_arena2(&arena2, &tex_name(archive as u32)).ok());
        TextureFile::load(bytes.as_ref()?, &tex_name(archive as u32), Some(self.palette.clone())).ok()
    }
    fn size(&mut self, archive: u16, record: u16) -> Option<[f64; 2]> {
        billboard_size(&self.file(archive)?, record)
    }
}

fn models_json(models: &[Placed], origin: [f64; 2]) -> Vec<String> {
    models
        .iter()
        .map(|p| {
            let mut m: Mat4 = p.matrix;
            // The JS adds the origin to a Float32Array element: f32 + f64, stored f32.
            m[12] = (m[12] as f64 + origin[0]) as f32;
            m[14] = (m[14] as f64 + origin[1]) as f32;
            format!("{{\"id\":{},\"m\":\"{}\"}}", p.model_id, f32s(&m))
        })
        .collect()
}

struct Laid {
    models: Vec<String>,
    flats: Vec<String>,
    tiles: Option<String>,
    raw_models: Vec<Placed>,
}

fn lay(tex: &mut Tex, b: &DfBlock, nature: u16, origin: [f64; 2]) -> Laid {
    let size_json =
        |s: Option<[f64; 2]>| s.map_or("null".to_string(), |s| format!("\"{}\"", f32s(&[s[0] as f32, s[1] as f32])));
    if let Some(rdb) = &b.rdb_block {
        let l = layout_rdb_block(rdb, true);
        let raw: Vec<Placed> = l.placements.iter().chain(&l.action_doors).cloned().collect();
        let flats = l
            .flats
            .iter()
            .map(|f| {
                let s = tex.size(f.archive, f.record);
                let y = s.map_or(f.pos[1], |s| f.pos[1] - s[1] / 2.0);
                let p = f32s(&[f.pos[0] as f32, y as f32, f.pos[2] as f32]);
                format!("{{\"key\":\"{}_{}\",\"p\":\"{p}\",\"size\":{}}}", f.archive, f.record, size_json(s))
            })
            .collect();
        return Laid { models: models_json(&raw, [0.0; 2]), flats, tiles: None, raw_models: raw };
    }
    let l = layout_rmb_block(b.rmb_block.as_ref().unwrap(), nature);
    let flats = l
        .flats
        .iter()
        .map(|f| {
            let p = [(f.pos[0] + origin[0]) as f32, f.pos[1] as f32, (f.pos[2] + origin[1]) as f32];
            let s = tex.size(f.archive, f.record);
            format!("{{\"key\":\"{}_{}\",\"p\":\"{}\",\"size\":{}}}", f.archive, f.record, f32s(&p), size_json(s))
        })
        .collect();
    let tiles = l
        .ground
        .iter()
        .flatten()
        .map(|t| format!("[{},{},{}]", t.record, u8::from(t.rotated), u8::from(t.flipped)))
        .collect::<Vec<_>>()
        .join(",");
    Laid { models: models_json(&l.models, origin), flats, tiles: Some(format!("[{tiles}]")), raw_models: l.models }
}

fn digest(l: &Laid) -> String {
    let s = format!("[[{}],[{}],{}]", l.models.join(","), l.flats.join(","), l.tiles.as_deref().unwrap_or("null"));
    fnv(s.as_bytes())
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.to_string()).collect()
}

#[test]
fn layouts_match_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("scene: no ARENA2 or fixture, skipped");
        return;
    };
    let blocks_b = read_arena2(&arena2, "BLOCKS.BSA").unwrap();
    let blocks = BlocksFile::new(&blocks_b).unwrap();
    let palette = DfPalette::from_file(&read_arena2(&arena2, "ART_PAL.COL").unwrap(), "ART_PAL.COL").unwrap();
    let mut tex = Tex { arena2: arena2.clone(), palette, files: HashMap::new() };
    let nature = climate::nature_archive(504, Season::Summer) as u16;

    // Every block.
    let mut bad = Vec::new();
    let all = fx["blocks"].as_array().unwrap();
    assert!(all.len() > 1000, "fixture covers {} blocks", all.len());
    for row in all {
        let name = row["name"].as_str().unwrap();
        let b = blocks.block_by_name(name).unwrap();
        let l = lay(&mut tex, &b, nature, [0.0; 2]);
        if l.models.len() as u64 != row["models"].as_u64().unwrap()
            || l.flats.len() as u64 != row["flats"].as_u64().unwrap()
            || digest(&l) != row["hash"].as_str().unwrap()
        {
            bad.push(name.to_string());
        }
    }
    assert!(bad.is_empty(), "{} blocks differ from the JS: {:?}", bad.len(), &bad[..bad.len().min(20)]);

    // The gate blocks in detail.
    let dungeon_remap = |a: u32| climate::apply_texture_table(a as i32, &climate::DEFAULT_TEXTURE_TABLE, 300);
    let town_remap = |c: i32| move |a: u32, r: u32| climate::apply_climate(a as i32, r as i32, c, Season::Summer);
    let mut arch_b = read_arena2(&arena2, "ARCH3D.BSA").unwrap();
    let arch_bytes = std::mem::take(&mut arch_b);
    let mut arch = Arch3dFile::new(&arch_bytes).unwrap();
    let mut check_models = |tex: &mut Tex, want: &Value, raw: &[Placed], remap: &dyn Fn(u32, u32) -> i32| {
        let want = want.as_array().unwrap();
        assert_eq!(want.len(), raw.len());
        for (w, p) in want.iter().zip(raw) {
            let i = arch.record_index(p.model_id).unwrap();
            let mesh = arch.mesh(i).unwrap();
            let got: Vec<Value> = mesh
                .sub_meshes
                .iter()
                .map(|s| serde_json::json!([remap(s.texture_archive, s.texture_record), s.texture_record]))
                .collect();
            assert_eq!(w["textures"], Value::Array(got), "model {}", p.model_id);
            let _ = tex;
        }
    };
    for name in ["S0000999.RDB", "B0000009.RDB"] {
        let d = &fx["detail"][name];
        let b = blocks.block_by_name(name).unwrap();
        let l = lay(&mut tex, &b, nature, [0.0; 2]);
        assert_eq!(strs(&d["flats"]), l.flats, "{name} flats");
        check_models(&mut tex, &d["models"], &l.raw_models, &|a, _| dungeon_remap(a));
        let rl = layout_rdb_block(b.rdb_block.as_ref().unwrap(), true);
        let start = rl.start_marker.map(|s| f32s(&s.map(|v| v as f32)));
        assert_eq!(d["start"].as_str().map(String::from), start, "{name} start");
        let lights: Vec<String> = rl
            .lights
            .iter()
            .map(|l| f32s(&[l.pos[0] as f32, l.pos[1] as f32, l.pos[2] as f32, l.range as f32]))
            .collect();
        assert_eq!(
            d["lights"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>(),
            lights
        );
    }
    {
        let d = &fx["detail"]["TVRNAS03.RMB"];
        let l = lay(&mut tex, &blocks.block_by_name("TVRNAS03.RMB").unwrap(), nature, [0.0; 2]);
        assert_eq!(strs(&d["flats"]), l.flats);
        assert_eq!(d["tiles"].to_string(), l.tiles.clone().unwrap());
        check_models(&mut tex, &d["models"], &l.raw_models, &town_remap(300));
    }

    // Arkbridge, on its grid.
    let town = &fx["town"];
    let climate_type = town["climateType"].as_i64().unwrap() as i32;
    let town_nature = town["natureArchive"].as_u64().unwrap() as u16;
    for tb in town["blocks"].as_array().unwrap() {
        let (x, y) = (tb["x"].as_f64().unwrap(), tb["y"].as_f64().unwrap());
        let origin = [x * dfo_scene::build::RMB_SIDE, y * dfo_scene::build::RMB_SIDE];
        let b = blocks.block_by_name(tb["name"].as_str().unwrap()).unwrap();
        let l = lay(&mut tex, &b, town_nature, origin);
        assert_eq!(
            strs(
                &tb["models"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|m| serde_json::json!({"id": m["id"], "m": m["m"]}))
                    .collect::<Value>()
            ),
            l.models
        );
        assert_eq!(strs(&tb["flats"]), l.flats);
        check_models(&mut tex, &tb["models"], &l.raw_models, &town_remap(climate_type));
    }

    // Each used model's arrays.
    let meshes = fx["meshes"].as_object().unwrap();
    assert!(!meshes.is_empty());
    let mut arch = Arch3dFile::new(&arch_bytes).unwrap();
    for (id, want) in meshes {
        let mesh = arch.mesh(arch.record_index(id.parse().unwrap()).unwrap()).unwrap();
        let m = model_mesh(&mesh, |a, r| {
            tex.file(a as u16).filter(|t| (r as i32) < t.record_count()).map_or((1.0, 1.0), |t| {
                let (w, h) = t.size(r as i32);
                (w as f64, h as f64)
            })
        });
        let idx: Vec<u8> = m.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
        assert_eq!(want["positions"].as_str().unwrap(), f32s(&m.positions), "model {id} positions");
        assert_eq!(want["normals"].as_str().unwrap(), f32s(&m.normals), "model {id} normals");
        assert_eq!(want["uvs"].as_str().unwrap(), f32s(&m.uvs), "model {id} uvs");
        assert_eq!(want["indices"].as_str().unwrap(), fnv(&idx), "model {id} indices");
        let starts: Vec<(u64, u64)> = want["draws"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d[0].as_u64().unwrap(), d[2].as_u64().unwrap()))
            .collect();
        let got: Vec<(u64, u64)> = m.draws.iter().map(|d| (d.archive as u64, d.start_index as u64)).collect();
        assert_eq!(starts, got, "model {id} draws");
    }
}

#[test]
fn gate_blocks_build_a_scene() {
    let Some(arena2) = dfo_assets::arena2_path() else { return };
    let arena2: &Path = &arena2;
    for name in ["S0000999.RDB", "TVRNAS03.RMB"] {
        let built = dfo_scene::load_block(arena2, name).unwrap();
        assert!(!built.scene.meshes.is_empty() && !built.scene.billboards.is_empty(), "{name}");
        for m in &built.scene.meshes {
            m.check().unwrap();
            for d in &m.draws {
                assert!(built.textures.iter().any(|t| t.key == d.texture), "{name}: {:?} not decoded", d.texture);
            }
        }
        for t in &built.textures {
            assert_eq!(t.rgba.len(), (t.width * t.height * 4) as usize);
        }
    }
    // The town's own path: its names, its climate's ground archive, every model and flat it places.
    let Some((_, fx)) = fixture() else { return };
    let town = dfo_scene::load_town(arena2, "Daggerfall", "Arkbridge").unwrap();
    let t = &fx["town"];
    let ground = t["groundArchive"].as_u64().unwrap() as u16;
    let grounds = town.scene.meshes.iter().filter(|m| m.draws.iter().all(|d| d.texture.archive == ground)).count();
    assert_eq!(grounds, 4, "one ground per block, in archive {ground}");
    let blocks = t["blocks"].as_array().unwrap();
    let models: usize = blocks.iter().map(|b| b["models"].as_array().unwrap().len()).sum();
    let flats: usize =
        blocks.iter().map(|b| b["flats"].as_array().unwrap().iter().filter(|f| !f["size"].is_null()).count()).sum();
    assert_eq!(town.scene.meshes.len(), models + 4);
    assert_eq!(town.scene.billboards.iter().map(|b| b.bases.len()).sum::<usize>(), flats);

    // The gate blocks' pictures are the JS's, byte for byte (opaque on models, cut on flats).
    let want = fx["rgba"].as_object().unwrap();
    for name in ["S0000999.RDB", "B0000009.RDB", "TVRNAS03.RMB"] {
        for tex in dfo_scene::load_block(arena2, name).unwrap().textures {
            let k = format!("{}_{}", tex.key.archive, tex.key.record);
            if let Some(w) = want.get(&k) {
                assert_eq!(w.as_str().unwrap(), fnv(&tex.rgba), "{name} texture {k}");
            }
        }
    }
}
