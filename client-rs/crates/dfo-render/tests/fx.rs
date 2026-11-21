//! The frame's effects offscreen (fx.rs): the first-person sprites, the screen's tints, the fall, the kill effects
//! and the spell flats, checked pixel by pixel on a black interior frame. Skips without an adapter unless
//! `DFO_REQUIRE_GPU` is set, as offscreen.rs does.

use dfo_render::fp_weapon::*;
use dfo_render::kill_fx::{KillFx, KillLook};
use dfo_render::precip::PrecipMode;
use dfo_render::screen::DamageFlash;
use dfo_render::*;

const W: u32 = 64;
const H: u32 = 40;

fn gpu() -> Option<Gpu> {
    match Gpu::headless() {
        Ok(g) => Some(g),
        Err(e) if std::env::var_os("DFO_REQUIRE_GPU").is_some() => panic!("{e}"),
        Err(e) => {
            eprintln!("skip: {e}");
            None
        }
    }
}

fn px(img: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2], img[i + 3]]
}

fn lit(img: &[u8]) -> usize {
    img.chunks(4).filter(|p| p[0] as u32 + p[1] as u32 + p[2] as u32 > 12).count()
}

/// A black interior frame: no sky, nothing drawn but the effects.
fn dark(g: &Gpu) -> Renderer {
    let mut r = Renderer::new(g, OFFSCREEN_FORMAT);
    r.set_inside(Some([0.0; 3]));
    r
}

fn frame(r: &mut Renderer, g: &Gpu, fx: &FxFrame) -> Vec<u8> {
    big(r, g, fx, W, H)
}

fn big(r: &mut Renderer, g: &Gpu, fx: &FxFrame, w: u32, h: u32) -> Vec<u8> {
    r.set_fx(g, fx);
    r.render_to_rgba(g, w, h, &Camera::new(w as f32 / h as f32), &Lighting::default())
}

#[test]
fn the_weapon_sits_bottom_right_upright_and_mirrors() {
    let Some(g) = gpu() else { return };
    let mut r = dark(&g);
    // A 2x2 frame, rows bottom-up: the bottom row red, the top row green on the left and clear on the right.
    let key = weapon_tex_key(WeaponType::Melee, 0, 0);
    #[rustfmt::skip]
    let rgba = [255, 0, 0, 255, 255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 0, 0];
    r.add_texture(&g, key, 2, 2, &rgba, None);
    // Record 80x80 on the 320x200 surface: 16x16 on a 64x40 canvas, AlignRight at 0.15.
    let s =
        weapon_sprite([W as f32, H as f32], WeaponType::Melee, WeaponState::Idle, 0, [80.0, 80.0], 1, false, 0.0, None);
    assert_eq!(s.rect, [W as f32 * 0.85 - 16.0, 24.0, 16.0, 16.0]);
    let img = frame(&mut r, &g, &FxFrame { sprites: vec![s], ..Default::default() });
    let (x0, y0) = (s.rect[0] as u32, 24);
    assert_eq!(px(&img, x0 + 2, y0 + 12), [255, 0, 0, 255], "bottom half red");
    assert_eq!(px(&img, x0 + 2, y0 + 2), [0, 255, 0, 255], "top-left green: upright, not flipped");
    assert_eq!(px(&img, x0 + 13, y0 + 2)[..3], [0, 0, 0], "a clear texel is cut, not drawn black-on");
    assert_eq!(px(&img, x0 - 2, y0 + 12)[..3], [0, 0, 0], "nothing left of the rect");
    // A frame not yet in the store draws nothing (not a white box).
    let missing = ScreenSprite { texture: Some(weapon_tex_key(WeaponType::Bow, 0, 0)), ..s };
    let img = frame(&mut r, &g, &FxFrame { sprites: vec![missing], ..Default::default() });
    assert_eq!(lit(&img), 0);
    // The left-handed mirror: the idle sits on the left and its green is on the right.
    let m =
        weapon_sprite([W as f32, H as f32], WeaponType::Melee, WeaponState::Idle, 0, [80.0, 80.0], 1, true, 0.0, None);
    let img = frame(&mut r, &g, &FxFrame { sprites: vec![m], ..Default::default() });
    let x0 = m.rect[0] as u32;
    assert_eq!(px(&img, x0 + 13, 26)[..3], [0, 255, 0]);
    assert_eq!(px(&img, x0 + 2, 26)[..3], [0, 0, 0]);
}

#[test]
fn the_damage_flash_tints_the_whole_screen_and_the_tint_follows_the_sprite() {
    let Some(g) = gpu() else { return };
    let mut r = dark(&g);
    let key = spell_tex_key(Element::Shock, 2);
    r.add_texture(&g, key, 1, 1, &[200, 200, 200, 255], None);
    let [left, _] =
        spell_hand_sprites([W as f32, H as f32], Element::Shock, 2, [30.0, 50.0], 0.0, Some([0.5, 0.5, 0.5]));
    let mut flash = DamageFlash::default();
    flash.flash();
    let tint = ScreenSprite::fill([W as f32, H as f32], flash.tint().unwrap());
    let img = frame(&mut r, &g, &FxFrame { sprites: vec![left, tint], ..Default::default() });
    // The hand: 200 x 0.5 = 100 grey, then 40% red over it.
    let hand = px(&img, 1, H - 2);
    assert!(hand[0].abs_diff(162) <= 2 && hand[1].abs_diff(60) <= 2, "{hand:?}");
    // The black elsewhere, 40% red.
    let bg = px(&img, W / 2, 2);
    assert!(bg[0].abs_diff(102) <= 2 && bg[1] == 0 && bg[2] == 0, "{bg:?}");
}

#[test]
fn rain_falls_round_the_camera_and_a_wall_hides_it() {
    let Some(g) = gpu() else { return };
    let mut r = dark(&g);
    let rain = FxFrame { precip: Some((PrecipMode::Rain, 3.0)), ..Default::default() };
    let open = big(&mut r, &g, &rain, 320, 200);
    assert!(lit(&open) > 100, "rain draws: {}", lit(&open));
    // The streak colour, at 0.35 alpha over black at most.
    assert!(open.chunks(4).all(|p| p[2] <= (0.72f32 * 255.0 * 0.36) as u8 + 1));
    // A wall a metre ahead, filling the view: almost every drop is behind it.
    let wall = MeshData {
        positions: vec![-9.0, -9.0, 1.0, 9.0, -9.0, 1.0, 9.0, 9.0, 1.0, -9.0, 9.0, 1.0],
        normals: [0.0, 0.0, -1.0].repeat(4),
        uvs: vec![0.0; 8],
        indices: vec![0, 2, 1, 0, 3, 2],
        draws: vec![MeshDraw { first_index: 0, index_count: 6, texture: TexKey::new(9, 0, 0) }],
        model: IDENTITY,
    };
    r.add_texture(&g, TexKey::new(9, 0, 0), 1, 1, &[0, 0, 0, 255], None);
    r.load_scene(&g, &SceneData { meshes: vec![wall], billboards: vec![] }).unwrap();
    let walled = big(&mut r, &g, &rain, 320, 200);
    assert!(lit(&walled) * 5 < lit(&open), "walled {} vs open {}", lit(&walled), lit(&open));
    // Snow is white and drawn too; no fall draws nothing.
    r.load_scene(&g, &SceneData::default()).unwrap();
    let snow = big(&mut r, &g, &FxFrame { precip: Some((PrecipMode::Snow, 3.0)), ..Default::default() }, 320, 200);
    assert!(snow.chunks(4).any(|p| p[0] > 150 && p[0] == p[1] && p[1] == p[2]));
    assert_eq!(lit(&frame(&mut r, &g, &FxFrame::default())), 0);
}

#[test]
fn a_kill_burst_lights_the_spot_it_starts_on() {
    let Some(g) = gpu() else { return };
    let mut r = dark(&g);
    let mut fx = KillFx::new(11, false);
    // Three metres ahead and to the right, feet a metre and a half down.
    fx.start(KillLook::Pyre, [1.2, -1.5, 3.0], 1.8, 0.8, Some([0.0; 3]));
    for _ in 0..8 {
        fx.step(0.05);
    }
    let img = frame(&mut r, &g, &FxFrame { kill: fx.build(), ..Default::default() });
    let (mut right, mut left) = (0, 0);
    for y in 0..H {
        for x in 0..W {
            let p = px(&img, x, y);
            if p[0] > 60 {
                if x > W / 2 {
                    right += 1
                } else {
                    left += 1
                }
            }
        }
    }
    assert!(right > 30 && right > left * 3, "right {right} left {left}");
    // Pyre's fire is red-orange: red over blue wherever it burns.
    assert!(img.chunks(4).filter(|p| p[0] > 60).all(|p| p[0] >= p[2]));
}

#[test]
fn a_spell_landing_lights_the_spot_it_lands_on_in_its_colour() {
    use dfo_render::spell_impact_fx::{Burst, ImpactKind, SpellImpactFx};
    let Some(g) = gpu() else { return };
    let mut r = dark(&g);
    let mut fx = SpellImpactFx::new(5);
    // Three metres ahead and to the right, the floor a metre and a half down.
    fx.burst(ImpactKind::Frost, [1.2, -0.5, 3.0], Burst { ground: Some(-1.5), ..Burst::default() });
    for _ in 0..3 {
        fx.step(0.05);
    }
    let img = frame(&mut r, &g, &FxFrame { spell: fx.build(), ..Default::default() });
    let (mut right, mut left) = (0, 0);
    for y in 0..H {
        for x in 0..W {
            if px(&img, x, y)[2] > 60 {
                if x > W / 2 {
                    right += 1
                } else {
                    left += 1
                }
            }
        }
    }
    assert!(right > 30 && right > left * 2, "right {right} left {left}");
    // Frost is blue: blue over red wherever it is not white-hot.
    assert!(img.chunks(4).filter(|p| p[2] > 40).all(|p| p[2] >= p[0]));
    // DFO_SPELL_SHOT=<dir>: each look's landing a fifth of a second in, for the eye.
    if let Some(dir) = std::env::var_os("DFO_SPELL_SHOT") {
        let kinds = [ImpactKind::Fire, ImpactKind::Frost, ImpactKind::Poison, ImpactKind::Shock, ImpactKind::Magic];
        for (i, kind) in kinds.into_iter().chain([ImpactKind::Heal]).enumerate() {
            let mut f = SpellImpactFx::new(5);
            f.burst(kind, [0.0, -0.6, 4.0], Burst { ground: Some(-1.6), ..Burst::default() });
            for _ in 0..4 {
                f.step(0.05);
            }
            let img = big(&mut r, &g, &FxFrame { spell: f.build(), ..Default::default() }, 320, 200);
            let path = std::path::Path::new(&dir).join(format!("v1_spell_{i}.png"));
            let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), 320, 200);
            e.set_color(png::ColorType::Rgba);
            e.write_header().unwrap().write_image_data(&img).unwrap();
        }
    }
    // Nothing left: nothing drawn.
    fx.clear();
    assert_eq!(lit(&frame(&mut r, &g, &FxFrame { spell: fx.build(), ..Default::default() })), 0);
}

#[test]
fn a_missile_flat_is_centred_on_its_position() {
    let Some(g) = gpu() else { return };
    let mut r = dark(&g);
    let key = TexKey::new(375, 0, 0);
    r.add_texture(&g, key, 1, 1, &[255, 128, 0, 255], None);
    let light = Lighting { flat_tint: [1.0; 3], flat_sun: [0.0; 3], ..Default::default() };
    let flat = spell_flat(Element::Fire, SpellFlat::Missile, [0.0, 0.0, 4.0], [0.6, 0.6], 0.0, 4).unwrap();
    r.set_fx(&g, &FxFrame { flats: vec![flat], ..Default::default() });
    let img = r.render_to_rgba(&g, W, H, &Camera::new(W as f32 / H as f32), &light);
    let c = px(&img, W / 2, H / 2);
    assert!(c[0] > 200 && c[1] > 100 && c[2] < 20, "centre {c:?}");
    assert_eq!(px(&img, W / 2, 1)[..3], [0, 0, 0]);
}
