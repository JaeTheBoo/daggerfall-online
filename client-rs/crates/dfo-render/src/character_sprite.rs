//! Port of src/render/characterSprite.js: the character pixelize pass's maths, shared by every scene that draws a rig.
//! A rig is drawn into a low-res picture and laid back on the frame as one quad: either an ortho card down the eye's
//! ray (the voxel rigs, the Billboard Look, the travel view's leaned card) or the main camera's own view cropped to the
//! body's window (a Morrowind body or 3D horse). This answers the picture's camera, size and quad as data.
//!
//! Left to the host: drawing the mesh into the picture and the quad onto the frame (renderer.js renderCharacterSprite,
//! queueCharacterSprite, drawCharacterSpriteQuad), the hit flash and conceal looks it passes through untouched, the
//! prefs (handed in as `SpriteEnv`), and a weapon glow's pad (render/weaponGlowGlsl.js glowPad, a closure here).
//! drawFirstPersonViewmodel is not ported: the JS parks it with no caller.
//!
//! Matrices are column-major `[f32; 16]` worked in f64, as the JS's Float32Arrays are.
// `!(x > 0.0)` is the JS's NaN-safe test, kept as it reads there.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
use dfo_js::jsmath::hypot;
use dfo_js::round as js_round;

pub type M4 = [f32; 16];

/// src/render/renderer.js CHAR_PIXEL: a sprite texel's screen pixels.
pub const CHAR_PIXEL: f64 = 9.0;
/// src/render/renderer.js CHAR_SPRITE_RT_SIZE: the sprite target's side.
pub const CHAR_SPRITE_RT_SIZE: f64 = 1024.0;
/// src/render/renderer.js MW_ARM_PIXEL: a pixelated Morrowind model's texel.
pub const MW_ARM_PIXEL: f64 = 3.0;
/// The picture's near plane (its far is twice its reach).
pub const PICTURE_NEAR: f64 = 0.1;
const WORLD_UP: [f64; 3] = [0.0, 1.0, 0.0];

/// A texel of `pixel` screen pixels in the pixels of the image the world is drawn into: `span` [image rows, canvas
/// rows] while a retro or render-scale image is live. A whole number of the image's pixels, never none.
pub fn image_texel(span: Option<[f64; 2]>, pixel: f64) -> f64 {
    match span {
        Some(s) => js_round(pixel * s[0] / s[1]).max(1.0),
        None => pixel,
    }
}

/// The view's own level heading: a flat's ray when the eye stands straight over its body.
fn level_heading(view: &M4) -> [f64; 3] {
    let (x, z) = (-(view[2] as f64), -(view[10] as f64));
    let l = nz(hypot(&[x, z]));
    [x / l, 0.0, z / l]
}

/// `x || 1`.
fn nz(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

/// A body's tells, as bodyFxPad reads them: `elite` (> 0 an elite, < 0 its corpse), the glint's alpha, the dissolve.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyFx {
    pub elite: f64,
    pub glint_alpha: f64,
    pub dissolve: f64,
}

/// The texels a body's picture is padded by on every side for its tells: an elite's embers 20, an outline 2, none 0.
/// A body burning away draws no outline.
pub fn body_fx_pad(fx: Option<&BodyFx>) -> f64 {
    let Some(fx) = fx else { return 0.0 };
    if fx.dissolve > 0.0 {
        return 0.0;
    }
    if fx.elite > 0.0 {
        return 20.0;
    }
    if fx.elite < 0.0 || fx.glint_alpha > 0.0 {
        2.0
    } else {
        0.0
    }
}

/// The Morrowind models' texel in screen pixels: Sharp one, Pixelated MW_ARM_PIXEL.
pub fn mw_model_pixel(sharp: bool) -> f64 {
    if sharp {
        1.0
    } else {
        MW_ARM_PIXEL
    }
}

/// The world box a rig takes: centre, azimuth-safe half-width, half-height, and the optional anchor, lean and tells.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpriteBox {
    pub center: [f64; 3],
    pub half_w: f64,
    pub half_h: f64,
    pub anchor: Option<[f64; 3]>,
    pub up: Option<[f64; 3]>,
    pub fx: Option<BodyFx>,
}

/// What the renderer and prefs say about this frame.
pub struct SpriteEnv<'a> {
    /// canvas.clientHeight.
    pub canvas_height: f64,
    /// renderer.retroImageSpan.
    pub retro_span: Option<[f64; 2]>,
    /// renderer.charSpriteRoom: the target's edge for a want of rows.
    pub room: Option<&'a dyn Fn(f64) -> f64>,
    /// renderer.charSpriteEdge: the target's edge as it stands.
    pub edge: Option<f64>,
    /// renderer.worldImageSize.
    pub world_image: Option<[f64; 2]>,
    /// The mwBillboardLook pref.
    pub billboard_look: bool,
    /// The mwModelDetail pref is 'sharp'.
    pub sharp: bool,
    /// The held weapons' glow pad for a picture of `rows` (the largest of their glowPad); 0 with none.
    pub glow_pad: &'a dyn Fn(f64) -> f64,
}

/// Where a picture's texels stand in depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PictureDepth {
    /// Along the ortho's ray (pictureDepth).
    Ray { dir: [f64; 3], near: f64, range: f64, base: f64 },
    /// The cropped picture's own frame depth.
    Window,
}

/// The quad a picture is laid on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteQuad {
    pub at: [f64; 3],
    pub half_w: f64,
    pub half_h: f64,
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub depth: Option<PictureDepth>,
}

/// One picture: draw the mesh under `proj` x `view` into `pw` x `ph` texels of the target, then lay it on `quad`
/// sampling (pw / edge, ph / edge) of the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpritePicture {
    pub proj: M4,
    pub view: M4,
    pub pw: f64,
    pub ph: f64,
    pub quad: SpriteQuad,
}

impl SpritePicture {
    /// The share of the target the picture takes (the quad's UV scale).
    pub fn uv_scale(&self, env: &SpriteEnv) -> [f64; 2] {
        let rt = env.edge.unwrap_or(CHAR_SPRITE_RT_SIZE);
        [self.pw / rt, self.ph / rt]
    }
}

fn mat(v: [f64; 16]) -> M4 {
    v.map(|x| x as f32)
}

/// src/world/mat4.js multiply.
pub fn multiply(a: &M4, b: &M4) -> M4 {
    let mut r = [0f64; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[k * 4 + row] as f64 * b[col * 4 + k] as f64;
            }
            r[col * 4 + row] = sum;
        }
    }
    mat(r)
}

/// src/world/mat4.js ortho.
pub fn ortho(half_w: f64, half_h: f64, near: f64, far: f64) -> M4 {
    let mut o = [0f64; 16];
    o[0] = 1.0 / half_w;
    o[5] = 1.0 / half_h;
    o[10] = -2.0 / (far - near);
    o[14] = -(far + near) / (far - near);
    o[15] = 1.0;
    mat(o)
}

/// src/world/mat4.js lookAt, worked in f64.
#[rustfmt::skip]
pub fn look_at(eye: [f64; 3], center: [f64; 3], up: [f64; 3]) -> M4 {
    let (zx, zy, zz) = (eye[0] - center[0], eye[1] - center[1], eye[2] - center[2]);
    let zl = hypot(&[zx, zy, zz]);
    let z = [zx / zl, zy / zl, zz / zl];
    let mut x = [up[1] * z[2] - up[2] * z[1], up[2] * z[0] - up[0] * z[2], up[0] * z[1] - up[1] * z[0]];
    let xl = hypot(&x);
    x = x.map(|c| c / xl);
    let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
    mat([
        x[0], y[0], z[0], 0.0,
        x[1], y[1], z[1], 0.0,
        x[2], y[2], z[2], 0.0,
        -(x[0] * eye[0] + x[1] * eye[1] + x[2] * eye[2]),
        -(y[0] * eye[0] + y[1] * eye[1] + y[2] * eye[2]),
        -(z[0] * eye[0] + z[1] * eye[1] + z[2] * eye[2]),
        1.0,
    ])
}

/// drawCharacterSprite's box: a rig's live bounds (min x, y, z, max x, y, z), its scale and model matrix.
pub fn rig_box(bounds: [f64; 6], scale: f64, rig_mat: &M4) -> SpriteBox {
    let [x0, y0, z0, x1, y1, z1] = bounds;
    let m = rig_mat.map(|v| v as f64);
    let (x, y, z) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
    let center = [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
    ];
    SpriteBox {
        center,
        half_w: hypot(&[x1 - x0, z1 - z0]) * scale / 2.0,
        half_h: (y1 - y0) * scale / 2.0,
        ..SpriteBox::default()
    }
}

/// The picture's own up: lookAt's y for a camera looking along `dir` (any length).
pub fn picture_up(dir: [f64; 3]) -> [f64; 3] {
    let l = nz(hypot(&dir));
    let (nx, ny, nzz) = (dir[0] / l, dir[1] / l, dir[2] / l);
    let hl = nz(hypot(&[nx, nzz]));
    [-nx * ny / hl, hl, -nzz * ny / hl]
}

/// The quad centre that lands `anchor`'s own image on `anchor`; `quad_up` the quad's vertical.
pub fn land_anchor(center: [f64; 3], anchor: [f64; 3], dir: [f64; 3], right: [f64; 3], quad_up: [f64; 3]) -> [f64; 3] {
    let up = picture_up(dir);
    let (ax, ay, az) = (anchor[0] - center[0], anchor[1] - center[1], anchor[2] - center[2]);
    let px = ax * right[0] + ay * right[1] + az * right[2];
    let py = ax * up[0] + ay * up[1] + az * up[2];
    [0, 1, 2].map(|k| anchor[k] - right[k] * px - quad_up[k] * py)
}

/// Where a picture's texels stand: the ortho down `dir` from `reach` behind `center`, the quad through `at`. None for
/// a ray of no length.
pub fn picture_depth(
    dir: [f64; 3],
    center: [f64; 3],
    at: [f64; 3],
    reach: f64,
    near: f64,
    far: f64,
) -> Option<PictureDepth> {
    let l = hypot(&dir);
    if !(l > 0.0) || !(reach > 0.0) {
        return None;
    }
    let u = dir.map(|c| c / l);
    let base = l * reach + u[0] * (at[0] - center[0]) + u[1] * (at[1] - center[1]) + u[2] * (at[2] - center[2]);
    Some(PictureDepth::Ray { dir: u, near, range: far - near, base })
}

/// drawRigSpriteBox: the ortho card down the eye's ray, `pixel` screen pixels a texel.
pub fn rig_sprite_box(
    env: &SpriteEnv,
    b: &SpriteBox,
    proj: &M4,
    view: &M4,
    eye: [f64; 3],
    pixel: f64,
) -> SpritePicture {
    let center = b.center;
    let anchored = b.anchor.filter(|a| hypot(&[a[0] - eye[0], a[1] - eye[1], a[2] - eye[2]]) > 1e-6);
    let aim = anchored.unwrap_or(center);
    let flat = b.up.is_none() && env.billboard_look;
    let (dx, dy, dz) = (aim[0] - eye[0], if flat { 0.0 } else { aim[1] - eye[1] }, aim[2] - eye[2]);
    let lvl = hypot(&[dx, dz]);
    let dist = if flat { lvl } else { hypot(&[dx, dy, dz]).max(0.5) };
    let cam_dir = if flat && !(lvl > 1e-6) { level_heading(view) } else { [dx / dist, dy / dist, dz / dist] };
    let tilt = (dy.abs() / nz(hypot(&[dx, dy, dz]))).min(1.0);
    let mut half_w = b.half_w;
    let mut half_h = b.half_h * (1.0 - tilt * tilt).sqrt() + half_w * tilt;
    let rl = nz(hypot(&[cam_dir[0], cam_dir[2]]));
    let right = [-cam_dir[2] / rl, 0.0, cam_dir[0] / rl];
    let q_up = b.up.unwrap_or(if flat { WORLD_UP } else { picture_up(cam_dir) });
    let at = match (anchored, b.anchor) {
        (Some(_), Some(a)) => land_anchor(center, a, cam_dir, right, q_up),
        _ => center,
    };
    let pv = multiply(proj, view).map(|v| v as f64);
    let prj_y = |x: f64, y: f64, z: f64| {
        let w = pv[3] * x + pv[7] * y + pv[11] * z + pv[15];
        (pv[1] * x + pv[5] * y + pv[9] * z + pv[13]) / w
    };
    let texel = image_texel(env.retro_span, pixel);
    let rows = env.retro_span.map_or(env.canvas_height, |s| s[0]);
    let top = prj_y(at[0] + q_up[0] * half_h, at[1] + q_up[1] * half_h, at[2] + q_up[2] * half_h);
    let bot = prj_y(at[0] - q_up[0] * half_h, at[1] - q_up[1] * half_h, at[2] - q_up[2] * half_h);
    let screen_px_h = (top - bot).abs() * rows / 2.0;
    let cap =
        env.room.map_or(CHAR_SPRITE_RT_SIZE, |room| room(js_round(screen_px_h / texel).min((rows / texel).ceil())));
    let mut ph = cap.min(js_round(screen_px_h / texel).max(2.0));
    let pad = body_fx_pad(b.fx.as_ref()).max((env.glow_pad)(ph)).max(0.0);
    if pad != 0.0 {
        let grow = (2.0 * pad) / ph;
        half_w += half_h * grow;
        half_h *= 1.0 + grow;
        ph = cap.min(ph + 2.0 * pad);
    }
    let pw = cap.min(js_round(ph * half_w / half_h).max(2.0));
    let reach = 4f64.max(half_w + b.half_h + 1.0);
    let mini_eye = [0, 1, 2].map(|k| center[k] - cam_dir[k] * reach);
    let s_proj = ortho(half_w, half_h, PICTURE_NEAR, 2.0 * reach);
    let s_view = look_at(mini_eye, center, WORLD_UP);
    let depth = if b.up.is_none() && !flat {
        picture_depth(cam_dir, center, at, reach, PICTURE_NEAR, 2.0 * reach)
    } else {
        None
    };
    SpritePicture {
        proj: s_proj,
        view: s_view,
        pw,
        ph,
        quad: SpriteQuad { at, half_w, half_h, right, up: q_up, depth },
    }
}

/// cropPicture's answer: the cropped projection, the window's texels, the texel, the window in NDC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub proj: M4,
    pub pw: f64,
    pub ph: f64,
    pub texel: f64,
    pub ndc: [f64; 4],
}

/// The main camera's own picture cropped to the body's box: the box cut at the lens's near plane, its window on
/// the image rounded out to whole texels from the image's corner, `pad_of(rows)` texels a side, a coarser texel
/// while wider or taller than `cap`. None for a box with no pixel on the image.
pub fn crop_picture(
    proj: &M4,
    view: &M4,
    b: &SpriteBox,
    texel: f64,
    image: [f64; 2],
    pad_of: &dyn Fn(f64) -> f64,
    cap: f64,
) -> Option<Crop> {
    let [w_img, h_img] = image;
    let pv = multiply(proj, view).map(|v| v as f64);
    let near = proj[14] as f64 / (proj[10] as f64 - 1.0);
    let (c, hw, hh) = (b.center, b.half_w, b.half_h);
    let mut clip = [0f64; 24];
    for i in 0..8 {
        let x = c[0] + if i & 1 != 0 { hw } else { -hw };
        let y = c[1] + if i & 2 != 0 { hh } else { -hh };
        let z = c[2] + if i & 4 != 0 { hw } else { -hw };
        clip[i * 3] = pv[0] * x + pv[4] * y + pv[8] * z + pv[12];
        clip[i * 3 + 1] = pv[1] * x + pv[5] * y + pv[9] * z + pv[13];
        clip[i * 3 + 2] = pv[3] * x + pv[7] * y + pv[11] * z + pv[15];
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut take = |x: f64, y: f64, w: f64| {
        let (nx, ny) = (x / w, y / w);
        x0 = dfo_js::min(x0, nx);
        x1 = dfo_js::max(x1, nx);
        y0 = dfo_js::min(y0, ny);
        y1 = dfo_js::max(y1, ny);
    };
    for i in 0..8 {
        let a = i * 3;
        let a_in = clip[a + 2] >= near;
        if a_in {
            take(clip[a], clip[a + 1], clip[a + 2]);
        }
        for bit in [1, 2, 4] {
            if i & bit != 0 {
                continue;
            }
            let bb = (i | bit) * 3;
            if a_in == (clip[bb + 2] >= near) {
                continue;
            }
            let t = (near - clip[a + 2]) / (clip[bb + 2] - clip[a + 2]);
            take(clip[a] + t * (clip[bb] - clip[a]), clip[a + 1] + t * (clip[bb + 1] - clip[a + 1]), near);
        }
    }
    let px = [(x0 + 1.0) / 2.0 * w_img, (y0 + 1.0) / 2.0 * h_img, (x1 + 1.0) / 2.0 * w_img, (y1 + 1.0) / 2.0 * h_img];
    if !(px[2] > 0.0 && px[3] > 0.0 && px[0] < w_img && px[1] < h_img) {
        return None;
    }
    // (t, k0, r0, pw, ph)
    let grid = |t: f64, pad: f64| {
        let k0 = 0f64.max((px[0] / t).floor() - pad);
        let r0 = 0f64.max((px[1] / t).floor() - pad);
        let pw = (w_img / t).ceil().min((px[2] / t).ceil() + pad) - k0;
        let ph = (h_img / t).ceil().min((px[3] / t).ceil() + pad) - r0;
        (t, k0, r0, pw, ph)
    };
    let padded = |t: f64| grid(t, pad_of(grid(t, 0.0).4));
    let mut g = padded(js_round(texel).max(1.0));
    while g.3 > cap || g.4 > cap {
        g = padded((g.0 + 1.0).max((g.0 * g.3.max(g.4) / cap).ceil()));
    }
    let (t, k0, r0, pw, ph) = g;
    let nx0 = (2.0 * k0 * t) / w_img - 1.0;
    let nx1 = (2.0 * (k0 + pw) * t) / w_img - 1.0;
    let ny0 = (2.0 * r0 * t) / h_img - 1.0;
    let ny1 = (2.0 * (r0 + ph) * t) / h_img - 1.0;
    let (sx, sy) = (2.0 / (nx1 - nx0), 2.0 / (ny1 - ny0));
    #[rustfmt::skip]
    let crop = mat([
        sx, 0.0, 0.0, 0.0, 0.0, sy, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
        -(nx1 + nx0) / (nx1 - nx0), -(ny1 + ny0) / (ny1 - ny0), 0.0, 1.0,
    ]);
    Some(Crop { proj: multiply(&crop, proj), pw, ph, texel: t, ndc: [nx0, ny0, nx1, ny1] })
}

/// The quad a cropped picture is laid on: the window's rectangle of the screen on the plane square to the view at
/// `at`'s distance ahead (held inside the lens's near and far), signed so u and v run with the window's x and y.
pub fn crop_quad(proj: &M4, view: &M4, ndc: [f64; 4], at: [f64; 3]) -> SpriteQuad {
    let v = view.map(|x| x as f64);
    let p = proj.map(|x| x as f64);
    let (r, u, b) = ([v[0], v[4], v[8]], [v[1], v[5], v[9]], [v[2], v[6], v[10]]);
    let eye = [0, 1, 2].map(|k| -(r[k] * v[12] + u[k] * v[13] + b[k] * v[14]));
    let near = p[14] / (p[10] - 1.0);
    let far = p[14] / (p[10] + 1.0);
    let ahead = -(b[0] * (at[0] - eye[0]) + b[1] * (at[1] - eye[1]) + b[2] * (at[2] - eye[2]));
    let d = ahead.max(2.0 * near).min(0.99 * far);
    let vx = |n: f64| (d * (n + p[8]) - p[12]) / p[0];
    let vy = |n: f64| (d * (n + p[9]) - p[13]) / p[5];
    let [nx0, ny0, nx1, ny1] = ndc;
    let (xc, yc) = ((vx(nx0) + vx(nx1)) / 2.0, (vy(ny0) + vy(ny1)) / 2.0);
    let (w, h) = (vx(nx1) - vx(nx0), vy(ny1) - vy(ny0));
    let sign = |x: f64| {
        if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            x
        }
    };
    SpriteQuad {
        at: [0, 1, 2].map(|k| eye[k] + r[k] * xc + u[k] * yc - b[k] * d),
        half_w: w.abs() / 2.0,
        half_h: h.abs() / 2.0,
        right: r.map(|c| c * sign(w)),
        up: u.map(|c| c * sign(h)),
        depth: Some(PictureDepth::Window),
    }
}

/// drawBodyPicture: a Morrowind body's or 3D horse's picture through the main camera, cropped, at the viewer's
/// texel. The card (rig_sprite_box) where a card is asked for: a lean `up`, the Billboard Look, or a lens with no
/// perspective. None for a box with no pixel on the screen (it draws nothing).
pub fn body_picture(env: &SpriteEnv, b: &SpriteBox, proj: &M4, view: &M4, eye: [f64; 3]) -> Option<SpritePicture> {
    let pixel = mw_model_pixel(env.sharp);
    if b.up.is_some() || env.billboard_look || !(proj[11] < 0.0) {
        return Some(rig_sprite_box(env, b, proj, view, eye, pixel));
    }
    let texel = image_texel(env.retro_span, pixel);
    let image = env
        .world_image
        .unwrap_or([js_round(env.canvas_height * (proj[5] as f64 / proj[0] as f64).abs()), env.canvas_height]);
    let fx = b.fx;
    let pad_of = |rows: f64| body_fx_pad(fx.as_ref()).max((env.glow_pad)(rows)).max(0.0);
    let body = SpriteBox { center: b.center, half_w: b.half_w, half_h: b.half_h, ..SpriteBox::default() };
    let mut pic = crop_picture(proj, view, &body, texel, image, &pad_of, f64::INFINITY)?;
    let edge = env.room.map_or(CHAR_SPRITE_RT_SIZE, |room| room(pic.pw.max(pic.ph)));
    if pic.pw > edge || pic.ph > edge {
        pic = crop_picture(proj, view, &body, texel, image, &pad_of, edge)?;
    }
    let quad = crop_quad(proj, view, pic.ndc, b.anchor.unwrap_or(b.center));
    Some(SpritePicture { proj: pic.proj, view: *view, pw: pic.pw, ph: pic.ph, quad })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_follow_the_tells() {
        assert_eq!(body_fx_pad(None), 0.0);
        assert_eq!(body_fx_pad(Some(&BodyFx { elite: 1.0, ..BodyFx::default() })), 20.0);
        assert_eq!(body_fx_pad(Some(&BodyFx { elite: 1.0, dissolve: 0.5, ..BodyFx::default() })), 0.0);
        assert_eq!(body_fx_pad(Some(&BodyFx { glint_alpha: 1.0, ..BodyFx::default() })), 2.0);
        assert_eq!(image_texel(Some([200.0, 720.0]), 9.0), 3.0);
        assert_eq!(image_texel(Some([20.0, 720.0]), 9.0), 1.0);
    }

    #[test]
    fn a_glow_pads_the_crop() {
        let proj = crate::camera::perspective(1.0, 1.5, 0.1, 100.0);
        let view = look_at([0.0, 1.0, -3.0], [0.0, 1.0, 0.0], WORLD_UP);
        let b = SpriteBox { center: [0.0, 1.0, 0.0], half_w: 0.5, half_h: 0.9, ..SpriteBox::default() };
        let none = |_: f64| 0.0;
        let glow = |_: f64| 5.0;
        let a = crop_picture(&proj, &view, &b, 3.0, [900.0, 600.0], &none, f64::INFINITY).unwrap();
        let g = crop_picture(&proj, &view, &b, 3.0, [900.0, 600.0], &glow, f64::INFINITY).unwrap();
        assert_eq!(g.ph, a.ph + 10.0);
        let capped = crop_picture(&proj, &view, &b, 3.0, [900.0, 600.0], &none, 32.0).unwrap();
        assert!(capped.pw <= 32.0 && capped.ph <= 32.0 && capped.texel > 3.0);
    }
}
