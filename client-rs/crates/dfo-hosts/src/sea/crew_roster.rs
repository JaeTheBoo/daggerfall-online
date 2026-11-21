//! The living crews' bookkeeping (src/scenes/naval/navalCrew.js `createNavalCrew`: `sync`, `standDown`, `frame`, `take`,
//! `speech`, `batches`, `reset`): which ships stand their crew, in whose people flats' places, how many stand, and
//! where each hand's sprite stands this frame. The walk on her deck is dfo-sea's [`CrewLife`]; the sprite's
//! animation is dfo-mobiles' `MobileUnit` (the app holds one a [`Sprite::id`], fed `origin`, `yaw`, `moving` and
//! `swings`); how many stand is the server's (`count`).
//!
//! Not here: the hands' Morrowind bodies (`drawBodies`, the population lane) and the textures' uploads, the app's.

use std::collections::HashSet;

use dfo_scene::prefab::{NodeId, PrefabTree};
use dfo_sea::crew::{main_level, CrewLife, Deck, Gender, RosterHand, StepCtx, Taken, CREW_MUSTER_M, DECK_STEP};
use serde_json::Value;

use super::crew::{hand_pose, head_of, into_deck};
use super::pool::NPC_FLAT_ARCHIVES;

/// One of a hull's people flats (`peopleFlatsOf`): its node, where its feet stand in her deck's frame, and its
/// renderer's switch as she was stood (`was`).
#[derive(Clone, Debug, PartialEq)]
pub struct PeopleFlat {
    pub node: NodeId,
    pub archive: i64,
    pub record: i64,
    pub feet: [f64; 3],
    was: Option<Value>,
}

/// Her mesh node's matrix as f64 (the JS's matrix elements read as numbers).
fn deck_matrix(tree: &PrefabTree, mesh_object: NodeId) -> [f64; 16] {
    tree.world_matrix(mesh_object).map(|v| v as f64)
}

/// `peopleFlatsOf`: each active billboard node of a people archive under `root`, with a renderer, its feet in the
/// deck's frame (her mesh node's).
pub fn people_flats_of(tree: &PrefabTree, root: NodeId, mesh_object: NodeId) -> Vec<PeopleFlat> {
    let m = deck_matrix(tree, mesh_object);
    let mut out = Vec::new();
    let mut stack: Vec<NodeId> = tree.node(root).children.iter().rev().copied().collect();
    while let Some(c) = stack.pop() {
        let node = tree.node(c);
        if !node.active_self {
            continue;
        }
        if let (Some(bb), Some(_)) = (node.component("DaggerfallBillboard"), node.component("MeshRenderer")) {
            let archive = bb["Summary"]["Archive"].as_i64().unwrap_or(-1);
            if NPC_FLAT_ARCHIVES.contains(&archive) {
                let w = tree.world_matrix(c).map(|v| v as f64);
                let h = bb["Summary"]["Size"][1].as_f64().unwrap_or(1.8);
                out.push(PeopleFlat {
                    node: c,
                    archive,
                    record: bb["Summary"]["Record"].as_i64().unwrap_or(0),
                    feet: into_deck(&m, [w[12], w[13] - h / 2.0, w[14]]),
                    was: None,
                });
            }
        }
        stack.extend(node.children.iter().rev());
    }
    out
}

fn set_flat_enabled(tree: &mut PrefabTree, node: NodeId, v: Value) {
    if let Some(r) = tree.node_mut(node).component_mut("MeshRenderer") {
        r["m_Enabled"] = v;
    }
}

/// One hand's sprite: what the app's MobileUnit and billboard read.
#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    /// The people lane's id (`crew:<n>`).
    pub id: String,
    pub mobile: f64,
    pub female: bool,
    /// His feet in the world.
    pub origin: [f64; 3],
    /// His facing in the world (atan2 of x over z).
    pub yaw: f64,
    pub moving: bool,
    /// Each swing at his work begun, one blow.
    pub swings: u32,
    swinging: bool,
    /// His sprite's height, set by the app once his unit's record is read; his line stands over it.
    pub height: Option<f64>,
    /// Turned in below her deck: kept, not drawn.
    pub below: bool,
    pub conceal: Option<String>,
}

/// One crewed ship this frame, as the naval host names her (`sync`'s list).
pub struct CrewWant<'a, D: Deck> {
    pub key: String,
    /// Her boat's root and mesh node in the pool's tree.
    pub root: NodeId,
    pub mesh_object: NodeId,
    /// Her hull's deck (asked only when her crew first stands).
    pub deck: &'a dyn Fn() -> Option<D>,
    pub count: usize,
    pub roster_of: &'a dyn Fn() -> Vec<RosterHand>,
    pub seed: u32,
    pub faction: Option<String>,
    pub battle: bool,
    pub struck: bool,
    pub toward: Option<[f64; 3]>,
    pub way: Option<&'static str>,
    pub hold: bool,
    /// Her hands ashore with the player (roster places).
    pub away: Option<HashSet<usize>>,
    pub work: f64,
    pub home: Option<String>,
    pub conceal: Option<String>,
}

/// A standing crew.
pub struct CrewShip<D: Deck> {
    pub key: String,
    pub root: NodeId,
    pub mesh_object: NodeId,
    pub life: CrewLife<D>,
    pub flats: Vec<PeopleFlat>,
    /// A sprite a member (by the member's index), None once he is gone.
    pub sprites: Vec<Option<Sprite>>,
    pub battle: bool,
    pub struck: bool,
    pub held: bool,
    pub seed: u32,
    pub home: Option<String>,
    pub toward: Option<[f64; 3]>,
    pub way: Option<&'static str>,
    pub work: f64,
    pub conceal: Option<String>,
}

/// One hand's line over his head.
#[derive(Clone, Debug, PartialEq)]
pub struct CrewLine {
    pub key: String,
    pub member: usize,
    pub head: [f64; 3],
    pub text: String,
    pub kind: &'static str,
}

/// A hand taken off her deck (`take`): his class, his sex, his feet in the world and his facing.
#[derive(Clone, Debug, PartialEq)]
pub struct TakenHand {
    pub mobile: f64,
    pub gender: Gender,
    pub feet: [f64; 3],
    pub yaw: f64,
}

/// The crew host's bookkeeping.
pub struct CrewRoster<D: Deck> {
    pub ships: Vec<CrewShip<D>>,
    ids: u64,
}

impl<D: Deck> Default for CrewRoster<D> {
    fn default() -> Self {
        CrewRoster { ships: Vec::new(), ids: 0 }
    }
}

impl<D: Deck> CrewRoster<D> {
    pub fn new() -> Self {
        Self::default()
    }

    fn sprite(&mut self, mobile: f64, gender: Gender) -> Sprite {
        self.ids += 1;
        Sprite {
            id: format!("crew:{}", self.ids),
            mobile,
            female: matches!(gender, Gender::Female),
            origin: [0.0; 3],
            yaw: 0.0,
            moving: false,
            swings: 0,
            swinging: false,
            height: None,
            below: false,
            conceal: None,
        }
    }
    /// Sprites for every standing member who has none.
    fn fill_sprites(&mut self, k: usize) {
        let ship = &self.ships[k];
        let want: Vec<(usize, f64, Gender)> = ship
            .life
            .members
            .iter()
            .enumerate()
            .filter(|(i, m)| !m.gone && ship.sprites.get(*i).is_none_or(Option::is_none))
            .map(|(i, m)| (i, m.mobile, m.gender))
            .collect();
        for (i, mobile, gender) in want {
            let s = self.sprite(mobile, gender);
            let sprites = &mut self.ships[k].sprites;
            if sprites.len() <= i {
                sprites.resize(i + 1, None);
            }
            sprites[i] = Some(s);
        }
    }

    /// `standDown`: her sprites gone, the mod's flats stand again.
    fn stand_down(tree: &mut PrefabTree, ship: &mut CrewShip<D>) {
        ship.sprites.clear();
        for f in &ship.flats {
            set_flat_enabled(tree, f.node, f.was.clone().unwrap_or(Value::Null));
        }
    }

    /// `sync`: the crewed ships this frame. One not named stands down (a re-keyed hull keeps her crew under her new
    /// key); one first seen stands her crew in her flats' places (never the rowers below her deck); one standing is
    /// kept to `count`; a `hold` crew is off her deck until the hold ends.
    pub fn sync(&mut self, tree: &mut PrefabTree, list: &[CrewWant<D>]) {
        let want: HashSet<&str> = list.iter().map(|w| w.key.as_str()).collect();
        for w in list {
            if self.ships.iter().any(|s| s.key == w.key) {
                continue;
            }
            if let Some(s) = self.ships.iter_mut().find(|s| s.root == w.root && !want.contains(s.key.as_str())) {
                s.key = w.key.clone();
            }
        }
        let mut k = 0;
        while k < self.ships.len() {
            if want.contains(self.ships[k].key.as_str()) {
                k += 1;
            } else {
                let mut ship = self.ships.remove(k);
                Self::stand_down(tree, &mut ship);
            }
        }
        for w in list {
            let mut at = self.ships.iter().position(|s| s.key == w.key);
            if let Some(i) = at {
                if self.ships[i].root != w.root || (self.ships[i].held && !w.hold) {
                    let mut ship = self.ships.remove(i);
                    Self::stand_down(tree, &mut ship);
                    at = None;
                }
            }
            let i = match at {
                Some(i) => i,
                None => {
                    let Some(deck) = (w.deck)() else { continue };
                    if deck.count() == 0 || !(w.hold || w.count > 0) {
                        continue;
                    }
                    let main = main_level(&deck.cells());
                    let mut flats: Vec<PeopleFlat> = people_flats_of(tree, w.root, w.mesh_object)
                        .into_iter()
                        .filter(|f| f.feet[1] >= main - DECK_STEP)
                        .collect();
                    for f in &mut flats {
                        let r = tree.node(f.node).component("MeshRenderer");
                        f.was = Some(r.map(|r| r["m_Enabled"].clone()).unwrap_or(Value::Null));
                        set_flat_enabled(tree, f.node, Value::Bool(false));
                    }
                    let roster = if w.hold { Vec::new() } else { (w.roster_of)() };
                    let places: Vec<[f64; 3]> = flats.iter().map(|f| f.feet).collect();
                    let life = CrewLife::new(Some(deck), &roster, w.seed, &places, w.faction.as_deref());
                    self.ships.push(CrewShip {
                        key: w.key.clone(),
                        root: w.root,
                        mesh_object: w.mesh_object,
                        life,
                        flats,
                        sprites: Vec::new(),
                        battle: false,
                        struck: false,
                        held: w.hold,
                        seed: w.seed,
                        home: w.home.clone(),
                        toward: None,
                        way: None,
                        work: 0.0,
                        conceal: None,
                    });
                    let i = self.ships.len() - 1;
                    self.fill_sprites(i);
                    i
                }
            };
            let at_pos = tree.position(w.root);
            let ship = &mut self.ships[i];
            ship.battle = w.battle;
            ship.struck = w.struck;
            ship.work = if w.work.is_finite() { w.work } else { 0.0 };
            ship.conceal = w.conceal.clone();
            ship.toward = w.toward.filter(|t| (t[0] - at_pos[0]).hypot(t[2] - at_pos[2]) <= CREW_MUSTER_M);
            ship.way = if ship.toward.is_some() { w.way } else { None };
            let off = w.away.as_ref().map_or(0, |a| ship.life.away(a));
            let count = if off > 0 && !w.hold { w.count.saturating_sub(off) } else { w.count };
            if w.away.is_some() {
                self.fill_sprites(i);
            }
            let ship = &mut self.ships[i];
            if w.hold && !ship.held {
                ship.held = true;
                ship.life.take(usize::MAX, 0);
            } else if !w.hold && ship.life.standing() > count {
                ship.life.trim(count);
            } else if !w.hold && ship.life.standing() < count {
                let roster = if ship.life.members.len() < count { (w.roster_of)() } else { Vec::new() };
                ship.life.restore(count, &roster);
                self.fill_sprites(i);
            }
        }
    }

    /// The crews' frame: each stepped (`ctx_of(key, ctx)` fills her step's word over her battle and struck), then each
    /// hand carried out of her deck's frame by her mesh node now, his facing turned with her.
    pub fn frame(&mut self, tree: &PrefabTree, dt: f64, ctx_of: &mut dyn FnMut(&str, &mut StepCtx<'static>)) {
        for ship in &mut self.ships {
            let mut ctx = StepCtx { battle: ship.battle, struck: ship.struck, ..Default::default() };
            ctx_of(&ship.key, &mut ctx);
            ship.life.step(dt, &mut ctx);
            let m = deck_matrix(tree, ship.mesh_object);
            for (i, member) in ship.life.members.iter().enumerate() {
                let Some(slot) = ship.sprites.get_mut(i) else { continue };
                if member.gone {
                    *slot = None;
                    continue;
                }
                let Some(s) = slot.as_mut() else { continue };
                s.below = member.below;
                if member.below {
                    continue;
                }
                let pose = hand_pose(&m, member.pos, member.yaw);
                s.origin = pose.origin;
                s.yaw = pose.yaw;
                s.moving = member.moving;
                if member.swing && !s.swinging {
                    s.swings += 1;
                }
                s.swinging = member.swing;
                s.conceal = ship.conceal.clone();
            }
        }
    }

    /// Every standing hand's sprite, for the world's people pass (`batches`): none below her deck.
    pub fn sprites(&self) -> impl Iterator<Item = &Sprite> {
        self.ships.iter().flat_map(|s| s.sprites.iter().flatten()).filter(|s| !s.below)
    }
    pub fn sprite_mut(&mut self, id: &str) -> Option<&mut Sprite> {
        self.ships.iter_mut().flat_map(|s| s.sprites.iter_mut().flatten()).find(|s| s.id == id)
    }

    /// The lines over their heads (`speech`): only a hand whose sprite's height is known.
    pub fn speech(&self) -> Vec<CrewLine> {
        let mut out = Vec::new();
        for ship in &self.ships {
            for (member, text, kind) in ship.life.speech() {
                let Some(Some(s)) =
                    ship.life.members.iter().position(|m| m.i == member).and_then(|k| ship.sprites.get(k))
                else {
                    continue;
                };
                let Some(h) = s.height else { continue };
                out.push(CrewLine {
                    key: ship.key.clone(),
                    member,
                    head: head_of(s.origin, h),
                    text: text.to_string(),
                    kind,
                });
            }
        }
        out
    }

    /// `take`: up to `n` of a ship's crew off her deck (`from` standing men passed over first), each where he stands in
    /// the world now and which way he faces; their sprites gone.
    pub fn take(&mut self, tree: &PrefabTree, key: &str, n: usize, from: usize) -> Vec<TakenHand> {
        let Some(ship) = self.ships.iter_mut().find(|s| s.key == key) else { return Vec::new() };
        if n == 0 {
            return Vec::new();
        }
        let m = deck_matrix(tree, ship.mesh_object);
        let out = ship
            .life
            .take(n, from)
            .into_iter()
            .map(|t: Taken| {
                let pose = hand_pose(&m, t.pos, t.yaw);
                TakenHand { mobile: t.mobile, gender: t.gender, feet: pose.origin, yaw: pose.yaw }
            })
            .collect();
        for (i, member) in ship.life.members.iter().enumerate() {
            if member.gone {
                if let Some(s) = ship.sprites.get_mut(i) {
                    *s = None;
                }
            }
        }
        out
    }

    /// A crew stood down and forgotten (`reset`): the next sync stands her again whole.
    pub fn reset(&mut self, tree: &mut PrefabTree, key: &str) {
        if let Some(i) = self.ships.iter().position(|s| s.key == key) {
            let mut ship = self.ships.remove(i);
            Self::stand_down(tree, &mut ship);
        }
    }
    pub fn has(&self, key: &str) -> bool {
        self.ships.iter().any(|s| s.key == key)
    }
    /// Every crew stood down, the flats all back (`clear`).
    pub fn clear(&mut self, tree: &mut PrefabTree) {
        for mut ship in std::mem::take(&mut self.ships) {
            Self::stand_down(tree, &mut ship);
        }
    }
}
