//! `src/ai/nav/navBake.js` and the pure rules of `src/ai/nav/navClient.js`: a level's own collision triangles baked
//! into the navmesh its foes path on, the anchors that pick the kept floor, the cache key and the degenerate-bake
//! rule. The worker, the IndexedDB cache and the console lines stay host work.

use super::mesh::{
    bake_nav_data, build_compact, build_contours, build_nav, build_poly_mesh, build_poly_mesh_detail, build_regions,
    find_path, Agent, Anchor, Baked, Collider, ColliderSet, Compact, Ground, Nav, RegionOpts, AGENT,
};
use super::raster::triangles_to_colliders;
use crate::shared::{js_round, jsmath};

/// `SOUP_AGENT`: `AGENT` with one ring of erosion (radius = cs), so a 1.25 m doorway stays open.
pub const SOUP_AGENT: Agent = Agent { radius: AGENT.cs, ..AGENT };

/// `ANCHOR_Y_TOLERANCE`: how far (m) an anchor's feet may sit from the span it elects.
pub const ANCHOR_Y_TOLERANCE: f64 = 0.6;

/// One collider bucket as `navInputFromCollider` reads it: world triangles, an optional translation and rotation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoupBucket {
    pub tris: Vec<[[f64; 3]; 3]>,
    pub t: Option<[f64; 3]>,
    /// Column-major 3x3, as the JS's `R` reads it.
    pub r: Option<[f64; 9]>,
}

/// `navInputFromCollider`'s soup: corners rounded to float32 as stored, the height bounds read before rounding.
#[derive(Clone, Debug, PartialEq)]
pub struct SoupInput {
    pub positions: Vec<f64>,
    pub indices: Vec<u32>,
    pub min_y: f64,
    pub max_y: f64,
    pub tris: usize,
}

/// `navInputFromCollider(collider)`, over buckets already filtered (the JS's `buckets`/`exclude`).
pub fn nav_input_from_buckets(buckets: &[SoupBucket]) -> SoupInput {
    let tris: usize = buckets.iter().map(|b| b.tris.len()).sum();
    let mut positions = Vec::with_capacity(tris * 9);
    let mut indices = Vec::with_capacity(tris * 3);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for b in buckets {
        let t = b.t.unwrap_or([0.0; 3]);
        for tri in &b.tris {
            for v in tri {
                let (x, y, z) = match b.r {
                    Some(r) => (
                        r[0] * v[0] + r[3] * v[1] + r[6] * v[2],
                        r[1] * v[0] + r[4] * v[1] + r[7] * v[2] + t[1],
                        r[2] * v[0] + r[5] * v[1] + r[8] * v[2],
                    ),
                    None => (v[0], v[1] + t[1], v[2]),
                };
                indices.push(indices.len() as u32);
                positions.push(jsmath::fround(x + t[0]));
                positions.push(jsmath::fround(y));
                positions.push(jsmath::fround(z + t[2]));
                if y < min_y {
                    min_y = y;
                }
                if y > max_y {
                    max_y = y;
                }
            }
        }
    }
    SoupInput { positions, indices, min_y, max_y, tris }
}

/// `regionAnchor`: the anchor as `build_regions` wants it, with its y.
pub fn region_anchor(a: [f64; 3]) -> Anchor {
    Anchor { x: a[0], y: Some(a[1]), z: a[2] }
}

/// `landAnchors(chf, anchors, tol)`: each anchor moved onto the nearest-height walkable span within `tol` in its
/// column or the eight around it, or dropped.
pub fn land_anchors(chf: &Compact, anchors: &[[f64; 3]], tol: f64) -> Vec<Anchor> {
    let mut out = Vec::new();
    for a in anchors {
        let ax = jsmath::floor((a[0] - chf.xmin) / chf.cs);
        let az = jsmath::floor((a[2] - chf.zmin) / chf.cs);
        // a NaN cell throws in the JS; it lands nowhere here
        if !(ax.is_finite() && az.is_finite()) {
            continue;
        }
        let mut best: Option<(f64, f64, f64, f64)> = None;
        for r in 0..=1i64 {
            if best.is_some() {
                break;
            }
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    let (ix, iz) = (ax + dx as f64, az + dz as f64);
                    if ix < 0.0 || iz < 0.0 || ix >= chf.nx as f64 || iz >= chf.nz as f64 {
                        continue;
                    }
                    for s in &chf.spans[ix as usize + iz as usize * chf.nx] {
                        if !s.walkable {
                            continue;
                        }
                        let y = chf.ymin + s.floor * chf.ch;
                        let dy = (y - a[1]).abs();
                        if dy <= tol && best.is_none_or(|b| dy < b.3) {
                            best = Some((chf.xmin + (ix + 0.5) * chf.cs, y, chf.zmin + (iz + 0.5) * chf.cs, dy));
                        }
                    }
                }
            }
        }
        if let Some(b) = best {
            out.push(Anchor { x: b.0, y: Some(b.1), z: b.2 });
        }
    }
    out
}

/// `bakeSoup`'s stats (`ms` left out: it is the clock's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakeStats {
    pub tris: usize,
    pub boxes: usize,
    pub cs: f64,
    pub cells: usize,
    pub polys: usize,
}

/// `bakeSoup`'s answer: the baked field, the boxes it was voxelised into, the agent and the stats.
#[derive(Clone, Debug)]
pub struct SoupBake {
    pub chf: Compact,
    pub cols: Vec<Collider>,
    pub agent: Agent,
    pub stats: BakeStats,
}

impl SoupBake {
    /// The fresh bake as `find_path` queries it.
    pub fn nav(&self) -> Option<Nav> {
        Nav::from_compact(&self.chf)
    }
}

/// `bakeSoup(positions, indices, { floor, anchor, anchors, agent })`. `floor` is the phantom ground's height.
/// None when the soup's grid is not finite or too large (`mesh::MAX_CELLS`).
pub fn bake_soup(
    positions: &[f64],
    indices: &[u32],
    floor: f64,
    anchor: [f64; 3],
    anchors: &[[f64; 3]],
    agent: Agent,
) -> Option<SoupBake> {
    let cols = triangles_to_colliders(positions, indices, agent.cs, agent.max_slope);
    let nav = build_nav(&cols, agent, &[], Some(Ground { at: f64::NEG_INFINITY, min: Some(floor) }))?;
    let cells = nav.nx * nav.nz;
    let mut chf = build_compact(&nav, agent);
    drop(nav);
    chf.ground = Some(Ground { at: floor, min: Some(floor) });
    let feet = land_anchors(&chf, &[anchor], ANCHOR_Y_TOLERANCE);
    let mut landed = if feet.is_empty() { vec![region_anchor(anchor)] } else { feet };
    landed.extend(land_anchors(&chf, anchors, ANCHOR_Y_TOLERANCE));
    build_regions(&mut chf, &RegionOpts { anchors: Some(landed), ..RegionOpts::default() });
    build_contours(&mut chf, None);
    build_poly_mesh(&mut chf, None, None);
    build_poly_mesh_detail(&mut chf, ColliderSet::new(cols.clone()));
    let polys = chf.mesh.as_ref().map_or(0, |m| m.polys.len());
    let stats = BakeStats { tris: indices.len() / 3, boxes: cols.len(), cs: agent.cs, cells, polys };
    Some(SoupBake { chf, cols, agent, stats })
}

/// `navClient.bakeHere`: the compact form, ready to ship or cache.
pub fn bake_here(input: &SoupInput, anchor: [f64; 3], anchors: &[[f64; 3]], agent: Agent) -> Option<(Baked, SoupBake)> {
    let r = bake_soup(&input.positions, &input.indices, input.min_y - 10.0, anchor, anchors, agent)?;
    Some((bake_nav_data(&r.chf)?, r))
}

/// `navClient.hydrateHere`: the shipped form over its boxes, with the phantom ground put back.
pub fn hydrate_here(baked: &Baked, cols: Vec<Collider>, input_min_y: f64) -> Option<Nav> {
    super::mesh::hydrate_baked_nav(baked, ColliderSet::new(cols), Some(input_min_y - 10.0))
}

/// `navPath(bake, from, to)`.
pub fn nav_path(nav: Option<&Nav>, from: [f64; 3], to: [f64; 3]) -> Option<Vec<[f64; 3]>> {
    nav.and_then(|n| find_path(n, from, to))
}

/// `NAV_BAKE_VERSION`.
pub const NAV_BAKE_VERSION: u32 = 4;
/// `DEGENERATE_MIN_TRIS`.
pub const DEGENERATE_MIN_TRIS: usize = 1000;
/// `DEGENERATE_MIN_POLYS`.
pub const DEGENERATE_MIN_POLYS: usize = 20;
/// `DEGENERATE_POLY_SHARE`.
pub const DEGENERATE_POLY_SHARE: f64 = 0.02;

/// The guard in `NavClient.bake`: a large soup that baked to almost no polys is not cached.
pub fn bake_is_degenerate(tris: usize, polys: usize) -> bool {
    tris >= DEGENERATE_MIN_TRIS
        && (polys < DEGENERATE_MIN_POLYS || (polys as f64) < tris as f64 * DEGENERATE_POLY_SHARE)
}

/// JS `String(number)`.
pub fn js_num_str(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    if (1e-6..1e21).contains(&a) {
        return format!("{v}");
    }
    let s = format!("{v:e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

/// JS `x.toFixed(2)`: the exact value rounded half up at the second place.
pub fn js_to_fixed2(v: f64) -> String {
    if !v.is_finite() || v.abs() >= 1e21 {
        return js_num_str(v);
    }
    // the exact expansion is long enough that rounding at its 40th place never reaches the third
    let s = format!("{:.40}", v.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(2)).map(|b| b - b'0').collect();
    if frac.as_bytes().get(2).is_some_and(|&d| d >= b'5') {
        let mut k = digits.len();
        loop {
            if k == 0 {
                digits.insert(0, 1);
                break;
            }
            k -= 1;
            if digits[k] == 9 {
                digits[k] = 0;
            } else {
                digits[k] += 1;
                break;
            }
        }
    }
    let text: String = digits.iter().map(|d| (b'0' + d) as char).collect();
    let (i, f) = text.split_at(text.len() - 2);
    // JS signs only x < 0, so -0 prints "0.00"
    format!("{}{i}.{f}", if v < 0.0 { "-" } else { "" })
}

fn radix36(mut v: u32) -> String {
    if v == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while v > 0 {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(v % 36) as usize]);
        v /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// `navCacheKey({ key, tris, minY, maxY, agent, anchor, anchors })`: the cache key, anchor cell and union hash
/// included so a bake from another entry is never a hit.
pub fn nav_cache_key(
    key: &str,
    tris: usize,
    min_y: f64,
    max_y: f64,
    agent: Agent,
    anchor: Option<[f64; 3]>,
    anchors: &[[f64; 3]],
) -> String {
    let cell = |p: &[f64; 3]| {
        format!(
            "{},{},{}",
            js_num_str(jsmath::floor(p[0] / agent.cs)),
            js_num_str(jsmath::floor(p[2] / agent.cs)),
            js_num_str(js_round(p[1]))
        )
    };
    let a = anchor.map_or(String::new(), |p| format!(":a{}", cell(&p)));
    let mut h: i32 = 0;
    for p in anchors {
        for c in cell(p).bytes() {
            h = h.wrapping_mul(31).wrapping_add(c as i32);
        }
    }
    let u = if anchors.is_empty() { String::new() } else { format!(":u{}.{}", anchors.len(), radix36(h as u32)) };
    format!(
        "nav:v{NAV_BAKE_VERSION}:{key}:{tris}:{}:{}:{}:{}:{}:{}:{}{a}{u}",
        js_to_fixed2(min_y),
        js_to_fixed2(max_y),
        js_num_str(agent.cs),
        js_num_str(agent.radius),
        js_num_str(agent.height),
        js_num_str(agent.max_step),
        js_num_str(agent.max_slope)
    )
}
