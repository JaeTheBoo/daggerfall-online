//! The display-data fits and decoders (texture, facematch, gpuskin, cloakfit) match src/formats/morrowind on the
//! inputs conformance/assets/mw_fit.mjs builds: the same paths and probe sets, TGA and BMP bytes made in code, the
//! repo's fixture.dds, portraits and heads off the same seeded LCG, and the same hand-assembled cloaked body.
use dfo_mw::affine::{Affine, AFFINE_IDENTITY};
use dfo_mw::canon::{canon_hash, fnv, fnv_f32};
use dfo_mw::character::{attachment_transform, bind_part, BindOpts};
use dfo_mw::cloakfit as c;
use dfo_mw::dds::Dds;
use dfo_mw::facematch as f;
use dfo_mw::gpuskin as g;
use dfo_mw::gpuskin::{Assembly, Box3, Layout, Piece, PieceKind};
use dfo_mw::mesh::{Batch, BoneBinding, InvBind, SkinRef};
use dfo_mw::nif::{parse_nif, Xform};
use dfo_mw::place::{hang_affine, place_at_bone, place_normals_at_bone, Hang};
use dfo_mw::skin::{build_skeleton, skeleton_space_matrices, skin_batch, Skeleton, GRAPH_ROOT};
use dfo_mw::texture as t;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

mod common;
use common::{assert_same, fixtures_dir, root, skip_part};

/// The part's seeded stream in [0, 1): a 32-bit LCG.
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 as f64 / 4294967296.0
    }
}

fn bytes_of(seed: u32, n: usize) -> Vec<u8> {
    let mut r = Lcg(seed);
    (0..n).map(|_| (r.next() * 256.0).floor() as u8).collect()
}

fn fnv_i32(v: &[i32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

fn fnv_f64(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

fn refusal<T>(r: Result<T, String>, f: impl FnOnce(T) -> Value) -> Value {
    r.map_or_else(|e| json!({ "error": e }), f)
}

fn img(d: &Dds) -> Value {
    json!({
        "width": d.width, "height": d.height,
        "mips": d.mips.iter().map(|m| json!({ "width": m.width, "height": m.height, "rgba": fnv(&m.rgba) })).collect::<Vec<_>>(),
    })
}

fn subsets<'a>(files: &[&'a str]) -> Vec<Vec<&'a str>> {
    (0..1usize << files.len())
        .map(|m| files.iter().enumerate().filter(|(i, _)| m & (1 << i) != 0).map(|(_, f)| *f).collect())
        .collect()
}

// ---- texture -----------------------------------------------------------------------------------------------------

const TEX_PATHS: [&str; 14] = [
    "Textures\\tx_hand.tga",
    "D:\\Bethesda\\Data Files\\Textures\\tx_hand.tga",
    "tx_a.tga",
    "bookart/x.bmp",
    "foo/textures",
    "textures",
    "//Textures//A//b.TGA",
    "mytextures/a.tga",
    "textures/sub/noext",
    "a.b/c",
    "bookart\\sub\\b.tga",
    "",
    "/textures/tx_a.tga",
    "x/textures/textures/y.tga",
];
const TEX_FILES: [&str; 6] = [
    "textures/tx_hand.tga",
    "textures/tx_hand.dds",
    "textures/a.dds",
    "bookart/x.bmp",
    "textures/b.tga",
    "textures/noext",
];
const RES_FILES: [&str; 4] = ["meshes/tx_hand.nif", "meshes/tx_a.tga", "x/b.nif", "meshes/b.tga"];
const ACTOR_PATHS: [&str; 6] = [
    "meshes/base_anim_female.1st.nif",
    "meshes\\xbase_anim.1st.nif",
    "base.nif",
    "meshes/a.kf",
    "meshes/noext",
    "m.x/y",
];
const ACTOR_FILES: [&str; 5] =
    ["meshes/xbase_anim_female.1st.kf", "xbase.kf", "meshes/xa.kf", "meshes/xnoext", "meshes/xxbase_anim.1st.kf"];

#[derive(Default)]
struct Tga {
    kind: u8,
    w: u16,
    h: u16,
    depth: u8,
    desc: u8,
    cm_type: u8,
    map_start: u16,
    map_len: u16,
    map_depth: u8,
    id: u8,
    pal: Vec<u8>,
    data: Vec<u8>,
}

fn tga(t: Tga) -> Vec<u8> {
    let (ms, ml) = (t.map_start.to_le_bytes(), t.map_len.to_le_bytes());
    let (w, h) = (t.w.to_le_bytes(), t.h.to_le_bytes());
    let mut b = vec![
        t.id,
        t.cm_type,
        t.kind,
        ms[0],
        ms[1],
        ml[0],
        ml[1],
        t.map_depth,
        0,
        0,
        0,
        0,
        w[0],
        w[1],
        h[0],
        h[1],
        t.depth,
        t.desc,
    ];
    b.extend(1..=t.id);
    b.extend(t.pal);
    b.extend(t.data);
    b
}

struct Bmp {
    w: i32,
    h: i32,
    bpp: u16,
    pal: Vec<u8>,
    data: Vec<u8>,
    compression: u32,
    magic: [u8; 2],
}

fn bmp(w: i32, h: i32, bpp: u16, data: Vec<u8>) -> Bmp {
    Bmp { w, h, bpp, pal: vec![], data, compression: 0, magic: [0x42, 0x4d] }
}

fn bmp_bytes(m: Bmp) -> Vec<u8> {
    let off = 54 + m.pal.len();
    let mut b = vec![0u8; off + m.data.len()];
    let len = b.len() as u32;
    b[0] = m.magic[0];
    b[1] = m.magic[1];
    b[2..6].copy_from_slice(&len.to_le_bytes());
    b[10..14].copy_from_slice(&(off as u32).to_le_bytes());
    b[14..18].copy_from_slice(&40u32.to_le_bytes());
    b[18..22].copy_from_slice(&m.w.to_le_bytes());
    b[22..26].copy_from_slice(&m.h.to_le_bytes());
    b[26..28].copy_from_slice(&1u16.to_le_bytes());
    b[28..30].copy_from_slice(&m.bpp.to_le_bytes());
    b[30..34].copy_from_slice(&m.compression.to_le_bytes());
    b[54..off].copy_from_slice(&m.pal);
    b[off..].copy_from_slice(&m.data);
    b
}

fn tga_cases() -> Vec<Vec<u8>> {
    let d = Tga::default;
    let cm = |kind, w, h, depth, map_start, map_len, map_depth, pal, data| Tga {
        kind,
        w,
        h,
        depth,
        cm_type: 1,
        map_start,
        map_len,
        map_depth,
        pal,
        data,
        ..d()
    };
    vec![
        tga(Tga { kind: 2, w: 3, h: 2, depth: 24, data: bytes_of(1, 18), ..d() }),
        tga(Tga { kind: 2, w: 3, h: 2, depth: 32, desc: 0x28, data: bytes_of(2, 24), ..d() }),
        tga(Tga { kind: 2, w: 4, h: 2, depth: 16, data: bytes_of(3, 16), ..d() }),
        tga(Tga { kind: 2, w: 4, h: 2, depth: 15, data: bytes_of(4, 16), ..d() }),
        tga(Tga { kind: 2, w: 2, h: 2, depth: 8, data: bytes_of(5, 4), ..d() }),
        tga(Tga { kind: 3, w: 3, h: 3, depth: 8, data: bytes_of(6, 9), ..d() }),
        tga(Tga { kind: 3, w: 3, h: 3, depth: 16, desc: 0x20, data: bytes_of(7, 18), ..d() }),
        tga(cm(1, 4, 3, 8, 2, 4, 24, bytes_of(8, 12), vec![2, 3, 4, 5, 0, 1, 6, 9, 2, 2, 5, 3])),
        tga(cm(1, 3, 2, 16, 0, 3, 15, bytes_of(9, 6), vec![0, 0, 1, 0, 2, 0, 3, 0, 1, 1, 2, 0])),
        tga(cm(1, 2, 2, 8, 0, 2, 32, bytes_of(10, 8), vec![1, 0, 1])),
        tga(cm(1, 2, 2, 8, 1, 2, 8, vec![40, 90], vec![1, 2, 0])),
        tga(Tga {
            kind: 10,
            w: 4,
            h: 3,
            depth: 24,
            data: vec![0x82, 10, 20, 30, 0x01, 1, 2, 3, 4, 5, 6, 0x85, 7, 8, 9, 0x00, 50, 60, 70],
            ..d()
        }),
        tga(Tga {
            kind: 10,
            w: 4,
            h: 3,
            depth: 32,
            desc: 0x20,
            data: vec![0x83, 1, 2, 3, 4, 0x02, 5, 6, 7, 8, 9, 10],
            ..d()
        }),
        tga(cm(9, 3, 2, 8, 0, 3, 24, bytes_of(11, 9), vec![0x81, 2, 0x03, 0, 1, 2, 1])),
        tga(Tga { kind: 11, w: 3, h: 2, depth: 16, data: vec![0x85, 99, 128], ..d() }),
        tga(Tga { kind: 2, w: 3, h: 3, depth: 24, id: 3, data: bytes_of(12, 10), ..d() }),
        tga(Tga { kind: 1, w: 2, h: 2, depth: 8, data: vec![0, 1, 0, 1], ..d() }),
        tga(Tga { kind: 4, w: 2, h: 2, depth: 8, data: vec![0, 0, 0, 0], ..d() }),
        tga(Tga { kind: 2, w: 0, h: 2, depth: 24, ..d() }),
        vec![0; 10],
    ]
}

fn bmp_cases() -> Vec<Vec<u8>> {
    let quads = bytes_of(20, 16);
    let data8 = vec![0, 1, 2, 3, 3, 0, 0, 0, 2, 2, 1, 0, 3, 7, 1, 0, 0, 1, 2, 3, 0, 0, 0, 0];
    vec![
        bmp_bytes(Bmp { pal: quads, ..bmp(5, 3, 8, data8) }),
        bmp_bytes(bmp(3, 3, 24, bytes_of(21, 36))),
        bmp_bytes(bmp(2, -3, 32, bytes_of(22, 24))),
        bmp_bytes(bmp(3, 2, 24, bytes_of(23, 13))),
        bmp_bytes(Bmp { compression: 1, ..bmp(2, 2, 24, bytes_of(24, 16)) }),
        bmp_bytes(bmp(2, 2, 16, bytes_of(25, 16))),
        bmp_bytes(Bmp { magic: [0x42, 0x41], ..bmp(2, 2, 24, bytes_of(26, 16)) }),
        bmp_bytes(bmp(-2, 2, 24, bytes_of(27, 16))),
        vec![0; 30],
    ]
}

fn texture_part() -> Value {
    let norm: Vec<String> = TEX_PATHS.iter().map(|p| t::normalize_vfs_path(p)).collect();
    let at = |p: &str, d: &str| t::find_directory(p, d).map_or(-1, |i| i as i64);
    let probe = |files: &[&str]| {
        let files: Vec<String> = files.iter().map(|s| s.to_string()).collect();
        move |q: &str| files.iter().any(|f| f == q)
    };
    let correct: Vec<Vec<String>> = subsets(&TEX_FILES)
        .iter()
        .map(|files| {
            let e = probe(files);
            TEX_PATHS.iter().map(|p| t::correct_texture_path(p, &e)).collect()
        })
        .collect();
    let resource: Vec<Vec<String>> = subsets(&RES_FILES)
        .iter()
        .map(|files| {
            let e = probe(files);
            TEX_PATHS.iter().map(|p| t::correct_resource_path(&["meshes", "x"], p, &e, "nif")).collect()
        })
        .collect();
    let actor: Vec<Vec<String>> = subsets(&ACTOR_FILES)
        .iter()
        .map(|files| {
            let e = probe(files);
            ACTOR_PATHS.iter().map(|p| t::correct_actor_model_path(p, &e)).collect()
        })
        .collect();
    let dds = std::fs::read(fixtures_dir().join("fixture.dds")).expect("fixture.dds");
    let (t0, b0) = (tga_cases().remove(0), bmp_cases().remove(1));
    let decode: [(&str, &[u8], Option<u32>); 9] = [
        ("a.DDS", &dds, None),
        ("a.dds", &dds, Some(1)),
        ("x.TGA", &t0, None),
        ("dir.v2/x.targa", &t0, None),
        ("x.bmp", &b0, None),
        ("x.png", &t0, None),
        ("noext", &t0, None),
        ("a.dds", &t0, None),
        ("a.tga", &b0, None),
    ];
    json!({
        "normalize": norm,
        "find": norm.iter().map(|p| json!([at(p, "textures"), at(p, "bookart")])).collect::<Vec<_>>(),
        "ext": norm.iter().map(|p| { let (path, changed) = t::change_extension(p, "dds"); json!({ "path": path, "changed": changed }) }).collect::<Vec<_>>(),
        "correct": correct,
        "resource": resource,
        "actor": actor,
        "wrap": ([-1, 0, 1, 2, 3, 4, 7].map(|c| { let (s, tt) = t::wrap_modes(c); json!({ "wrapS": s, "wrapT": tt }) })),
        "consts": { "top": t::TEXTURE_TOP_LEVEL, "ext": t::TEXTURE_EXT, "repeat": t::GL_REPEAT, "clamp": t::GL_CLAMP_TO_EDGE },
        "warning": img(&t::warning_image()),
        "tga": tga_cases().iter().map(|b| refusal(t::decode_tga(b), |d| img(&d))).collect::<Vec<_>>(),
        "bmp": bmp_cases().iter().map(|b| refusal(t::decode_bmp(b), |d| img(&d))).collect::<Vec<_>>(),
        "decode": decode.iter().map(|(p, b, l)| refusal(t::decode_texture_image(p, b, *l), |d| img(&d))).collect::<Vec<_>>(),
    })
}

#[test]
fn texture_matches_js() {
    let Some(fx) = skip_part("mw_fit") else { return };
    assert_same(&texture_part(), &fx["texture"], "texture");
}

// ---- face --------------------------------------------------------------------------------------------------------

fn face_palette(i: u8) -> [u8; 3] {
    let i = i as u32;
    [((i * 53 + 7) & 255) as u8, ((i * 97 + 3) & 255) as u8, ((i * 31 + 11) & 255) as u8]
}

struct Bitmap {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

fn portrait_bitmap(w: usize, h: usize, seed: u32, frame: usize, hair: u8, skin: u8, beard: u8) -> Bitmap {
    let mut r = Lcg(seed);
    let mut data = vec![0u8; w * h];
    let (wf, hf) = (w as f64, h as f64);
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f64, y as f64);
            let mut roll = |base: u8| base.wrapping_add((r.next() * 3.0).floor() as u8);
            data[y * w + x] = if x < frame || x + frame >= w || y < frame {
                0
            } else if yf < hf * 0.3 {
                roll(hair)
            } else if yf > hf * 0.8 && xf > wf * 0.35 && xf < wf * 0.65 {
                roll(beard)
            } else if yf > hf * 0.6 && (xf < wf * 0.25 || xf > wf * 0.75) {
                roll(hair)
            } else {
                roll(skin)
            };
        }
    }
    Bitmap { w, h, data }
}

fn head_shape(n: usize, seed: u32) -> (Vec<f32>, Vec<f32>) {
    let mut r = Lcg(seed);
    let positions = (0..n * 3).map(|_| (r.next() * 10.0 - 5.0) as f32).collect();
    let uvs = (0..n * 2).map(|_| (r.next() * 3.0 - 1.0) as f32).collect();
    (positions, uvs)
}

fn portrait_json(p: &Option<f::PortraitFeatures>) -> Value {
    p.as_ref().map_or(
        Value::Null,
        |p| json!({ "skin": p.skin, "hair": p.hair, "bald": p.bald, "length": p.length, "beard": p.beard }),
    )
}

fn head_json(h: &Option<f::HeadFeatures>) -> Value {
    h.as_ref().map_or(Value::Null, |h| json!({ "skin": h.skin, "beard": h.beard, "via": h.via }))
}

fn hair_json(h: &Option<f::HairFeatures>) -> Value {
    h.as_ref().map_or(Value::Null, |h| json!({ "colour": h.colour, "extentZ": h.extent_z }))
}

fn face_part() -> Value {
    let pal = |i: u8| face_palette(i);
    let bitmaps = [
        portrait_bitmap(40, 50, 1, 2, 10, 40, 10),
        portrait_bitmap(40, 50, 2, 2, 40, 40, 40),
        portrait_bitmap(31, 47, 3, 5, 0x70, 0x20, 0x20),
        Bitmap { w: 4, h: 4, data: vec![0; 16] },
        Bitmap { w: 0, h: 0, data: vec![] },
        Bitmap { w: 1, h: 1, data: vec![9] },
    ];
    let portraits: Vec<_> = bitmaps.iter().map(|b| f::portrait_features(b.w, b.h, &b.data, &pal)).collect();
    let tex = bytes_of(30, 16 * 16 * 4);
    let (s0, s1) = (head_shape(60, 31), head_shape(25, 32));
    let flat = (
        (0..30).map(|i| if i % 3 == 1 { 2.0 } else { i as f32 }).collect::<Vec<f32>>(),
        (0..20).map(|i| (i as f64 / 20.0) as f32).collect::<Vec<f32>>(),
    );
    let head = |rgba: Option<&[u8]>, w: usize, h: usize, geo: &[(Vec<f32>, Vec<f32>)]| {
        let shapes: Vec<f::HeadShape> =
            geo.iter().map(|(p, u)| f::HeadShape { positions: p, uvs: Some(u.as_slice()) }).collect();
        f::head_features(rgba, w, h, &shapes)
    };
    let both = vec![s0.clone(), s1.clone()];
    let tex8 = bytes_of(33, 8 * 12 * 4);
    let heads = [
        head(Some(&tex[..]), 16, 16, &both),
        head(Some(&tex[..]), 16, 16, &[(s0.0.clone(), s1.1.clone())]),
        head(Some(&tex[..]), 16, 16, &[]),
        head(Some(&tex[..]), 16, 16, &[flat]),
        head(Some(&tex8[..]), 8, 12, &[head_shape(40, 34)]),
        head(Some(&tex[..]), 0, 16, &both),
        head(None, 16, 16, &both),
    ];
    let alpha = bytes_of(35, 8 * 8 * 4);
    let banded: Vec<u8> = (0..64).map(|i| if i % 4 == 3 { 10 } else { 200 }).collect();
    let hairs = [
        f::hair_features(Some(&alpha[..]), 8, 8, 3.0),
        f::hair_features(Some(&bytes_of(36, 8 * 8 * 4)[..]), 8, 8, 7.0),
        f::hair_features(Some(&alpha[..]), 8, 8, f64::NAN),
        f::hair_features(Some(&alpha[..]), 8, 8, f64::INFINITY),
        f::hair_features(Some(&bytes_of(37, 6 * 4 * 4)[..]), 6, 4, 3.0),
        f::hair_features(Some(&banded[..]), 4, 4, 5.0),
        f::hair_features(Some(&alpha[..]), 0, 8, 1.0),
    ];
    let pool =
        |ids: &[(&str, Option<usize>)], all: &[Option<f::HeadFeatures>]| -> Vec<(String, Option<f::HeadFeatures>)> {
            ids.iter().map(|(id, i)| (id.to_string(), i.and_then(|i| all[i].clone()))).collect()
        };
    let hair_pool =
        |ids: &[(&str, Option<usize>)], all: &[Option<f::HairFeatures>]| -> Vec<(String, Option<f::HairFeatures>)> {
            ids.iter().map(|(id, i)| (id.to_string(), i.and_then(|i| all[i].clone()))).collect()
        };
    let head_pool = pool(&[("h0", Some(0)), ("h1", None), ("h2", Some(2)), ("h3", Some(4)), ("h4", Some(3))], &heads);
    let hair_pool_ =
        hair_pool(&[("r0", Some(0)), ("r1", Some(1)), ("r2", None), ("r3", Some(4)), ("r4", Some(2))], &hairs);
    let m = |p: Option<&f::PortraitFeatures>,
             hd: &[(String, Option<f::HeadFeatures>)],
             hr: &[(String, Option<f::HairFeatures>)],
             female: bool| {
        let r = f::match_face(p, hd, hr, female);
        json!({ "head": r.head, "hair": r.hair, "reasons": r.reasons })
    };
    let matches = [
        m(portraits[0].as_ref(), &head_pool, &hair_pool_, false),
        m(portraits[0].as_ref(), &head_pool, &hair_pool_, true),
        m(portraits[1].as_ref(), &head_pool, &hair_pool_, false),
        m(portraits[2].as_ref(), &head_pool[2..], &hair_pool_[3..], false),
        m(portraits[5].as_ref(), &[], &[], false),
        m(None, &head_pool, &hair_pool_, false),
        m(
            portraits[0].as_ref(),
            &[(String::new(), heads[0].clone())],
            &[("only".to_string(), hairs[1].clone())],
            false,
        ),
    ];
    json!({
        "portraits": portraits.iter().map(portrait_json).collect::<Vec<_>>(),
        "heads": heads.iter().map(head_json).collect::<Vec<_>>(),
        "hairs": hairs.iter().map(hair_json).collect::<Vec<_>>(),
        "matches": matches,
        "version": f::FACE_MATCH_VERSION,
    })
}

#[test]
fn face_matches_js() {
    let Some(fx) = skip_part("mw_fit") else { return };
    assert_same(&face_part(), &fx["face"], "face");
}

// ---- the body ----------------------------------------------------------------------------------------------------

const RETAIL_SKELETON: &str = "vendor/weapon-sheathing/Data Files/Animations/xbase_anim/xbase_anim_sh.nif";
const MESHES: &str = "src/assets/mw/meshes/";
const SHEATH: &str = "vendor/weapon-sheathing/Data Files/Meshes/w/";

fn repo() -> PathBuf {
    root().join("..")
}

fn disk(p: &str) -> Vec<u8> {
    std::fs::read(repo().join(p)).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn lantern() -> Hang {
    Hang {
        hook_local: [1.0, 2.0, 3.0],
        anchor: [0.5, 0.25, -1.0],
        rot: [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        size: 1.5,
    }
}

/// [slot, file, attach bone, mirrored, hangs] in assembly order.
fn body_parts() -> Vec<(&'static str, String, Option<&'static str>, bool, bool)> {
    vec![
        ("cloak", format!("{MESHES}cloak_red.nif"), None, false, false),
        ("cuirass", format!("{MESHES}steel_plate_cuirass.nif"), None, false, false),
        ("pauldron", format!("{MESHES}steel_plate_pauldron_left.nif"), None, false, false),
        ("sheath", format!("{SHEATH}w_claymore_daedric_sh.nif"), Some("Bip01 LongBladeTwoClose"), false, false),
        ("sheath", format!("{SHEATH}w_iron_longsword_sh.nif"), Some("Bip01 LongBladeOneHand"), false, false),
        ("cuff", "test/fixtures/mw/boneoffset.nif".into(), Some("Bip01 L Forearm"), true, false),
        ("lantern", "test/fixtures/mw/weapon.nif".into(), Some("Bip01 Pelvis"), false, true),
    ]
}

fn is_cloak(p: &Piece) -> bool {
    p.slot == "cloak"
}
fn is_gear(p: &Piece) -> bool {
    p.slot == "sheath"
}
fn is_under(p: &Piece) -> bool {
    !is_cloak(p) && !is_gear(p)
}

fn piece(slot: &str, bone: Option<&str>, kind: PieceKind, b: &Batch) -> Piece {
    Piece {
        slot: slot.into(),
        bone: bone.map(String::from),
        kind,
        mirrored: false,
        batch: None,
        batch_gen: 0,
        source: None,
        source_gen: 0,
        source_normals: None,
        attach_ref: None,
        bone_offset: None,
        hang: None,
        positions: vec![0.0; b.positions.len()],
        normals: b.normals.as_ref().map(|n| vec![0.0; n.len()]),
        indices: b.indices.clone(),
        uvs: b.uvs.clone(),
        texture_file: b.material.texture_file.clone(),
        follow_at: None,
        bbox: None,
    }
}

/// The hand-built skinned piece: two live bones whose weights do not sum to one, six influences, a missing bone, a
/// zero weight alone, an untouched vertex and a zero normal; or (negative) weights below zero.
fn cases_piece(sk: &Skeleton, negative: bool, like: &Batch) -> Piece {
    let mut r = Lcg(if negative { 41 } else { 40 });
    let refs: Vec<i32> = sk.nodes.iter().map(|n| n.node).collect();
    let positions: Vec<f32> = (0..21).map(|_| (r.next() * 10.0 - 5.0) as f32).collect();
    let normals: Vec<f32> = (0..21).map(|i| if i >= 18 { 0.0 } else { (r.next() * 4.0 - 2.0) as f32 }).collect();
    let uvs: Vec<f32> = (0..14).map(|_| r.next() as f32).collect();
    let mut bone = |rf: Option<i32>, indices: &[u16], weights: &[f64]| {
        let a: [f32; 9] = std::array::from_fn(|_| (r.next() * 2.0 - 1.0) as f32);
        let t: [f32; 3] = std::array::from_fn(|_| r.next() as f32);
        BoneBinding {
            bone: rf,
            name: rf.map_or("missing".into(), |rf| sk.node(rf).unwrap().name.to_lowercase()),
            inv_bind: InvBind { a, t },
            indices: indices.to_vec(),
            weights: weights.iter().map(|&w| w as f32).collect(),
        }
    };
    let bones = if negative {
        vec![bone(Some(refs[3]), &[0, 1, 2], &[0.7, -0.4, 1.0]), bone(Some(refs[8]), &[0, 1, 3], &[0.5, 1.2, 1.0])]
    } else {
        vec![
            bone(Some(refs[1]), &[0, 1, 2], &[0.61, 0.13, 0.2]),
            bone(Some(refs[2]), &[0, 1], &[0.27, 0.1]),
            bone(Some(refs[3]), &[1, 6], &[0.1, 0.3]),
            bone(None, &[2, 3], &[0.5, 0.9]),
            bone(Some(refs[4]), &[1, 4, 6], &[0.2, 0.0, 1.1]),
            bone(Some(refs[5]), &[1], &[0.15]),
            bone(Some(refs[6]), &[1], &[0.12]),
        ]
    };
    let rot = [0.36, 0.48, -0.8, -0.8, 0.6, 0.0, 0.48, 0.64, 0.6].map(|v: f64| v as f32);
    let mut tr =
        || Xform { rotation: rot, translation: std::array::from_fn(|_| (r.next() * 3.0) as f32), scale: 1.1f64 as f32 };
    let (transform, shape_transform) = (tr(), tr());
    let indices = vec![0, 1, 2, 3, 4, 5, 6, 0, 1];
    let mut material = like.material.clone();
    material.texture_file = (!negative).then(|| "tx_cases.dds".to_string());
    let batch = Batch {
        positions,
        normals: Some(normals),
        uvs: Some(uvs.clone()),
        colors: None,
        indices: indices.clone(),
        material,
        skin: Some(SkinRef { skeleton_root: -1, root_bone: -1, transform, shape_transform, bones }),
        ..like.clone()
    };
    let mut p = piece(if negative { "negative" } else { "cases" }, None, PieceKind::Skinned, &batch);
    p.positions = vec![0.0; 21];
    p.normals = Some(vec![0.0; 21]);
    p.uvs = Some(uvs);
    p.texture_file = batch.material.texture_file.clone();
    p.batch = Some(batch);
    p
}

/// The body: every part bound onto the retail skeleton, skinned batches as skinned pieces, the rest rigid.
fn body(cases: bool) -> Assembly {
    let skeleton = build_skeleton(&parse_nif(&disk(RETAIL_SKELETON)).expect("skeleton"));
    let mut pieces = vec![];
    for (slot, file, bone, mirrored, hangs) in body_parts() {
        let o = BindOpts { attach_bone: bone.map(String::from), ..Default::default() };
        let bound = bind_part(&skeleton, &parse_nif(&disk(&file)).expect("part"), &o).expect("bind");
        for b in &bound.skinned {
            let mut p = piece(slot, bone, PieceKind::Skinned, b);
            p.batch = Some(b.clone());
            pieces.push(p);
        }
        for b in &bound.attached {
            let mut p = piece(slot, bone, PieceKind::Rigid, b);
            p.mirrored = mirrored;
            p.hang = hangs.then(lantern);
            p.source = Some(b.positions.clone());
            p.source_normals = b.normals.clone();
            p.attach_ref = bound.attach_ref;
            p.bone_offset = bound.bone_offset;
            pieces.push(p);
        }
    }
    if cases {
        let like = pieces[0].batch.clone().unwrap();
        pieces.push(cases_piece(&skeleton, false, &like));
        pieces.push(cases_piece(&skeleton, true, &like));
    }
    Assembly { skeleton, pieces, ..Default::default() }
}

const POSES: [(&str, &[c::Turn]); 5] = [
    ("rest", &[]),
    ("leanBack10", &[("bip01 spine2", 'z', -10.0)]),
    ("strideL", &[("bip01 r thigh", 'z', 35.0), ("bip01 l thigh", 'z', -30.0), ("bip01 l calf", 'z', 45.0)]),
    ("walkR", &[("bip01 l thigh", 'z', 22.0), ("bip01 r thigh", 'z', -20.0), ("bip01 r calf", 'z', 30.0)]),
    ("armL", &[("bip01 l upperarm", 'x', 20.0), ("bip01 l forearm", 'y', -35.0)]),
];

fn attach(mats: &std::collections::HashMap<i32, Affine>, r: Option<i32>) -> Affine {
    r.map_or(AFFINE_IDENTITY, |r| attachment_transform(mats, r))
}

/// poseAssembly's two paths as the harness takes them: the CPU skins and places every piece, the GPU none.
fn pose_body(asm: &mut Assembly, turns: &[c::Turn], gpu: bool) {
    let pose = c::pose_turned(&asm.skeleton, turns);
    let mats = skeleton_space_matrices(&asm.skeleton, &pose, GRAPH_ROOT);
    asm.cpu_skinned = !gpu;
    if !gpu {
        for p in &mut asm.pieces {
            if p.kind == PieceKind::Skinned {
                let (pos, nrm) = skin_batch(p.batch.as_ref().unwrap(), &asm.skeleton, &pose, &mats);
                p.positions = pos;
                if p.normals.is_some() {
                    p.normals = nrm;
                }
            } else {
                let at = attach(&mats, p.attach_ref);
                let placed = p.hang.as_ref().map_or(at, |h| hang_affine(&at, h));
                p.positions = place_at_bone(p.source.as_deref().unwrap(), &placed, p.mirrored, p.bone_offset);
                if let (Some(_), Some(sn)) = (&p.normals, &p.source_normals) {
                    p.normals = Some(place_normals_at_bone(sn, &placed, p.mirrored));
                }
            }
        }
    }
    asm.pose = Some(pose);
    asm.mats = Some(mats);
    c::after_pose(asm);
}

/// A piece's eight static floats a corner.
fn lanes_of(p: &Piece) -> Vec<f32> {
    let corners = p.indices.len() / 3 * 3;
    (0..corners * 8).map(|i| ((i * 7 + p.slot.len()) % 13) as f32 / 8.0).collect()
}

fn box_of(b: &Option<Box3>) -> Value {
    b.as_ref().map_or(Value::Null, |b| json!([b.min_x, b.min_y, b.min_z, b.max_x, b.max_y, b.max_z]))
}

fn layout_canon(l: &Result<Layout, String>) -> Value {
    let Ok(l) = l else { return json!({ "error": l.as_ref().unwrap_err() }) };
    let rows: Vec<Value> = l
        .rows
        .iter()
        .map(|r| {
            let mut boxes = r.boxes.clone();
            boxes.sort_by_key(|b| b.0);
            json!({
                "kind": if r.kind == PieceKind::Skinned { "skinned" } else { "rigid" },
                "n": r.n, "entry": r.entry, "boneEntry": r.bone_entry,
                "pos": fnv_f32(&r.pos), "nrm": r.nrm.as_deref().map(fnv_f32),
                "infE": fnv_i32(&r.inf_e), "infW": fnv_f32(&r.inf_w), "postE": fnv_i32(&r.post_e),
                "boxes": boxes.iter().map(|(e, b)| json!([e, box_of(&Some(*b))])).collect::<Vec<_>>(),
                "untouched": box_of(&r.untouched),
                "collapse": r.collapse, "negative": r.negative, "wMin": r.w_min, "wMax": r.w_max, "corner0": r.corner0,
            })
        })
        .collect();
    json!({
        "entries": l.entries, "pairs": l.pairs, "most": l.most, "width": l.width, "height": l.height,
        "pieces": l.pieces.len(), "rows": rows,
    })
}

/// Every piece's every vertex and normal by the shader's law, and every stream corner both ways.
fn shader_law(l: &Layout, stream: &[f32], floats: usize) -> Value {
    let (mut pts, mut nrm) = (vec![], vec![]);
    for r in &l.rows {
        for v in 0..r.n {
            pts.extend(g::skinned_vertex(l, r.piece, v).unwrap());
            nrm.extend(g::skinned_normal(l, r.piece, v).unwrap());
        }
    }
    let (mut corners, mut cn) = (vec![], vec![]);
    for k in 0..stream.len() / floats {
        corners.extend(g::skin_stream_corner(stream, floats, l.pairs, k, &l.palette, false));
        cn.extend(g::skin_stream_corner(stream, floats, l.pairs, k, &l.palette, true));
    }
    json!({ "vertices": fnv_f64(&pts), "normals": fnv_f64(&nrm), "corners": fnv_f64(&corners), "cornerNormals": fnv_f64(&cn) })
}

fn merge(mut a: Value, b: Value) -> Value {
    let (Value::Object(a_map), Value::Object(b_map)) = (&mut a, b) else { unreachable!() };
    a_map.extend(b_map);
    a
}

fn gpu_part() -> Value {
    let mut asm = body(true);
    let lr = g::skin_layout(&asm.pieces);
    let layout = layout_canon(&lr);
    let mut l = lr.unwrap();
    let (stream, floats, ranges) = g::pack_skin_stream(&mut l, &asm.pieces, &lanes_of).unwrap();
    let stream_v = json!({
        "stream": fnv_f32(&stream), "floats": floats,
        "ranges": ranges.iter().map(|r| json!({ "first": r.first, "count": r.count, "slot": r.slot, "piece": r.piece, "textureFile": r.texture_file })).collect::<Vec<_>>(),
    });
    let mut poses = Map::new();
    for (name, turns) in POSES {
        pose_body(&mut asm, turns, true);
        g::write_skin_palette(&mut l, &mut asm);
        let boxes: Vec<Value> = asm.pieces.iter().map(|p| box_of(&p.bbox)).collect();
        let v = json!({ "palette": fnv_f32(&l.palette), "bounds": box_of(&asm.bounds), "boxes": canon_hash(&boxes) });
        poses.insert(name.into(), merge(v, shader_law(&l, &stream, floats)));
    }
    // The CPU pose writes the palette and keeps its own bounds.
    pose_body(&mut asm, POSES[2].1, false);
    asm.bounds = None;
    g::write_skin_palette(&mut l, &mut asm);
    let cpu = json!({ "palette": fnv_f32(&l.palette), "bounds": box_of(&asm.bounds) });
    let same = [g::skin_same_pieces(&l, &asm.pieces), g::skin_same_pieces(&l, &asm.pieces[1..])];
    let sk = &asm.skeleton;
    let like = asm.pieces[0].batch.clone().unwrap();
    let refs: Vec<i32> = sk.nodes.iter().map(|n| n.node).collect();
    let mut too_many = cases_piece(sk, false, &like);
    too_many.batch.as_mut().unwrap().skin.as_mut().unwrap().bones = refs[1..10]
        .iter()
        .enumerate()
        .map(|(i, &rf)| BoneBinding {
            bone: Some(rf),
            name: "b".into(),
            inv_bind: InvBind { a: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], t: [0.0; 3] },
            indices: vec![2],
            weights: vec![(0.1 + i as f64 / 100.0) as f32],
        })
        .collect();
    let mut no_skin = cases_piece(sk, false, &like);
    no_skin.batch = Some(Batch { positions: vec![0.0; 3], skin: None, ..like.clone() });
    let mut no_source = asm.pieces.iter().find(|p| p.kind == PieceKind::Rigid).unwrap().clone();
    no_source.source = None;
    let refusals: Vec<Value> = [vec![too_many], vec![no_skin], vec![no_source], vec![]]
        .iter()
        .map(|ps| layout_canon(&g::skin_layout(ps)))
        .collect();
    json!({
        "layout": layout, "stream": stream_v, "poses": poses, "cpu": cpu, "same": same, "refusals": refusals,
        "row": g::SKIN_PAL_ROW, "max": g::SKIN_MAX_INFLUENCES, "staticFloats": g::SKIN_STATIC_FLOATS,
        "floats": [g::skin_stream_floats(1), g::skin_stream_floats(2)],
    })
}

#[test]
fn gpu_skin_matches_js() {
    let Some(fx) = skip_part("mw_fit") else { return };
    assert_same(&gpu_part(), &fx["gpu"], "gpu");
}

// ---- the cloak ---------------------------------------------------------------------------------------------------

fn cloak_part() -> Value {
    let mut asm = body(false);
    let ci = asm.pieces.iter().position(is_cloak).unwrap();
    let (bind, idx) = (asm.pieces[ci].batch.as_ref().unwrap().positions.clone(), asm.pieces[ci].indices.clone());
    let samples = [c::surface_samples(&bind, &idx, 1.0), c::surface_samples(&bind, &idx, 2.5)].map(|s| fnv_f32(&s));
    let sheet_map = c::cloak_sheet(&bind.iter().map(|&v| v as f64).collect::<Vec<_>>(), &idx);
    let mut sheet: Vec<_> = sheet_map.iter().collect();
    sheet.sort_by_key(|(k, _)| **k);
    let sheet: Vec<Value> = sheet.iter().map(|(k, s)| json!([k, s.front, s.front_tri, s.back, s.back_tri])).collect();
    let keys =
        [(0.5, -0.5), (-2.5, 2.4999), (0.49999999999999994, -1.5), (100.2, -7.7)].map(|(x, z)| c::sheet_cell_key(x, z));
    pose_body(&mut asm, &[], false);
    let mut l = g::skin_layout(&asm.pieces).unwrap();
    let (stream, _, _) = g::pack_skin_stream(&mut l, &asm.pieces, &lanes_of).unwrap();
    let fit_json = |f: Option<c::CloakOverFit>| {
        f.map_or(Value::Null, |f| json!({ "pushed": f.pushed, "most": f.most, "deep": f.deep }))
    };
    let over = fit_json(c::fit_cloak_over(&mut asm, &c::CloakOverOpts::new(&is_cloak, &is_under)));
    let cloak = &asm.pieces[ci];
    let cb = cloak.batch.as_ref().unwrap();
    let fitted = json!({
        "positions": fnv_f32(&cb.positions), "normals": cb.normals.as_deref().map(fnv_f32),
        "live": fnv_f32(&cloak.positions), "liveNormals": cloak.normals.as_deref().map(fnv_f32),
    });
    let rest_poses: [&[c::Turn]; 1] = [&[]];
    let rest_only = fit_json(c::fit_cloak_over(
        &mut body(false),
        &c::CloakOverOpts {
            clearance: 2.0,
            radius: 5.0,
            poses: &rest_poses,
            ..c::CloakOverOpts::new(&is_cloak, &is_under)
        },
    ));
    let same = g::skin_same_pieces(&l, &asm.pieces);
    let gear_json = |rows: Option<Vec<c::GearRow>>| {
        rows.map_or(Value::Null, |rows| {
            rows.iter()
                .map(|r| {
                    let mut v = json!({ "bone": r.bone, "slung": r.slung, "how": r.how, "by": r.by });
                    if let Some(d) = r.deg {
                        v["deg"] = json!(d);
                    }
                    v
                })
                .collect()
        })
    };
    let gear = gear_json(c::fit_stowed_gear(&mut asm, &c::GearOpts::new(&is_cloak, &is_gear)));
    let sources: Vec<Value> = asm
        .pieces
        .iter()
        .filter(|p| is_gear(p))
        .map(|p| json!([fnv_f32(p.source.as_deref().unwrap()), p.source_gen, fnv_f32(&p.positions)]))
        .collect();
    let moved: Vec<Value> =
        g::restream_moved_rows(&mut l, &asm.pieces, &lanes_of).iter().map(|(o, d)| json!([o, fnv_f32(d)])).collect();
    let fo = c::FollowOpts { is_cloak: &is_cloak, is_gear: &is_gear, clearance: c::CLOAK_CLEARANCE };
    let follows = c::follow_cloak(&mut asm, &fo);
    let groups = if follows {
        let i8s = |v: &[i8]| fnv(&v.iter().map(|&x| x as u8).collect::<Vec<_>>());
        Value::Array(
            asm.follow
                .as_ref()
                .unwrap()
                .groups
                .iter()
                .map(|g| {
                    json!({
                        "ref": g.gref, "pieces": g.pieces, "slide": g.slide, "contacts": g.contacts,
                        "tri": fnv_i32(&g.tri), "w": fnv_f32(&g.w), "g": fnv_f32(&g.g), "s": i8s(&g.s), "need": fnv_f32(&g.need),
                    })
                })
                .collect(),
        )
    } else {
        Value::Null
    };
    let mut poses = Map::new();
    for (name, turns) in POSES {
        pose_body(&mut asm, turns, false);
        let f = asm.follow.as_ref().unwrap();
        poses.insert(
            name.into(),
            json!({
                "turns": f.groups.iter().map(|g| g.r.iter().chain(&g.tr).copied().collect::<Vec<f64>>()).collect::<Vec<_>>(),
                "gear": asm.pieces.iter().filter(|p| is_gear(p)).map(|p| fnv_f32(&p.positions)).collect::<Vec<_>>(),
                "cloak": fnv_f32(&asm.pieces[ci].positions),
            }),
        );
    }
    pose_body(&mut asm, POSES[1].1, true);
    g::write_skin_palette(&mut l, &mut asm);
    let gpu = json!({
        "palette": fnv_f32(&l.palette), "bounds": box_of(&asm.bounds),
        "followAt": asm.pieces.iter().map(|p| p.follow_at.map(|f| f.a.iter().chain(&f.t).copied().collect::<Vec<f64>>())).collect::<Vec<_>>(),
        "cloak": fnv_f32(&asm.pieces[ci].positions),
    });
    let bare = || {
        let mut b = body(false);
        b.pieces.retain(|p| !is_cloak(p));
        b
    };
    let none = [
        fit_json(c::fit_cloak_over(&mut bare(), &c::CloakOverOpts::new(&is_cloak, &is_under))),
        gear_json(c::fit_stowed_gear(&mut bare(), &c::GearOpts::new(&is_cloak, &is_gear))),
        if c::follow_cloak(&mut bare(), &fo) { json!("follow") } else { Value::Null },
        if c::follow_cloak(&mut body(false), &c::FollowOpts { is_gear: &|_: &Piece| false, ..fo }) {
            json!("follow")
        } else {
            Value::Null
        },
    ];
    let consts = json!({
        "clearance": c::CLOAK_CLEARANCE, "push": c::CLOAK_PUSH_LIMIT, "ease": c::CLOAK_EASE_RADIUS,
        "hip": c::HIP_PITCH_LIMIT, "slung": c::SLUNG_PITCH_LIMIT, "move": c::SLUNG_MOVE_LIMIT, "step": c::SAMPLE_STEP,
        "under": c::SLUNG_UNDER,
        "follow": {
            "rounds": c::FOLLOW.rounds, "sweeps": c::FOLLOW.sweeps, "slideCost": c::FOLLOW.slide_cost,
            "maxTurn": c::FOLLOW.max_turn, "maxSlide": c::FOLLOW.max_slide, "cell": c::FOLLOW.cell,
        },
        "poses": c::CLOAK_FIT_POSES.iter().map(|p| p.iter().map(|(n, a, d)| json!([n, a.to_string(), d])).collect::<Vec<_>>()).collect::<Vec<_>>(),
    });
    json!({
        "consts": consts, "samples": samples, "sheet": canon_hash(&sheet), "cells": sheet.len(), "keys": keys,
        "stream": fnv_f32(&stream), "over": over, "restOnly": rest_only, "fitted": fitted, "same": same, "gear": gear,
        "sources": sources, "moved": moved, "groups": groups, "poses": poses, "gpu": gpu, "none": none,
    })
}

#[test]
fn cloak_fit_matches_js() {
    let Some(fx) = skip_part("mw_fit") else { return };
    assert_same(&cloak_part(), &fx["cloak"], "cloak");
}
