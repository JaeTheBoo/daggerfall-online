//! Better Ambience's view side, ported from `src/systems/betterAmbience.js`: EZ Camera Shake (CameraShakeInstance,
//! CameraShaker, DamageShaker.RemoveHealth), the shake folded into the view matrix, and Foggy Dungeons' fog and
//! ambient seeded by a dungeon's name. The sound side is dfo-audio's `better_ambience`.

use dfo_render::camera::{multiply, Mat4};
use dfo_render::NetRandom;
use dfo_terrain::sampler::perlin_noise;

/// One shake (CameraShakeInstance.cs).
#[derive(Clone, Debug, PartialEq)]
pub struct CameraShakeInstance {
    pub magnitude: f64,
    pub roughness: f64,
    pub position_influence: [f64; 3],
    pub rotation_influence: [f64; 3],
    pub delete_on_inactive: bool,
    pub rough_mod: f64,
    pub magn_mod: f64,
    fade_out_duration: f64,
    fade_in_duration: f64,
    sustain: bool,
    current_fade_time: f64,
    pub tick: f64,
}

impl CameraShakeInstance {
    /// `fade` (fadeInTime, fadeOutTime), or None for a sustained shake. `r` draws Random.Range(-100, 100).
    pub fn new(magnitude: f64, roughness: f64, fade: Option<(f64, f64)>, r: &mut dyn FnMut() -> f64) -> Self {
        let (sustain, cur, fin, fout) = match fade {
            None => (true, 0.0, 0.0, 0.0),
            Some((i, o)) if i > 0.0 => (true, 0.0, i, o),
            Some((i, o)) => (false, 1.0, i, o),
        };
        Self {
            magnitude,
            roughness,
            position_influence: [0.0; 3],
            rotation_influence: [0.0; 3],
            delete_on_inactive: true,
            rough_mod: 1.0,
            magn_mod: 1.0,
            fade_out_duration: fout,
            fade_in_duration: fin,
            sustain,
            current_fade_time: cur,
            tick: -100.0 + (r() * 200.0).floor(),
        }
    }
    /// UpdateShake.
    pub fn update_shake(&mut self, dt: f64) -> [f64; 3] {
        let amt = [
            perlin_noise(self.tick, 0.0) - 0.5,
            perlin_noise(0.0, self.tick) - 0.5,
            perlin_noise(self.tick, self.tick) - 0.5,
        ];
        if self.fade_in_duration > 0.0 && self.sustain {
            if self.current_fade_time < 1.0 {
                self.current_fade_time += dt / self.fade_in_duration;
            } else if self.fade_out_duration > 0.0 {
                self.sustain = false;
            }
        }
        if !self.sustain {
            self.current_fade_time -= dt / self.fade_out_duration;
        }
        if self.sustain {
            self.tick += dt * self.roughness * self.rough_mod;
        } else {
            self.tick += dt * self.roughness * self.rough_mod * self.current_fade_time;
        }
        let k = self.magnitude * self.magn_mod * self.current_fade_time;
        [amt[0] * k, amt[1] * k, amt[2] * k]
    }
    pub fn start_fade_out(&mut self, t: f64) {
        if t == 0.0 {
            self.current_fade_time = 0.0;
        }
        self.fade_out_duration = t;
        self.fade_in_duration = 0.0;
        self.sustain = false;
    }
    pub fn start_fade_in(&mut self, t: f64) {
        if t == 0.0 {
            self.current_fade_time = 1.0;
        }
        self.fade_in_duration = t;
        self.fade_out_duration = 0.0;
        self.sustain = true;
    }
    pub fn is_shaking(&self) -> bool {
        self.current_fade_time > 0.0 || self.sustain
    }
    pub fn is_fading_out(&self) -> bool {
        !self.sustain && self.current_fade_time > 0.0
    }
    pub fn is_fading_in(&self) -> bool {
        self.current_fade_time < 1.0 && self.sustain && self.fade_in_duration > 0.0
    }
    /// 0 fading in, 1 fading out, 2 shaking, 3 inactive.
    pub fn current_state(&self) -> u8 {
        if self.is_fading_in() {
            0
        } else if self.is_fading_out() {
            1
        } else if self.is_shaking() {
            2
        } else {
            3
        }
    }
}

pub const DEFAULT_POS_INFLUENCE: [f64; 3] = [0.15, 0.15, 0.15];
pub const DEFAULT_ROT_INFLUENCE: [f64; 3] = [1.0, 1.0, 1.0];

/// CameraShaker: the shakes summed into a local offset and a local euler (degrees).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraShaker {
    pub instances: Vec<CameraShakeInstance>,
    pub pos_add_shake: [f64; 3],
    pub rot_add_shake: [f64; 3],
}

impl CameraShaker {
    /// Update: as EZ Camera Shake, UpdateShake runs twice per shake per frame (position, then rotation).
    pub fn update(&mut self, dt: f64) {
        let mut pos = [0.0; 3];
        let mut rot = [0.0; 3];
        self.instances.retain(|c| !(c.current_state() == 3 && c.delete_on_inactive));
        for c in &mut self.instances {
            if c.current_state() == 3 {
                continue;
            }
            let p = c.update_shake(dt);
            let r = c.update_shake(dt);
            for i in 0..3 {
                pos[i] += p[i] * c.position_influence[i];
                rot[i] += r[i] * c.rotation_influence[i];
            }
        }
        self.pos_add_shake = pos;
        self.rot_add_shake = rot;
    }
    /// ShakeOnce.
    pub fn shake_once(
        &mut self,
        magnitude: f64,
        roughness: f64,
        fade_in: f64,
        fade_out: f64,
        r: &mut dyn FnMut() -> f64,
    ) {
        if magnitude == 0.0 {
            return;
        }
        let mut s = CameraShakeInstance::new(magnitude, roughness, Some((fade_in, fade_out)), r);
        s.position_influence = DEFAULT_POS_INFLUENCE;
        s.rotation_influence = DEFAULT_ROT_INFLUENCE;
        self.instances.push(s);
    }
    pub fn active(&self) -> bool {
        !self.instances.is_empty()
    }
}

/// Better Ambience's Camera Shake settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShakeSettings {
    pub add: f64,
    pub multiplier: f64,
    pub max: f64,
    pub roughness: f64,
    pub fade_in: f64,
    pub fade_out: f64,
}

impl Default for ShakeSettings {
    fn default() -> Self {
        Self { add: 0.0, multiplier: 10.0, max: 10.0, roughness: 10.0, fade_in: 0.3, fade_out: 0.5 }
    }
}

/// DamageShaker.RemoveHealth.
pub fn damage_shake(
    shaker: &mut CameraShaker,
    s: &ShakeSettings,
    amount: f64,
    max_health: f64,
    r: &mut dyn FnMut() -> f64,
) {
    // NaN health shakes nothing, as the JS's `!(maxHealth > 0)`.
    if max_health.is_nan() || max_health <= 0.0 {
        return;
    }
    let k = (s.add + s.multiplier * amount / max_health).min(s.max).max(0.0);
    shaker.shake_once(k, s.roughness, s.fade_in, s.fade_out, r);
}

/// src/world/mat4.js trs (R = Ry * Rx * Rz, then the translation), column-major f32.
fn trs(t: [f64; 3], deg: [f64; 3]) -> Mat4 {
    let d = std::f64::consts::PI / 180.0;
    let (sx, cx) = (deg[0] * d).sin_cos();
    let (sy, cy) = (deg[1] * d).sin_cos();
    let (sz, cz) = (deg[2] * d).sin_cos();
    let r00 = cy * cz + sy * sx * sz;
    let r01 = -cy * sz + sy * sx * cz;
    let r02 = sy * cx;
    let r10 = cx * sz;
    let r11 = cx * cz;
    let r12 = -sx;
    let r20 = -sy * cz + cy * sx * sz;
    let r21 = sy * sz + cy * sx * cz;
    let r22 = cy * cx;
    [r00, r10, r20, 0.0, r01, r11, r21, 0.0, r02, r12, r22, 0.0, t[0], t[1], t[2], 1.0].map(|v| v as f32)
}

/// The inverse of a rigid 4x4: [R | t]^-1 = [R^T | -R^T t].
pub fn rigid_inverse(m: &Mat4) -> Mat4 {
    let mut r = [0f32; 16];
    r[0] = m[0];
    r[1] = m[4];
    r[2] = m[8];
    r[4] = m[1];
    r[5] = m[5];
    r[6] = m[9];
    r[8] = m[2];
    r[9] = m[6];
    r[10] = m[10];
    r[12] = -(r[0] * m[12] + r[4] * m[13] + r[8] * m[14]);
    r[13] = -(r[1] * m[12] + r[5] * m[13] + r[9] * m[14]);
    r[14] = -(r[2] * m[12] + r[6] * m[13] + r[10] * m[14]);
    r[15] = 1.0;
    r
}

/// shakeView: the shaker is the camera's parent, so its local offset and euler fold into the view (Unity's +z is
/// forward, the view's -z).
pub fn shake_view(view: &Mat4, pos: [f64; 3], rot_deg: [f64; 3]) -> Mat4 {
    if pos == [0.0; 3] && rot_deg == [0.0; 3] {
        return *view;
    }
    multiply(&rigid_inverse(&trs([pos[0], pos[1], -pos[2]], rot_deg)), view)
}

/// string.GetHashCode as Mono computes it (src/formats/netRuntime.js stringHash), over UTF-16 units.
pub fn string_hash(s: &str) -> i32 {
    s.encode_utf16().fold(0i32, |h, c| (h << 5).wrapping_sub(h).wrapping_add(c as i32))
}

/// Foggy Dungeons' settings (Dungeon Fog and Dungeon Lighting).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogSettings {
    pub enable_fog: bool,
    pub max_fog_distance: f64,
    pub min_fog_distance: f64,
    pub max_fog_start: f64,
    pub min_fog_start: f64,
    pub enable_ambient_lighting: bool,
    pub dungeon_darkness: f64,
    pub ambient_lerp: f64,
}

impl Default for FogSettings {
    fn default() -> Self {
        Self {
            enable_fog: true,
            max_fog_distance: 100.0,
            min_fog_distance: 80.0,
            max_fog_start: 10.0,
            min_fog_start: 0.0,
            enable_ambient_lighting: true,
            dungeon_darkness: 1.0,
            ambient_lerp: 0.2,
        }
    }
}

/// A dungeon's linear fog.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DungeonFog {
    pub start: f64,
    pub end: f64,
    pub color: [f64; 3],
}

/// The trilight ambient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trilight {
    pub sky: [f64; 3],
    pub equator: [f64; 3],
    pub ground: [f64; 3],
}

/// DaggerfallDungeon's GameObject name, the fog's seed.
pub fn dungeon_game_object_name(region: &str, name: &str) -> String {
    format!("DaggerfallDungeon [Region={region}, Name={name}]")
}

/// EnableDungeonFog: the fog colour, the fog and the ambient, seeded by the dungeon's GameObject name.
pub fn dungeon_fog_for(name: &str, s: &FogSettings) -> ([f64; 3], Option<DungeonFog>, Option<Trilight>) {
    let mut rnd = NetRandom::new(string_hash(name));
    let c = [rnd.next_double(), rnd.next_double(), rnd.next_double()];
    let k = s.dungeon_darkness;
    let scale = |a: [f64; 3]| a.map(|v| v * k);
    let fog = s.enable_fog.then(|| {
        let start = rnd.next_double() * (s.max_fog_start - s.min_fog_start) + s.min_fog_start;
        let end = rnd.next_double() * (s.max_fog_distance - s.min_fog_distance) + s.min_fog_distance + start;
        DungeonFog { start, end, color: scale(c) }
    });
    let mix = |g: f64| {
        scale([g + s.ambient_lerp * (c[0] - g), g + s.ambient_lerp * (c[1] - g), g + s.ambient_lerp * (c[2] - g)])
    };
    let ambient =
        s.enable_ambient_lighting.then(|| Trilight { sky: mix(0.433), equator: mix(0.396), ground: mix(0.254) });
    (c, fog, ambient)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_monos() {
        assert_eq!(string_hash(""), 0);
        assert_eq!(string_hash("a"), 97);
        assert_eq!(string_hash("ab"), 97 * 31 + 98);
    }

    #[test]
    fn a_shake_fades_out_and_is_dropped() {
        let mut sh = CameraShaker::default();
        let mut r = || 0.5;
        damage_shake(&mut sh, &ShakeSettings::default(), 50.0, 100.0, &mut r);
        assert!(sh.active());
        for _ in 0..200 {
            sh.update(1.0 / 60.0);
        }
        sh.update(1.0 / 60.0);
        assert!(!sh.active());
    }
}
