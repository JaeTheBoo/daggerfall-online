//! The profession book's ground as the gathering host stands it (`src/scenes/gatherHost.js` with `src/net/profBook.js`):
//! whether the professions are this account's, the witnesses' word on each stood pixel and the dungeon, the nodes
//! taken today, and each stood pixel's nodes of the day as the kinds' `nodesOf` ask the law (herbHost.js, mineHost.js,
//! treeHost.js over dfo-rulesg `node_law`). Where each node stands on the ground (the heightmap, the rocks, the roads)
//! is dfo-rulesg `gather_stand`'s over the scene's ground, by [`GatherGround::word`].
//!
//! The book is dfo-trades' `ProfBook`, whose door answers in turn. Here its door never waits: [`ProfGround::take_asks`]
//! hands out the account requests on gatherHost.js tick's schedule, the app sends them, and
//! [`ProfGround::heard`] runs the book's own read (`refresh`, `askPixels`, `askDungeon`) with the answer as the door's,
//! so the law that keeps the answer is the book's, once.
//!
//! Full paths of the JS this module ports: `src/scenes/gatherHost.js` (tick's state and pixel asks, stand's and
//! standDungeon's bare test, the kinds' law calls), `src/scenes/herbHost.js`, `src/scenes/mineHost.js`,
//! `src/scenes/treeHost.js` (nodesOf), `src/net/profBook.js` (refresh's backoff), `src/net/accountClient.js`
//! (accountProf.state, accountProf.pixels).

use crate::account_routes::{account_prof_pixels, account_prof_state, Ask};
use dfo_rulesg::gather_stand::{BookWord, SURVEYOR};
use dfo_rulesg::node_law::{
    boulders, dungeon_veins, herb_patches, trees, utc_day_of_ms, veins, DungeonVein, Ground, HerbPatch, PixelNode,
};
// `jnum`: a dungeon's id as the JS writes it (a whole number without a point), as the answer's ids compare
use dfo_trades::professions::book::{jnum, BookLaws, Need, ProfBook, ProfHost, RecipeView, StorageThrew};
use serde_json::{json, Value};

/// gatherHost.js tick: a state read is asked again no sooner than this after the last ask (ms).
pub const STATE_ASK_GAP_MS: f64 = 30_000.0;
/// gatherHost.js tick: the pixels' (or the dungeon's) word is asked again no sooner than this (ms).
pub const PIXELS_ASK_GAP_MS: f64 = 5_000.0;
/// profBook.js `PROF_PIXELS_MAX`: the pixels one ask carries.
const PIXELS_MAX: usize = 25;
/// professionLaw.js: Herbalism 100's spec that stands the herbs out of season.
const SEASONAL_EYE: &str = "seasonal-eye";

/// A built pixel the gathering host stands: its world pixel and its ground as the world reads it (`pixelInfo`, with
/// gatherHost.js `withJungleWord`'s jungle word).
#[derive(Clone, Debug, PartialEq)]
pub struct StoodPixel {
    pub x: i32,
    pub y: i32,
    pub climate: f64,
    pub region: Option<f64>,
    pub jungle: bool,
}
/// The dungeon the player stands in: its identity and its ground.
#[derive(Clone, Debug, PartialEq)]
pub struct StoodDungeon {
    pub id: f64,
    pub climate: f64,
    pub region: Option<f64>,
}

/// One stood pixel's day as the host stands it.
#[derive(Clone, Debug, PartialEq)]
pub struct PixelGround {
    pub x: i32,
    pub y: i32,
    /// Stands no nodes: the professions not open, or the witnesses confirmed the pixel as something else.
    pub bare: bool,
    /// The witnesses' word today (`book.pixel`: `{ day, state, climate, region, jungle? }`), None unasked.
    pub fact: Option<Value>,
    /// The word is `confirmed` or `disputed`.
    pub confirmed: bool,
    pub herbs: Vec<HerbPatch>,
    pub veins: Vec<PixelNode>,
    pub boulders: Vec<PixelNode>,
    pub trees: Vec<PixelNode>,
}
/// The dungeon's day as standDungeon stands it.
#[derive(Clone, Debug, PartialEq)]
pub struct DungeonGround {
    pub id: f64,
    pub bare: bool,
    pub fact: Option<Value>,
    pub confirmed: bool,
    pub veins: Vec<DungeonVein>,
}
/// What the gathering host stands from now (`WorldSource::gather_ground`'s rows).
#[derive(Clone, Debug, PartialEq)]
pub struct GatherGround {
    /// `book.state.open`: true, false, or None not yet said.
    pub open: Option<bool>,
    /// The UTC day the nodes are the day's of (`utcDayOfMs(now)`).
    pub day: f64,
    pub pixels: Vec<PixelGround>,
    /// None outside a dungeon or with the professions not open.
    pub dungeon: Option<DungeonGround>,
    /// The service's word on what is taken today: `"<node>|<kind>"` (`book.taken`).
    pub taken: Vec<String>,
    /// Bumps whenever an answer changed what stands (gatherHost.js restandAll / restandAt / standDungeon).
    pub gen: u64,
    /// The book's word the scene places each pixel's nodes by: dfo-rulesg `gather_stand::pixel_nodes(entry, &word,
    /// row.fact.as_ref())` with the pixel's ground gives gatherHost.js stand's node table.
    pub word: BookWord,
}

/// A request for the app to send, and its ticket for [`ProfGround::heard`].
#[derive(Debug)]
pub struct ProfAsk {
    pub id: u64,
    pub ask: Ask,
}

#[derive(Clone, Debug)]
enum Asked {
    State,
    Pixels(Vec<Value>),
    Dungeon(Value),
}
#[derive(Clone, Debug)]
struct Pending {
    id: u64,
    what: Asked,
    at: f64,
    who: (Option<String>, Option<String>),
}

/// The ground reads need no recipe law.
struct NoLaws;
impl BookLaws for NoLaws {
    fn recipe(&self, _id: &str) -> Option<RecipeView> {
        None
    }
    fn chain_plan(
        &self,
        _inputs: &[Need],
        _workable: &dyn Fn(&str) -> f64,
        _track: &dyn Fn(&str) -> Value,
        _room: &dyn Fn(&str) -> f64,
    ) -> Option<Vec<(String, f64)>> {
        None
    }
}
/// The book's host for one read: the clock and the session at that instant, and the service's answer as its door.
struct Door<'a> {
    now: f64,
    character: Option<String>,
    account: Option<String>,
    answer: Option<&'a Value>,
}
impl ProfHost for Door<'_> {
    fn now(&self) -> f64 {
        self.now
    }
    fn character(&self) -> Option<String> {
        self.character.clone()
    }
    fn account(&self) -> Option<String> {
        self.account.clone()
    }
    fn rid(&mut self) -> String {
        String::new()
    }
    fn sleep(&mut self, _ms: f64) {}
    fn random(&mut self) -> f64 {
        0.5
    }
    // shortcut: no kept acts on this device (the ground reads keep none); the harvest path brings its own storage.
    fn storage_get(&self, _key: &str) -> Result<Option<String>, StorageThrew> {
        Ok(None)
    }
    fn storage_set(&mut self, _key: &str, _text: &str) -> Result<(), StorageThrew> {
        Ok(())
    }
    fn door(&mut self, _method: &str, _args: Vec<Value>) -> Option<Value> {
        self.answer.cloned()
    }
    fn refusal_text(&self, error: Option<&str>) -> String {
        crate::account::account_refusal_text(error.unwrap_or_default()).to_string()
    }
    fn laws(&self) -> &dyn BookLaws {
        &NoLaws
    }
}

/// The book, the stood ground and the asks in flight.
pub struct ProfGround {
    /// The page's book of professions (`createProfBook`): its state as the service last said it.
    pub book: ProfBook,
    /// The character this device plays now (`characterIdOf(playerEntity)`) and the session's account.
    pub character: Option<String>,
    pub account: Option<String>,
    stood: Vec<StoodPixel>,
    dungeon: Option<StoodDungeon>,
    refresh_at: f64,
    pixels_at: f64,
    /// profBook.js refresh's backoff: the last failed read's instant and its `account|character`.
    failed: Option<(f64, String)>,
    pending: Vec<Pending>,
    next_id: u64,
    gen: u64,
}
impl Default for ProfGround {
    fn default() -> Self {
        Self::new(0.0)
    }
}
impl std::fmt::Debug for ProfGround {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfGround")
            .field("character", &self.character)
            .field("open", &self.book.state.open)
            .field("stood", &self.stood.len())
            .field("pending", &self.pending)
            .finish_non_exhaustive()
    }
}

impl ProfGround {
    /// `turn_ms`: the page's moment past midnight its day's reads turn at (`dayTurnMs()`; 0 at midnight).
    pub fn new(turn_ms: f64) -> Self {
        ProfGround {
            book: ProfBook::new(turn_ms),
            character: None,
            account: None,
            stood: Vec::new(),
            dungeon: None,
            refresh_at: 0.0,
            pixels_at: 0.0,
            failed: None,
            pending: Vec::new(),
            next_id: 0,
            gen: 0,
        }
    }
    fn door<'a>(&self, now: f64) -> Door<'a> {
        Door { now, character: self.character.clone(), account: self.account.clone(), answer: None }
    }
    fn who(&self) -> (Option<String>, Option<String>) {
        (self.account.clone(), self.character.clone())
    }
    fn slot(&self) -> String {
        format!("{}|{}", self.account.as_deref().unwrap_or_default(), self.character.as_deref().unwrap_or_default())
    }
    fn ticket(&mut self, what: Asked, at: f64, ask: Ask) -> ProfAsk {
        self.next_id += 1;
        let id = self.next_id;
        self.pending.push(Pending { id, what, at, who: self.who() });
        ProfAsk { id, ask }
    }

    /// The built pixels the host stands now (every built pixel of the streaming world).
    pub fn stand_pixels(&mut self, stood: Vec<StoodPixel>) {
        self.stood = stood;
    }
    /// The dungeon the player stands in, or None outside one (a dungeon with no identity stands no veins).
    pub fn stand_dungeon(&mut self, dungeon: Option<StoodDungeon>) {
        self.dungeon = dungeon;
    }

    /// The state read (`refresh`): None with no character, or inside the book's backoff after a failed read.
    pub fn ask_state(&mut self, now: f64) -> Option<ProfAsk> {
        let c = self.character.clone()?;
        if self.failed.as_ref().is_some_and(|(at, key)| *key == self.slot() && now - at < STATE_ASK_GAP_MS) {
            return None;
        }
        let ask = account_prof_state(&Value::from(c)).ok()?;
        Some(self.ticket(Asked::State, now, ask))
    }
    /// The witnesses' word on `want`'s pixels not yet known today (`askPixels`): None where none is wanted.
    pub fn ask_pixels(&mut self, now: f64, want: &[(i32, i32)]) -> Option<ProfAsk> {
        if self.book.state.open == Some(false) {
            return None;
        }
        let c = self.character.clone()?;
        let h = self.door(now);
        let list: Vec<Value> =
            want.iter().map(|&(x, y)| json!([x, y])).filter(|xy| self.book.pixel_wanted(&h, &xy[0], &xy[1])).collect();
        if list.is_empty() {
            return None;
        }
        let sent: Vec<Value> = list.iter().take(PIXELS_MAX).cloned().collect();
        let ask = account_prof_pixels(&Value::from(c), &Value::Array(sent), &json!([])).ok()?;
        Some(self.ticket(Asked::Pixels(list), now, ask))
    }
    /// The stood dungeon's word (`askDungeon`): None outside one or where it is known today.
    pub fn ask_dungeon(&mut self, now: f64) -> Option<ProfAsk> {
        let id = jnum(self.dungeon.as_ref()?.id);
        if self.book.state.open == Some(false) || !self.book.dungeon_wanted(&self.door(now), &id) {
            return None;
        }
        let c = self.character.clone()?;
        let ask = account_prof_pixels(&Value::from(c), &json!([]), &json!([id])).ok()?;
        Some(self.ticket(Asked::Dungeon(id), now, ask))
    }

    /// The requests due at `now`, on gatherHost.js tick's schedule: the state when stale (at most every 30 s); with the
    /// professions open, the stood pixels' word, else the dungeon's (at most every 5 s).
    pub fn take_asks(&mut self, now: f64) -> Vec<ProfAsk> {
        let mut out = Vec::new();
        if self.book.stale(&self.door(now)) && now >= self.refresh_at {
            self.refresh_at = now + STATE_ASK_GAP_MS;
            out.extend(self.ask_state(now));
        }
        if self.book.state.open != Some(true) || now < self.pixels_at {
            return out;
        }
        let h = self.door(now);
        let want: Vec<(i32, i32)> = self
            .stood
            .iter()
            .map(|s| (s.x, s.y))
            .filter(|&(x, y)| self.book.pixel_wanted(&h, &json!(x), &json!(y)))
            .collect();
        if !want.is_empty() {
            self.pixels_at = now + PIXELS_ASK_GAP_MS;
            out.extend(self.ask_pixels(now, &want));
        } else if self.dungeon.is_some() {
            let id = self.dungeon.as_ref().map_or(Value::Null, |d| jnum(d.id));
            if self.book.dungeon_wanted(&h, &id) {
                self.pixels_at = now + PIXELS_ASK_GAP_MS;
                out.extend(self.ask_dungeon(now));
            }
        }
        out
    }

    /// The service's answer (`call`'s `{ ok, data }` or `{ ok: false, error }`) to ticket `id`, heard at `now`. The book
    /// keeps it as its own read would; an answer for another character or account than now's is dropped. Whether the
    /// ticket was one of this book's.
    pub fn heard(&mut self, id: u64, answer: &Value, now: f64) -> bool {
        let Some(i) = self.pending.iter().position(|p| p.id == id) else { return false };
        let p = self.pending.remove(i);
        if p.who != self.who() {
            return true;
        }
        let changed = match &p.what {
            Asked::State => {
                let mut h = Door { answer: Some(answer), ..self.door(now) };
                let r = self.book.refresh(&mut h, true);
                let ok = r.get("ok") == Some(&Value::Bool(true));
                // profBook.js refresh keeps a failed read for its backoff; gatherHost.js asks again at once on a good one
                self.failed = (!ok).then(|| (now, self.slot()));
                if ok {
                    self.refresh_at = 0.0;
                }
                true
            }
            // a pixel's or a dungeon's day is the ask's (the book's reads take it before the answer comes)
            Asked::Pixels(list) => {
                let mut h = Door { answer: Some(answer), ..self.door(p.at) };
                !self.book.ask_pixels(&mut h, list).is_empty()
            }
            Asked::Dungeon(d) => {
                let mut h = Door { answer: Some(answer), ..self.door(p.at) };
                self.book.ask_dungeon(&mut h, d)
            }
        };
        if changed {
            self.gen += 1;
        }
        true
    }

    /// What the gathering host stands at `now`.
    pub fn ground(&mut self, now: f64) -> GatherGround {
        let day = utc_day_of_ms(now);
        let open = self.book.state.open;
        let h = self.door(now);
        let spec = |book: &mut ProfBook, p: &str, rank: &str| {
            book.track(&h, p).get("specs").and_then(|s| s.get(rank)).and_then(Value::as_str).map(str::to_string)
        };
        let word = BookWord {
            open: open == Some(true),
            herbalism100: spec(&mut self.book, "herbalism", "100"),
            mining100: spec(&mut self.book, "mining", "100"),
        };
        let seasonal_eye = word.herbalism100.as_deref() == Some(SEASONAL_EYE);
        let surveyed = word.mining100.as_deref() == Some(SURVEYOR);
        let num = |f: &Value, k: &str| f.get(k).and_then(Value::as_f64);
        let confirmed_of = |f: &Option<Value>| {
            f.as_ref()
                .and_then(|f| f.get("state"))
                .and_then(Value::as_str)
                .is_some_and(|s| s == "confirmed" || s == "disputed")
        };
        let pixels = self
            .stood
            .iter()
            .map(|s| {
                let mut row = PixelGround {
                    x: s.x,
                    y: s.y,
                    bare: true,
                    fact: None,
                    confirmed: false,
                    herbs: Vec::new(),
                    veins: Vec::new(),
                    boulders: Vec::new(),
                    trees: Vec::new(),
                };
                if open != Some(true) {
                    return row;
                }
                row.fact = self.book.pixel(&h, &json!(s.x), &json!(s.y));
                row.confirmed = confirmed_of(&row.fact);
                if let Some(f) = row.fact.as_ref().filter(|_| row.confirmed) {
                    let jungle = f.get("jungle") == Some(&Value::Bool(true));
                    if num(f, "climate") != Some(s.climate) || num(f, "region") != s.region || jungle != s.jungle {
                        return row;
                    }
                }
                let g = Ground {
                    x: f64::from(s.x),
                    y: f64::from(s.y),
                    day,
                    climate: s.climate,
                    region: s.region,
                    confirmed: row.confirmed,
                    jungle: s.jungle,
                };
                row.bare = false;
                row.herbs = herb_patches(&g, seasonal_eye);
                row.veins = veins(&g, surveyed);
                row.boulders = boulders(&g);
                row.trees = trees(&g);
                row
            })
            .collect();
        let dungeon = self.dungeon.as_ref().filter(|_| open == Some(true)).map(|d| {
            let fact = self.book.dungeon(&h, &jnum(d.id));
            let confirmed = confirmed_of(&fact);
            let bare = fact
                .as_ref()
                .is_some_and(|f| confirmed && (num(f, "climate") != Some(d.climate) || num(f, "region") != d.region));
            let veins = if bare { Vec::new() } else { dungeon_veins(d.id, day, d.climate, confirmed) };
            DungeonGround { id: d.id, bare, fact, confirmed, veins }
        });
        let taken = self.book.state.taken.iter().filter_map(Value::as_str).map(str::to_string).collect();
        GatherGround { open, day, pixels, dungeon, taken, gen: self.gen, word }
    }
}
