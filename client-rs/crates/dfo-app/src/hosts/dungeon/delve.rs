//! The dungeon's Delve encounters (src/scenes/delve/delveHost.js `createDelveHost`), as far as the client shows them
//! today: the sites the law stands in this dungeon (dfo-worldrules `delve_site_plan`, over the motor's collider), and
//! each site's near line said once as the player first comes within its reach (`nearSite`), the room's word folded
//! into each site's ledger and its lines (`hear`), the foes' machine while the room names mine (`machine`), the pieces
//! as the passes draw them, the vault's plaque and its share. The room decides every site; this page says its words
//! and acts and counts the foes it stands.

use dfo_events::delve::law::{
    brazier_spots, delve_kill_tag, delve_plan_hash, delve_plates, drift_spots, hold_captain_traits, in_ward,
    is_wave_kind, spring_count, spring_spots, DelveSite, Spot, DELVE_REACH_M, DELVE_WARD_PAD_M, DELVE_WEIGHT_HALF_M,
    DP, DRIFT_EVERY_MS, DRIFT_MAX, HOLD_WAVES, LITANY_STAND_M, SPRING_ALIVE, SPRING_POUR_MS, VIGIL_LIGHT,
    VIGIL_RELIC_H,
};
use dfo_events::delve::words::delve_line;
use dfo_hosts::delve::litany::{plate_looks, Wrong};
use dfo_hosts::delve::props::{piece_crystals, site_flames, source_look, weight_places, Crystal, CrystalClock};
use dfo_hosts::delve::{DelveLook, WeightLook};
use dfo_hosts::events::gate_telegraph::{pool, style, TelegraphShape};
use dfo_hosts::halls::delve_host::{
    delve_key_site, delve_key_weight, failed_line, near_line, sealed_line, vault_key, weight_key, won_line,
    DELVE_AWAY_SAY_MS, DELVE_NEAR_M,
};
use dfo_hosts::halls::delve_pieces::{site_floor, site_shapes, Mark, DELVE_DRAW_M, MARK_SPAN_S};
use dfo_motor::collider::Collider;
use dfo_scenerules::scenes::delve::delve_host::{delve_kinds_for, delve_stands_none, toward};
use dfo_scenerules::scenes::delve::delve_vault_served::{open_vault_share, VaultShare};
use dfo_scenerules::scenes::delve::HOLD_RANK_STEP_M;
use dfo_scenerules::scenes::delve::{delve_view, VIEW_ME};
use dfo_worldrules::delve::{delve_site_plan, dsite, Block, BlockLayout, Floor, Marker, PlanInput, SiteProbe};
use serde_json::{json, Value};

use super::delve_hold::{HoldFoes, HoldHost, Stamp};
use super::site::{door_points, DungeonData};
use crate::hosts::gs::own_foes::{OwnFoes, Ward};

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
    /// A plate was stepped wrong since the order was last shown: which, and when (ms).
    wrong: Option<Wrong>,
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
    /// The machine's foes (a wave kind's and the Brazier's) and the Litany's wakers.
    foes: Option<HoldFoes>,
    wakers: Option<HoldFoes>,
    /// The room names my machine for its foes (`me.fm`), and did last frame.
    me_fm: bool,
    fm: bool,
    /// The room's events for the machine, `true` the wakers', applied on the next frame.
    orders: Vec<(bool, Value)>,
    /// My machine's word (`o`, `kw`, `kn`, `wc`, `cf`) while it is named.
    handed: Option<[f64; 5]>,
    /// The relic's blows this attempt; the room's downed when my machine took the wave over, its wave, and a wave I
    /// took over with none left.
    hb: f64,
    kn_base: f64,
    kn_wave: f64,
    clear_wave: f64,
    /// The pours done at each source, and the last drift (ms).
    poured: Vec<f64>,
    drift_at: f64,
}

impl Run {
    fn new(site: DelveSite, plates: usize) -> Run {
        let foes = (is_wave_kind(&site.kind) || site.kind == "brazier").then(|| HoldFoes::new(site.clone()));
        let wakers = (site.kind == "litany").then(|| HoldFoes::new(site.clone()));
        Run {
            foes,
            wakers,
            me_fm: false,
            fm: false,
            orders: Vec::new(),
            handed: None,
            hb: 0.0,
            kn_base: 0.0,
            kn_wave: 0.0,
            clear_wave: 0.0,
            poured: Vec::new(),
            drift_at: 0.0,
            site,
            plates,
            said: false,
            led: None,
            in_at: f64::NEG_INFINITY,
            won: false,
            rest: 0.0,
            apart: None,
            held_at: f64::NEG_INFINITY,
            wrong: None,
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
    /// The dungeon's type, whose encounter table the foes are picked from.
    dungeon_type: Option<f64>,
    /// The machine's die (the drift's spot, the foes' picks).
    dice: Box<dyn FnMut() -> f64>,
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
        let dungeon_type = loc.pointer("/mapTableData/dungeonType").and_then(Value::as_f64);
        Delve { tier, dungeon_type, ..Delve::of(sites, seed, look) }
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
            dungeon_type: None,
            dice: Box::new(crate::hosts::gs::own_foes::xorshift(seed as u32 | 1)),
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
        // each view's clock runs on between its states, a frame's step at most a second
        let ms = if self.now > 0.0 { (now - self.now).clamp(0.0, 1_000.0) } else { 0.0 };
        for r in self.runs.iter_mut().filter(|r| r.num("p").is_some_and(|p| p != phase("won"))) {
            if let Some(ec) = r.led.as_mut().and_then(|l| l.get_mut("ec")).filter(|e| e.is_number()) {
                *ec = json!(ec.as_f64().unwrap_or(0.0) + ms);
            }
        }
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
                r.me_fm = w
                    .pointer("/me/fm")
                    .is_some_and(|v| v.as_bool() == Some(true) || v.as_f64().is_some_and(|n| n != 0.0));
                let was = r.led.is_some();
                match delve_view(&r.site, w, r.led.as_ref(), Some(r.in_at)) {
                    Some((v, in_at)) => (r.led, r.in_at) = (Some(v), in_at),
                    None => r.led = None,
                }
                if !was && r.led.is_some() {
                    (r.away, r.low_said, r.hb) = (false, false, 0.0); // a fresh attempt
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
                // the online page's share is always the home's to roll: the driver asks it (`asks`), and with no home
                // lays nothing, since this client rolls no vault of its own
                match open_vault_share(true, receipt, || None) {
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
                r.orders.extend([(false, json!({ "k": "failed" })), (true, json!({ "k": "failed" }))]);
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

    /// A share the home answered for site `i` (openVaultShare's `show`): its pieces laid in the vault, or the line
    /// that it is not mine where the home refused it.
    pub fn laid(&mut self, i: usize, items: Option<Vec<Value>>) -> Vec<String> {
        let Some(r) = self.runs.get_mut(i) else { return Vec::new() };
        match items {
            Some(items) => {
                r.vault = Some(items);
                Vec::new()
            }
            None => vec![delve_line("vault", "notYours", 0.0, 0.0)],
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

    /// Each site's pieces as the passes draw them (delvePieces.js and delveProps.js): its floor marks, its crystals,
    /// its flames and its weights, read off the room's ledger at the clock `now` (ms), `feet` mine (a Weighing's
    /// plate lights under me). The telegraph pass, the crystals' pass and the chest's mesh are the renderer's.
    pub fn pieces(&self, feet: Option<V3>) -> Vec<Pieces> {
        let s = self.now / 1000.0;
        (self.runs.iter())
            .filter(|r| !self.refused || r.won)
            .map(|r| {
                let look = r.led.as_ref().map(look_of);
                let clock =
                    CrystalClock { look: self.look, seed: self.seed, s, broke: &r.broke, rose: r.rose, won: r.won };
                let looks = plate_looks_of(r, look.as_ref(), feet, self.now);
                Pieces {
                    site: r.site.clone(),
                    marks: site_shapes(&r.site, r.led.as_ref(), &looks, r.won, !r.won, s, self.seed),
                    crystals: piece_crystals(&r.site, look.as_ref(), &clock),
                    flames: site_flames(&r.site, look.as_ref(), r.won),
                    weights: weight_places(&r.site, look.as_ref()),
                }
            })
            .collect()
    }

    /// frameSiteOnline's machine, a frame: the relic's blows counted (`hit`, by its hunt site), the room's events
    /// handed to each site's foes, my machine taking up the foes the room names it for (the rest of a running wave,
    /// the captain) or letting its own go, the pool read, my machine's word made, and the sources' pours and the rite's
    /// drift stood (kindFrame). `own` is the pool the foes stand in, `lv` my level, `layer` the relay's.
    pub fn machine(&mut self, own: &mut OwnFoes, lv: f64, layer: f64) {
        let (now, hash) = (self.now, self.hash);
        for site in std::mem::take(&mut own.ward_hit) {
            let r = self.runs.iter_mut().find(|r| hunt_site(r.site.i) == site);
            if let Some(r) = r.filter(|r| r.num("p").is_some_and(|p| p != phase("idle"))) {
                r.hb += 1.0;
            }
        }
        let vigils: Vec<f64> = self.runs.iter().filter(|r| r.site.kind == "vigil").map(|r| r.site.i).collect();
        own.wards = self.wards();
        let table = dfo_sysa::encounters::EncounterCtx {
            dungeon_type: self.dungeon_type,
            player_level: Some(lv),
            in_dungeon: true,
            ..Default::default()
        };
        let mut host = PoolHost { own, table, roll: &mut *self.dice, now, hash, layer, vigils: &vigils };
        for r in &mut self.runs {
            for (wakers, ev) in std::mem::take(&mut r.orders) {
                if let Some(m) = if wakers { r.wakers.as_mut() } else { r.foes.as_mut() } {
                    m.on(&mut host, &ev);
                }
            }
            let fm = r.me_fm;
            if fm && !r.fm {
                take_foes(r, &mut host, now);
            } else if !fm && r.fm {
                r.foes.iter_mut().chain(r.wakers.iter_mut()).for_each(|m| m.crumble(&mut host));
            }
            r.fm = fm;
            r.handed = None;
            if !fm {
                continue;
            }
            r.foes.iter_mut().chain(r.wakers.iter_mut()).for_each(|m| m.frame(&mut host));
            r.handed = Some(handed_word(r));
            if r.led.is_some() && !r.won {
                pour_and_drift(r, &mut host, now);
            }
        }
    }

    /// The Vigils' relics as wards their own foes hunt (delveBodies.js makeRelic).
    fn wards(&self) -> Vec<Ward> {
        (self.runs.iter().filter(|r| r.site.kind == "vigil"))
            .map(|r| Ward {
                id: u64::MAX - r.site.i as u64,
                site: hunt_site(r.site.i),
                feet: [r.site.x, r.site.y, r.site.z],
                height: VIGIL_RELIC_H,
            })
            .collect()
    }

    // shortcut: the share's loot window opens as the home answers (online/driver.rs); a press on the won chest
    // (delveHost.js takeLoot's `delve:`) opens it again once the dungeon's presses reach the Delve.
    #[allow(dead_code)]
    /// A won site's vault, as the home laid my share.
    pub fn vault(&self, i: usize) -> Option<&[Value]> {
        self.runs.get(i).and_then(|r| r.vault.as_deref())
    }

    /// frameSiteOnline's words, at my feet and level `lv`: each site I stand near (or whose piece I carry) says my
    /// word (`k: 'w'`) at once when it changes and every DELVE_WORD_MS, and my acts (kindFrame: the Brazier's flame
    /// taken up or a brazier lit, the Weighing's weight set on a plate) once and again after DELVE_ACT_AGAIN_MS. The
    /// room judges each; the client decides nothing.
    // `o`, `kw`, `kn`, `wc` and `cf` are my machine's (`machine`), or `o` alone offering it from the ward; `hb` the
    // relic's blows its foes landed.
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
            let peerless = r.led.as_ref().is_none_or(|l| l.get("fo").and_then(Value::as_str).unwrap_or("").is_empty());
            let offer = if iw && !r.won && peerless { 1.0 } else { 0.0 };
            let [o, kw, kn, wc, cf] = r.handed.unwrap_or([offer, 0.0, 0.0, 0.0, 0.0]);
            let hb = r.hb.min(9999.0);
            if (near || r.fm || carries(r)) && r.apart.is_none() {
                let key = format!("{i}|{o}|{kw}|{kn}|{wc}|{cf}|{st}|{hb}|{}", iw as u8);
                if key != r.word_key || now - r.word_at >= DELVE_WORD_MS {
                    let w = json!({ "k": "w", "h": hash as i64, "i": i, "lv": lv.max(1.0).floor(), "o": o, "kw": kw,
                        "kn": kn, "wc": wc, "cf": cf, "st": st, "hb": hb, "iw": iw as u8 });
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

    /// drawPass's floors: each site within DELVE_DRAW_M of the eye, its marks as the telegraph pass lays them
    /// (delvePieces.js `put`).
    pub fn floors(&self, eye: V3, feet: Option<V3>) -> Vec<crate::world::telegraph::SiteFloor> {
        let near = |s: &DelveSite| (eye[0] - s.x).powi(2) + (eye[2] - s.z).powi(2) <= DELVE_DRAW_M * DELVE_DRAW_M;
        (self.pieces(feet).into_iter().filter(|p| near(&p.site)))
            .map(|p| crate::world::telegraph::SiteFloor {
                centre: [p.site.x, p.site.y, p.site.z],
                r: site_floor(&p.site),
                shapes: p.marks.iter().map(mark_shape).collect(),
            })
            .collect()
    }
}

/// delveVaultServed.js `laid` over the home's roll: the pieces to lay in the vault.
// shortcut: the roll's gold rides as a gold pieces piece of the vault, taken as its other pieces are (the JS pays it at
// once under the spoil's claim, spoilGold); pay it with that claim once the page's gold claims stand in dfo-app.
pub fn vault_pieces(roll: &[Value]) -> Vec<Value> {
    let laid = dfo_scenerules::scenes::delve::delve_vault_served::vault_laid(roll);
    let gold = laid.gold.iter().map(|g| {
        json!({ "group": "Currency", "templateIndex": dfo_items::inventory::GOLD_TEMPLATE, "stackCount": g["gold"] })
    });
    gold.chain(laid.items).collect()
}

/// delvePieces.js `put`: a mark as the telegraph pass's shape, in the weight style from the blow pool.
fn mark_shape(m: &Mark) -> TelegraphShape {
    TelegraphShape {
        kind: m.kind as u8,
        origin: [m.x, m.z],
        yaw: 0.0,
        r: m.r,
        half_arc: 0.0,
        body: 0.0,
        end: [0.0; 2],
        half_w: 0.0,
        r0: m.r0,
        r1: m.r,
        points: Vec::new(),
        n: 0.0,
        t: m.fill,
        flash: 0.0,
        alpha: m.alpha,
        color: m.color,
        edge: m.color,
        run_s: 0.0,
        pool: pool::BLOW,
        court: 0,
        style: style::WEIGHT,
        since: m.since,
        span: MARK_SPAN_S,
        after: -1.0,
    }
}

/// The plates' looks the marks read: the Litany's (delveLitany.js plateLooks, a wrong step flashed) and the
/// Weighing's (weighLooks: a plate lit under my feet in the ward, or under a set weight).
fn plate_looks_of(r: &Run, look: Option<&DelveLook>, feet: Option<V3>, now: f64) -> Vec<u8> {
    match r.site.kind.as_str() {
        "litany" => plate_looks(look, r.plates, r.wrong, Some(now)).into_iter().map(|l| l as u8).collect(),
        "weighing" => {
            let plates = delve_plates(&r.site);
            let held = |j: usize| look.is_some_and(|l| l.wt.iter().any(|t| t.s == WEIGHT_PLATE && t.p == j as f64));
            (0..plates.len())
                .map(|j| {
                    let standing =
                        feet.is_some_and(|f| plate_at(&plates[j..=j], f) == 0 && in_ward(&r.site, f[0], f[1], f[2]));
                    u8::from(look.is_some() && (standing || held(j)))
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// One site's pieces for the passes.
#[derive(Clone, Debug, PartialEq)]
pub struct Pieces {
    pub site: DelveSite,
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
        "wave" => {
            (r.kn_base, r.kn_wave, r.clear_wave) = (0.0, 0.0, 0.0);
            if r.me_fm {
                r.orders.push((false, ev.clone()));
            }
            vec![delve_line("hold", "wave", HOLD_WAVES, n("w"))]
        }
        "breath" => line(if kind == "vigil" { "vigil" } else { "hold" }, "breath"),
        "captain" => {
            if r.me_fm {
                r.orders.push((false, ev.clone()));
            }
            line("hold", "captain")
        }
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
            r.orders.push((false, ev.clone()));
            (r.led, r.wrong) = (None, None);
            let rest = n("rest");
            r.rest = if rest > 0.0 { now + rest } else { 0.0 };
            let b = |k: &str| ev.get(k).is_some_and(|v| !v.is_null() && v != &Value::Bool(false) && v != &json!(0));
            vec![failed_line(&kind, b("dark"), b("springs"), b("outlasted"))]
        }
        "let" => {
            r.orders.extend([(false, json!({ "k": "failed" })), (true, json!({ "k": "failed" }))]);
            (r.led, r.wrong) = (None, None);
            Vec::new()
        }
        "show" => {
            let said = if r.wrong.is_some() { Vec::new() } else { line("litany", "show") };
            r.wrong = None;
            said
        }
        "work" => match kind.as_str() {
            "brazier" => vec![delve_line("brazier", "work", n("n"), 0.0)],
            "weighing" => line("weighing", "work"),
            _ => line("litany", "work"),
        },
        "wrong" => {
            r.wrong = Some(Wrong { j: n("j") as i64, at: now });
            line("litany", "wrong")
        }
        "wake" => {
            if r.me_fm {
                let w = r.num("shows").unwrap_or(0.0) + 1.0;
                r.orders.push((true, json!({ "k": "wave", "w": w, "wz": n("n") })));
            }
            line("litany", "wake")
        }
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
            r.orders.extend([(false, ev.clone()), (true, json!({ "k": "failed" }))]);
            r.won = true;
            vec![won_line(&kind)]
        }
        _ => Vec::new(),
    }
}

/// delveBodies.js delveHuntSite: the Vigil's relic's site, its foes' mark.
fn hunt_site(i: f64) -> String {
    format!("delve:{}", dfo_events::js::num_str(i))
}

/// takeFoes: my machine named for a site's foes mid-attempt: the rest of its running wave stood (the room counted
/// the others' downed), or its captain; the pours and the drift go on from now. A wave with no rest is clear.
fn take_foes(r: &mut Run, host: &mut dyn HoldHost, now: f64) {
    r.poured.clear();
    r.drift_at = now;
    (r.kn_base, r.kn_wave, r.clear_wave) = (0.0, 0.0, 0.0);
    let (p, w, wz, kn) =
        (r.num("p"), r.num("w").unwrap_or(0.0), r.num("wz").unwrap_or(0.0), r.num("kn").unwrap_or(0.0));
    let (Some(p), Some(foes)) = (p.filter(|_| r.led.is_some()), r.foes.as_mut()) else { return };
    if p == phase("wave") {
        let rest = (wz - kn).max(0.0);
        (r.kn_base, r.kn_wave) = (kn, w);
        if rest > 0.0 {
            foes.on(host, &json!({ "k": "wave", "w": w, "wz": rest }));
        } else {
            r.clear_wave = w;
        }
    } else if p == phase("captain") {
        foes.on(host, &json!({ "k": "captain", "traits": hold_captain_traits(&r.site.tier) }));
    }
}

/// handedWord: my machine's word, its own count on from the room's when it took the wave over mid-way. A site with
/// no foes host still offers its machine (`o` 1).
fn handed_word(r: &Run) -> [f64; 5] {
    let Some(foes) = &r.foes else { return [1.0, 0.0, 0.0, 0.0, 0.0] };
    let mut w = foes.word();
    let (p, lw, wz) = (r.num("p"), r.num("w").unwrap_or(f64::NAN), r.num("wz").unwrap_or(0.0));
    if p != Some(phase("wave")) || lw != r.kn_wave {
        return w;
    }
    if r.clear_wave == lw {
        return [w[0], lw, wz, lw, w[4]];
    }
    if w[1] == lw {
        w[2] = wz.min(w[2] + r.kn_base);
    }
    w
}

/// kindFrame's foes: a Wellsprings' sources pour one foe each SPRING_POUR_MS while few of theirs stand, and a rite's
/// foes drift in every DRIFT_EVERY_MS while few drift.
fn pour_and_drift(r: &mut Run, host: &mut PoolHost, now: f64) {
    let Some(led) = r.led.as_ref() else { return };
    let num = |k: &str| led.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let p = led.get("p").and_then(Value::as_f64);
    let Some(foes) = r.foes.as_mut() else { return };
    if r.site.kind == "wellsprings" && p == Some(phase("spring")) {
        let due = ((num("ec") - num("ss")) / SPRING_POUR_MS).floor() + 1.0;
        let hp = |j: usize| led.get("hp").and_then(|h| h.get(j)).and_then(Value::as_f64).unwrap_or(0.0);
        for (j, at) in spring_spots(&r.site, num("k")).into_iter().enumerate() {
            if !(hp(j) > 0.0) || r.poured.get(j).copied().unwrap_or(0.0) >= due {
                continue;
            }
            if r.poured.len() <= j {
                r.poured.resize(j + 1, 0.0);
            }
            r.poured[j] = due;
            if foes.source_live(j) < SPRING_ALIVE {
                foes.pour(host, j, toward((r.site.x, r.site.z), at, HOLD_RANK_STEP_M));
            }
        }
    } else if r.site.kind == "brazier" && p == Some(phase("work")) {
        if now - r.drift_at >= DRIFT_EVERY_MS && foes.drift_live() < DRIFT_MAX && host.pick() >= 0 {
            r.drift_at = now;
            let spots = drift_spots(&r.site);
            let k = ((host.roll)() * spots.len() as f64).floor() as usize;
            if let Some(at) = spots.get(k.min(spots.len().saturating_sub(1))) {
                foes.drift(host, *at);
            }
        }
    }
}

/// The pool the Delve's foes stand in: the page's own foes, each tagged for the site's room (its kill told by the game
/// server, delveKills.js) and a Vigil's marked to hunt its relic.
struct PoolHost<'a> {
    own: &'a mut OwnFoes,
    /// chooseRandomEnemy's place: the dungeon's table at my level.
    table: dfo_sysa::encounters::EncounterCtx,
    roll: &'a mut dyn FnMut() -> f64,
    now: f64,
    hash: f64,
    layer: f64,
    vigils: &'a [f64],
}

impl HoldHost for PoolHost<'_> {
    fn pick(&mut self) -> i64 {
        dfo_sysa::encounters::choose_random_enemy(&self.table, &mut *self.roll)
    }

    // shortcut: a Delve foe stands as the own pool stands any (hostile, no elite mark, the dungeon's table's mobile);
    // the encounter's own grant kind (spawnLooseFoe's `delve`) rides its kill tag alone.
    fn spawn(&mut self, mobile: i64, at: V3, yaw: f64, s: &Stamp) -> Option<u64> {
        let mobile = u16::try_from(mobile).ok()?;
        let opts = dfo_rulesd::ai::enemy_motor::EnemyOpts { is_hostile: true, ..Default::default() };
        let n = self.own.stand(mobile, at, yaw, opts);
        let f = self.own.foes.iter_mut().find(|f| f.n == n)?;
        let tag = delve_kill_tag(self.hash, s.i, if s.cap { 0.0 } else { s.w }, self.layer);
        f.event.insert("ek".into(), json!(tag));
        if s.cap {
            f.event.insert("er".into(), json!(1));
        }
        if self.vigils.contains(&s.i) {
            f.star_site = Some(hunt_site(s.i));
        }
        Some(n)
    }

    fn remove(&mut self, n: u64) {
        self.own.foes.retain(|f| f.n != n);
    }

    /// A foe the pool no longer holds fell: the pool lets its fallen go as they fall (OwnFoes::step).
    fn state(&self, n: u64) -> Option<bool> {
        Some(self.own.foes.iter().find(|f| f.n == n).is_none_or(|f| f.dead))
    }

    fn now(&self) -> f64 {
        self.now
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
        assert!(d.runs[0].led.is_none(), "another plan's word is not mine");
        d.hear(&json!({ "k": "dl", "ph": h, "i": 0, "p": 2, "w": 1, "wz": 4, "kn": 1, "bb": 1 }));
        assert!(d.plan_heard && d.served);
        assert_eq!((d.runs[0].num("w"), d.runs[0].num("wz"), d.runs[0].num("kn")), (Some(1.0), Some(4.0), Some(1.0)));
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
        assert_eq!(d.pieces(None).len(), 0, "a refused plan draws no pieces");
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
    fn my_machine_takes_the_wave_over_and_counts_it_for_the_room() {
        let mut d = host("hold");
        d.dungeon_type = Some(0.0);
        let (h, mut own) = (d.hash, OwnFoes::default());
        let feet = [10.0, 0.0, 0.0];
        d.hear(&json!({ "k": "dl", "ph": h, "i": 0, "p": phase("wave"), "w": 1, "wz": 4, "kn": 1 }));
        d.machine(&mut own, 5.0, 0.0);
        assert!(own.foes.is_empty(), "the room names another machine");
        let w = d.words(feet, 5.0);
        assert_eq!((w[0]["o"].as_f64(), w[0]["kw"].as_f64()), (Some(1.0), Some(0.0)), "my ward offers my machine");
        d.hear(&json!({ "k": "dl", "ph": h, "i": 0, "p": phase("wave"), "w": 1, "wz": 4, "kn": 1, "me": { "fm": 1 } }));
        d.machine(&mut own, 5.0, 0.0);
        assert_eq!(own.foes.len(), 3, "the wave's rest stands");
        assert!(own.foes.iter().all(|f| f.event["ek"].as_str().is_some_and(|t| t.starts_with("dv."))));
        d.frame(Some(feet), 1_000.0);
        let w = d.words(feet, 5.0);
        let n = |k: &str| w[0][k].as_f64().unwrap();
        assert_eq!((n("o"), n("kw"), n("kn"), n("wc")), (1.0, 1.0, 1.0, 0.0));
        own.foes.clear(); // the three fell
        d.machine(&mut own, 5.0, 0.0);
        d.frame(Some(feet), 2_000.0);
        let w = d.words(feet, 5.0);
        let n = |k: &str| w[0][k].as_f64().unwrap();
        assert_eq!((n("kw"), n("kn"), n("wc")), (1.0, 4.0, 1.0), "the room's one and my three: the wave is clear");
        d.hear(&json!({ "k": "dl", "ph": h, "i": 0, "p": phase("wave"), "w": 2, "wz": 4, "kn": 0 }));
        d.hear(&json!({ "k": "ev", "ph": h, "i": 0, "ev": [{ "k": "wave", "w": 2, "wz": 4 }] }));
        d.machine(&mut own, 5.0, 0.0);
        assert!(own.foes.is_empty(), "my machine let go: its wave goes to another");
    }

    #[test]
    fn a_vigils_relic_is_hunted_and_its_blows_said() {
        let mut d = host("vigil");
        let mut own = OwnFoes::default();
        d.hear(&json!({ "k": "dl", "ph": d.hash, "i": 0, "p": phase("wave"), "w": 1, "wz": 1, "kn": 0, "me": { "fm": 1 } }));
        own.ward_hit = vec!["delve:0".into(), "delve:9".into()];
        d.machine(&mut own, 5.0, 0.0);
        assert_eq!(own.wards.len(), 1);
        assert_eq!(own.wards[0].site, "delve:0");
        let w = d.words([10.0, 0.0, 0.0], 5.0);
        assert_eq!(w[0]["hb"].as_f64(), Some(1.0), "one blow on my relic");
    }

    #[test]
    fn the_homes_share_is_laid_in_the_vault() {
        let mut d = host("hold");
        let roll = vec![json!({ "kind": "gold", "gold": 40 }), json!({ "kind": "item", "item": { "id": 7 } })];
        let pieces = vault_pieces(&roll);
        assert_eq!(pieces[0]["stackCount"], json!(40));
        assert_eq!(pieces[1], json!({ "id": 7 }));
        assert!(d.laid(0, Some(pieces)).is_empty());
        assert_eq!(d.vault(0).map(<[Value]>::len), Some(2));
        assert_eq!(d.laid(0, None).len(), 1, "a refused share is said not mine");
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
