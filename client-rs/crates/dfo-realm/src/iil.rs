//! Improved Interior Lighting (ShortBeard's mod, src/systems/improvedInteriorLighting.js): warm lights that flicker in
//! buildings and dungeons, fireplaces that light the room, and the player's torch in the mod's colour.
//!
//! The row's tier and whether the mod is attached come from the host (uiPrefs `moddedLighting`, the attached
//! .dfmod list through [`crate::vanilla::is_iil_mod`]); the classic-look shadow lane it asks for is the renderer's.

/// The mod's record.
pub const IIL_GUID: &str = "55d7c31a-c571-45ea-bb72-fb5aa359e106";
pub const IIL_TITLE: &str = "Improved Interior Lighting";
pub const IIL_VERSION: &str = "1.0.5";
pub const IIL_AUTHOR: &str = "ShortBeard";

/// The two fireplace models ImproveFireplaces.cs looks for by mesh id.
pub const IIL_FIREPLACE_MODELS: [u32; 2] = [41116, 41117];
/// ImproveDungeonLighting.LIGHT_OBJECT_ARCHIVE.
pub const IIL_LIGHT_ARCHIVE: u32 = 210;
const LIGHT_RANGE: f64 = 10.0;
const FIREPLACE_RANGE: f64 = 15.0;
/// LightFlicker's MaxReduction, MaxIncrease and RateDamping for a room's light and a fire's.
pub const FLICKER_ROOM: [f64; 3] = [1.5, 2.5, 0.0];
pub const FLICKER_FIRE: [f64; 3] = [3.0, 4.5, 0.02];
const WARM: [u8; 3] = [255, 147, 41];

/// The mod's settings (its defaults are `Default`).
#[derive(Clone, Debug, PartialEq)]
pub struct IilSettings {
    pub interiors_enabled: bool,
    pub interior_color: [u8; 3],
    pub interior_intensity: f64,
    pub interior_flicker: bool,
    pub interior_flicker_strength: f64,
    pub dungeons_enabled: bool,
    pub dungeon_color: [u8; 3],
    pub dungeon_intensity: f64,
    pub dungeon_flicker: bool,
    pub dungeon_flicker_strength: f64,
    pub fireplaces_in_interiors: bool,
    pub fireplace_color: [u8; 3],
    pub fireplace_intensity: f64,
    pub fireplace_flicker: bool,
    pub fireplace_flicker_strength: f64,
    pub torch_changed: bool,
    pub torch_color: [u8; 3],
}

impl Default for IilSettings {
    fn default() -> Self {
        Self {
            interiors_enabled: true,
            interior_color: WARM,
            interior_intensity: 0.5,
            interior_flicker: true,
            interior_flicker_strength: 0.5,
            dungeons_enabled: true,
            dungeon_color: WARM,
            dungeon_intensity: 0.5,
            dungeon_flicker: true,
            dungeon_flicker_strength: 1.5,
            fireplaces_in_interiors: true,
            fireplace_color: WARM,
            fireplace_intensity: 1.0,
            fireplace_flicker: true,
            fireplace_flicker_strength: 1.0,
            torch_changed: true,
            torch_color: WARM,
        }
    }
}

fn rgb(c: [u8; 3]) -> [f64; 3] {
    c.map(|v| v as f64 / 255.0)
}

/// The row's tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IilTier {
    Off,
    On,
    Shadows,
}

/// `iilTier`: the `moddedLighting` pref (`false` or "off" is off, "shadows" with shadows, anything else on).
pub fn iil_tier(pref: Option<&serde_json::Value>) -> IilTier {
    match pref {
        Some(serde_json::Value::Bool(false)) => IilTier::Off,
        Some(serde_json::Value::String(s)) if s == "off" => IilTier::Off,
        Some(serde_json::Value::String(s)) if s == "shadows" => IilTier::Shadows,
        _ => IilTier::On,
    }
}

/// `iilActive`: the mod's lights apply - attached and on, where Enhanced Lighting's lane is not drawing (unless
/// `?iil=shadows` puts them on it).
pub fn iil_active(tier: IilTier, attached: bool, lighting_lane: bool, on_lane: bool) -> bool {
    tier != IilTier::Off && attached && (!lighting_lane || on_lane)
}

/// `iilSyncLane`'s want: the classic-look shadow lane, inside, at "With shadows", the mod attached.
pub fn iil_wants_shadow_lane(inside: bool, tier: IilTier, attached: bool) -> bool {
    inside && tier == IilTier::Shadows && attached
}

/// One light's flicker state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flicker {
    pub intensity: f64,
    pub wait: f64,
}

/// `stepFlicker` (LightFlicker.DoFlicker): every `rate` seconds the intensity moves toward a random target in
/// [base - reduction, base + increase] by strength x dt (clamped to 0..1); it never goes below zero.
pub fn step_flicker(
    st: &mut Flicker,
    base: f64,
    f: [f64; 3],
    strength: f64,
    dt: f64,
    roll: impl FnOnce() -> f64,
) -> f64 {
    let [max_reduction, max_increase, rate] = f;
    st.wait -= dt;
    if st.wait > 0.0 {
        return st.intensity;
    }
    st.wait = rate;
    let target = base - max_reduction + roll() * (max_reduction + max_increase);
    let t = (strength * dt).clamp(0.0, 1.0);
    st.intensity = (st.intensity + (target - st.intensity) * t).max(0.0);
    st.intensity
}

/// One of the mod's lights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IilLight {
    pub at: [f64; 3],
    pub range: f64,
    pub rgb: [f64; 3],
    pub base: f64,
    pub flicker: Option<[f64; 3]>,
    pub strength: f64,
}

/// A set of the mod's lights and their flicker, advanced once a frame (`advance`).
#[derive(Clone, Debug, PartialEq)]
pub struct IilLights {
    pub lights: Vec<IilLight>,
    pub state: Vec<Flicker>,
    /// "Interiors" or "Dungeons".
    pub section: &'static str,
}

impl IilLights {
    fn new(lights: Vec<IilLight>, section: &'static str) -> Self {
        let state = lights.iter().map(|l| Flicker { intensity: l.base, wait: 0.0 }).collect();
        Self { lights, state, section }
    }

    /// One frame: `dt` seconds (held to 0..0.25, so a paused window does not arrive with seconds of lerp).
    pub fn advance(&mut self, dt: f64, mut roll: impl FnMut() -> f64) {
        let dt = dt.clamp(0.0, 0.25);
        for (l, st) in self.lights.iter().zip(self.state.iter_mut()) {
            match l.flicker {
                Some(f) => {
                    step_flicker(st, l.base, f, l.strength, dt, &mut roll);
                }
                None => st.intensity = l.base,
            }
        }
    }

    /// A light's colour now: its colour times its intensity.
    pub fn color_of(&self, i: usize) -> [f64; 3] {
        let k = self.state.get(i).map_or(0.0, |s| s.intensity);
        self.lights[i].rgb.map(|c| c * k)
    }
}

/// ImproveInteriorLighting + ImproveFireplaces: a building's lights - its own and its fireplaces'; none when the
/// Interiors section is off.
pub fn iil_interior_lights(rooms: &[[f64; 3]], fireplaces: &[[f64; 3]], s: &IilSettings) -> Option<IilLights> {
    if !s.interiors_enabled {
        return None;
    }
    let room = rooms.iter().map(|&at| IilLight {
        at,
        range: LIGHT_RANGE,
        rgb: rgb(s.interior_color),
        base: s.interior_intensity,
        flicker: s.interior_flicker.then_some(FLICKER_ROOM),
        strength: s.interior_flicker_strength,
    });
    let fires = if s.fireplaces_in_interiors { fireplaces } else { &[] };
    let fire = fires.iter().map(|&at| IilLight {
        at,
        range: FIREPLACE_RANGE,
        rgb: rgb(s.fireplace_color),
        base: s.fireplace_intensity,
        flicker: s.fireplace_flicker.then_some(FLICKER_FIRE),
        strength: s.fireplace_flicker_strength,
    });
    Some(IilLights::new(room.chain(fire).collect(), "Interiors"))
}

/// ImproveDungeonLighting: a light on every archive-210 billboard's centre; none when the Dungeons section is off.
pub fn iil_dungeon_lights(flats: &[[f64; 3]], s: &IilSettings) -> Option<IilLights> {
    if !s.dungeons_enabled {
        return None;
    }
    let lights = flats
        .iter()
        .map(|&at| IilLight {
            at,
            range: LIGHT_RANGE,
            rgb: rgb(s.dungeon_color),
            base: s.dungeon_intensity,
            flicker: s.dungeon_flicker.then_some(FLICKER_ROOM),
            strength: s.dungeon_flicker_strength,
        })
        .collect();
    Some(IilLights::new(lights, "Dungeons"))
}

/// ImprovePlayerTorch: the torch's colour under the mod (its range and place unchanged), or none to keep its own.
pub fn iil_torch_color(s: &IilSettings) -> Option<[f64; 3]> {
    s.torch_changed.then(|| rgb(s.torch_color))
}
