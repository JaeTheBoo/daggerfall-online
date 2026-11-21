//! pkg-winrows-poistars: the Starfall's province stars (src/scenes/starfall/starfallHost.js `laneSitesOf` and
//! `allSitesOf`): each warm theatre's night of stars (dfo-events `find_theatre_star_sites`, starfallSites.js
//! findTheatreStarSites) over its gate scan, kept off that lane's own gate of the game day (theatreGateSite.js
//! findTheatreGateSite over `gateNumber(day, lane)`), found again when the scan is a new one, kept two nights.
//! The Bay's stars stay the scenes3 feed's; these join them, on a relay that keeps them (`lanesOk`).
//! pkg-winrows-starclaim: each province star's moments heard (starSounds.js playStarSound), its hold said, and
//! `claim`'s rule over the foes this screen finds at a star.

use std::collections::{HashMap, HashSet};

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_events::starfall::client::{star_clock_phase, star_held_key, star_held_line, StarSiteRef};
use dfo_events::starfall::law::{star_times, P_HELD, P_LOST, P_MASTER, STAR_CIRCLE_AT};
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

/// The province stars found, by (night, lane), with the scan they were found over (its pixel count and towns).
#[derive(Default)]
pub struct TheatreStars {
    nights: HashMap<(i64, i64), (usize, Vec<StarSite>)>,
    /// The stars last placed, with their hearts: what the moments read.
    placed: Vec<(StarSite, [f64; 3])>,
    /// Each star's moments and words heard, by starHeldKey.
    moments: HashMap<String, StarMoments>,
    /// The landings' strikes due (ms, the shared clock), heard their distance late.
    strikes: Vec<(f64, [f64; 3])>,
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
}

/// What the stars' moments ask this frame: the sounds and the lines said to the board.
#[derive(Default, Debug, PartialEq)]
pub struct StarOut {
    pub cues: Vec<Cue>,
    pub says: Vec<String>,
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
                if t - fall_at < 4000.0 && d <= 2000.0 {
                    self.strikes.push((fall_at + star_heard_after_ms(d), *heart));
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
        let (due, wait): (Vec<_>, Vec<_>) = self.strikes.drain(..).partition(|(at, _)| *at <= t);
        self.strikes = wait;
        out.cues.extend(due.into_iter().filter_map(|(_, at)| star_sound("impact", Some(at), 1.0)));
        out
    }
}

// ── claim (src/scenes/starfall/starfallHost.js `claim`) ──
// shortcut: no foe pool stands at a star in the app yet, so `claim` is called by its tests alone; wire it into the
// star's owner step once the exterior foes stand the star's coven.

/// A foe at a star as `claim` reads it: its stand site, whether it is a peer's copy, dead, already the star's
/// (`S.mine`) or of this star's ground at all (`ownSite`), and its health's share.
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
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
#[allow(dead_code)]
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
#[allow(dead_code)]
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
        let out = ts.moments(&book, t + 100.0, feet, region, 3.0);
        assert_eq!(out.cues, vec![star_sound("impact", Some(heart), 1.0).unwrap()]);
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
}
