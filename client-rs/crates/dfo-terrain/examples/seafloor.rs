//! Draws one pixel's Deep Waters seafloor from above, for proof shots (needs ARENA2):
//!   seafloor PX,PY OUT.png
//! Each of the 512 x 512 texels is a pixel-local point, north up: a carved cell shows the floor mesh's depth under
//! the sea (light blue shallow, dark blue deep), ground the pixel keeps shows its height (green-brown), and a 5 x 5
//! red mark stands on each skirt's top vertex. The distance field and the carve are the conformance part's stub tile (a coast 120 m
//! round (100, 50)), not the DeepWatersBake, which is not ported.
use dfo_assets::woods::WoodsFile;
use dfo_terrain::continent::{Continent, GroundWoods};
use dfo_terrain::seafloor::*;
use dfo_terrain::{build_pixel, PixelTerrain};

const SIZE: f64 = 819.2;

struct Stub(i32, i32);

impl FloorTile for Stub {
    fn map_pixel(&self) -> (i32, i32) {
        (self.0, self.1)
    }
    fn uses_local_water_fallback(&self) -> bool {
        false
    }
    fn distance_to_edge_meters(&self, lx: f64, lz: f64) -> f64 {
        (0.0f64).max(((lx - 100.0) * (lx - 100.0) + (lz - 50.0) * (lz - 50.0)).sqrt() - 120.0)
    }
    fn blended_climate(&self, lx: f64, _lz: f64) -> (f64, f64) {
        (climate_base_depth(231) + lx * 0.01, climate_band_signal(231))
    }
    fn noise_world_coords(&self, lx: f64, lz: f64) -> (f64, f64) {
        (self.0 as f64 * SIZE + lx, lz - self.1 as f64 * SIZE)
    }
    fn is_carved_water(&self, _: i32, _: i32, fx: f64, fz: f64) -> bool {
        fx + fz > 0.3
    }
    fn is_carved_water_local(&self, lx: f64, lz: f64) -> bool {
        lx > 0.0 && lz > 0.0 && lx < SIZE && lz < SIZE && (lx + lz) / SIZE > 0.3
    }
    fn bake_is_water_at(&self, _: i32, _: i32, _: f64, fz: f64) -> bool {
        fz < 0.8
    }
}

fn pixel(arena2: &std::path::Path, px: i32, py: i32) -> Result<PixelTerrain, Box<dyn std::error::Error>> {
    let bytes = std::fs::read(arena2.join("WOODS.WLD"))?;
    let woods = WoodsFile::new(&bytes)?;
    if dfo_terrain::in_bay(px, py) {
        return Ok(build_pixel(&woods, px, py)?);
    }
    let continent = Continent::load_default()?;
    Ok(build_pixel(&GroundWoods { bay: &woods, continent: &continent }, px, py)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (at, out) = (args.first().ok_or("PX,PY OUT.png")?, args.get(1).ok_or("PX,PY OUT.png")?);
    let v: Vec<i32> = at.split(',').map(|s| s.trim().parse()).collect::<Result<_, _>>()?;
    let arena2 = dfo_assets::arena2_path().ok_or("no ARENA2 (set ARENA2_PATH)")?;
    let t = pixel(&arena2, v[0], v[1])?;
    let m = MapData { samples: Some(&t.samples), tilemap: Some(&t.tilemap) };
    let tile = Stub(v[0], v[1]);
    let (holes, any) = compute_hole_mask(&m, &tile).ok_or("no heights")?;
    let ocean = dw_ocean_local_y();
    let floor = build_floor_mesh(&m, &tile, Some(&holes), ocean, DW_TERRAIN_HEIGHT, None, None);
    let n = 512usize;
    let mut rgba = vec![0u8; n * n * 4];
    for row in 0..n {
        for col in 0..n {
            let (lx, lz) = ((col as f64 + 0.5) / n as f64 * SIZE, (1.0 - (row as f64 + 0.5) / n as f64) * SIZE);
            let c = match carved_floor_local_y(&holes, &floor.heights, lx, lz) {
                Some(y) => {
                    let d = ((ocean - y) / 120.0).clamp(0.0, 1.0);
                    [(150.0 - 130.0 * d) as u8, (200.0 - 150.0 * d) as u8, (230.0 - 120.0 * d) as u8]
                }
                None => {
                    let (i, j) = ((lz / SIZE * 128.0) as usize, (lx / SIZE * 128.0) as usize);
                    let h = m.height(i.min(128), j.min(128)) * 10.0;
                    let k = h.clamp(0.0, 1.0);
                    [(90.0 + 90.0 * k) as u8, (120.0 + 40.0 * k) as u8, (60.0 + 30.0 * k) as u8]
                }
            };
            rgba[(row * n + col) * 4..][..4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    // the skirts' tops: each wall vertex past the floor grid's 65 x 65, its top edge drawn red
    for p in floor.positions.chunks_exact(3).skip(VERTEX_GRID_SIZE * VERTEX_GRID_SIZE).step_by(2) {
        let col = ((p[0] as f64 / SIZE) * n as f64).min(n as f64 - 1.0) as usize;
        let row = ((1.0 - p[2] as f64 / SIZE) * n as f64).min(n as f64 - 1.0) as usize;
        for r in row.saturating_sub(2)..(row + 3).min(n) {
            for c in col.saturating_sub(2)..(col + 3).min(n) {
                rgba[(r * n + c) * 4..][..4].copy_from_slice(&[220, 30, 30, 255]);
            }
        }
    }
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), n as u32, n as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    let carved = holes.iter().filter(|&&h| h == 0).count();
    println!(
        "wrote {out}: carved {carved} of 16384 cells (any {any}), {} vertices, {} floor + {} skirt indices",
        floor.positions.len() / 3,
        floor.floor_grid_index_count,
        floor.indices.len() - floor.floor_grid_index_count
    );
    Ok(())
}
