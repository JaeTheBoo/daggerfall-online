//! src/world/groundAlign.js: GameObjectHelper's two ground aligns. The caller casts the ray down from 0.2 above the
//! centre and hands in its distance (`None` for no hit); these answer the new centre height.

/// AlignBillboardToGround: on a hit within `distance` (default 2), the hit plus 0.52 of the billboard's height.
pub fn align_billboard_to_ground(centre_y: f64, hit_dist: Option<f64>, size_y: f64, distance: f64) -> f64 {
    match hit_dist {
        Some(d) if d <= distance => centre_y + 0.2 - d + size_y * 0.52,
        _ => centre_y,
    }
}

/// AlignControllerToGround: on a hit within `distance` (default 3), the hit plus 0.52 of the controller's height.
pub fn align_controller_to_ground(centre_y: f64, hit_dist: Option<f64>, controller_height: f64, distance: f64) -> f64 {
    match hit_dist {
        Some(d) if d <= distance => centre_y + 0.2 - d + controller_height * 0.52,
        _ => centre_y,
    }
}
