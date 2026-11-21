//! The land hosts' book of the stream's pixels: each built pixel as the sweeps read it (src/scenes/tamrielSweepsHost.js
//! keeps the roads' epoch a pixel was posted under), and the near trees' slot (src/scenes/treesHost.js: the tree sets
//! of the pixels its frame picks, let go with their pixel). The hosts' picks are crate::hosts::scenes3; the ground's
//! rebuild door is `Ground::rebuild`.

use std::collections::{BTreeMap, HashMap};

use dfo_hosts::land::sweeps::BuiltPixel as Posted;

use super::{BuiltPixel, PixelHost};

/// The world pixel a key names (src/world/worldWide/worldGrid.js worldPixelOfKey).
pub fn pixel_of_key(key: u32) -> (i32, i32) {
    let side = 2 * dfo_intent::WORLD_PIXEL_SPAN as u32;
    ((key % side) as i32 - dfo_intent::WORLD_PIXEL_SPAN, (key / side) as i32 - dfo_intent::WORLD_PIXEL_SPAN)
}

/// The near trees' slot: each framed pixel's tree set (its nature flats' scene points), dropped with its pixel.
// shortcut: the sets are kept, not drawn: Low Poly Trees' meshes (trees.bin, buildTreeSet) are not ported to the app;
// dfo-render's LowPolyTreesGpu draws them once they are.
#[derive(Default)]
pub struct TreeSlot {
    pub sets: BTreeMap<(i32, i32), Vec<[f32; 3]>>,
}

impl TreeSlot {
    /// The trees host's frame: `framed` built where not standing (`trees` reads a pixel's set), `dropped` let go.
    pub fn frame(&mut self, framed: &[[i32; 2]], dropped: &[[i32; 2]], trees: impl Fn((i32, i32)) -> Vec<[f32; 3]>) {
        for p in framed {
            let p = (p[0], p[1]);
            self.sets.entry(p).or_insert_with(|| trees(p));
        }
        for p in dropped {
            self.sets.remove(&(p[0], p[1]));
        }
    }
}

/// The built pixels as the land hosts read them, and the trees' slot.
#[derive(Default)]
pub struct LandBook {
    pub posted: BTreeMap<(i32, i32), Posted>,
    /// The roads' epoch a pixel built now is posted under (the sweeps host's, handed in each frame).
    pub roads_epoch: u32,
    pub trees: TreeSlot,
    keys: HashMap<u32, (i32, i32)>,
}

impl LandBook {
    pub fn new_place(&mut self) {
        *self = LandBook { roads_epoch: self.roads_epoch, ..LandBook::default() };
    }
}

impl PixelHost for LandBook {
    fn built(&mut self, p: &BuiltPixel) {
        let (px, py) = pixel_of_key(p.key);
        self.keys.insert(p.key, (px, py));
        self.posted.insert((px, py), Posted { px, py, roads_epoch: self.roads_epoch, ..Posted::default() });
        // built again: its trees are read afresh at the next frame that picks it
        self.trees.sets.remove(&(px, py));
    }
    fn unbuilt(&mut self, key: u32) {
        if let Some(p) = self.keys.remove(&key) {
            self.posted.remove(&p);
            self.trees.sets.remove(&p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::world_pixel_key;

    #[test]
    fn a_pixel_is_posted_under_the_roads_epoch_and_its_trees_go_with_it() {
        let mut b = LandBook { roads_epoch: 2, ..LandBook::default() };
        // TAMRIEL-WIDE: a pixel past the Bay keys and reads back the same as the Bay's
        for p in [(207, 213), (1210, -40)] {
            assert_eq!(pixel_of_key(world_pixel_key(p.0, p.1)), p);
        }
        let key = world_pixel_key(1210, -40);
        b.built(&BuiltPixel { key, corner: [0.0; 2], pit: None });
        assert_eq!(b.posted[&(1210, -40)].roads_epoch, 2);
        b.trees.frame(&[[1210, -40]], &[], |_| vec![[1.0, 0.0, 2.0]]);
        b.trees.frame(&[[1210, -40]], &[], |_| unreachable!("a standing set is not read again"));
        assert_eq!(b.trees.sets[&(1210, -40)].len(), 1);
        b.unbuilt(key);
        assert!(b.posted.is_empty() && b.trees.sets.is_empty());
    }
}
