//! The picture the classic first-person weapon shows this frame: the machine's state and frame through dfo-render's
//! placement (src/combat/fpsWeapon.js drawFpsWeapon), hidden while sheathed (FPSWeapon.ShowWeapon).
use dfo_render::fp_weapon::{weapon_record, weapon_sprite, ScreenSprite};

use crate::kind::Kind;
use crate::machine::Machine;

/// The art loaded for a weapon: each CIF record's size and frame count (loadFpsWeaponArt's `records`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArtShape {
    pub records: Vec<([f32; 2], u16)>,
}

/// How the weapon is drawn this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewOpts {
    /// Controls/Handedness: the left-handed mirror.
    pub flip: bool,
    /// The large HUD's weapon offset in pixels.
    pub offset_height: f32,
    /// FPSWeapon.Tint: the room's light on the sprite; white when None.
    pub tint: Option<[f32; 3]>,
    pub sheathed: bool,
}

/// The classic weapon's sprite on a `canvas`, or None: sheathed, a type with no CIF (the guns draw through their
/// own viewmodel, None has nothing), or a record the art does not hold.
pub fn weapon_view(canvas: [f32; 2], kind: Kind, m: &Machine, art: &ArtShape, o: &ViewOpts) -> Option<ScreenSprite> {
    let Kind::Cif(t) = kind else { return None };
    if o.sheathed {
        return None;
    }
    let (size, frames) = *art.records.get(weapon_record(t, m.state) as usize)?;
    let frame = u16::try_from(m.frame.max(0)).unwrap_or(u16::MAX);
    Some(weapon_sprite(canvas, t, m.state, frame, size, frames, o.flip, o.offset_height, o.tint))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_render::fp_weapon::{weapon_tex_key, WeaponState, WeaponType};

    #[test]
    fn a_sheathed_sword_draws_nothing_and_a_drawn_one_its_frame() {
        let art = ArtShape { records: vec![([100.0, 80.0], 1), ([120.0, 90.0], 5)] };
        let mut m = Machine::new(false, false);
        m.attack(WeaponState::StrikeDown);
        m.frame = 2;
        let k = Kind::Cif(WeaponType::LongBlade);
        let o = ViewOpts { sheathed: true, ..Default::default() };
        assert!(weapon_view([1280.0, 800.0], k, &m, &art, &o).is_none());
        let s = weapon_view([1280.0, 800.0], k, &m, &art, &ViewOpts::default()).unwrap();
        assert_eq!(s.texture, Some(weapon_tex_key(WeaponType::LongBlade, 1, 2)));
        assert!(weapon_view([1280.0, 800.0], Kind::Thunderlock, &m, &art, &ViewOpts::default()).is_none());
    }
}
