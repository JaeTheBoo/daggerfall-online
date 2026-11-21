//! The party's and the season's hosts:
//!
//! - the party ping (src/scenes/partyPingHost.js): a look's point said to the party, a mate's heard, the route to it;
//!   the host's state and geometry are dfo-ui-social's (`party_ping::PartyPing`), the world it reads this module's;
//! - the search party (src/scenes/searchPartyHost.js): the stones my party searched, heard from the cell, and mine owed
//!   to it, said once a second;
//! - the spawn grants (src/scenes/grantHost.js): the owner's clock (renew near expiry, carry cell to cell, drop the
//!   expired, the tally every ten minutes) and a turn's stands of one kind asked as one mint;
//! - the season in the world (src/scenes/seasonHost.js): each Brass Fissure built or let go by distance, its camp's
//!   stand asked, the tremor's line and kick;
//! - the season book (src/scenes/seasonBookHost.js): the laurel's boards asked while its window is open (dfo-ui-enhanced
//!   `menu::season_reads`);
//! - the seat's halls (src/scenes/seatHallHost.js): a palace's Charter Room, a crown's throne room, the guild's castle.

use std::collections::BTreeMap;

use dfo_intent::{Place, WorldView};
use dfo_motor::collider::Collider;
use dfo_net::account::account_refusal_text;
use dfo_net::grant_law::{
    grant_pixel_read_back, grant_refusal, relay_supports_grant_world, verify_grant, wire_grant, GrantAt,
    GRANT_RENEW_LEAD_MS, GRANT_RENEW_MAX, GRANT_SKEW_MS, GRANT_TALLY_MS,
};
use dfo_render::Camera;
use dfo_rulesf::systems::searchables::{search_key, SearchLedger, SEARCH_COOLDOWN_MINUTES};
use dfo_rulesg::maul_claim::{maul_claim_of_proof, maul_says_taken, MaulAnswer, MaulClaim, MaulStep};
use dfo_seats::seat_law::{seat_banner_of, seat_hall_of};
use dfo_society::automap::Aabb;
use dfo_society::guild_law::guild_may;
use dfo_society::guild_words::English;
use dfo_society::party_ping::{ping_place, PingPlace, RayCollider, RayHit};
use dfo_terrain::stream::{map_pixel_to_world_coords, SCENE_MAP_RATIO};
use dfo_trades::pass::host::{camp_reach, presence, CampReach, Presence, TremorBeat};
use dfo_trades::pass::words::{colossus_falls, colossus_maul};
use dfo_trades::pass::world::Fissure;
use dfo_ui_enhanced::menu::season_reads::{SeasonReads, SeasonSource};
use dfo_ui_social::party_ping::{knee_clear, PartyPing, Pg, PingDraw, PingSubject, PingWorld};
use dfo_wire::gs::grant::GRANT_KINDS;
use serde_json::{json, Value};

use super::{ask, Out};

/// src/scenes/searchPartyHost.js: the owed rows' pace, their keep and bounds.
pub const GRAVE_SAY_MS: f64 = 1000.0;
pub const GRAVE_OWED_KEEP_MS: f64 = 10.0 * 60.0 * 1000.0;
pub const GRAVE_OWED_MAX: usize = 32;
pub const GRAVE_BOOK_MAX: usize = 256;

/// What the party and season hosts read each frame.
#[derive(Clone, Debug, Default)]
pub struct SocialFeed {
    /// The page's mode and its room identity, the world pixel, my feet.
    pub mode: Option<String>,
    pub room_id: Option<Value>,
    pub pixel: Option<(f64, f64)>,
    pub feet: Option<[f64; 3]>,
    /// My account and name, and my party's accounts with their names.
    pub acct: Option<String>,
    pub name: String,
    pub party: Vec<(String, String)>,
    /// The ping key this frame, and the HUD hiding the world (a window up).
    pub ping_pressed: bool,
    pub blocked: bool,
    /// The ping's clock (`social.now()`: the wall, the hub's offset added), which a ping's stamp is read on; the page
    /// clock where none is fed.
    pub ping_now: Option<f64>,
    /// Party mates' pings heard (account, pose field).
    pub pings: Vec<(String, Pg)>,
    /// The cell's grave rows heard (`gr`): [px, py, n, minute, acct, name].
    pub graves: Vec<Value>,
    /// The world's minute (the shared clock) and whether the cell takes grave rows.
    pub minute: f64,
    pub grave_ok: bool,
    /// The cell's grant law is on, its room, and the grants the relay signed for my asks (answered).
    pub grant_room: Option<String>,
    pub grants_signed: Vec<Value>,
    /// The relay's version word (`worldNNN`): whether it reads a grant's pixel back past the Bay.
    pub relay: Option<String>,
    /// The season's fissures where I stand, and whether I stand in the world.
    pub fissures: Vec<Fissure>,
    /// The relay's proofs that the game server saw me strike a fallen Colossus (`attachMaulHearer`), and whether I
    /// play online.
    pub maul_proofs: Vec<Value>,
    pub online: bool,
    /// The pixel whose corner is the scene's origin (outdoors: the wire's world metres are taken from it).
    pub origin: Option<(i32, i32)>,
    /// The season book's window is open (`opening` its first frame).
    pub book_open: bool,
    pub book_opening: bool,
    pub season: i64,
    /// The seats where I stand: the seat by its map id, and my guild (`{ id, rank, powers, castles }`).
    pub seat: Option<Value>,
    pub guild: Option<Value>,
    /// The other players drawn here: name and feet in the scene.
    pub peers: Vec<(String, [f64; 3])>,
    /// hosts3-peers2: the place's live foes (their kind and feet) and the street's walkers (name and feet), which a
    /// ping's look can name.
    pub foes: Vec<(i64, [f64; 3])>,
    pub persons: Vec<(Option<String>, [f64; 3])>,
    /// The room's action doors (activationTargets over the interior's or the dungeon's objects), by their boxes.
    pub act_doors: Vec<Aabb>,
}

/// activate.js `activationTargets`' action doors where I stand: a building's (its door boxes) or a dungeon's (its
/// action graph's live doors, each box walked from its mesh, `objectAabb`).
// shortcut: a searchable (a chest, a crate) is not among them (the client's room objects carry no model id); upgrade
// when the interior's and the dungeon's objects keep theirs.
pub fn act_doors_here(
    place: Option<&Place>,
    interior: &[(crate::hosts::interior::doors::ActionDoor, bool)],
    dungeon: Option<&dfo_rulesq::action_graph::ActionGraph>,
) -> Vec<Aabb> {
    use dfo_rulesq::action_graph::Kind;
    match place {
        Some(Place::Interior { .. }) => interior
            .iter()
            .map(|d| {
                let (min, max) = dfo_actors::player::doors::door_world_aabb(&d.0.door);
                Aabb { min, max }
            })
            .collect(),
        Some(Place::Dungeon { .. }) => dungeon
            .map_or(&[][..], |g| &g.objects[..])
            .iter()
            .filter(|o| o.kind == Kind::Door && !o.special)
            .filter_map(|o| {
                let (m, p) = (&o.matrix, &o.mesh.as_ref()?.positions);
                let mut b = Aabb { min: [f64::INFINITY; 3], max: [f64::NEG_INFINITY; 3] };
                for v in p.chunks_exact(3) {
                    for r in 0..3 {
                        let w = f64::from(m[r]) * v[0] + f64::from(m[4 + r]) * v[1] + f64::from(m[8 + r]) * v[2]
                            + f64::from(m[12 + r]);
                        (b.min[r], b.max[r]) = (b.min[r].min(w), b.max[r].max(w));
                    }
                }
                b.min[0].is_finite().then_some(b)
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// activate.js `pickActivatableHit` over the action doors: the nearest box the look meets with no wall before it.
fn act_door_hit(eye: [f64; 3], dir: [f64; 3], doors: &[Aabb], wall: &dyn Fn([f64; 3], [f64; 3], f64) -> f64) -> Option<f64> {
    // the door's own face may stand in the collider: a wall counts only well before the box
    const SLACK: f64 = 0.25;
    doors
        .iter()
        .filter_map(|b| dfo_society::automap_pick::ray_aabb(eye, dir, b))
        .filter(|&t| wall(eye, dir, t) >= t - SLACK)
        .min_by(f64::total_cmp)
}

/// world.js's crowd picks for a ping: the street's walkers through townTalk.js `nearestPerson`, the peers through
/// `pickPeerInFront`, both on `rayPersonDistance`.
struct PeerPicks<'a>(&'a [(String, [f64; 3])], &'a [(Option<String>, [f64; 3])]);

impl dfo_society::party_ping_caption::CaptionPicks for PeerPicks<'_> {
    fn nearest_person(&mut self, eye: [f64; 3], dir: [f64; 3]) -> Option<(f64, Option<String>)> {
        let feet: Vec<[f64; 3]> = self.1.iter().map(|p| p.1).collect();
        let (i, d) = dfo_rulesg::road_strike::nearest_person(eye, dir, &feet)?;
        Some((d, self.1[i].0.clone()))
    }
    fn peer_in_front(&mut self, eye: [f64; 3], dir: [f64; 3], reach: f64) -> Option<(f64, Option<String>)> {
        let mut best: Option<(f64, &String)> = None;
        for (name, feet) in self.0 {
            let d = dfo_rulesg::road_strike::ray_person_distance(eye, dir, *feet);
            if d < best.map_or(f64::INFINITY, |b| b.0) {
                best = Some((d, name));
            }
        }
        best.filter(|b| b.0 <= reach).map(|(d, n)| (d, Some(n.clone())))
    }
}

/// The place's collider as the ping asks it (the motor's, over the place's meshes).
struct PlaceRay<'a>(&'a Collider);

impl RayCollider for PlaceRay<'_> {
    fn raycast_hit(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<RayHit> {
        let h = self.0.raycast_hit(o, d, max, false);
        h.dist.is_finite().then(|| RayHit {
            dist: h.dist,
            key: h.bucket.map(|b| self.0.key(b).to_owned()),
            normal: self.0.hit_normal(&h, d),
        })
    }
    fn raycast(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> f64 {
        self.0.raycast(o, d, max, false)
    }
}

/// The ping's world, read from the feed, the camera, the place's collider and its ground.
struct PingHere<'a> {
    feed: &'a SocialFeed,
    cam: &'a Camera,
    col: Option<PlaceRay<'a>>,
    ground: Option<&'a crate::places::Loaded>,
}

impl PingWorld for PingHere<'_> {
    fn place(&self) -> Option<PingPlace> {
        ping_place(self.feed.mode.as_deref(), self.feed.room_id.as_ref(), self.feed.pixel)
    }
    fn feet(&self) -> Option<[f64; 3]> {
        self.feed.feet
    }
    /// world.js `worldOf`: outdoors the scene point in the wire's world metres, the scene's origin pixel added back
    /// (the native scene's own floating origin, as online.rs `camp_to_scene` takes it away).
    fn to_wire(&self, p: [f64; 3], space: &str) -> [f64; 3] {
        match self.feed.origin.filter(|_| space == "world") {
            Some((x, y)) => {
                let (cx, cz) = map_pixel_to_world_coords(x, y);
                [p[0] * SCENE_MAP_RATIO + cx, p[1], p[2] * SCENE_MAP_RATIO + cz]
            }
            None => p,
        }
    }
    fn scene_of(&self, w: [f64; 3], space: &str) -> Option<[f64; 3]> {
        match self.feed.origin.filter(|_| space == "world") {
            Some((x, y)) => {
                let (cx, cz) = map_pixel_to_world_coords(x, y);
                Some([(w[0] - cx) / SCENE_MAP_RATIO, w[1], (w[2] - cz) / SCENE_MAP_RATIO])
            }
            None => Some(w),
        }
    }
    fn collider(&mut self) -> Option<&mut dyn RayCollider> {
        self.col.as_mut().map(|c| c as &mut dyn RayCollider)
    }
    fn surface_hit(&mut self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<RayHit> {
        self.col.as_mut()?.raycast_hit(o, d, max)
    }
    fn ground(&self, x: f64, z: f64) -> Option<f64> {
        match self.ground.and_then(|l| l.ground.as_ref()) {
            Some(g) => g.height_at(x, z),
            None => self.feed.feet.map(|f| f[1]),
        }
    }
    fn clear(&self, a: &[f64; 3], b: &[f64; 3]) -> bool {
        let mut c = self.col.as_ref().map(|c| PlaceRay(c.0));
        knee_clear(c.as_mut().map(|c| c as &mut dyn RayCollider), a, b)
    }
    fn nav_route(&mut self, _place: &str, _from: [f64; 3], _to: [f64; 3]) -> Option<Option<Vec<[f64; 3]>>> {
        Some(None)
    }
    /// world.js's `pingSubject`: the foe under the look (pickFoeHit), the crowd's walker and peer.
    // shortcut: a foe's own proper name and its elite mark are not fed (the client's foes carry neither).
    fn subject(&mut self, eye: [f64; 3], dir: [f64; 3], reach: f64) -> Option<PingSubject> {
        use dfo_society::party_ping_caption::{ping_crowd, ping_subject, ActHit, FoeHit, ObjectHit};
        let has = self.col.is_some();
        let wall = self.col.as_ref().map(|c| PlaceRay(c.0));
        let foe = pick_foe_hit(eye, dir, &self.feed.foes, reach, &|o, d, m| {
            wall.as_ref().map_or(f64::INFINITY, |w| w.0.raycast(o, d, m, false))
        });
        let foe = foe.map(|(t, d)| FoeHit {
            proper: None,
            display: dfo_tail::revenant::kinds::enemy_display_name(t).unwrap_or("").to_owned(),
            elite: false,
            distance: d,
        });
        let act = act_door_hit(eye, dir, &self.feed.act_doors, &|o, d, m| {
            wall.as_ref().map_or(f64::INFINITY, |w| w.0.raycast(o, d, m, false))
        });
        let act = act.map(|distance| {
            ActHit::Object(ObjectHit { door: true, searchable: false, kind_name: None, lock: None, distance })
        });
        let col = self.col.as_mut().map(|c| c as &mut dyn RayCollider);
        let crowd = ping_crowd(eye, dir, reach, &mut PeerPicks(&self.feed.peers, &self.feed.persons), col);
        ping_subject(has, foe.as_ref(), act.as_ref(), &crowd).map(|s| PingSubject {
            name: s.name,
            elite: s.elite,
            dist: s.dist,
        })
    }
    fn buildings(&self) -> Vec<Aabb> {
        Vec::new()
    }
    fn project(&self, p: [f64; 3]) -> Option<(f64, f64, bool)> {
        super::project(self.cam, p).map(|s| (s[0], s[1], true))
    }
    fn author(&self) -> String {
        self.feed.name.clone()
    }
    fn mate_name(&self, acct: &str) -> String {
        self.feed.party.iter().find(|(a, _)| a == acct).map_or_else(String::new, |(_, n)| n.clone())
    }
}

/// src/scenes/grantOwed.js: how long one owed ask waits for its answer, and how many are asked while none comes.
pub const GRANT_OWED_WAIT_MS: f64 = 5_000.0;
pub const GRANT_OWED_TRIES: u32 = 3;

/// What an owed member's mint answered (`mint(kind)`'s promise): a member, a refusal, or nothing at all.
#[derive(Clone, Debug, PartialEq)]
pub enum OwedAnswer {
    Member(Value),
    Refused,
    None,
}

/// One owed ask in flight: its foe, kind, tries left, whether the foe is marked, when it was asked.
#[derive(Clone, Debug, PartialEq)]
struct OwedAsk {
    foe: String,
    kind: String,
    left: u32,
    marked: bool,
    at: f64,
}

/// src/scenes/grantOwed.js `createGrantOwed`: a foe whose spawn grant is owed is asked one member again, alone, until it
/// has one or dies. A marked foe's grant stays due meanwhile, so its page asks the game server for none of it.
#[derive(Clone, Debug, Default)]
pub struct GrantOwed {
    due: BTreeMap<String, u32>,
    asks: Vec<OwedAsk>,
}

impl GrantOwed {
    /// `owe(f)`.
    pub fn owe(&mut self, foe: &str) {
        *self.due.entry(foe.to_owned()).or_default() += 1;
    }
    /// `paid(f)`.
    pub fn paid(&mut self, foe: &str) {
        match self.due.get_mut(foe) {
            Some(n) if *n > 1 => *n -= 1,
            _ => {
                self.due.remove(foe);
            }
        }
    }
    /// `f._grantDue`: the foe's grant is owed.
    pub fn due(&self, foe: &str) -> bool {
        self.due.contains_key(foe)
    }
    /// Every foe whose grant is owed (`owner|id`, the pool's own naming), for the led host's stand (gsLedHost.js:208).
    /// Its JS source, f._grantDue, is set only by grantOwed.js:27 `owe`, through grantHost.js:272 `owed` and :279
    /// `member` (a stand this page made whose member did not come) and grantHost.js:484-487 `adopted` (a foe taken
    /// over from a player who left). This page stands no foes of its own and adopts none (the FoePool holds only
    /// other players' foes), so nothing calls `ask` here and the list stays empty. That is the JS behaviour for such a
    /// page, not a gap.
    pub fn due_keys(&self) -> Vec<String> {
        self.due.keys().cloned().collect()
    }
    /// `ask(f, kind)`: `held` the foe already holds a grant, `marked` it stands with a mark only a grant gives
    /// (`markedFoe`), `live` the grant law is on for this page.
    #[allow(clippy::too_many_arguments)]
    pub fn ask(&mut self, now: f64, foe: &str, kind: &str, held: bool, marked: bool, live: bool, out: &mut Out) {
        if held || kind.is_empty() || !live {
            return;
        }
        if marked {
            self.owe(foe);
        }
        let a = OwedAsk { foe: foe.to_owned(), kind: kind.to_owned(), left: GRANT_OWED_TRIES, marked, at: now };
        out.intents.push(ask("grant", "mint", vec![a.kind.clone(), "1".into(), a.foe.clone()]));
        self.asks.push(a);
    }
    /// The mint for `foe` answered: a member laid on the foe while it lives and has none (returned for the pool to
    /// stand), no answer asked again while tries are left; the foe's debt paid once the asking ends.
    pub fn answered(
        &mut self,
        now: f64,
        foe: &str,
        answer: OwedAnswer,
        alive: bool,
        live: bool,
        out: &mut Out,
    ) -> Option<Value> {
        let i = self.asks.iter().position(|a| a.foe == foe)?;
        let mut a = self.asks.remove(i);
        let stood = match answer {
            OwedAnswer::Member(m) if alive => Some(m),
            OwedAnswer::None if a.left > 1 && alive && live => {
                a.left -= 1;
                a.at = now;
                out.intents.push(ask("grant", "mint", vec![a.kind.clone(), "1".into(), a.foe.clone()]));
                self.asks.push(a);
                return None;
            }
            _ => None,
        };
        if a.marked {
            self.paid(foe);
        }
        stood
    }
    /// An ask unanswered past GRANT_OWED_WAIT_MS is an answer of nothing (the mint's own wait).
    pub fn frame(&mut self, now: f64, live: bool, out: &mut Out) {
        let late: Vec<String> =
            self.asks.iter().filter(|a| now - a.at >= GRANT_OWED_WAIT_MS).map(|a| a.foe.clone()).collect();
        for f in late {
            self.answered(now, &f, OwedAnswer::None, true, live, out);
        }
    }
}

/// A grant this page holds members of: its id, room, expiry, the signed grant whole; dead once expired or refused.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldGrant {
    pub g: String,
    pub q: String,
    pub x: f64,
    pub raw: Value,
    pub members: u32,
    pub dead: bool,
}

pub struct SocialHosts {
    pub ping: PartyPing,
    pub ping_draw: PingDraw,
    /// The searches the ping's sound and the stones' book.
    pub graves: SearchLedger,
    book: BTreeMap<String, Value>,
    owed: Vec<(String, Value, f64)>,
    said_at: f64,
    pub grants: Vec<HeldGrant>,
    grant_queue: BTreeMap<String, u32>,
    grant_room: Option<String>,
    carry_to: Option<String>,
    tally_at: Option<f64>,
    /// The foes whose grant is owed (grantHost.js `owing`).
    pub owing: GrantOwed,
    /// The fissures built near me (their keys), the tremor's beat and the camps asked.
    pub built: Vec<String>,
    tremor: TremorBeat,
    /// The tremor's camera kick this frame.
    pub kick: Option<f64>,
    pub season_book: SeasonReads<Value>,
    pub book_source: Option<SeasonSource<Value>>,
    /// The seat's hall here, as the modes host asks it.
    pub hall: Option<Value>,
    /// The place the collider was baked for, and the collider (the motor's over its meshes).
    baked: Option<Option<Place>>,
    /// The Maul's claims: each claim, when its next ask is due, and whether an ask is out.
    mauls: Vec<(MaulClaim, f64, bool)>,
    collider: Option<Collider>,
    /// The headstone presses taken since the last step (activateGrave).
    pub presses: super::grave_press::GravePresses,
}

impl Default for SocialHosts {
    fn default() -> Self {
        SocialHosts {
            ping: PartyPing::default(),
            ping_draw: PingDraw::default(),
            graves: SearchLedger::default(),
            book: BTreeMap::new(),
            owed: Vec::new(),
            said_at: f64::NEG_INFINITY,
            grants: Vec::new(),
            grant_queue: BTreeMap::new(),
            grant_room: None,
            carry_to: None,
            tally_at: None,
            owing: GrantOwed::default(),
            built: Vec::new(),
            tremor: TremorBeat::default(),
            kick: None,
            season_book: SeasonReads::default(),
            book_source: None,
            hall: None,
            baked: None,
            mauls: Vec::new(),
            collider: None,
            presses: Default::default(),
        }
    }
}

impl SocialHosts {
    /// One frame in the JS's order: the search party's frame, the ping's, the season's, the grants' clock.
    pub fn step(
        &mut self,
        now: f64,
        feed: &SocialFeed,
        view: &WorldView,
        loaded: Option<&crate::places::Loaded>,
        cam: &Camera,
        out: &mut Out,
    ) {
        self.graves_heard(feed);
        for p in std::mem::take(&mut self.presses.pending) {
            match p {
                super::grave_press::GravePress::Search { px, py, n } => {
                    self.grave_searched(now, px, py, n, feed.minute, out)
                }
                super::grave_press::GravePress::TooFar => {
                    out.mid.push(crate::hosts::interior::doors::TOO_FAR_TEXT.into())
                }
                super::grave_press::GravePress::Epitaph(t) => out.talk.push(t.into()),
            }
        }
        self.graves_frame(now, feed, out);
        if self.baked.as_ref() != Some(&view.place) {
            self.baked = Some(view.place.clone());
            self.collider = loaded.map(|l| crate::hosts::dungeon::collider_of(&l.scene));
        }
        let col = self.collider.as_ref().map(PlaceRay);
        let mut w = PingHere { feed, cam, col, ground: loaded };
        let eye = cam.eye.map(|v| v as f64);
        let dir = cam.forward().map(|v| v as f64);
        let pnow = feed.ping_now.unwrap_or(now);
        for (acct, g) in &feed.pings {
            if self.ping.hear(&w, pnow, acct, g) {
                out.intents.push(ask("sound", "ping", vec![]));
            }
        }
        if self.ping.frame(&mut w, pnow, feed.ping_pressed, feed.blocked, eye, dir) {
            out.intents.push(ask("sound", "ping", vec![]));
        }
        if self.ping.unsent() {
            if let Some(pg) = self.ping.pose_field(pnow) {
                let pg = json!({ "k": pg.k, "x": pg.x, "y": pg.y, "z": pg.z, "at": pg.at, "n": pg.n, "e": pg.e });
                out.intents.push(ask("party", "ping", vec![pg.to_string()]));
            }
            self.ping.sent();
        }
        self.ping_draw = self.ping.draw(&w, pnow);
        self.season_frame(now, feed, out);
        self.maul_frame(now, feed, out);
        if feed.book_open {
            self.book_source = Some(self.season_book.source(
                feed.book_opening,
                now,
                feed.season,
                feed.acct.as_deref(),
                feed.acct.is_none(),
                false,
                None,
            ));
        } else {
            self.book_source = None;
        }
        self.hall = feed.seat.as_ref().and_then(|s| seat_hall_here(s, feed.guild.as_ref()));
        self.grants_tick(now, feed, out);
    }

    /// src/scenes/searchPartyHost.js `heard`: the cell's rows, each landed on my book when a mate of my party searched it.
    fn graves_heard(&mut self, feed: &SocialFeed) {
        let party = |acct: &str| feed.party.iter().any(|(a, _)| a == acct);
        for g in &feed.graves {
            let Some(r) = g.as_array().filter(|r| r.len() >= 5) else { continue };
            let k = format!("{},{}|{}|{}", r[0], r[1], r[2], r[4]);
            self.book.insert(k, g.clone());
            let acct = r[4].as_str().unwrap_or("");
            if !party(acct) {
                continue;
            }
            let key = search_key(&format!("g{},{}", r[0], r[1]), &r[2].to_string());
            let minute = r[3].as_f64().unwrap_or(feed.minute).min(feed.minute);
            let who = r.get(5).and_then(Value::as_str).unwrap_or(acct);
            self.graves.mark_searched(&key, minute, Some(who));
        }
        while self.book.len() > GRAVE_BOOK_MAX {
            let first = self.book.keys().next().cloned();
            first.map(|k| self.book.remove(&k));
        }
        let now = feed.minute;
        self.book.retain(|_, g| now - g.get(3).and_then(Value::as_f64).unwrap_or(now) < SEARCH_COOLDOWN_MINUTES);
    }

    /// A stone I searched (`activateGrave`'s `owe`): the cell is told so my party's games lock it. The search's own
    /// roll is CLIENT-DECIDES in the JS (`rollSearchOutcome`): it is asked of the server.
    pub fn grave_searched(&mut self, now: f64, px: i64, py: i64, n: i64, minute: f64, out: &mut Out) {
        let key = search_key(&format!("g{px},{py}"), &n.to_string());
        if self.graves.cooldown_left(&key, minute) > 0.0 {
            out.mid.push(self.graves.searched_text(&key));
            return;
        }
        self.graves.mark_searched(&key, minute, None);
        let k = format!("{px},{py}|{n}");
        self.owed.retain(|o| o.0 != k);
        self.owed.push((k, json!([px, py, n]), now));
        while self.owed.len() > GRAVE_OWED_MAX {
            self.owed.remove(0);
        }
        out.intents.push(ask("search", "grave", vec![format!("g{px},{py}"), n.to_string()]));
    }

    /// src/scenes/searchPartyHost.js `frame`: my owed rows said to the cell once a second.
    fn graves_frame(&mut self, now: f64, feed: &SocialFeed, out: &mut Out) {
        if self.owed.is_empty() || !feed.grave_ok || now - self.said_at < GRAVE_SAY_MS {
            return;
        }
        self.said_at = now;
        self.owed.retain(|o| now - o.2 <= GRAVE_OWED_KEEP_MS);
        if self.owed.is_empty() {
            return;
        }
        let rows: Vec<Value> = self.owed.iter().map(|o| o.1.clone()).collect();
        out.intents.push(ask("overworld", "gr", vec![Value::Array(rows).to_string()]));
        self.owed.clear();
    }

    /// A pool's stand of `kind` asks a member (`memberFor`): every stand of a kind in one frame is one mint, split at
    /// the kind's most. False for a kind the law does not name.
    pub fn member_for(&mut self, kind: &str) -> bool {
        if !GRANT_KINDS.iter().any(|(k, _)| *k == kind) {
            return false;
        }
        *self.grant_queue.entry(kind.to_owned()).or_default() += 1;
        true
    }

    /// The reader's check of a peer's stand (grantHost.js's reader): why member `i` of signed grant `g` may not stand -
    /// "unsigned" when the relay's key does not verify it, else grantRefusal's - or None.
    pub fn member_refusal(g: &Value, key: Option<&[u8]>, at: &GrantAt) -> Option<&'static str> {
        if !verify_grant(g, key) {
            return Some("unsigned");
        }
        grant_refusal(g, at)
    }

    /// src/scenes/grantHost.js `flush` and `tick`: the frame's mints, a crossing's carry, the renewals due, the
    /// expired dropped, the tally handed on.
    fn grants_tick(&mut self, now: f64, feed: &SocialFeed, out: &mut Out) {
        self.owing.frame(now, feed.grant_room.is_some(), out);
        for (kind, n) in std::mem::take(&mut self.grant_queue) {
            let max = GRANT_KINDS.iter().find(|(k, _)| *k == kind).map_or(1.0, |(_, m)| *m) as u32;
            let mut left = n;
            while left > 0 {
                let c = left.min(max.max(1));
                out.intents.push(ask("grant", "mint", vec![kind.clone(), c.to_string()]));
                left -= c;
            }
        }
        for g in &feed.grants_signed {
            let (Some(id), Some(q)) = (g.get("g").and_then(Value::as_str), g.get("q").and_then(Value::as_str)) else {
                continue;
            };
            let x = g.get("x").and_then(Value::as_f64).unwrap_or(0.0);
            match self.grants.iter_mut().find(|h| h.g == id) {
                Some(h) => (h.x, h.raw) = (x, g.clone()),
                None => {
                    let held = HeldGrant { g: id.into(), q: q.into(), x, raw: g.clone(), members: 1, dead: false };
                    self.grants.push(held);
                }
            }
        }
        let Some(room) = feed.grant_room.clone() else {
            return;
        };
        if self.grant_room.as_ref() != Some(&room) {
            self.carry_to = self.grant_room.replace(room.clone()).map(|_| room.clone());
        }
        // an older relay reads back only a grant on the Bay's map: one past it is carried and renewed nowhere
        let world = relay_supports_grant_world(feed.relay.as_deref());
        let wired = |g: &HeldGrant| wire_grant(&g.raw).to_string();
        if let Some(to) = self.carry_to.take() {
            let gs: Vec<String> = (self.grants.iter())
                .filter(|g| !g.dead && g.q != to && grant_pixel_read_back(&g.raw, world))
                .map(wired)
                .collect();
            for chunk in gs.chunks(GRANT_RENEW_MAX) {
                out.intents.push(ask("grant", "carry", chunk.to_vec()));
            }
        }
        let due: Vec<String> = self
            .grants
            .iter()
            .filter(|g| {
                !g.dead && g.q == room && g.x - now <= GRANT_RENEW_LEAD_MS && grant_pixel_read_back(&g.raw, world)
            })
            .take(GRANT_RENEW_MAX)
            .map(wired)
            .collect();
        if !due.is_empty() {
            out.intents.push(ask("grant", "renew", due));
        }
        self.grants.retain(|g| now <= g.x + GRANT_SKEW_MS && !g.dead);
        let at = *self.tally_at.get_or_insert(now);
        if now - at >= GRANT_TALLY_MS {
            self.tally_at = Some(now);
            out.intents.push(ask("grant", "tally", vec![]));
        }
    }

    /// src/scenes/seasonHost.js `colossusFell`: the Colossus's fall said, and the Maul claimed with a fresh id `rid` when my
    /// blow landed on it (`struck`).
    pub fn colossus_fell(&mut self, now: f64, struck: bool, rid: &str, out: &mut Out) {
        out.mid.push(colossus_falls(&English));
        if struck {
            self.maul_start(now, MaulClaim::new(rid, None));
        }
    }

    fn maul_start(&mut self, now: f64, c: MaulClaim) {
        if !self.mauls.iter().any(|m| m.0.rid == c.rid) {
            self.mauls.push((c, now, false));
        }
    }

    /// `claimMaul`'s asks, each due once its wait is out: the body to the account service (SEASON_MAUL_PATH).
    fn maul_frame(&mut self, now: f64, feed: &SocialFeed, out: &mut Out) {
        for p in &feed.maul_proofs {
            if let Some(c) = maul_claim_of_proof(p, feed.online) {
                self.maul_start(now, c);
            }
        }
        let mut done = Vec::new();
        for (c, _, asked) in self.mauls.iter_mut().filter(|m| !m.2 && now >= m.1) {
            // the wait between asks is the due time already set
            match c.ask() {
                Some(a) => {
                    *asked = true;
                    out.intents.push(ask("account", "season-maul", vec![a.body.to_string()]));
                }
                None => done.push(c.rid.clone()),
            }
        }
        self.mauls.retain(|m| !done.contains(&m.0.rid));
    }

    /// The service answered claim `rid` (`None`: no answer object). Asked again after SEASON_MAUL_ASK_MS while no answer
    /// reached it; on its yes the line and the piece asked of the server (the JS mints it on the page, CLIENT-DECIDES);
    /// a taken day says why no Maul came. Answers how the claim ended, None while it goes on.
    pub fn maul_answered(&mut self, now: f64, rid: &str, a: Option<&Value>, out: &mut Out) -> Option<MaulAnswer> {
        let i = self.mauls.iter().position(|m| m.0.rid == rid && m.2)?;
        if maul_says_taken(a) {
            out.mid.push(account_refusal_text("taken").to_owned());
        }
        match self.mauls[i].0.answer(a) {
            MaulStep::Again => {
                let m = &mut self.mauls[i];
                (m.1, m.2) = (now + dfo_trades::pass::host::SEASON_MAUL_ASK_MS, false);
                None
            }
            MaulStep::End(end) => {
                self.mauls.remove(i);
                if matches!(end, MaulAnswer::Yes { .. }) {
                    out.intents.push(ask("season", "maul-take", vec![rid.to_owned()]));
                    out.mid.push(colossus_maul(&English));
                }
                Some(end)
            }
        }
    }

    /// src/scenes/seasonHost.js `frame`: each fissure built or let go by my distance to its heart, its camp's stand
    /// asked, and the tremor's line and kick.
    fn season_frame(&mut self, now: f64, feed: &SocialFeed, out: &mut Out) {
        self.kick = None;
        let Some(feet) = feed.feet else {
            self.built.clear();
            return;
        };
        for f in &feed.fissures {
            let d = (f.spot[0] - feet[0]).hypot(f.spot[1] - feet[2]);
            let built = self.built.contains(&f.key);
            match presence(built, d) {
                Presence::Skip => continue,
                Presence::Leave => {
                    self.built.retain(|k| k != &f.key);
                    continue;
                }
                Presence::Keep if !built => self.built.push(f.key.clone()),
                Presence::Keep => {}
            }
            // CLIENT-DECIDES in the JS (the camp stands its own foes): the stand is asked of the server.
            if camp_reach(d) == CampReach::MaybeStand {
                out.intents.push(ask("season", "camp", vec![f.key.clone()]));
            }
        }
        if !feed.fissures.is_empty() {
            let q = self.tremor.frame(&English, now, true);
            if let Some(s) = q.say.filter(|s| !s.is_empty()) {
                out.mid.push(s);
            }
            self.kick = q.kick;
        }
    }
}

/// src/scenes/seatHallHost.js `here` and `crown`: a palace's hall or a crown's throne room for the holder's guild,
/// whether I am of it, and (a palace) whether I keep it.
pub fn seat_hall_here(seat: &Value, mine: Option<&Value>) -> Option<Value> {
    let tier = seat.get("tier").and_then(Value::as_str)?;
    let g = seat.get("holder").and_then(|h| h.get("guild"))?;
    g.get("id").filter(|v| !v.is_null())?;
    let my_id = mine.and_then(|m| m.get("id")).and_then(Value::as_str);
    let member = seat_hall_of(Some(seat), my_id);
    let name = g.get("name").and_then(Value::as_str).unwrap_or("");
    let key = seat.get("key").cloned().unwrap_or(Value::Null);
    match tier {
        "palace" => {
            // guildLaw.js guildMay(Number(mine.rank), 'decorate', mine.powers ?? null): the guild's own table's row,
            // else the law's
            let rank = mine.and_then(|m| m.get("rank")).and_then(Value::as_f64);
            let row = mine.and_then(|m| m.get("powers")).filter(|t| !t.is_null()).and_then(|t| t.get("decorate"));
            let may = |r: f64| match row.filter(|r| !r.is_null()) {
                Some(row) => row.as_array().is_some_and(|a| a.iter().any(|x| x.as_f64() == Some(r))),
                None => r.fract() == 0.0 && guild_may(r as i64, "decorate", None),
            };
            let keeper = member && rank.is_some_and(may);
            Some(json!({ "key": key, "name": name, "member": member, "keeper": keeper }))
        }
        "crown" => Some(json!({ "key": key, "name": name, "member": member, "heraldry": seat_banner_of(seat) })),
        _ => None,
    }
}

/// src/scenes/seatHallHost.js `castleAt`: my guild's castle on this map, with its epoch.
pub fn castle_at(guild: Option<&Value>, map_id: &Value) -> Option<Value> {
    let g = guild?;
    let id = g.get("id").filter(|v| !v.is_null())?;
    let c = g.get("castles")?.as_array()?.iter().find(|c| c.get("key") == Some(map_id))?;
    Some(json!({ "guild": id, "key": c["key"], "epoch": c.get("epoch"), "region": c.get("region") }))
}

/// The party ping's key (src/systems/inputActions.js `PartyPing`): the button bound to it, or the middle button while
/// nothing else is bound there (the JS's stock `Mouse2` bind, which this client's defaults do not carry).
pub fn ping_key(actions: &[&str], b: crate::input::Button) -> bool {
    use crate::input::Button;
    actions.contains(&"PartyPing") || (actions.is_empty() && b == Button::Mouse(winit::event::MouseButton::Middle))
}

/// The party hosts' inputs from the online world (src/scenes/world.js createWorldPartyPing's deps and
/// createSearchParty's lens): my account and party off the hub's picture, the mates' pings off their poses, the
/// ping's clock (`social.now()` at `wall_ms`), my name (`me`, the character's), the cell's grave rows heard and the
/// shared clock's minute (`worldMinutes`), and where I stand: the place's mode, my feet, the pixel under them and the
/// scene's origin pixel (a cell's). The ping key, `blocked` and `grave_ok` are the client's own.
pub fn fill_online(
    feed: &mut SocialFeed,
    world: &mut dfo_net::intent::NetWorld,
    place: Option<&Place>,
    feet: [f64; 3],
    origin: Option<(i32, i32)>,
    me: Option<&str>,
    wall_ms: f64,
) {
    let p = &world.social.picture;
    feed.acct.clone_from(&p.acct);
    feed.name = me.map(str::to_string).or_else(|| p.name.clone()).unwrap_or_default();
    feed.party = p.party.iter().flat_map(|v| &v.members).map(|m| (m.row.acct.clone(), m.row.name.clone())).collect();
    feed.pings = world.social.mate_pings();
    feed.ping_now = Some(p.now(wall_ms));
    feed.graves = world.take_graves();
    feed.minute = dfo_travel::clock::shared_classic_minutes(world.sky_clock().0);
    // a viewer's block names no mode the ping knows, so it pings nowhere (a None mode is the open world's)
    feed.mode = Some(
        match place {
            Some(Place::Exterior { .. }) => "exterior",
            Some(Place::Dungeon { .. }) => "dungeon",
            Some(Place::Interior { .. }) => "interior",
            _ => "none",
        }
        .to_string(),
    );
    feed.feet = Some(feet);
    feed.origin = origin;
    feed.pixel = match place {
        Some(Place::Exterior { .. }) => origin.map(|(x, y)| {
            let (cx, cz) = map_pixel_to_world_coords(x, y);
            let (px, py) = dfo_terrain::stream::world_coord_to_map_pixel(
                feet[0] * SCENE_MAP_RATIO + cx,
                feet[2] * SCENE_MAP_RATIO + cz,
            );
            (f64::from(px), f64::from(py))
        }),
        Some(pl) => pl.pixel().map(|(x, y)| (f64::from(x), f64::from(y))),
        None => None,
    };
    // `room_id` (worldModes.js roomIdentity) is the caller's: it reads the place's MAPS row once a place.
}

// pkg-worldhosts-passes
/// seasonBookHost.js `read({ opening })`'s feed: the book's window up (`opening` its first frame: no source held yet),
/// the realm's season now, and each board's answer as the service gave it (dfo-net holds the replies under their rows,
/// `{ state, data }`); an answer is the reads' once it is no longer asking. Offline nothing answers.
pub fn feed_book(
    feed: &mut SocialFeed,
    hosts: &mut SocialHosts,
    open: bool,
    boards: Option<&serde_json::Map<String, Value>>,
) {
    let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    feed.book_opening = open && hosts.book_source.is_none();
    feed.book_open = open;
    feed.season = dfo_rulesc::systems::season_book::realm_season_at(wall).n as i64;
    for (id, row) in boards.into_iter().flatten() {
        let a = match row.get("state").and_then(Value::as_str) {
            Some("ok") => {
                let data = row.get("data").cloned().unwrap_or(Value::Null);
                let season = data.get("season").and_then(Value::as_i64);
                dfo_ui_enhanced::menu::season_reads::Answer::Ok { season, data }
            }
            Some("failed") => dfo_ui_enhanced::menu::season_reads::Answer::Failed,
            _ => continue,
        };
        hosts.season_book.answer(id, a);
    }
}

/// The book's source as the Season window reads it (feed.season's `{ boards, signedIn }`): each board the reads hold,
/// over what the feed had for its row.
pub fn book_into_window(src: &SeasonSource<Value>, season: &mut Value) {
    use dfo_ui_enhanced::menu::season_reads::Shown;
    let Some(o) = season.as_object_mut() else { return };
    o.insert("signedIn".into(), Value::Bool(src.signed_in));
    let boards = o.entry("boards").or_insert_with(|| Value::Object(Default::default()));
    let Some(b) = boards.as_object_mut() else { return };
    for (id, shown) in &src.boards {
        let row = match shown {
            Shown::Asking => serde_json::json!({ "state": "asking" }),
            Shown::Failed => serde_json::json!({ "state": "failed" }),
            Shown::Ok(d) => serde_json::json!({ "state": "ok", "data": d }),
        };
        b.insert((*id).to_string(), row);
    }
}
// pkg-worldhosts-passes end

/// The party ping's routes as the floor pass draws them (partyPingDraw.js): each ribbon dfo-society's dashed strip.
pub fn ping_ribbons(d: &PingDraw) -> Vec<dfo_render::ping_route::Ribbon> {
    let shape = dfo_society::party_ping::RibbonShape::default();
    d.ribbons
        .iter()
        .filter(|r| r.pts.len() > 1)
        .map(|r| dfo_render::ping_route::Ribbon {
            verts: dfo_society::party_ping::path_ribbon(&r.pts, &shape).into_iter().map(|v| v as f32).collect(),
            color: r.color.map(|c| c as f32),
            alpha: r.alpha as f32,
        })
        .filter(|r| !r.verts.is_empty())
        .collect()
}

/// One frame's ping over the world as screen quads at `w` x `h`: each mark's pin with its author above and its name
/// and distance below (src/render/partyPingLabels.js); the routes are the floor pass's ([`ping_ribbons`]).
/// `project` gives a scene point's share of the screen.
pub fn ping_quads(
    d: &PingDraw,
    _project: &dyn Fn([f64; 3]) -> Option<[f64; 2]>,
    w: f64,
    h: f64,
    font: &dfo_ui::text::Font,
) -> dfo_ui::Quads {
    use dfo_ui::text::{draw_text, measure_text};
    let mut q = dfo_ui::Quads::new();
    let solid = |q: &mut dfo_ui::Quads, x: f64, y: f64, s: f64, color: [f64; 4]| {
        q.push(dfo_ui::Quad { tex: None, x, y, w: s, h: s, uv: dfo_ui::FULL_UV, color })
    };
    let line = font.fnt.fixed_height as f64;
    for l in &d.labels {
        let (x, y, a) = (l.x * w, l.y * h, l.alpha.clamp(0.0, 1.0));
        let ink = [l.color[0], l.color[1], l.color[2]].map(|v| f64::from(v) / 255.0);
        solid(&mut q, x - 6.0, y - 6.0, 16.0, [0.0, 0.0, 0.0, 0.85 * a]);
        solid(&mut q, x - 8.0, y - 8.0, 16.0, [ink[0], ink[1], ink[2], a]);
        let mut say = |text: &str, ty: f64, color: [f64; 3]| {
            let tw = measure_text(&font.fnt, text);
            draw_text(&mut q, font, text, x - tw / 2.0, ty, 1.0, [color[0], color[1], color[2], a]);
        };
        let words = [0.85, 0.81, 0.68];
        if !l.author.is_empty() {
            say(&l.author, y - 10.0 - line, ink);
        }
        let mut under = y + 10.0;
        if !l.name.is_empty() {
            say(&l.name, under, words);
            under += line + 1.0;
        }
        say(&l.dist, under, words);
    }
    q
}

/// activate.js `pickFoeHit` (`pickFoeAlong`, every foe accepted): the nearest foe whose controller box (feet up,
/// 0.45 m each side, 1.8 m tall) the ray meets within `distance` with no wall before it; its kind and the distance.
// shortcut: every foe stands 1.8 m tall (the JS reads its AI's own height); read it once the foes carry it here.
fn pick_foe_hit(
    eye: [f64; 3],
    dir: [f64; 3],
    foes: &[(i64, [f64; 3])],
    distance: f64,
    wall: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
) -> Option<(i64, f64)> {
    const HALF: f64 = 0.45;
    const HEIGHT: f64 = 1.8;
    let mut best: Option<(i64, f64)> = None;
    for &(kind, f) in foes {
        let aabb = ([f[0] - HALF, f[1], f[2] - HALF], [f[0] + HALF, f[1] + HEIGHT, f[2] + HALF]);
        let Some(d) = crate::hosts::interior::doors::ray_aabb(eye, dir, aabb) else { continue };
        if d > distance || d >= best.map_or(f64::INFINITY, |b| b.1) {
            continue;
        }
        let w = wall(eye, dir, d);
        if w.is_finite() && w < d - 0.05 {
            continue;
        }
        best = Some((kind, d));
    }
    best
}

fn dist2(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ping_names_the_nearest_peer_under_the_look_within_reach() {
        use dfo_society::party_ping_caption::CaptionPicks;
        let peers = vec![("Far".to_string(), [0.0, 0.0, 9.0]), ("Near".to_string(), [0.0, 0.0, 4.0])];
        let mut p = PeerPicks(&peers, &[]);
        let (eye, fwd) = ([0.0, 1.6, 0.0], [0.0, 0.0, 1.0]);
        assert_eq!(p.peer_in_front(eye, fwd, 64.0).map(|h| h.1), Some(Some("Near".into())));
        assert!(p.peer_in_front(eye, fwd, 3.0).is_none(), "past the reach is nothing");
        assert!(p.peer_in_front(eye, [0.0, 0.0, -1.0], 64.0).is_none(), "behind is nothing");
    }

    #[test]
    fn a_ping_names_the_nearest_foe_and_walker_and_a_wall_hides_a_foe() {
        use dfo_society::party_ping_caption::CaptionPicks;
        let (eye, fwd) = ([0.0, 1.6, 0.0], [0.0, 0.0, 1.0]);
        let foes = [(15, [0.0, 0.0, 6.0]), (16, [0.0, 0.0, 3.0]), (17, [5.0, 0.0, 2.0])];
        let open = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
        let (kind, d) = pick_foe_hit(eye, fwd, &foes, 64.0, &open).unwrap();
        assert_eq!(kind, 16);
        assert!((d - 2.55).abs() < 1e-9, "{d}");
        assert!(pick_foe_hit(eye, fwd, &foes, 2.0, &open).is_none(), "past the reach");
        let wall = |_: [f64; 3], _: [f64; 3], _: f64| 1.0;
        assert!(pick_foe_hit(eye, fwd, &foes, 64.0, &wall).is_none(), "behind a wall");
        let persons = vec![(Some("Ida".to_string()), [0.0, 0.0, 4.0]), (None, [0.0, 0.0, 8.0])];
        let mut p = PeerPicks(&[], &persons);
        assert_eq!(p.nearest_person(eye, fwd).map(|h| h.1), Some(Some("Ida".into())));
    }

    #[test]
    fn a_turns_stands_of_one_kind_are_one_mint_split_at_its_most() {
        let mut h = SocialHosts::default();
        let (kind, max) = GRANT_KINDS[0];
        for _ in 0..(max as u32 + 1) {
            assert!(h.member_for(kind));
        }
        assert!(!h.member_for("nonsense"));
        let mut out = Out::default();
        h.grants_tick(0.0, &SocialFeed::default(), &mut out);
        assert_eq!(out.intents.len(), 2, "{:?}", out.intents);
    }

    #[test]
    fn a_grant_near_its_expiry_is_renewed_and_an_expired_one_dropped() {
        let mut h = SocialHosts::default();
        let feed = SocialFeed {
            grant_room: Some("c1".into()),
            grants_signed: vec![json!({ "g": "a", "q": "c1", "x": 60_000, "p": [10, 20], "c": [] })],
            ..SocialFeed::default()
        };
        let mut out = Out::default();
        h.grants_tick(0.0, &feed, &mut out);
        assert!(out
            .intents
            .iter()
            .any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "renew" && a.args[0].contains("\"g\":\"a\""))));
        h.grants_tick(
            200_000.0,
            &SocialFeed { grant_room: Some("c1".into()), ..SocialFeed::default() },
            &mut Out::default(),
        );
        assert!(h.grants.is_empty());
    }

    #[test]
    fn an_owed_member_is_asked_again_while_none_comes_and_a_marked_foe_stays_due() {
        let mut g = GrantOwed::default();
        let mut out = Out::default();
        g.ask(0.0, "f1", "enc", false, true, true, &mut out);
        assert!(g.due("f1"));
        g.frame(GRANT_OWED_WAIT_MS, true, &mut out);
        assert_eq!(out.intents.len(), 2, "asked again after no answer");
        let m = g.answered(6000.0, "f1", OwedAnswer::Member(json!({ "g": "a" })), true, true, &mut out);
        assert!(m.is_some() && !g.due("f1"));
        let mut out = Out::default();
        g.ask(0.0, "f2", "enc", false, false, true, &mut out);
        for k in 1..=GRANT_OWED_TRIES {
            g.frame(k as f64 * GRANT_OWED_WAIT_MS, true, &mut out);
        }
        assert_eq!(out.intents.len(), GRANT_OWED_TRIES as usize, "three tries, then it stops");
        g.ask(0.0, "f3", "enc", true, true, true, &mut out);
        assert!(!g.due("f3"), "a foe with its grant asks none");
        g.owe("a|7");
        assert!(g.due_keys().contains(&"a|7".to_owned()), "the led host reads what is owed");
    }

    #[test]
    fn the_ping_says_world_metres_off_the_scenes_origin_and_meets_the_places_walls() {
        let feed = SocialFeed { origin: Some((100, 201)), ..SocialFeed::default() };
        let cam = Camera::new(1.0);
        let mut c = Collider::new();
        let id = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        c.add_mesh("wall", &[-5.0, -5.0, 3.0, 5.0, -5.0, 3.0, 0.0, 5.0, 3.0], &[0, 1, 2], &id, None);
        let mut w = PingHere { feed: &feed, cam: &cam, col: Some(PlaceRay(&c)), ground: None };
        let wire = w.to_wire([2.0, 1.0, 3.0], "world");
        let back = w.scene_of(wire, "world").unwrap();
        assert!((back[0] - 2.0).abs() < 1e-9 && (back[2] - 3.0).abs() < 1e-9, "{back:?}");
        assert_eq!(w.to_wire([2.0, 1.0, 3.0], "dungeon"), [2.0, 1.0, 3.0]);
        let hit = w.collider().unwrap().raycast_hit([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).unwrap();
        assert!((hit.dist - 3.0).abs() < 1e-6 && hit.key.as_deref() == Some("wall"), "{hit:?}");
        assert!(!w.clear(&[0.0, -0.85, 0.0], &[0.0, -0.85, 6.0]), "the wall stops a walker");
    }

    #[test]
    fn a_ping_on_an_action_door_names_it_unless_a_wall_stands_before_it() {
        let door = Aabb { min: [-0.5, -1.0, 4.0], max: [0.5, 1.0, 4.2] };
        let feed = SocialFeed { act_doors: vec![door], ..SocialFeed::default() };
        let cam = Camera::new(1.0);
        let id = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let open = Collider::new();
        let mut w = PingHere { feed: &feed, cam: &cam, col: Some(PlaceRay(&open)), ground: None };
        let s = w.subject([0.0; 3], [0.0, 0.0, 1.0], 20.0).expect("the door");
        assert_eq!((s.name.as_str(), s.dist), ("Door", 4.0));
        assert!(w.subject([0.0; 3], [1.0, 0.0, 0.0], 20.0).is_none(), "a look beside it names nothing");
        let mut walled = Collider::new();
        walled.add_mesh("wall", &[-5.0, -5.0, 2.0, 5.0, -5.0, 2.0, 0.0, 5.0, 2.0], &[0, 1, 2], &id, None);
        let mut w = PingHere { feed: &feed, cam: &cam, col: Some(PlaceRay(&walled)), ground: None };
        assert!(w.subject([0.0; 3], [0.0, 0.0, 1.0], 20.0).is_none(), "a wall hides it");
    }

    #[test]
    fn an_unsigned_member_is_refused_and_a_grant_past_the_bay_waits_for_a_world_relay() {
        let g = json!({ "g": "a", "o": "s1", "q": "c1", "x": 60_000, "n": 1, "h": -1, "p": [1200, 20], "c": [] });
        let at = GrantAt { from: "s1", cell: "c1", cover: None, now_ms: 0.0, i: 0.0 };
        assert_eq!(SocialHosts::member_refusal(&g, None, &at), Some("unsigned"));
        let mut h = SocialHosts::default();
        let feed = SocialFeed { grant_room: Some("c1".into()), grants_signed: vec![g], ..SocialFeed::default() };
        let mut out = Out::default();
        h.grants_tick(0.0, &feed, &mut out);
        assert!(!out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "renew")));
        let feed = SocialFeed { relay: Some("world999".into()), ..feed };
        let mut out = Out::default();
        h.grants_tick(1.0, &feed, &mut out);
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "renew")));
    }

    #[test]
    fn the_maul_is_asked_again_while_no_answer_comes_and_taken_on_a_yes() {
        let mut h = SocialHosts::default();
        let mut out = Out::default();
        h.colossus_fell(0.0, true, "rid1", &mut out);
        h.maul_frame(0.0, &SocialFeed::default(), &mut out);
        let asks = |o: &Out| {
            o.intents.iter().filter(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "season-maul")).count()
        };
        assert_eq!(asks(&out), 1);
        assert!(h.maul_answered(10.0, "rid1", Some(&json!({ "error": "offline" })), &mut out).is_none());
        h.maul_frame(100.0, &SocialFeed::default(), &mut out);
        assert_eq!(asks(&out), 1, "waits between asks");
        h.maul_frame(4010.0, &SocialFeed::default(), &mut out);
        assert_eq!(asks(&out), 2);
        let end = h.maul_answered(4020.0, "rid1", Some(&json!({ "ok": true, "data": { "day": 5 } })), &mut out);
        assert!(matches!(end, Some(MaulAnswer::Yes { .. })));
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "maul-take")));
        let mut out = Out::default();
        h.colossus_fell(0.0, true, "rid2", &mut out);
        h.maul_frame(0.0, &SocialFeed::default(), &mut out);
        let end = h.maul_answered(1.0, "rid2", Some(&json!({ "error": "taken" })), &mut out);
        assert_eq!(end, Some(MaulAnswer::Refused));
        assert_eq!(out.mid.last().map(String::as_str), Some(account_refusal_text("taken")));
    }

    #[test]
    fn a_stone_searched_is_owed_to_the_cell_and_said_once_a_second() {
        let mut h = SocialHosts::default();
        let mut out = Out::default();
        h.grave_searched(0.0, -300, 120, 4, 600.0, &mut out);
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "grave")));
        let mut out = Out::default();
        h.grave_searched(10.0, -300, 120, 4, 601.0, &mut out);
        assert_eq!(out.mid.len(), 1, "searched already");
        let feed = SocialFeed { grave_ok: true, ..SocialFeed::default() };
        let mut out = Out::default();
        h.graves_frame(2000.0, &feed, &mut out);
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.verb == "gr")));
    }

    #[test]
    fn a_palace_hall_names_its_holders_guild() {
        let seat = json!({ "tier": "palace", "key": "s1", "holder": { "guild": { "id": "g1", "name": "Wardens" } } });
        let h = seat_hall_here(&seat, Some(&json!({ "id": "g2" }))).unwrap();
        assert_eq!(h["name"], "Wardens");
        assert!(seat_hall_here(&json!({ "tier": "town" }), None).is_none());
        // the guild's own table names who decorates
        let mine = json!({ "id": "g1", "rank": 3, "powers": { "decorate": [3] } });
        assert_eq!(seat_hall_here(&seat, Some(&mine)).unwrap()["keeper"], true);
        let mine = json!({ "id": "g1", "rank": 0, "powers": { "decorate": [3] } });
        assert_eq!(seat_hall_here(&seat, Some(&mine)).unwrap()["keeper"], false);
        let g = json!({ "id": "g1", "castles": [{ "key": 7, "epoch": 2 }] });
        assert_eq!(castle_at(Some(&g), &json!(7)).unwrap()["epoch"], 2);
    }

    /// A party: me and Bob, Bob's pose carrying a ping `at` (wall ms) at the place `k`.
    fn party_world(k: &str, at: f64) -> dfo_net::intent::NetWorld {
        use dfo_net::relay::Event;
        let mut w = dfo_net::intent::NetWorld::new();
        let member =
            |acct: &str| json!({"acct": acct, "name": acct, "online": true, "seen": null, "peers": [], "p": null});
        let party = json!({"t": "social", "k": "state", "acct": "aMe_x", "name": "Me", "friends": [], "in": [], "out": [],
            "invites": [], "party": {"id": "P1_x", "leader": "aMe_x", "members": [member("aMe_x"), member("aBob")]}});
        w.heard_relay(&Event::Feature { on: "onSocial", args: vec![party] });
        let pose = json!({"h": 10, "pg": {"k": k, "x": 0.0, "y": 0.0, "z": 0.0, "at": at, "n": "Rat"}});
        w.heard_relay(&Event::Feature { on: "onParty", args: vec![json!("aBob"), pose] });
        w
    }

    #[test]
    fn a_mates_ping_off_the_hubs_picture_lands_in_the_open_world() {
        let place = Place::Exterior { px: 100, py: 201, region: String::new(), location: String::new() };
        // my feet in the middle of the scene's origin pixel
        let (cx, cz) = map_pixel_to_world_coords(100, 201);
        let (ax, az) = map_pixel_to_world_coords(101, 200);
        let feet = [(ax - cx) / 2.0 / SCENE_MAP_RATIO, 0.0, (az - cz) / 2.0 / SCENE_MAP_RATIO];
        let mut feed = SocialFeed::default();
        let wall = 1.9e12;
        let mut world = party_world("w:100.201", wall - 100.0);
        fill_online(&mut feed, &mut world, Some(&place), feet, Some((100, 201)), Some("Ada"), wall);
        assert_eq!(feed.pixel, Some((100.0, 201.0)));
        assert_eq!(feed.acct.as_deref(), Some("aMe_x"));
        assert_eq!(feed.name, "Ada");
        assert_eq!(feed.party.len(), 2);
        assert_eq!(feed.pings.len(), 1, "Bob's, not mine");
        let mut h = SocialHosts::default();
        let mut out = Out::default();
        h.step(0.0, &feed, &WorldView::default(), None, &Camera::new(1.0), &mut out);
        // it fades in on the ping's clock
        feed.ping_now = Some(wall + 300.0);
        h.step(0.0, &feed, &WorldView::default(), None, &Camera::new(1.0), &mut out);
        assert!(!h.ping_draw.marks.is_empty(), "Bob's mark stands");
        assert!(out.intents.iter().any(|i| matches!(i, dfo_intent::Intent::Ui(a) if a.screen == "sound")));
        // another place's ping is not mine to see
        let mut world = party_world("w:7.7", wall - 100.0);
        fill_online(&mut feed, &mut world, Some(&place), feet, Some((100, 201)), None, wall);
        feed.ping_now = Some(wall + 300.0);
        let mut h = SocialHosts::default();
        h.step(0.0, &feed, &WorldView::default(), None, &Camera::new(1.0), &mut out);
        assert!(h.ping_draw.marks.is_empty());
    }

    #[test]
    fn the_ping_draws_its_pin_words_and_route_dots() {
        use dfo_assets::fnt::{FntFile, FntGlyph};
        use dfo_ui_social::party_ping::{PingLabel, RibbonDraw};
        let glyphs = (0..240).map(|_| FntGlyph { width: 4, data: vec![0xff; 32] }).collect();
        let font =
            dfo_ui::text::Font { fnt: FntFile { fixed_width: 5, fixed_height: 7, glyphs }, tex: dfo_ui::TexId(0) };
        let label = PingLabel {
            id: 1,
            x: 0.5,
            y: 0.5,
            name: "Rat".into(),
            elite: false,
            alpha: 1.0,
            author: "Bob".into(),
            color: [255, 0, 0],
            dist: "12m".into(),
        };
        let ribbon = RibbonDraw { pts: vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]], color: [1.0, 0.0, 0.0], alpha: 1.0 };
        let d = PingDraw { marks: Vec::new(), ribbons: vec![ribbon], labels: vec![label] };
        let q = ping_quads(&d, &|p| Some([p[0] / 10.0, 0.5]), 200.0, 100.0, &font);
        assert_eq!(q.iter().filter(|q| q.tex.is_none() && q.w == 3.0).count(), 0, "the route is the floor pass's");
        let r = ping_ribbons(&d);
        assert_eq!(r.len(), 1);
        assert!(r[0].verts.len() >= 18 && r[0].verts.len().is_multiple_of(9), "dashed triangles: {}", r[0].verts.len());
        assert_eq!(r[0].color, [1.0, 0.0, 0.0]);
        assert!(q.iter().any(|q| q.tex.is_none() && q.w == 16.0 && q.color[0] == 1.0), "the pin in its colour");
        assert!(q.iter().any(|q| q.tex.is_some()), "its words");
        assert!(ping_quads(&PingDraw::default(), &|_| None, 200.0, 100.0, &font).is_empty());
    }

    #[test]
    fn a_grave_my_mate_searched_is_heard_off_the_cell_and_locks_for_me() {
        use dfo_net::relay::Event;
        let mut world = party_world("w:1.1", 0.0);
        let rows =
            json!({"k": "gr", "rows": [[-150, 1912, 3, 10.0, "aBob", "Bob"], [-150, 1912, 4, 10.0, "aStranger"]]});
        world.heard_relay(&Event::Feature { on: "onOverworld", args: vec![rows, json!("cell:1")] });
        let place = Place::Exterior { px: -150, py: 1912, region: String::new(), location: String::new() };
        let mut feed = SocialFeed::default();
        fill_online(&mut feed, &mut world, Some(&place), [0.0; 3], Some((-150, 1912)), None, 0.0);
        assert_eq!(feed.graves.len(), 2);
        assert!(world.take_graves().is_empty(), "each row handed once");
        feed.minute = 20.0;
        let mut h = SocialHosts::default();
        h.step(0.0, &feed, &WorldView::default(), None, &Camera::new(1.0), &mut Out::default());
        assert!(h.graves.cooldown_left(&search_key("g-150,1912", "3"), 20.0) > 0.0, "my mate's stone");
        assert_eq!(h.graves.cooldown_left(&search_key("g-150,1912", "4"), 20.0), 0.0, "a stranger's locks nothing");
    }

    // pkg-worldhosts-passes
    #[test]
    fn the_book_opens_reads_its_answers_and_draws_them_in_the_window() {
        let (mut feed, mut h) =
            (SocialFeed { acct: Some("a1".into()), ..SocialFeed::default() }, SocialHosts::default());
        feed_book(&mut feed, &mut h, true, None);
        assert!(feed.book_open && feed.book_opening && feed.season >= 1);
        h.book_source = Some(h.season_book.source(true, 0.0, feed.season, Some("a1"), false, false, None));
        let mut boards = serde_json::Map::new();
        boards.insert(
            "iliac".into(),
            serde_json::json!({ "state": "ok", "data": { "season": feed.season, "rows": [] } }),
        );
        feed_book(&mut feed, &mut h, true, Some(&boards));
        assert!(!feed.book_opening, "the source held: no longer the first frame");
        let src = h.season_book.source(false, 1.0, feed.season, Some("a1"), false, false, None);
        let mut season = serde_json::json!({ "boards": {}, "signedIn": false });
        book_into_window(&src, &mut season);
        assert_eq!(season["signedIn"], true);
        assert_eq!(season["boards"]["iliac"]["state"], "ok");
        feed_book(&mut feed, &mut h, false, None);
        assert!(!feed.book_open);
    }
    // pkg-worldhosts-passes end
}
