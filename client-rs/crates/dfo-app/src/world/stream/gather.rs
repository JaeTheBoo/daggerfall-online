//! The gathering nodes on the streamed ground (src/scenes/gatherHost.js `stand`, `tick` and `marks`, with
//! professionsHost.js's kinds: herbHost.js, mineHost.js, treeHost.js, huntHost.js, fishHost.js): every built pixel is
//! offered to the profession book's ground as a [`StoodPixel`]; when the book's word moves (dfo-net `prof_ground`'s
//! `GatherGround`, through `WorldSource::gather_ground`), each pixel's node table is stood by dfo-rulesg
//! `gather_stand::pixel_nodes` on the pixel's ground, the nodes taken today left out; the nodes nearest the eye are
//! marked (dfo-hosts `land::gather_host::node_marks`) as glow quads. A felled tree's own flat sinks from the ground and
//! its stump stands where it grew (treeHost.js `stood`, `goneFlatsOf`); a tree felled while the player stands there
//! lays its logs at its foot, away from the player, taken when walked over (treeHost.js `felled`, dfo-rulesq
//! `tree_fall`).
//!
//! Nothing here decides a yield or a take: the service rolls and counts every harvest. Offline the book never opens
//! and nothing stands, as in the JS.
//!
//! A tree node stands on one of the pixel's nature flats that DFU's tree records name (pixelBuild.js's `pixelTrees`,
//! group '' and no woods share, as the DFU scatter's).
//!
//! Departures, named: no rocks (the pixel's rock pieces are not kept), so a node is never kept out of one; the
//! forests' and the jungle's own trees are not laid, so only DFU's scatter's trees stand nodes; no verge (roads); the town's rect is the scene's own town's only; the jungle word is the Bay's Bantha field
//! (src/world/tamriel/tamrielBiomes.js tamrielBiomeAt is not ported). A patch's plant and a vein's or boulder's ore
//! stand as item flats (`node_flats`), unwashed.

use std::collections::HashMap;

use dfo_hosts::land::gather::stump_record;
use dfo_hosts::land::gather_host::{node_marks, MarkCandidate, NODE_MARK_MAX, NODE_MARK_SIZE};
use dfo_net::prof_ground::{GatherGround, StoodPixel};
use dfo_render::{BillboardBatch, TexKey};
use dfo_rulesg::gather_stand::{pixel_nodes, ForestFlat, GatherNode, LocationRect, PixelEntry, Terrain};
use dfo_rulesg::node_law::Ground;
use dfo_rulesq::tree_fall::{LogsAsk, LogsLaid, TreeFalls, LOGS_RECORD};
use dfo_terrain::floracover::is_tree_record;
use dfo_trades::professions::materials::mined_material;

use crate::hosts::gather::haul::rules;

use super::{BuiltPixel, PixelHost};
use crate::world::TextureData;

/// The marks' glow (gatherHost.js NODE_MARK's warm gold).
const MARK_KEY: TexKey = TexKey::new(9105, 0, 0);
const MARK_RGBA: [u8; 4] = [255, 214, 110, 200];

/// The item flats' archive the herb patches, veins and boulders draw from (herbHost.js HERB_FLAT_ARCHIVE, mineHost.js
/// ORE_FLAT_ARCHIVE).
pub const NODE_FLAT_ARCHIVE: u16 = dfo_hosts::land::gather::ORE_FLAT_ARCHIVE;

/// The kinds' `gone` (herbHost.js, mineHost.js, treeHost.js, fishHost.js): the book's `taken` names a node by the
/// harvest it gave (`"<node>|<harvest>"`), so a patch is gone once both its herbs and its food are.
fn gone(n: &GatherNode, taken: &[String]) -> bool {
    let t = |h: &str| taken.iter().any(|x| x.strip_prefix(n.key.as_str()).and_then(|r| r.strip_prefix('|')) == Some(h));
    match (n.kind, n.what) {
        ("herb", _) => t("herbs") && t("food"),
        ("mine", Some("boulder")) => t("stone"),
        ("mine", _) => t("ore"),
        ("tree", _) => t("logs"),
        _ => t("fish"),
    }
}

/// The felled trees by node key: pixel key, archive, scene base.
type FellKeys = HashMap<String, (u32, u16, [f32; 3], u32)>;

/// A tree falling (treeHost.js `felled`'s batch with its `tip`): its flat's archive and record, its root in the scene,
/// the way it falls (x, z) and its angle now (radians, flat at FALL_ANGLE).
#[derive(Clone, Debug, PartialEq)]
pub struct Tipping {
    pub batch: u64,
    pub archive: u16,
    pub record: u32,
    pub root: [f32; 3],
    pub way: [f64; 2],
    pub angle: f64,
}

/// What the host reads of a built pixel through the ground: its samples and tile bytes, and the town rect standing on
/// it (tiles, inclusive).
pub struct PixelLand<'a> {
    pub samples: &'a [f32],
    pub tiles: &'a [u8],
    pub rect: Option<dfo_terrain::location::LocationRect>,
    /// Its nature flats: archive (the climate's base set), record and scene position.
    pub flats: &'a [(u16, u32, [f32; 3])],
}

/// A pixel's world climate and its Bay region, read once a pixel.
pub type Climate<'a> = &'a dyn Fn((i32, i32)) -> Option<(i32, Option<i32>)>;

/// One built pixel: its corner in the scene, its land once read, and its nodes.
struct Stood {
    pixel: (i32, i32),
    corner: [f32; 2],
    land: Option<(i32, Option<i32>, bool)>,
    nodes: Vec<GatherNode>,
}

/// The gathering host on the stream.
#[derive(Default)]
pub struct GatherStand {
    /// The book's ground this frame (the source's `gather_ground`), None offline.
    pub ground: Option<GatherGround>,
    pixels: HashMap<u32, Stood>,
    /// The ground's generation, day and taken count the nodes were stood at, and whether the pixels moved since (a
    /// harvest's answer grows the book's taken without a new generation).
    stood_at: Option<(u64, f64, usize)>,
    moved: bool,
    /// The marks drawn, by node key.
    marked: Vec<String>,
    marks: Option<BillboardBatch>,
    sent: bool,
    /// The felled trees' nature flats (archive, record, scene base), and whether they or the nodes standing moved since
    /// the last frame.
    felled: Vec<(u16, u32, [f32; 3])>,
    felled_moved: bool,
    /// The felled trees by node key (pixel key, archive, scene base) as last stood, once a place has stood them.
    fell_keys: Option<FellKeys>,
    /// The falls and their logs (treeHost.js `felled`), the logs waiting on their picture (with their archive), the
    /// logs laid (batch, pixel key, archive, scene point), and the batch ids made.
    falls: TreeFalls,
    asks: Vec<(LogsAsk, u16)>,
    logs: Vec<(u64, u32, u16, [f32; 3])>,
    batches: u64,
    /// The trees falling now, each tipped by the falls' frame.
    tipping: Vec<Tipping>,
    /// The node a blow works now (its key): drawn apart, cracked, while its act plays.
    struck: Option<String>,
}

impl PixelHost for GatherStand {
    fn built(&mut self, b: &BuiltPixel) {
        let (x, y) = dfo_travel::world::world_pixel_of_key(b.key as i64);
        let s = Stood { pixel: (x as i32, y as i32), corner: b.corner, land: None, nodes: Vec::new() };
        self.pixels.insert(b.key, s);
        self.moved = true;
    }
    fn unbuilt(&mut self, key: u32) {
        self.falls.dropped(u64::from(key));
        // its falls went with its batches; the next frame's tips leave them out
        self.logs.retain(|l| l.1 != key);
        self.moved |= self.pixels.remove(&key).is_some();
    }
}

impl GatherStand {
    /// A new place: nothing of the last one's stands.
    pub fn new_place(&mut self) {
        let ground = self.ground.take();
        *self = GatherStand { ground, ..GatherStand::default() };
    }

    /// The built pixels as the profession book stands them (`prof.stand_pixels`), once each one's land is read.
    pub fn stood(&self) -> Vec<StoodPixel> {
        let mut out: Vec<StoodPixel> = self
            .pixels
            .values()
            .filter_map(|s| {
                let (climate, region, jungle) = s.land?;
                Some(StoodPixel {
                    x: s.pixel.0,
                    y: s.pixel.1,
                    climate: climate as f64,
                    region: region.map(f64::from),
                    jungle,
                })
            })
            .collect();
        out.sort_by_key(|p| (p.y, p.x));
        out
    }

    /// The nodes standing now, in the scene, as the gathering hosts read them (the kinds' `nodesOf`): each with its
    /// pixel's climate and region, which the harvest names, and its kind's mark height.
    pub fn nodes(&self) -> Vec<crate::hosts::gather::feed::Node> {
        use crate::hosts::gather::feed::{Kind, Node};
        use dfo_hosts::land::gather::{BOULDER_MARK, PATCH_MARK, TREE_MARK, VEIN_MARK};
        self.pixels
            .values()
            .flat_map(|s| s.nodes.iter().map(move |n| (s, n)))
            .filter_map(|(s, n)| {
                let (kind, mark) = match (n.kind, n.what) {
                    ("herb", _) => (Kind::Herb, PATCH_MARK),
                    ("mine", Some("boulder")) => (Kind::Mine, BOULDER_MARK),
                    ("mine", _) => (Kind::Mine, VEIN_MARK),
                    ("tree", _) => (Kind::Tree, TREE_MARK),
                    _ => return None,
                };
                let c = s.corner;
                Some(Node {
                    key: n.key.clone(),
                    kind,
                    what: n.what.map(str::to_string),
                    tier: n.tier.unwrap_or(1.0),
                    material: n.material.map(str::to_string),
                    herb: n.herb,
                    foe: None,
                    at: [n.local[0] + f64::from(c[0]), n.local[1], n.local[2] + f64::from(c[1])],
                    lift: n.lift.unwrap_or(0.0),
                    mark_h: mark.h,
                    reach: n.reach,
                    loose: false,
                    yields: false,
                    region: s.land.and_then(|l| l.1).map(f64::from),
                    climate: s.land.map(|l| f64::from(l.0)),
                    closes_at_s: None,
                    watch: None,
                })
            })
            .collect()
    }

    /// The day's fish schools standing now, in the scene (fishHost.js `schoolPlaces`).
    pub fn schools(&self) -> Vec<dfo_seats::fish::SchoolPlace> {
        let c = |s: &Stood| (f64::from(s.corner[0]), f64::from(s.corner[1]));
        self.pixels
            .values()
            .flat_map(|s| s.nodes.iter().map(move |n| (c(s), n)))
            .filter(|(_, n)| n.school == Some(true))
            .map(|((cx, cz), n)| dfo_seats::fish::SchoolPlace {
                k: n.k.unwrap_or(0.0) as u8,
                x: n.local[0] + cx,
                z: n.local[2] + cz,
            })
            .collect()
    }

    /// The frame: each new pixel's climate read through `climate`, the node tables stood again on `land` when the
    /// book's word or the pixels moved, and the marks about `eye` laid. Whether the marks drawn or the felled trees changed.
    pub fn frame<'a>(
        &mut self,
        climate: Climate,
        land: &dyn Fn((i32, i32)) -> Option<PixelLand<'a>>,
        eye: [f64; 3],
        dt: f64,
    ) -> bool {
        for s in self.pixels.values_mut().filter(|s| s.land.is_none()) {
            if let Some((c, region)) = climate(s.pixel) {
                let jungle = dfo_terrain::in_bay(s.pixel.0, s.pixel.1)
                    && dfo_terrain::jungle::bantha::bantha_area_has(s.pixel.0, s.pixel.1);
                s.land = Some((c, region, jungle));
                self.moved = true;
            }
        }
        let at = self.ground.as_ref().map(|g| (g.gen, g.day, g.taken.len()));
        if self.moved || at != self.stood_at {
            self.moved = false;
            self.stood_at = at;
            self.stand(land, eye);
        }
        let pixels = &self.pixels;
        let fr = self.falls.frame(dt, eye, &|entry| pixels.contains_key(&(entry as u32)).then_some([0.0; 3]));
        // the falls tip, each gone once it lies flat
        for t in self.tipping.iter_mut() {
            if let Some((_, a)) = fr.tips.iter().find(|(b, _)| *b == t.batch) {
                t.angle = *a;
            }
        }
        self.tipping.retain(|t| fr.tips.iter().any(|(b, _)| *b == t.batch) && !fr.gone.contains(&t.batch));
        let before = self.logs.len();
        self.logs.retain(|l| !fr.gone.contains(&l.0));
        self.felled_moved |= self.logs.len() != before;
        self.mark(eye) | std::mem::take(&mut self.felled_moved)
    }

    /// gatherHost.js stand over every pixel: its node table, the nodes taken today left out.
    fn stand<'a>(&mut self, land: &dyn Fn((i32, i32)) -> Option<PixelLand<'a>>, eye: [f64; 3]) {
        let Some(g) = self.ground.as_ref() else {
            self.pixels.values_mut().for_each(|s| s.nodes.clear());
            self.felled_moved |= !self.felled.is_empty();
            self.felled.clear();
            return;
        };
        let mut felled = Vec::new();
        let mut keys = HashMap::new();
        for (&px, s) in self.pixels.iter_mut() {
            s.nodes.clear();
            let (Some((climate, region, jungle)), Some(l)) = (s.land, land(s.pixel)) else { continue };
            let Some(row) = g.pixels.iter().find(|r| (r.x, r.y) == s.pixel) else { continue };
            if row.bare {
                continue;
            }
            let rect = l
                .rect
                .map(|r| LocationRect::new(r.x_min as f64, r.x_max as f64 + 1.0, r.y_min as f64, r.y_max as f64 + 1.0));
            let c = s.corner;
            let forest: Vec<ForestFlat> = l
                .flats
                .iter()
                .filter(|(a, r, _)| is_tree_record(u32::from(*a), *r))
                .enumerate()
                .map(|(id, (_, _, at))| ForestFlat {
                    id: id as f64,
                    group: String::new(),
                    i: 0.0,
                    x: f64::from(at[0] - c[0]),
                    y: f64::from(at[1]),
                    z: f64::from(at[2] - c[1]),
                    wood: None,
                })
                .collect();
            let entry = PixelEntry {
                ground: Ground {
                    x: s.pixel.0 as f64,
                    y: s.pixel.1 as f64,
                    day: g.day,
                    climate: climate as f64,
                    region: region.map(f64::from),
                    confirmed: row.confirmed,
                    jungle,
                },
                terrain: Terrain { samples: l.samples, tilemap: l.tiles, beach: None },
                rect: rect.as_ref(),
                rocks: &[],
                near: &[],
                verge: None,
                forest: &forest,
            };
            let (gone, stand): (Vec<GatherNode>, Vec<GatherNode>) =
                pixel_nodes(&entry, &g.word, row.fact.as_ref()).into_iter().partition(|n| gone(n, &g.taken));
            s.nodes = stand;
            let trees: Vec<&(u16, u32, [f32; 3])> =
                l.flats.iter().filter(|(a, r, _)| is_tree_record(u32::from(*a), *r)).collect();
            for (n, f) in gone.iter().filter_map(|n| Some((n, **trees.get(n.flat.as_ref()?.id as usize)?))) {
                keys.insert(n.key.clone(), (px, f.0, f.2, f.1));
                felled.push(f);
            }
        }
        self.fell(keys, eye);
        self.felled = felled;
        self.felled_moved = true;
    }

    /// treeHost.js `felled` and `refused` over the book's word: a tree gone since the last stand falls away from `eye`
    /// (its logs asked for), one stood again takes its fall back. The first stand of a place fells nothing.
    // shortcut: the book's taken stands for the act's fall (gatherHost.js fallNow/fell), so a fall comes with the
    // harvest's answer rather than at the act's end.
    fn fell(&mut self, keys: FellKeys, eye: [f64; 3]) {
        let Some(was) = self.fell_keys.replace(keys) else { return };
        let now = self.fell_keys.as_ref().map_or(&was, |k| k);
        for key in was.keys().filter(|k| !now.contains_key(*k)) {
            let gone = self.falls.refused(key);
            self.tipping.retain(|t| !gone.contains(&t.batch));
            self.logs.retain(|l| !gone.contains(&l.0));
            self.asks.retain(|(a, _)| &a.key != key);
        }
        let new: FellKeys = now.iter().filter(|(k, _)| !was.contains_key(*k)).map(|(k, v)| (k.clone(), *v)).collect();
        for (key, (px, archive, at, record)) in new {
            let batches = &mut self.batches;
            let mut make = |_| {
                *batches += 1;
                *batches
            };
            let centre = Some(at.map(f64::from));
            let base = f64::from(archive & !1);
            let f = self.falls.felled(&key, u64::from(px), centre, [0.0; 3], eye, base, &mut make);
            if let Some(f) = &f {
                let way = [f.tip[0], f.tip[1]];
                self.tipping.push(Tipping { batch: f.batch, archive, record, root: at, way, angle: 0.0 });
            }
            if let Some(ask) = f.and_then(|f| f.logs) {
                self.asks.push((ask, archive));
            }
        }
    }

    /// The kinds' `flatsOf` (herbHost.js, mineHost.js): each standing patch's plant and each vein's and boulder's ore
    /// or stone as item flats of NODE_FLAT_ARCHIVE about its foot, batched by picture and scale. A tree is its
    /// forest's own flat and a school is never drawn. `size` is a flat's billboard size in the archive.
    // shortcut: an ore's wash (ORE_WASH, the batch tint) is not worn - the renderer's billboards take no tint yet;
    // the ores still differ by their own item pictures.
    pub fn node_flats(&self, size: &dyn Fn(u16, u32) -> Option<[f32; 2]>) -> Vec<BillboardBatch> {
        self.flats_of(size, &|k| self.struck.as_deref() != Some(k), None)
    }

    /// The node a blow works now (gatherHost.js lays the crack on the struck node's own batch): a change stands the
    /// place's flats again, without it or with it back.
    pub fn strike(&mut self, key: Option<&str>) {
        if self.struck.as_deref() != key {
            self.struck = key.map(str::to_owned);
            self.moved = true;
        }
    }

    /// The struck node's own flats, cracked at `share` worked (veinCrack.js setBatchCrack, its seed off the key).
    pub fn struck_flats(&self, size: &dyn Fn(u16, u32) -> Option<[f32; 2]>, share: f64) -> Vec<BillboardBatch> {
        let Some(k) = self.struck.as_deref() else { return Vec::new() };
        let crack = dfo_hosts::vein_crack::batch_crack(share, dfo_hosts::vein_crack::crack_seed_of(k));
        self.flats_of(size, &|n| n == k, crack.map(|c| [c[0] as f32, c[1] as f32]))
    }

    /// gatherHost.js `chunkOf`: the picture a node's chunks wear (its first flat's record), None for one not standing.
    pub fn chunk_record(&self, key: &str) -> Option<u16> {
        self.flats_of(&|_, _| Some([1.0, 1.0]), &|n| n == key, None).first().map(|b| b.texture.record)
    }

    fn flats_of(
        &self,
        size: &dyn Fn(u16, u32) -> Option<[f32; 2]>,
        keep: &dyn Fn(&str) -> bool,
        crack: Option<[f32; 2]>,
    ) -> Vec<BillboardBatch> {
        use dfo_hosts::land::gather::{mine_flats, mine_record, mine_scale, patch_flats, MineWhat, PATCH_SCALE};
        let mut groups: HashMap<(u16, u32), Vec<[f32; 3]>> = HashMap::new();
        for s in self.pixels.values() {
            for n in s.nodes.iter().filter(|n| keep(&n.key)) {
                let slot = n.slot.unwrap_or(0.0) as u32;
                let (record, scale, centers) = match (n.kind, n.what) {
                    ("herb", _) => {
                        let Some(r) = n.herb.and_then(|t| rules().book.by_index(t as f64)?.world_texture_record) else {
                            continue;
                        };
                        (r as u16, PATCH_SCALE, patch_flats(slot, n.local))
                    }
                    ("mine", what) => {
                        let what = match what {
                            Some("boulder") => MineWhat::Boulder,
                            Some("dvein") => MineWhat::DVein,
                            Some("motherlode") => MineWhat::Motherlode,
                            _ => MineWhat::Vein,
                        };
                        let own = n
                            .material
                            .and_then(mined_material)
                            .filter(|m| m.group.is_some())
                            .and_then(|m| rules().book.by_index(m.template_index as f64)?.world_texture_record)
                            .map(|r| r as u16);
                        (mine_record(what, own), mine_scale(what), mine_flats(what, slot, n.local))
                    }
                    _ => continue,
                };
                let c = s.corner;
                let bases = centers
                    .iter()
                    .map(|p| [(p[0] + f64::from(c[0])) as f32, p[1] as f32, (p[2] + f64::from(c[1])) as f32]);
                let key = (record, (scale * 100.0) as u32);
                groups.entry(key).or_default().extend(bases);
            }
        }
        groups
            .into_iter()
            .filter_map(|((record, scale), bases)| {
                let [w, h] = size(NODE_FLAT_ARCHIVE, u32::from(record))?;
                let k = scale as f32 / 100.0;
                Some(BillboardBatch {
                    crack,
                    texture: TexKey::new(NODE_FLAT_ARCHIVE, record, 0),
                    size: [w * k, h * k],
                    bases,
                })
            })
            .collect()
    }

    /// The trees falling now (treeHost.js `frame`'s tip), for the world frame to draw tipped.
    pub fn tipping(&self) -> &[Tipping] {
        &self.tipping
    }

    /// How many felled trees are sunk now.
    #[cfg(test)]
    pub fn felled_count(&self) -> usize {
        self.felled.len()
    }

    /// treeHost.js `stood` + `goneFlatsOf`: the felled trees' own flats taken out of the ground's batches (`base`, the
    /// scene before the hosts' meshes) and their stumps (the archive's Tree Trunk) stood where they grew, where the
    /// archive has one. `size` is a nature flat's billboard size.
    // shortcut: the fall (the flat tipping away over FALL_S) is not drawn - the renderer's billboards stand upright
    // only; the logs stand at the foot. Draw the tip once a tipped batch exists.
    pub fn sink(&mut self, scene: &mut dfo_render::SceneData, size: &dyn Fn(u16, u32) -> Option<[f32; 2]>) {
        // the logs' picture is in where the archive sizes its Logs record
        for (ask, a) in std::mem::take(&mut self.asks) {
            let records = size(a, LOGS_RECORD as u32).map(|_| LOGS_RECORD + 1.0);
            let batches = &mut self.batches;
            let at = ask.at.map(|v| v as f32);
            let mut make = |_| {
                *batches += 1;
                *batches
            };
            let px = ask.entry as u32;
            if let LogsLaid::Laid(b) = self.falls.logs_arrived(ask, records, &mut make) {
                self.logs.push((b, px, a, at));
            }
        }
        let mut logs: HashMap<u16, Vec<[f32; 3]>> = HashMap::new();
        for (_, _, a, at) in &self.logs {
            logs.entry(*a).or_default().push(*at);
        }
        for (a, bases) in logs {
            let Some(size) = size(a, LOGS_RECORD as u32) else { continue };
            scene.billboards.push(BillboardBatch {
                crack: None,
                texture: TexKey::new(a, LOGS_RECORD as u16, 0),
                size,
                bases,
            });
        }
        if self.felled.is_empty() {
            return;
        }
        for b in &mut scene.billboards {
            b.bases.retain(|at| {
                !self.felled.iter().any(|(a, r, f)| TexKey::new(*a, *r as u16, 0) == b.texture && f == at)
            });
        }
        // a set's winter archive (odd) wears its base's stump record
        let mut stumps: HashMap<(u16, u16), Vec<[f32; 3]>> = HashMap::new();
        for (a, _, at) in &self.felled {
            if let Some(r) = stump_record(a & !1) {
                stumps.entry((*a, r)).or_default().push(*at);
            }
        }
        for ((a, r), bases) in stumps {
            let Some(size) = size(a, u32::from(r)) else { continue };
            scene.billboards.push(BillboardBatch { crack: None, texture: TexKey::new(a, r, 0), size, bases });
        }
    }

    /// `marks`: the nodes nearest `eye` within their reach, at most NODE_MARK_MAX; whether the set moved.
    fn mark(&mut self, eye: [f64; 3]) -> bool {
        let all: Vec<(&GatherNode, [f64; 3])> = self
            .pixels
            .values()
            .flat_map(|s| {
                let c = s.corner;
                s.nodes.iter().map(move |n| (n, [n.local[0] + c[0] as f64, n.local[1], n.local[2] + c[1] as f64]))
            })
            .collect();
        let candidates: Vec<MarkCandidate> =
            all.iter().map(|(_, at)| MarkCandidate { at: *at, mark: Some(NODE_MARK_SIZE) }).collect();
        let marks = node_marks(eye, &candidates, NODE_MARK_MAX);
        let keys: Vec<String> = marks.iter().map(|m| all[m.index].0.key.clone()).collect();
        if keys == self.marked {
            return false;
        }
        self.marked = keys;
        self.marks = (!marks.is_empty()).then(|| BillboardBatch {
            crack: None,
            texture: MARK_KEY,
            size: [NODE_MARK_SIZE.w as f32, NODE_MARK_SIZE.h as f32],
            bases: marks.iter().map(|m| m.at.map(|v| v as f32)).collect(),
        });
        true
    }

    /// The marks standing now.
    pub fn billboards(&self) -> impl Iterator<Item = &BillboardBatch> {
        self.marks.iter()
    }

    /// The marks' glow, once a place.
    pub fn textures(&mut self) -> Vec<TextureData> {
        if std::mem::replace(&mut self.sent, true) {
            return Vec::new();
        }
        vec![TextureData::plain(MARK_KEY, 1, 1, MARK_RGBA.to_vec())]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::world_pixel_key;
    use dfo_net::prof_ground::PixelGround;
    use dfo_render::SceneData;
    use dfo_rulesg::gather_stand::BookWord;

    /// A gentle grass pixel: every tile grass, the ground 60 % of the way to the top.
    fn flat() -> (Vec<f32>, Vec<u8>) {
        (vec![0.6; 129 * 129], vec![2; 128 * 128])
    }

    fn ground(px: (i32, i32), open: bool, gen: u64) -> GatherGround {
        GatherGround {
            open: Some(open),
            day: 20_000.0,
            pixels: vec![PixelGround {
                x: px.0,
                y: px.1,
                bare: !open,
                fact: None,
                confirmed: false,
                herbs: Vec::new(),
                veins: Vec::new(),
                boulders: Vec::new(),
                trees: Vec::new(),
            }],
            dungeon: None,
            taken: Vec::new(),
            gen,
            word: BookWord { open, ..BookWord::default() },
        }
    }

    #[test]
    fn an_open_book_stands_nodes_on_a_pixel_past_the_bay_and_marks_the_nearest() {
        // TAMRIEL-WIDE: a pixel past the Bay's east edge, a temperate climate.
        let px = (1100, 260);
        let (samples, tiles) = flat();
        // DFU's scatter's trees (temperate set 504, record 12) across the pixel, its corner at the origin
        let flats: Vec<(u16, u32, [f32; 3])> =
            (0..40).map(|k| (504, 12, [100.0 + 150.0 * (k % 8) as f32, 0.0, 100.0 + 300.0 * (k / 8) as f32])).collect();
        let land = |p: (i32, i32)| {
            (p == px).then(|| PixelLand { samples: &samples, tiles: &tiles, rect: None, flats: &flats })
        };
        let climate = |p: (i32, i32)| (p == px).then_some((231, None));
        let mut h = GatherStand::default();
        h.built(&BuiltPixel { key: world_pixel_key(px.0, px.1), corner: [0.0, 0.0], pit: None });
        assert!(!h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0), "offline nothing stands");
        let stood = h.stood();
        assert_eq!((stood.len(), stood[0].x, stood[0].climate, stood[0].region), (1, 1100, 231.0, None));
        h.ground = Some(ground(px, true, 1));
        h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0);
        let n: usize = h.pixels.values().map(|s| s.nodes.len()).sum();
        assert!(n > 0, "the day's nodes stand");
        assert!(h.pixels.values().flat_map(|s| &s.nodes).any(|n| n.kind == "tree"), "a tree node on a scatter's tree");
        // the marks: the nearest within reach of an eye stood on a node
        let at = h.pixels.values().next().unwrap().nodes[0].local;
        assert!(h.frame(&climate, &land, at, 0.0));
        let b = h.billboards().next().expect("a mark");
        assert!(!b.bases.is_empty() && b.bases.len() <= NODE_MARK_MAX);
        assert!(!h.frame(&climate, &land, at, 0.0), "the same marks, nothing to dress");
        // the node taken today goes
        let first = h.marked[0].clone();
        let n = h.pixels.values().flat_map(|s| &s.nodes).find(|n| n.key == first).unwrap();
        let mut g = ground(px, true, 2);
        // the book names a node by the harvest it gave
        g.taken = ["herbs", "food", "ore", "stone", "logs", "fish"].map(|h| format!("{}|{h}", n.key)).to_vec();
        h.ground = Some(g);
        h.frame(&climate, &land, at, 0.0);
        assert!(h.pixels.values().flat_map(|s| &s.nodes).all(|n| n.key != first));
        // the book shut: none
        h.ground = Some(ground(px, false, 3));
        h.frame(&climate, &land, at, 0.0);
        assert!(h.billboards().next().is_none());
    }

    #[test]
    fn the_patches_veins_and_boulders_stand_as_item_flats_about_their_feet() {
        // TAMRIEL-WIDE: past the Bay
        let px = (1100, 260);
        let (samples, tiles) = flat();
        let land =
            |p: (i32, i32)| (p == px).then(|| PixelLand { samples: &samples, tiles: &tiles, rect: None, flats: &[] });
        let climate = |p: (i32, i32)| (p == px).then_some((231, None));
        let mut h = GatherStand::default();
        h.built(&BuiltPixel { key: world_pixel_key(px.0, px.1), corner: [0.0, 0.0], pit: None });
        h.ground = Some(ground(px, true, 1));
        h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0);
        let nodes: Vec<&GatherNode> = h.pixels.values().flat_map(|s| &s.nodes).collect();
        let want: usize = nodes
            .iter()
            .map(|n| match (n.kind, n.what) {
                ("herb", _) => 5,
                ("mine", Some("motherlode")) => 7,
                ("mine", _) => 3,
                _ => 0,
            })
            .sum();
        assert!(want > 0, "patches or veins stand");
        let size = |a: u16, _r: u32| (a == NODE_FLAT_ARCHIVE).then_some([1.0, 2.0]);
        let batches = h.node_flats(&size);
        assert!(batches.iter().all(|b| b.texture.archive == NODE_FLAT_ARCHIVE && b.size[0] > 1.0));
        assert_eq!(batches.iter().map(|b| b.bases.len()).sum::<usize>(), want, "every node's flats, no tree's");
        // an archive that will not load stands none
        assert!(h.node_flats(&|_, _| None).is_empty());
        // veinCrack.js: the struck vein stands apart from the rest, its crack on its own batch
        if let Some(v) = nodes.iter().find(|n| n.kind == "mine" && n.what != Some("motherlode")) {
            let key = v.key.clone();
            h.strike(Some(&key));
            let rest: usize = h.node_flats(&size).iter().map(|b| b.bases.len()).sum();
            assert_eq!(rest, want - 3, "the struck vein left out");
            let cracked = h.struck_flats(&size, 0.5);
            assert_eq!(cracked.iter().map(|b| b.bases.len()).sum::<usize>(), 3);
            assert!(cracked.iter().all(|b| b.crack.is_some_and(|c| c[0] == 0.5)));
            h.strike(None);
            assert!(h.struck_flats(&size, 0.5).is_empty());
        }
    }

    #[test]
    fn the_days_schools_stand_on_open_water_and_a_cast_finds_the_one_it_lands_in() {
        // TAMRIEL-WIDE: a pixel of open water past the Bay, its corner off the origin
        let px = (1200, 300);
        let (samples, tiles) = (vec![0.1; 129 * 129], vec![0u8; 128 * 128]);
        let land =
            |p: (i32, i32)| (p == px).then(|| PixelLand { samples: &samples, tiles: &tiles, rect: None, flats: &[] });
        let climate = |p: (i32, i32)| (p == px).then_some((231, None));
        let mut h = GatherStand::default();
        h.built(&BuiltPixel { key: world_pixel_key(px.0, px.1), corner: [1000.0, -500.0], pit: None });
        h.ground = Some(ground(px, true, 1));
        h.frame(&climate, &land, [0.0; 3], 0.0);
        let schools = h.schools();
        assert!(!schools.is_empty() && schools.iter().all(|s| s.k <= 1), "{schools:?}");
        assert!(schools.iter().all(|s| (1000.0..1000.0 + 819.2).contains(&s.x) && (-500.0..319.2).contains(&s.z)));
        assert!(h.nodes().is_empty(), "a school is never a target");
        // a cast of 6 m along the look from 6 m short of a school lands in it
        let s = schools[0];
        let eye = [s.x, 0.0, s.z - 6.0];
        assert_eq!(dfo_seats::fish::school_at(eye, [0.0, 0.0, 1.0], 6.0, &schools), Some(s.k));
        assert!(!dfo_seats::fish::school_words([s.x, 0.0, s.z - 6.0], &schools).is_empty());
    }

    #[test]
    fn a_felled_tree_sinks_from_the_ground_and_leaves_its_stump() {
        // TAMRIEL-WIDE: past the Bay; a temperate scatter's trees (504, record 12)
        let px = (1100, 260);
        let (samples, tiles) = flat();
        let flats: Vec<(u16, u32, [f32; 3])> =
            (0..40).map(|k| (504, 12, [100.0 + 150.0 * (k % 8) as f32, 0.0, 100.0 + 300.0 * (k / 8) as f32])).collect();
        let land = |p: (i32, i32)| {
            (p == px).then(|| PixelLand { samples: &samples, tiles: &tiles, rect: None, flats: &flats })
        };
        let climate = |p: (i32, i32)| (p == px).then_some((231, None));
        let mut h = GatherStand::default();
        h.built(&BuiltPixel { key: world_pixel_key(px.0, px.1), corner: [0.0, 0.0], pit: None });
        h.ground = Some(ground(px, true, 1));
        h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0);
        let tree = h.pixels.values().flat_map(|s| &s.nodes).find(|n| n.kind == "tree").expect("a tree node").clone();
        let at =
            flats.iter().filter(|f| is_tree_record(504, f.1)).nth(tree.flat.as_ref().unwrap().id as usize).unwrap().2;
        let base = SceneData {
            meshes: Vec::new(),
            billboards: vec![BillboardBatch {
                crack: None,
                texture: TexKey::new(504, 12, 0),
                size: [4.0, 8.0],
                bases: flats.iter().map(|f| f.2).collect(),
            }],
        };
        let size = |a: u16, r: u32| (a == 504 && r == 19).then_some([1.0, 1.0]);
        // the herb's or the vein's word fells no tree
        let mut g = ground(px, true, 2);
        g.taken = vec![format!("{}|ore", tree.key)];
        h.ground = Some(g);
        h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0);
        let mut scene = base.clone();
        h.sink(&mut scene, &size);
        assert_eq!(scene, base, "nothing felled, the batch as it was built");
        // its logs taken (a harvest's answer: the same generation, one more taken): the tree's flat goes, its stump
        // stands where it grew
        let mut g = ground(px, true, 2);
        g.taken = vec![format!("{}|ore", tree.key), format!("{}|logs", tree.key)];
        h.ground = Some(g);
        assert!(h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0), "the felled tree dresses the scene again");
        assert!(h.pixels.values().flat_map(|s| &s.nodes).all(|n| n.key != tree.key), "no node, no mark");
        let mut scene = base.clone();
        h.sink(&mut scene, &size);
        assert_eq!(scene.billboards[0].bases.len(), flats.len() - 1);
        assert!(!scene.billboards[0].bases.contains(&at));
        let stump = &scene.billboards[1];
        assert_eq!((stump.texture, stump.bases.as_slice()), (TexKey::new(504, 19, 0), &[at][..]));
        // the day's turn: the book's taken empties and the tree stands again
        h.ground = Some(ground(px, true, 4));
        assert!(h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0));
        let mut scene = base.clone();
        h.sink(&mut scene, &size);
        assert_eq!(scene, base);
    }

    #[test]
    fn a_tree_felled_while_standing_lays_its_logs_away_from_the_player_until_walked_over() {
        // TAMRIEL-WIDE: past the Bay; a temperate scatter's trees (504, record 12)
        let px = (1100, 260);
        let (samples, tiles) = flat();
        let flats: Vec<(u16, u32, [f32; 3])> =
            (0..40).map(|k| (504, 12, [100.0 + 150.0 * (k % 8) as f32, 0.0, 100.0 + 300.0 * (k / 8) as f32])).collect();
        let land = |p: (i32, i32)| {
            (p == px).then(|| PixelLand { samples: &samples, tiles: &tiles, rect: None, flats: &flats })
        };
        let climate = |p: (i32, i32)| (p == px).then_some((231, None));
        let size = |a: u16, r: u32| (a == 504 && (r == 19 || r == 31)).then_some([1.0, 1.0]);
        let logs_of = |h: &mut GatherStand| {
            let mut scene = SceneData::default();
            h.sink(&mut scene, &size);
            scene.billboards.into_iter().find(|b| b.texture == TexKey::new(504, 31, 0)).map(|b| b.bases)
        };
        let mut h = GatherStand::default();
        h.built(&BuiltPixel { key: world_pixel_key(px.0, px.1), corner: [0.0, 0.0], pit: None });
        h.ground = Some(ground(px, true, 1));
        h.frame(&climate, &land, [400.0, 0.0, 400.0], 0.0);
        let tree = h.pixels.values().flat_map(|s| &s.nodes).find(|n| n.kind == "tree").expect("a tree node").clone();
        let at =
            flats.iter().filter(|f| is_tree_record(504, f.1)).nth(tree.flat.as_ref().unwrap().id as usize).unwrap().2;
        // felled from straight behind it on z: the logs lie 0.8 m on past its foot
        let eye = [f64::from(at[0]), 1.6, f64::from(at[2]) - 3.0];
        let mut g = ground(px, true, 1);
        g.taken = vec![format!("{}|logs", tree.key)];
        h.ground = Some(g);
        h.frame(&climate, &land, eye, 0.1);
        let logs = logs_of(&mut h).expect("the logs at its foot");
        assert_eq!(logs, vec![[at[0], at[1], at[2] + 0.8]]);
        h.frame(&climate, &land, eye, 0.1);
        assert!(logs_of(&mut h).is_some(), "out of reach, they lie");
        let over = [f64::from(at[0]), 1.6, f64::from(at[2]) + 0.8];
        assert!(h.frame(&climate, &land, over, 0.1), "taken: the scene dresses again");
        assert_eq!(logs_of(&mut h), None, "walked over, the logs are taken");
        // a place entered with the tree already felled lays no logs
        let mut h2 = GatherStand::default();
        h2.built(&BuiltPixel { key: world_pixel_key(px.0, px.1), corner: [0.0, 0.0], pit: None });
        let mut g = ground(px, true, 1);
        g.taken = vec![format!("{}|logs", tree.key)];
        h2.ground = Some(g);
        h2.frame(&climate, &land, eye, 0.1);
        assert_eq!(logs_of(&mut h2), None);
    }
}
