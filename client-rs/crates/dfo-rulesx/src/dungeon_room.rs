//! A dungeon room's layout word (`src/world/smallerDungeons.js` builtDungeonSize, dungeonRoomSize): the size the dungeon
//! was built at and the curated block it took, as `medium+2`. The room's name reads it, so two layouts never share a
//! room. The build itself (which blocks, the curated slot) is dfo-scene `dungeon::plan_dungeon`'s.

/// `builtDungeonSize`: `medium` when the location was built medium (`dungeon.medium === true`), `small` when built
/// smaller (`dungeon.smaller === true`), else `full`.
pub fn built_dungeon_size(medium: bool, smaller: bool) -> &'static str {
    if medium {
        "medium"
    } else if smaller {
        "small"
    } else {
        "full"
    }
}

/// `dungeonRoomSize`: the built size, with `+n` when the location took curated block `n` (an integer above 0).
pub fn dungeon_room_size(medium: bool, smaller: bool, curated: Option<f64>) -> String {
    let s = built_dungeon_size(medium, smaller);
    match curated {
        Some(n) if n.is_finite() && n.fract() == 0.0 && n > 0.0 => format!("{s}+{}", dfo_js::num_str(n)),
        _ => s.to_string(),
    }
}
