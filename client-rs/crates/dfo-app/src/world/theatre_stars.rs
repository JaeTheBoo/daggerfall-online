//! pkg-winrows-poistars: the Starfall's province stars (src/scenes/starfall/starfallHost.js `laneSitesOf` and
//! `allSitesOf`): each warm theatre's night of stars (dfo-events `find_theatre_star_sites`, starfallSites.js
//! findTheatreStarSites) over its gate scan, kept off that lane's own gate of the game day (theatreGateSite.js
//! findTheatreGateSite over `gateNumber(day, lane)`), found again when the scan is a new one, kept two nights.
//! The Bay's stars stay the scenes3 feed's; these join them, on a relay that keeps them (`lanesOk`).
//! pkg-winrows-starclaim: each province star's moments heard (starSounds.js playStarSound), its hold said, and
//! `claim`'s rule over the foes this screen finds at a star.

use std::collections::{HashMap, HashSet};

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_events::starfall::client::{star_circle_places, star_stand_places, STAR_HUD_M, STAR_SAY_M, STAR_SHAKE_M};
use dfo_events::starfall::client::{star_clock_phase, star_held_key, star_held_line, StarSiteRef};
use dfo_events::starfall::coven::{star_circle_foes, star_master_of, star_wave_foes, Master, STAR_MEMBERS};
use dfo_events::starfall::law::{star_circle_size, star_times, P_HELD, P_LOST, P_MASTER, P_WAVE, STAR_CIRCLE_AT};
use dfo_events::starfall::night::heart_star;
use dfo_rulesg::wod_shared::star_site_id;
use dfo_scene::dread::thunder_of;
use dfo_scenerules::scenes::starfall::starfall_host::{circle_broken, master_lost, STAR_RESTAND_MS};
use serde_json::Value;

use dfo_events::gate::law::gate_number;
use dfo_events::gate::site::{find_theatre_gate_site, TheatreGateScan};
use dfo_events::starfall::law::{star_in_window, star_night_at};
use dfo_events::starfall::sites::{find_theatre_star_sites, StarSite, TheatreScan, Town};
use dfo_hosts::events::starfall::StarInSky;
use dfo_net::scene_feed::{SceneBook, StarKey};

/// A gate scan as starfallSites.js reads it: each area's pixels in area order, its towns, each pixel's town.
fn star_scan(g: &TheatreGateScan) -> TheatreScan {
    TheatreScan {
        by_area: g.by_area.values().map(|ks| ks.iter().map(|&k| k as i64).collect()).collect(),
        towns: g
            .towns
            .iter()
            .map(|t| Town { name: t.name.clone(), px: t.px, py: t.py, region: t.region, area: t.area })
            .collect(),
        town_of: g.town_of.iter().map(|(&k, &t)| (k, t as i64)).collect(),
    }
}

/// starfallHost.js `laneSitesOf`: lane `lane`'s night `n` over `g`, in the star window.
pub fn lane_sites(n: i64, lane: i64, g: &TheatreGateScan) -> Vec<StarSite> {
    let sc = star_scan(g);
    let gate_site_of = |day: f64| {
        find_theatre_gate_site(gate_number(day, lane as f64), g, &dfo_trades::pass::world::area_name)
            .map(|s| (s.px, s.py))
    };
    find_theatre_star_sites(n as f64, lane as f64, &sc, &gate_site_of)
        .into_iter()
        .filter(|s| star_in_window(s.n, s.k))
        .collect()
}

/// A landing's cue due: when (ms), the star's heart, and the thunder's clip and loudness (None: the strike).
type Strike = (f64, [f64; 3], Option<(u32, f64)>);

/// The province stars found, by (night, lane), with the scan they were found over (its pixel count and towns).
#[derive(Default)]
pub struct TheatreStars {
    nights: HashMap<(i64, i64), (usize, Vec<StarSite>)>,
    /// The stars last placed, with their hearts: what the moments read.
    placed: Vec<(StarSite, [f64; 3])>,
    /// Each star's moments and words heard, by starHeldKey.
    moments: HashMap<String, StarMoments>,
    /// The landings' cues due (ms, the shared clock), heard their distance late: the strike, or the thunder's clip
    /// and loudness.
    strikes: Vec<Strike>,
}

impl TheatreStars {
    /// `allSitesOf(n)` past the Bay: every warm lane's stars of night `n`.
    fn sites_of(&mut self, n: i64, gates: &[TheatreGateScan]) -> Vec<StarSite> {
        let mut out = Vec::new();
        for g in gates {
            let size = g.by_area.values().map(Vec::len).sum::<usize>() + g.towns.len();
            let had = self.nights.get(&(n, g.theatre)).filter(|(s, _)| *s == size);
            let list = match had {
                Some((_, l)) => l.clone(),
                None => {
                    let l = lane_sites(n, g.theatre, g);
                    self.nights.insert((n, g.theatre), (size, l.clone()));
                    l
                }
            };
            out.extend(list);
        }
        out
    }

    /// `nightSites(t)` past the Bay, read by `book` at `t` (ms, the shared clock): the night's and the night before's
    /// stars, each placed in the scene whose origin is pixel `origin`'s corner, on `ground` where it is built.
    /// `lanes_ok`: starfallHost.js `lanesOk()`, the session's relay keeps a province's stars (session `ww5Ok`); an
    /// older one refuses their words, so none stands.
    pub fn stars(
        &mut self,
        lanes_ok: bool,
        gates: &[TheatreGateScan],
        book: &SceneBook,
        t: f64,
        origin: (i32, i32),
        ground: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Vec<StarInSky> {
        if gates.is_empty() || !lanes_ok {
            self.placed.clear();
            return Vec::new();
        }
        let n = star_night_at(t) as i64;
        self.nights.retain(|&(k, _), _| k >= n - 2);
        let mut sites = self.sites_of(n - 1, gates);
        sites.extend(self.sites_of(n, gates));
        self.placed.clear();
        let mut out = Vec::new();
        for s in sites {
            let [x, z] = star_heart(&s, origin);
            let y = ground(x, z);
            let heart = [x, y.unwrap_or(0.0), z];
            if let Some(sky) = book.star(StarKey::from(&s), heart, y.is_some(), t) {
                out.push(sky);
                self.placed.push((s, heart));
            }
        }
        out
    }
}

/// starfallHost.js `placeOf`: a star's heart in the scene, its pixel's corner from the origin's plus its spot.
fn star_heart(s: &StarSite, origin: (i32, i32)) -> [f64; 2] {
    let size = dfo_terrain::TERRAIN_SIZE;
    let corner = [(s.px - f64::from(origin.0)) * size, (f64::from(origin.1) - s.py) * size];
    [corner[0] + s.spot[0], corner[1] + s.spot[1]]
}

// ── the stars' sounds (src/systems/starfall/starSounds.js) ──

/// starSounds.js `STAR_SOUNDS[key]`: DAGGER.SND's clip, its pitch, its loudness, and its reach (0: heard everywhere).
fn star_cue(key: &str) -> Option<(i32, f64, f64, f64, f64)> {
    use dfo_audio::clips::sound::*;
    Some(match key {
        "omen" => (AMBIENT_WIND_MOAN, 1.7, 0.55, 0.0, 0.0),
        "fall" => (BURNING, 0.42, 0.9, 0.0, 0.0),
        "impact" => (SPELL_IMPACT_FIRE, 0.38, 2.4, 40.0, 1600.0),
        "hum" => (AMBIENT_WIND_MOAN_DEEP, 1.35, 0.35, 6.0, 40.0),
        "blow" => (SPELL_IMPACT_MAGIC, 1.45, 0.7, 8.0, 70.0),
        "master" => (SPOOKY_MID, 0.6, 1.8, 30.0, 900.0),
        "circle" => (SPELL_IMPACT_MAGIC, 0.75, 1.3, 20.0, 400.0),
        "held" => (BURNING, 1.25, 1.4, 20.0, 600.0),
        "dark" => (AMBIENT_WIND_MOAN_DEEP, 0.5, 1.6, 30.0, 900.0),
        _ => return None,
    })
}

/// starSounds.js `playStarSound(audio, key, pos, vol)`: the cue at `pos` by its reach, or flat for a cue with none
/// (or no `pos`), `vol` times its own loudness. None for a key it has not.
pub fn star_sound(key: &str, pos: Option<[f64; 3]>, vol: f64) -> Option<Cue> {
    let (clip, pitch, volume, ref_distance, max_distance) = star_cue(key)?;
    let clip = Clip::Index(clip as u32);
    Some(match pos {
        Some(pos) if max_distance > 0.0 => Cue::Play3d {
            clip,
            pos,
            volume: volume * vol,
            opts: Opts3d {
                ref_distance: Some(ref_distance),
                max_distance: Some(max_distance),
                pitch: Some(pitch),
                ..Default::default()
            },
        },
        _ => Cue::OneShot { clip, volume: volume * vol, pitch },
    })
}

/// starSounds.js `starHeardAfterMs(d)`: how long after the landing its strike reaches a player `d` m off, ms.
pub fn star_heard_after_ms(d: f64) -> f64 {
    let d = if d.is_finite() { d.max(0.0) } else { 0.0 };
    d / dfo_audio::head::SPEED_OF_SOUND * 1000.0
}

/// starfallHost.js `STAR_HUM_MS`: the hum's beat near a fallen star.
const STAR_HUM_MS: f64 = 7000.0;

/// What one star has had heard and said on this screen (the JS star record's `said`, `humAt`, `impactAt`), and its
/// last ledger and hold count read.
#[derive(Default)]
struct StarMoments {
    said: HashSet<&'static str>,
    hum_at: f64,
    impact: bool,
    ledger: Option<Value>,
    hold_said: bool,
    /// The defense, this screen's own (starfallHost.js `enter`'s defense fields).
    def: StarDefense,
}

/// What the stars' moments ask this frame: the sounds and the lines said to the board.
#[derive(Default, Debug, PartialEq)]
pub struct StarOut {
    pub cues: Vec<Cue>,
    pub says: Vec<String>,
    /// The landing's shake (`shake(4 * (1 - d / STAR_SHAKE_M))`), the most of the frame.
    pub shake: Option<f64>,
    /// The owner's stands asked this frame (`stand`).
    pub stands: Vec<StandAsk>,
}

impl TheatreStars {
    /// starfallHost.js `moments`, `ledgerSaid`'s sounds and onStar's `hd` line, for the stars last placed, at `t` (ms,
    /// the shared clock): `feet` the eye on the ground, `region` the region it stands in, `my_lane` its star theatre
    /// (timers_rows `star_lane`).
    pub fn moments(
        &mut self,
        book: &SceneBook,
        t: f64,
        feet: Option<[f64; 3]>,
        region: Option<f64>,
        my_lane: f64,
    ) -> StarOut {
        let mut out = StarOut::default();
        let keys: HashSet<String> = self.placed.iter().map(|(s, _)| star_held_key(s.n, s.k, s.px, s.py)).collect();
        self.moments.retain(|k, _| keys.contains(k));
        for (site, heart) in &self.placed {
            let key = star_held_key(site.n, site.k, site.px, site.py);
            let m = self
                .moments
                .entry(key.clone())
                .or_insert_with(|| StarMoments { hum_at: f64::NEG_INFINITY, ..Default::default() });
            let d = feet.map_or(f64::INFINITY, |f| ((heart[0] - f[0]).powi(2) + (heart[2] - f[2]).powi(2)).sqrt());
            let in_region = region == Some(site.region);
            let phase = star_clock_phase(site.n, site.k, t);
            // moments: the omen's whine and the fall's roar, heard over the star's region once each
            if phase == "omen" && in_region && m.said.insert("omenSound") {
                out.cues.extend(star_sound("omen", None, 1.0));
            }
            if phase == "streak" && in_region && m.said.insert("fallSound") {
                out.cues.extend(star_sound("fall", None, 0.5 + 0.5 * (1.0 - d / 8000.0).max(0.0)));
            }
            if (phase == "fallen" || phase == "after") && !m.impact {
                m.impact = true;
                let fall_at = star_times(site.n, site.k).fall_at;
                // the landing seen as it happens; its strike heard its distance late, as the thunder is
                if t - fall_at < 4000.0 {
                    if d <= 2000.0 {
                        self.strikes.push((fall_at + star_heard_after_ms(d), *heart, None));
                    }
                    // starfallHost.js the landing: distantStorms.js thunderOf's roll, and the shake near it
                    if let Some((delay, volume, clip)) = thunder_of(d) {
                        self.strikes.push((fall_at + delay * 1000.0, *heart, Some((clip, volume))));
                    }
                    if d <= STAR_SHAKE_M {
                        let k = 4.0 * (1.0 - d / STAR_SHAKE_M);
                        out.shake = Some(out.shake.map_or(k, |s: f64| s.max(k)));
                    }
                }
            }
            if phase == "fallen" && d <= 40.0 && t - m.hum_at >= STAR_HUM_MS {
                m.hum_at = t;
                out.cues.extend(star_sound("hum", Some(*heart), 1.0));
            }
            // ledgerSaid's sounds: a first ledger is taken in silently
            let led = book.star_ledger(&key).cloned();
            if let (Some(l), Some(was)) = (&led, &m.ledger) {
                let p = |v: &Value| v.get("p").and_then(Value::as_f64);
                let lt = |v: &Value| v.get("lt").and_then(Value::as_f64).unwrap_or(f64::NAN);
                for (at, sound) in [(P_MASTER, "master"), (P_HELD, "held"), (P_LOST, "dark")] {
                    if p(l) == Some(at) && p(was) != Some(at) {
                        out.cues.extend(star_sound(sound, Some(*heart), 1.0));
                    }
                }
                // a blow on the star, heard where its foes are a peer's: this screen stands none (`!S.own`)
                if lt(l) < lt(was) {
                    out.cues.extend(star_sound("blow", Some(*heart), 0.6));
                }
            }
            if led.is_some() {
                m.ledger = led;
            }
            // onStar `hd`: a star's first hold said once, in the Bay's theatre or in mine
            if let Some(h) = book.star_hold(&key) {
                let c = h.get("c").and_then(Value::as_f64).unwrap_or(0.0);
                if c != 0.0 && !c.is_nan() && !m.hold_said {
                    m.hold_said = true;
                    let r = StarSiteRef {
                        n: site.n,
                        k: site.k,
                        px: site.px,
                        py: site.py,
                        coven: site.coven,
                        near: site.near.clone(),
                    };
                    let top = h.get("top").cloned().unwrap_or(Value::Null);
                    let lane = site.lane.unwrap_or(0.0);
                    if let Some(line) = star_held_line(Some(&r), &top, c).filter(|_| lane == 0.0 || lane == my_lane) {
                        out.says.push(line);
                    }
                }
            }
        }
        let (due, wait): (Vec<_>, Vec<_>) = self.strikes.drain(..).partition(|(at, ..)| *at <= t);
        self.strikes = wait;
        // a cue come due over a second late, or with no feet to hear it, is dropped
        for (_, heart, thunder) in due.into_iter().filter(|(at, ..)| t - at < 1000.0) {
            let Some(f) = feet else { continue };
            match thunder {
                None => out.cues.extend(star_sound("impact", Some(heart), 1.0)),
                Some((clip, volume)) => out.cues.push(Cue::Play3d {
                    clip: Clip::Index(clip),
                    pos: thunder_source_at(f, heart[0], heart[2]),
                    volume,
                    opts: Opts3d {
                        ref_distance: Some(THUNDER_SOURCE_M),
                        max_distance: Some(THUNDER_SOURCE_M * 8.0),
                        far: Some(STAR_THUNDER_FAR),
                        ..Default::default()
                    },
                }),
            }
        }
        out
    }
}

// ── claim (src/scenes/starfall/starfallHost.js `claim`) ──

/// A foe at a star as `claim` reads it: its stand site, whether it is a peer's copy, dead, already the star's
/// (`S.mine`) or of this star's ground at all (`ownSite`), and its health's share.
#[derive(Clone, Debug, PartialEq)]
pub struct ClaimFoe {
    pub site: u32,
    pub puppet: bool,
    pub dead: bool,
    pub mine: bool,
    pub own_site: bool,
    pub share: f64,
}

/// What `claim` makes of one foe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Claimed {
    /// A second master stood in a race: warded as the first, a world boss.
    WardedAsMaster,
    /// The star's master (`masterOf`).
    Master,
    /// The base site's foe of the wave stood now (`S.waveFoes`).
    Wave,
    /// The base site's foe handed to me (`S.handed`).
    Handed,
    /// Marked the star's and nothing more (`mark`).
    Marked,
}

/// starfallHost.js `claim(S, L)`: the foes another screen stood that this one takes on as the star's owner, by index.
/// `master_site` and `base_site` are the star's sites, `master_alive` whether a master already stands here,
/// `wave_now` that the ledger is in the wave this screen stood (`L.p === P_WAVE && S.stoodWave === L.w`). `calls`
/// rises to the circle's calls the owner before me made, read off the master's health.
/// CLIENT-DECIDES: the stand is the owner screen's, as the JS's; the relay judges only its word.
pub fn claim(
    foes: &[ClaimFoe],
    master_site: u32,
    base_site: u32,
    master_alive: bool,
    wave_now: bool,
    calls: &mut usize,
) -> Vec<(usize, Claimed)> {
    let mut out = Vec::new();
    let mut master = master_alive;
    for (i, f) in foes.iter().enumerate() {
        if f.puppet || f.dead || f.mine || !f.own_site {
            continue;
        }
        let what = if f.site == master_site {
            if master {
                Claimed::WardedAsMaster
            } else {
                master = true;
                let made = STAR_CIRCLE_AT.iter().filter(|&&at| f.share <= at).count();
                *calls = (*calls).max(made);
                Claimed::Master
            }
        } else if f.site == base_site {
            if wave_now {
                Claimed::Wave
            } else {
                Claimed::Handed
            }
        } else {
            Claimed::Marked
        };
        out.push((i, what));
    }
    out
}

// ── the defense (src/scenes/starfall/starfallHost.js `tend`, `owner`) ──

/// distantStorms.js `THUNDER_SOURCE_M`: the thunder is played this far from the ear, toward its strike.
const THUNDER_SOURCE_M: f64 = 13.0;
/// The `far` tag the landing's thunder is played under (audio.js play3d's `far: true`).
const STAR_THUNDER_FAR: &str = "starThunder";

/// distantStorms.js `thunderSourceAt(cam, x, z)`: THUNDER_SOURCE_M from the ear toward (x, z), 6 m over it.
fn thunder_source_at(cam: [f64; 3], x: f64, z: f64) -> [f64; 3] {
    let (dx, dz) = (x - cam[0], z - cam[2]);
    let l = dx.hypot(dz);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [cam[0] + dx / l * THUNDER_SOURCE_M, cam[1] + 6.0, cam[2] + dz / l * THUNDER_SOURCE_M]
}

/// A foe of the pool as the star reads it (exteriorFoes.js's foe): its key, its stand site, whether it is a peer's
/// copy, dead, lying as a body, its career, and its health.
#[derive(Clone, Debug, PartialEq)]
pub struct StarFoe {
    pub key: u64,
    pub site: Option<String>,
    pub puppet: bool,
    pub dead: bool,
    pub corpse: bool,
    pub mobile: f64,
    pub health: f64,
    pub max_health: f64,
}

impl StarFoe {
    fn share(&self) -> f64 {
        if self.max_health > 0.0 {
            self.health / self.max_health
        } else {
            1.0
        }
    }
}

/// The pool's foes as the star reads them. Every pool foe is a peer's or the server's (`puppet`); its site is the one
/// its owner's frame tagged it with (`st`, carried on the scene's tells).
pub fn pool_star_foes(pool: &crate::hosts::combat::foes::FoePool, tells: &[super::frame::FoeTells]) -> Vec<StarFoe> {
    let site_of =
        |owner: &str, id: u64| tells.iter().find(|t| t.owner == owner && t.id == id).and_then(|t| t.site.clone());
    pool.keys()
        .into_iter()
        .filter_map(|k| pool.get(k))
        .map(|f| StarFoe {
            key: f.key,
            site: site_of(&f.owner, f.id),
            puppet: true,
            dead: f.dead,
            corpse: f.dead && f.bg == 0,
            mobile: f64::from(f.mobile),
            health: if f.dead { 0.0 } else { 1.0 },
            max_health: 1.0,
        })
        .collect()
}

/// A star's three stand sites (`S.sites`): its waves', its master's and its circle's.
#[derive(Clone, Debug, PartialEq)]
pub struct StarSites {
    pub base: String,
    pub m: String,
    pub c: String,
}

impl StarSites {
    pub fn of(s: &StarSite) -> Self {
        let id = |part| star_site_id(s.px, s.py, s.n, s.k, part);
        StarSites { base: id(""), m: id("m"), c: id("c") }
    }
    /// starfallHost.js `ownSite`.
    fn owns(&self, site: Option<&str>) -> bool {
        site.is_some_and(|s| s == self.base || s == self.m || s == self.c)
    }
}

/// One stand the owner asks (`stand(S, careers, places, site, made, { elite, about })`): `careers` at `places`
/// (`[dx, dz, yaw]` from `about`), under `site`.
/// CLIENT-DECIDES: the owner's stand, as the JS's; the game server stands the foes it grants.
#[derive(Clone, Debug, PartialEq)]
pub struct StandAsk {
    pub careers: Vec<f64>,
    pub places: Vec<[f64; 3]>,
    pub site: String,
    pub about: [f64; 3],
    pub elite: bool,
    /// The wave it stands for (`starKillTag`'s `w`), 0 for the master's and the circle's.
    pub wave: f64,
}

/// The ledger's numbers `owner` reads: phase, wave, kills, wave size, band, defenders.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnerLedger {
    pub p: f64,
    pub w: f64,
    pub kn: f64,
    pub wz: f64,
    pub b: f64,
    pub nd: f64,
}

impl OwnerLedger {
    pub fn of(v: &Value) -> Option<Self> {
        let n = |k: &str, d: f64| v.get(k).and_then(Value::as_f64).unwrap_or(d);
        Some(OwnerLedger {
            p: v.get("p").and_then(Value::as_f64)?,
            w: n("w", 0.0),
            kn: n("kn", 0.0),
            wz: n("wz", 0.0),
            b: n("b", 1.0),
            nd: n("nd", 1.0),
        })
    }
}

/// A star's defense on this screen (starfallHost.js `enter`'s defense fields), foes by pool key.
#[derive(Debug)]
pub struct StarDefense {
    pub own: bool,
    pub stood_wave: f64,
    pub stand_at: f64,
    pub wave_foes: HashSet<u64>,
    pub counted: HashSet<u64>,
    pub kn: f64,
    pub wc: f64,
    pub mine: HashSet<u64>,
    pub handed: HashSet<u64>,
    pub master: Option<u64>,
    pub master_stood: bool,
    pub calls: usize,
    pub mf: bool,
    pub circle: usize,
    pub circle_seen: usize,
    pub broken: usize,
    pub lost_at: f64,
    pub fell_at: f64,
    /// The once-a-star ids said at it (`S.said`).
    said: HashSet<String>,
}

impl Default for StarDefense {
    fn default() -> Self {
        StarDefense {
            own: false,
            stood_wave: 0.0,
            stand_at: f64::NEG_INFINITY,
            wave_foes: HashSet::new(),
            counted: HashSet::new(),
            kn: 0.0,
            wc: 0.0,
            mine: HashSet::new(),
            handed: HashSet::new(),
            master: None,
            master_stood: false,
            calls: 0,
            mf: false,
            circle: 0,
            circle_seen: 0,
            broken: 0,
            lost_at: f64::NAN,
            fell_at: f64::NAN,
            said: HashSet::new(),
        }
    }
}

/// What `tend` says: the foes' names (pool key, name), the lines said at the star, and whether the circle broke.
#[derive(Debug, Default, PartialEq)]
pub struct Tended {
    pub names: Vec<(u64, String)>,
    pub says: Vec<String>,
    pub broke: bool,
}

impl StarDefense {
    /// starfallHost.js `dropDefense`: my foes of the star given up.
    pub fn drop(&mut self) {
        self.own = false;
        self.stood_wave = 0.0;
        self.wave_foes.clear();
        self.handed.clear();
        self.master = None;
        self.master_stood = false;
        self.calls = 0;
    }

    fn say_once(&mut self, id: String, text: String, out: &mut Vec<String>) {
        if !text.is_empty() && self.said.insert(id) {
            out.push(text);
        }
    }

    /// starfallHost.js `tend(S)`: every screen's foes of the star named and counted, its circle's calls said by the
    /// master's health, and its breaking said when the last of a call falls (`playStarSound('circle')`).
    pub fn tend(&mut self, foes: &[StarFoe], sites: &StarSites, m: &Master, member: &str, now: f64) -> Tended {
        let mut out = Tended::default();
        let (mut master, mut circle) = (None, 0usize);
        for f in foes.iter().filter(|f| sites.owns(f.site.as_deref())) {
            let site = f.site.as_deref();
            let name = if site == Some(sites.m.as_str()) {
                Some(m.name.clone())
            } else if STAR_MEMBERS.contains(&f.mobile) {
                Some(member.to_string())
            } else {
                None
            };
            if let Some(n) = name {
                out.names.push((f.key, n));
            }
            if site == Some(sites.m.as_str()) {
                master = Some(f);
            }
            if f.dead {
                if !f.corpse || !self.counted.insert(f.key) {
                    continue;
                }
                if !f.puppet && self.wave_foes.contains(&f.key) {
                    self.kn += 1.0;
                }
                if site == Some(sites.m.as_str()) && !f.puppet {
                    self.mf = true;
                }
                continue;
            }
            if site == Some(sites.c.as_str()) {
                circle += 1;
            }
        }
        if let Some(mf) = master.filter(|f| !f.dead && f.max_health > 0.0) {
            for (i, at) in STAR_CIRCLE_AT.iter().enumerate() {
                if mf.share() <= *at {
                    self.say_once(format!("circle{i}"), m.circle.clone(), &mut out.says);
                }
            }
        }
        if circle > 0 {
            self.circle_seen = circle;
        } else if self.circle_seen > 0 {
            self.circle_seen = 0;
            self.broken += 1;
            self.say_once(format!("broken{}", self.broken), circle_broken(m.female), &mut out.says);
            out.broke = true;
        }
        self.circle = circle;
        if master.is_some_and(|f| f.dead && f.corpse) && !self.fell_at.is_finite() {
            self.fell_at = now;
        }
        out
    }

    /// starfallHost.js `owner(S, L)`: the owner's stand as the ledger says - each wave its size less what was handed
    /// to me of it (`claim`), the master, and its circle at each of its calls. `heart` the star's heart now.
    /// shortcut: a master handed on alive (exteriorFoes.js letGo's `_gone`, `handedOn`) is not told by the pool;
    /// read it when the pool carries a let-go foe.
    #[allow(clippy::too_many_arguments)]
    pub fn owner(
        &mut self,
        foes: &[StarFoe],
        site: &StarSite,
        sites: &StarSites,
        l: Option<&OwnerLedger>,
        heart: [f64; 3],
        heart_star: bool,
        now: f64,
    ) -> Vec<StandAsk> {
        let mut asks = Vec::new();
        self.own = true;
        // claim: the foes handed to me made the star's
        let view: Vec<ClaimFoe> = foes
            .iter()
            .map(|f| ClaimFoe {
                site: if f.site.as_deref() == Some(sites.m.as_str()) {
                    1
                } else if f.site.as_deref() == Some(sites.base.as_str()) {
                    2
                } else {
                    3
                },
                puppet: f.puppet,
                dead: f.dead,
                mine: self.mine.contains(&f.key),
                own_site: sites.owns(f.site.as_deref()),
                share: f.share(),
            })
            .collect();
        let alive = self.master.is_some_and(|k| foes.iter().any(|f| f.key == k && !f.dead));
        let wave_now = l.is_some_and(|l| l.p == P_WAVE && self.stood_wave == l.w);
        for (i, what) in claim(&view, 1, 2, alive, wave_now, &mut self.calls) {
            let k = foes[i].key;
            self.mine.insert(k);
            match what {
                Claimed::Master => {
                    self.master = Some(k);
                    self.master_stood = true;
                    self.lost_at = f64::NAN;
                    self.fell_at = f64::NAN;
                }
                Claimed::Wave => {
                    self.wave_foes.insert(k);
                }
                Claimed::Handed => {
                    self.handed.insert(k);
                }
                Claimed::WardedAsMaster | Claimed::Marked => {}
            }
        }
        let Some(l) = l else { return asks };
        let dead = |k: &u64| foes.iter().find(|f| f.key == *k).is_none_or(|f| f.dead);
        if l.p == P_WAVE
            && self.stood_wave == l.w
            && self.wave_foes.is_empty()
            && now - self.stand_at >= STAR_RESTAND_MS
        {
            self.stood_wave = 0.0;
        }
        if l.p == P_WAVE && self.stood_wave != l.w {
            self.stood_wave = l.w;
            self.kn = l.kn;
            self.wc = 0.0;
            self.wave_foes = self.handed.drain().filter(|k| !dead(k)).collect();
            let size = (l.wz - l.kn - self.wave_foes.len() as f64).max(0.0);
            let careers = star_wave_foes(site.n, site.k, l.w, size, l.b);
            let places = star_stand_places(site.n, site.k, l.w, careers.len() as f64);
            self.stand_at = now;
            asks.push(StandAsk { careers, places, site: sites.base.clone(), about: heart, elite: false, wave: l.w });
            return asks;
        }
        if l.p == P_WAVE && self.stood_wave == l.w && !self.wave_foes.is_empty() && self.wave_foes.iter().all(dead) {
            self.wc = l.w;
        }
        if l.p == P_MASTER && self.master.is_some_and(|k| dead(&k)) && !self.mf {
            let lying = self.master.is_some_and(|k| foes.iter().any(|f| f.key == k && f.corpse));
            if !lying {
                self.master = None;
            }
        }
        let seen = foes.iter().any(|f| f.site.as_deref() == Some(sites.m.as_str()) && !f.dead);
        if l.p == P_MASTER && self.master_stood && self.master.is_none() && master_lost(&mut self.lost_at, now, seen) {
            self.master_stood = false;
        }
        if l.p == P_MASTER && !self.master_stood && !seen {
            self.master_stood = true;
            self.calls = 0;
            self.lost_at = now;
            let m = star_master_of(l.b, site.k, Some(site.coven));
            self.stand_at = now;
            asks.push(StandAsk {
                careers: vec![m.career],
                places: star_stand_places(site.n, site.k, 9.0, 1.0),
                site: sites.m.clone(),
                about: heart,
                elite: true,
                wave: 0.0,
            });
            return asks;
        }
        // the circle: at two-thirds and a third of the master's health, its call
        let mf = self.master.and_then(|k| foes.iter().find(|f| f.key == k)).filter(|f| !f.dead);
        if let Some(mf) = mf {
            if self.calls < STAR_CIRCLE_AT.len() && mf.share() <= STAR_CIRCLE_AT[self.calls] {
                let call = self.calls;
                self.calls += 1;
                let size = star_circle_size(l.nd, heart_star);
                self.stand_at = now;
                asks.push(StandAsk {
                    careers: star_circle_foes(site.n, site.k, call as f64, size, l.b),
                    places: star_circle_places(size).into_iter().map(|[dx, dz]| [dx, dz, 0.0]).collect(),
                    site: sites.c.clone(),
                    about: heart,
                    elite: false,
                    wave: 0.0,
                });
            }
        }
        asks
    }
}

impl TheatreStars {
    /// starfallHost.js `defend`'s foe half for the stars last placed: `tend` within STAR_HUD_M, and `owner` while
    /// `may_stand` (online at the star's cell, holding it) and my feet are within STAR_SAY_M; given up once the
    /// star is over. The circle's breaking is heard at the star.
    pub fn defend(
        &mut self,
        book: &SceneBook,
        t: f64,
        feet: Option<[f64; 3]>,
        foes: &[StarFoe],
        may_stand: bool,
    ) -> StarOut {
        let mut out = StarOut::default();
        for (site, heart) in &self.placed {
            let key = star_held_key(site.n, site.k, site.px, site.py);
            let Some(m) = self.moments.get_mut(&key) else { continue };
            let d = feet.map_or(f64::INFINITY, |f| ((heart[0] - f[0]).powi(2) + (heart[2] - f[2]).powi(2)).sqrt());
            let phase = star_clock_phase(site.n, site.k, t);
            if phase != "fallen" && !m.def.own {
                continue;
            }
            let sites = StarSites::of(site);
            let lv = book.star_ledger(&key);
            let l = lv.and_then(OwnerLedger::of);
            if d <= STAR_HUD_M {
                let master = star_master_of(l.map_or(1.0, |l| l.b), site.k, Some(site.coven));
                let td = m.def.tend(foes, &sites, &master, site.coven.member, t);
                if td.broke {
                    out.cues.extend(star_sound("circle", Some(*heart), 1.0));
                }
                out.says.extend(td.says);
            }
            let held = book.star_hold(&key).is_some();
            let over = held || l.is_some_and(|l| l.p == P_HELD || l.p == P_LOST) || phase != "fallen";
            if over {
                if m.def.own {
                    m.def.drop();
                }
                continue;
            }
            if may_stand && d <= STAR_SAY_M {
                out.stands.extend(m.def.owner(foes, site, &sites, l.as_ref(), *heart, heart_star(site.n, site.k), t));
            } else if m.def.own && d > STAR_SAY_M {
                m.def.drop();
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::gate::site::GateTown;
    use std::collections::BTreeMap;

    /// TAMRIEL-WIDE: a theatre's ground past the Bay (Morrowind's lane), keyed by worldPixelKey.
    fn scan(lane: i64) -> TheatreGateScan {
        let key = |x: i64, y: i64| (y + 8192) * 16384 + (x + 8192);
        let mut by_area = BTreeMap::new();
        let mut town_of = BTreeMap::new();
        for a in 0..3i64 {
            let ks: Vec<f64> = (0..400).map(|i| key(1500 + a * 60 + i % 20, -300 + i / 20) as f64).collect();
            for &k in &ks {
                town_of.insert(k as i64, a as usize);
            }
            by_area.insert(100 + a, ks);
        }
        let towns = (0..3)
            .map(|a| GateTown {
                name: format!("T{a}"),
                px: 1510.0 + 60.0 * a as f64,
                py: -290.0,
                region: 1.0,
                area: Some(100.0 + a as f64),
            })
            .collect();
        TheatreGateScan { theatre: lane, by_area, towns, town_of }
    }

    #[test]
    fn a_province_night_is_the_ported_sites_past_the_bay_kept_until_the_scan_moves() {
        let g = scan(3);
        let none = |_: f64| None;
        let (n, all) = (0..400)
            .map(|n| (n, find_theatre_star_sites(n as f64, 3.0, &star_scan(&g), &none)))
            .find(|(_, l)| !l.is_empty())
            .expect("some night stands a star on lane 3");
        for s in &all {
            assert_eq!(s.lane, Some(3.0));
            assert!(s.px >= 1500.0 && s.py < 0.0, "past the Bay: {} {}", s.px, s.py);
        }
        let l = lane_sites(n, 3, &g);
        assert!(l.iter().all(|s| star_in_window(s.n, s.k) && all.iter().any(|a| a.k == s.k)), "the window's share");
        let mut ts = TheatreStars::default();
        assert_eq!(ts.sites_of(n, std::slice::from_ref(&g)), l);
        assert_eq!(ts.nights.len(), 1, "kept");
        let mut moved = g.clone();
        moved.towns.pop();
        ts.sites_of(n, std::slice::from_ref(&moved));
        assert_eq!(ts.nights.len(), 1, "a new scan is found again in place");
    }

    fn a_star() -> StarSite {
        let g = scan(3);
        let none = |_: f64| None;
        (0..400).find_map(|n| find_theatre_star_sites(n as f64, 3.0, &star_scan(&g), &none).into_iter().next()).unwrap()
    }

    #[test]
    fn an_older_relay_stands_no_province_star() {
        let mut ts = TheatreStars::default();
        let s = a_star();
        let t = star_times(s.n, s.k).fall_at + 1000.0;
        let book = SceneBook::default();
        assert!(ts.stars(false, &[scan(3)], &book, t, (0, 0), &|_, _| Some(0.0)).is_empty());
        assert!(ts.placed.is_empty());
    }

    #[test]
    fn each_cue_is_the_js_clip_flat_or_at_the_star() {
        let at = Some([1.0, 2.0, 3.0]);
        assert!(
            matches!(star_sound("omen", at, 1.0), Some(Cue::OneShot { pitch, .. }) if pitch == 1.7),
            "no reach: flat"
        );
        let Some(Cue::Play3d { clip, volume, opts, .. }) = star_sound("blow", at, 0.6) else { panic!() };
        assert_eq!(clip, Clip::Index(86));
        assert!((volume - 0.42).abs() < 1e-9 && opts.max_distance == Some(70.0));
        assert!(matches!(star_sound("hum", None, 1.0), Some(Cue::OneShot { .. })), "no place: flat");
        assert_eq!(star_sound("nope", at, 1.0), None);
        assert!((star_heard_after_ms(343.0) - 1000.0).abs() < 1e-9);
    }

    #[test]
    fn a_province_star_is_heard_and_its_hold_said_in_its_theatre() {
        let s = a_star();
        let tt = star_times(s.n, s.k);
        let w = |extra: Value| {
            let mut v = serde_json::json!({ "n": s.n, "s": s.k, "px": s.px, "py": s.py });
            v.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            v
        };
        let mut ts = TheatreStars::default();
        let heart = [0.0, 0.0, 0.0];
        ts.placed.push((s.clone(), heart));
        let mut book = SceneBook::default();
        let feet = Some([10.0, 0.0, 0.0]);
        let region = Some(s.region);
        // the omen, once, over its region
        let out = ts.moments(&book, tt.omen_at + 1.0, feet, region, 3.0);
        assert_eq!(out.cues, vec![star_sound("omen", None, 1.0).unwrap()]);
        assert!(ts.moments(&book, tt.omen_at + 2.0, feet, region, 3.0).cues.is_empty());
        // fallen: the hum near it, the strike its distance late
        let t = tt.fall_at + 10.0;
        let out = ts.moments(&book, t, feet, region, 3.0);
        assert_eq!(out.cues, vec![star_sound("hum", Some(heart), 1.0).unwrap()]);
        assert!(out.shake.is_some_and(|k| (k - 4.0 * (1.0 - 10.0 / STAR_SHAKE_M)).abs() < 1e-9), "shaken near it");
        let out = ts.moments(&book, t + 100.0, feet, region, 3.0);
        assert_eq!(out.cues[0], star_sound("impact", Some(heart), 1.0).unwrap());
        let (delay, volume, clip) = thunder_of(10.0).unwrap();
        assert!(delay * 1000.0 < 110.0);
        let Cue::Play3d { clip: c, volume: v, pos, .. } = &out.cues[1] else { panic!("{:?}", out.cues) };
        assert_eq!((c, *v), (&Clip::Index(clip), volume), "the landing's thunder");
        assert!(
            (pos[0] - (10.0 - 13.0)).abs() < 1e-9 && (pos[1] - 6.0).abs() < 1e-9,
            "from the star's way, over the ear"
        );
        // the ledger: the first taken in silently, then a blow and the master
        book.heard("onStar", &[w(serde_json::json!({ "k": "st", "p": 2, "lt": 100 }))], 0.0);
        assert!(ts.moments(&book, t + 200.0, feet, region, 3.0).cues.is_empty());
        book.heard("onStar", &[w(serde_json::json!({ "k": "st", "p": 4, "lt": 90 }))], 0.0);
        let out = ts.moments(&book, t + 300.0, feet, region, 3.0);
        assert_eq!(
            out.cues,
            vec![star_sound("master", Some(heart), 1.0).unwrap(), star_sound("blow", Some(heart), 0.6).unwrap()]
        );
        // the hold: said once, in its theatre only
        book.heard("onStar", &[w(serde_json::json!({ "k": "hd", "top": [], "c": 2, "at": t }))], 0.0);
        let mut far = TheatreStars { placed: ts.placed.clone(), ..Default::default() };
        assert!(far.moments(&book, t + 400.0, feet, region, 5.0).says.is_empty(), "another theatre's hold");
        assert_eq!(ts.moments(&book, t + 400.0, feet, region, 3.0).says.len(), 1);
        assert!(ts.moments(&book, t + 500.0, feet, region, 3.0).says.is_empty(), "once");
    }

    #[test]
    fn claim_takes_the_master_and_the_wave_and_hands_the_rest() {
        let f = |site, share| ClaimFoe { site, puppet: false, dead: false, mine: false, own_site: true, share };
        let mut foes = vec![f(1, 0.5), f(1, 1.0), f(2, 1.0), f(3, 1.0)];
        foes.push(ClaimFoe { puppet: true, ..f(2, 1.0) });
        foes.push(ClaimFoe { own_site: false, ..f(2, 1.0) });
        let mut calls = 0;
        let got = claim(&foes, 1, 2, false, true, &mut calls);
        assert_eq!(
            got,
            vec![(0, Claimed::Master), (1, Claimed::WardedAsMaster), (2, Claimed::Wave), (3, Claimed::Marked)]
        );
        assert_eq!(calls, 1, "the owner made the two-thirds call before me");
        let got = claim(&foes, 1, 2, true, false, &mut calls);
        assert_eq!(got[0].1, Claimed::WardedAsMaster);
        assert_eq!(got[2].1, Claimed::Handed);
    }

    fn star_of() -> (StarSite, StarSites) {
        let s = a_star();
        let sites = StarSites::of(&s);
        (s, sites)
    }

    fn foe(key: u64, site: &str, mobile: f64, share: f64) -> StarFoe {
        StarFoe {
            key,
            site: Some(site.into()),
            puppet: false,
            dead: false,
            corpse: false,
            mobile,
            health: share * 100.0,
            max_health: 100.0,
        }
    }

    #[test]
    fn the_owner_stands_the_wave_less_what_was_handed_then_the_master_and_its_circle() {
        let (s, sites) = star_of();
        let mut d = StarDefense::default();
        let l = OwnerLedger { p: P_WAVE, w: 1.0, kn: 0.0, wz: 6.0, b: 1.0, nd: 1.0 };
        // one foe of the waves' site handed to me before the wave: the wave stands five
        let handed = vec![foe(7, &sites.base, 128.0, 1.0)];
        let asks = d.owner(&handed, &s, &sites, None, [0.0; 3], false, 0.0);
        assert!(asks.is_empty() && d.handed.contains(&7) && d.own);
        let asks = d.owner(&handed, &s, &sites, Some(&l), [0.0; 3], false, 0.0);
        assert_eq!(asks.len(), 1);
        assert_eq!(asks[0].careers, star_wave_foes(s.n, s.k, 1.0, 5.0, 1.0));
        assert_eq!((asks[0].site.as_str(), asks[0].wave), (sites.base.as_str(), 1.0));
        assert!(d.wave_foes.contains(&7));
        assert!(d.owner(&handed, &s, &sites, Some(&l), [0.0; 3], false, 1.0).is_empty(), "stood once");
        // the master: none of its site standing, it is stood an elite
        let lm = OwnerLedger { p: P_MASTER, ..l };
        let asks = d.owner(&[], &s, &sites, Some(&lm), [0.0; 3], false, 2.0);
        assert_eq!(asks[0].careers, vec![star_master_of(1.0, s.k, Some(s.coven)).career]);
        assert!(asks[0].elite && asks[0].site == sites.m);
        // it lands at half its health: claimed the master, and its first circle called
        let m = vec![foe(9, &sites.m, 128.0, 0.5)];
        let asks = d.owner(&m, &s, &sites, Some(&lm), [0.0; 3], false, 3.0);
        assert_eq!(d.master, Some(9));
        assert_eq!(d.calls, 1, "the call its owner made before me is not made again");
        assert!(asks.is_empty());
        let m = vec![foe(9, &sites.m, 128.0, 0.3)];
        let asks = d.owner(&m, &s, &sites, Some(&lm), [0.0; 3], true, 4.0);
        assert_eq!(asks.len(), 1);
        assert_eq!(asks[0].site, sites.c);
        assert_eq!(asks[0].careers.len() as f64, star_circle_size(1.0, true));
    }

    #[test]
    fn tend_names_the_coven_and_hears_its_circle_break() {
        let (s, sites) = star_of();
        let m = star_master_of(1.0, s.k, Some(s.coven));
        let mut d = StarDefense::default();
        let mut foes = vec![foe(1, &sites.m, 0.0, 0.6), foe(2, &sites.c, 128.0, 1.0), foe(3, "other", 128.0, 1.0)];
        let td = d.tend(&foes, &sites, &m, s.coven.member, 0.0);
        assert_eq!(td.names, vec![(1, m.name.clone()), (2, s.coven.member.to_string())]);
        assert_eq!(td.says, vec![m.circle.clone()], "its first call, once");
        assert!(!td.broke && d.circle == 1);
        foes[1].dead = true;
        foes[1].corpse = true;
        let td = d.tend(&foes, &sites, &m, s.coven.member, 1.0);
        assert!(td.broke && td.says == vec![circle_broken(m.female)]);
        // heard at the star through defend
        let mut ts = TheatreStars::default();
        ts.placed.push((s.clone(), [0.0; 3]));
        let book = SceneBook::default();
        let t = star_times(s.n, s.k).fall_at + 10.0;
        ts.moments(&book, t, Some([5.0, 0.0, 0.0]), None, 3.0);
        foes[1].dead = false;
        ts.defend(&book, t, Some([5.0, 0.0, 0.0]), &foes, false);
        foes[1].dead = true;
        foes[1].corpse = true;
        let out = ts.defend(&book, t + 1.0, Some([5.0, 0.0, 0.0]), &foes, false);
        assert_eq!(out.cues, vec![star_sound("circle", Some([0.0; 3]), 1.0).unwrap()]);
        assert!(out.stands.is_empty(), "no stand while not holding it");
    }
}
