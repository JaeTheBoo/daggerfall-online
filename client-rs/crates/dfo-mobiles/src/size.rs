//! A record's drawn size and where its quad stands: MeshReader.GetScaledBillboardSize (world/rmbFlats.js
//! scaledBillboardSize) and DaggerfallMobileUnit's feet/centre law (characters/enemy/enemyAnchor.js spriteOriginY).

use crate::basics::Behaviour;
use crate::unit::Pick;
use dfo_assets::texture::TextureFile;

/// MeshReader.GlobalScale: one texel in metres.
pub const GLOBAL_SCALE: f64 = 0.025;
/// BlocksFile.ScaleDivisor: a record's scale is in 1/256ths.
pub const SCALE_DIVISOR: f64 = 256.0;

/// A record's frame count and scaled size in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecordSize {
    pub frames: i32,
    pub w: f64,
    pub h: f64,
}

/// Every record of one TEXTURE archive: what the pick needs from the file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordSizes(pub Vec<RecordSize>);

/// scaledBillboardSize: the scale adds `trunc(size * scale / 256)` texels, then GLOBAL_SCALE makes metres.
pub fn scaled_billboard_size(width: i32, height: i32, scale_x: i16, scale_y: i16) -> (f64, f64) {
    let (w, h) = (width as f64, height as f64);
    let xc = (w * (scale_x as f64 / SCALE_DIVISOR)).trunc();
    let yc = (h * (scale_y as f64 / SCALE_DIVISOR)).trunc();
    ((w + xc) * GLOBAL_SCALE, (h + yc) * GLOBAL_SCALE)
}

impl RecordSizes {
    pub fn from_texture(t: &TextureFile) -> RecordSizes {
        RecordSizes(
            (0..t.record_count())
                .map(|r| {
                    let (w, h) = t.size(r);
                    let (sx, sy) = t.scale(r);
                    let (w, h) = scaled_billboard_size(w, h, sx, sy);
                    RecordSize {
                        frames: t.frame_count(r),
                        w,
                        h,
                    }
                })
                .collect(),
        )
    }

    /// TextureFile.getFrameCount: -1 for a record the file lacks.
    pub fn frame_count(&self, record: u16) -> i32 {
        self.0.get(record as usize).map_or(-1, |r| r.frames)
    }

    /// The record's size; (0, 0) for one the file lacks.
    pub fn size(&self, record: u16) -> (f64, f64) {
        self.0
            .get(record as usize)
            .map_or((0.0, 0.0), |r| (r.w, r.h))
    }

    /// idleSpriteHeight: record 0's height, which sizes the capsule and anchors a flyer.
    pub fn idle_height(&self) -> f64 {
        self.size(0).1
    }
}

/// spriteOriginY: a walker keeps its feet across records; a flyer or swimmer keeps its centre, so its quad's base
/// drops by half the growth over the idle record.
pub fn sprite_origin_y(feet_y: f64, idle_h: f64, record_h: f64, behaviour: Behaviour) -> f64 {
    match behaviour {
        Behaviour::Flying | Behaviour::Aquatic => feet_y + (idle_h - record_h) / 2.0,
        _ => feet_y,
    }
}

/// One drawn frame: the texture key, the quad's size and mirror, and where its bottom centre stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteFrame {
    pub archive: u16,
    pub record: u16,
    pub frame: u16,
    /// Width and height in metres, both positive.
    pub size: [f64; 2],
    /// FlipLeftRight: draw the quad mirrored.
    pub mirror: bool,
    /// The quad's bottom centre in world metres (the renderer's billboard base).
    pub base: [f64; 3],
}

impl SpriteFrame {
    /// A monster's or class foe's frame, as the dungeon's drawFoes sizes and stands it. Pass the unit's live
    /// `basics.behaviour`: the Seducer's transform changes it. Texture 475's casting records
    /// 20-24 read too small from the file; DFU scales them by 1.35 (OrientEnemy).
    pub fn mobile(
        archive: u16,
        pick: Pick,
        sizes: &RecordSizes,
        behaviour: Behaviour,
        feet: [f64; 3],
    ) -> SpriteFrame {
        let (w, h) = sizes.size(pick.record);
        let k = if archive == 475 && (20..=24).contains(&pick.record) {
            1.35
        } else {
            1.0
        };
        let (w, h) = (w * k, h * k);
        let y = sprite_origin_y(feet[1], sizes.idle_height(), h, behaviour);
        SpriteFrame::at(archive, pick, [w, h], [feet[0], y, feet[2]])
    }

    /// A townsperson's frame: the record's size, standing on its feet (MobilePersonBillboard).
    pub fn person(archive: u16, pick: Pick, sizes: &RecordSizes, feet: [f64; 3]) -> SpriteFrame {
        let (w, h) = sizes.size(pick.record);
        SpriteFrame::at(archive, pick, [w, h], feet)
    }

    /// A corpse flat (a dead mobile's picture is its row's corpse texture, a still flat on the floor).
    pub fn corpse(archive: u16, record: u16, sizes: &RecordSizes, at: [f64; 3]) -> SpriteFrame {
        let (w, h) = sizes.size(record);
        SpriteFrame::at(
            archive,
            Pick {
                record,
                frame: 0,
                flip: false,
            },
            [w, h],
            at,
        )
    }

    fn at(archive: u16, pick: Pick, size: [f64; 2], base: [f64; 3]) -> SpriteFrame {
        SpriteFrame {
            archive,
            record: pick.record,
            frame: pick.frame.max(0) as u16,
            size,
            mirror: pick.flip,
            base,
        }
    }

    /// The size dfo-render's billboard pass takes: a negative width mirrors the quad, as the JS batch's does.
    pub fn signed_size(&self) -> [f32; 2] {
        let w = self.size[0] as f32;
        [if self.mirror { -w } else { w }, self.size[1] as f32]
    }
}
