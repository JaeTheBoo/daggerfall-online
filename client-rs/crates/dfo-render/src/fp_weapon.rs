//! The first-person sprites: the classic weapon (src/combat/fpsWeapon.js, DFU's FPSWeapon and WeaponBasics) and the
//! spell-casting hands (src/combat/fpsSpellCasting.js, DFU's FPSSpellCasting), placed on the screen as the JS places
//! them. The caller owns the animation (the weapon machine's state and frame, the cast's clock); this answers where
//! each frame's picture goes and which texture it is. Display only.
//!
//! Textures: a frame's RGBA goes into the renderer's store under [`weapon_tex_key`] / [`spell_tex_key`], a range of
//! archive numbers no TEXTURE.nnn file uses. [`cif_frame_rgba`] bakes a CIF frame the way the JS frameToColor32 does.
//!
//! Left out (named): the metal dye (characters/dyes.js has no Rust port yet, so every metal draws as steel), Diverse
//! Weapons' custom frames, the port's guns (their frames come off their own strips, not a WEAPON*.CIF), the
//! element glow outline (weaponGlowGlsl.js) and Weapon Widget's swing, bob and inertia modules (weaponWidget.js).

use dfo_assets::palette::DfPalette;

use crate::textures::TexKey;

/// WeaponBasics' Alignment (combat/weapon/weaponAlign.js).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// WeaponTypes (DaggerfallUnityEnums), the animation-set ids, as fpsWeapon.js WEAPON_TYPES numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WeaponType {
    LongBlade = 0,
    LongBladeMagic = 1,
    Staff = 2,
    StaffMagic = 3,
    Dagger = 4,
    DaggerMagic = 5,
    Mace = 6,
    MaceMagic = 7,
    Flail = 8,
    FlailMagic = 9,
    Warhammer = 10,
    WarhammerMagic = 11,
    Battleaxe = 12,
    BattleaxeMagic = 13,
    Bow = 14,
    Melee = 15,
    Werecreature = 16,
}

impl WeaponType {
    /// GetWeaponFilename (fpsWeapon.js WEAPON_FILE).
    pub fn file_name(self) -> &'static str {
        use WeaponType::*;
        match self {
            LongBlade => "WEAPON04.CIF",
            LongBladeMagic => "WEAPO104.CIF",
            Staff => "WEAPON01.CIF",
            StaffMagic => "WEAPO101.CIF",
            Dagger => "WEAPON02.CIF",
            DaggerMagic => "WEAPO102.CIF",
            Mace => "WEAPON05.CIF",
            MaceMagic => "WEAPO105.CIF",
            Flail => "WEAPON06.CIF",
            FlailMagic => "WEAPO106.CIF",
            Warhammer => "WEAPON07.CIF",
            WarhammerMagic => "WEAPO107.CIF",
            Battleaxe => "WEAPON08.CIF",
            BattleaxeMagic => "WEAPO108.CIF",
            Bow => "WEAPON09.CIF",
            Melee => "WEAPON10.CIF",
            Werecreature => "WEAPON11.CIF",
        }
    }
}

/// WeaponStates, in the order every animation table is indexed by (fpsWeapon.js STATE_INDEX).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponState {
    Idle = 0,
    StrikeDown = 1,
    StrikeDownLeft = 2,
    StrikeLeft = 3,
    StrikeRight = 4,
    StrikeDownRight = 5,
    StrikeUp = 6,
}

/// One row of a WeaponBasics table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponAnim {
    pub record: u16,
    pub num_frames: u16,
    pub fps: f32,
    pub align: Align,
    pub offset: f32,
}

const fn a(record: u16, num_frames: u16, fps: f32, align: Align, offset: f32) -> WeaponAnim {
    WeaponAnim { record, num_frames, fps, align, offset }
}
use Align::{Center as C, Left as L, Right as R};
const IDLE_FPS: f32 = 10.0;
const STRIKE_FPS: f32 = 10.0;
const WERE_FPS: f32 = 20.0;
const BOW_FPS: f32 = 10.0;

// The seven WeaponBasics tables, row order = WeaponState.
#[rustfmt::skip]
const MELEE_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, IDLE_FPS, R, 0.15), a(1, 5, STRIKE_FPS, C, 0.0), a(2, 5, STRIKE_FPS, C, 0.0), a(3, 5, STRIKE_FPS, C, 0.0),
    a(4, 5, STRIKE_FPS, C, 0.0), a(5, 5, STRIKE_FPS, C, 0.0), a(6, 5, STRIKE_FPS, C, 0.0),
];
#[rustfmt::skip]
const GENERAL_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, IDLE_FPS, R, 0.0), a(1, 5, STRIKE_FPS, R, 0.0), a(2, 5, STRIKE_FPS, R, 0.0), a(3, 5, STRIKE_FPS, R, 0.0),
    a(4, 5, STRIKE_FPS, L, 0.0), a(5, 5, STRIKE_FPS, L, 0.0), a(6, 5, STRIKE_FPS, R, 0.0),
];
#[rustfmt::skip]
const DAGGER_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, IDLE_FPS, R, 0.04), a(1, 5, STRIKE_FPS, R, 0.0), a(2, 5, STRIKE_FPS, R, 0.0), a(3, 5, STRIKE_FPS, R, 0.0),
    a(4, 5, STRIKE_FPS, L, 0.0), a(5, 5, STRIKE_FPS, L, 0.0), a(6, 5, STRIKE_FPS, R, 0.0),
];
#[rustfmt::skip]
const STAFF_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, IDLE_FPS, R, 0.02), a(1, 5, STRIKE_FPS, R, 0.0), a(2, 5, STRIKE_FPS, R, 0.0), a(3, 5, STRIKE_FPS, C, 0.0),
    a(4, 5, STRIKE_FPS, C, 0.0), a(5, 5, STRIKE_FPS, L, 0.0), a(6, 5, STRIKE_FPS, R, 0.0),
];
// The records are shuffled in DFU's own table.
#[rustfmt::skip]
const MAGIC_BATTLEAXE_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, IDLE_FPS, R, 0.0), a(1, 5, STRIKE_FPS, R, 0.0), a(2, 5, STRIKE_FPS, R, 0.0), a(4, 5, STRIKE_FPS, R, 0.0),
    a(5, 5, STRIKE_FPS, L, 0.0), a(3, 5, STRIKE_FPS, L, 0.0), a(6, 5, STRIKE_FPS, R, 0.0),
];
#[rustfmt::skip]
const BOW_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, BOW_FPS, R, 0.0), a(0, 7, BOW_FPS, R, 0.0), a(0, 7, BOW_FPS, R, 0.0), a(0, 7, BOW_FPS, R, 0.0),
    a(0, 7, BOW_FPS, R, 0.0), a(0, 7, BOW_FPS, R, 0.0), a(0, 4, BOW_FPS, R, 0.0),
];
#[rustfmt::skip]
const WERECREATURE_ANIMS: [WeaponAnim; 7] = [
    a(0, 1, IDLE_FPS, C, 0.02), a(1, 5, WERE_FPS, R, 0.2), a(2, 5, WERE_FPS, R, 0.0), a(3, 5, WERE_FPS, R, 0.0),
    a(4, 5, WERE_FPS, R, 0.0), a(5, 5, WERE_FPS, L, 0.0), a(6, 5, WERE_FPS, L, 0.2),
];

/// GetWeaponAnims' routing.
pub fn weapon_anims(t: WeaponType) -> &'static [WeaponAnim; 7] {
    use WeaponType::*;
    match t {
        Melee => &MELEE_ANIMS,
        Dagger | DaggerMagic => &DAGGER_ANIMS,
        Staff | StaffMagic => &STAFF_ANIMS,
        BattleaxeMagic => &MAGIC_BATTLEAXE_ANIMS,
        Bow => &BOW_ANIMS,
        Werecreature => &WERECREATURE_ANIMS,
        _ => &GENERAL_ANIMS,
    }
}

/// The classic 320x200 surface a weapon image overlays (ui/native/nativePanel.js NATIVE_W/NATIVE_H).
pub const NATIVE_W: f32 = 320.0;
pub const NATIVE_H: f32 = 200.0;

/// A picture on the screen: `rect` is x, y, width, height in pixels from the top-left; `uv` is u0, v0, u1, v1 over
/// the picture with v = 0 at its top (u0 > u1 mirrors it); `color` multiplies it (renderer.js drawScreenQuad's
/// colour: a tint, or with `texture` None a solid fill at its alpha).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenSprite {
    pub texture: Option<TexKey>,
    pub rect: [f32; 4],
    pub uv: [f32; 4],
    pub color: [f32; 4],
}

const UV_PLAIN: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const UV_MIRROR: [f32; 4] = [1.0, 0.0, 0.0, 1.0];

impl ScreenSprite {
    /// A full-screen solid colour (the damage flash, the fade).
    pub fn fill(canvas: [f32; 2], rgba: [f32; 4]) -> Self {
        ScreenSprite { texture: None, rect: [0.0, 0.0, canvas[0], canvas[1]], uv: UV_PLAIN, color: rgba }
    }
}

/// The store key of one weapon frame: archive 0xF000 + the weapon type.
pub const fn weapon_tex_key(t: WeaponType, record: u16, frame: u16) -> TexKey {
    TexKey::new(0xF000 + t as u16, record, frame)
}

/// The record a state draws from: the bow plays every state off record 0.
pub fn weapon_record(t: WeaponType, state: WeaponState) -> u16 {
    if t == WeaponType::Bow {
        0
    } else {
        weapon_anims(t)[state as usize].record
    }
}

/// fpsWeaponQuad: where frame `frame` of `state` goes on a `canvas` (width, height in pixels). `record_size` is the
/// CIF record's width and height (the art's own pixels); `frame_count` its frames (the frame is clamped to the last).
/// `flip` is the left-handed mirror (Controls/Handedness); `offset_height` the large HUD's weapon offset in pixels;
/// `tint` the room's light on the sprite (FPSWeapon.Tint), white when None.
#[allow(clippy::too_many_arguments)]
pub fn weapon_sprite(
    canvas: [f32; 2],
    t: WeaponType,
    state: WeaponState,
    frame: u16,
    record_size: [f32; 2],
    frame_count: u16,
    flip: bool,
    offset_height: f32,
    tint: Option<[f32; 3]>,
) -> ScreenSprite {
    // FlipHorizontal mirrors only the hand-symmetric states.
    let flip = flip && matches!(state, WeaponState::Idle | WeaponState::StrikeDown | WeaponState::StrikeUp);
    let anim = weapon_anims(t)[state as usize];
    let f = frame.min(frame_count.max(1) - 1);
    let w = record_size[0] * canvas[0] / NATIVE_W;
    let h = record_size[1] * canvas[1] / NATIVE_H;
    // AlignRight's flip arm is AlignLeft; AlignLeft itself is not swapped.
    let align = if flip && anim.align == Align::Right { Align::Left } else { anim.align };
    let x = match align {
        Align::Left => canvas[0] * anim.offset,
        Align::Center => canvas[0] / 2.0 - w / 2.0,
        Align::Right => canvas[0] * (1.0 - anim.offset) - w,
    };
    let y = canvas[1] - h - offset_height;
    let c = tint.unwrap_or([1.0; 3]);
    ScreenSprite {
        texture: Some(weapon_tex_key(t, weapon_record(t, state), f)),
        rect: [x, y, w, h],
        uv: if flip { UV_MIRROR } else { UV_PLAIN },
        color: [c[0], c[1], c[2], 1.0],
    }
}

/// The spell's element as the port numbers it (fpsSpellCasting.js ELEMENT_TYPES; missile archives 375..379).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Fire = 0,
    Cold = 1,
    Poison = 2,
    Shock = 3,
    Magic = 4,
}

impl Element {
    /// GetMagicAnimFilename.
    pub fn hands_file(self) -> &'static str {
        ["FIRE00C6.CIF", "FRST00C6.CIF", "POIS00C6.CIF", "SHOK00C6.CIF", "MJIC00C6.CIF"][self as usize]
    }
    /// spellcast.js missileArchive: the missile and its impact flash.
    pub fn missile_archive(self) -> u16 {
        375 + self as u16
    }
}

/// The hands are laid out on a 300-wide surface (FPSSpellCasting nativeScreenWidth/Height).
pub const NATIVE_SPELL_W: f32 = 300.0;
pub const NATIVE_SPELL_H: f32 = 200.0;
/// smallFrameAdjust: frames 0 and 5 (and fire's 4) are narrower drawings, pushed in by this share of the screen.
pub const SMALL_FRAME_ADJUST: f32 = 0.134;
/// The step period of the hands at cast rate 1 (CAST_FRAME_PERIOD, DFU's animSpeed).
pub const CAST_FRAME_PERIOD: f32 = 0.04;
/// frameIndices: the cast starts and ends on frame 0.
pub const CAST_FRAMES: [u16; 7] = [0, 1, 2, 3, 4, 5, 0];

/// The store key of one hands record (a spell has one frame a record): archive 0xF200 + the element.
pub const fn spell_tex_key(e: Element, record: u16) -> TexKey {
    TexKey::new(0xF200 + e as u16, record, 0)
}

/// The record the hands show `seconds` into a cast at `rate` (1 is the base pace), or None once they are down.
pub fn cast_frame(seconds: f32, rate: f32) -> Option<u16> {
    let rate = if rate.is_finite() && rate > 0.0 { rate } else { 1.0 };
    if seconds.is_nan() || seconds < 0.0 {
        return None;
    }
    CAST_FRAMES.get((seconds * rate / CAST_FRAME_PERIOD) as usize).copied()
}

/// spellHandRects + drawSpellCastHands: record `record` of `element`'s hands, left upright and right mirrored.
pub fn spell_hand_sprites(
    canvas: [f32; 2],
    element: Element,
    record: u16,
    record_size: [f32; 2],
    offset_height: f32,
    tint: Option<[f32; 3]>,
) -> [ScreenSprite; 2] {
    let small = record == 0 || record == 5 || (element == Element::Fire && record == 4);
    let off = if small { SMALL_FRAME_ADJUST } else { 0.0 };
    let w = record_size[0] * canvas[0] / NATIVE_SPELL_W;
    let h = record_size[1] * canvas[1] / NATIVE_SPELL_H;
    let y = canvas[1] - h - offset_height;
    let c = tint.unwrap_or([1.0; 3]);
    let tex = Some(spell_tex_key(element, record));
    let color = [c[0], c[1], c[2], 1.0];
    [
        ScreenSprite { texture: tex, rect: [canvas[0] * off, y, w, h], uv: UV_PLAIN, color },
        ScreenSprite { texture: tex, rect: [canvas[0] * (1.0 - off) - w, y, w, h], uv: UV_MIRROR, color },
    ]
}

/// frameToColor32 without the dye: a CIF frame (indexed, rows top-down) as RGBA8 rows bottom-up, the store's
/// layout. Index 0 is transparent.
pub fn cif_frame_rgba(width: usize, height: usize, indices: &[u8], palette: &DfPalette) -> Vec<u8> {
    let mut out = vec![0u8; width * height * 4];
    for row in 0..height {
        let dst = height - 1 - row;
        for col in 0..width {
            let idx = indices[row * width + col];
            if idx == 0 {
                continue;
            }
            let c = palette.get(idx);
            let o = (dst * width + col) * 4;
            out[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_longsword_sits_right_and_mirrors_left() {
        // A 1280x800 canvas is the 320x200 surface at 4x.
        let s = weapon_sprite(
            [1280.0, 800.0],
            WeaponType::LongBlade,
            WeaponState::Idle,
            0,
            [100.0, 80.0],
            1,
            false,
            0.0,
            None,
        );
        assert_eq!(s.rect, [880.0, 480.0, 400.0, 320.0]);
        assert_eq!(s.uv, UV_PLAIN);
        let m = weapon_sprite(
            [1280.0, 800.0],
            WeaponType::LongBlade,
            WeaponState::Idle,
            0,
            [100.0, 80.0],
            1,
            true,
            0.0,
            None,
        );
        assert_eq!(m.rect[0], 0.0);
        assert_eq!(m.uv, UV_MIRROR);
        // A right strike keeps its side under the mirror.
        let r = weapon_sprite(
            [1280.0, 800.0],
            WeaponType::LongBlade,
            WeaponState::StrikeRight,
            9,
            [100.0, 80.0],
            5,
            true,
            0.0,
            None,
        );
        assert_eq!(r.rect[0], 0.0); // GENERAL's StrikeRight is AlignLeft, offset 0
        assert_eq!(r.uv, UV_PLAIN);
        assert_eq!(r.texture, Some(weapon_tex_key(WeaponType::LongBlade, 4, 4)));
    }

    #[test]
    fn melee_idle_offset_and_hud_lift() {
        let s =
            weapon_sprite([320.0, 200.0], WeaponType::Melee, WeaponState::Idle, 0, [60.0, 50.0], 1, false, 10.0, None);
        assert!((s.rect[0] - (320.0 * 0.85 - 60.0)).abs() < 1e-4);
        assert_eq!(s.rect[1], 200.0 - 50.0 - 10.0);
        let c = weapon_sprite(
            [320.0, 200.0],
            WeaponType::Melee,
            WeaponState::StrikeDown,
            2,
            [60.0, 50.0],
            5,
            false,
            0.0,
            None,
        );
        assert_eq!(c.rect[0], 130.0);
    }

    #[test]
    fn bow_draws_every_state_off_record_zero() {
        assert_eq!(weapon_record(WeaponType::Bow, WeaponState::StrikeUp), 0);
        assert_eq!(weapon_record(WeaponType::BattleaxeMagic, WeaponState::StrikeLeft), 4);
    }

    #[test]
    fn hands_small_frames_push_in_and_the_right_is_mirrored() {
        let [l, r] = spell_hand_sprites([300.0, 200.0], Element::Cold, 0, [90.0, 60.0], 0.0, None);
        assert!((l.rect[0] - 300.0 * SMALL_FRAME_ADJUST).abs() < 1e-4);
        assert!((r.rect[0] - (300.0 * (1.0 - SMALL_FRAME_ADJUST) - 90.0)).abs() < 1e-3);
        assert_eq!(r.uv, UV_MIRROR);
        let [wide, _] = spell_hand_sprites([300.0, 200.0], Element::Cold, 4, [90.0, 60.0], 0.0, None);
        assert_eq!(wide.rect[0], 0.0);
        let [fire4, _] = spell_hand_sprites([300.0, 200.0], Element::Fire, 4, [90.0, 60.0], 0.0, None);
        assert!(fire4.rect[0] > 0.0);
    }

    #[test]
    fn cast_steps_and_ends() {
        assert_eq!(cast_frame(0.0, 1.0), Some(0));
        assert_eq!(cast_frame(0.21, 1.0), Some(5));
        assert_eq!(cast_frame(0.25, 1.0), Some(0));
        assert_eq!(cast_frame(0.29, 1.0), None);
        assert_eq!(cast_frame(0.1, 2.0), Some(5));
    }

    #[test]
    fn cif_frame_flips_rows_and_keeps_index_zero_clear() {
        let mut pal = DfPalette::new();
        pal.set(7, 10, 20, 30);
        // 1 wide, 2 tall: top row index 7, bottom row index 0.
        let out = cif_frame_rgba(1, 2, &[7, 0], &pal);
        assert_eq!(&out[0..4], &[0, 0, 0, 0]); // bottom-up: row 0 is the image's bottom
        assert_eq!(&out[4..8], &[10, 20, 30, 255]);
    }
}
