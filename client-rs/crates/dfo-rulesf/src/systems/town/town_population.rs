//! The town's wandering-walker pool (`src/systems/town/townPopulation.js`, DFU's PopulationManager): the 10 Hz tick
//! (the timer resets on fire), the spawn gate (the player inside the town's rectangle plus 62.5), the free shell
//! reused or minted up to the town's most, the promote by day beyond sight, and the recycle (four failed seeks, past
//! 150, or night). `maxPopulationFor` and `popAllowChange` are dfo-society `lw_living_town`; the allow-change here
//! takes the pool's own 3D distance, as the JS does. The walker's identity (RandomiseNPC: the guard roll, the outfit,
//! the face record, the name) is the host's: it is handed the pool's die and draws from it in the JS's order. The
//! walker's frame (its update and the anti-skate list) is the drawing track's. Walkers are the page's own sight; no
//! outcome rides on them.

use dfo_motor::jsmath::{cos, floor, hypot3, sin};
use dfo_society::lw_living_town::{max_population_for, POP_RECYCLE_DISTANCE, POP_VISIBLE_RANGE};

/// `POP_TICKS_PER_SECOND`.
pub const POP_TICKS_PER_SECOND: f64 = 10.0;
/// `POP_SPAWN_RADIUS`: the navgrid cells around the player a spawn is sought in.
pub const POP_SPAWN_RADIUS: f64 = 96.0;
/// `POP_MAX_SEEKS`: a walker that failed more seeks than this is recycled.
pub const POP_MAX_SEEKS: f64 = 4.0;
/// `POP_SPAWN_RANGE_OUTSIDE_RECT`: 2500 classic units past the town's rectangle.
pub const POP_SPAWN_RANGE_OUTSIDE_RECT: f64 = 2500.0 * 0.025;
/// `GUARD_CHANCE_DENOM`: one walker in this many is a guard (the host's identity roll).
pub const GUARD_CHANCE_DENOM: f64 = 32.0;
/// src/world/city/cityNavigation.js `NAV_CELL`: a navgrid cell's side in world units.
pub const NAV_CELL: f64 = 4096.0 * 0.025 / 64.0;

/// The town's navgrid, as the pool reads it (src/world/city/cityNavigation.js).
pub trait Nav {
    /// The grid's width and height in cells.
    fn size(&self) -> (f64, f64);
    /// `getRandomSpawnPosition(gx, gy, radius, 10, rand)`: a spawn's world x, z, or None.
    fn random_spawn(&mut self, gx: f64, gy: f64, radius: f64, rand: &mut dyn FnMut() -> f64) -> Option<(f64, f64)>;
}

/// A walker as the pool moves it.
pub trait Walker {
    fn pos(&self) -> [f64; 3];
    fn seek_count(&self) -> f64;
    /// `place(x, z)`: stand at a spawn.
    fn place(&mut self, x: f64, z: f64);
    /// `release()`: leave the street.
    fn release(&mut self);
}

/// One pool slot.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot<P> {
    pub person: P,
    pub active: bool,
    pub schedule_enable: bool,
    pub schedule_recycle: bool,
    pub visible: bool,
}

/// `TownPopulation`: the pool and its timer.
pub struct TownPopulation<P> {
    pub max_population: f64,
    pub pool: Vec<Slot<P>>,
    timer: f64,
}

/// `popAllowChange(dx, dz, viewYaw, dist)` with the caller's distance.
fn allow_change(dx: f64, dz: f64, view_yaw: f64, dist: f64) -> bool {
    let ahead = dx * sin(view_yaw) + dz * cos(view_yaw);
    dist > POP_VISIBLE_RANGE || ahead <= 0.0 || ahead.is_nan()
}

/// What a tick needs from the host besides the pool.
pub struct Host<'a, N, P> {
    pub nav: &'a mut N,
    /// `makePerson(GUARD_TEXTURE, false)`: an identity-less shell.
    pub make_person: &'a mut dyn FnMut() -> P,
    /// RandomiseNPC: the identity, drawn from the pool's die.
    pub randomise: &'a mut dyn FnMut(&mut P, &mut dyn FnMut() -> f64),
    /// The pool's die (`rand`).
    pub rand: &'a mut dyn FnMut() -> f64,
    /// `suppressSpawns()`: a racial override holding the promote.
    pub suppress_spawns: &'a dyn Fn() -> bool,
}

impl<P: Walker> TownPopulation<P> {
    /// A pool for a town of `total_blocks` blocks.
    pub fn new(total_blocks: f64) -> Self {
        TownPopulation { max_population: max_population_for(total_blocks), pool: Vec::new(), timer: 0.0 }
    }

    fn free_item(&mut self, make_person: &mut dyn FnMut() -> P) -> Option<usize> {
        if let Some(i) = self.pool.iter().position(|s| !s.active) {
            return Some(i);
        }
        if self.pool.len() as f64 >= self.max_population {
            return None;
        }
        self.pool.push(Slot {
            person: make_person(),
            active: false,
            schedule_enable: false,
            schedule_recycle: false,
            visible: false,
        });
        Some(self.pool.len() - 1)
    }

    /// `_tick(playerPos, viewYaw, isDay)`: one spawn at most, then the promote and recycle of every active walker.
    pub fn tick<N: Nav>(&mut self, h: &mut Host<'_, N, P>, player: [f64; 3], view_yaw: f64, is_day: bool) {
        let m = POP_SPAWN_RANGE_OUTSIDE_RECT;
        let (w, ht) = h.nav.size();
        let in_range =
            player[0] >= -m && player[0] <= w * NAV_CELL + m && player[2] >= -m && player[2] <= ht * NAV_CELL + m;
        if in_range {
            let (gx, gy) = (floor(player[0] / NAV_CELL), floor(player[2] / NAV_CELL));
            if let Some(i) = self.free_item(h.make_person) {
                if let Some((x, z)) = h.nav.random_spawn(gx, gy, POP_SPAWN_RADIUS, h.rand) {
                    let slot = &mut self.pool[i];
                    (h.randomise)(&mut slot.person, h.rand);
                    slot.person.place(x, z);
                    slot.active = true;
                    slot.schedule_enable = true;
                    slot.visible = false;
                }
            }
        }
        for it in self.pool.iter_mut().filter(|s| s.active) {
            let p = it.person.pos();
            let (dx, dz) = (p[0] - player[0], p[2] - player[2]);
            let dist = hypot3(dx, p[1] - player[1], dz);
            let allow = allow_change(dx, dz, view_yaw, dist);
            if it.schedule_enable && allow && is_day && !(h.suppress_spawns)() {
                it.schedule_enable = false;
                it.visible = true;
            }
            if it.person.seek_count() > POP_MAX_SEEKS || dist > POP_RECYCLE_DISTANCE || !is_day {
                it.schedule_recycle = true;
            }
            if it.schedule_recycle && allow {
                it.person.release();
                it.active = false;
                it.schedule_enable = false;
                it.schedule_recycle = false;
                it.visible = false;
            }
        }
    }

    /// `update`'s clock: `dt` added, and one tick when it reaches a tenth of a second (the timer then resets to 0,
    /// the remainder dropped). Answers whether it ticked.
    pub fn step<N: Nav>(
        &mut self,
        h: &mut Host<'_, N, P>,
        dt: f64,
        player: [f64; 3],
        view_yaw: f64,
        is_day: bool,
    ) -> bool {
        self.timer += dt;
        if self.timer >= 1.0 / POP_TICKS_PER_SECOND {
            self.timer = 0.0;
            self.tick(h, player, view_yaw, is_day);
            return true;
        }
        false
    }

    /// `retire(person)`: the walker in slot `i` leaves the street at once; its slot is free. Answers whether `i` is a
    /// slot of this pool.
    pub fn retire(&mut self, i: usize) -> bool {
        let Some(it) = self.pool.get_mut(i) else { return false };
        if it.active {
            it.person.release();
        }
        it.active = false;
        it.schedule_enable = false;
        it.schedule_recycle = false;
        it.visible = false;
        true
    }
}
