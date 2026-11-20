//! `src/systems/containers.js`: which furniture models are a private house's containers (DaggerfallInterior.cs).

/// A model id over 100 in this group is a house container.
pub const HOUSE_CONTAINER_GROUP: f64 = 418.0;
/// The offset the group list's indices count from.
pub const CONTAINER_GROUP_OFFSET: f64 = 41000.0;
/// The 13 model indices past the offset that are containers.
pub const HOUSE_CONTAINER_INDICES: [f64; 13] = [3., 4., 7., 8., 27., 32., 33., 34., 35., 37., 38., 50., 51.];

/// `isHouseContainerModel`.
pub fn is_house_container_model(model_id: f64) -> bool {
    (model_id / 100.0).floor() == HOUSE_CONTAINER_GROUP
        || HOUSE_CONTAINER_INDICES.contains(&(model_id - CONTAINER_GROUP_OFFSET))
}

/// `containerTextureRecord`: the model id's last two digits (JS `%`, so a negative id keeps its sign).
pub fn container_texture_record(model_id: f64) -> f64 {
    model_id % 100.0
}
