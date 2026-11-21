//! The sea serpent's fight as this screen shows it (src/scenes/serpentHost.js `frame`, `bar`): the attack's sound as it
//! is begun and its spray and sound as it lands, the turn of the fight said once, and the boss bar's attack row. The
//! display rules are dfo-hosts `sea::serpent`; the fight (its body, blows, coil, venom and wrecks) is dfo-events'
//! serpent law and the relay's cell, whose word the online driver hands in as a [`SerpentWord`].
//!
//! CLIENT-DECIDES in the JS: the blows judged against my ship and feet, the coil's hold and the maelstrom's pull. Here
//! none is judged; the server's word decides them.
//! The cell's words come in through [`SerpentHost::heard`] (world.js `online.onSerpent`), folded by dfo-events'
//! link; [`word_of`] places the fold's state in the scene (world.js `toScene`). The landings' sprays are the sea's
//! splashes (navalHost.js `serpentFx` over dfo-hosts `naval_fx`), drawn by the world particles pass.
//! Not drawn (no pass here): the body, the telegraphs, the maelstrom, the venom and the glob (`drawFrame`).

use std::collections::BTreeMap;

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_events::serpent::brain::{attack_by_id, SERPENT_PHASE_NAMES};
use dfo_events::serpent::law::{serpent_boss_by_id, serpent_day_at, SERPENT_NATIVE_PER_M};
use dfo_events::serpent::link::{LinkWorld, SerpentLink, Told};
use dfo_hosts::naval_fx::NavalFx;
use dfo_hosts::sea::serpent::{bar_attack, begun_cue, landed_cue, phase_line, BarAttack, Spray};
use dfo_render::particles_pass::{quad, ParticleBlend, ParticleEffect};
use serde_json::Value;

use super::{HostFrame, HostOut};

/// The cell's word of the fight (net/serpent/serpentLink.js `state`), scene points already placed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SerpentWord {
    pub day: f64,
    pub boss: String,
    /// The fight's turn (1..) and its name.
    pub phase: u32,
    pub phase_name: String,
    /// The attack in flight: its table id, its own number, when it lands (the fight's clock, ms) and where (scene x, z).
    pub attack: Option<(f64, f64, f64, [f64; 2])>,
    /// The head (scene x, z) and the sea's top.
    pub head: [f64; 2],
    pub sea_y: f64,
    /// Whether the attack is laid on my ship (the shape's meet, the server's).
    pub aimed: bool,
}

/// xorshift64*: the sprays' scatter only, never a game outcome.
struct Scatter(u64);

impl Scatter {
    fn next(&mut self) -> f64 {
        let x = &mut self.0;
        *x ^= *x >> 12;
        *x ^= *x << 25;
        *x ^= *x >> 27;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The sea's spray (navalEffects.js): its own random source, no wind on a splash.
type SeaFx = NavalFx<Box<dyn FnMut() -> f64>, fn() -> [f64; 3]>;

fn sea_fx() -> SeaFx {
    let mut r = Scatter(0x9E37_79B9_7F4A_7C15);
    NavalFx::new(Box::new(move || r.next()), || [0.0; 3])
}

/// world.js `toScene` for the serpent: a point of the site's frame (metres about its native point `site`) in the
/// scene whose origin is pixel `origin`'s corner.
pub fn site_to_scene(site: [f64; 2], x: f64, z: f64, origin: (i32, i32)) -> [f64; 2] {
    let native = [site[0] + x * SERPENT_NATIVE_PER_M, 0.0, site[1] + z * SERPENT_NATIVE_PER_M];
    let p = crate::world::online::camp_to_scene(native, origin);
    [p[0], p[2]]
}

/// The link's fold (`link.state()`) as the frame reads it: its points in the scene of `origin`, `sea_y` the sea's
/// top. None before the cell's first word and once the serpent is gone.
// shortcut: `aimed` (the attack's shape over my ship) needs the naval host's boat, not in the app; never aimed here.
pub fn word_of(s: &Value, origin: (i32, i32), sea_y: f64) -> Option<SerpentWord> {
    let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64);
    let day = num(s, "day")?;
    if s.get("gone").is_some_and(|g| !g.is_null()) {
        return None;
    }
    let site = [num(s, "sx").unwrap_or(0.0), num(s, "sz").unwrap_or(0.0)];
    let scene = |x: f64, z: f64| site_to_scene(site, x, z, origin);
    let phase = num(s, "ph").unwrap_or(1.0).max(1.0) as u32;
    let atk = s.get("atk").filter(|a| a.is_object());
    let head = atk.map(|a| scene(num(a, "x").unwrap_or(0.0), num(a, "z").unwrap_or(0.0)));
    let attack = atk.and_then(|a| {
        let tg = a.get("tg").and_then(|t| t.get(0)).and_then(Value::as_array);
        let target = match tg.map(|t| t.iter().map(Value::as_f64).collect::<Vec<_>>()).as_deref() {
            Some([Some(x), Some(z), ..]) => scene(*x, *z),
            _ => head?,
        };
        Some((num(a, "a")?, num(a, "i")?, num(a, "at")?, target))
    });
    Some(SerpentWord {
        day,
        boss: serpent_boss_by_id(s.get("boss").and_then(Value::as_str).unwrap_or("")).name.to_owned(),
        phase,
        phase_name: SERPENT_PHASE_NAMES.get(phase as usize - 1).copied().unwrap_or("").to_owned(),
        attack,
        head: head.unwrap_or_default(),
        sea_y,
        aimed: false,
    })
}

/// The link's world: the day's site and the HUD its refusals are said on.
struct Says<'a>(Option<(f64, f64, f64)>, &'a mut Vec<String>);

impl LinkWorld for Says<'_> {
    fn site(&self) -> Option<(f64, f64, f64)> {
        self.0
    }
    fn say(&mut self, line: String) {
        self.1.push(line);
    }
}

pub struct SerpentHost {
    /// The cell's words folded (serpentLink.js).
    pub link: SerpentLink,
    /// The fold placed for this frame, None while no serpent swims.
    pub word: Option<SerpentWord>,
    /// Each attack's first sight (the fight's clock), by its number.
    seen: BTreeMap<u64, f64>,
    landed: Vec<u64>,
    said_phase: Option<(f64, u32)>,
    /// This frame's sprays on the sea, handed to `fx`.
    pub sprays: Vec<(Spray, [f64; 3])>,
    fx: SeaFx,
    scatter: Scatter,
}

impl Default for SerpentHost {
    fn default() -> Self {
        SerpentHost {
            link: SerpentLink::new(),
            word: None,
            seen: BTreeMap::new(),
            landed: Vec::new(),
            said_phase: None,
            sprays: Vec::new(),
            fx: sea_fx(),
            scatter: Scatter(0xD1B5_4A32_D192_ED03),
        }
    }
}

fn play(c: dfo_hosts::sea::serpent::Cue) -> Cue {
    Cue::Play3d { clip: Clip::Key(format!("serpent:{}", c.sound)), pos: c.at, volume: c.vol, opts: Opts3d::default() }
}

impl SerpentHost {
    /// world.js `online.onSerpent`: a cell's word of the fight at the shared clock `now` (ms); a wreck's word is the
    /// naval host's (not in the app). The day's site is the hub's told one (serpentSite.js `worldSerpentSite` on a
    /// game that does not stand the world's lanes whole).
    // shortcut: the lanes' own site (findSerpentSite over every lane) needs the world's packet lanes, not in the app.
    pub fn heard(&mut self, w: &Value, now: f64, out: &mut HostOut) {
        if w.get("k").and_then(Value::as_str) == Some("bd") {
            return;
        }
        let day = serpent_day_at(now);
        let site = self.link.told_at(day).map(|t| (day, t.sx, t.sz));
        self.link.word(w, now, &mut Says(site, &mut out.says));
    }

    /// The event board's serpent row (world.js timersSource `serpent`): the day's site the hub told for the shared
    /// clock `now` (ms), and its kill at that site (`serpentLink.fellAt`), None while not heard.
    pub fn timers(&self, now: f64) -> Option<(&Told, Option<f64>)> {
        let day = serpent_day_at(now);
        let site = self.link.told_at(day)?;
        Some((site, self.link.fell_at(day, site.sx, site.sz)))
    }

    /// The fold placed in this frame's scene: `origin` the scene's origin pixel and `sea` the sea's top, None off
    /// the sea's world.
    pub fn place(&mut self, origin: Option<(i32, i32)>, sea: Option<f32>) {
        self.word = origin.zip(sea).and_then(|(o, y)| word_of(self.link.state(), o, f64::from(y)));
    }

    /// navalHost.js `serpentFx`: a landing's splashes, scattered by its kind and scale.
    fn spray(&mut self, s: Spray, p: [f64; 3]) {
        let (n, r, big) = match s.kind {
            "breach" => (5, 14.0, true),
            "lash" => (4, 24.0, true),
            "wake" | "venom" | "roar" => (1, 4.0, s.kind == "roar"),
            _ => return,
        };
        for _ in 0..n {
            let dx = (self.scatter.next() - 0.5) * r * s.scale;
            let dz = (self.scatter.next() - 0.5) * r * s.scale;
            self.fx.splash([p[0] + dx, p[1], p[2] + dz], big, 1.0);
        }
    }

    /// The sea's spray as the world particles pass takes it: one effect a blend.
    pub fn particles(&self) -> Vec<ParticleEffect> {
        let mut over = ParticleEffect { verts: Vec::new(), blend: ParticleBlend::Over, alpha_cut: 0.0 };
        let mut added = ParticleEffect { verts: Vec::new(), blend: ParticleBlend::Added, alpha_cut: 0.0 };
        for d in self.fx.draw_list() {
            let c = d.color.map(|v| v as f32);
            let q = quad(d.pos.map(|v| v as f32), c, d.size as f32);
            if d.add { &mut added } else { &mut over }.verts.extend(q);
        }
        [over, added].into_iter().filter(|e| !e.verts.is_empty()).collect()
    }

    /// `frame()` at the fight's clock (the shared clock).
    pub fn frame(&mut self, f: &HostFrame, out: &mut HostOut) {
        self.sprays.clear();
        self.fx.step(f.dt);
        let Some(w) = &self.word else {
            self.seen.clear();
            self.landed.clear();
            return;
        };
        let t = f.wall_ms;
        if w.phase > 1 && self.said_phase != Some((w.day, w.phase)) {
            self.said_phase = Some((w.day, w.phase));
            out.says.push(phase_line(&w.boss, &w.phase_name));
        }
        let Some((id, n, at, target)) = w.attack else { return };
        let Some(a) = attack_by_id(id) else { return };
        let k = n as u64;
        if let std::collections::btree_map::Entry::Vacant(e) = self.seen.entry(k) {
            e.insert(t);
            out.cues.extend(begun_cue(a, w.head, target, w.sea_y).map(play));
        }
        if t >= at && !self.landed.contains(&k) {
            self.landed.push(k);
            let p = [target[0], w.sea_y, target[1]];
            let (spray, cue) = landed_cue(a, p);
            self.sprays.extend(spray.map(|s| (s, p)));
            out.cues.extend(cue.map(play));
        }
        for (s, p) in self.sprays.clone() {
            self.spray(s, p);
        }
        // the fight's last attacks remembered, no more
        while self.seen.len() > 16 {
            self.seen.pop_first();
        }
        if self.landed.len() > 16 {
            self.landed.remove(0);
        }
    }

    /// `bar().atk`: the attack row of the boss bar at `t`.
    pub fn bar_attack(&self, t: f64) -> Option<BarAttack> {
        let w = self.word.as_ref()?;
        let (id, n, at, _) = w.attack?;
        bar_attack(attack_by_id(id)?, at, self.seen.get(&(n as u64)).copied(), t, w.aimed)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::frame_at;
    use super::*;

    #[test]
    fn an_attack_sounds_once_begun_and_once_landed_and_a_turn_is_said_once() {
        let mut h = SerpentHost::default();
        let mut out = HostOut::default();
        let breach = dfo_events::serpent::brain::SERPENT_ATTACK_BY_ID.iter().position(|a| a.key == "breach").unwrap();
        h.word = Some(SerpentWord {
            day: 3.0,
            boss: "Sethrakul".into(),
            phase: 2,
            phase_name: "Wrath".into(),
            attack: Some((breach as f64, 7.0, 5000.0, [10.0, 20.0])),
            head: [0.0, 0.0],
            sea_y: 1.0,
            aimed: true,
        });
        h.frame(&frame_at(1000.0), &mut out);
        h.frame(&frame_at(2000.0), &mut out);
        assert_eq!(out.says, vec![phase_line("Sethrakul", "Wrath")]);
        assert_eq!(out.cues.len(), 1, "the bubbles once");
        assert!(h.bar_attack(2000.0).is_some_and(|b| b.aimed && b.t > 0.0));
        h.frame(&frame_at(5000.0), &mut out);
        h.frame(&frame_at(5100.0), &mut out);
        assert_eq!(out.cues.len(), 2, "the breach's landing once");
    }

    #[test]
    fn the_boards_row_reads_the_days_told_site() {
        let mut h = SerpentHost::default();
        assert!(h.timers(100.0).is_none(), "nothing told");
        let day = serpent_day_at(100.0);
        let told = serde_json::json!({ "k": "at", "d": day, "sx": 8000, "sz": 4000, "pl": "the Abecean" });
        h.heard(&told, 100.0, &mut HostOut::default());
        let (site, kill) = h.timers(100.0).expect("the day's site");
        assert_eq!((site.sx, site.sz, kill), (8000.0, 4000.0, None));
    }

    #[test]
    fn the_cells_words_fold_into_a_placed_word_and_a_landing_sprays_the_sea() {
        let mut h = SerpentHost::default();
        let mut out = HostOut::default();
        let breach = dfo_events::serpent::brain::SERPENT_ATTACK_BY_ID.iter().position(|a| a.key == "breach").unwrap();
        let day = serpent_day_at(100.0);
        let told = serde_json::json!({ "k": "at", "d": day, "sx": 8000, "sz": 4000, "pl": "the Abecean" });
        h.heard(&told, 100.0, &mut out);
        let st = serde_json::json!({ "k": "st", "d": day, "b": "", "sx": 8000, "sz": 4000, "ph": 2, "h": 9, "m": 9 });
        h.heard(&st, 100.0, &mut out);
        let atk = serde_json::json!({ "k": "atk", "sx": 8000, "sz": 4000, "i": 3, "a": breach, "at": 1500, "x": 1, "z": 2, "tg": [[3, 4]] });
        h.heard(&atk, 200.0, &mut out);
        // past the Bay as well as on it: a site point lands where its native point does
        for origin in [(207, 213), (1210, -40)] {
            let (cx, cz) = dfo_terrain::stream::map_pixel_to_world_coords(origin.0, origin.1);
            let ratio = dfo_terrain::stream::SCENE_MAP_RATIO;
            let p = site_to_scene([8000.0, 4000.0], 3.0, 4.0, origin);
            assert_eq!(
                p,
                [
                    (8000.0 + 3.0 * SERPENT_NATIVE_PER_M - cx) / ratio,
                    (4000.0 + 4.0 * SERPENT_NATIVE_PER_M - cz) / ratio
                ]
            );
        }
        h.place(Some((207, 213)), Some(1.0));
        let w = h.word.clone().expect("a serpent swims");
        assert_eq!((w.day, w.phase, w.phase_name.as_str()), (day, 2, "The Coil"));
        let (id, n, at, target) = w.attack.expect("an attack in flight");
        assert_eq!((id, n, at), (breach as f64, 3.0, 1500.0));
        assert_eq!(target, site_to_scene([8000.0, 4000.0], 3.0, 4.0, (207, 213)));
        assert!(h.particles().is_empty());
        h.frame(&frame_at(1000.0), &mut out);
        h.frame(&frame_at(1600.0), &mut out);
        assert!(!h.particles().is_empty(), "the breach's splashes on the sea");
        h.place(None, Some(1.0));
        assert!(h.word.is_none(), "off the world's ground");
    }
}
