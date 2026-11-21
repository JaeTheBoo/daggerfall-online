//! src/world/groundAlign.js: DFU GameObjectHelper's two ground aligns (GameObjectHelper.cs AlignBillboardToGround and
//! AlignControllerToGround). The caller casts the ray down from 0.2 over the centre and hands in its distance (None
//! for no hit); a hit within `distance` sets the centre to the hit plus 0.52 of a height, a miss leaves it.

/// AlignBillboardToGround: the billboard's new centre height (`size_y` the size its caller hands in; distance 2).
pub fn align_billboard_to_ground(centre_y: f64, hit_dist: Option<f64>, size_y: f64, distance: f64) -> f64 {
    match hit_dist {
        Some(d) if d <= distance => centre_y + 0.2 - d + size_y * 0.52,
        _ => centre_y,
    }
}

/// AlignControllerToGround: the controller's new centre height (its capsule's height; distance 3).
pub fn align_controller_to_ground(centre_y: f64, hit_dist: Option<f64>, controller_height: f64, distance: f64) -> f64 {
    align_billboard_to_ground(centre_y, hit_dist, controller_height, distance)
}
