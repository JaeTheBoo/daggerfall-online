//! The light of the modes the world steps into: src/scenes/worldModes.js's interior arm (a building) and its
//! dungeon arm, with src/world/interior/interiorLights.js (the room's ambient, DFU's PlayerAmbientLight). The room's
//! lamps themselves (collectInteriorLights, the per-record colours) are dfo-scene's `interior_lights`; the dungeon's
//! block lights and ambient are dfo-render's `lights` module. Each mode clears to black (src/render/renderer.js INTERIOR_CLEAR,
//! DFU's CameraClearManager) and draws no sky.
//!
//! Not ported: the special places' own light (the Oblivion court, the Hour's realm, the Spire halls, the arena
//! floor), the underwater fog, the Improved Interior Lighting mod and the Enhanced Lighting lane.

use crate::clock::{is_night, WindowStyle};
use dfo_render::lights::{dungeon_lighting, nearest_lights};
use dfo_render::renderer::MAX_POINT_LIGHTS;
use dfo_render::{Fog, Lighting, PointLight};

/// The fixed oblique light a room or a dungeon is drawn with (no sun indoors), normalised.
pub fn interior_light_dir() -> [f32; 3] {
    let d = [0.45f32, 0.8, 0.35];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    d.map(|v| v / l)
}

/// PlayerAmbientLight's InteriorAmbientLight and its night variant.
pub const INTERIOR_AMBIENT: [f32; 3] = [0.18, 0.18, 0.18];
pub const INTERIOR_NIGHT_AMBIENT: [f32; 3] = [0.2, 0.18, 0.2];
/// The ambient-only levels DFU lights a room by when no lamp hangs in it.
pub const INTERIOR_AMBIENT_ONLY: [f32; 3] = [0.8, 0.8, 0.8];
pub const INTERIOR_NIGHT_AMBIENT_ONLY: [f32; 3] = [0.5, 0.5, 0.5];
/// The interior arm's fog: exp at this density, black.
pub const INTERIOR_FOG_DENSITY: f32 = 0.001;
/// src/render/renderer.js INTERIOR_CLEAR: what an inside frame clears to (`Renderer::set_inside`).
pub const INSIDE_CLEAR: [f32; 3] = [0.0; 3];

/// roomAmbient: the clock's ambient for a room built with a lamp, the ambient-only level for one built without.
/// `room_has_lamps` is the lamps the room was built with, never the live list (a candle set down changes nothing).
pub fn room_ambient(night: bool, room_has_lamps: bool) -> [f32; 3] {
    match (room_has_lamps, night) {
        (true, false) => INTERIOR_AMBIENT,
        (true, true) => INTERIOR_NIGHT_AMBIENT,
        (false, false) => INTERIOR_AMBIENT_ONLY,
        (false, true) => INTERIOR_NIGHT_AMBIENT_ONLY,
    }
}

/// What an inside frame hands the renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct InsideLook {
    pub lighting: Lighting,
    /// For `Renderer::set_inside`.
    pub clear: [f32; 3],
    /// The window glass's emission: a building's meshes are laid out with the Disabled style (black); a dungeon's
    /// window records keep the Day colour a window material is born with.
    pub window_emission: [f32; 3],
    /// withPlayerLights' carried mask (`Renderer::set_carried`): one bit a light, set for those the player holds.
    pub carried: u16,
}

/// The mask light by light, as withPlayerLights sets it from each record's own `carried`.
fn carried_mask(carried: impl IntoIterator<Item = bool>) -> u16 {
    carried.into_iter().take(MAX_POINT_LIGHTS).enumerate().fold(0, |m, (i, c)| m | ((c as u16) << i))
}

/// The interior arm: `minute` the sky's clock, the room's lamps (each light's colour already its colour x
/// intensity, dfo-scene's `interior_light_properties`), and the player's frame lights (candle, torch, then dropped
/// torches and fires), each with whether the player carries it, first, in their own colours (white for the candle
/// and torch). The lamps nearest `cam_pos` fill the rest of the sixteen.
pub fn interior_look(
    minute: f64,
    room_has_lamps: bool,
    room_lights: &[PointLight],
    cam_pos: [f32; 3],
    player_lights: &[(PointLight, bool)],
) -> InsideLook {
    let ambient = room_ambient(is_night(minute), room_has_lamps);
    let mut points: Vec<PointLight> = player_lights.iter().map(|l| l.0).collect();
    points.extend(nearest_lights(room_lights, cam_pos, MAX_POINT_LIGHTS, 0.0));
    points.truncate(MAX_POINT_LIGHTS);
    InsideLook {
        lighting: Lighting {
            light_dir: interior_light_dir(),
            sun_scale: 0.0,
            ambient,
            fog: Fog::Exp { density: INTERIOR_FOG_DENSITY },
            fog_color: [0.0; 3],
            points,
            flat_tint: ambient,
            flat_sun: [0.0; 3],
            ..Lighting::default()
        },
        clear: INSIDE_CLEAR,
        window_emission: [0.0; 3],
        carried: carried_mask(player_lights.iter().map(|l| l.1)),
    }
}

/// The dungeon arm: dfo-render's `dungeon_lighting` (block lights by the XZ range, the dungeon lights' colour), with
/// the Light effect's candle (carried) kept white as MagicCandle.prefab is, and the fixed oblique light direction.
/// `player_lights` as `interior_look`'s.
pub fn dungeon_look(
    ambient: [f32; 3],
    block_lights: &[PointLight],
    cam_pos: [f32; 3],
    candle: Option<PointLight>,
    player_lights: &[(PointLight, bool)],
) -> InsideLook {
    let mine: Vec<PointLight> = candle.iter().copied().chain(player_lights.iter().map(|l| l.0)).collect();
    let mut lighting = dungeon_lighting(ambient, block_lights, cam_pos, &mine);
    if candle.is_some() {
        lighting.points[0].color = [1.0; 3];
    }
    lighting.light_dir = interior_light_dir();
    InsideLook {
        lighting,
        clear: INSIDE_CLEAR,
        window_emission: WindowStyle::Day.emission().map(|c| c as f32),
        carried: carried_mask(candle.iter().map(|_| true).chain(player_lights.iter().map(|l| l.1))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_render::lights::DUNGEON_LIGHT_INTENSITY;

    fn lamp(x: f32, color: [f32; 3]) -> PointLight {
        PointLight { pos: [x, 1.0, 0.0], range: 5.0, color }
    }

    // Values restated from src/world/interior/interiorLights.js and src/scenes/worldModes.js by hand (the module imports in Node, but its numbers
    // are constants).
    #[test]
    fn the_players_own_lights_are_the_carried_ones() {
        assert_eq!(carried_mask([]), 0);
        assert_eq!(carried_mask([true, false, true]), 0b101);
        assert_eq!(carried_mask([true; 20]), u16::MAX);
        let me = lamp(0.0, [1.0; 3]);
        let dropped = lamp(1.0, [1.0; 3]);
        let room = [lamp(2.0, [0.5; 3])];
        assert_eq!(interior_look(720.0, true, &room, [0.0; 3], &[(me, true), (dropped, false)]).carried, 1);
        assert_eq!(dungeon_look([0.1; 3], &[], [0.0; 3], Some(me), &[(me, true), (dropped, false)]).carried, 0b011);
    }

    #[test]
    fn a_room_without_lamps_is_lit_at_the_ambient_only_level() {
        assert_eq!(room_ambient(false, true), [0.18; 3]);
        assert_eq!(room_ambient(true, true), [0.2, 0.18, 0.2]);
        assert_eq!(room_ambient(false, false), [0.8; 3]);
        assert_eq!(room_ambient(true, false), [0.5; 3]);
    }

    #[test]
    fn a_room_at_night_puts_the_players_lights_first_and_keeps_the_lamps_colours() {
        let lamps: Vec<PointLight> = (0..20).map(|i| lamp(i as f32, [0.9, 0.8, 0.5])).collect();
        let torch = PointLight { pos: [0.0, 1.2, 0.0], range: 14.0, color: [1.0; 3] };
        let l = interior_look(23.0 * 60.0, true, &lamps, [0.0; 3], &[(torch, true)]);
        assert_eq!(l.lighting.ambient, INTERIOR_NIGHT_AMBIENT);
        assert_eq!(l.lighting.points.len(), MAX_POINT_LIGHTS);
        assert_eq!(l.lighting.points[0], torch);
        assert_eq!(l.lighting.points[1].pos[0], 0.0, "then the nearest lamp");
        assert_eq!(l.lighting.points[1].color, [0.9, 0.8, 0.5]);
        assert_eq!(l.lighting.fog, Fog::Exp { density: 0.001 });
        assert_eq!((l.clear, l.window_emission), ([0.0; 3], [0.0; 3]));
        let d = l.lighting.light_dir;
        assert!(((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_dungeon_keeps_the_candle_white_and_the_rest_in_the_dungeon_colour() {
        let candle = PointLight { pos: [0.0, 1.0, 1.4], range: 15.0, color: [0.3; 3] };
        let torch = PointLight { pos: [0.0, 1.2, 0.0], range: 14.0, color: [1.0; 3] };
        let l = dungeon_look([0.12; 3], &[lamp(2.0, [1.0; 3])], [0.0; 3], Some(candle), &[(torch, true)]);
        assert_eq!(l.lighting.points[0].color, [1.0; 3]);
        assert_eq!(l.lighting.points[1].color, [DUNGEON_LIGHT_INTENSITY; 3]);
        assert_eq!(l.lighting.points.len(), 3);
        assert_eq!(l.window_emission, WindowStyle::Day.emission().map(|c| c as f32));
    }
}
