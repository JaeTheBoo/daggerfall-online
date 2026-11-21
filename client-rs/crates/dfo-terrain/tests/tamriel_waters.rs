//! The continent's Deep Waters bake (`deepwaters::tamriel_bake`) and the Imperial City's water law (`deepwaters::rumare`)
//! against src/world/tamrielWatersBake.js and src/world/rumareWaters.js over a made trace, fit and ground (no game data).
//! The pins come from `node client-rs/conformance/terrain/tamriel-waters.pins.mjs`, run from the repo root.

use dfo_scene::makers::imperial_city::imperial_land;
use dfo_terrain::deepwaters::bake::{PIXEL_LAND, PIXEL_MIXED, PIXEL_SEA};
use dfo_terrain::deepwaters::rumare::{rumare_flat_at, waterfront_canal, Canal, Rumare};
use dfo_terrain::deepwaters::tamriel_bake::*;
use dfo_terrain::tamriel_land::{Fit, LandLaw, Trace};
use dfo_terrain::HeightSource;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn bools(v: &[bool]) -> String {
    fnv(&v.iter().map(|&b| b as u8).collect::<Vec<u8>>())
}

/// The made picture: land north of row 101 (an inlet at x 150..160 from row 90), all of it Imperial (9), sea south.
fn made_trace() -> Trace {
    let (w, h) = (320usize, 200usize);
    let (mut land, mut province) = (vec![0u8; w * h], vec![0u8; w * h]);
    for y in 0..h {
        for x in 0..w {
            let inlet = (150..160).contains(&x) && y >= 90;
            let l = (y < 101 && !inlet) as u8;
            land[y * w + x] = l;
            province[y * w + x] = if l == 1 { 9 } else { 0 };
        }
    }
    Trace { w, h, land, province }
}

fn fit() -> Fit {
    Fit { ox: 46.0 * 15.5, oy: 52.0 * 15.5, ppu: 15.5 }
}

/// The made ground: sea where the picture is, a ridge of noise on land (the pins' smallAt and largeAt).
struct Ground;
fn wet(x: i32, y: i32) -> bool {
    y >= 760 || ((1612..1767).contains(&x) && y >= 590)
}
fn small_at(x: i32, y: i32) -> u8 {
    if wet(x, y) {
        0
    } else {
        (40 + (x * 7 + y * 13) % 11) as u8
    }
}
fn large_at(x: i32, y: i32, k: i32) -> u8 {
    if wet(x, y) {
        0
    } else {
        ((x * 3 + y * 5 + k * 7) % 31) as u8
    }
}
impl HeightSource for Ground {
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        let mut o = vec![0u8; dim * dim];
        for c in 0..dim {
            for r in 0..dim {
                o[r + c * dim] = small_at(x + r as i32, y + c as i32);
            }
        }
        o
    }
    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        (0..(dim * 3).pow(2) as i32).map(|k| large_at(x, y, k)).collect()
    }
}

fn steps(a: f64, b: f64, s: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut v = a;
    while v <= b {
        out.push(v);
        v += s;
    }
    out
}

fn canal() -> Canal {
    let trace = made_trace();
    waterfront_canal(&LandLaw::new(&trace), &fit()).expect("the made trace cuts a canal")
}

#[test]
fn the_canal_and_frame_match_the_js() {
    // node: canal {"x0":1944,"x1":1946,"y0":749,"y1":758,"p0":171.41935483870967,"p1":171.61290322580646,
    //   "q0":100.3225806451613,"q1":100.96774193548387,"cx":1945,"cy":736}
    assert_eq!(
        canal(),
        Canal {
            x0: 1944,
            x1: 1946,
            y0: 749,
            y1: 758,
            p0: 171.41935483870967,
            p1: 171.61290322580646,
            q0: 100.3225806451613,
            q1: 100.96774193548387,
            cx: 1945,
            cy: 736
        }
    );
    // node: frame {"x0":-713,"y0":-806,"w":4960,"h":3100}
    assert_eq!(tamriel_water_frame(&fit()), Frame { x0: -713, y0: -806, w: 4960, h: 3100 });
}

#[test]
fn the_city_law_matches_the_js() {
    let r = Rumare::at(&canal(), imperial_land);
    let city = Some(&r);
    let pts: Vec<(f64, f64)> = steps(720.0, 752.0, 0.25)
        .into_iter()
        .flat_map(|y| steps(1929.0, 1961.0, 0.25).into_iter().map(move |x| (x, y)))
        .collect();
    assert_eq!(bools(&pts.iter().map(|&(x, y)| r.sea_at(x, y)).collect::<Vec<_>>()), "3368bee4");
    let heights: Vec<f64> =
        pts.iter().map(|&(x, y)| r.land_height(x, y, 0.2, 0.2 + ((x * 3.0 + y) % 7.0) / 10.0)).collect();
    assert_eq!(f64s(&heights), "e4b57c69");
    let pix: Vec<(i32, i32)> = (710..=762).flat_map(|y| (1919..=1971).map(move |x| (x, y))).collect();
    let each = |f: &dyn Fn(i32, i32) -> bool| bools(&pix.iter().map(|&(x, y)| f(x, y)).collect::<Vec<_>>());
    assert_eq!(each(&|x, y| r.slice(x, y)), "0e6f84cc");
    assert_eq!(each(&|x, y| r.sea_pixel(x, y)), "e0ab6e9f");
    assert_eq!(each(&|x, y| r.slice_all_land(x, y)), "f976e504");
    assert_eq!(each(&|x, y| r.mouth_pixel(x, y)), "8d17bb68");
    assert_eq!(f64s(&pix.iter().map(|&(x, y)| r.basin(x, y)).collect::<Vec<_>>()), "fc747880");
    let rects: Vec<u8> = pix
        .iter()
        .flat_map(|&(x, y)| match r.slice_rect(x, y, 11) {
            Some(s) => vec![s.x_min, s.x_max, s.y_min, s.y_max],
            None => vec![-99],
        })
        .flat_map(|v: i32| v.to_le_bytes())
        .collect();
    assert_eq!(fnv(&rects), "ebf2b20d");
    let classes: Vec<u8> = pix.iter().map(|&(x, y)| rumare_class(city, x, y).unwrap_or(9)).collect();
    assert_eq!(fnv(&classes), "7c4eb223");
    let trace = made_trace();
    let lakes = dfo_terrain::tamriel_land::picture_lakes(&trace);
    assert_eq!(each(&|x, y| picture_open_sea_at(&trace, &lakes, &fit(), x, y)), "ae2e3873");
    let ax = steps(-11000.0, 11000.0, 250.0);
    let flat: Vec<bool> = ax.iter().flat_map(|&z| ax.iter().map(move |&x| rumare_flat_at(x, z))).collect();
    assert_eq!(bools(&flat), "84822cc4");
    for (x, y, want) in [
        (1945, 736, "9ff4391f"),
        (1945, 725, "3b983a8c"),
        (1933, 736, "207c4e22"),
        (1945, 748, "3b983a8c"),
        (1939, 730, "9ff4391f"),
    ] {
        assert_eq!(fnv(&r.sea_grid(x, y).unwrap()), want, "grid {x} {y}");
    }
    // node: openSeaPts [false,true,true,true,true,true] - the Bay's own pixel is never the picture's sea.
    let open: Vec<bool> = [(500, 250), (1945, 800), (1700, 700), (1650, 620), (-900, 100), (3000, 2400)]
        .iter()
        .map(|&(x, y)| picture_open_sea_at(&trace, &lakes, &fit(), x, y))
        .collect();
    assert_eq!(open, [false, true, true, true, true, true]);
}

struct Want {
    px: i32,
    py: i32,
    in_frame: bool,
    holds: bool,
    sea: Option<&'static str>,
    /// cls, fine, full, dist, edge, distM, edgeM, isWater, carved
    planes: Option<(u8, [&'static str; 8])>,
    has: [bool; 4],
}

#[rustfmt::skip]
fn wants() -> Vec<Want> {
    const OPEN: [&str; 8] = ["1dfdf7c5", "6cae0a5d", "bbc5c685", "bbc5c685", "225c7e22", "225c7e22", "5d54833c", "5d54833c"];
    const DRY: [&str; 8] = ["4d7705c5", "9be17165", "dfde6ac5", "dfde6ac5", "8842b365", "8842b365", "f9e3d9df", "f9e3d9df"];
    let w = |px, py, in_frame, holds, sea, planes, has| Want { px, py, in_frame, holds, sea, planes, has };
    let sea = Some("6cae0a5d");
    let none = Some("9be17165");
    vec![
        w(1945, 800, true, false, sea, Some((PIXEL_SEA, OPEN)), [true, false, true, true]),
        w(1700, 760, true, false, sea, Some((PIXEL_SEA, OPEN)), [true, false, true, true]),
        w(1700, 759, true, true, sea, Some((PIXEL_SEA, OPEN)), [true, false, true, true]),
        w(1611, 620, true, false, none, Some((PIXEL_LAND, DRY)), [false, true, false, false]),
        w(1612, 600, true, false, none, Some((PIXEL_MIXED, ["4d7705c5", "9be17165", "dfde6ac5", "dfde6ac5", "e01cfe6d", "e01cfe6d", "f9e3d9df", "f9e3d9df"])), [false, true, false, true]),
        w(1800, 700, true, false, none, Some((PIXEL_LAND, DRY)), [false, true, false, false]),
        w(1945, 736, true, false, none, Some((PIXEL_LAND, DRY)), [false, true, false, false]),
        w(1945, 725, true, false, sea, Some((PIXEL_SEA, ["1dfdf7c5", "6cae0a5d", "3645918b", "18d09697", "5c2a27f4", "f0c66915", "5d54833c", "5d54833c"])), [true, false, true, true]),
        w(1933, 736, true, true, Some("3b0bc5c5"), Some((PIXEL_MIXED, ["eeda5165", "273093e5", "b30ec801", "541bbfe5", "bdb7af5e", "8a9f71d8", "76d124ad", "76d124ad"])), [true, true, true, true]),
        w(1945, 748, true, true, sea, Some((PIXEL_MIXED, ["1dfdf7c5", "6cae0a5d", "1c11b965", "1c11b965", "ca9a5fb6", "ca9a5fb6", "5d54833c", "5d54833c"])), [true, false, true, true]),
        w(1939, 742, true, true, none, Some((PIXEL_LAND, DRY)), [false, true, false, true]),
        w(1950, 759, true, true, none, Some((PIXEL_LAND, DRY)), [false, true, false, true]),
        w(500, 250, false, true, None, None, [false; 4]),
        w(-713, -806, true, false, none, Some((PIXEL_LAND, DRY)), [false, true, false, false]),
    ]
}

#[test]
fn the_bake_matches_the_js() {
    let trace = made_trace();
    let city = Rumare::at(&canal(), imperial_land);
    let bake = TamrielWatersBake::new(&Ground, &trace, fit(), Some(city), None);
    let fracs: Vec<(f64, f64)> =
        (0..=8).flat_map(|i| (0..=8).map(move |j| (j as f64 / 8.0 - 0.03125, i as f64 / 8.0 + 0.01))).collect();
    // The order of the asks is the pins' own: `holds` reads what earlier floods kept.
    for w in wants() {
        let (px, py) = (w.px, w.py);
        assert_eq!(bake.in_frame(px, py), w.in_frame, "inFrame {px} {py}");
        assert_eq!(bake.holds_sea(px, py), w.holds, "holdsSea {px} {py}");
        assert_eq!(bake.sea_bits(px, py).map(|b| fnv(&b)).as_deref(), w.sea, "seaBits {px} {py}");
        let Some((cls, h)) = w.planes else { continue };
        assert_eq!(bake.class_of(px, py), cls, "class {px} {py}");
        let got = [
            fnv(&bake.fine_bits(px, py)),
            fnv(&bake.full_bits(px, py).unwrap()),
            fnv(&bake.dist_bytes(px, py)),
            fnv(&bake.edge_bytes(px, py)),
            f64s(&fracs.iter().map(|&(x, z)| bake.sample_distance_meters(px, py, x, z)).collect::<Vec<_>>()),
            f64s(&fracs.iter().map(|&(x, z)| bake.sample_edge_distance_meters(px, py, x, z)).collect::<Vec<_>>()),
            bools(&fracs.iter().map(|&(x, z)| bake.is_water_at(px, py, x, z)).collect::<Vec<_>>()),
            bools(&fracs.iter().map(|&(x, z)| bake.is_carved_water(px, py, x, z)).collect::<Vec<_>>()),
        ];
        assert_eq!(got, h, "planes {px} {py}");
        let has = [
            bake.map_pixel_has_water_cells(px, py),
            bake.map_pixel_has_land_cells(px, py),
            bake.map_pixel_has_fine_water_cells(px, py),
            bake.map_pixel_or_cardinal_neighbor_has_water_cells(px, py),
        ];
        assert_eq!(has, w.has, "has {px} {py}");
    }
    // A prepared pixel's rows, and another bake's answers from them alone.
    bake.prepare(1946, 757);
    let rows = bake.export_planes(1946, 757);
    let flat: Vec<u8> = rows
        .iter()
        .flat_map(|r| {
            let mut v = vec![(r.i & 255) as u8, r.cls.unwrap_or(9)];
            v.extend(r.sea.iter().flatten());
            v.extend(r.fine.iter().flatten());
            v.extend(r.dist.iter().flatten());
            v.extend(r.edge.iter().flatten());
            v
        })
        .collect();
    // node: rows 9 4b216fb0
    assert_eq!((rows.len(), fnv(&flat).as_str()), (9, "4b216fb0"));
    let other = TamrielWatersBake::new(&Ground, &trace, fit(), Some(city), None);
    other.adopt_planes(&rows);
    // node: adopted true 9be17165 dfde6ac5
    assert!(other.holds_sea(1946, 757));
    assert_eq!(fnv(&other.sea_bits(1946, 757).unwrap()), "9be17165");
    assert_eq!(fnv(&other.dist_bytes(1946, 757)), "dfde6ac5");
}

/// A Bay bake that calls its whole map sea.
struct AllSea;
impl BaySea for AllSea {
    fn sea_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        dfo_terrain::in_bay(px, py).then_some([0xff; 8])
    }
    fn full_bits(&self, px: i32, py: i32) -> Option<[u8; 8]> {
        self.sea_bits(px, py)
    }
}

#[test]
fn the_bays_own_pixels_are_the_bays_bake() {
    let trace = made_trace();
    let bay = AllSea;
    let bake = TamrielWatersBake::new(&Ground, &trace, fit(), None, Some(&bay));
    assert!(!bake.in_frame(500, 250));
    assert_eq!(bake.sea_bits(500, 250), Some([0xff; 8]));
    assert_eq!(bake.full_bits(999, 499), Some([0xff; 8]));
    // past the Bay the continent's own flood answers, here dry land
    assert_eq!(bake.sea_bits(1800, 700), Some([0; 8]));
}
