//! The hub's picture of my friends, requests, party and invites (`src/net/social.js` `SocialState`), fed by the
//! relay's `t:'social'` frames after the wire's door has projected them. The hub decides every friendship and seat;
//! this keeps what the panels show and answers what a button may ask (`actions_for`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A party's seats (`PARTY_MAX`), the most requests and invites held (`PENDING_MAX`), and how long an invite stands
/// once it arrived here (`INVITE_TTL_MS`), all from src/net/wire.js.
pub const PARTY_MAX: usize = 8;
pub const PENDING_MAX: usize = 32;
pub const INVITE_TTL_MS: f64 = 120_000.0;
/// The note codes the hub says (`NOTE_CODES`).
pub const NOTE_CODES: [&str; 9] = [
    "friend.requested",
    "friend.accepted",
    "party.invited",
    "party.declined",
    "party.joined",
    "party.left",
    "party.kicked",
    "party.leader",
    "party.lapsed",
];
/// Why a party member cannot be invited.
pub const WHY_IN_PARTY: &str = "in your party";
/// My party's colour over the world, and for the panels; a friend's colour for the panels.
pub const PARTY_GREEN: [f64; 4] = [0.45, 1.0, 0.45, 1.0];
pub const PARTY_GREEN_CSS: &str = "#73ff73";
pub const FRIEND_CSS: &str = "#8fd0ff";

/// An account as the hub names it: whether online, when last seen (the relay's clock, ms), the peer ids its tabs are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SocialRow {
    pub acct: String,
    pub name: String,
    pub online: bool,
    pub seen: Option<f64>,
    #[serde(default)]
    pub peers: Vec<String>,
}

/// A friend request, to me or from me.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PendingRow {
    #[serde(flatten)]
    pub row: SocialRow,
    pub at: f64,
}

/// A party seat: the account's row and its last pose (opaque here: the party panel and the map read it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MemberRow {
    #[serde(flatten)]
    pub row: SocialRow,
    #[serde(default)]
    pub p: Option<Value>,
}

/// The party as the hub has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartyView {
    pub id: String,
    pub leader: String,
    pub members: Vec<MemberRow>,
}

/// An account named by an invite.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Who {
    pub acct: String,
    pub name: String,
}

/// A party invite. `got` is when it arrived here, on this machine's relay clock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Invite {
    pub party: String,
    pub from: Who,
    #[serde(default)]
    pub members: Vec<Who>,
    pub at: f64,
    pub expires: f64,
    #[serde(default)]
    pub got: Option<f64>,
}

/// A note the hub said as a code; `acct` and `name` its subject.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Note {
    pub code: String,
    pub acct: Option<String>,
    pub name: Option<String>,
}

/// What the JS hands its listeners (`onNote`, `onError`, `onInvite`), queued for the UI to drain.
#[derive(Clone, Debug, PartialEq)]
pub enum SocialEvent {
    /// A note in, with its words: the chat's system line.
    Note(Note, String),
    /// The hub refused one act.
    Error(String),
    /// An invite in: the toast.
    Invite(Invite),
}

/// What a button may ask of a peer, and why not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerActions {
    pub acct: Option<String>,
    pub relation: &'static str,
    pub can_friend: bool,
    pub can_invite: bool,
    pub why_not_friend: Option<&'static str>,
    pub why_not_invite: Option<&'static str>,
}

/// The block list's question: whether an account is heard.
pub type Hears = Box<dyn Fn(&str) -> bool>;

/// The social picture.
#[derive(Default)]
pub struct SocialState {
    /// My account, once the hub has said it.
    pub acct: Option<String>,
    /// The peer ids my own tabs stand as.
    pub peers: Vec<String>,
    /// The accounts this session sent: a state frame naming another is refused. Empty: any.
    pub expect: Vec<String>,
    pub name: Option<String>,
    /// Friends, in the hub's order.
    pub friends: Vec<SocialRow>,
    /// Requests to me, and from me.
    pub incoming: Vec<PendingRow>,
    pub outgoing: Vec<PendingRow>,
    pub party: Option<PartyView>,
    /// Invites by party id, in arrival order.
    pub invites: Vec<Invite>,
    /// Bumps on every change a panel would show.
    pub version: u64,
    /// Bumps on a member's pose alone.
    pub pose_version: u64,
    /// The last refusal, until anything else happens.
    pub last_error: Option<String>,
    /// Whether the player hears an account (the block list); `None` hears everyone.
    pub hears: Option<Hears>,
    /// The listeners' calls, oldest first.
    pub events: Vec<SocialEvent>,
    offset: f64,
}

/// `x ?? fallback` on a JSON object's field.
fn field<'a>(f: &'a Value, k: &str) -> Option<&'a Value> {
    f.get(k).filter(|v| !v.is_null())
}

fn rows<T: for<'de> Deserialize<'de>>(v: Option<&Value>) -> Option<Vec<T>> {
    serde_json::from_value(v?.clone()).ok()
}

impl SocialState {
    /// A picture for the account this session sends (`acct`), or any.
    pub fn new(expect: Option<&str>) -> Self {
        SocialState { expect: expect.map(|a| vec![a.to_string()]).unwrap_or_default(), ..Default::default() }
    }

    /// The relay's clock minus this machine's.
    pub fn set_clock_offset(&mut self, ms: f64) {
        self.offset = if ms.is_finite() { ms } else { 0.0 };
    }

    /// `now()`: this machine's `local_ms` on the relay's clock.
    pub fn now(&self, local_ms: f64) -> f64 {
        local_ms + self.offset
    }

    fn changed(&mut self) {
        self.version += 1;
    }

    fn hears_acct(&self, acct: Option<&str>) -> bool {
        match (acct, &self.hears) {
            (Some(a), Some(h)) if !a.is_empty() => h(a),
            _ => true,
        }
    }

    /// `apply(f)`: a hub frame in at `local_ms`. Answers what changed (`state`, `presence`, `party`, `invite`,
    /// `note`, `error`), or `None`. A frame of the wrong shape changes nothing.
    pub fn apply(&mut self, f: &Value, local_ms: f64) -> Option<&'static str> {
        if f.get("t").and_then(Value::as_str) != Some("social") {
            return None;
        }
        match f.get("k").and_then(Value::as_str)? {
            "state" => self.apply_state(f, local_ms),
            "presence" => {
                let row: SocialRow = serde_json::from_value(f.clone()).ok()?;
                let i = self.friends.iter().position(|r| r.acct == row.acct)?;
                if let Some(party) = &mut self.party {
                    for m in party.members.iter_mut().filter(|m| m.row.acct == row.acct) {
                        m.row = row.clone();
                    }
                }
                self.friends[i] = row;
                self.changed();
                Some("presence")
            }
            "party" => {
                let mut got: Option<PartyView> = match field(f, "party") {
                    None => None,
                    Some(v) => Some(serde_json::from_value(v.clone()).ok()?),
                };
                if let (Some(new), Some(old)) = (&mut got, &self.party) {
                    if new.id == old.id {
                        for m in &mut new.members {
                            let was = old.members.iter().find(|x| x.row.acct == m.row.acct);
                            if let Some(wp) = was.and_then(|w| w.p.as_ref()).filter(|p| truthy(p)) {
                                if !m.p.as_ref().is_some_and(truthy) && m.row.online {
                                    m.p = Some(wp.clone());
                                }
                            }
                        }
                    }
                }
                let same = got == self.party;
                let spent = match &got {
                    Some(p) => self.remove_invite(&p.id),
                    None => false,
                };
                self.party = got;
                if same && !spent {
                    return None;
                }
                self.changed();
                Some("party")
            }
            "invite" => {
                let mut invite: Invite = serde_json::from_value(f.clone()).ok()?;
                if self.party.as_ref().is_some_and(|p| p.id == invite.party) {
                    return None;
                }
                if !self.hears_acct(Some(&invite.from.acct)) {
                    return None;
                }
                invite.got = Some(self.now(local_ms));
                let held = self.invites.iter().position(|i| i.party == invite.party);
                if held.is_none() && self.invites.len() >= PENDING_MAX {
                    let mut oldest: Option<usize> = None;
                    for (n, inv) in self.invites.iter().enumerate() {
                        if oldest.is_none_or(|o| inv.got < self.invites[o].got) {
                            oldest = Some(n);
                        }
                    }
                    if let Some(o) = oldest {
                        self.invites.remove(o);
                    }
                }
                match held {
                    Some(i) => self.invites[i] = invite.clone(),
                    None => self.invites.push(invite.clone()),
                }
                self.changed();
                self.events.push(SocialEvent::Invite(invite));
                Some("invite")
            }
            "note" => {
                let s = |k| field(f, k).and_then(Value::as_str).map(str::to_string);
                let note = Note { code: s("code").unwrap_or_default(), acct: s("acct"), name: s("name") };
                if note.code == "party.lapsed" {
                    let before = self.invites.len();
                    self.invites.retain(|i| Some(&i.from.acct) != note.acct.as_ref());
                    if self.invites.len() != before {
                        self.changed();
                    }
                }
                if !self.hears_acct(note.acct.as_deref()) {
                    return Some("note");
                }
                let text = note_text(Some(&note), self.acct.as_deref());
                self.events.push(SocialEvent::Note(note, text));
                Some("note")
            }
            "error" => {
                let m = f.get("m").filter(|m| !m.is_null()).map(dfo_sheet::jsval::value_to_js_string);
                self.last_error = m.clone();
                self.changed();
                self.events.push(SocialEvent::Error(m.unwrap_or_default()));
                Some("error")
            }
            _ => None,
        }
    }

    fn apply_state(&mut self, f: &Value, local_ms: f64) -> Option<&'static str> {
        let acct = f.get("acct").and_then(Value::as_str);
        if !self.expect.is_empty() && !acct.is_some_and(|a| self.expect.iter().any(|e| e == a)) {
            return None;
        }
        let friends: Vec<SocialRow> = rows(f.get("friends"))?;
        let incoming: Vec<PendingRow> = rows(f.get("in"))?;
        let outgoing: Vec<PendingRow> = rows(f.get("out"))?;
        let invites: Vec<Invite> = rows(f.get("invites"))?;
        let party: Option<PartyView> = match field(f, "party") {
            None => None,
            Some(v) => Some(serde_json::from_value(v.clone()).ok()?),
        };
        let got = self.now(local_ms);
        self.acct = acct.map(str::to_string);
        self.name = f.get("name").and_then(Value::as_str).map(str::to_string);
        self.peers = rows(f.get("peers")).unwrap_or_default();
        self.friends.clear();
        for r in friends {
            match self.friends.iter_mut().find(|x| x.acct == r.acct) {
                Some(x) => *x = r,
                None => self.friends.push(r),
            }
        }
        self.incoming = incoming.into_iter().filter(|r| self.hears_acct(Some(&r.row.acct))).collect();
        self.outgoing = outgoing;
        self.party = party;
        self.invites.clear();
        let heard: Vec<Invite> = invites.into_iter().filter(|i| self.hears_acct(Some(&i.from.acct))).collect();
        for mut i in heard.into_iter().take(PENDING_MAX) {
            i.got = Some(got);
            match self.invites.iter_mut().find(|x| x.party == i.party) {
                Some(x) => *x = i,
                None => self.invites.push(i),
            }
        }
        self.last_error = None;
        self.changed();
        Some("state")
    }

    fn remove_invite(&mut self, party: &str) -> bool {
        let before = self.invites.len();
        self.invites.retain(|i| i.party != party);
        self.invites.len() != before
    }

    /// `refilter()`: a block made now takes back the requests and invites that already stood. Answers how many went.
    pub fn refilter(&mut self) -> usize {
        let before = self.incoming.len() + self.invites.len();
        let incoming = std::mem::take(&mut self.incoming);
        self.incoming = incoming.into_iter().filter(|r| self.hears_acct(Some(&r.row.acct))).collect();
        let invites = std::mem::take(&mut self.invites);
        self.invites = invites.into_iter().filter(|i| self.hears_acct(Some(&i.from.acct))).collect();
        let gone = before - self.incoming.len() - self.invites.len();
        if gone > 0 {
            self.changed();
        }
        gone
    }

    /// `applyParty(acct, p)`: a party member's pose in, onto the seat. The first pose of a seat repaints; a later one
    /// bumps only `pose_version`.
    pub fn apply_party(&mut self, acct: &str, p: Option<Value>) -> bool {
        let Some(p) = p.filter(truthy) else { return false };
        let Some(m) = self.party.as_mut().and_then(|party| party.members.iter_mut().find(|m| m.row.acct == acct))
        else {
            return false;
        };
        let first = !m.p.as_ref().is_some_and(truthy);
        m.p = Some(p);
        if first {
            self.changed();
        } else {
            self.pose_version += 1;
        }
        true
    }

    /// `liveInvites()`: the invites that still stand at `local_ms`, the lapsed dropped.
    pub fn live_invites(&mut self, local_ms: f64) -> Vec<Invite> {
        let now = self.now(local_ms);
        self.invites.retain(|i| !(now >= i.expires || now - i.got.unwrap_or(now) >= INVITE_TTL_MS));
        self.invites.clone()
    }

    /// `pendingCount()`: the button's badge, requests to me and invites standing.
    pub fn pending_count(&mut self, local_ms: f64) -> usize {
        self.incoming.len() + self.live_invites(local_ms).len()
    }

    /// The party's members other than me, in seat order.
    pub fn others(&self) -> Vec<&MemberRow> {
        match &self.party {
            Some(p) => p.members.iter().filter(|m| Some(&m.row.acct) != self.acct.as_ref()).collect(),
            None => Vec::new(),
        }
    }

    /// Am I the leader.
    pub fn leads(&self) -> bool {
        self.party.as_ref().is_some_and(|p| Some(&p.leader) == self.acct.as_ref())
    }

    /// Seats left.
    pub fn seats_free(&self) -> usize {
        match &self.party {
            Some(p) => PARTY_MAX.saturating_sub(p.members.len()),
            None => PARTY_MAX - 1,
        }
    }

    /// The peer ids of my party's other members: the names drawn green.
    pub fn party_peers(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for m in self.others() {
            for id in &m.row.peers {
                if !out.contains(id) {
                    out.push(id.clone());
                }
            }
        }
        out
    }

    /// Is this peer id one of my party's other members' tabs.
    pub fn is_party_peer(&self, id: &str) -> bool {
        self.others().iter().any(|m| m.row.peers.iter().any(|p| p == id))
    }

    /// The account behind a peer id: mine, a party member's, a friend's or a request's; `None` for a stranger.
    pub fn account_of_peer(&self, id: &str) -> Option<String> {
        if id.is_empty() {
            return None;
        }
        let has = |r: &SocialRow| r.peers.iter().any(|p| p == id);
        if self.acct.as_deref().is_some_and(|a| !a.is_empty()) && self.peers.iter().any(|p| p == id) {
            return self.acct.clone();
        }
        if let Some(p) = &self.party {
            if let Some(m) = p.members.iter().find(|m| has(&m.row)) {
                return Some(m.row.acct.clone());
            }
        }
        self.friends
            .iter()
            .find(|r| has(r))
            .or_else(|| self.incoming.iter().map(|r| &r.row).find(|r| has(r)))
            .or_else(|| self.outgoing.iter().map(|r| &r.row).find(|r| has(r)))
            .map(|r| r.acct.clone())
    }

    /// Is this peer a friend's tab.
    pub fn is_friend_peer(&self, id: &str) -> bool {
        self.account_of_peer(id).is_some_and(|a| self.friends.iter().any(|r| r.acct == a))
    }

    /// The colour a peer's name is drawn in over the world: green for my party.
    pub fn color_of(&self, id: &str) -> Option<[f64; 4]> {
        self.is_party_peer(id).then_some(PARTY_GREEN)
    }

    /// The colour for the panels: my party's green, a friend's blue, else none.
    pub fn css_color_of(&self, id: &str) -> Option<&'static str> {
        if self.is_party_peer(id) {
            Some(PARTY_GREEN_CSS)
        } else if self.is_friend_peer(id) {
            Some(FRIEND_CSS)
        } else {
            None
        }
    }

    /// How an account stands to me: `me`, `friend`, `in` (they asked), `out` (I asked), `none`.
    pub fn relation(&self, acct: Option<&str>) -> &'static str {
        let Some(a) = acct.filter(|a| !a.is_empty()) else { return "none" };
        if self.acct.as_deref() == Some(a) {
            "me"
        } else if self.friends.iter().any(|r| r.acct == a) {
            "friend"
        } else if self.incoming.iter().any(|r| r.row.acct == a) {
            "in"
        } else if self.outgoing.iter().any(|r| r.row.acct == a) {
            "out"
        } else {
            "none"
        }
    }

    /// Is this account seated in my party.
    pub fn in_my_party(&self, acct: &str) -> bool {
        self.party.as_ref().is_some_and(|p| p.members.iter().any(|m| m.row.acct == acct))
    }

    /// `actionsFor(peerId)`: what the F-menu may ask of a peer, and why not.
    pub fn actions_for(&self, peer_id: &str) -> PeerActions {
        let acct = self.account_of_peer(peer_id);
        let relation = self.relation(acct.as_deref());
        let seated = acct.as_deref().is_some_and(|a| self.in_my_party(a));
        let (mut why_not_friend, mut why_not_invite) = (None, None);
        match relation {
            "me" => {
                why_not_friend = Some("that is you");
                why_not_invite = Some("that is you");
            }
            "friend" => why_not_friend = Some("already friends"),
            "out" => why_not_friend = Some("request sent"),
            _ => {}
        }
        if why_not_invite.is_none() {
            if seated {
                why_not_invite = Some(WHY_IN_PARTY);
            } else if self.party.is_some() && self.seats_free() == 0 {
                why_not_invite = Some("the party is full");
            }
        }
        PeerActions {
            acct,
            relation,
            can_friend: why_not_friend.is_none(),
            can_invite: why_not_invite.is_none(),
            why_not_friend,
            why_not_invite,
        }
    }
}

/// JS truthiness of a pose value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `lastOnlineText(online, seen, now)`: "Online", or how long ago.
pub fn last_online_text(online: bool, seen: Option<f64>, now: f64) -> String {
    if online {
        return "Online".into();
    }
    match seen.filter(|s| s.is_finite()) {
        None => "Never online".into(),
        Some(s) => format!("Last online {}", ago_ladder(now - s)),
    }
}

/// `agoLadder(ms)`: how long `ms` is, as a row says it.
pub fn ago_ladder(ms: f64) -> String {
    let ago = dfo_sheet::js::max(0.0, ms);
    let min = 60_000.0;
    let hour = 60.0 * min;
    let day = 24.0 * hour;
    let week = 7.0 * day;
    let n = |unit: f64| dfo_sheet::js::number_to_string((ago / unit).floor());
    if ago < min {
        "just now".into()
    } else if ago < hour {
        format!("{} min ago", n(min))
    } else if ago < day {
        format!("{} h ago", n(hour))
    } else if ago < 2.0 * day {
        "yesterday".into()
    } else if ago < week * 2.0 {
        format!("{} days ago", n(day))
    } else if ago < 365.0 * day {
        format!("{} weeks ago", n(week))
    } else {
        "long ago".into()
    }
}

/// `noteText(note, me)`: the words for a note the hub said as a code.
pub fn note_text(note: Option<&Note>, me: Option<&str>) -> String {
    let who = note.and_then(|n| n.name.as_deref()).unwrap_or("Someone");
    let mine = note.and_then(|n| n.acct.as_deref()).is_some_and(|a| !a.is_empty() && Some(a) == me);
    match note.map(|n| n.code.as_str()).unwrap_or("") {
        "friend.requested" => format!("{who} wants to be your friend"),
        "friend.accepted" => format!("{who} accepted your friend request"),
        "party.invited" => format!("Invited {who} to your party"),
        "party.declined" => format!("{who} declined your party invitation"),
        "party.joined" => format!("{who} joined the party"),
        "party.left" => format!("{who} left the party"),
        "party.kicked" if mine => "You were removed from the party".into(),
        "party.kicked" => format!("{who} was removed from the party"),
        "party.leader" if mine => "You lead the party now".into(),
        "party.leader" => format!("{who} leads the party now"),
        "party.lapsed" => format!("{who} dropped from the party"),
        _ => String::new(),
    }
}
