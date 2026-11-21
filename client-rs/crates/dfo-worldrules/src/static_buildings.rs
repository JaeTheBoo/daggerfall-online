//! src/world/staticBuildings.js: which town building a ray's hit point falls in (DaggerfallStaticBuildings.HasHit), the
//! test behind clicking a building's door or face. Each building's box is its mesh's size, inflated by 1.01 and laid
//! by the layout's matrix.

/// The scene's metres per Daggerfall unit (src/world/meshReader.js GLOBAL_SCALE).
pub const GLOBAL_SCALE: f64 = 0.025;

/// A building's local box: its size and centre (the centre half its height up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuildingBox {
    pub size: [f64; 3],
    pub centre: [f64; 3],
}

/// A world box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// The box off a mesh's size (Daggerfall units).
pub fn static_building_box(mesh_size: [f64; 3]) -> BuildingBox {
    let s = mesh_size;
    BuildingBox {
        size: [s[0] * GLOBAL_SCALE, s[1] * GLOBAL_SCALE, s[2] * GLOBAL_SCALE],
        centre: [0.0, (s[1] / 2.0) * GLOBAL_SCALE, 0.0],
    }
}

/// The world box of the 1.01-inflated box under `matrix` (column-major 4 x 4: its rotation and translation).
pub fn static_building_world_aabb(b: &BuildingBox, matrix: &[f64; 16]) -> Aabb {
    let h = [(b.size[0] * 1.01) / 2.0, (b.size[1] * 1.01) / 2.0, (b.size[2] * 1.01) / 2.0];
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for i in 0..8 {
        let l = [
            b.centre[0] + if i & 1 != 0 { h[0] } else { -h[0] },
            b.centre[1] + if i & 2 != 0 { h[1] } else { -h[1] },
            b.centre[2] + if i & 4 != 0 { h[2] } else { -h[2] },
        ];
        for r in 0..3 {
            let w = matrix[r] * l[0] + matrix[4 + r] * l[1] + matrix[8 + r] * l[2] + matrix[12 + r];
            if w < min[r] {
                min[r] = w;
            }
            if w > max[r] {
                max[r] = w;
            }
        }
    }
    Aabb { min, max }
}

/// The first building whose world box holds `point`, by index; list order decides, as DFU breaks on the first.
pub fn static_buildings_has_hit(boxes: &[Aabb], point: [f64; 3]) -> Option<usize> {
    boxes.iter().position(|b| (0..3).all(|k| point[k] >= b.min[k] && point[k] <= b.max[k]))
}
