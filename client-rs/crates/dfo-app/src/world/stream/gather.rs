//! The gathering nodes on the streamed ground (src/scenes/gatherHost.js `stand`, `tick` and `marks`, with
//! professionsHost.js's kinds: herbHost.js, mineHost.js, treeHost.js, huntHost.js, fishHost.js): every built pixel is
//! offered to the profession book's ground as a [`StoodPixel`]; when the book's word moves (dfo-net `prof_ground`'s
//! `GatherGround`, through `WorldSource::gather_ground`), each pixel's node table is stood by dfo-rulesg
//! `gather_stand::pixel_nodes` on the pixel's ground, the nodes taken today left out; the nodes nearest the eye are
//! marked (dfo-hosts `land::gather_host::node_marks`) as glow quads.
//!
//! Nothing here decides a yield or a take: the service rolls and counts every harvest. Offline the book never opens
//! and nothing stands, as in the JS.
//!
//! A tree node stands on one of the pixel's nature flats that DFU's tree records name (pixelBuild.js's `pixelTrees`,
//! group '' and no woods share, as the DFU scatter's).
//!
//! Departures, named: no rocks (the pixel's rock pieces are not kept), so a node is never kept out of one; the
//! forests' and the jungle's own trees are not laid, so only DFU's scatter's trees stand nodes; no verge (roads); the town's rect is the scene's own town's only; the jungle word is the Bay's Bantha field
//! (src/world/tamriel/tamrielBiomes.js tamrielBiomeAt is not ported). The node's own look (a herb's flat, a vein's
//! rock) is not drawn: only its mark.

use std::collections::HashMap;

use dfo_hosts::land::gather_host::{node_marks, MarkCandidate, NODE_MARK_MAX, NODE_MARK_SIZE};
use dfo_net::prof_ground::{GatherGround, StoodPixel};
use dfo_render::{BillboardBatch, TexKey};
use dfo_rulesg::gather_stand::{pixel_nodes, ForestFlat, GatherNode, LocationRect, PixelEntry, Terrain};
use dfo_rulesg::node_law::Ground;
use dfo_terrain::floracover::is_tree_record;

use super::{BuiltPixel, PixelHost};
use crate::world::TextureData;

/// The marks' glow (gatherHost.js NODE_MARK's warm gold).
const MARK_KEY: TexKey = TexKey::new(9105, 0, 0);
const MARK_RGBA: [u8; 4] = [255, 214, 110, 200];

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
    /// The ground's generation and day the nodes were stood at, and whether the pixels moved since.
    stood_at: Option<(u64, f64)>,
    moved: bool,
    /// The marks drawn, by node key.
    marked: Vec<String>,
    marks: Option<BillboardBatch>,
    sent: bool,
}

impl PixelHost for GatherStand {
    fn built(&mut self, b: &BuiltPixel) {
        let (x, y) = dfo_travel::world::world_pixel_of_key(b.key as i64);
        let s = Stood { pixel: (x as i32, y as i32), corner: b.corner, land: None, nodes: Vec::new() };
        self.pixels.insert(b.key, s);
        self.moved = true;
    }
    fn unbuilt(&mut self, key: u32) {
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

    /// The frame: each new pixel's climate read through `climate`, the node tables stood again on `land` when the
    /// book's word or the pixels moved, and the marks about `eye` laid. Whether the marks drawn changed.
    pub fn frame<'a>(
        &mut self,
        climate: Climate,
        land: &dyn Fn((i32, i32)) -> Option<PixelLand<'a>>,
        eye: [f64; 3],
    ) -> bool {
        for s in self.pixels.values_mut().filter(|s| s.land.is_none()) {
            if let Some((c, region)) = climate(s.pixel) {
                let jungle = dfo_terrain::in_bay(s.pixel.0, s.pixel.1)
                    && dfo_terrain::jungle::bantha::bantha_area_has(s.pixel.0, s.pixel.1);
                s.land = Some((c, region, jungle));
                self.moved = true;
            }
        }
        let at = self.ground.as_ref().map(|g| (g.gen, g.day));
        if self.moved || at != self.stood_at {
            self.moved = false;
            self.stood_at = at;
            self.stand(land);
        }
        self.mark(eye)
    }

    /// gatherHost.js stand over every pixel: its node table, the nodes taken today left out.
    fn stand<'a>(&mut self, land: &dyn Fn((i32, i32)) -> Option<PixelLand<'a>>) {
        let Some(g) = self.ground.as_ref() else {
            self.pixels.values_mut().for_each(|s| s.nodes.clear());
            return;
        };
        for s in self.pixels.values_mut() {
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
            let taken = |n: &GatherNode| g.taken.iter().any(|t| *t == format!("{}|{}", n.key, n.kind));
            s.nodes = pixel_nodes(&entry, &g.word, row.fact.as_ref()).into_iter().filter(|n| !taken(n)).collect();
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
        assert!(!h.frame(&climate, &land, [400.0, 0.0, 400.0]), "offline nothing stands");
        let stood = h.stood();
        assert_eq!((stood.len(), stood[0].x, stood[0].climate, stood[0].region), (1, 1100, 231.0, None));
        h.ground = Some(ground(px, true, 1));
        h.frame(&climate, &land, [400.0, 0.0, 400.0]);
        let n: usize = h.pixels.values().map(|s| s.nodes.len()).sum();
        assert!(n > 0, "the day's nodes stand");
        assert!(h.pixels.values().flat_map(|s| &s.nodes).any(|n| n.kind == "tree"), "a tree node on a scatter's tree");
        // the marks: the nearest within reach of an eye stood on a node
        let at = h.pixels.values().next().unwrap().nodes[0].local;
        assert!(h.frame(&climate, &land, at));
        let b = h.billboards().next().expect("a mark");
        assert!(!b.bases.is_empty() && b.bases.len() <= NODE_MARK_MAX);
        assert!(!h.frame(&climate, &land, at), "the same marks, nothing to dress");
        // the node taken today goes
        let first = h.marked[0].clone();
        let kind = h.pixels.values().flat_map(|s| &s.nodes).find(|n| n.key == first).unwrap().kind;
        let mut g = ground(px, true, 2);
        g.taken = vec![format!("{first}|{kind}")];
        h.ground = Some(g);
        h.frame(&climate, &land, at);
        assert!(h.pixels.values().flat_map(|s| &s.nodes).all(|n| n.key != first));
        // the book shut: none
        h.ground = Some(ground(px, false, 3));
        h.frame(&climate, &land, at);
        assert!(h.billboards().next().is_none());
    }
}
