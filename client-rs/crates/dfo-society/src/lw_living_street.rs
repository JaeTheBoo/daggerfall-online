//! The living town's street (src/systems/livingWorld/livingTown.js `where`, `_tick`, `update`): where each resident's day has them this
//! minute, the census read four times a second (who is wanted on the street, the circles and the incidents at the
//! spots, the places of those alone), and every body laid each frame - walking its path, stepping aside, running
//! from a monster, held by the politeness gate.

use crate::lw_census::Resident;
use crate::lw_living_town::*;
use crate::lw_looks::{still_flat_of, still_role_of, town_class_of};
use crate::lw_meetups::{
    alone_stand, alone_stands, circles_stands, line_minutes, spot_circles, spot_round, Circle, CircleShape, Present,
    Spot as MSpot, Stand, Talker, GATHER_BEAT_S, ROUND_S,
};
use crate::lw_seed::text_seed;
use crate::lw_stir::{cutpurse_run, spot_incidents, stir_loud, SpotDoor, SpotStay, StirWho, CAUGHT_M, CHASE_M};
use crate::lw_town_paths::{point_on_line, PathLine};
use crate::town_js::{atan2, cos, hypot, sin, text_order};
use dfo_sheet::js::{max, min};
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::rc::Rc;

/// Where a resident's day has them: on a walk (`moving`), at a stay, or a walk not searched yet (`pending`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Where {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub moving: bool,
    pub e: LEntry,
    pub pending: bool,
    pub from_door: bool,
    pub run: bool,
}

impl Where {
    fn at(x: f64, z: f64, yaw: f64, moving: bool, e: LEntry) -> Where {
        Where { x, z, yaw, moving, e, pending: false, from_door: false, run: false }
    }
}

/// Being frightened this frame: what of, and whether they still run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fear {
    at: [f64; 2],
    run: bool,
}

impl LivingTown {
    /// A spot as the meetings read it.
    pub(crate) fn mspot(&self, g: Gid) -> MSpot {
        let s = self.spot(g);
        MSpot { x: s.x, z: s.z, key: Some(s.key.clone()) }
    }

    /// Where one alone stands about a spot (their own place).
    pub(crate) fn alone_stand_at(&mut self, g: Gid, id: &str) -> Stand {
        let spot = self.mspot(g);
        let street = street_of(&self.nav, &self.places);
        alone_stand(&spot, id, Some((&street, &mut self.keep)))
    }

    /// The walk's line, if its path is known (outer none: not searched yet; inner none: no way).
    fn line(&mut self, e: &LEntry, search: bool) -> Option<Option<PathLine>> {
        let (Some(a), Some(b)) = (e.from, e.to) else { return Some(None) };
        let (a, b) = (self.spot(a).cell, self.spot(b).cell);
        if let Some(known) = self.paths.get(a, b) {
            return Some(known.cloned());
        }
        if !search {
            return None;
        }
        let first = self.on_street;
        self.paths.want(&*self.grid, a, b, first).map(|l| l.cloned())
    }

    /// How far along a walk's line at minute `t`, and when it arrives: the day's pace, never slower, to WALK_FAST.
    fn walked(&self, e: &LEntry, line: &PathLine, t: f64) -> (f64, f64) {
        let dur = max(1e-6, e.t1 - e.t0);
        let v = min(self.mpm * WALK_FAST, max(self.mpm, line.len / dur));
        ((t - e.t0) * v, e.t0 + line.len / v)
    }

    /// `where(res, t, search)`: where a resident's day has them at minute `t`, or none indoors.
    pub fn where_at(&mut self, res: &Res, t: f64, search: bool) -> Option<Where> {
        let at = self.entry_of(res, t)?;
        let mut e = at.e;
        let mut after = at.next;
        if e.kind != "walk" {
            if let Some(prev) = at.prev.filter(|p| p.kind == "walk") {
                if let Some(Some(line)) = self.line(&prev, search) {
                    if self.walked(&prev, &line, t).1 > t {
                        after = Some(e);
                        e = prev;
                    }
                }
            }
        }
        if e.kind == "walk" {
            let line = match self.line(&e, search) {
                None => {
                    let f = e.from.map(|g| (self.spot(g).x, self.spot(g).z)).unwrap_or_default();
                    return Some(Where { pending: true, ..Where::at(f.0, f.1, 0.0, false, e) });
                }
                Some(None) => return None,
                Some(Some(line)) => line,
            };
            let (s, _) = self.walked(&e, &line, t);
            if let Some(held) = self.held_run(res, &e, &line, s) {
                return Some(held);
            }
            if s < line.len {
                let (x, z, yaw) = if e.pair == Some(Some(1)) {
                    self.at_shoulder(&line, s)
                } else {
                    let k = self.file_of(res, &e);
                    point_on_line(&line, max(0.0, s - k * FILE_M))
                };
                let from_door = e.from.is_some_and(|g| self.spot(g).kind == "door") && (t - e.t0) < DOOR_POP_MIN;
                return Some(Where { from_door, ..Where::at(x, z, yaw, true, e) });
            }
            match after {
                Some(a) if a.outdoor() && a.kind != "walk" => e = a,
                _ => return None,
            }
        }
        if !e.outdoor() {
            return None;
        }
        let spot = e.at?;
        let c = self.in_circle.get(&res.id).filter(|c| c.spot == spot).map(|c| c.place);
        let alone = if c.is_some() { None } else { self.alone_at.get(&res.id).copied() };
        let st = match (c, alone) {
            (Some(p), _) => p,
            (None, Some(a)) if a.spot == spot => Stand { x: a.x, z: a.z, yaw: a.yaw },
            _ => self.alone_stand_at(spot, &res.id),
        };
        let mine = self.in_stir(&res.id).cloned();
        let other = match &mine {
            Some(m) if m.spot == spot => self.alone_at.get(&m.other).copied(),
            _ => None,
        };
        let loud = match &mine {
            Some(m) if m.spot == spot => None,
            _ => self.stir_at.get(&self.spot(spot).key).map(|x| (x.1, x.2)),
        };
        let yaw = if let Some(o) = other.filter(|o| o.spot == spot) {
            atan2(o.x - st.x, o.z - st.z)
        } else if e.kind == "post" && c.is_none() {
            self.spot(spot).yaw
        } else if let Some((lx, lz)) = loud {
            atan2(lx - st.x, lz - st.z)
        } else {
            st.yaw
        };
        if let Some(ran) = self.ran_to.get(&res.id) {
            if ran.spot == spot && t >= ran.e.t0 && t < ran.until && mine.is_none() {
                return Some(Where::at(ran.x, ran.z, ran.yaw, false, e));
            }
        }
        Some(self.run_of(res, &e, t).unwrap_or(Where::at(st.x, st.z, yaw, false, e)))
    }

    pub(crate) fn in_stir(&self, id: &str) -> Option<&InStir> {
        self.in_stir.iter().find(|(k, _)| k == id).map(|(_, v)| v)
    }

    /// A cutpurse off from where they ran to, waiting there till their next walk's pace has come so far.
    fn held_run(&mut self, res: &Resident, e: &LEntry, line: &PathLine, s: f64) -> Option<Where> {
        let key = (e.from.map(|g| self.spot(g).cell)?, e.to.map(|g| self.spot(g).cell)?);
        let ran = self.ran_to.get_mut(&res.id)?;
        if ran.walk.map(|w| w.uid) != Some(e.uid) {
            return None;
        }
        if ran.line != Some(key) {
            ran.line = Some(key);
            let (mut best, mut join) = (f64::INFINITY, -1.0);
            let top = min(line.len, JOIN_SPAN_M);
            let mut k = 0.0;
            while k <= top {
                let q = point_on_line(line, k);
                let d = hypot(q.0 - ran.x, q.1 - ran.z);
                if d < best {
                    best = d;
                    join = k;
                }
                k += 0.5;
            }
            ran.join = Some(if best <= JOIN_M { join } else { -1.0 });
        }
        let join = ran.join.unwrap_or(-1.0);
        if join < 0.0 || s >= join {
            return None;
        }
        Some(Where::at(ran.x, ran.z, ran.yaw, false, ran.e))
    }

    /// A cutpurse's run (and the watch's after them), or none for anyone else.
    fn run_of(&mut self, res: &Resident, e: &LEntry, t: f64) -> Option<Where> {
        let at = e.at?;
        let mine = self.in_stir(&res.id).cloned();
        let g = if mine.is_some() { None } else { self.stir_voice.get(&res.id).cloned() };
        let inc = match (&mine, &g) {
            (Some(m), _) if m.spot == at && m.inc.inc.kind == "cutpurse" => m.inc.clone(),
            (None, Some(g)) if g.inc.kind == "cutpurse" && g.inc.spot == self.spot(at).key => g.clone(),
            _ => return None,
        };
        if mine.is_some() && inc.inc.members[0].id != res.id {
            return None;
        }
        let thief = mine.is_some();
        let over = thief && t >= inc.inc.end;
        let from = self.alone_at.get(&inc.inc.members[0].id).copied();
        let walk = match inc.who.first() {
            Some(r) => self.next_walk(&r.clone(), e, t),
            None => None,
        };
        let way = match from {
            Some(f) if f.spot == at => {
                let mark = self.alone_at.get(&inc.inc.members[1].id).copied();
                let toward = walk.and_then(|w| w.to).map(|g| (self.spot(g).x, self.spot(g).z));
                self.chase_way_of(&inc, (f.x, f.z), mark.map(|m| (m.x, m.z)), toward)
            }
            _ => None,
        };
        let r = cutpurse_run(
            &inc.inc,
            if over { inc.inc.end - 1e-6 } else { t },
            self.base_rate(),
            FLEE_SPEED,
            way.map_or(CHASE_M, |w| w.len),
        );
        let (r, from, way) = (r?, from?, way?);
        let d = if thief { r.thief } else { r.guard };
        if !thief && d <= 0.0 {
            return None;
        }
        let caught = inc.inc.guard.is_some() && r.thief >= way.len && r.guard >= r.thief - CAUGHT_M - 1e-6;
        let yaw = atan2(way.dx, way.dz) + if thief && caught { PI } else { 0.0 };
        let (x, z) = (from.x + way.dx * d, from.z + way.dz * d);
        if thief {
            let until = walk.map_or(e.t1, |w| w.t0);
            self.ran_to
                .insert(res.id.clone(), RanTo { spot: at, e: *e, walk, x, z, yaw, until, line: None, join: None });
            if self.ran_to.len() > 256 {
                self.ran_to.retain(|_, h| !(h.until < t - crate::lw_day_plan::DAY_MIN));
            }
        }
        if over {
            return Some(Where::at(x, z, yaw, false, *e));
        }
        let moving = if thief { r.thief < way.len } else { r.guard < r.thief - CAUGHT_M - 1e-6 };
        Some(Where { run: true, ..Where::at(x, z, yaw, moving, *e) })
    }

    /// A resident's walk on after their stay `e` (their plan's next), or none.
    fn next_walk(&mut self, res: &Res, e: &LEntry, t: f64) -> Option<LEntry> {
        let plan = self.plan_of(res, self.day_of(t));
        let i = plan.iter().position(|x| x.uid == e.uid)? + 1;
        plan.iter().skip(i).find(|x| x.kind == "walk").copied()
    }

    /// The cutpurse's way off: the first of eight bearings by turns the street holds clear for CHASE_M (else the
    /// one it holds clear farthest, RUN_MIN_M or more). Kept by incident.
    fn chase_way_of(
        &mut self,
        inc: &Inc,
        from: (f64, f64),
        mark: Option<(f64, f64)>,
        toward: Option<(f64, f64)>,
    ) -> Option<Way> {
        if let Some(w) = self.chase_ways.get(&inc.uid) {
            return *w;
        }
        let away = match mark {
            Some(m) => atan2(from.0 - m.0, from.1 - m.1),
            None => f64::from(inc.inc.seed % 628) / 100.0,
        };
        let next = match toward {
            Some(t) if hypot(t.0 - from.0, t.1 - from.1) > 1.0 => atan2(t.0 - from.0, t.1 - from.1),
            _ => f64::NAN,
        };
        let side = if sin(next - away) >= 0.0 { PI / 2.0 } else { -PI / 2.0 };
        let b0 = if !next.is_finite() {
            away
        } else if cos(next - away) > 0.0 {
            next
        } else {
            away + side
        };
        let street = street_of(&self.nav, &self.places);
        let (mut way, mut best): (Option<Way>, Option<Way>) = (None, None);
        for k in [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0] {
            let b = b0 + (k * PI) / 4.0;
            let (dx, dz) = (sin(b), cos(b));
            let len = min(CHASE_M, street.reach(from.0, from.1, from.0 + dx * CHASE_M, from.1 + dz * CHASE_M));
            if len >= CHASE_M - 1e-6 {
                way = Some(Way { dx, dz, len: CHASE_M });
                break;
            }
            if len >= RUN_MIN_M && best.is_none_or(|b| len > b.len + 1e-6) {
                best = Some(Way { dx, dz, len });
            }
        }
        let way = way.or(best);
        self.chase_ways.insert(inc.uid, way);
        way
    }

    /// The second of a patrol's pair at the first's shoulder: to his right where the street holds it, to his left
    /// where only that does, else a pace behind him.
    fn at_shoulder(&self, line: &PathLine, s: f64) -> (f64, f64, f64) {
        let p = point_on_line(line, s);
        let (rx, rz) = (cos(p.2), -sin(p.2));
        let street = street_of(&self.nav, &self.places);
        for side in [PAIR_SIDE_M, -PAIR_SIDE_M] {
            let (x, z) = (p.0 + rx * side, p.1 + rz * side);
            if street.holds(x, z) {
                return (x, z, p.2);
            }
        }
        let b = point_on_line(line, max(0.0, s - PAIR_BEHIND_M));
        (b.0, b.1, p.2)
    }

    /// One's place in a company leaving one place together: how many left before them within FILE_MIN.
    fn file_of(&mut self, res: &Resident, e: &LEntry) -> f64 {
        let Some(from) = e.from else { return 0.0 };
        let key = self.spot(from).key.clone();
        let day = self.day_of(e.t0);
        self.walks_from(day);
        let Some(list) = self.departures.as_ref().and_then(|d| d.val.from.get(&key)) else { return 0.0 };
        let Some(mut i) = list.iter().position(|w| w.uid == e.uid || (w.id == res.id && w.t0 == e.t0)) else {
            return 0.0;
        };
        let mut k = 0.0;
        while i > 0 && list[i].t0 - list[i - 1].t0 <= FILE_MIN {
            i -= 1;
            k += 1.0;
        }
        k
    }

    /// The day's walks by where they leave from, each list in order - made again when a plan is.
    fn walks_from(&mut self, day: f64) {
        if self.departures.as_ref().is_some_and(|d| d.day != day) {
            swap_day(&mut self.departures, day);
        }
        if self.departures.as_ref().is_some_and(|d| d.day == day && d.val.gen == self.plan_gen) {
            return;
        }
        let mut all: Vec<Res> = self.people_of(day).to_vec();
        all.extend(self.crew_of.iter().map(|c| c.res.clone()));
        let mut from: HashMap<String, Vec<Departure>> = HashMap::new();
        for res in &all {
            for e in self.plan_of(res, day).iter() {
                if e.kind != "walk" || matches!(e.pair, Some(Some(_))) {
                    continue;
                }
                let Some(f) = e.from else { continue };
                from.entry(self.spot(f).key.clone()).or_default().push(Departure {
                    t0: e.t0,
                    id: res.id.clone(),
                    uid: e.uid,
                });
            }
        }
        for list in from.values_mut() {
            dfo_js::sort_by(list, |a, b| {
                ({
                    let d = a.t0 - b.t0;
                    if d != 0.0 && !d.is_nan() {
                        crate::town_js::order(d)
                    } else {
                        text_order(&a.id, &b.id)
                    }
                }) as i8 as f64
            });
        }
        let other = beside_day(self.departures.take(), day);
        self.departures = Some(Box::new(Kept { day, val: Departures { gen: self.plan_gen, from }, other }));
    }

    /// Whether one is of an incident running now.
    pub(crate) fn stirring(&self, id: &str) -> bool {
        self.in_stir(id).is_some_and(|x| self.now >= x.inc.inc.t0 && self.now < x.inc.inc.end)
    }

    // ── the census ──

    /// The census read: who is wanted on the street now, and the circles at the spots.
    pub(crate) fn tick(&mut self, player: [f64; 3]) {
        self.ticking = true;
        self.roads_miss = None;
        self.tick_now(player);
        self.ticking = false;
        self.roads_miss = None;
    }

    fn tick_now(&mut self, player: [f64; 3]) {
        let t = self.now;
        let day = self.day_of(t);
        for i in 0..self.pool.len() {
            if let Some(r) = self.pool[i].res.clone().filter(|_| !self.pool[i].active) {
                self.take(&r);
                self.free(i);
            }
        }
        let round_min = ROUND_S * self.base_rate();
        let mut presence: Vec<(String, Vec<Present>)> = Vec::new();
        let mut spot_of: HashMap<String, Gid> = HashMap::new();
        let mut absent: HashSet<String> = HashSet::new();
        let mut alive: Vec<Res> = Vec::new();
        let mut everyone: Vec<Res> = Vec::new();
        let mut lent: Vec<Res> = Vec::new();
        let mut wanted: Vec<(Res, f64)> = Vec::new();
        let mut pending: Vec<(Res, f64)> = Vec::new();
        self.dock_spot();
        let mut all: Vec<Res> = self.people_of(day).to_vec();
        all.extend(self.crews_now());
        for res in &all {
            let away = self.away(res);
            if !away && self.gone(res) {
                continue;
            }
            if away {
                lent.push(res.clone());
            }
            everyone.push(res.clone());
            let plan = self.plan_of(res, day);
            let mut i = entry_at(&plan, t).map_or(0, |i| i as i64);
            while i >= 0 {
                let Some(e) = plan.get(i as usize) else { break };
                if !(e.t1 > t - 2.0 * round_min) {
                    break;
                }
                i -= 1;
                if e.t0 > t || e.kind == "walk" || !e.outdoor() {
                    continue;
                }
                let Some(at) = e.at else { continue };
                let key = self.spot(at).key.clone();
                let p = Present { who: talker(res), t0: e.t0, t1: e.t1 };
                match presence.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, l)) => l.push(p),
                    None => presence.push((key.clone(), vec![p])),
                }
                spot_of.insert(key, at);
            }
            if away {
                continue;
            }
            if self.taken.get(&res.id) == Some(&day) || self.host.dead_at(res, t) {
                absent.insert(res.id.clone());
                if let Some(row) = self.row_of(res) {
                    self.free(row);
                }
                continue;
            }
            alive.push(res.clone());
        }
        self.in_circle.clear();
        self.circled.clear();
        self.holding.clear();
        self.in_stir.clear();
        self.stir_at.clear();
        self.stir_voice.clear();
        for res in &lent {
            absent.insert(res.id.clone());
        }
        let stirs = self.stir_of(day, &everyone);
        let mut keys: Vec<String> = presence.iter().map(|(k, _)| k.clone()).collect();
        for (k, _) in &stirs.by {
            if !keys.contains(k) {
                keys.push(k.clone());
            }
        }
        let base = self.base_rate();
        for key in keys {
            let list: Vec<Present> =
                presence.iter().find(|(k, _)| *k == key).map(|(_, l)| l.clone()).unwrap_or_default();
            let round = spot_round(&key, t, round_min);
            let inc = stirs.at(&key).and_then(|l| l.iter().find(|x| x.inc.round == round.round)).cloned();
            if list.len() < 2 && inc.is_none() {
                continue;
            }
            let Some(spot) = spot_of.get(&key).copied().or_else(|| stirs.spots.get(&key).copied()) else { continue };
            if let Some(inc) = &inc {
                let mut whole = inc.inc.members.iter().all(|m| !absent.contains(&m.id));
                if whole {
                    for m in &inc.who {
                        let still = inc.inc.end > t
                            || self.entry_of(m, t).and_then(|a| a.e.at).is_some_and(|a| self.spot(a).key == key);
                        if !still {
                            whole = false;
                            break;
                        }
                    }
                }
                if whole {
                    let keeps = inc.inc.members[usize::from(inc.inc.anchor)].id.clone();
                    for (i, m) in inc.inc.members.iter().enumerate() {
                        let x = InStir {
                            inc: inc.clone(),
                            spot,
                            other: inc.inc.members[1 - i].id.clone(),
                            keeps: keeps.clone(),
                        };
                        match self.in_stir.iter_mut().find(|(k, _)| *k == m.id) {
                            Some(slot) => slot.1 = x,
                            None => self.in_stir.push((m.id.clone(), x)),
                        }
                    }
                    if let Some(g) = inc.inc.guard.as_ref().filter(|g| !absent.contains(&g.id)) {
                        self.stir_voice.insert(g.id.clone(), inc.clone());
                    }
                }
            }
            let now = spot_circles(&key, &list, t, round_min);
            if now.is_empty() {
                continue;
            }
            let ms = self.mspot(spot);
            let before = spot_circles(&key, &list, now[0].start - 1e-6, round_min);
            let mut stood: HashMap<String, Stand> = HashMap::new();
            {
                let street = street_of(&self.nav, &self.places);
                let shapes: Vec<CircleShape> = before.iter().map(shape).collect();
                for (ci, places) in circles_stands(&ms, &shapes, &street, &mut self.keep).iter().enumerate() {
                    for (i, st) in places.iter().enumerate() {
                        if let Some(m) = before.get(ci).and_then(|c| c.members.get(i)) {
                            stood.insert(m.id.clone(), *st);
                        }
                    }
                }
            }
            let in_inc = |id: &str| inc.as_ref().is_some_and(|x| x.inc.members.iter().any(|m| m.id == id));
            let laid = {
                let street = street_of(&self.nav, &self.places);
                let shapes: Vec<CircleShape> = now.iter().map(shape).collect();
                circles_stands(&ms, &shapes, &street, &mut self.keep)
            };
            self.circled.insert(key.clone(), laid.iter().flatten().map(|p| (p.x, p.z)).collect());
            for (ci, dealt) in now.iter().enumerate() {
                let Some(places) = laid.get(ci) else { continue };
                let mut far = 0.0;
                for (i, m) in dealt.members.iter().enumerate() {
                    if in_inc(&m.id) {
                        continue;
                    }
                    let was = match stood.get(&m.id) {
                        Some(s) => *s,
                        None => self.alone_stand_at(spot, &m.id),
                    };
                    if let Some(p) = places.get(i) {
                        far = max(far, hypot(p.x - was.x, p.z - was.z));
                    }
                }
                let from = dealt.start + (far / PERSON_MOVE_SPEED + GATHER_BEAT_S) * base;
                let members: Vec<Talker> =
                    dealt.members.iter().filter(|m| !absent.contains(&m.id) && !in_inc(&m.id)).cloned().collect();
                for (i, m) in dealt.members.iter().enumerate() {
                    if !in_inc(&m.id) && (members.len() < 2 || !members.iter().any(|x| x.id == m.id)) {
                        if let Some(p) = places.get(i) {
                            let h = AloneAt { spot, x: p.x, z: p.z, yaw: p.yaw };
                            match self.holding.iter_mut().find(|(k, _)| *k == m.id) {
                                Some(slot) => slot.1 = h,
                                None => self.holding.push((m.id.clone(), h)),
                            }
                        }
                    }
                }
                if members.len() < 2 {
                    continue;
                }
                let circle = Rc::new(Circle { members, from, ..dealt.clone() });
                for (i, m) in dealt.members.iter().enumerate() {
                    if !absent.contains(&m.id) && !in_inc(&m.id) {
                        if let Some(p) = places.get(i) {
                            self.in_circle.insert(
                                m.id.clone(),
                                InCircle {
                                    circle: circle.clone(),
                                    unit: Unit::Circle(key.clone(), ci),
                                    place: *p,
                                    spot,
                                },
                            );
                        }
                    }
                }
            }
        }
        self.space_alone(&everyone, t);
        let stir_list: Vec<(String, InStir)> = self.in_stir.clone();
        for (id, x) in &stir_list {
            if x.inc.inc.members[0].id != *id || !stir_loud(&x.inc.inc, t) {
                continue;
            }
            let (a, b) = (self.alone_at.get(id).copied(), self.alone_at.get(&x.other).copied());
            if let (Some(a), Some(b)) = (a, b) {
                if a.spot == x.spot && b.spot == x.spot {
                    let k = self.spot(x.spot).key.clone();
                    self.stir_at.insert(k, (x.inc.clone(), (a.x + b.x) / 2.0, (a.z + b.z) / 2.0));
                }
            }
        }
        for res in &alive {
            if self.entry_of(res, t).is_none() {
                continue;
            }
            let Some(w) = self.where_at(res, t, false) else { continue };
            if w.pending {
                let a = w.e.from.map(|g| (self.spot(g).x, self.spot(g).z)).unwrap_or_default();
                let b = w.e.to.map(|g| (self.spot(g).x, self.spot(g).z)).unwrap_or_default();
                if walk_gap(a, b, player) < LIVING_RANGE + WALK_STRAY_M {
                    pending.push((res.clone(), walk_near(a, b, w.e.t0, w.e.t1, t, player)));
                }
                continue;
            }
            let d = hypot(w.x - player[0], w.z - player[2]);
            if d < LIVING_RANGE {
                wanted.push((res.clone(), d));
            }
        }
        if !pending.is_empty() {
            dfo_js::sort_by(&mut pending, |a, b| {
                ({
                    let d = a.1 - b.1;
                    if d != 0.0 && !d.is_nan() {
                        crate::town_js::order(d)
                    } else {
                        text_order(&a.0.id, &b.0.id)
                    }
                }) as i8 as f64
            });
            self.paths.set_budget(if self.standing() { ARRIVAL_PATHS_PER_FRAME } else { CENSUS_PATHS });
            for (res, near) in &pending {
                self.on_street = *near < POP_VISIBLE_RANGE;
                let w = self.where_at(res, t, true);
                self.on_street = false;
                let Some(w) = w.filter(|w| !w.pending) else { continue };
                let d = hypot(w.x - player[0], w.z - player[2]);
                if d < LIVING_RANGE {
                    wanted.push((res.clone(), d));
                }
            }
        }
        let unit_of = |r: &Resident| {
            self.in_circle
                .get(&r.id)
                .map(|c| c.unit.clone())
                .or_else(|| self.in_stir(&r.id).map(|x| Unit::Stir(self.spot(x.spot).key.clone())))
        };
        let keep = keep_units(&wanted, &unit_of, self.max_population);
        for r in &mut self.pool {
            if r.active {
                if let Some(res) = &r.res {
                    r.schedule_recycle = !keep.iter().any(|k| Rc::ptr_eq(k, res));
                }
            }
        }
        if self.host.suppress_spawns() {
            return;
        }
        for res in &keep {
            if self.row_of(res).is_some() {
                continue;
            }
            let Some(i) = self.free_row() else { break };
            self.dress(i, res);
            let standing = self.standing();
            let row = &mut self.pool[i];
            row.active = true;
            row.schedule_enable = true;
            row.visible = false;
            row.schedule_recycle = false;
            row.arrival = standing;
        }
    }

    /// The day's incidents at each spot, from every outdoor stay of the day of everyone the plans stand here (never
    /// one living here beyond the census), kept while the same people stand the day by the same plans.
    fn stir_of(&mut self, day: f64, everyone: &[Res]) -> Rc<StirDay> {
        let rate = self.base_rate();
        let extra = self.host.extra_people(day);
        let beyond: Option<HashSet<String>> =
            extra.filter(|e| !e.is_empty()).map(|e| e.iter().map(|r| r.id.clone()).collect());
        let dealt: Vec<Res> = match &beyond {
            Some(b) => everyone.iter().filter(|r| !b.contains(&r.id)).cloned().collect(),
            None => everyone.to_vec(),
        };
        let sig = text_seed(&dealt.iter().map(|r| r.id.as_str()).collect::<Vec<_>>().join(","));
        let k = day as i64;
        if let Some(kept) = self.stir_days.get(&k) {
            if kept.sig == sig && kept.rate == rate && kept.gen == self.plan_gen {
                return kept.clone();
            }
        }
        let mut stays: Vec<(String, Vec<SpotStay>)> = Vec::new();
        let mut spots: HashMap<String, Gid> = HashMap::new();
        for res in &dealt {
            for e in self.plan_of(res, day).iter() {
                if e.kind == "walk" || !e.outdoor() {
                    continue;
                }
                let Some(at) = e.at else { continue };
                let key = self.spot(at).key.clone();
                if key.is_empty() {
                    continue;
                }
                let s = SpotStay {
                    who: stir_who(res),
                    kind: e.kind.to_string(),
                    t0: e.t0,
                    t1: e.t1,
                    duty: e.duty(),
                    pair: e.pair_num(),
                };
                match stays.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, l)) => l.push(s),
                    None => stays.push((key.clone(), vec![s])),
                }
                spots.insert(key, at);
            }
        }
        let who: HashMap<String, Res> = dealt.iter().map(|r| (r.id.clone(), r.clone())).collect();
        let first_uid = self.uid + 1;
        let mut by = Vec::new();
        for (key, list) in &stays {
            let door = spots.get(key).map(|g| {
                let b = self.spot(*g).building;
                SpotDoor {
                    building: b,
                    god: b.and_then(|b| god_of(self.places.factions.get(b).unwrap_or(0.0))).map(String::from),
                }
            });
            let got = spot_incidents(key, list, day, self.town.map_id, line_minutes(rate), rate, door.as_ref(), true);
            if got.is_empty() {
                continue;
            }
            let incs: Vec<Rc<Inc>> = got
                .into_iter()
                .map(|inc| {
                    let w = inc.members.iter().filter_map(|m| who.get(&m.id).cloned()).collect();
                    Rc::new(Inc { uid: self.next_uid(), inc, who: w })
                })
                .collect();
            by.push((key.clone(), incs));
        }
        let got = Rc::new(StirDay { sig, rate, gen: self.plan_gen, first_uid, by, spots });
        self.stir_days.insert(k, got.clone());
        self.stir_days.retain(|d, _| !(*d < k - 1));
        let oldest = self.stir_days.values().map(|d| d.first_uid).min().unwrap_or(first_uid);
        self.chase_ways.retain(|u, _| *u >= oldest);
        got
    }

    /// The places of those alone at each spot this beat, by the plans alone (the first bound for it first).
    fn space_alone(&mut self, everyone: &[Res], t: f64) {
        let mut at: Vec<Spread> = Vec::new();
        let day = self.day_of(t);
        for res in everyone {
            let plan = self.plan_of(res, day);
            let Some(i) = entry_at(&plan, t) else { continue };
            let e = if plan[i].kind == "walk" { plan.get(i + 1) } else { plan.get(i) };
            let Some(e) = e.copied() else { continue };
            if e.kind == "walk" || !e.outdoor() {
                continue;
            }
            let Some(spot) = e.at else { continue };
            if self.in_circle.get(&res.id).is_some_and(|c| c.spot == spot)
                || self.holding.iter().any(|(k, h)| *k == res.id && h.spot == spot)
            {
                continue;
            }
            let mut j = i;
            if plan[j].kind != "walk" {
                while j > 0 && plan[j - 1].at == Some(spot) && plan[j - 1].kind != "walk" && plan[j - 1].outdoor() {
                    j -= 1;
                }
                if j > 0 && plan[j - 1].kind == "walk" && plan[j - 1].to == Some(spot) {
                    j -= 1;
                }
            }
            let since = plan[j].t0;
            let key = self.spot(spot).key.clone();
            match at.iter_mut().find(|(k, _, _)| *k == key) {
                Some((_, _, who)) => who.push((res.id.clone(), since)),
                None => at.push((key, spot, vec![(res.id.clone(), since)])),
            }
        }
        let mut beside: HashMap<String, HashMap<String, String>> = HashMap::new();
        for (id, x) in &self.in_stir {
            if *id == x.keeps {
                continue;
            }
            beside.entry(self.spot(x.spot).key.clone()).or_default().insert(id.clone(), x.keeps.clone());
        }
        self.alone_at.clear();
        for (id, h) in &self.holding {
            self.alone_at.insert(id.clone(), *h);
        }
        for (k, spot, mut who) in at {
            dfo_js::sort_by(&mut who, |a, b| {
                ({
                    let d = a.1 - b.1;
                    if d != 0.0 && !d.is_nan() {
                        crate::town_js::order(d)
                    } else {
                        text_order(&a.0, &b.0)
                    }
                }) as i8 as f64
            });
            let ids: Vec<String> = who.into_iter().map(|w| w.0).collect();
            let taken = self.circled.get(&k).cloned().unwrap_or_default();
            let ms = self.mspot(spot);
            let street = street_of(&self.nav, &self.places);
            let got = alone_stands(&ms, &ids, &taken, &street, &mut self.keep, beside.get(&k));
            for (id, st) in got {
                self.alone_at.insert(id, AloneAt { spot, x: st.x, z: st.z, yaw: st.yaw });
            }
        }
    }

    // ── the frame ──

    /// `update(dt, playerPos, viewYaw, cameraPos)`: one frame - the census read on its beat, every body laid where
    /// its day has it. Answers the rows seen this frame, in order.
    pub fn update(&mut self, dt: f64, player: [f64; 3], view_yaw: f64) -> Vec<usize> {
        self.now = self.host.clock();
        self.real_now += dt;
        self.timer += dt;
        let stepped = self.last_player.map_or(0.0, |l| hypot(player[0] - l[0], player[2] - l[2]));
        self.arriving =
            self.last_clock.is_none_or(|c| (self.now - c).abs() > ARRIVAL_JUMP_MIN) || stepped > ARRIVAL_STEP_M;
        self.last_clock = Some(self.now);
        self.last_player = Some(player);
        if self.arriving {
            self.timer = LIVING_TICK_S;
            self.arrival_until = self.real_now + ARRIVAL_SHOW_S;
        }
        let standing = self.standing();
        self.paths.set_cells(if standing { ARRIVAL_PATH_CELLS } else { PATH_CELLS });
        if self.timer >= LIVING_TICK_S {
            self.timer = 0.0;
            self.tick(player);
        }
        let arrivals = standing && self.pool.iter().any(|r| r.arrival);
        self.paths.set_budget(if arrivals { ARRIVAL_PATHS_PER_FRAME } else { PATHS_PER_FRAME });
        let rate = self.host.rate();
        let scale = max(1.0, rate / self.base_rate());
        let mut out = Vec::new();
        self.on_street = true;
        let dangers = self.host.dangers();
        for i in 0..self.pool.len() {
            let Some(res) = self.pool[i].res.clone().filter(|_| self.pool[i].active) else { continue };
            let visible = self.pool[i].visible;
            let fear = if visible { self.fright(i, dangers.as_deref(), dt) } else { None };
            let stop = visible && dt > 0.0 && fear.is_none() && self.host.wants_to_stop(&self.pool[i].body);
            self.pool[i].body.pace = 1.0;
            let mut lag = self.lag.get(&res.id).copied().unwrap_or(0.0);
            if stop || self.pool[i].paused || fear.is_some() {
                lag += dt * rate;
            } else if lag > 0.0 {
                lag = max(0.0, lag - dt * rate * CATCH_UP);
            }
            let Some(w) = self.where_at(&res, self.now - lag, true) else {
                self.free(i);
                continue;
            };
            if w.e.kind != "walk" {
                lag = 0.0;
            }
            if lag > 0.0 {
                self.lag.insert(res.id.clone(), lag);
            } else {
                self.lag.remove(&res.id);
            }
            self.pool[i].paused = w.pending && visible;
            self.pool[i].halt = stop || self.pool[i].paused;
            if let Some(fear) = fear {
                self.run(i, fear, dt);
            } else if w.pending {
                if !visible {
                    continue;
                }
                self.pool[i].body.moving = false;
            } else {
                self.lay(i, &w, stop, dt, scale);
            }
            let p = &self.pool[i].body;
            let (dx, dz) = (p.pos[0] - player[0], p.pos[2] - player[2]);
            let dist = hypot(dx, dz);
            let allow = pop_allow_change(dx, dz, view_yaw);
            let unseen = !visible || allow;
            if res.guard && p.guard != w.e.duty() && unseen {
                let archive = if w.e.duty() { res.archive } else { res.civvies.unwrap_or(res.archive) };
                self.pool[i].body.set_identity(archive, w.e.duty());
            }
            let cls = town_class_of(&res.id, &res.job, res.cls, Some(res.faction));
            if cls != self.pool[i].body.cls && unseen {
                match cls {
                    None => self.pool[i].body.arm(None),
                    Some(c) => {
                        if let Some(look) = self.host.arm_of(&res, c) {
                            self.pool[i].body.arm(Some(look));
                        }
                    }
                }
            }
            let at = w.e.at;
            let attending = self.in_circle.get(&res.id).is_some_and(|c| Some(c.spot) == at)
                || (self.stirring(&res.id) && self.in_stir(&res.id).is_some_and(|x| Some(x.spot) == at));
            self.pool[i].body.attending = attending;
            let role = if !self.pool[i].body.moving && !attending {
                still_role_of(&res.job, res.work, Some(w.e.kind), at.and_then(|g| self.spot(g).building))
            } else {
                None
            };
            let want = role.and_then(|r| still_flat_of(&res.id, res.sex, r));
            let has = self.pool[i].body.still_look;
            let differs = want.map_or(-1, |w| w.0) != has.map_or(-1, |h| h.archive)
                || want.map_or(-1, |w| w.1) != has.map_or(-1, |h| h.record)
                || (want.is_some() && self.pool[i].body.still_role != role);
            if differs {
                match want {
                    None => self.pool[i].body.still(None, None),
                    Some((a, r)) if unseen => {
                        if let Some(look) = self.host.flat_of(a, r) {
                            self.pool[i].body.still(Some(look), role);
                        }
                    }
                    Some(_) => {}
                }
            }
            if self.pool[i].schedule_recycle && allow {
                self.free(i);
                continue;
            }
            let row = &mut self.pool[i];
            if row.schedule_enable && !w.pending && (allow || w.from_door || (row.arrival && standing)) {
                row.schedule_enable = false;
                row.visible = true;
                row.arrival = false;
            }
            if !row.visible {
                continue;
            }
            out.push(i);
            if dt > 0.0 && fear.is_none() {
                self.greet(&res, i, dist, stop);
            }
        }
        self.on_street = false;
        self.paths.run(&*self.grid);
        out
    }

    /// A body laid where its day has it: stood there at once from afar or unseen, else walked to it over the street.
    fn lay(&mut self, i: usize, w: &Where, stop: bool, dt: f64, scale: f64) {
        let visible = self.pool[i].visible;
        let step = (if w.run { FLEE_SPEED } else { PERSON_MOVE_SPEED * WALK_FAST }) * dt * scale;
        if w.run {
            self.pool[i].body.pace = FLEE_SPEED / PERSON_MOVE_SPEED;
        }
        let pos = self.pool[i].body.pos;
        let d0 = hypot(w.x - pos[0], w.z - pos[2]);
        if !visible || d0 > max(SNAP_M, step * 3.0) {
            let row = &mut self.pool[i];
            row.body.pos[0] = w.x;
            row.body.pos[2] = w.z;
            row.body.yaw = w.yaw;
            row.body.moving = w.moving;
            row.side = 0.0;
        } else if stop {
            self.pool[i].body.moving = false;
        } else {
            let g = self.dodge(i, w, dt);
            let (dx0, dz0) = (g.0 - pos[0], g.1 - pos[2]);
            let d = hypot(dx0, dz0);
            if d > 0.05 {
                let (mut vx, mut vz, mut vd) = (dx0, dz0, d);
                if !w.moving {
                    if let Some(at) = w.e.at {
                        let s = self.spot(at);
                        let (ox, oz) = (s.x - pos[0], s.z - pos[2]);
                        let od = hypot(ox, oz);
                        let street = street_of(&self.nav, &self.places);
                        if od > 0.05 && !street.clear(pos[0], pos[2], g.0, g.1) {
                            (vx, vz, vd) = (ox, oz, od);
                        }
                    }
                }
                let k = min(1.0, step / vd);
                let b = &mut self.pool[i].body;
                b.pos[0] += vx * k;
                b.pos[2] += vz * k;
                b.yaw = if w.moving { w.yaw } else { atan2(vx, vz) };
                b.moving = true;
            } else {
                let b = &mut self.pool[i].body;
                b.pos[0] = g.0;
                b.pos[2] = g.1;
                b.yaw = w.yaw;
                b.moving = w.moving;
            }
        }
        let b = &self.pool[i].body;
        let y = self.host.ground_y(b.pos[0], b.pos[2]);
        self.pool[i].body.pos[1] = y;
    }

    /// A walker steps aside for whoever is in its way (the right before the left), and back once the way is clear.
    fn dodge(&mut self, i: usize, w: &Where, dt: f64) -> (f64, f64) {
        let (tx, tz) = (w.x, w.z);
        let pos = self.pool[i].body.pos;
        let (to_x, to_z) = (tx - pos[0], tz - pos[2]);
        let yaw = if w.moving { w.yaw } else { atan2(to_x, to_z) };
        let (fx, fz, rx, rz) = (sin(yaw), cos(yaw), cos(yaw), -sin(yaw));
        let cur = self.pool[i].side;
        let halt = self.pool[i].halt;
        let me = self.pool[i].res.as_ref().map(|r| r.id.clone()).unwrap_or_default();
        let street = street_of(&self.nav, &self.places);
        let mut want = if halt { cur } else { 0.0 };
        if !halt && (w.moving || hypot(to_x, to_z) > DODGE_SETTLE_M) {
            let far = 1.35 + crate::lw_meetups::SPACE_M;
            let back = min(0.0, -to_x * fx - to_z * fz) - crate::lw_meetups::SPACE_M;
            let mut in_way: Vec<f64> = Vec::new();
            for (j, o) in self.pool.iter().enumerate() {
                if j == i || !o.active || !o.visible {
                    continue;
                }
                let Some(ores) = &o.res else { continue };
                let q = &o.body;
                let (dx, dz) = (q.pos[0] - tx, q.pos[2] - tz);
                let (a, s) = (dx * fx + dz * fz, dx * rx + dz * rz);
                if a < back || a > DODGE_AHEAD_M || s.abs() > far {
                    continue;
                }
                if q.moving
                    && !o.halt
                    && sin(q.yaw) * fx + cos(q.yaw) * fz > 0.7
                    && (a > crate::lw_meetups::SPACE_M || text_order(&ores.id, &me) == std::cmp::Ordering::Greater)
                {
                    continue;
                }
                in_way.push(s);
            }
            if !in_way.is_empty() {
                want = cur;
                let mut sides = DODGE_SIDES;
                dfo_js::sort_by(&mut sides, |a, b| {
                    ({
                        let d = (a - cur).abs() - (b - cur).abs();
                        if d != 0.0 {
                            crate::town_js::order(d)
                        } else {
                            crate::town_js::order(b - a)
                        }
                    }) as i8 as f64
                });
                for c in sides {
                    if in_way.iter().all(|s| (s - c).abs() >= crate::lw_meetups::SPACE_M - SPACE_EPS)
                        && street.holds(tx + rx * c, tz + rz * c)
                    {
                        want = c;
                        break;
                    }
                }
            }
        }
        let mut side = cur + max(-DODGE_SPEED * dt, min(DODGE_SPEED * dt, want - cur));
        if side != 0.0 && !street.holds(tx + rx * side, tz + rz * side) {
            side = 0.0;
        }
        self.pool[i].side = side;
        (tx + rx * side, tz + rz * side)
    }

    /// What frightens one on the street this frame: the nearest hostile monster within PANIC_M, kept clear of while
    /// it stands within FLEE_WARY_M and for FLEE_HOLD_S after; none when nothing does.
    fn fright(&mut self, i: usize, dangers: Option<&[[f64; 2]]>, dt: f64) -> Option<Fear> {
        let pos = self.pool[i].body.pos;
        let (mut near, mut best) = (None, f64::INFINITY);
        for d in dangers.unwrap_or_default() {
            let m = hypot(d[0] - pos[0], d[1] - pos[2]);
            if m < best {
                best = m;
                near = Some(*d);
            }
        }
        let run = best < PANIC_M;
        let row = &mut self.pool[i];
        if let (true, Some(at)) = (run || (row.flee.is_some() && best < FLEE_WARY_M), near) {
            let from = row.flee.map_or([pos[0], pos[2]], |f| f.from);
            row.flee = Some(Flee { at, left: FLEE_HOLD_S, from });
        } else if let Some(f) = row.flee.as_mut() {
            f.left -= dt;
            if f.left <= 0.0 {
                row.flee = None;
            }
        }
        let f = row.flee?;
        let far = hypot(pos[0] - f.from[0], pos[2] - f.from[1]) >= FLEE_FAR_M;
        Some(Fear { at: f.at, run: run && !far })
    }

    /// A frame of running from a monster: straight away where the street holds the stride, else turned a little.
    fn run(&mut self, i: usize, fear: Fear, dt: f64) {
        self.pool[i].body.moving = false;
        if !fear.run {
            return;
        }
        let pos = self.pool[i].body.pos;
        let away = atan2(pos[0] - fear.at[0], pos[2] - fear.at[1]);
        let stride = FLEE_SPEED * dt;
        for turn in [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, PI / 2.0, -PI / 2.0] {
            let a = away + turn;
            let (x, z) = (pos[0] + sin(a) * stride, pos[2] + cos(a) * stride);
            if !street_of(&self.nav, &self.places).clear(pos[0], pos[2], x, z) {
                continue;
            }
            let y = self.host.ground_y(x, z);
            let b = &mut self.pool[i].body;
            b.pos = [x, y, z];
            b.yaw = a;
            b.moving = true;
            b.pace = FLEE_SPEED / PERSON_MOVE_SPEED;
            return;
        }
    }
}

/// A resident as the meetings read them.
pub(crate) fn talker(res: &Resident) -> Talker {
    Talker { id: res.id.clone(), name: res.name.clone(), job: res.job.clone() }
}

/// A resident as the stir reads them.
pub(crate) fn stir_who(res: &Resident) -> StirWho {
    StirWho {
        id: res.id.clone(),
        name: res.name.clone(),
        job: res.job.clone(),
        town: Some(f64::from(res.town)),
        guard: res.guard,
        drink: Some(res.drink),
        work: res.work,
    }
}

fn shape(c: &Circle) -> CircleShape {
    CircleShape { index: c.index, size: c.members.len() }
}

/// A spot's key, its id, and each one alone there with the minute they came.
type Spread = (String, Gid, Vec<(String, f64)>);
