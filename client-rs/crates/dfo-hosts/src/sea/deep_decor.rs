//! Deep Waters' decorations as the engine stands them (src/scenes/deepWater/deepWatersDecor.js
//! `createUnderwaterDecorations`, `createDecorTextureSource`; src/scenes/deepWater/deepWatersFish.js `createFishPictures`): the work
//! queue that places a pixel's kelp and rocks ring by ring about the player, the pending batches that wait on their
//! pictures, the batch's groups as they stand, and the pictures' and the fish pictures' bookkeeping.
//!
//! Where a decoration stands is dfo-terrain's (`underwater::decorations::place_tile_decorations`); the GPU half is
//! dfo-render's `deep_waters` pass. The JS's promises become a pull model: the source says which archive files and
//! which pictures it wants, the host loads them on its own threads and hands each back (`file_landed`,
//! `picture_landed`).
//!
//! **Departure:** a pixel is an opaque `Entry` the world answers for (the JS's object identity).

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

use dfo_terrain::underwater::decorations::{
    authored_visual_height, clear_edge_black_pixels, decoration_cap, frames_per_second_of, populate_radius,
    uses_archive_animation, Placed, Rec, DECORATION_SCALE_MAX, DECORATION_SCALE_MIN, TEXTURE_106_FPS,
};

use super::deep::DECORATION_ARCHIVES;

/// DeepWaterPromoteTiming's bar: no decoration work in a frame the promote work spent more than a millisecond in.
pub const PROMOTE_BUDGET_MS: f64 = 1.0;

/// The mod's decoration settings (deepWatersDecorationSettings).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecorSettings {
    pub spawn: bool,
    pub radius: f64,
    pub frequency: f64,
    pub max_per_tile: f64,
}

/// Which picture a record stands with: the classic record's, a replacement, or an animated replacement's frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PictureKind {
    Archive,
    Replacement,
    Animated,
}

/// A replacement registered for a record: its billboard size (the classic size times its XML scale) and its frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Replacement {
    pub size: (f64, f64),
    pub frames: u32,
    pub animated: bool,
}

/// What the host read of an archive's TEXTURE file: each record's scaled size in metres (None for an empty record),
/// and each record's replacement (None for none, or with Asset Injection off).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DecorFile {
    pub sizes: Vec<Option<(f64, f64)>>,
    pub replacements: Vec<Option<Replacement>>,
}

/// A picture the source wants built: the record, which picture, and its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PictureAsk {
    pub rec: Rec,
    pub kind: PictureKind,
}

enum FileState {
    In(DecorFile),
    Failed,
    Wanted,
}

/// The decorations' pictures and sizes (createDecorTextureSource). `T` is the GPU picture (dfo-render's
/// `DecorTexture`), with its frame count.
pub struct DecorTextures<T> {
    files: HashMap<u32, FileState>,
    heights: HashMap<Rec, f64>,
    pictures: HashMap<PictureAsk, Option<(T, u32)>>,
    building: HashSet<PictureAsk>,
    asks: Vec<PictureAsk>,
}

impl<T: Clone> Default for DecorTextures<T> {
    fn default() -> Self {
        DecorTextures {
            files: HashMap::new(),
            heights: HashMap::new(),
            pictures: HashMap::new(),
            building: HashSet::new(),
            asks: Vec::new(),
        }
    }
}

impl<T: Clone> DecorTextures<T> {
    /// Every pool archive's file is in, or settled without one.
    pub fn ready(&self) -> bool {
        DECORATION_ARCHIVES.iter().all(|a| matches!(self.files.get(a), Some(FileState::In(_) | FileState::Failed)))
    }

    /// load: the pool archives asked once (an archive that will not load leaves its records unplaced).
    pub fn load(&mut self) {
        for a in DECORATION_ARCHIVES {
            self.files.entry(a).or_insert(FileState::Wanted);
        }
    }

    /// The archive files asked and not in yet: the host loads each and calls `file_landed`.
    pub fn wanted_files(&self) -> Vec<u32> {
        let mut out: Vec<u32> =
            self.files.iter().filter(|(_, s)| matches!(s, FileState::Wanted)).map(|(a, _)| *a).collect();
        out.sort_unstable();
        out
    }

    /// An archive's file landed (None: it will not load).
    pub fn file_landed(&mut self, archive: u32, file: Option<DecorFile>) {
        self.files.insert(archive, file.map_or(FileState::Failed, FileState::In));
    }

    fn file(&self, archive: u32) -> Option<&DecorFile> {
        match self.files.get(&archive) {
            Some(FileState::In(f)) => Some(f),
            _ => None,
        }
    }

    /// The record's file is in, or settled without one; else its load is asked once and the caller waits.
    fn file_in(&mut self, archive: u32) -> bool {
        match self.files.get(&archive) {
            Some(FileState::In(_) | FileState::Failed) => true,
            Some(FileState::Wanted) => false,
            None => {
                self.files.insert(archive, FileState::Wanted);
                false
            }
        }
    }

    /// The classic record's scaled size in metres, or None.
    pub fn scaled_size(&self, rec: Rec) -> Option<(f64, f64)> {
        let s = (*self.file(rec.archive)?.sizes.get(rec.record as usize)?)?;
        (s.0 > 0.0 && s.1 > 0.0).then_some(s)
    }

    /// The record's replacement: none before its file is in.
    pub fn replacement(&self, rec: Rec) -> Option<Replacement> {
        *self.file(rec.archive)?.replacements.get(rec.record as usize)?
    }

    /// kindOf: which picture a record stands with.
    pub fn kind_of(&self, rec: Rec) -> PictureKind {
        match self.replacement(rec) {
            None => PictureKind::Archive,
            Some(r) if uses_archive_animation(rec) && r.animated => PictureKind::Animated,
            Some(_) => PictureKind::Replacement,
        }
    }

    /// TryGetAuthoredDecorationVisualHeight, kept per record.
    pub fn visual_height(&mut self, rec: Rec) -> f64 {
        if let Some(h) = self.heights.get(&rec) {
            return *h;
        }
        let scaled = |r: Rec| self.scaled_size(r).map(|s| s.1);
        let rep = |r: Rec| self.replacement(r).map(|s| s.size.1);
        let h = authored_visual_height(rec, &scaled, Some(&rep));
        self.heights.insert(rec, h);
        h
    }

    /// The record's GPU picture of `kind`, once built (and its frame count).
    pub fn texture(&self, rec: Rec, kind: PictureKind) -> Option<(T, u32)> {
        self.pictures.get(&PictureAsk { rec, kind }).cloned().flatten()
    }

    /// The pictures asked and not built yet: the host makes each (`prepare_frames` over its frames, then the GPU
    /// texture) and calls `picture_landed`.
    pub fn take_asks(&mut self) -> Vec<PictureAsk> {
        std::mem::take(&mut self.asks)
    }

    /// A picture built (None: it could not be).
    pub fn picture_landed(&mut self, ask: PictureAsk, picture: Option<(T, u32)>) {
        self.building.remove(&ask);
        self.pictures.insert(ask, picture);
    }

    /// PumpArchiveWarmup: while any picture of the pending batch is not on the GPU it waits (true); every missing
    /// one is asked at once. `warm` is how far the batch is warm already.
    fn warm(&mut self, positions: &[Placed], warm: &mut usize) -> bool {
        let mut busy = false;
        for p in &positions[*warm..] {
            if !self.file_in(p.rec.archive) {
                busy = true;
                continue;
            }
            let ask = PictureAsk { rec: p.rec, kind: self.kind_of(p.rec) };
            if self.pictures.contains_key(&ask) {
                continue;
            }
            busy = true;
            if self.building.insert(ask) {
                self.asks.push(ask);
            }
        }
        if !busy {
            *warm = positions.len();
        }
        busy
    }
}

/// framesOf's cleaning (GetEdgeCleanedTexture): every frame but an animated replacement's. True when a frame changed.
pub fn prepare_frames(kind: PictureKind, frames: &mut [(usize, usize, &mut [u8])]) -> bool {
    if kind == PictureKind::Animated {
        return false;
    }
    let mut changed = false;
    for (w, h, data) in frames.iter_mut() {
        changed |= clear_edge_black_pixels(*w, *h, data);
    }
    changed
}

/// A billboard as it stands (dfo-render `deep_waters::Billboard`'s fields, pixel-local).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoodBillboard {
    pub centre: [f64; 3],
    pub width: f64,
    pub height: f64,
    pub start: f64,
}

/// A group of a batch: one picture, its clock and its facing (0 the batch's, 1 a DaggerfallBillboard's).
#[derive(Clone, Debug, PartialEq)]
pub struct StoodGroup<T> {
    pub key: String,
    pub texture: T,
    pub frames: u32,
    pub fps: f64,
    pub born: f64,
    pub facing: u32,
    pub billboards: Vec<StoodBillboard>,
}

/// standPlacements: the kept placements stood in groups by picture, in the order each group was first met. A record
/// without its picture or size is skipped. `roll` the unseeded engine random.
pub fn stand_placements<T: Clone>(
    textures: &DecorTextures<T>,
    positions: &[Placed],
    born: f64,
    roll: &mut dyn FnMut() -> f64,
) -> Vec<StoodGroup<T>> {
    let mut groups: Vec<StoodGroup<T>> = Vec::new();
    let mut push = |key: String, tex: Option<(T, u32)>, fps: f64, facing: u32, b: StoodBillboard| {
        let Some((texture, frames)) = tex else { return };
        match groups.iter_mut().find(|g| g.key == key) {
            Some(g) => g.billboards.push(b),
            None => groups.push(StoodGroup { key, texture, frames, fps, born, facing, billboards: vec![b] }),
        }
    };
    for p in positions {
        let rec = p.rec;
        let at = p.local;
        let key = format!("{}_{}", rec.archive, rec.record);
        let rep = textures.replacement(rec);
        match rep {
            Some(r) if uses_archive_animation(rec) && r.animated => {
                // a DaggerfallBillboard each, centred on the point, turned as one turns
                let scale = DECORATION_SCALE_MIN + roll() * (DECORATION_SCALE_MAX - DECORATION_SCALE_MIN);
                let (w, h) = (r.size.0 * scale, r.size.1 * scale);
                let tex = textures.texture(rec, PictureKind::Animated);
                let fps = f64::from(TEXTURE_106_FPS).round().max(1.0);
                push(format!("{key}#ra"), tex, fps, 1, StoodBillboard { centre: at, width: w, height: h, start: 0.0 });
            }
            Some(r) => {
                // its base on the point, a random scale, still
                let scale = DECORATION_SCALE_MIN + roll() * (DECORATION_SCALE_MAX - DECORATION_SCALE_MIN);
                let (w, h) = (r.size.0 * scale, r.size.1 * scale);
                let tex = textures.texture(rec, PictureKind::Replacement);
                let centre = [at[0], at[1] + h * 0.5, at[2]];
                push(format!("{key}#r"), tex, 0.0, 0, StoodBillboard { centre, width: w, height: h, start: 0.0 });
            }
            None => {
                // DaggerfallBillboardBatch.AddItem: the record's size, its base on the point, RandomStartFrame
                let (Some((w, h)), Some(tex)) =
                    (textures.scaled_size(rec), textures.texture(rec, PictureKind::Archive))
                else {
                    continue;
                };
                let start = (roll() * f64::from(tex.1)).floor();
                let centre = [at[0], at[1] + h * 0.5, at[2]];
                let fps = f64::from(frames_per_second_of(rec.archive));
                push(key, Some(tex), fps, 0, StoodBillboard { centre, width: w, height: h, start });
            }
        }
    }
    groups.retain(|g| !g.billboards.is_empty());
    groups
}

/// What the queue asks of the streaming world and the GPU.
pub trait DecorWorld {
    /// A built pixel (StreamingWorld's terrain entry).
    type Entry: Copy + Eq + Hash;
    /// A batch on the GPU.
    type Handle;
    /// The texture handle the groups carry.
    type Texture: Clone;
    /// GetTerrainFromPixel.
    fn terrain_at(&self, x: i32, y: i32) -> Option<Self::Entry>;
    /// PlayerGPS.CurrentMapPixel.
    fn current_pixel(&self) -> Option<(i32, i32)>;
    /// The entry's pixel, None once it is gone or has no heightmap.
    fn pixel(&self, e: Self::Entry) -> Option<(i32, i32)>;
    /// The pixel's built floor's version, 0 for none.
    fn floor_version(&self, e: Self::Entry) -> u32;
    /// PopulateTile's placement (dfo-terrain `place_tile_decorations` over the pixel's heightmap and floor): None
    /// when the roll gave no pass.
    fn place(
        &self,
        e: Self::Entry,
        frequency: f64,
        cap: i32,
        height: &mut dyn FnMut(Rec) -> f64,
    ) -> Option<Vec<Placed>>;
    /// A pixel-local point in the world (the suppressors' question).
    fn world_point(&self, e: Self::Entry, local: [f64; 3]) -> [f64; 3];
    /// A batch on the GPU, or None.
    fn create(&mut self, e: Self::Entry, groups: Vec<StoodGroup<Self::Texture>>) -> Option<Self::Handle>;
    fn destroy(&mut self, h: Self::Handle);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Marker {
    px: i32,
    py: i32,
    version: u32,
}

struct Pending<E> {
    entry: E,
    px: i32,
    py: i32,
    version: u32,
    positions: Vec<Placed>,
    warm: usize,
}

/// A ShouldSuppressDecoration subscriber: true drops the point.
pub type Suppressor<E> = Box<dyn Fn(E, [f64; 3]) -> bool>;

/// createUnderwaterDecorations: the queue, the pending batches, the markers and the stood batches.
pub struct UnderwaterDecorations<W: DecorWorld> {
    queue: VecDeque<W::Entry>,
    queued: HashSet<W::Entry>,
    pending: VecDeque<Pending<W::Entry>>,
    markers: HashMap<W::Entry, Marker>,
    batches: HashMap<W::Entry, W::Handle>,
    suppressors: Vec<(u64, Suppressor<W::Entry>)>,
    next_suppressor: u64,
    pub textures: DecorTextures<W::Texture>,
}

impl<W: DecorWorld> Default for UnderwaterDecorations<W> {
    fn default() -> Self {
        UnderwaterDecorations {
            queue: VecDeque::new(),
            queued: HashSet::new(),
            pending: VecDeque::new(),
            markers: HashMap::new(),
            batches: HashMap::new(),
            suppressors: Vec::new(),
            next_suppressor: 0,
            textures: DecorTextures::default(),
        }
    }
}

/// The frame's gates: DeepWaterRuntime's light and heavy work, and the promote work this frame (ms).
#[derive(Clone, Copy, Debug)]
pub struct DecorGates {
    pub light: bool,
    pub heavy: bool,
    pub promote_ms: f64,
}

impl<W: DecorWorld> UnderwaterDecorations<W> {
    fn enqueue(&mut self, e: W::Entry) {
        if self.queued.insert(e) {
            self.queue.push_back(e);
        }
    }

    fn within_radius(&self, w: &W, e: W::Entry, s: &DecorSettings) -> bool {
        let (Some(c), Some(p)) = (w.current_pixel(), w.pixel(e)) else { return true };
        let r = populate_radius(s.radius);
        (p.0 - c.0).abs() <= r && (p.1 - c.1).abs() <= r
    }

    fn remove(&mut self, w: &mut W, e: W::Entry) {
        if let Some(h) = self.batches.remove(&e) {
            w.destroy(h);
        }
    }

    fn mark_current(&mut self, w: &W, e: W::Entry) {
        if let Some((px, py)) = w.pixel(e) {
            self.markers.insert(e, Marker { px, py, version: w.floor_version(e) });
        }
    }

    fn is_current_decoration(&self, w: &W, e: W::Entry) -> bool {
        let Some(m) = self.markers.get(&e) else { return false };
        w.pixel(e) == Some((m.px, m.py)) && m.version == w.floor_version(e)
    }

    /// ShouldPreservePlayerTileDecorations: the player's own pixel keeps the batch it has.
    fn preserve_player_tile(&self, w: &W, e: W::Entry) -> bool {
        w.current_pixel().is_some() && w.pixel(e) == w.current_pixel() && self.batches.contains_key(&e)
    }

    /// EnqueueAroundMapPixel: ring by ring out to the radius.
    fn enqueue_around(&mut self, w: &W, pixel: (i32, i32), s: &DecorSettings) {
        let r = populate_radius(s.radius);
        for i in 0..=r {
            for j in -i..=i {
                for k in -i..=i {
                    if j.abs().max(k.abs()) != i {
                        continue;
                    }
                    if let Some(e) = w.terrain_at(pixel.0 + j, pixel.1 + k) {
                        self.enqueue(e);
                    }
                }
            }
        }
    }

    fn populate(&mut self, w: &W, e: W::Entry, s: &DecorSettings) {
        let textures = &mut self.textures;
        let placed = w.place(e, s.frequency, decoration_cap(s.max_per_tile), &mut |r| textures.visual_height(r));
        let Some(positions) = placed else {
            self.mark_current(w, e);
            return;
        };
        let Some((px, py)) = w.pixel(e) else { return };
        if !positions.is_empty() {
            self.pending.push_back(Pending { entry: e, px, py, version: w.floor_version(e), positions, warm: 0 });
        }
    }

    fn pending_current(w: &W, b: &Pending<W::Entry>) -> bool {
        !b.positions.is_empty()
            && w.pixel(b.entry) == Some((b.px, b.py))
            && w.floor_version(b.entry) == b.version
            && b.version > 0
    }

    /// FilterPlacements: every subscriber asked of every point; any true drops it.
    pub fn filter(&self, w: &W, e: W::Entry, positions: &mut Vec<Placed>) {
        if self.suppressors.is_empty() {
            return;
        }
        positions.retain(|p| {
            let at = w.world_point(e, p.local);
            !self.suppressors.iter().fold(false, |drop, (_, f)| f(e, at) || drop)
        });
    }

    /// ShouldSuppressDecoration's `+=`; the id is the `-=`'s.
    pub fn on_should_suppress(&mut self, f: Suppressor<W::Entry>) -> u64 {
        self.next_suppressor += 1;
        self.suppressors.push((self.next_suppressor, f));
        self.next_suppressor
    }

    pub fn off_should_suppress(&mut self, id: u64) {
        self.suppressors.retain(|(i, _)| *i != id);
    }

    /// Spawn: the filtered placements stood, None for none.
    pub fn spawn(
        &self,
        w: &mut W,
        e: W::Entry,
        mut positions: Vec<Placed>,
        now: f64,
        roll: &mut dyn FnMut() -> f64,
    ) -> Option<W::Handle> {
        self.filter(w, e, &mut positions);
        if positions.is_empty() {
            return None;
        }
        let groups = stand_placements(&self.textures, &positions, now, roll);
        if groups.is_empty() {
            return None;
        }
        w.create(e, groups)
    }

    /// ProcessPendingBatch: one batch stood a frame (true: the frame's decoration work is spent).
    fn process_pending(&mut self, w: &mut W, s: &DecorSettings, now: f64, roll: &mut dyn FnMut() -> f64) -> bool {
        while let Some(b) = self.pending.front() {
            let e = b.entry;
            if !Self::pending_current(w, b) || (s.spawn && self.preserve_player_tile(w, e)) {
                self.pending.pop_front();
                continue;
            }
            if !s.spawn {
                self.pending.pop_front();
                self.remove(w, e);
                self.markers.remove(&e);
                continue;
            }
            let b = self.pending.front_mut().expect("front");
            if self.textures.warm(&b.positions, &mut b.warm) {
                return true;
            }
            let b = self.pending.pop_front().expect("front");
            self.remove(w, e);
            if let Some(h) = self.spawn(w, e, b.positions, now, roll) {
                self.batches.insert(e, h);
            }
            self.mark_current(w, e);
            return true;
        }
        false
    }

    /// ProcessWorkQueue: once a frame.
    pub fn process(&mut self, w: &mut W, s: &DecorSettings, g: DecorGates, now: f64, roll: &mut dyn FnMut() -> f64) {
        if !g.heavy || g.promote_ms > PROMOTE_BUDGET_MS || self.process_pending(w, s, now, roll) {
            return;
        }
        if !self.textures.ready() {
            self.textures.load();
            return;
        }
        let mut placed = 0;
        while placed < 1 {
            let Some(e) = self.queue.pop_front() else { break };
            self.queued.remove(&e);
            if w.pixel(e).is_none() {
                continue;
            }
            if !s.spawn {
                self.remove(w, e);
                self.markers.remove(&e);
            } else if w.floor_version(e) > 0 && !self.preserve_player_tile(w, e) && !self.is_current_decoration(w, e) {
                self.populate(w, e, s);
                placed += 1;
            }
        }
    }

    /// RefreshPlayerArea: the player's pixel and its rings.
    pub fn refresh_player_area(&mut self, w: &W, s: &DecorSettings, g: DecorGates) {
        if let (true, Some(c)) = (g.light, w.current_pixel()) {
            self.enqueue_around(w, c, s);
        }
    }

    /// RefreshLoadedTile: this pixel's decorations gone and asked again.
    pub fn refresh_loaded_tile(&mut self, w: &mut W, e: W::Entry) {
        self.remove(w, e);
        self.markers.remove(&e);
        self.enqueue(e);
    }

    /// HandlePromote: a stale marker cleared; within the radius, queued.
    pub fn on_promote(&mut self, w: &mut W, e: W::Entry, s: &DecorSettings, g: DecorGates) {
        if !g.light {
            return;
        }
        if let Some(m) = self.markers.get(&e).copied() {
            if w.pixel(e) != Some((m.px, m.py)) {
                self.remove(w, e);
                self.markers.remove(&e);
            }
        }
        if self.within_radius(w, e, s) {
            self.enqueue(e);
        }
    }

    /// HandleFloorRefreshed.
    pub fn on_floor_refreshed(&mut self, w: &W, e: W::Entry, s: &DecorSettings, g: DecorGates) {
        if g.light && self.within_radius(w, e, s) {
            self.enqueue(e);
        }
    }

    /// HandleMapPixelChanged.
    pub fn on_map_pixel_changed(&mut self, w: &W, pixel: (i32, i32), s: &DecorSettings, g: DecorGates) {
        if g.light {
            self.enqueue_around(w, pixel, s);
        }
    }

    /// The pixel left the world: its batch goes with it.
    pub fn destroyed(&mut self, w: &mut W, e: W::Entry) {
        self.remove(w, e);
        self.markers.remove(&e);
        if self.queued.remove(&e) {
            self.queue.retain(|q| *q != e);
        }
        self.pending.retain(|p| p.entry != e);
    }

    /// ResetRuntimeState: the queues emptied, every batch and marker gone.
    pub fn reset(&mut self, w: &mut W) {
        self.queue.clear();
        self.queued.clear();
        self.pending.clear();
        for (_, h) in self.batches.drain() {
            w.destroy(h);
        }
        self.markers.clear();
    }

    /// The drawn batch of a pixel.
    pub fn batch_of(&self, e: W::Entry) -> Option<&W::Handle> {
        self.batches.get(&e)
    }

    pub fn pending_work_count(&self) -> usize {
        self.queue.len() + self.pending.len()
    }

    pub fn pending_batch_count(&self) -> usize {
        self.pending.len()
    }

    /// Whether the pixel's decorations were stood for the floor it has now.
    pub fn is_marked_current(&self, w: &W, e: W::Entry) -> bool {
        self.is_current_decoration(w, e)
    }
}

/// createFishPictures' frame: a top-down picture turned to the GPU's rows (bottom-up, as the JS uploads it) and
/// edge-cleaned.
pub fn fish_frame(width: usize, height: usize, top_down: &[u8]) -> Vec<u8> {
    let row = width * 4;
    let mut rows = Vec::with_capacity(row * height);
    for y in 0..height {
        let src = (height - 1 - y) * row;
        rows.extend_from_slice(&top_down[src..src + row]);
    }
    clear_edge_black_pixels(width, height, &mut rows);
    rows
}

/// createFishPictures: each species' picture, loaded once; a species whose picture fails never spawns. Species are
/// the catalog's indices (the catalog is the rules thread's).
pub struct FishPictures<T> {
    textures: HashMap<usize, T>,
    failed: HashSet<usize>,
    started: bool,
}

impl<T: Clone> Default for FishPictures<T> {
    fn default() -> Self {
        FishPictures { textures: HashMap::new(), failed: HashSet::new(), started: false }
    }
}

impl<T: Clone> FishPictures<T> {
    /// start: true the first time (the host then loads every species' picture), false after.
    pub fn start(&mut self) -> bool {
        !std::mem::replace(&mut self.started, true)
    }
    /// A species' picture landed (None: it failed, and the species will not spawn).
    pub fn landed(&mut self, species: usize, picture: Option<T>) {
        match picture {
            Some(t) => {
                self.textures.insert(species, t);
            }
            None => {
                self.failed.insert(species);
            }
        }
    }
    pub fn loaded(&self, species: usize) -> bool {
        self.textures.contains_key(&species)
    }
    pub fn texture(&self, species: usize) -> Option<T> {
        self.textures.get(&species).cloned()
    }
    /// BuildSpawnableCache: the species with a weight and a picture, in the catalog's order.
    pub fn spawnable(&self, weights: &[f64]) -> Vec<usize> {
        (0..weights.len()).filter(|&s| weights[s] > 0.0 && self.textures.contains_key(&s)).collect()
    }
    pub fn failed(&self) -> usize {
        self.failed.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(archive: u32, record: u32) -> Rec {
        Rec { archive, record }
    }

    fn file(n: usize, size: (f64, f64)) -> DecorFile {
        DecorFile { sizes: vec![Some(size); n], replacements: vec![None; n] }
    }

    /// A world of pixels by id, each its own pixel, floors built at version 1.
    #[derive(Default)]
    struct World {
        here: (i32, i32),
        built: Vec<(i32, i32)>,
        made: Vec<(u32, Vec<StoodGroup<&'static str>>)>,
        freed: usize,
        place: Vec<Placed>,
    }

    impl DecorWorld for World {
        type Entry = u32;
        type Handle = u32;
        type Texture = &'static str;
        fn terrain_at(&self, x: i32, y: i32) -> Option<u32> {
            self.built.iter().position(|p| *p == (x, y)).map(|i| i as u32)
        }
        fn current_pixel(&self) -> Option<(i32, i32)> {
            Some(self.here)
        }
        fn pixel(&self, e: u32) -> Option<(i32, i32)> {
            self.built.get(e as usize).copied()
        }
        fn floor_version(&self, _: u32) -> u32 {
            1
        }
        fn place(&self, _: u32, _: f64, _: i32, h: &mut dyn FnMut(Rec) -> f64) -> Option<Vec<Placed>> {
            Some(self.place.iter().copied().filter(|p| h(p.rec) > 0.0).collect())
        }
        fn world_point(&self, _: u32, l: [f64; 3]) -> [f64; 3] {
            l
        }
        fn create(&mut self, e: u32, g: Vec<StoodGroup<&'static str>>) -> Option<u32> {
            self.made.push((e, g));
            Some(e)
        }
        fn destroy(&mut self, _: u32) {
            self.freed += 1;
        }
    }

    const S: DecorSettings = DecorSettings { spawn: true, radius: 1.0, frequency: 1.0, max_per_tile: 100.0 };
    const G: DecorGates = DecorGates { light: true, heavy: true, promote_ms: 0.0 };

    #[test]
    fn the_rings_queue_nearest_first_and_a_batch_waits_on_its_files_and_pictures() {
        let mut w = World {
            here: (5, 5),
            built: vec![(6, 6), (5, 5), (9, 9)],
            place: vec![Placed { rec: rec(105, 0), local: [1.0, 2.0, 3.0] }],
            ..World::default()
        };
        let mut d: UnderwaterDecorations<World> = UnderwaterDecorations::default();
        d.refresh_player_area(&w, &S, G);
        assert_eq!(
            d.queue.iter().copied().collect::<Vec<_>>(),
            vec![1, 0],
            "the player's pixel, then ring 1; (9, 9) out"
        );
        let mut roll = || 0.5;
        d.process(&mut w, &S, G, 0.0, &mut roll);
        assert_eq!(d.textures.wanted_files().len(), DECORATION_ARCHIVES.len(), "the archives first");
        for a in DECORATION_ARCHIVES {
            d.textures.file_landed(a, Some(file(4, (1.0, 2.0))));
        }
        d.process(&mut w, &S, G, 0.0, &mut roll);
        assert_eq!(d.pending_batch_count(), 1);
        d.process(&mut w, &S, G, 0.0, &mut roll);
        let asks = d.textures.take_asks();
        assert_eq!(asks, vec![PictureAsk { rec: rec(105, 0), kind: PictureKind::Archive }]);
        d.textures.picture_landed(asks[0], Some(("kelp", 4)));
        d.process(&mut w, &S, G, 7.0, &mut roll);
        let (e, groups) = &w.made[0];
        assert_eq!(*e, 1);
        assert_eq!(groups[0].key, "105_0");
        // its base on the point: the centre half its height up; the start frame floor(0.5 x 4)
        assert_eq!(
            groups[0].billboards[0],
            StoodBillboard { centre: [1.0, 3.0, 3.0], width: 1.0, height: 2.0, start: 2.0 }
        );
        assert_eq!((groups[0].born, groups[0].fps), (7.0, f64::from(frames_per_second_of(105))));
        assert!(d.is_marked_current(&w, 1));
        d.destroyed(&mut w, 1);
        assert_eq!(w.freed, 1);
    }

    #[test]
    fn a_replacement_stands_scaled_and_an_animated_one_turns_with_the_camera() {
        let mut t: DecorTextures<&str> = DecorTextures::default();
        let mut f = file(4, (1.0, 1.0));
        f.replacements[1] = Some(Replacement { size: (2.0, 4.0), frames: 1, animated: false });
        t.file_landed(105, Some(f));
        let mut f106 = file(4, (1.0, 1.0));
        f106.replacements[2] = Some(Replacement { size: (1.0, 1.0), frames: 3, animated: true });
        t.file_landed(106, Some(f106));
        assert_eq!(t.kind_of(rec(105, 0)), PictureKind::Archive);
        assert_eq!(t.kind_of(rec(105, 1)), PictureKind::Replacement);
        assert_eq!(t.kind_of(rec(106, 2)), PictureKind::Animated);
        t.picture_landed(PictureAsk { rec: rec(105, 1), kind: PictureKind::Replacement }, Some(("r", 1)));
        t.picture_landed(PictureAsk { rec: rec(106, 2), kind: PictureKind::Animated }, Some(("a", 3)));
        let at = [0.0, 10.0, 0.0];
        let ps = [Placed { rec: rec(105, 1), local: at }, Placed { rec: rec(106, 2), local: at }];
        let g = stand_placements(&t, &ps, 1.0, &mut || 0.0);
        assert_eq!(g[0].key, "105_1#r");
        assert_eq!(
            g[0].billboards[0],
            StoodBillboard { centre: [0.0, 11.4, 0.0], width: 1.4, height: 2.8, start: 0.0 }
        );
        assert_eq!((g[1].key.as_str(), g[1].facing, g[1].fps), ("106_2#ra", 1, 5.0));
        assert_eq!(g[1].billboards[0].centre, at);
    }

    #[test]
    fn a_fish_picture_is_turned_bottom_up() {
        let mut px = vec![200u8; 2 * 3 * 4];
        px[..8].copy_from_slice(&[100, 2, 3, 255, 4, 5, 60, 255]);
        let out = fish_frame(2, 3, &px);
        assert_eq!(&out[16..24], &[100, 2, 3, 255, 4, 5, 60, 255]);
        let mut p: FishPictures<u8> = FishPictures::default();
        assert!(p.start());
        assert!(!p.start());
        p.landed(0, Some(9));
        p.landed(1, None);
        assert_eq!(p.spawnable(&[1.0, 1.0, 0.0]), vec![0]);
        assert_eq!(p.failed(), 1);
    }
}
