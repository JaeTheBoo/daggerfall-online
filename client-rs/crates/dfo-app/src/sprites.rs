//! The world's mobiles as billboards: each one's picture clock (dfo-mobiles) fed the server's animation, its frame
//! picked against the camera, and the frames batched for dfo-render's flat pass. Its archive's frames are uploaded
//! the first time a mobile wears it.

use std::collections::HashMap;
use std::path::PathBuf;

use dfo_assets::baseimage::{get_color32, set_spectral, SPECTRAL_ALPHA, SPECTRAL_EYES_PATCHED};
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{is_spectral_archive, tex_name, TextureFile};
use dfo_intent::{Mobile, MobileAnim, MobileKind};
use dfo_mobiles::{basics, MobileUnit, PersonSprite, RecordSizes, SpriteFrame};
use dfo_render::{BillboardBatch, TexKey};

use crate::world::TextureData;

/// One mobile's picture clock.
enum Clock {
    Monster { unit: Box<MobileUnit>, archive: u16 },
    Person(PersonSprite),
}

struct Shown {
    clock: Clock,
    /// The animation last handed to the clock: a change is the edge that starts a one-shot.
    anim: MobileAnim,
}

pub struct Sprites {
    arena2: Option<PathBuf>,
    palette: Option<DfPalette>,
    /// Each archive's record sizes, once its frames are read.
    archives: HashMap<u16, RecordSizes>,
    shown: HashMap<u64, Shown>,
}

impl Sprites {
    pub fn new(arena2: Option<PathBuf>) -> Sprites {
        let palette = arena2.as_deref().and_then(|a| {
            let bytes = dfo_scene::build::read_arena2(a, "ART_PAL.COL").ok()?;
            DfPalette::from_file(&bytes, "ART_PAL.COL").ok()
        });
        Sprites { arena2, palette, archives: HashMap::new(), shown: HashMap::new() }
    }

    /// The archive's sizes, reading its frames into `upload` the first time.
    fn archive(&mut self, archive: u16, upload: &mut Vec<TextureData>) -> Option<&RecordSizes> {
        if !self.archives.contains_key(&archive) {
            let (arena2, palette) = (self.arena2.as_deref()?, self.palette.as_ref()?);
            let name = tex_name(archive as u32);
            let bytes = dfo_scene::build::read_arena2(arena2, &name).ok()?;
            let tex = TextureFile::load(&bytes, &name, Some(palette.clone())).ok()?;
            for r in 0..tex.record_count() {
                for f in 0..tex.frame_count(r) {
                    let Ok(Some(mut bmp)) = tex.bitmap(r, f) else { continue };
                    // dataPipeline.js uploadRecordFrame: a ghost's or wraith's frame takes the spectral remap.
                    let rgba = if is_spectral_archive(archive as u32) {
                        set_spectral(&mut bmp);
                        get_color32(&bmp, &tex.palette, Some(0), 0, Some(SPECTRAL_EYES_PATCHED), SPECTRAL_ALPHA)
                    } else {
                        get_color32(&bmp, &tex.palette, Some(0), 0, None, 255)
                    };
                    let Ok(rgba) = rgba else { continue };
                    let key = TexKey::new(archive, r as u16, f as u16);
                    upload.push(TextureData::plain(key, rgba.width as u32, rgba.height as u32, rgba.colors));
                }
            }
            self.archives.insert(archive, RecordSizes::from_texture(&tex));
        }
        self.archives.get(&archive)
    }

    /// Run every mobile's clock `dt` seconds and pick its frame as seen from `camera`. New frames to upload go to
    /// `upload`; the result is the billboards to draw. A mobile the data cannot draw is skipped.
    pub fn update(
        &mut self,
        mobiles: &[Mobile],
        dt: f64,
        camera: [f32; 3],
        upload: &mut Vec<TextureData>,
    ) -> Vec<BillboardBatch> {
        let camera = camera.map(|v| v as f64);
        self.shown.retain(|id, _| mobiles.iter().any(|m| m.id == *id));
        let mut frames = Vec::with_capacity(mobiles.len());
        for m in mobiles {
            let archive = match m.kind {
                MobileKind::Monster { mobile_type, female } => match basics(mobile_type) {
                    Some(b) => b.archive(female),
                    None => continue,
                },
                MobileKind::Person { archive } => archive,
            };
            let Some(sizes) = self.archive(archive, upload).cloned() else { continue };
            let shown = self.shown.entry(m.id).or_insert_with(|| Shown {
                clock: match m.kind {
                    MobileKind::Monster { mobile_type, female } => Clock::Monster {
                        unit: Box::new(MobileUnit::new(
                            mobile_type,
                            basics(mobile_type).expect("found above").clone(),
                            sizes.clone(),
                            female,
                        )),
                        archive,
                    },
                    MobileKind::Person { archive } => Clock::Person(PersonSprite::new(archive, sizes.clone())),
                },
                anim: MobileAnim::Idle,
            });
            let feet = m.feet.map(|v| v as f64);
            let fresh = shown.anim != m.anim;
            shown.anim = m.anim;
            frames.push(match &mut shown.clock {
                Clock::Monster { unit, archive } => {
                    let pick = unit.update(dt, unit_intent(m.anim, fresh), m.yaw as f64, feet, camera);
                    SpriteFrame::mobile(*archive, pick, &sizes, unit.basics.behaviour, feet)
                }
                Clock::Person(p) => {
                    let pick = p.update(dt, m.anim != MobileAnim::Move, m.yaw as f64, feet, camera);
                    SpriteFrame::person(p.archive, pick, &sizes, feet)
                }
            });
        }
        batch(&frames)
    }
}

/// The server's animation as the clock's intent: a one-shot starts on the update its animation changes to it.
fn unit_intent(anim: MobileAnim, fresh: bool) -> dfo_mobiles::Intent {
    let mut i = dfo_mobiles::Intent { moving: anim == MobileAnim::Move, ..Default::default() };
    if fresh {
        match anim {
            MobileAnim::Attack { roll } => {
                i.striking = true;
                i.attack_roll = roll;
            }
            MobileAnim::Ranged => i.ranged_striking = true,
            MobileAnim::Cast => i.casting = true,
            MobileAnim::Hurt => i.hurting = true,
            MobileAnim::Idle | MobileAnim::Move => {}
        }
    }
    i
}

/// Frames that share a texture and a signed size share a batch, as the JS's billboard batches do.
fn batch(frames: &[SpriteFrame]) -> Vec<BillboardBatch> {
    let mut out: Vec<BillboardBatch> = Vec::new();
    for f in frames {
        let (texture, size) = (TexKey::new(f.archive, f.record, f.frame), f.signed_size());
        let base = f.base.map(|v| v as f32);
        match out.iter_mut().find(|b| b.texture == texture && b.size == size) {
            Some(b) => b.bases.push(base),
            None => out.push(BillboardBatch { texture, size, bases: vec![base] }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_shot_starts_only_on_its_first_update() {
        let fresh = unit_intent(MobileAnim::Attack { roll: 30 }, true);
        assert!(fresh.striking && fresh.attack_roll == 30 && !fresh.moving);
        assert!(!unit_intent(MobileAnim::Attack { roll: 30 }, false).striking);
        assert!(unit_intent(MobileAnim::Move, false).moving);
        assert!(unit_intent(MobileAnim::Hurt, true).hurting);
    }

    #[test]
    fn frames_sharing_a_picture_share_a_batch() {
        let f = |record, mirror, x| SpriteFrame {
            archive: 255,
            record,
            frame: 0,
            size: [1.0, 2.0],
            mirror,
            base: [x, 0.0, 0.0],
        };
        let b = batch(&[f(0, false, 1.0), f(0, false, 2.0), f(0, true, 3.0), f(1, false, 4.0)]);
        assert_eq!(b.len(), 3);
        assert_eq!(b[0].bases, vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
        assert_eq!(b[1].size, [-1.0, 2.0], "a mirrored frame is its own batch");
    }

    #[test]
    fn the_sample_mobiles_are_drawn_from_arena2() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let mut s = Sprites::new(Some(a));
        let m = |id, kind| Mobile { id, kind, anim: MobileAnim::Move, feet: [0.0, 0.0, id as f32], yaw: 0.0 };
        let mobiles = [
            m(1, MobileKind::Monster { mobile_type: 15, female: false }),
            m(2, MobileKind::Person { archive: dfo_mobiles::person_archive("Breton", false, 0) }),
        ];
        let mut up = Vec::new();
        let b = s.update(&mobiles, 0.1, [0.0, 1.7, -5.0], &mut up);
        assert_eq!(b.iter().map(|b| b.bases.len()).sum::<usize>(), 2);
        assert!(b.iter().all(|b| up.iter().any(|t| t.key == b.texture)), "every drawn frame uploaded");
        let n = up.len();
        s.update(&mobiles[..1], 0.1, [0.0, 1.7, -5.0], &mut up);
        assert_eq!(up.len(), n, "an archive is read once");
        assert_eq!(s.shown.len(), 1, "a mobile gone is forgotten");
    }
}
