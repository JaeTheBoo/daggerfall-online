//! Each known dungeon's own model, grown, on the overworld travel view (src/scenes/travelViewDungeonModels.js
//! `createTravelViewDungeonModels`): the nearest dungeons' models loaded a few a frame and let go as they leave the
//! list, and each loaded one's matrix at its pixel, on its location's level where the pixel is built, else on the far
//! ground. The laws are dfo-scene's (travel_dungeon) and dfo-hosts' (land::travel); the list, the load (the place's
//! layout, its entrance model and its box) and the view's frame are the caller's.

use std::collections::HashMap;

use dfo_hosts::land::travel::{tv_dungeon_height, tv_dungeon_matrix, TvDungeon};
use dfo_scene::mat::Mat4;
use dfo_scene::travel_dungeon::{start_dungeon_loads, Near, TV_DUNGEON_LOADS_PER_FRAME};

/// A dungeon of the view's list: its key, its pixel and how far it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct TvListed {
    pub key: String,
    pub px: i64,
    pub py: i64,
    pub d: f64,
}

impl Near for TvListed {
    fn key(&self) -> &str {
        &self.key
    }
    fn d(&self) -> f64 {
        self.d
    }
}

/// One model held: its pixel, and once loaded its placement and box.
struct Held {
    px: i64,
    py: i64,
    model: Option<(u32, TvDungeon)>,
}

/// The travel view's dungeon models.
#[derive(Default)]
pub struct TvModels {
    held: HashMap<String, Held>,
}

impl TvModels {
    /// drawTvDungeonModels' list step: the nearest not yet held started (TV_DUNGEON_LOADS_PER_FRAME a frame, none
    /// while the view is not `up`), each found by `load(key)` (its model, its placement and its box: dfo-scene's
    /// `dungeon_entrance_model` over the place's layout), and any no longer listed let go.
    pub fn step(
        &mut self,
        list: &[TvListed],
        up: bool,
        mut load: impl FnMut(&TvListed) -> Option<(u32, Mat4, [f64; 6])>,
    ) {
        self.held.retain(|k, _| list.iter().any(|g| &g.key == k));
        let mut started = Vec::new();
        start_dungeon_loads(
            list,
            |k| self.held.contains_key(k),
            up,
            |g| started.push(g.clone()),
            TV_DUNGEON_LOADS_PER_FRAME,
        );
        for g in started {
            let model = load(&g).map(|(id, local, bx)| (id, TvDungeon { local, bx, h: tv_dungeon_height(&bx) }));
            self.held.insert(g.key.clone(), Held { px: g.px, py: g.py, model });
        }
    }

    /// The models drawn now: each loaded one's model and matrix, `at(px, py)` its pixel's translation, `level(px, py)`
    /// its location's level where the pixel is built, `ground(x, z)` the far ground's height, grown by `blend`.
    pub fn draws(
        &self,
        at: impl Fn(i64, i64) -> [f64; 3],
        level: impl Fn(i64, i64) -> Option<f64>,
        ground: impl Fn(f64, f64) -> f64,
        blend: f64,
    ) -> Vec<(u32, Mat4)> {
        let mut out: Vec<(&String, u32, Mat4)> = (self.held.iter())
            .filter_map(|(k, h)| {
                let (id, e) = h.model.as_ref()?;
                let t = at(h.px, h.py);
                let foot = dfo_scene::travel_dungeon::model_foot(&e.bx);
                let g = ground(t[0] + foot[0], t[2] + foot[2]);
                tv_dungeon_matrix(e, t, level(h.px, h.py), g, blend).map(|m| (k, *id, m))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(b.0));
        out.into_iter().map(|(_, id, m)| (id, m)).collect()
    }

    /// dropTvDungeonModels: every model let go (the view closed).
    pub fn drop_all(&mut self) {
        self.held.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(key: &str, d: f64) -> TvListed {
        TvListed { key: key.into(), px: 1840, py: -620, d }
    }

    #[test]
    fn loads_go_one_a_frame_nearest_first_and_leave_with_the_list() {
        let mut tv = TvModels::default();
        let list = [listed("far", 9.0), listed("near", 2.0)];
        let ident = dfo_scene::mat::trs([0.0; 3], 0.0, 0.0, 0.0, [1.0; 3]);
        let mut asked = Vec::new();
        tv.step(&list, false, |g| {
            asked.push(g.key.clone());
            None
        });
        assert!(asked.is_empty(), "nothing while the view is not up");
        let sorted = dfo_scene::travel_dungeon::dungeon_model_set(&list, 12);
        tv.step(&sorted, true, |g| {
            asked.push(g.key.clone());
            Some((7, ident, [-1.0, 0.0, -1.0, 1.0, 3.0, 1.0]))
        });
        assert_eq!(asked, ["near"], "the nearest first, one a frame");
        let far_ground = tv.draws(|_, _| [0.0; 3], |_, _| None, |_, _| 5.0, 1.0);
        assert_eq!(far_ground.len(), 1, "a pixel past the grid stands on the far ground");
        tv.step(&[], true, |_| None);
        assert!(tv.draws(|_, _| [0.0; 3], |_, _| None, |_, _| 0.0, 1.0).is_empty(), "let go with the list");
    }
}
