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

/// One turn's billboards: the opaque ones go with the scene; a ghost's or wraith's draw in the blended phase.
pub struct Drawn {
    pub opaque: Vec<BillboardBatch>,
    pub spectral: Vec<BillboardBatch>,
    /// For each opaque batch, the mobile it alone holds when that mobile shows tells (its own batch, so a struck
    /// foe's red is its own: src/render/renderer.js gives each foe its batch).
    pub owners: Vec<Option<u64>>,
}

/// One mobile's picture clock.
enum Clock {
    Monster { unit: Box<MobileUnit>, archive: u16 },
    Person(PersonSprite),
}

struct Shown {
    clock: Clock,
    /// What the clock was made for: an id that changes kind gets a new one.
    kind: MobileKind,
}

pub struct Sprites {
    arena2: Option<PathBuf>,
    palette: Option<DfPalette>,
    /// Each archive's record sizes once its frames are read; None for one that could not be read.
    archives: HashMap<u16, Option<RecordSizes>>,
    shown: HashMap<u64, Shown>,
    /// Each mobile's animation as last seen, and a one-shot it changed to since the last rebuild: the rebuilds run
    /// at their own rate, and a blow that comes and goes between two of them still plays.
    seen: HashMap<u64, MobileAnim>,
    latched: HashMap<u64, MobileAnim>,
    /// pkg-dungeon: each peer's doll as drawn: its look's key, its texture record and its size.
    dolls: HashMap<String, (String, u16, [f64; 2], dfo_render::armory_pose::Figure)>,
    doll_seq: u16,
    /// pkg-dungeon: the dolls' textures replaced or left, for the client to let go.
    dolls_gone: Vec<TexKey>,
    /// Mobiles whose frame another clock counts (the gate's host on the relay's, gateBoss.js hostAct): by id, the
    /// frame and whether it loops over its record (bossFrame), in place of the unit's own clock's. Set by the client.
    pub pinned: HashMap<u64, (i64, bool)>,
}

/// pkg-dungeon: remotePlayers.js PEER_ARCHIVE: the peers' dolls' textures, an archive past every ARENA2 one.
const DOLL_ARCHIVE: u16 = 0xF000;

impl Sprites {
    pub fn new(arena2: Option<PathBuf>) -> Sprites {
        let palette = arena2.as_deref().and_then(|a| {
            let bytes = dfo_scene::build::read_arena2(a, "ART_PAL.COL").ok()?;
            DfPalette::from_file(&bytes, "ART_PAL.COL").ok()
        });
        Sprites {
            arena2,
            palette,
            archives: HashMap::new(),
            shown: HashMap::new(),
            seen: HashMap::new(),
            latched: HashMap::new(),
            dolls: HashMap::new(),
            doll_seq: 0,
            dolls_gone: Vec::new(),
            pinned: HashMap::new(),
        }
    }

    /// Note each mobile's animation; call it every time the world moves. A change to a one-shot is kept for the next
    /// rebuild.
    pub fn observe(&mut self, mobiles: &[Mobile]) {
        let here = |id: &u64| mobiles.iter().any(|m| m.id == *id);
        self.seen.retain(|id, _| here(id));
        self.latched.retain(|id, _| here(id));
        for m in mobiles {
            let last = self.seen.insert(m.id, m.anim);
            if last != Some(m.anim) && !matches!(m.anim, MobileAnim::Idle | MobileAnim::Move) {
                self.latched.insert(m.id, m.anim);
            }
        }
    }

    /// The archive's sizes, reading its frames into `upload` the first time.
    fn archive(&mut self, archive: u16, upload: &mut Vec<TextureData>) -> Option<&RecordSizes> {
        if !self.archives.contains_key(&archive) {
            let sizes = self.read_archive(archive, upload);
            self.archives.insert(archive, sizes);
        }
        self.archives.get(&archive)?.as_ref()
    }

    fn read_archive(&self, archive: u16, upload: &mut Vec<TextureData>) -> Option<RecordSizes> {
        let (arena2, palette) = (self.arena2.as_deref()?, self.palette.as_ref()?);
        let name = tex_name(archive as u32);
        let bytes = dfo_scene::build::read_arena2(arena2, &name).ok()?;
        let tex = TextureFile::load(&bytes, &name, Some(palette.clone())).ok()?;
        for r in 0..tex.record_count() {
            for f in 0..tex.frame_count(r) {
                let Ok(Some(mut bmp)) = tex.bitmap(r, f) else { continue };
                // src/scenes/dataPipeline.js uploadRecordFrame: a ghost's or wraith's frame takes the spectral remap.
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
        Some(RecordSizes::from_texture(&tex))
    }

    /// Run every mobile's clock `dt` seconds and pick its frame as seen from `camera`. New frames to upload go to
    /// `upload`; the result is the billboards to draw. A mobile the data cannot draw is skipped.
    /// `tells`: the mobiles whose batch carries tells (a hit flash, an elite's glow, a glint); each draws alone.
    pub fn update(
        &mut self,
        mobiles: &[Mobile],
        dt: f64,
        camera: [f32; 3],
        upload: &mut Vec<TextureData>,
        tells: &dyn Fn(u64) -> bool,
    ) -> Drawn {
        self.observe(mobiles);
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
            if self.shown.get(&m.id).is_some_and(|s| s.kind != m.kind) {
                self.shown.remove(&m.id);
            }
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
                kind: m.kind,
            });
            let feet = m.feet.map(|v| v as f64);
            let one_shot = self.latched.remove(&m.id);
            let own = tells(m.id).then_some(m.id);
            frames.push((
                own,
                match &mut shown.clock {
                    Clock::Monster { unit, archive } => {
                        let mut pick = unit.update(dt, unit_intent(m.anim, one_shot), m.yaw as f64, feet, camera);
                        if let Some(&(f, looping)) = self.pinned.get(&m.id) {
                            let n = i64::from(unit.frame_count(pick.record).max(1));
                            pick.frame = if looping { f.rem_euclid(n) } else { f.clamp(0, n - 1) } as i32;
                        }
                        SpriteFrame::mobile(*archive, pick, &sizes, unit.basics.behaviour, feet)
                    }
                    Clock::Person(p) => {
                        let pick = p.update(dt, m.anim != MobileAnim::Move, m.yaw as f64, feet, camera);
                        SpriteFrame::person(p.archive, pick, &sizes, feet)
                    }
                },
            ));
        }
        let (spectral, opaque): (Vec<_>, Vec<_>) =
            frames.into_iter().partition(|(_, f)| is_spectral_archive(f.archive as u32));
        let (opaque, owners) = batch(&opaque);
        Drawn { opaque, spectral: batch(&spectral).0, owners }
    }
}

impl Sprites {
    /// Still flats (pkg-worldhosts-interior: a room's people and treasure piles): each its record's first frame
    /// standing on its point, as a corpse's flat stands.
    pub fn still(&mut self, flats: &[(u16, u16, [f64; 3])], upload: &mut Vec<TextureData>) -> Vec<BillboardBatch> {
        let mut frames = Vec::with_capacity(flats.len());
        for &(archive, record, at) in flats {
            let Some(sizes) = self.archive(archive, upload).cloned() else { continue };
            frames.push((None, SpriteFrame::corpse(archive, record, &sizes, at)));
        }
        batch(&frames).0
    }

    /// pkg-dungeon: the peers as remotePlayers.js draws them by default: each its look's paper doll, the figure
    /// cropped, PEER_HEIGHT tall, standing at its feet. A doll is composed again when its look changes.
    pub fn dolls(
        &mut self,
        peers: &[(String, serde_json::Value, [f64; 3])],
        upload: &mut Vec<TextureData>,
    ) -> Vec<BillboardBatch> {
        const PEER_HEIGHT: f64 = dfo_motor::motor::CAPSULE_HEIGHT;
        let (Some(arena2), Some(pal)) = (self.arena2.clone(), self.palette.clone()) else { return Vec::new() };
        let gone = &mut self.dolls_gone;
        self.dolls.retain(|id, d| {
            let here = peers.iter().any(|p| &p.0 == id);
            if !here {
                gone.push(TexKey::new(DOLL_ARCHIVE, d.1, 0));
            }
            here
        });
        let mut frames = Vec::with_capacity(peers.len());
        for (id, look, feet) in peers {
            let p = crate::doll::peer_player(look);
            let key = format!("{:?}", crate::doll::doll_key(&p));
            if self.dolls.get(id).is_none_or(|d| d.0 != key) {
                let read = |n: &str| dfo_scene::build::read_arena2(&arena2, n).ok();
                let Ok(d) = crate::doll::compose_player(&read, &pal, &p, false) else { continue };
                let Some((rgba, w, h)) = crate::doll::figure(&d.image.rgba, d.image.width, d.image.height) else {
                    continue;
                };
                if let Some(old) = self.dolls.get(id) {
                    self.dolls_gone.push(TexKey::new(DOLL_ARCHIVE, old.1, 0));
                }
                self.doll_seq = self.doll_seq.wrapping_add(1);
                let size = [PEER_HEIGHT * f64::from(w) / f64::from(h), PEER_HEIGHT];
                let fig = doll_figure(&rgba, w as usize, h as usize, PEER_HEIGHT);
                upload.push(TextureData::plain(TexKey::new(DOLL_ARCHIVE, self.doll_seq, 0), w, h, rgba));
                self.dolls.insert(id.clone(), (key, self.doll_seq, size, fig));
            }
            let (_, record, size, _) = self.dolls[id];
            frames.push((
                None,
                SpriteFrame { archive: DOLL_ARCHIVE, record, frame: 0, size, mirror: false, base: *feet },
            ));
        }
        batch(&frames).0
    }

    /// pkg-dungeon: the peers drawn as dolls now, for the local play run.
    #[cfg(test)]
    pub fn dolls_shown(&self) -> usize {
        self.dolls.len()
    }

    /// pkg-dungeon: peer `id`'s figure as its doll is drawn (peerRiders.js `figureOf`), None while none is.
    pub fn figure_of(&self, id: &str) -> Option<&dfo_render::armory_pose::Figure> {
        self.dolls.get(id).map(|d| &d.3)
    }

    /// pkg-dungeon: the dolls' textures replaced or left since the last take.
    pub fn take_dolls_gone(&mut self) -> Vec<TexKey> {
        std::mem::take(&mut self.dolls_gone)
    }
}

/// pkg-dungeon: peerRiders.js `figureOf` for a doll: its quad stands on the feet (base 0, no shift), `tall` metres over
/// its `h` pixels, and the body's marks read off its picture (`rgba` top-down, as sprite_marks reads bottom-up).
fn doll_figure(rgba: &[u8], w: usize, h: usize, tall: f64) -> dfo_render::armory_pose::Figure {
    let colors: Vec<u32> = (0..h)
        .rev()
        .flat_map(|r| {
            rgba[r * w * 4..(r + 1) * w * 4].chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        })
        .collect();
    dfo_render::armory_pose::Figure {
        base: 0.0,
        mpp: tall / h.max(1) as f64,
        beast: false,
        marks: dfo_render::armory_pose::sprite_marks(&colors, w, h, true, 1.0),
        shift: Some(0.0),
    }
}

/// The server's animation as the clock's intent: `one_shot` is a blow, cast or hurt it changed to since the last
/// update, which starts on this one.
fn unit_intent(anim: MobileAnim, one_shot: Option<MobileAnim>) -> dfo_mobiles::Intent {
    let mut i = dfo_mobiles::Intent { moving: anim == MobileAnim::Move, ..Default::default() };
    if let Some(shot) = one_shot {
        match shot {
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

/// Frames that share a texture and a signed size share a batch, as the JS's billboard batches do; a frame with an
/// owner (a mobile showing tells) has its own. Answers the batches and each one's owner.
fn batch(frames: &[(Option<u64>, SpriteFrame)]) -> (Vec<BillboardBatch>, Vec<Option<u64>>) {
    let (mut out, mut owners): (Vec<BillboardBatch>, Vec<Option<u64>>) = (Vec::new(), Vec::new());
    for (own, f) in frames {
        let (texture, size) = (TexKey::new(f.archive, f.record, f.frame), f.signed_size());
        let base = f.base.map(|v| v as f32);
        let shared = (out.iter_mut().zip(&owners))
            .find(|(b, o)| own.is_none() && o.is_none() && b.texture == texture && b.size == size);
        match shared {
            Some((b, _)) => b.bases.push(base),
            None => {
                out.push(BillboardBatch { texture, size, bases: vec![base] });
                owners.push(*own);
            }
        }
    }
    (out, owners)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mob(id: u64, kind: MobileKind, anim: MobileAnim) -> Mobile {
        Mobile { id, kind, anim, feet: [0.0; 3], yaw: 0.0 }
    }
    const SKELETON: MobileKind = MobileKind::Monster { mobile_type: 15, female: false };

    #[test]
    fn a_blow_seen_between_rebuilds_is_kept_for_the_next() {
        let mut s = Sprites::new(None);
        s.observe(&[mob(1, SKELETON, MobileAnim::Move)]);
        s.observe(&[mob(1, SKELETON, MobileAnim::Hurt)]);
        s.observe(&[mob(1, SKELETON, MobileAnim::Idle)]);
        assert_eq!(s.latched.get(&1), Some(&MobileAnim::Hurt));
        s.observe(&[]);
        assert!(s.latched.is_empty() && s.seen.is_empty(), "a mobile gone is forgotten");
    }

    #[test]
    fn an_archive_that_cannot_be_read_is_not_read_again() {
        let mut s = Sprites::new(Some("/nonexistent".into()));
        let mut up = Vec::new();
        assert!(s.update(&[mob(1, SKELETON, MobileAnim::Idle)], 0.1, [0.0; 3], &mut up, &|_| false).opaque.is_empty());
        assert_eq!(s.archives.values().next(), Some(&None));
    }

    #[test]
    fn an_id_that_changes_kind_gets_a_new_clock() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let mut s = Sprites::new(Some(a));
        let mut up = Vec::new();
        s.update(&[mob(1, SKELETON, MobileAnim::Idle)], 0.1, [0.0, 1.7, -5.0], &mut up, &|_| false);
        let person = MobileKind::Person { archive: dfo_mobiles::person_archive("Nord", true, 1) };
        let b = s.update(&[mob(1, person, MobileAnim::Idle)], 0.1, [0.0, 1.7, -5.0], &mut up, &|_| false);
        assert_eq!(b.opaque[0].texture.archive, dfo_mobiles::person_archive("Nord", true, 1));
    }

    #[test]
    fn a_one_shot_starts_only_on_its_first_update() {
        let blow = MobileAnim::Attack { roll: 30 };
        let fresh = unit_intent(blow, Some(blow));
        assert!(fresh.striking && fresh.attack_roll == 30 && !fresh.moving);
        assert!(!unit_intent(blow, None).striking);
        assert!(unit_intent(MobileAnim::Move, None).moving);
        assert!(unit_intent(MobileAnim::Idle, Some(MobileAnim::Hurt)).hurting, "a hurt already over still plays");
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
        let b = batch(&[f(0, false, 1.0), f(0, false, 2.0), f(0, true, 3.0), f(1, false, 4.0)].map(|f| (None, f))).0;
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
            m(3, MobileKind::Monster { mobile_type: 18, female: false }),
        ];
        let mut up = Vec::new();
        let d = s.update(&mobiles, 0.1, [0.0, 1.7, -5.0], &mut up, &|_| false);
        assert_eq!(d.opaque.iter().map(|b| b.bases.len()).sum::<usize>(), 2);
        assert_eq!(d.spectral.len(), 1, "the ghost draws blended");
        let b: Vec<_> = d.opaque.iter().chain(&d.spectral).collect();
        assert!(b.iter().all(|b| up.iter().any(|t| t.key == b.texture)), "every drawn frame uploaded");
        assert!(d.owners.iter().all(Option::is_none));
        // Two of one kind side by side share a batch, unless one shows tells: then it draws alone.
        let twins = [mobiles[0], Mobile { id: 4, ..mobiles[0] }];
        assert_eq!(s.update(&twins, 0.0, [0.0, 1.7, -5.0], &mut up, &|_| false).opaque.len(), 1);
        let d = s.update(&twins, 0.0, [0.0, 1.7, -5.0], &mut up, &|id| id == 4);
        assert_eq!((d.opaque.len(), d.owners), (2, vec![None, Some(4)]));
        let n = up.len();
        s.update(&mobiles[..1], 0.1, [0.0, 1.7, -5.0], &mut up, &|_| false);
        assert_eq!(up.len(), n, "an archive is read once");
        assert_eq!(s.shown.len(), 1, "a mobile gone is forgotten");
    }

    #[test]
    fn a_dolls_figure_stands_on_its_feet_and_poses_a_kit() {
        // a solid body 20 px wide, 80 tall, in a 40 x 100 picture
        let (w, h) = (40usize, 100usize);
        let mut rgba = vec![0u8; w * h * 4];
        for y in 10..90 {
            for x in 10..30 {
                rgba[(y * w + x) * 4 + 3] = 255;
            }
        }
        let fig = doll_figure(&rgba, w, h, 1.8);
        assert!(fig.base == 0.0 && (fig.mpp - 0.018).abs() < 1e-12 && !fig.beast);
        let mut pose = dfo_render::armory_pose::Pose::default();
        assert!(dfo_render::armory_pose::pose_from_figure(&fig, &mut pose));
        assert!(pose.card, "a sprite's pose is a card's");
    }
}
