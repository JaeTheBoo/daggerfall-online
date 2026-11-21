//! src/scenes/hostCombat.js, EnemySounds through the host's devices: the probe that dampens a foe's voice behind a
//! wall (`enemySoundOccluded`), one foe's attract clock and its play (`tickEnemySound`), and the foes' one play seam
//! (`playEnemyClip`: a metre above the feet, linear to the attract radius by the player's hearing, at Monster Volume).
//!
//! The clock and the clips are dfo-actors' (`enemy::sounds::EnemySoundSource`). The Audio tab's Monster Volume and
//! Companion Idle Volume (`monsterVolume()`, `companionVolume()`) are the host's [`Volumes`].

use dfo_actors::enemy::sounds::{attract_step, EnemySoundSource, Sound, ATTRACT_RADIUS};
use dfo_motor::jsmath;

use crate::Play3d;

/// The collider's ray (`collider.raycast(origin, dir, maxDistance)`): the first hit's distance, a non-finite
/// number for none.
pub type Raycast<'a> = &'a mut dyn FnMut([f64; 3], [f64; 3], f64) -> f64;

/// `enemySoundOccluded(collider, feet, playerFeet)` (SetVolumeScale's probe): something stands between the foe's feet
/// and the player's. No collider or no player: clear.
pub fn enemy_sound_occluded<F: FnMut([f64; 3], [f64; 3], f64) -> f64 + ?Sized>(
    raycast: Option<&mut F>,
    feet: [f64; 3],
    player_feet: Option<[f64; 3]>,
) -> bool {
    let (Some(ray), Some(p)) = (raycast, player_feet) else { return false };
    let (dx, dy, dz) = (p[0] - feet[0], p[1] - feet[1], p[2] - feet[2]);
    let d = jsmath::hypot3(dx, dy, dz);
    if !(d > 1e-6) {
        return false;
    }
    let hit = ray(feet, [dx / d, dy / d, dz / d], d);
    hit.is_finite() && hit < d - 1e-3
}

/// The Audio tab's two volumes, each 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volumes {
    pub monster: f64,
    pub companion: f64,
}

impl Default for Volumes {
    fn default() -> Self {
        Volumes { monster: 1.0, companion: 1.0 }
    }
}

/// `playEnemyClip(audio, out, feet, hearing, scale)`: a foe's clip a metre above its feet, linear to the attract
/// radius by `hearing` (acuteHearingMultiplier), at Monster Volume times `scale`. A muted scale plays nothing.
pub fn play_enemy_clip(out: Option<Sound>, feet: [f64; 3], hearing: f64, scale: f64, vol: Volumes) -> Option<Play3d> {
    let out = out?;
    if !(scale > 0.0) {
        return None;
    }
    Some(Play3d {
        clip: out.clip,
        at: [feet[0], feet[1] + 1.0, feet[2]],
        volume: out.volume * vol.monster * scale,
        max_distance: ATTRACT_RADIUS * hearing,
        linear: true,
        pitch: None,
    })
}

/// `tickEnemySound(source, feet, playerFeet, dt, { collider, hearing, companion })` (EnemySounds FixedUpdate): one
/// foe's attract clock stepped (a monster's at 40%, a companion's own), and what it played. With no player yet the
/// clock still steps, out of reach. A companion's call plays at its own volume.
#[allow(clippy::too_many_arguments)]
pub fn tick_enemy_sound<R: FnMut() -> f64>(
    source: &mut EnemySoundSource<R>,
    feet: [f64; 3],
    player_feet: Option<[f64; 3]>,
    dt: f64,
    hearing: f64,
    companion: bool,
    vol: Volumes,
    mut raycast: Option<Raycast>,
) -> (Option<Sound>, Option<Play3d>) {
    let p = player_feet.unwrap_or([0.0; 3]);
    let dist = if player_feet.is_some() {
        jsmath::hypot3(p[0] - feet[0], p[1] - feet[1], p[2] - feet[2])
    } else {
        f64::INFINITY
    };
    let step = attract_step(Some(source.mobile_type), dt, companion);
    let mut occluded = || enemy_sound_occluded(raycast.as_deref_mut(), feet, player_feet);
    let out = source.tick(step, dist, &mut occluded, companion);
    let play = play_enemy_clip(out, feet, hearing, if companion { vol.companion } else { 1.0 }, vol);
    (out, play)
}
