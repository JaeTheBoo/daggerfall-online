//! The dungeon's Delve encounters (src/scenes/delve/delveHost.js `createDelveHost`), as far as the client shows them
//! today: the sites the law stands in this dungeon (dfo-worldrules `delve_site_plan`, over the motor's collider), and
//! each site's near line said once as the player first comes within its reach (`nearSite`), the room's word folded
//! into each site's ledger and its lines (`hear`), the pieces as the passes draw them, the waves' counts, the vault's
//! plaque and its share. The room decides every site; this page sends no act of its own yet (see the report).

use dfo_events::delve::law::{
    brazier_spots, delve_plan_hash, delve_plates, in_ward, is_wave_kind, spring_count, DelveSite, Spot, DELVE_REACH_M,
    DELVE_WARD_PAD_M, DELVE_WEIGHT_HALF_M, DP, HOLD_WAVES, LITANY_STAND_M, VIGIL_LIGHT,
};
use dfo_events::delve::words::delve_line;
use dfo_hosts::delve::props::{piece_crystals, site_flames, source_look, weight_places, Crystal, CrystalClock};
use dfo_hosts::delve::{DelveLook, WeightLook};
use dfo_hosts::halls::delve_host::{
    delve_key_site, delve_key_weight, failed_line, near_line, sealed_line, vault_key, weight_key, won_line,
    DELVE_AWAY_SAY_MS, DELVE_NEAR_M,
};
use dfo_hosts::halls::delve_pieces::{site_shapes, Mark, DELVE_DRAW_M};
use dfo_motor::collider::Collider;
use dfo_scenerules::scenes::delve::delve_host::{delve_kinds_for, delve_stands_none};
use dfo_scenerules::scenes::delve::delve_vault_served::{open_vault_share, VaultShare};
use dfo_scenerules::scenes::delve::{delve_view, VIEW_ME};
use dfo_worldrules::delve::{delve_site_plan, dsite, Block, BlockLayout, Floor, Marker, PlanInput, SiteProbe};
use serde_json::{json, Value};

use super::site::{door_points, DungeonData};

type V3 = [f64; 3];

/// dungeonFires.js ringOf's eight bearings, the order the site law asks them in.
const R2: f64 = std::f64::consts::FRAC_1_SQRT_2;
const EIGHT: [[f64; 2]; 8] =
    [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [R2, R2], [R2, -R2], [-R2, R2], [-R2, -R2]];
/// dungeonFires.js DFIRE.floorM: a floor within this far under the point.
const FLOOR_M: f64 = 4.0;
/// src/scenes/delve/delveOnline.js DELVE_PLAN_AGAIN_MS: the plan said again this often until the room keeps it.
const DELVE_PLAN_AGAIN_MS: f64 = 3_000.0;

/// colliderSiteProbe (src/world/dungeon/delveSites.js) over the motor's collider of the dungeon's meshes.
// shortcut: every bucket is the dungeon's own (no mover or door bucket stands in the app's collider yet), and a face
// is never read as struck from behind; read the buckets' keys once movers are hung in the collider.
struct Probe<'a>(&'a Collider);

impl SiteProbe for Probe<'_> {
    fn floor(&self, p: V3) -> Option<Floor> {
        let from = [p[0], p[1] + 1.0, p[2]];
        let (hit, normal) = self.0.raycast_normal(from, [0.0, -1.0, 0.0], FLOOR_M + 1.0, false);
        (hit.dist.is_finite()).then_some(())?;
        Some(Floor { y: from[1] - hit.dist, ny: normal?[1] })
    }

    fn room(&self, p: V3, r: f64) -> Option<Vec<f64>> {
        let law = dsite();
        let c = self.0;
        c.raycast([p[0], p[1] + 0.2, p[2]], [0.0, 1.0, 0.0], law.ceiling_m, false).is_finite().then_some(())?;
        let walls: Vec<f64> = EIGHT
            .iter()
            .map(|[dx, dz]| c.raycast([p[0], p[1] + 0.9, p[2]], [*dx, 0.0, *dz], law.enclosed_m, false))
            .collect();
        if walls.iter().any(|d| *d < r) || (walls.iter().filter(|d| d.is_finite()).count() as f64) < law.enclosed_rays {
            return None;
        }
        (c.penetration_at([p[0], p[1] + 0.05, p[2]], dfo_motor::motor::CAPSULE_HEIGHT) < 0.03).then_some(walls)
    }
}

/// The laid blocks as the site law reads them.
fn law_blocks(d: &DungeonData) -> Vec<Block> {
    (d.laid.blocks.iter().zip(&d.markers))
        .map(|(b, ms)| Block {
            name: b.name.clone(),
            origin_x: b.origin[0],
            origin_z: b.origin[1],
            is_starting_block: b.starting,
            layout: Some(BlockLayout {
                castle_block: b.layout.castle_block,
                water_level: Some(b.layout.water_level as f64),
                markers: (ms.iter())
                    .map(|m| Marker {
                        x: m.x,
                        y: m.y,
                        z: m.z,
                        archive: m.archive.map(f64::from),
                        record: m.record as f64,
                    })
                    .collect(),
                start_markers: b.layout.start_marker.into_iter().collect(),
            }),
        })
        .collect()
}

struct Run {
    site: DelveSite,
    /// Its plates (the Litany's and the Weighing's).
    plates: usize,
    /// Its near line was said.
    said: bool,
    /// The room's ledger as the HUD views it (delveView), and when I last stood in its ward.
    led: Option<Value>,
    in_at: f64,
    /// The room said the site won.
    won: bool,
    /// The idle site rests until this clock (ms).
    rest: f64,
    /// Another party holds it: the ledger's phase when the room said so (my word waits until it moves).
    apart: Option<f64>,
    /// When the room last said I hold another encounter (ms).
    held_at: f64,
    /// A plate was stepped wrong since the order was last shown.
    wrong: bool,
    /// A running ward I stand out of was told once; the relic's low light was told once.
    away: bool,
    low_said: bool,
    /// When each piece broke (s on the encounter clock; NaN whole), and when the seals last rose.
    broke: Vec<f64>,
    rose: f64,
    /// My share of the won vault, as the home laid it.
    vault: Option<Vec<Value>>,
    /// My last word said to the room (delveWordKey) and when; my last act (`a|j`) and when (ms).
    word_key: String,
    word_at: f64,
    act_key: String,
    act_at: f64,
}

impl Run {
    fn new(site: DelveSite, plates: usize) -> Run {
        Run {
            site,
            plates,
            said: false,
            led: None,
            in_at: f64::NEG_INFINITY,
            won: false,
            rest: 0.0,
            apart: None,
            held_at: f64::NEG_INFINITY,
            wrong: false,
            away: false,
            low_said: false,
            broke: Vec::new(),
            rose: 0.0,
            vault: None,
            word_key: String::new(),
            word_at: f64::NEG_INFINITY,
            act_key: String::new(),
            act_at: f64::NEG_INFINITY,
        }
    }

    fn num(&self, k: &str) -> Option<f64> {
        self.led.as_ref().and_then(|l| l.get(k)).and_then(Value::as_f64)
    }

    /// The pieces still standing (the ledger's health above nought).
    fn left(&self) -> f64 {
        let hp = self.led.as_ref().and_then(|l| l.get("hp")).and_then(Value::as_array);
        hp.map_or(0, |h| h.iter().filter(|v| v.as_f64().is_some_and(|n| n > 0.0)).count()) as f64
    }
}

pub struct Delve {
    runs: Vec<Run>,
    seed: f64,
    look: &'static str,
    /// The plan's hash (delvePlanHash): a room's word for another plan is not this page's.
    hash: f64,
    /// The encounters' clock (ms), the last frame's.
    now: f64,
    /// The room keeps my plan (its state heard), or refused it (another plan stands).
    pub plan_heard: bool,
    refused: bool,
    /// The game server rolls my blows on the pieces (the room's `bb`).
    pub served: bool,
    /// A won vault's share the home must be asked for: the site and the receipt (the spoils home's door).
    pub asks: Vec<(usize, String)>,
    /// The plan's tier (`regular` or `elite`), which its word names.
    tier: &'static str,
    /// When the plan was last said to the room (ms on the encounters' clock).
    plan_said_at: f64,
}

impl Delve {
    /// The sites of the dungeon `d` over its collider `c`; none where the dungeon stands none.
    pub fn new(d: &DungeonData, c: &Collider) -> Delve {
        let loc = &d.loc;
        let seed = loc.pointer("/dungeon/recordElement/header/locationId").and_then(Value::as_f64).unwrap_or(0.0);
        let look = source_look(loc.pointer("/mapTableData/dungeonType").and_then(Value::as_i64).unwrap_or(0));
        // shortcut: the Enhanced Features row is read as on and no made level is told apart; read the prefs once
        // dfo-app keeps them.
        let none = delve_stands_none(Some(loc), false, false);
        let tier = if loc.get("elite") == Some(&Value::Bool(true)) { "elite" } else { "regular" };
        // shortcut: the encounter table is taken to hold foes, and the layout's fires are not passed (the app
        // stands no hearth row yet); pass both once the dungeon's foes and fires stand in dfo-app.
        let kinds = delve_kinds_for(true);
        let (blocks, doors) = (law_blocks(d), door_points(&d.laid));
        let probe = Probe(c);
        let plan = delve_site_plan(&PlanInput {
            blocks: &blocks,
            probe: &probe,
            doors: &doors,
            fires: &[],
            seed,
            tier,
            kinds: &kinds,
            none,
            anchors: &[],
        });
        let sites: Vec<DelveSite> = (plan.sites.into_iter())
            .map(|s| DelveSite {
                i: s.i as f64,
                kind: s.kind,
                x: s.x,
                y: s.y,
                z: s.z,
                r: s.r,
                tier: s.tier,
                vault: Some(s.vault),
            })
            .collect();
        Delve { tier, ..Delve::of(sites, seed, look) }
    }

    /// The host over sites already planned.
    fn of(sites: Vec<DelveSite>, seed: f64, look: &'static str) -> Delve {
        let hash = delve_plan_hash(&sites) as f64;
        let runs = (sites.into_iter())
            .map(|site| {
                let plates =
                    if matches!(site.kind.as_str(), "litany" | "weighing") { delve_plates(&site).len() } else { 0 };
                Run::new(site, plates)
            })
            .collect();
        Delve {
            runs,
            seed,
            look,
            hash,
            now: 0.0,
            plan_heard: false,
            refused: false,
            served: false,
            asks: Vec::new(),
            tier: "regular",
            plan_said_at: f64::NEG_INFINITY,
        }
    }

    /// delveHost.js frame's DLV3 plan word: said to the room until the room answers that it keeps it, again each
    /// DELVE_PLAN_AGAIN_MS (src/scenes/delve/delveOnline.js), on the clock `now` (ms). None while nothing is owed.
    pub fn plan_word(&mut self, now: f64) -> Option<Value> {
        if self.plan_heard || self.runs.is_empty() || now - self.plan_said_at < DELVE_PLAN_AGAIN_MS {
            return None;
        }
        self.plan_said_at = now;
        let sites: Vec<DelveSite> = self.runs.iter().map(|r| r.site.clone()).collect();
        Some(dfo_scenerules::scenes::delve::delve_plan_wire(&sites, &json!(self.hash as i64), self.tier))
    }

    /// The sites stood.
    #[cfg(test)]
    pub fn sites(&self) -> impl Iterator<Item = &DelveSite> {
        self.runs.iter().map(|r| &r.site)
    }

    /// One frame at the player's feet and the clock `now` (ms): each site's near line first come near (nearSite),
    /// a running ward's defender stepped out told once, and the relic's light failing told once (frameSiteOnline).
    pub fn frame(&mut self, feet: Option<V3>, now: f64) -> Vec<String> {
        self.now = now;
        let Some(feet) = feet else { return Vec::new() };
        let mut out = Vec::new();
        for r in &mut self.runs {
            let s = &r.site;
            let (dx, dz, near) = (feet[0] - s.x, feet[2] - s.z, s.r + DELVE_WARD_PAD_M + DELVE_NEAR_M);
            let is = dx * dx + dz * dz <= near * near && (feet[1] - s.y).abs() <= 3.0;
            if is && !r.said && !r.won {
                r.said = true;
                let k = if s.kind == "wellsprings" {
                    r.num("k").filter(|k| *k != 0.0).unwrap_or_else(|| spring_count(self.seed, s.i))
                } else {
                    r.plates as f64
                };
                out.push(near_line(s, k, self.look));
            }
            // shortcut: the ward is read as its disc and pad alone (seesHeart's ray to the heart needs the collider
            // kept beside the host); keep the collider here once the pieces' buckets hang in it.
            let iw = in_ward(s, feet[0], feet[1], feet[2]);
            let Some(p) = r.num("p").filter(|_| !r.won) else { continue };
            if iw {
                r.in_at = now;
            }
            let running = is_wave_kind(&s.kind) && p != phase("idle") && p != phase("won");
            if running && !iw && now - r.in_at >= DELVE_AWAY_SAY_MS && !r.away {
                r.away = true;
                out.push(delve_line("hold", "away", 0.0, 0.0));
            }
            if iw {
                r.away = false;
            }
            if s.kind == "vigil"
                && p != phase("idle")
                && !r.low_said
                && r.num("lt").is_some_and(|l| l <= VIGIL_LIGHT / 4.0)
            {
                r.low_said = true;
                out.push(delve_line("vigil", "low", 0.0, 0.0));
            }
        }
        out
    }

    /// The room's word (net/wire.js validDelveOut, the relay's `onDelve`): a site's state made its view (`dl`), what
    /// moved it (`ev`), a vault's answer (`v`), the plan asked for again (`pl?`), or a refusal (`no`). Answers the
    /// lines it says.
    pub fn hear(&mut self, w: &Value) -> Vec<String> {
        let mut out = Vec::new();
        let k = w.get("k").and_then(Value::as_str).unwrap_or("");
        if k == "pl?" {
            self.plan_heard = false;
            return out;
        }
        if k == "no" {
            self.refusal(w, &mut out);
            return out;
        }
        if w.get("ph").and_then(Value::as_f64) != Some(self.hash) {
            return out; // another plan's: nothing of it is mine
        }
        let now = self.now;
        let Some(r) = w.get("i").and_then(Value::as_u64).and_then(|i| self.runs.get_mut(i as usize)) else {
            return out;
        };
        match k {
            "dl" => {
                self.served = w.get("bb").and_then(Value::as_f64) == Some(1.0);
                (self.plan_heard, self.refused) = (true, false);
                let p = w.get("p").and_then(Value::as_f64);
                if r.apart.is_some() && r.apart != p {
                    r.apart = None; // the site's state moved: my word may count again
                }
                let was = r.led.is_some();
                match delve_view(&r.site, w, r.led.as_ref(), Some(r.in_at)) {
                    Some((v, in_at)) => (r.led, r.in_at) = (Some(v), in_at),
                    None => r.led = None,
                }
                if !was && r.led.is_some() {
                    (r.away, r.low_said) = (false, false); // a fresh attempt
                }
                r.won = p == Some(phase("won"));
                if !r.won {
                    r.vault = None;
                }
                let rs = w.get("rs").and_then(Value::as_f64).unwrap_or(0.0);
                r.rest = if p == Some(phase("idle")) && rs > 0.0 { now + rs } else { 0.0 };
            }
            "ev" => {
                for e in w.get("ev").and_then(Value::as_array).into_iter().flatten() {
                    out.extend(on_event(r, e, now));
                }
            }
            "v" if w.get("ok").and_then(Value::as_bool) != Some(true) => {
                out.push(delve_line("vault", "notYours", 0.0, 0.0));
            }
            "v" => {
                let receipt = w.get("r").and_then(Value::as_str).unwrap_or("");
                // shortcut: no spoils home stands in dfo-app, so a served share is always asked for (`asks`) and an
                // unserved one (the page's own roll) is not stood: the client rolls nothing.
                match open_vault_share(self.served, receipt, || None) {
                    VaultShare::Ask => self.asks.push((r.site.i as usize, receipt.to_string())),
                    VaultShare::Lay(Some(items)) => r.vault = Some(items),
                    VaultShare::Lay(None) => out.push(delve_line("vault", "notYours", 0.0, 0.0)),
                    VaultShare::Own | VaultShare::Empty => {}
                }
            }
            _ => {}
        }
        out
    }

    /// A refusal: no room for my plan (every site stands down), a site another party holds (said once, until its
    /// state moves), or my own attempt at another (said at most every DELVE_HELD_SAY_MS).
    fn refusal(&mut self, w: &Value, out: &mut Vec<String>) {
        let m = w.get("m").and_then(Value::as_f64);
        if m == Some(NO_PLAN) {
            self.refused = true;
            self.plan_heard = false;
            for r in &mut self.runs {
                r.led = None;
            }
            return;
        }
        let now = self.now;
        let Some(r) = w.get("i").and_then(Value::as_u64).and_then(|i| self.runs.get_mut(i as usize)) else { return };
        if m == Some(NO_PARTY) && r.apart.is_none() {
            r.apart = Some(r.num("p").unwrap_or(phase("idle")));
            out.push(delve_line("room", "others", 0.0, 0.0));
        } else if m == Some(NO_HELD) && now - r.held_at >= DELVE_HELD_SAY_MS {
            r.held_at = now;
            out.push(delve_line("room", "held", 0.0, 0.0));
        }
    }

    /// The plaque's name for an activation key (nameOf): a weight's, or a vault's (sealed, with what opens it).
    pub fn name_of(&self, key: &str) -> Option<(String, Vec<String>)> {
        if delve_key_weight(key).is_some() {
            return Some((delve_line("piece", "weight", 0.0, 0.0), Vec::new()));
        }
        let r = self.runs.get(delve_key_site(key)? as usize)?;
        Some(if r.won {
            (delve_line("vault", "open", 0.0, 0.0), Vec::new())
        } else {
            (delve_line("vault", "sealed", 0.0, 0.0), vec![sealed_line(&r.site.kind)])
        })
    }

    /// Each site's pieces as the passes draw them (delvePieces.js and delveProps.js) within DELVE_DRAW_M of `eye`
    /// (delveHost.js drawPass): its floor marks, its crystals, its flames and its weights, read off the room's ledger
    /// at the clock `now` (ms). The marks go to the world frame's telegraph pass (world/telegraph.rs).
    // shortcut: no crystals' pass, flame or weight model stands in dfo-render; only `marks` are drawn.
    pub fn pieces(&self, eye: V3) -> Vec<Pieces> {
        let s = self.now / 1000.0;
        let near = |r: &&Run| (eye[0] - r.site.x).hypot(eye[2] - r.site.z) <= DELVE_DRAW_M;
        (self.runs.iter())
            .filter(|r| !self.refused || r.won)
            .filter(near)
            .map(|r| {
                let look = r.led.as_ref().map(look_of);
                let clock =
                    CrystalClock { look: self.look, seed: self.seed, s, broke: &r.broke, rose: r.rose, won: r.won };
                Pieces {
                    centre: [r.site.x, r.site.y, r.site.z],
                    floor_r: r.site.r + DELVE_WARD_PAD_M,
                    marks: site_shapes(&r.site, r.led.as_ref(), &[], r.won, !r.won, s, self.seed),
                    crystals: piece_crystals(&r.site, look.as_ref(), &clock),
                    flames: site_flames(&r.site, look.as_ref(), r.won),
                    weights: weight_places(&r.site, look.as_ref()),
                }
            })
            .collect()
    }

    #[allow(dead_code)]
    /// A running wave of each site the room names, as the HUD counts it: (site, wave, of the wave's foes, downed).
    // shortcut: the wave's foes are the game server's (they stand in the encounter pool, hosts::combat::foes); the
    // page machine that stood them (delveHost.js takeFoes) is not ported, so only the count is shown.
    pub fn waves(&self) -> Vec<(usize, f64, f64, f64)> {
        (self.runs.iter().enumerate())
            .filter(|(_, r)| r.num("p") == Some(phase("wave")))
            .map(|(i, r)| (i, r.num("w").unwrap_or(0.0), r.num("wz").unwrap_or(0.0), r.num("kn").unwrap_or(0.0)))
            .collect()
    }

    // shortcut: the loot window opens on the vault once the spoils home answers in dfo-app; drop the allow then.
    #[allow(dead_code)]
    /// A won site's vault, as the home laid my share.
    pub fn vault(&self, i: usize) -> Option<&[Value]> {
        self.runs.get(i).and_then(|r| r.vault.as_deref())
    }

    /// frameSiteOnline's words, at my feet and level `lv`: each site I stand near (or whose piece I carry) says my
    /// word (`k: 'w'`) at once when it changes and every DELVE_WORD_MS, and my acts (kindFrame: the Brazier's flame
    /// taken up or a brazier lit, the Weighing's weight set on a plate) once and again after DELVE_ACT_AGAIN_MS. The
    /// room judges each; the client decides nothing.
    // shortcut: no foes' machine stands here (the wave's foes are the game server's), so `o`, `kw`, `kn`, `wc` and
    // `cf` are 0, as a page whose machine was never named; `hb` is 0 (the Vigil's blows are the game server's rolls).
    // A flame let fall and a weight taken off a plate are taken again at once (delveHost.js byFall, offPlate).
    pub fn words(&mut self, feet: V3, lv: f64) -> Vec<Value> {
        let (now, hash) = (self.now, self.hash);
        let carrying = self.runs.iter().any(carries);
        let mut out = Vec::new();
        for r in &mut self.runs {
            let s = &r.site;
            let (dx, dz, near) = (feet[0] - s.x, feet[2] - s.z, s.r + DELVE_WARD_PAD_M + DELVE_NEAR_M);
            let near = dx * dx + dz * dz <= near * near && (feet[1] - s.y).abs() <= 3.0;
            let iw = in_ward(s, feet[0], feet[1], feet[2]);
            let plates = delve_plates(s);
            let plate = plate_at(&plates, feet);
            let st = if s.kind == "litany" && iw { plate } else { -1 };
            let i = s.i;
            if (near || carries(r)) && r.apart.is_none() {
                let key = format!("{i}|0|0|0|0|0|{st}|0|{}", iw as u8);
                if key != r.word_key || now - r.word_at >= DELVE_WORD_MS {
                    let w = json!({ "k": "w", "h": hash as i64, "i": i, "lv": lv.max(1.0).floor(), "o": 0, "kw": 0,
                        "kn": 0, "wc": 0, "cf": 0, "st": st, "hb": 0, "iw": iw as u8 });
                    out.push(w);
                    (r.word_key, r.word_at) = (key, now);
                }
            }
            let Some(led) = r.led.as_ref().filter(|_| !r.won) else { continue };
            let num = |k: &str| led.get(k).and_then(Value::as_f64);
            let work = num("p") == Some(phase("work"));
            let act = match s.kind.as_str() {
                "brazier" if work => {
                    let fl = num("fl").unwrap_or(FLAME_HEART);
                    let mine_flame = led.get("fc").and_then(Value::as_str) == Some(VIEW_ME);
                    if iw && fl != FLAME_CARRIED && !carrying {
                        let fx = led.get("fx").and_then(|v| serde_json::from_value::<Spot>(v.clone()).ok());
                        let at = if fl == FLAME_LYING { fx.unwrap_or([s.x, s.y, s.z]) } else { [s.x, s.y, s.z] };
                        ((feet[0] - at[0]).hypot(feet[2] - at[2]) <= DELVE_REACH_M).then_some((ACT_TAKE, -1))
                    } else if fl == FLAME_CARRIED && mine_flame {
                        let lit = num("lb").unwrap_or(0.0) as i64;
                        let k = num("k").unwrap_or(0.0);
                        (brazier_spots(s, k).iter().enumerate())
                            .find(|(k, b)| {
                                lit & (1 << k) == 0 && (feet[0] - b[0]).hypot(feet[2] - b[2]) <= DELVE_REACH_M
                            })
                            .map(|(k, _)| (ACT_LIGHT, k as i64))
                    } else {
                        None
                    }
                }
                "weighing" if work => {
                    let wt = led.get("wt").and_then(Value::as_array).cloned().unwrap_or_default();
                    let on = |t: &Value, k: &str| t.get(k).and_then(Value::as_f64);
                    let held = wt.iter().position(|t| {
                        on(t, "s") == Some(WEIGHT_CARRIED) && t.get("by").and_then(Value::as_str) == Some(VIEW_ME)
                    });
                    let free = plate >= 0
                        && !wt.iter().any(|t| on(t, "s") == Some(WEIGHT_PLATE) && on(t, "p") == Some(plate as f64));
                    held.filter(|_| free).map(|j| (ACT_SET, j as i64))
                }
                _ => None,
            };
            if let Some((a, j)) = act {
                let key = format!("{a}|{j}");
                if key != r.act_key || now - r.act_at >= DELVE_ACT_AGAIN_MS {
                    (r.act_key, r.act_at) = (key, now);
                    out.push(json!({ "k": "a", "h": hash as i64, "i": i, "a": a, "j": j }));
                }
            }
        }
        out
    }

    /// The activation ray's targets (delveHost.js targets): each site's vault, and a Weighing's weights where they
    /// lie, each `{ key, aabb, title }` with the plaque's title ([`Delve::name_of`]).
    // shortcut: the chest's box is a metre's about the vault's spot (the chest's mesh is not stood here).
    pub fn targets(&self) -> Vec<Value> {
        let mut out = Vec::new();
        let mut push = |key: String, min: Spot, max: Spot| {
            let title = self.name_of(&key).map(|n| n.0);
            out.push(json!({ "key": key, "aabb": { "min": min, "max": max }, "title": title }));
        };
        for r in &self.runs {
            let s = &r.site;
            if let Some(v) = s.vault {
                push(vault_key(s.i), [v[0] - 0.5, v[1], v[2] - 0.5], [v[0] + 0.5, v[1] + 1.0, v[2] + 0.5]);
            }
            if s.kind != "weighing" || r.won {
                continue;
            }
            let look = r.led.as_ref().map(look_of);
            for (j, at) in weight_places(s, look.as_ref()).into_iter().enumerate() {
                let Some(at) = at else { continue };
                let h = DELVE_WEIGHT_HALF_M;
                push(weight_key(s.i, j), [at[0] - h, at[1], at[2] - h], [at[0] + h, at[1] + 0.5, at[2] + h]);
            }
        }
        out
    }
}

/// One site's pieces for the passes.
#[derive(Clone, Debug, PartialEq)]
pub struct Pieces {
    /// The site's heart in the scene (its marks' frame) and its floor's radius (delvePieces.js siteFloor).
    pub centre: V3,
    pub floor_r: f64,
    pub marks: Vec<Mark>,
    pub crystals: Vec<Crystal>,
    pub flames: Vec<(String, V3)>,
    pub weights: Vec<Option<V3>>,
}

/// src/scenes/delve/delveOnline.js DELVE_WORD_MS and DELVE_ACT_AGAIN_MS: a word said again, an act asked again.
const DELVE_WORD_MS: f64 = 1_000.0;
const DELVE_ACT_AGAIN_MS: f64 = 600.0;
/// src/net/wire.js DELVE_ACTS' indices (take, light, drop, set).
const ACT_TAKE: i64 = 0;
const ACT_LIGHT: i64 = 1;
const ACT_SET: i64 = 3;
/// src/net/delve/delveLaw.js FLAME and WEIGHT: where the Brazier's flame and a Weighing's weight are.
const FLAME_HEART: f64 = 0.0;
const FLAME_CARRIED: f64 = 1.0;
const FLAME_LYING: f64 = 2.0;
const WEIGHT_CARRIED: f64 = 1.0;
const WEIGHT_PLATE: f64 = 2.0;

/// Whether I carry this site's flame or one of its weights (delveHost.js mine(), the view's VIEW_ME).
fn carries(r: &Run) -> bool {
    let Some(led) = &r.led else { return false };
    let me = |v: Option<&Value>| v.and_then(Value::as_str) == Some(VIEW_ME);
    me(led.get("fc")) || led.get("wt").and_then(Value::as_array).is_some_and(|w| w.iter().any(|t| me(t.get("by"))))
}

/// src/net/delve/delveLaw.js plateAt: the plate my feet stand on (within LITANY_STAND_M, 3 m up or down), else -1.
fn plate_at(plates: &[Spot], feet: V3) -> i32 {
    let on = |p: &&Spot| {
        let (dx, dz) = (feet[0] - p[0], feet[2] - p[2]);
        dx * dx + dz * dz <= LITANY_STAND_M * LITANY_STAND_M && (feet[1] - p[1]).abs() <= 3.0
    };
    plates.iter().position(|p| on(&p)).map_or(-1, |j| j as i32)
}

/// src/net/wire.js DELVE_NO: no room for the plan, another party's site, my own attempt at another.
const NO_PLAN: f64 = 0.0;
const NO_PARTY: f64 = 1.0;
const NO_HELD: f64 = 3.0;
/// src/scenes/delve/delveOnline.js DELVE_HELD_SAY_MS.
const DELVE_HELD_SAY_MS: f64 = 30_000.0;

/// A DP phase's number by name.
fn phase(name: &str) -> f64 {
    DP.iter().find(|(n, _)| *n == name).map_or(f64::NAN, |(_, v)| *v)
}

/// The view's fields the looks read (delveView's keys as dfo-hosts' DelveLook).
fn look_of(v: &Value) -> DelveLook {
    let f = |k: &str| v.get(k).and_then(Value::as_f64);
    let v3 = |a: &Value| -> Option<V3> {
        let a = a.as_array().filter(|a| a.len() == 3)?;
        Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?])
    };
    let rows = |k: &str| v.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let n = |w: &Value, k: &str| w.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    DelveLook {
        p: f("p").unwrap_or(f64::NAN),
        k: f("k").unwrap_or(0.0),
        hp: rows("hp").iter().map(|h| h.as_f64().unwrap_or(f64::NAN)).collect(),
        hx: f("hx").unwrap_or(0.0),
        lt: f("lt"),
        lb: f("lb").unwrap_or(0.0) as u32,
        fl: f("fl"),
        fx: v.get("fx").and_then(v3),
        wt: (rows("wt").iter())
            .map(|w| WeightLook { s: n(w, "s"), p: n(w, "p"), x: n(w, "x"), y: n(w, "y"), z: n(w, "z") })
            .collect(),
        ec: f("ec").unwrap_or(0.0),
        sh: f("sh").unwrap_or(0.0),
        order: rows("order").iter().filter_map(Value::as_u64).map(|o| o as usize).collect(),
        next: f("next").unwrap_or(0.0) as usize,
    }
}

/// onEvent: what moved a site, as the room said it, made its lines (the sounds are the audio host's).
fn on_event(r: &mut Run, ev: &Value, now: f64) -> Vec<String> {
    let kind = r.site.kind.clone();
    let n = |k: &str| ev.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let line = |t: &str, k: &str| vec![delve_line(t, k, 0.0, 0.0)];
    match ev.get("k").and_then(Value::as_str).unwrap_or("") {
        "gather" => {
            let t = match kind.as_str() {
                "vigil" | "brazier" | "seals" => kind.as_str(),
                _ => "hold",
            };
            line(t, "gather")
        }
        "wave" => vec![delve_line("hold", "wave", HOLD_WAVES, n("w"))],
        "breath" => line(if kind == "vigil" { "vigil" } else { "hold" }, "breath"),
        "captain" => line("hold", "captain"),
        "spring" => {
            r.broke.clear();
            line("springs", "spring")
        }
        "seals" => {
            r.rose = now / 1000.0;
            r.broke.clear();
            vec![delve_line("seals", "seals", n("n"), 0.0)]
        }
        "broke" => {
            let j = n("j").max(0.0) as usize;
            if r.broke.len() <= j {
                r.broke.resize(j + 1, f64::NAN);
            }
            r.broke[j] = now / 1000.0;
            let left = r.left();
            if left > 0.0 {
                vec![delve_line(if kind == "seals" { "seals" } else { "springs" }, "broke", left, 0.0)]
            } else {
                Vec::new()
            }
        }
        "sink" => line("seals", "sink"),
        "failed" => {
            (r.led, r.wrong) = (None, false);
            let rest = n("rest");
            r.rest = if rest > 0.0 { now + rest } else { 0.0 };
            let b = |k: &str| ev.get(k).is_some_and(|v| !v.is_null() && v != &Value::Bool(false) && v != &json!(0));
            vec![failed_line(&kind, b("dark"), b("springs"), b("outlasted"))]
        }
        "let" => {
            (r.led, r.wrong) = (None, false);
            Vec::new()
        }
        "show" => {
            let said = if r.wrong { Vec::new() } else { line("litany", "show") };
            r.wrong = false;
            said
        }
        "work" => match kind.as_str() {
            "brazier" => vec![delve_line("brazier", "work", n("n"), 0.0)],
            "weighing" => line("weighing", "work"),
            _ => line("litany", "work"),
        },
        "wrong" => {
            r.wrong = true;
            line("litany", "wrong")
        }
        "wake" => line("litany", "wake"),
        "take" => line(if kind == "brazier" { "brazier" } else { "weighing" }, "take"),
        "light" => {
            let left = r.num("k").unwrap_or(0.0) - (r.num("lb").unwrap_or(0.0) as u32).count_ones() as f64;
            if left > 0.0 {
                vec![delve_line("brazier", "light", left, 0.0)]
            } else {
                Vec::new()
            }
        }
        "drop" => line("brazier", "drop"),
        "gutter" => line("brazier", "gutter"),
        "held" => line("weighing", "held"),
        "unheld" => line("weighing", "unheld"),
        "won" => {
            r.won = true;
            vec![won_line(&kind)]
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(kind: &str) -> DelveSite {
        DelveSite { i: 0.0, kind: kind.into(), x: 10.0, y: 0.0, z: 0.0, r: 4.0, tier: "regular".into(), vault: None }
    }

    fn host(kind: &str) -> Delve {
        Delve::of(vec![run(kind)], 7.0, "altar")
    }

    #[test]
    fn a_site_says_its_near_line_once_and_only_within_its_reach() {
        let mut d = host("litany");
        assert!(d.frame(Some([-5.0, 0.0, 0.0]), 0.0).is_empty(), "13 m off a 12 m reach");
        assert!(d.frame(Some([0.0, 5.0, 0.0]), 0.0).is_empty(), "another storey");
        let said = d.frame(Some([0.0, 0.0, 0.0]), 0.0);
        assert_eq!(said.len(), 1);
        assert!(!said[0].is_empty());
        assert!(d.frame(Some([10.0, 0.0, 0.0]), 0.0).is_empty(), "said once");
    }

    #[test]
    fn the_rooms_word_folds_into_the_ledger_and_its_lines() {
        let mut d = host("hold");
        let h = d.hash;
        assert!(d.hear(&json!({ "k": "dl", "ph": h + 1.0, "i": 0, "p": 2 })).is_empty());
        assert!(d.waves().is_empty(), "another plan's word is not mine");
        d.hear(&json!({ "k": "dl", "ph": h, "i": 0, "p": 2, "w": 1, "wz": 4, "kn": 1, "bb": 1 }));
        assert!(d.plan_heard && d.served);
        assert_eq!(d.waves(), vec![(0, 1.0, 4.0, 1.0)]);
        let said = d.hear(&json!({ "k": "ev", "ph": h, "i": 0, "ev": [{ "k": "wave", "w": 2 }, { "k": "captain" }] }));
        assert_eq!(said, vec!["Wave 2 of 3".to_string(), "Their captain comes.".into()]);
        assert_eq!(d.name_of("delve:vault:0").map(|n| n.1.len()), Some(1), "sealed: what opens it is said");
        let won = d.hear(&json!({ "k": "ev", "ph": h, "i": 0, "ev": [{ "k": "won" }] }));
        assert_eq!(won, vec![won_line("hold")]);
        assert_eq!(d.name_of("delve:vault:0"), Some(("Vault".into(), Vec::new())));
        d.hear(&json!({ "k": "v", "ph": h, "i": 0, "ok": true, "r": "rc1" }));
        assert_eq!(d.asks, vec![(0, "rc1".to_string())], "a served share is asked of the home");
        assert_eq!(d.hear(&json!({ "k": "v", "ph": h, "i": 0, "ok": false })).len(), 1);
    }

    #[test]
    fn a_refusal_is_said_once_and_no_plan_stands_every_site_down() {
        let mut d = host("seals");
        let h = d.hash;
        d.hear(&json!({ "k": "dl", "ph": h, "i": 0, "p": 6, "h": [3, 0, 2] }));
        let broke = d.hear(&json!({ "k": "ev", "ph": h, "i": 0, "ev": [{ "k": "broke", "j": 1 }] }));
        assert_eq!(broke, vec!["A seal breaks. 2 left.".to_string()]);
        assert_eq!(d.hear(&json!({ "k": "no", "m": 1, "i": 0 })).len(), 1);
        assert!(d.hear(&json!({ "k": "no", "m": 1, "i": 0 })).is_empty(), "said once while its state stands");
        d.hear(&json!({ "k": "no", "m": 0 }));
        assert!(d.runs[0].led.is_none() && !d.plan_heard);
        assert_eq!(d.pieces([0.0; 3]).len(), 0, "a refused plan draws no pieces");
    }

    #[test]
    fn my_word_and_my_act_go_once_and_again_only_when_due() {
        let mut d = host("brazier");
        let h = d.hash;
        let far = d.words([-20.0, 0.0, 0.0], 5.0);
        assert!(far.is_empty(), "no word from afar");
        d.hear(&json!({ "k": "dl", "ph": h, "i": 0, "p": phase("work"), "fl": 0 }));
        let said = d.words([10.0, 0.0, 0.0], 5.0);
        assert_eq!(said.len(), 2, "{said:?}");
        assert_eq!(
            (said[0]["k"].clone(), said[0]["iw"].clone(), said[0]["lv"].clone()),
            (json!("w"), json!(1), json!(5.0))
        );
        assert_eq!(
            (said[1]["k"].clone(), said[1]["a"].clone(), said[1]["j"].clone()),
            (json!("a"), json!(ACT_TAKE), json!(-1))
        );
        assert!(d.words([10.0, 0.0, 0.0], 5.0).is_empty(), "the same word and act wait their time");
        d.frame(Some([10.0, 0.0, 0.0]), 1_000.0);
        assert_eq!(d.words([10.0, 0.0, 0.0], 5.0).len(), 2, "said again once due");
        assert_eq!(d.targets().len(), 0, "a brazier with no vault offers no target");
    }

    #[test]
    fn a_dungeon_with_no_room_stands_no_site() {
        let d = DungeonData {
            loc: serde_json::json!({ "hasDungeon": true }),
            laid: dfo_scene::dungeon::DungeonLayout {
                blocks: Vec::new(),
                texture_table: [0; 6],
                start_marker: None,
                enter_marker: None,
            },
            markers: Vec::new(),
            map_id: 0,
        };
        assert_eq!(Delve::new(&d, &Collider::new()).sites().count(), 0);
    }

    #[test]
    fn a_bay_dungeon_stands_sites_on_its_floor() {
        let Some(arena2) = dfo_assets::arena2_path() else { return };
        let span = dfo_intent::WORLD_PIXEL_SPAN;
        for (region, location) in [
            ("Daggerfall", "Castle Necromoghan"),
            ("Daggerfall", "Dunore Laboratory"),
            ("Daggerfall", "The Mastersmith Vaults"),
        ] {
            let place = dfo_intent::Place::Dungeon {
                px: span,
                py: span,
                kind: 0,
                region: region.into(),
                location: location.into(),
            };
            let loaded = crate::places::load(&arena2, &place, false).unwrap();
            let d = super::super::site::dungeon_of(&arena2, &place).unwrap();
            assert!(d.markers.iter().any(|m| !m.is_empty()), "{location}: its markers read");
            let c = super::super::collider_of(&loaded.scene);
            let delve = Delve::new(&d, &c);
            for s in delve.sites() {
                let probe = Probe(&c);
                assert!(probe.floor([s.x, s.y, s.z]).is_some(), "{location}: site {} on a floor", s.i);
            }
            assert!(delve.sites().count() > 0, "{location} stands no site");
        }
    }

    #[test]
    fn the_plan_is_said_until_the_room_keeps_it() {
        let mut d = host("altar");
        let w = d.plan_word(0.0).expect("said at once");
        assert_eq!((w["k"].as_str(), w["e"].as_i64(), w["s"].as_array().map(Vec::len)), (Some("pl"), Some(0), Some(1)));
        assert_eq!(w["h"], json!(d.hash as i64));
        assert!(d.plan_word(2_999.0).is_none(), "not again within DELVE_PLAN_AGAIN_MS");
        assert!(d.plan_word(3_000.0).is_some());
        d.plan_heard = true;
        assert!(d.plan_word(9_000.0).is_none(), "the room keeps it");
    }
}
