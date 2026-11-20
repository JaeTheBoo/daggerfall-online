//! The duel as a state machine: the three-step handshake, the ring, the blows sent for the relay to referee, and the
//! referee's end. Ported from `src/net/duel/duelSession.js`; everything the game owns (the socket, the bodies, the
//! clock, the dice for a duel's id) comes through [`DuelHost`].
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::js;
use dfo_motor::jsmath;

/// `DUEL_RADIUS_M`: the ring's radius, metres.
pub const DUEL_RADIUS_M: f64 = 12.0;
/// `DUEL_RANGE_M`: how near two bodies stand to challenge, accept and start, metres.
pub const DUEL_RANGE_M: f64 = 10.0;
/// `DUEL_ASK_TTL_MS`: an ask stands this long.
pub const DUEL_ASK_TTL_MS: f64 = 30_000.0;
/// `DUEL_START_WAIT_MS`: a yes waits this long for the start.
pub const DUEL_START_WAIT_MS: f64 = 8000.0;
/// `DUEL_COUNTDOWN_MS`: blows count once this has passed.
pub const DUEL_COUNTDOWN_MS: f64 = 3000.0;
/// `DUEL_MAX_MS`: a duel standing this long is a draw.
pub const DUEL_MAX_MS: f64 = 5.0 * 60_000.0;
/// `DUEL_GONE_MS`: the opponent unreachable this long ends the duel.
pub const DUEL_GONE_MS: f64 = 10_000.0;
/// `DUEL_OUT_SLACK_M`: metres past the ring's edge that count as having left it.
pub const DUEL_OUT_SLACK_M: f64 = 4.0;
/// `DUEL_OUT_MS`: the opponent past the slack this long ends the duel.
pub const DUEL_OUT_MS: f64 = 2000.0;
/// `DUEL_HEAL_HOLD_MS`: an ended duel is let go this long after its end.
pub const DUEL_HEAL_HOLD_MS: f64 = 2000.0;
/// `DUEL_OUTBOX_TTL_MS`: a held handshake or end frame waits this long for the socket.
pub const DUEL_OUTBOX_TTL_MS: f64 = 6000.0;
/// `DUEL_REASK_MS`: a declined or lapsed challenger's next ask is answered no for this long.
pub const DUEL_REASK_MS: f64 = 15_000.0;
/// `NATIVES_PER_M`: world natives in a metre.
pub const NATIVES_PER_M: f64 = 40.0;
/// `DUEL_REF_LATE_MS`: how far past the referee's windows a silent duel lets go here.
pub const DUEL_REF_LATE_MS: f64 = 10_000.0;
/// `DUEL_REF_TEXT.refused`.
pub const DUEL_REF_TEXT_REFUSED: &str = "The duel could not be refereed and is called off.";
/// `DUEL_REF_TEXT.old`.
pub const DUEL_REF_TEXT_OLD: &str = "The server cannot referee a duel yet.";

fn is_pos(v: &[f64]) -> bool {
    v.len() >= 3 && v[..3].iter().all(|x| x.is_finite())
}

/// `groundDistance`: the ground (x, z) distance between two points of one frame; Infinity when either is not a point.
pub fn ground_distance(a: &[f64], b: &[f64]) -> f64 {
    if !is_pos(a) || !is_pos(b) {
        return f64::INFINITY;
    }
    jsmath::hypot2(a[0] - b[0], a[2] - b[2])
}

/// `ringCentre`: the midpoint on the ground and the lower height, or None when either is not a point.
pub fn ring_centre(a: &[f64], b: &[f64]) -> Option<[f64; 3]> {
    if !is_pos(a) || !is_pos(b) {
        return None;
    }
    Some([(a[0] + b[0]) / 2.0, jsmath::min(a[1], b[1]), (a[2] + b[2]) / 2.0])
}

/// `clampToRing`: a body at `pos` of capsule `body_r` kept within `radius - body_r` of `centre` on the ground. The
/// clamped `[x, z]`, or None when already inside (or either is not a point). JS defaults: radius DUEL_RADIUS_M, body 0.
pub fn clamp_to_ring(pos: &[f64], centre: &[f64], radius: f64, body_r: f64) -> Option<[f64; 2]> {
    if !is_pos(pos) || !is_pos(centre) {
        return None;
    }
    let lim = jsmath::max(0.0, radius - body_r);
    let dx = pos[0] - centre[0];
    let dz = pos[2] - centre[2];
    let d = jsmath::hypot2(dx, dz);
    if d <= lim {
        return None;
    }
    if d < 1e-9 {
        return Some([centre[0], centre[2]]);
    }
    let k = lim / d;
    Some([centre[0] + dx * k, centre[2] + dz * k])
}

/// `worldGroundMetres`: the ground distance between two world points, metres.
pub fn world_ground_metres(a: &[f64], b: &[f64]) -> f64 {
    ground_distance(a, b) / NATIVES_PER_M
}

/// `duelLostText`: a duel I lost, and why.
pub fn duel_lost_text(why: &str, name: &str) -> String {
    match why {
        "yield" => format!("You yield. {name} wins the duel."),
        "fell" => format!("You have fallen. {name} wins the duel."),
        _ => format!("You left the duel. {name} wins it."),
    }
}

/// `duelWonText`: a duel I won, and why.
pub fn duel_won_text(why: &str, name: &str) -> String {
    match why {
        "fell" => format!("{name} has fallen. You won the duel!"),
        "yield" => format!("{name} yields. You won the duel!"),
        _ => format!("{name} left the duel. You won!"),
    }
}

/// `duelWhyText`: the words for why a duel or an ask ended (the wire's DUEL_WHY codes). JS default name: "They".
pub fn duel_why_text(why: &str, name: &str) -> String {
    match why {
        "declined" => format!("{name} declined the duel."),
        "busy" => format!("{name} cannot duel right now."),
        "timeout" => "The duel challenge lapsed.".to_string(),
        "range" => format!("You are more than {DUEL_RANGE_M} m apart. The duel is called off."),
        "outdoors" => "A duel must be fought outdoors. The duel is called off.".to_string(),
        "left" => "The duel is called off. A duelist left the ring.".to_string(),
        "dead" => "The duel is called off. A duelist was killed by something else.".to_string(),
        "draw" => "Time is up. The duel is a draw.".to_string(),
        "fell" => format!("{name} has fallen. You won the duel!"),
        "yield" => format!("{name} yields. You won the duel!"),
        _ => format!("{name} called off the duel."),
    }
}

/// A ring on the foes frame for onlookers (`validRingRecord`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RingRecord {
    /// The duel's id.
    pub s: String,
    /// The ring's centre in the world frame.
    pub c: [f64; 3],
    /// The opponent's peer id.
    pub p: String,
}

fn sid_ok(s: &str) -> bool {
    (6..=16).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// `validRingRecord`: the owner's ring as the foes frame carries it, or None for anything that is not one.
pub fn valid_ring_record(r: &Value) -> Option<RingRecord> {
    let o = r.as_object()?;
    let s = o.get("s")?.as_str().filter(|s| sid_ok(s))?;
    let p = o.get("p")?.as_str().filter(|p| js::id_ok(p))?;
    let c = o.get("c")?.as_array()?;
    if c.len() != 3 {
        return None;
    }
    let mut v = [0.0; 3];
    for (i, x) in c.iter().enumerate() {
        v[i] = x.as_f64().filter(|x| x.is_finite())?;
    }
    let max = 1024.0 * 32768.0;
    if v[0] < 0.0 || v[2] < 0.0 || v[0] > max || v[2] > max || v[1].abs() > 1e5 {
        return None;
    }
    Some(RingRecord { s: s.to_string(), c: v, p: p.to_string() })
}

/// One duel frame I send (`{ k, to, s, ... }`): the handshake's, an end, or a numbered blow carrying its body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DuelFrame {
    /// The kind: ask, yes, no, start, cancel, end, strike, spell.
    pub k: String,
    /// The peer it is addressed to.
    pub to: String,
    /// The duel's id.
    pub s: String,
    /// A cancel's or an end's reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// A start's ring centre, world frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub c: Option<[f64; 3]>,
    /// A blow's number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    /// What a blow carries besides (`by`, `p`, `d`, `w`, `sw`, `at`, `el`, `c` - the host's).
    #[serde(flatten)]
    pub body: Map<String, Value>,
}

impl DuelFrame {
    fn new(k: &str, to: &str, s: &str) -> Self {
        DuelFrame { k: k.into(), to: to.into(), s: s.into(), why: None, c: None, n: None, body: Map::new() }
    }
    fn why(mut self, why: &str) -> Self {
        self.why = Some(why.into());
        self
    }
}

/// A peer's duel frame, projected by the wire (net/wire.js validDuelData) and addressed to me.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DuelIn {
    /// Its kind.
    pub k: String,
    /// The duel's id.
    pub s: String,
    /// A cancel's or end's reason.
    #[serde(default)]
    pub why: Option<String>,
    /// A start's ring centre.
    #[serde(default)]
    pub c: Option<[f64; 3]>,
}

/// One fighter's vitality as the referee says it: `[id, hp, max]`.
pub type DuelVital = (String, i64, i64);

/// The referee's word on my duel (`dref`, projected by net/wire.js validDuelRefOut).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DuelRefIn {
    /// bout, hp, end or no.
    pub k: String,
    /// The duel's id.
    pub s: String,
    /// Both fighters' vitality (bout, hp).
    #[serde(default)]
    pub h: Option<Vec<DuelVital>>,
    /// The winner's peer id, '' for none (end).
    #[serde(default)]
    pub w: Option<String>,
    /// Its DUEL_WHY word (end, no).
    #[serde(default)]
    pub why: Option<String>,
    /// The signed receipt of a bout won (end).
    #[serde(default)]
    pub rc: Option<String>,
}

/// How a duel ended here: `{ why, won, lost, by }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DuelEnd {
    /// The wire's word.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// I won it.
    pub won: bool,
    /// I lost it.
    pub lost: bool,
    /// 'me' or 'them'.
    pub by: String,
}

/// The duel I fight (or whose end is held for its let-go).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Duel {
    /// The opponent's peer id.
    pub peer: String,
    /// The duel's id.
    pub s: String,
    /// The ring's centre, world frame.
    pub c: [f64; 3],
    /// The opponent's account as the relay stamped it.
    pub sub: Option<String>,
    /// When it began here.
    pub started_at: f64,
    /// The last blow's number.
    pub n: u32,
    /// 'live' or 'over'.
    pub phase: String,
    /// When it ended here.
    pub over_at: f64,
    /// How it ended.
    pub end: Option<DuelEnd>,
    /// Since when the opponent is unreachable.
    pub gone_since: Option<f64>,
    /// Since when the opponent stands past the ring.
    pub out_since: Option<f64>,
    /// "Fight!" said.
    pub fight_said: bool,
    /// The referee's vitality, both fighters'.
    pub h: Option<Vec<DuelVital>>,
}

/// What a call answers: `{ ok, why? }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DuelAnswer {
    /// Done.
    pub ok: bool,
    /// Why not, in the player's words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl DuelAnswer {
    fn yes() -> Self {
        DuelAnswer { ok: true, why: None }
    }
    fn no(why: Option<&str>) -> Self {
        DuelAnswer { ok: false, why: why.map(str::to_string) }
    }
}

/// The game's side of a duel (createDuelManager's options). Every method has the JS default.
pub trait DuelHost {
    /// `send`: true when the frame left the socket.
    fn send(&mut self, frame: &DuelFrame) -> bool;
    /// `now`: a monotonic clock, ms.
    fn now(&self) -> f64;
    /// `rand`: Math.random, for a duel's id.
    fn rand(&mut self) -> f64;
    /// `say`: a line on the social tab.
    fn say(&mut self, _text: &str) {}
    /// `peerName`.
    fn peer_name(&self, _id: &str) -> Option<String> {
        None
    }
    /// `selfId`.
    fn self_id(&self) -> String {
        String::new()
    }
    /// `near`: the two bodies within DUEL_RANGE_M.
    fn near(&self, _peer: &str) -> bool {
        true
    }
    /// `can`: None when I can duel now, else the DUEL_WHY code ('outdoors', 'dead', 'busy').
    fn can(&self) -> Option<String> {
        None
    }
    /// `ringFor`: the ring's centre for me and that peer, world frame.
    fn ring_for(&self, _peer: &str) -> Option<[f64; 3]> {
        None
    }
    /// `reaches`: does a socket of mine report them.
    fn reaches(&self, _peer: &str) -> bool {
        true
    }
    /// `myPos`: my feet, world frame.
    fn my_pos(&self) -> Option<[f64; 3]> {
        None
    }
    /// `peerPos`: the peer's feet, world frame.
    fn peer_pos(&self, _peer: &str) -> Option<[f64; 3]> {
        None
    }
    /// `onPrompt`: an ask came in.
    fn on_prompt(&mut self, _peer: &str) {}
    /// `onStart`: the duel is live.
    fn on_start(&mut self, _duel: &Duel) {}
    /// `onHp`: the referee's word that a blow landed.
    fn on_hp(&mut self, _g: &DuelRefIn, _duel: &Duel) {}
    /// `onBout`: the referee set the bout.
    fn on_bout(&mut self, _duel: &Duel) {}
    /// `onEnd`: the duel is over.
    fn on_end(&mut self, _duel: &Duel, _end: &DuelEnd) {}
    /// `onReceipt`: the referee's signed receipt for a bout won.
    fn on_receipt(&mut self, _rc: &str) {}
    /// `onHeal`: the ended duel let go.
    fn on_heal(&mut self, _duel: &Duel) {}
    /// `mgr.onChange`: the rows should redraw.
    fn on_change(&mut self) {}
}

#[derive(Clone, Debug)]
struct Ask {
    peer: String,
    s: String,
    at: f64,
    sub: Option<String>,
}

#[derive(Clone, Debug)]
struct Pending {
    peer: String,
    s: String,
    at: f64,
    c: [f64; 3],
    sub: Option<String>,
}

/// One standing ask at me, for the prompt (`asks()`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AskRow {
    /// Who asks.
    pub peer: String,
    /// When it came.
    pub at: f64,
}

/// `createDuelManager`: the duels a player has going - at most one, plus asks in and out.
#[derive(Clone, Debug, Default)]
pub struct DuelManager {
    outgoing: Option<Ask>,
    incoming: Vec<Ask>,
    quiet: Vec<(String, f64)>,
    waiting: Option<Ask>,
    starting: Option<Pending>,
    duel: Option<Duel>,
    outbox: Vec<(DuelFrame, f64)>,
    answered: Vec<(String, f64)>,
}

fn can_why(no: Option<&str>) -> String {
    match no {
        Some("outdoors") => "a duel is fought outdoors".into(),
        Some("dead") => "you have fallen".into(),
        _ => "you are busy".into(),
    }
}

impl DuelManager {
    /// A manager with nothing going.
    pub fn new() -> Self {
        Self::default()
    }

    fn name_of(h: &impl DuelHost, id: &str) -> String {
        h.peer_name(id).unwrap_or_else(|| "Someone".into())
    }

    /// The duel's id: ten base-36 characters off `rand` (`mint`).
    fn mint(h: &mut impl DuelHost) -> String {
        let mut s = String::new();
        while s.len() < 10 {
            let r = js::radix36_fraction(h.rand());
            s.push_str(r.get(2..).unwrap_or(""));
        }
        s.truncate(10);
        s
    }

    fn once(h: &mut impl DuelHost, f: DuelFrame) -> bool {
        h.send(&f)
    }

    fn post(&mut self, h: &mut impl DuelHost, f: DuelFrame) -> bool {
        let ok = h.send(&f);
        if !ok {
            self.outbox.push((f, h.now()));
        }
        ok
    }

    fn flush(&mut self, h: &mut impl DuelHost) {
        let t = h.now();
        let mut keep = Vec::new();
        for (f, at) in std::mem::take(&mut self.outbox) {
            if t - at > DUEL_OUTBOX_TTL_MS {
                continue;
            }
            if !h.send(&f) {
                keep.push((f, at));
            }
        }
        self.outbox = keep;
    }

    fn incoming_get(&self, peer: &str) -> Option<&Ask> {
        self.incoming.iter().find(|a| a.peer == peer)
    }

    fn incoming_delete(&mut self, peer: &str) -> bool {
        let n = self.incoming.len();
        self.incoming.retain(|a| a.peer != peer);
        n != self.incoming.len()
    }

    fn incoming_set(&mut self, a: Ask) {
        match self.incoming.iter_mut().find(|x| x.peer == a.peer) {
            Some(x) => *x = a,
            None => self.incoming.push(a),
        }
    }

    fn map_get(m: &[(String, f64)], peer: &str) -> Option<f64> {
        m.iter().find(|(p, _)| p == peer).map(|(_, t)| *t)
    }

    fn map_set(m: &mut Vec<(String, f64)>, peer: &str, t: f64) {
        match m.iter_mut().find(|(p, _)| p == peer) {
            Some(x) => x.1 = t,
            None => m.push((peer.to_string(), t)),
        }
    }

    fn live_duel(&self) -> Option<&Duel> {
        self.duel.as_ref().filter(|d| d.phase == "live")
    }

    fn counting(h: &impl DuelHost, d: &Duel) -> bool {
        h.now() - d.started_at < DUEL_COUNTDOWN_MS
    }

    fn begin(&mut self, h: &mut impl DuelHost, peer: &str, s: &str, c: [f64; 3], sub: Option<String>) {
        self.incoming_delete(peer);
        for a in std::mem::take(&mut self.incoming) {
            Self::once(h, DuelFrame::new("no", &a.peer, &a.s));
        }
        if let Some(o) = self.outgoing.take() {
            if o.peer != peer {
                Self::once(h, DuelFrame::new("cancel", &o.peer, &o.s).why("busy"));
            }
        }
        self.waiting = None;
        self.starting = None;
        let d = Duel {
            peer: peer.into(),
            s: s.into(),
            c,
            sub,
            started_at: h.now(),
            n: 0,
            phase: "live".into(),
            over_at: 0.0,
            end: None,
            gone_since: None,
            out_since: None,
            fight_said: false,
            h: None,
        };
        let name = Self::name_of(h, peer);
        h.say(&format!("The duel with {name} begins. Fight in {} seconds!", DUEL_COUNTDOWN_MS / 1000.0));
        h.on_start(&d);
        self.duel = Some(d);
        h.on_change();
    }

    /// An answer owed to nobody's duel goes out at most once a peer each DUEL_REASK_MS (`answer`).
    fn answer(&mut self, h: &mut impl DuelHost, peer: &str, frame: DuelFrame) -> bool {
        let t = h.now();
        if t - Self::map_get(&self.answered, peer).unwrap_or(f64::NEG_INFINITY) < DUEL_REASK_MS {
            return false;
        }
        if self.answered.len() > 64 {
            self.answered.retain(|(_, at)| t - *at < DUEL_REASK_MS);
        }
        Self::map_set(&mut self.answered, peer, t);
        Self::once(h, frame)
    }

    fn engaged_elsewhere(&self, peer: &str) -> bool {
        let p = self
            .duel
            .as_ref()
            .map(|d| d.peer.as_str())
            .or(self.waiting.as_ref().map(|w| w.peer.as_str()))
            .or(self.starting.as_ref().map(|s| s.peer.as_str()))
            .unwrap_or(peer);
        p != peer
    }

    fn finish(
        &mut self,
        h: &mut impl DuelHost,
        why: Option<&str>,
        won: bool,
        lost: bool,
        by: &str,
        text: Option<&str>,
    ) {
        let now = h.now();
        let Some(d) = self.duel.as_mut().filter(|d| d.phase == "live") else { return };
        d.phase = "over".into();
        d.over_at = now;
        let end = DuelEnd { why: why.map(str::to_string), won, lost, by: by.into() };
        d.end = Some(end.clone());
        let w = why.unwrap_or("");
        let name = Self::name_of(h, &d.peer);
        let line = match text {
            Some(t) => t.to_string(),
            None if lost => duel_lost_text(w, &name),
            None if won => duel_won_text(w, &name),
            None if by == "me" => duel_why_text(w, "You"),
            None => duel_why_text(w, &name),
        };
        h.say(&line);
        let d = d.clone();
        h.on_end(&d, &end);
        h.on_change();
    }

    /// `duel`: the duel, also while its end is held.
    pub fn duel(&self) -> Option<&Duel> {
        self.duel.as_ref()
    }

    /// `live`: the duel in play, or None.
    pub fn live(&self) -> Option<&Duel> {
        self.live_duel()
    }

    /// `fighting`: the live duel, past its count.
    pub fn fighting(&self, h: &impl DuelHost) -> bool {
        self.live_duel().is_some_and(|d| !Self::counting(h, d))
    }

    /// `opponent`: the one peer my blows may reach.
    pub fn opponent(&self) -> Option<&str> {
        self.live_duel().map(|d| d.peer.as_str())
    }

    /// `stateFor`: 'none' | 'incoming' | 'outgoing' | 'waiting' | 'live' | 'busy'.
    pub fn state_for(&self, peer: &str) -> &'static str {
        if let Some(d) = &self.duel {
            return if d.peer == peer && d.phase == "live" { "live" } else { "busy" };
        }
        let pend = self.waiting.as_ref().map(|w| w.peer.as_str()).or(self.starting.as_ref().map(|s| s.peer.as_str()));
        if let Some(p) = pend {
            return if p == peer { "waiting" } else { "busy" };
        }
        if self.incoming_get(peer).is_some() {
            return "incoming";
        }
        match &self.outgoing {
            Some(o) if o.peer == peer => "outgoing",
            Some(_) => "busy",
            None => "none",
        }
    }

    /// `request`: challenge `peer`; their own standing ask is taken up instead.
    pub fn request(&mut self, h: &mut impl DuelHost, peer: &str) -> DuelAnswer {
        let st = self.state_for(peer);
        if st == "incoming" {
            return self.accept(h, peer);
        }
        if st != "none" {
            return DuelAnswer::no(Some(match st {
                "outgoing" => "challenge sent",
                "live" => "already duelling",
                _ => "you are busy",
            }));
        }
        if let Some(no) = h.can() {
            return DuelAnswer { ok: false, why: Some(can_why(Some(&no))) };
        }
        if !h.near(peer) {
            return DuelAnswer { ok: false, why: Some(format!("too far away (max {DUEL_RANGE_M} m)")) };
        }
        let s = Self::mint(h);
        if !Self::once(h, DuelFrame::new("ask", peer, &s)) {
            return DuelAnswer::no(Some("try again"));
        }
        self.outgoing = Some(Ask { peer: peer.into(), s, at: h.now(), sub: None });
        let name = Self::name_of(h, peer);
        h.say(&format!("You challenged {name} to a duel."));
        h.on_change();
        DuelAnswer::yes()
    }

    /// `accept`: take up `peer`'s challenge.
    pub fn accept(&mut self, h: &mut impl DuelHost, peer: &str) -> DuelAnswer {
        let Some(a) = self.incoming_get(peer).cloned() else { return DuelAnswer::no(Some("gone")) };
        if self.duel.is_some() || self.waiting.is_some() || self.starting.is_some() {
            return DuelAnswer::no(Some("gone"));
        }
        if let Some(no) = h.can() {
            return DuelAnswer { ok: false, why: Some(can_why(Some(&no))) };
        }
        if !h.near(peer) {
            return DuelAnswer { ok: false, why: Some(format!("too far away (max {DUEL_RANGE_M} m)")) };
        }
        if !Self::once(h, DuelFrame::new("yes", peer, &a.s)) {
            return DuelAnswer::no(Some("try again"));
        }
        self.incoming_delete(peer);
        if let Some(o) = self.outgoing.take() {
            Self::once(h, DuelFrame::new("cancel", &o.peer, &o.s).why("busy"));
        }
        self.waiting = Some(Ask { peer: peer.into(), s: a.s, at: h.now(), sub: a.sub });
        let name = Self::name_of(h, peer);
        h.say(&format!("You accepted {name}'s challenge."));
        h.on_change();
        DuelAnswer::yes()
    }

    /// `decline`: turn `peer`'s challenge down.
    pub fn decline(&mut self, h: &mut impl DuelHost, peer: &str) -> DuelAnswer {
        let Some(a) = self.incoming_get(peer).cloned() else { return DuelAnswer::no(None) };
        self.incoming_delete(peer);
        Self::map_set(&mut self.quiet, peer, h.now());
        Self::once(h, DuelFrame::new("no", peer, &a.s));
        h.on_change();
        DuelAnswer::yes()
    }

    /// `yieldDuel`: give up the live duel - I lose it.
    pub fn yield_duel(&mut self, h: &mut impl DuelHost) -> DuelAnswer {
        let Some(d) = self.live_duel() else { return DuelAnswer::no(None) };
        let f = DuelFrame::new("end", &d.peer, &d.s).why("yield");
        self.post(h, f);
        self.finish(h, Some("yield"), false, true, "me", None);
        DuelAnswer::yes()
    }

    /// `blow`: one of my blows reached my opponent, out as a numbered `strike` or `spell` carrying `body`. Its number,
    /// or 0 when nothing left (the count, no live duel, another kind, the socket).
    // CLIENT-DECIDES: the damage `d` (and the place `p`) a blow carries is my own game's roll; the relay only clips it.
    pub fn blow(&mut self, h: &mut impl DuelHost, kind: &str, body: &Map<String, Value>) -> u32 {
        let Some(d) = self.live_duel() else { return 0 };
        if Self::counting(h, d) || (kind != "strike" && kind != "spell") {
            return 0;
        }
        let n = d.n + 1;
        let mut f = DuelFrame::new(kind, &d.peer, &d.s);
        f.n = Some(n);
        f.body = body.clone();
        for k in ["k", "to", "s", "n"] {
            f.body.remove(k);
        }
        if !Self::once(h, f) {
            return 0;
        }
        if let Some(d) = self.duel.as_mut() {
            d.n = n;
        }
        n
    }

    /// `onFrame`: a peer's frame, projected and addressed to me; `sub` the sender's account as the relay stamped it.
    pub fn on_frame(&mut self, h: &mut impl DuelHost, from: &str, d: &DuelIn, sub: Option<&str>) {
        let sub_s = sub.map(str::to_string);
        match d.k.as_str() {
            "ask" => {
                if self.duel.is_some() || self.waiting.is_some() || self.starting.is_some() {
                    if !self.engaged_elsewhere(from) {
                        self.answer(h, from, DuelFrame::new("no", from, &d.s));
                    }
                    return;
                }
                if let Some(no) = h.can() {
                    let why = if no == "outdoors" { "outdoors" } else { "busy" };
                    self.answer(h, from, DuelFrame::new("cancel", from, &d.s).why(why));
                    return;
                }
                if !h.near(from) {
                    self.answer(h, from, DuelFrame::new("cancel", from, &d.s).why("range"));
                    return;
                }
                if self.outgoing.as_ref().is_some_and(|o| o.peer == from) {
                    // crossed challenges: the smaller id keeps its own ask, the other takes it up
                    if from < h.self_id().as_str() {
                        self.outgoing = None;
                        self.incoming_set(Ask { peer: from.into(), s: d.s.clone(), at: h.now(), sub: sub_s });
                        self.accept(h, from);
                    }
                    return;
                }
                if self.incoming.len() >= 4 && self.incoming_get(from).is_none() {
                    return;
                }
                let t = h.now();
                if self.incoming_get(from).is_none()
                    && t - Self::map_get(&self.quiet, from).unwrap_or(f64::NEG_INFINITY) < DUEL_REASK_MS
                {
                    self.answer(h, from, DuelFrame::new("no", from, &d.s));
                    return;
                }
                if self.quiet.len() > 64 {
                    self.quiet.retain(|(_, at)| t - *at < DUEL_REASK_MS);
                }
                let fresh = self.incoming_get(from).is_none();
                self.incoming_set(Ask { peer: from.into(), s: d.s.clone(), at: t, sub: sub_s });
                if fresh {
                    let name = Self::name_of(h, from);
                    h.say(&format!("{name} challenges you to a duel. Answer on the prompt, or press F on them."));
                    h.on_prompt(from);
                }
                h.on_change();
            }
            "yes" => {
                let mine = self.outgoing.as_ref().is_some_and(|o| o.peer == from && o.s == d.s);
                if !mine || self.duel.is_some() || self.starting.is_some() {
                    let same = self.duel.as_ref().is_some_and(|x| x.peer == from && x.s == d.s);
                    if !same && !self.engaged_elsewhere(from) {
                        let why = if self.duel.is_some() { "busy" } else { "timeout" };
                        self.answer(h, from, DuelFrame::new("cancel", from, &d.s).why(why));
                    }
                    return;
                }
                let s = self.outgoing.take().map(|o| o.s).unwrap_or_default();
                let no = h.can();
                if no.is_some() || !h.near(from) {
                    let why = match no.as_deref() {
                        Some("outdoors") => "outdoors",
                        Some(_) => "busy",
                        None => "range",
                    };
                    Self::once(h, DuelFrame::new("cancel", from, &s).why(why));
                    h.say(&duel_why_text(why, "You"));
                    h.on_change();
                    return;
                }
                let Some(c) = h.ring_for(from) else {
                    Self::once(h, DuelFrame::new("cancel", from, &s).why("range"));
                    h.on_change();
                    return;
                };
                // CLIENT-DECIDES: the ring's centre is the challenger's own measure; the relay only checks both stand in it.
                let mut f = DuelFrame::new("start", from, &s);
                f.c = Some(c);
                if Self::once(h, f) {
                    self.begin(h, from, &s, c, sub_s);
                    return;
                }
                self.starting = Some(Pending { peer: from.into(), s, at: h.now(), c, sub: sub_s });
            }
            "no" => {
                if self.outgoing.as_ref().is_some_and(|o| o.peer == from && o.s == d.s) {
                    self.outgoing = None;
                    let name = Self::name_of(h, from);
                    h.say(&duel_why_text("declined", &name));
                    h.on_change();
                }
            }
            "start" => {
                if self.duel.as_ref().is_some_and(|x| x.peer == from && x.s == d.s) {
                    return;
                }
                let ok = self.waiting.as_ref().is_some_and(|w| w.peer == from && w.s == d.s);
                if !ok {
                    if !self.engaged_elsewhere(from) {
                        let why = if self.duel.is_some() { "busy" } else { "timeout" };
                        self.answer(h, from, DuelFrame::new("cancel", from, &d.s).why(why));
                    }
                    return;
                }
                if let Some(no) = h.can() {
                    let why = if no == "outdoors" { "outdoors" } else { "busy" };
                    Self::once(h, DuelFrame::new("cancel", from, &d.s).why(why));
                    self.waiting = None;
                    h.say(&duel_why_text(why, "You"));
                    h.on_change();
                    return;
                }
                // a projected start always carries its centre; one without is nothing (the JS would throw)
                let Some(c) = d.c else { return };
                let sub = sub_s.or_else(|| self.waiting.as_ref().and_then(|w| w.sub.clone()));
                self.begin(h, from, &d.s, c, sub);
            }
            "cancel" => {
                let why = d.why.as_deref().unwrap_or("cancelled");
                if self.live_duel().is_some_and(|x| x.peer == from && x.s == d.s) {
                    self.finish(h, Some(why), false, false, "them", None);
                    return;
                }
                if self.outgoing.as_ref().is_some_and(|o| o.peer == from && o.s == d.s) {
                    self.outgoing = None;
                    let name = Self::name_of(h, from);
                    h.say(&duel_why_text(why, &name));
                    h.on_change();
                    return;
                }
                if self.waiting.as_ref().is_some_and(|o| o.peer == from && o.s == d.s) {
                    self.waiting = None;
                    let name = Self::name_of(h, from);
                    h.say(&duel_why_text(why, &name));
                    h.on_change();
                    return;
                }
                if self.starting.as_ref().is_some_and(|o| o.peer == from && o.s == d.s) {
                    self.starting = None;
                    h.on_change();
                    return;
                }
                if self.incoming_get(from).is_some_and(|a| a.s == d.s) {
                    self.incoming_delete(from);
                    Self::map_set(&mut self.quiet, from, h.now());
                    if d.why.as_deref() == Some("timeout") {
                        let name = Self::name_of(h, from);
                        h.say(&format!("{name}'s challenge lapsed."));
                    }
                    h.on_change();
                }
            }
            "end" => {
                if !self.live_duel().is_some_and(|x| x.peer == from && x.s == d.s) {
                    return;
                }
                if let (Some(s), Some(dl)) = (sub.filter(|s| !s.is_empty()), self.duel.as_mut()) {
                    if dl.sub.as_deref().is_none_or(str::is_empty) {
                        dl.sub = Some(s.to_string());
                    }
                }
                let why = match d.why.as_deref() {
                    Some("yield") | Some("fell") => Some("cancelled"),
                    w => w,
                };
                self.finish(h, why, false, false, "them", None);
            }
            _ => {}
        }
    }

    /// `onRef`: the referee's word on my duel - `no`, `bout`, `hp` or `end`.
    pub fn on_ref(&mut self, h: &mut impl DuelHost, g: &DuelRefIn) {
        match g.k.as_str() {
            "no" => {
                if self.starting.as_ref().is_some_and(|s| s.s == g.s) {
                    self.starting = None;
                    h.on_change();
                }
                if self.live_duel().is_some_and(|d| d.s == g.s) {
                    self.finish(h, g.why.as_deref(), false, false, "me", Some(DUEL_REF_TEXT_REFUSED));
                }
            }
            "bout" | "hp" => {
                let Some(d) = self.duel.as_mut().filter(|d| d.s == g.s) else { return };
                d.h = g.h.clone();
                let d = d.clone();
                if g.k == "hp" {
                    h.on_hp(g, &d);
                } else {
                    h.on_bout(&d);
                }
                h.on_change();
            }
            "end" => {
                if let Some(rc) = g.rc.as_deref().filter(|r| !r.is_empty()) {
                    h.on_receipt(rc);
                }
                if !self.live_duel().is_some_and(|d| d.s == g.s) {
                    return;
                }
                let me = h.self_id();
                let (won, lost) = match g.w.as_deref() {
                    None => (false, true),
                    Some(w) => (!w.is_empty() && w == me, !w.is_empty() && w != me),
                };
                self.finish(h, g.why.as_deref(), won, lost, if lost { "me" } else { "them" }, None);
            }
            _ => {}
        }
    }

    /// `tick`: the host's frame - lapses, retries, and every rule that ends a live duel here.
    pub fn tick(&mut self, h: &mut impl DuelHost) {
        let t = h.now();
        self.flush(h);
        let peers: Vec<String> = self.incoming.iter().map(|a| a.peer.clone()).collect();
        for p in peers {
            if !h.reaches(&p) {
                self.peer_gone(h, &p);
            }
        }
        let pend: Vec<String> = [
            self.outgoing.as_ref().map(|x| x.peer.clone()),
            self.waiting.as_ref().map(|x| x.peer.clone()),
            self.starting.as_ref().map(|x| x.peer.clone()),
        ]
        .into_iter()
        .flatten()
        .collect();
        for p in pend {
            if !h.reaches(&p) {
                self.peer_gone(h, &p);
            }
        }
        if let Some(o) = self.outgoing.clone().filter(|o| t - o.at > DUEL_ASK_TTL_MS) {
            self.outgoing = None;
            Self::once(h, DuelFrame::new("cancel", &o.peer, &o.s).why("timeout"));
            let name = Self::name_of(h, &o.peer);
            h.say(&format!("{name} did not answer your challenge."));
            h.on_change();
        }
        let lapsed: Vec<String> =
            self.incoming.iter().filter(|a| t - a.at > DUEL_ASK_TTL_MS).map(|a| a.peer.clone()).collect();
        for p in lapsed {
            self.incoming_delete(&p);
            Self::map_set(&mut self.quiet, &p, t);
            let name = Self::name_of(h, &p);
            h.say(&format!("{name}'s challenge lapsed."));
            h.on_change();
        }
        if let Some(w) = self.waiting.clone().filter(|w| t - w.at > DUEL_START_WAIT_MS) {
            self.waiting = None;
            Self::once(h, DuelFrame::new("cancel", &w.peer, &w.s).why("timeout"));
            let name = Self::name_of(h, &w.peer);
            h.say(&format!("{name} never started the duel. It is called off."));
            h.on_change();
        }
        if let Some(st) = self.starting.clone() {
            if t - st.at > DUEL_START_WAIT_MS / 2.0 {
                self.starting = None;
                Self::once(h, DuelFrame::new("cancel", &st.peer, &st.s).why("timeout"));
                h.on_change();
            } else {
                let mut f = DuelFrame::new("start", &st.peer, &st.s);
                f.c = Some(st.c);
                if Self::once(h, f) {
                    self.begin(h, &st.peer, &st.s, st.c, st.sub);
                }
            }
        }
        if self.duel.as_ref().is_some_and(|d| d.phase == "over") {
            if self.duel.as_ref().is_some_and(|d| t - d.over_at >= DUEL_HEAL_HOLD_MS) {
                if let Some(d) = self.duel.take() {
                    h.on_heal(&d);
                }
                h.on_change();
            }
            return;
        }
        let Some(d) = self.live_duel().cloned() else { return };
        if !d.fight_said && !Self::counting(h, &d) {
            if let Some(x) = self.duel.as_mut() {
                x.fight_said = true;
            }
            h.say("Fight!");
        }
        let no = h.can();
        if matches!(no.as_deref(), Some("dead") | Some("outdoors")) {
            let why = if no.as_deref() == Some("dead") { "dead" } else { "left" };
            self.post(h, DuelFrame::new("end", &d.peer, &d.s).why(why));
            let lost = !Self::counting(h, &d);
            self.finish(h, Some(why), false, lost, "me", None);
            return;
        }
        if let Some(me) = h.my_pos() {
            if world_ground_metres(&me, &d.c) > DUEL_RADIUS_M + DUEL_OUT_SLACK_M {
                self.post(h, DuelFrame::new("end", &d.peer, &d.s).why("left"));
                let lost = !Self::counting(h, &d);
                self.finish(h, Some("left"), false, lost, "me", None);
                return;
            }
        }
        if t - d.started_at > DUEL_MAX_MS + DUEL_COUNTDOWN_MS + DUEL_REF_LATE_MS {
            self.finish(h, Some("draw"), false, false, "me", None);
            return;
        }
        if !h.reaches(&d.peer) {
            let since = d.gone_since.unwrap_or(t);
            if let Some(x) = self.duel.as_mut() {
                x.gone_since = Some(since);
            }
            if t - since > DUEL_GONE_MS + DUEL_REF_LATE_MS {
                self.finish(h, Some("cancelled"), false, false, "them", None);
                return;
            }
        } else if let Some(x) = self.duel.as_mut() {
            x.gone_since = None;
        }
        let out = h.peer_pos(&d.peer).is_some_and(|p| world_ground_metres(&p, &d.c) > DUEL_RADIUS_M + DUEL_OUT_SLACK_M);
        if out {
            let since = d.out_since.unwrap_or(t);
            if let Some(x) = self.duel.as_mut() {
                x.out_since = Some(since);
            }
            if t - since > DUEL_OUT_MS + DUEL_REF_LATE_MS {
                self.finish(h, Some("cancelled"), false, false, "them", None);
            }
        } else if let Some(x) = self.duel.as_mut() {
            x.out_since = None;
        }
    }

    /// `peerGone`: a peer left the room - their asks go; a live duel waits DUEL_GONE_MS.
    pub fn peer_gone(&mut self, h: &mut impl DuelHost, peer: &str) {
        if self.incoming_delete(peer) {
            h.on_change();
        }
        if self.outgoing.as_ref().is_some_and(|o| o.peer == peer) {
            self.outgoing = None;
            h.on_change();
        }
        if self.waiting.as_ref().is_some_and(|o| o.peer == peer) {
            self.waiting = None;
            h.on_change();
        }
        if self.starting.as_ref().is_some_and(|o| o.peer == peer) {
            self.starting = None;
            h.on_change();
        }
    }

    /// `reset`: the player left the game or the world - everything ends here, a live duel as `left`.
    pub fn reset(&mut self, h: &mut impl DuelHost) {
        if let Some(d) = self.live_duel().cloned() {
            Self::once(h, DuelFrame::new("end", &d.peer, &d.s).why("left"));
            self.finish(h, Some("left"), false, false, "me", None);
        }
        if let Some(o) = self.outgoing.clone() {
            Self::once(h, DuelFrame::new("cancel", &o.peer, &o.s).why("cancelled"));
        }
        for a in std::mem::take(&mut self.incoming) {
            Self::once(h, DuelFrame::new("no", &a.peer, &a.s));
        }
        self.outgoing = None;
        self.waiting = None;
        self.starting = None;
        self.outbox.clear();
        h.on_change();
    }

    /// `asks`: the asks at me, newest first.
    pub fn asks(&self) -> Vec<AskRow> {
        let mut v: Vec<AskRow> = self.incoming.iter().map(|a| AskRow { peer: a.peer.clone(), at: a.at }).collect();
        v.sort_by(|x, y| y.at.partial_cmp(&x.at).unwrap_or(std::cmp::Ordering::Equal));
        v
    }
}
