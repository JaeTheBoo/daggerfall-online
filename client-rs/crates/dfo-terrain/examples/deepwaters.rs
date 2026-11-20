//! Pictures of the Deep Waters bake, for eyes, never for the repo: the Bay's sea mask (open sea, coast, land, inland
//! water the flood left out) and one pixel's planes (fine mask, distance plane, the surface's cells and the hole mask).
//!
//! `cargo run -p dfo-terrain --example deepwaters -- <out dir> [px py]` (ARENA2 from ARENA2_PATH).

use dfo_assets::woods::WoodsFile;
use dfo_terrain::build_pixel;
use dfo_terrain::deepwaters::bake::*;
use dfo_terrain::deepwaters::cache::{cached_global, fnv1a};
use dfo_terrain::deepwaters::surface::{build_surface_mesh, SurfaceInput};
use dfo_terrain::deepwaters::tile::DeepWaterTileData;
use dfo_terrain::seafloor::compute_hole_mask;
use std::path::{Path, PathBuf};

fn save(out: &Path, w: usize, h: usize, rgba: &[u8]) -> std::io::Result<()> {
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(rgba)?;
    println!("wrote {}", out.display());
    Ok(())
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
    let px: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(659);
    let py: i32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(206);
    let arena2 = dfo_assets::arena2_path().expect("ARENA2_PATH");
    let bytes = std::fs::read(arena2.join("WOODS.WLD")).or_else(|_| std::fs::read(arena2.join("woods.wld")))?;
    let woods = WoodsFile::new(&bytes).unwrap();
    let g = cached_global(fnv1a(&bytes), 0, || build_global(&woods, &|_, _| None));
    let bake = DeepWatersBake::new(&woods, g, Box::new(|_, _| None));

    // The Bay: sea blue, partly-sea coast cyan, land green by class, a mixed land pixel with fine water (a lake) red.
    let (w, h) = (MAP_W as usize, MAP_H as usize);
    let mut img = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let c = match (bake.global().state[i], bake.global().classes[i]) {
                (1, _) => [20, 40, 120],
                (2, _) => [40, 200, 220],
                (_, PIXEL_MIXED) if bake.map_pixel_has_fine_water_cells(x as i32, y as i32) => [220, 40, 40],
                (_, PIXEL_MIXED) => [90, 140, 60],
                _ => [50, 90, 40],
            };
            img[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    save(&dir.join("wsea-deep-v2-bay.png"), w, h, &img)?;

    // One pixel, four 128 x 128 panels side by side (north up): fine mask, distance plane (8 x 8 scaled up), surface
    // cells, hole mask (white = ground kept).
    let t = build_pixel(&woods, px, py).unwrap();
    let climate: &dyn Fn(i32, i32) -> i32 = &|_, _| 230;
    let tile = DeepWaterTileData::new((px, py), &t.samples, &t.tilemap, 230, Some(climate), Some(&bake));
    let m = tile.map_data();
    let surface = build_surface_mesh(&SurfaceInput {
        map_pixel: (px, py),
        map_data: m,
        tilemap_bytes: Some(&t.tilemap_bytes),
        tile: Some(&tile),
        bake: Some(&bake),
    });
    let holes = compute_hole_mask(&m, &tile).map(|(h, _)| h);
    let fine = bake.fine_bits(px, py);
    let dist = bake.dist_bytes(px, py);
    let n = 128;
    let mut img = vec![0u8; 4 * n * n * 4];
    for r in 0..n {
        for c in 0..n {
            // rows from the north; the surface and holes are z north, so flip them
            let z = n - 1 - r;
            let (fr, fc) = (r / 2, c / 2);
            let f = (fine[fr * 8 + (fc >> 3)] >> (fc & 7)) & 1 == 1;
            // a byte is 16 m; scaled so the first 512 m span the ramp
            let d = dist[(r / 16) * 8 + c / 16].saturating_mul(8);
            let s = surface.as_ref().is_some_and(|s| s.cells.as_ref().is_none_or(|cl| cl[z * n + c] != 0));
            let hole = holes.as_ref().is_some_and(|h| h[z * n + c] == 0);
            let px4 = [
                if f { [30, 80, 200] } else { [90, 140, 60] },
                [d, d, 255 - d / 2],
                if s { [60, 160, 230] } else { [40, 40, 40] },
                if hole { [10, 20, 90] } else { [230, 230, 230] },
            ];
            for (k, col) in px4.iter().enumerate() {
                let i = (r * 4 * n + k * n + c) * 4;
                img[i..i + 4].copy_from_slice(&[col[0], col[1], col[2], 255]);
            }
        }
    }
    save(&dir.join(format!("wsea-deep-v2-pixel-{px}_{py}.png")), 4 * n, n, &img)
}
