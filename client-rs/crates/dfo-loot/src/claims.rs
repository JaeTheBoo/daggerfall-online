//! The claimer's ledger (`src/systems/loot/claimLedger.js`): a take of a shared piece is a claim. The piece is lifted
//! out of the taker's hands until the container's authority answers; a grant gives it back, a refusal says
//! `ROOM_TAKEN_TEXT` unless a sibling claim on that place was granted. A claim with no verdict lapses (its piece reads
//! as back in the container), is said again with the same id until answered, and is given up past the keep. The
//! claimer's own teardown keeps every claim still in flight. The legacy ask (an older owner's whole-pile grant) is
//! latched here by body.
//!
//! The player's hands are the caller's ([`ClaimHands`]); the carry gate's weight is [`ClaimLedger::claimed_kg`].

use std::collections::VecDeque;

use dfo_items::Item;
use serde_json::{Map, Value};

use crate::shared::js;

/// How long a claim waits for its verdict.
pub const CLAIM_KEEP_MS: f64 = 300_000.0;
/// A claim with no verdict is said again after this, then twice as long, up to `CLAIM_RESEND_MAX_MS`.
pub const CLAIM_RESEND_MS: f64 = 1000.0;
pub const CLAIM_RESEND_MAX_MS: f64 = 8000.0;
/// How long a legacy grant may be late.
pub const LEGACY_ASK_KEEP_MS: f64 = CLAIM_KEEP_MS;
/// The most claims the ledger holds; the oldest answered go first.
pub const CLAIMS_KEPT_MAX: usize = 512;
/// The most bodies a legacy ask is latched for.
const ASKS_KEPT_MAX: usize = 256;
/// src/systems/roomLoot.js `ROOM_CLAIM_TIMEOUT_MS`: a claim with no verdict inside this lapses.
pub const ROOM_CLAIM_TIMEOUT_MS: f64 = 4000.0;
/// The places a granted claim is remembered for (src/systems/roomLoot.js `ROOM_CLAIMS_MAX` four times).
const WON_MAX: usize = 32 * 4;
/// The loser's line.
pub const ROOM_TAKEN_TEXT: &str = "Someone took that first.";

/// The player's hands, as the ledger moves a piece through them (src/systems/roomLoot.js liftPiece, givePiece).
pub trait ClaimHands {
    /// Lifts `n` of `item` out of the hands; answers how many it found.
    fn lift(&mut self, item: &Item, n: f64) -> f64;
    /// Gives `n` of `item` to the hands; `from` the realm character who put a stored piece down.
    fn give(&mut self, item: &Item, n: f64, from: Option<&str>);
    /// Says a line to the player.
    fn say(&mut self, line: &str);
    /// A fresh claim id.
    fn new_id(&mut self) -> String;
}

/// Where in a container a claim stands: a base place or a stored piece's id.
#[derive(Clone, Debug, PartialEq)]
pub enum ClaimRef {
    Place(f64),
    Stored(String),
}

/// One claim.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub id: String,
    pub container: String,
    pub at_ref: ClaimRef,
    pub n: f64,
    pub item: Item,
    /// How many of the piece the lift found.
    pub give: f64,
    pub at: f64,
    pub lapsed: bool,
    pub done: bool,
    pub wait: f64,
    pub next_at: f64,
    /// The one peer whose verdict lands it.
    pub by: Option<String>,
    /// What the transport needs to say it again.
    pub meta: Map<String, Value>,
}

impl Claim {
    fn place_key(&self) -> String {
        match &self.at_ref {
            ClaimRef::Place(p) => format!("{}|{}", self.container, js::number_to_string(*p)),
            ClaimRef::Stored(s) => format!("{}|{s}", self.container),
        }
    }
    fn putter(&self) -> Option<String> {
        match &self.at_ref {
            ClaimRef::Stored(s) => putter_of(s),
            ClaimRef::Place(_) => None,
        }
    }
}

/// src/systems/roomLoot.js `putterOf(id)`: the realm character a stored piece's id names (`.r<20 hex>:<digits>` at its end).
pub fn putter_of(id: &str) -> Option<String> {
    let (head, digits) = id.rsplit_once(':')?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (_, ch) = head.rsplit_once('.')?;
    let ok = ch.len() == 21
        && ch.starts_with('r')
        && ch[1..].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    ok.then(|| ch.to_string())
}

/// The clock's work (`due`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Due {
    pub lapsed: Vec<Claim>,
    pub resay: Vec<Claim>,
    pub expired: Vec<Claim>,
}

/// The claims in flight on a container: each base place's count and each stored piece's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pending {
    pub places: Vec<(f64, f64)>,
    pub stored: Vec<(String, f64)>,
}

/// `createClaimLedger(...)`.
#[derive(Clone, Debug)]
pub struct ClaimLedger {
    pub keep_ms: f64,
    pub lapse_ms: f64,
    pub resend_ms: f64,
    pub resend_max: f64,
    claims: Vec<Claim>,
    won: VecDeque<String>,
    asks: Vec<(String, Vec<f64>)>,
}

impl Default for ClaimLedger {
    fn default() -> Self {
        ClaimLedger::new(CLAIM_KEEP_MS, ROOM_CLAIM_TIMEOUT_MS, CLAIM_RESEND_MS, CLAIM_RESEND_MAX_MS)
    }
}

fn add(list: &mut Vec<(f64, f64)>, k: f64, n: f64) {
    match list.iter_mut().find(|(q, _)| *q == k) {
        Some(e) => e.1 += n,
        None => list.push((k, n)),
    }
}

impl ClaimLedger {
    pub fn new(keep_ms: f64, lapse_ms: f64, resend_ms: f64, resend_max: f64) -> Self {
        ClaimLedger {
            keep_ms,
            lapse_ms,
            resend_ms,
            resend_max,
            claims: Vec::new(),
            won: VecDeque::new(),
            asks: Vec::new(),
        }
    }

    /// The claims held (open, or answered and kept).
    pub fn size(&self) -> usize {
        self.claims.len()
    }

    /// What the claims in flight and not lapsed weigh (`piece_kg(item, give)`), or `None` once none is.
    pub fn claimed_kg(&self, piece_kg: &dyn Fn(&Item, f64) -> f64) -> Option<f64> {
        let live: Vec<&Claim> = self.claims.iter().filter(|c| !c.done && !c.lapsed).collect();
        (!live.is_empty()).then(|| live.iter().map(|c| piece_kg(&c.item, c.give)).sum())
    }

    /// `take(container, ref, item, n, meta, now)`: a take of `n` of `item`, lifted out of the hands now, standing as
    /// a claim until its verdict. `meta`'s `by` names the claim's authority.
    #[allow(clippy::too_many_arguments)]
    pub fn take(
        &mut self,
        hands: &mut dyn ClaimHands,
        container: &str,
        at_ref: ClaimRef,
        item: Item,
        n: f64,
        mut meta: Map<String, Value>,
        now: f64,
    ) -> Claim {
        let give = hands.lift(&item, n);
        let by = meta.remove("by").and_then(|v| v.as_str().map(str::to_string));
        let c = Claim {
            id: hands.new_id(),
            container: container.into(),
            at_ref,
            n,
            item,
            give,
            at: now,
            lapsed: false,
            done: false,
            wait: self.resend_ms,
            next_at: now + self.resend_ms,
            by,
            meta,
        };
        self.claims.retain(|x| x.id != c.id);
        self.claims.push(c.clone());
        self.trim();
        c
    }

    /// `pending(container)`: the claims in flight and not lapsed on a container.
    pub fn pending(&self, container: &str) -> Pending {
        let mut out = Pending::default();
        for c in self.claims.iter().filter(|c| c.container == container && !c.done && !c.lapsed) {
            match &c.at_ref {
                ClaimRef::Place(p) => add(&mut out.places, *p, c.n),
                ClaimRef::Stored(s) => match out.stored.iter_mut().find(|(q, _)| q == s) {
                    Some(e) => e.1 += c.n,
                    None => out.stored.push((s.clone(), c.n)),
                },
            }
        }
        out
    }

    /// `resolve(id, g, { from, withdrawn })`: a verdict on a claim of this player's. Answers the claim, or `None` for
    /// one never made, answered already, or named by anyone but its authority.
    pub fn resolve(
        &mut self,
        hands: &mut dyn ClaimHands,
        id: &str,
        g: f64,
        from: Option<&str>,
        withdrawn: bool,
    ) -> Option<Claim> {
        let c = self.claims.iter_mut().find(|c| c.id == id)?;
        if c.done {
            return None;
        }
        if let (Some(f), Some(by)) = (from, c.by.as_deref()) {
            if by != f {
                return None;
            }
        }
        c.done = true;
        let c = c.clone();
        let key = c.place_key();
        if g > 0.0 {
            hands.give(&c.item, g.min(c.give), c.putter().as_deref());
            if !self.won.contains(&key) {
                self.won.push_back(key);
            }
            while self.won.len() > WON_MAX {
                self.won.pop_front();
            }
        } else if !withdrawn && !self.won.contains(&key) {
            hands.say(ROOM_TAKEN_TEXT);
        }
        Some(c)
    }

    /// `due(now)`: the claims that just lapsed, the claims to say again (their wait doubling) and those given up.
    pub fn due(&mut self, now: f64) -> Due {
        let mut out = Due::default();
        let (mut lapsed, mut resay) = (Vec::new(), Vec::new());
        let mut keep = Vec::with_capacity(self.claims.len());
        for mut c in std::mem::take(&mut self.claims) {
            if now - c.at > self.keep_ms {
                if !c.done {
                    out.expired.push(c);
                }
                continue;
            }
            if !c.done {
                if !c.lapsed && now - c.at >= self.lapse_ms {
                    c.lapsed = true;
                    lapsed.push(keep.len());
                }
                if now >= c.next_at {
                    c.wait = self.resend_max.min(c.wait * 2.0);
                    c.next_at = now + c.wait;
                    resay.push(keep.len());
                }
            }
            keep.push(c);
        }
        // the JS hands back the live claims: each as it stands after the whole pass
        out.lapsed = lapsed.iter().map(|&i| keep[i].clone()).collect();
        out.resay = resay.iter().map(|&i| keep[i].clone()).collect();
        self.claims = keep;
        out
    }

    /// `keep(which, now)`: the claimer's own teardown - every claim in flight, not lapsed (nor past the timeout at
    /// `now`) and `which` names goes with its claimer: its piece given, the claim resolved. Answers the claims kept.
    pub fn keep(&mut self, hands: &mut dyn ClaimHands, which: &dyn Fn(&Claim) -> bool, now: Option<f64>) -> Vec<Claim> {
        let mut kept = Vec::new();
        for c in self.claims.iter_mut() {
            if c.done || c.lapsed || now.is_some_and(|t| t - c.at >= self.lapse_ms) || !which(c) {
                continue;
            }
            c.done = true;
            let putter = c.putter();
            hands.give(&c.item, c.give, putter.as_deref());
            kept.push(c.clone());
        }
        kept
    }

    /// `open(container)`: the claims not yet answered, on a container or on any.
    pub fn open(&self, container: Option<&str>) -> Vec<&Claim> {
        self.claims.iter().filter(|c| !c.done && container.is_none_or(|k| c.container == k)).collect()
    }

    /// `get(id)`.
    pub fn get(&self, id: &str) -> Option<&Claim> {
        self.claims.iter().find(|c| c.id == id)
    }

    fn trim(&mut self) {
        if self.claims.len() <= CLAIMS_KEPT_MAX {
            return;
        }
        let mut over = self.claims.len() - CLAIMS_KEPT_MAX;
        self.claims.retain(|c| {
            if over > 0 && c.done {
                over -= 1;
                return false;
            }
            true
        });
    }

    /// `ask(key, now)`: a take frame left for a body, latched and counted.
    pub fn ask(&mut self, key: &str, now: f64) {
        let mut list = match self.asks.iter().position(|(k, _)| k == key) {
            Some(i) => self.asks.remove(i).1,
            None => Vec::new(),
        };
        list.push(now);
        self.asks.push((key.into(), list));
        while self.asks.len() > ASKS_KEPT_MAX {
            self.asks.remove(0);
        }
    }

    /// `askedWithin(key, now, windowMs)`.
    pub fn asked_within(&self, key: &str, now: f64, window_ms: f64) -> bool {
        self.asks.iter().find(|(k, _)| k == key).is_some_and(|(_, l)| l.iter().any(|t| now - t <= window_ms))
    }

    /// `landAsk(key, now, keepFor)`: a grant for a body arrived - spends the oldest ask still inside `keep_for` and
    /// answers whether there was one.
    pub fn land_ask(&mut self, key: &str, now: f64, keep_for: f64) -> bool {
        let Some(i) = self.asks.iter().position(|(k, _)| k == key) else {
            return false;
        };
        let list = &mut self.asks[i].1;
        while list.first().is_some_and(|t| now - t > keep_for) {
            list.remove(0);
        }
        let had = !list.is_empty();
        if had {
            list.remove(0);
        }
        if list.is_empty() {
            self.asks.remove(i);
        }
        had
    }

    /// `clear()`: everything forgotten.
    pub fn clear(&mut self) {
        self.claims.clear();
        self.won.clear();
        self.asks.clear();
    }
}
