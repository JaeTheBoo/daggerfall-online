//! The hub's social picture as the windows read it: dfo-society's port of `src/net/social.js` SocialState fed by the
//! relay's `onSocial` and `onParty` hooks (src/scenes/world.js's social wiring), and a [`SocialView`] of it each frame for the
//! friends and party panel (`src/ui/socialPanel.js`) and the party HUD (`src/ui/partyPanel.js`).
//!
//! The hub decides every friendship and seat; the view only words what the hub said. The panel's own reads are kept
//! as the JS's: `inviteState` (a friend's first tab asked through `actionsFor`), `liveInvites`, `partyPoseText`'s
//! fields, the card's hit flare (`card.hpH`: the health fell since the last paint) and its effects row
//! (`partyFxAbbrev`).

use dfo_economy::mail::{letter_age_text, MailBox, MailState as BoxIs};
use dfo_society::social::{Note, SocialEvent, SocialState as Picture};
use dfo_ui_social::party::{Effect, PartyHudState, Pose, Seat};
use dfo_ui_social::party_ping::Pg;
use dfo_ui_social::social::{
    Asker, BoxState, Friend, Invitation, Letter, MailState, Member, MemberPose, OpenLetter, Party, SocialState,
};
use serde_json::Value;
use std::collections::HashMap;

/// `PARTY_LEAD_RELAY_MIN` (src/net/wire.js): the first relay that knows `party.lead`.
pub const PARTY_LEAD_RELAY_MIN: u32 = 164;

/// `relaySupportsPartyLead`: a relay `world<N>` at PARTY_LEAD_RELAY_MIN or past it.
pub fn relay_supports_party_lead(v: &str) -> bool {
    v.strip_prefix("world")
        .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        .is_some_and(|d| d.parse::<f64>().is_ok_and(|n| n >= f64::from(PARTY_LEAD_RELAY_MIN)))
}

/// The social book.
#[derive(Default)]
pub struct SocialBook {
    /// The hub's picture.
    pub picture: Picture,
    /// The hub knows the lead hand-over (`online.partyLeadOk`).
    pub lead_ok: bool,
    /// Each seat's health at the last paint (`card.hpH`), for the hit flare.
    last_h: HashMap<String, Option<f64>>,
}

impl std::fmt::Debug for SocialBook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SocialBook")
            .field("acct", &self.picture.acct)
            .field("version", &self.picture.version)
            .field("lead_ok", &self.lead_ok)
            .finish()
    }
}

/// `partyFxAbbrev`: an effect's words with no icon: the first letters of its words, at most three.
pub fn party_fx_abbrev(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    match words.len() {
        0 => "?".into(),
        1 => String::from_utf16_lossy(&words[0].encode_utf16().take(3).collect::<Vec<u16>>()),
        _ => words.iter().take(3).filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect(),
    }
}

/// `Number(v)` for a pose field, NaN for none.
fn num(p: &Value, k: &str) -> f64 {
    crate::js::number(p.get(k))
}

/// `Math.round(v ?? 0)`'s input for a pose's vital: a missing one is 0.
fn vital(p: &Value, k: &str) -> f64 {
    p.get(k).filter(|v| !v.is_null()).map_or(0.0, |v| crate::js::number(Some(v)))
}

/// A member's pose as the party HUD reads it.
pub fn hud_pose(p: &Value) -> Pose {
    let int = |k: &str| {
        let n = num(p, k);
        if n.is_finite() {
            n as i32
        } else {
            0
        }
    };
    Pose {
        h: vital(p, "h"),
        hm: vital(p, "hm"),
        f: vital(p, "f"),
        fm: vital(p, "fm"),
        m: vital(p, "m"),
        mm: vital(p, "mm"),
        loc: p.get("loc").and_then(Value::as_str).unwrap_or("").to_string(),
        kind: match p.get("in").and_then(Value::as_f64) {
            Some(1.0) => 1,
            Some(2.0) => 2,
            _ => 0,
        },
        px: int("px"),
        py: int("py"),
        bk: p.get("bk").and_then(Value::as_str).map(str::to_string),
    }
}

/// The Party tab's line of a pose (`partyPoseText`'s fields): health, place and a whole level.
pub fn member_pose(p: &Value) -> MemberPose {
    let cl = p.get("cl").and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && n.abs() <= 9007199254740991.0);
    MemberPose {
        h: vital(p, "h"),
        hm: vital(p, "hm"),
        loc: p.get("loc").and_then(Value::as_str).unwrap_or("").to_string(),
        level: cl.map(|n| n as i32),
    }
}

/// A pose's live effects (`fx`: `{i, r, n, d}`), as the card words them.
pub fn pose_effects(p: &Value) -> Vec<Effect> {
    p.get("fx")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|e| Effect {
            word: party_fx_abbrev(e.get("n").and_then(Value::as_str).unwrap_or("")),
            rounds: e.get("r").and_then(Value::as_u64).map(|r| r.min(u64::from(u32::MAX)) as u32),
            debuff: e
                .get("d")
                .is_some_and(|d| !matches!(d, Value::Null | Value::Bool(false)) && d.as_f64() != Some(0.0)),
        })
        .collect()
}

/// A truthy pose (`m.p ?? null`, then `p ?`).
fn pose_of(p: &Option<Value>) -> Option<&Value> {
    p.as_ref().filter(|v| v.is_object())
}

impl SocialBook {
    /// A book for the accounts this session may be (`[storedSession.id, link.acct]`).
    pub fn new(accts: &[&str]) -> Self {
        let mut picture = Picture::default();
        picture.expect = accts.iter().filter(|a| !a.is_empty()).map(|a| a.to_string()).collect();
        SocialBook { picture, ..Self::default() }
    }

    /// A relay hook's call (`onSocial(frame)`, `onParty(acct, p)`) at this machine's `local_ms`; true when it was one.
    pub fn heard(&mut self, on: &str, args: &[Value], local_ms: f64) -> bool {
        match on {
            "onSocial" => {
                if let Some(f) = args.first() {
                    self.picture.apply(f, local_ms);
                }
                true
            }
            "onParty" => {
                let acct = args.first().and_then(Value::as_str).unwrap_or("");
                self.picture.apply_party(acct, args.get(1).cloned());
                true
            }
            _ => false,
        }
    }

    /// The listeners' calls since the last take: the chat's system lines (`onNote` on the tab `partyNoteTab` names,
    /// `onError` as "Social: ..." on `fallback`), and the invites' toasts.
    pub fn take_lines(&mut self, fallback: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for e in std::mem::take(&mut self.picture.events) {
            match e {
                SocialEvent::Note(note, text) if !text.is_empty() => {
                    out.push((party_note_tab(&note, &self.picture, fallback), text))
                }
                SocialEvent::Error(m) => out.push((fallback.to_string(), format!("Social: {m}"))),
                _ => {}
            }
        }
        out
    }

    /// The party mates' pings as their poses carry them (`onParty`'s `p.pg`, validPartyPose): each mate of my party whose
    /// pose holds one with a place key and finite numbers. The ping host keeps the stamps it heard
    /// (src/scenes/partyPingHost.js `hear`), so the same pose read again is no new ping.
    pub fn mate_pings(&self) -> Vec<(String, Pg)> {
        let pg_of = |g: &Value| {
            let n = |k: &str| g.get(k).and_then(Value::as_f64).filter(|v| v.is_finite());
            Some(Pg {
                k: g.get("k")?.as_str()?.to_string(),
                x: n("x")?,
                y: n("y")?,
                z: n("z")?,
                at: n("at")?,
                n: g.get("n").and_then(Value::as_str).map(str::to_string),
                e: g.get("e").is_some_and(|e| e.as_bool() == Some(true) || e.as_f64().is_some_and(|v| v != 0.0)),
            })
        };
        let others = self.picture.others();
        others.iter().filter_map(|m| Some((m.row.acct.clone(), pg_of(pose_of(&m.p)?.get("pg")?)?))).collect()
    }

    /// What the windows read this frame at `local_ms`: the picture worded, the lapsed invites dropped, and each
    /// seat's flare since the last view.
    pub fn view(&mut self, local_ms: f64) -> SocialView {
        let p = &mut self.picture;
        let invites = p.live_invites(local_ms);
        let now = p.now(local_ms);
        let me = p.acct.clone().unwrap_or_default();
        let friends = p
            .friends
            .iter()
            .map(|r| {
                let f = Friend { acct: r.acct.clone(), name: r.name.clone(), online: r.online, seen: r.seen };
                // the panel's inviteState: the friend's first tab, through actionsFor
                let state = match r.peers.first().filter(|_| r.online) {
                    None => (false, "offline".to_string()),
                    Some(peer) => {
                        let a = p.actions_for(peer);
                        (a.can_invite, a.why_not_invite.unwrap_or("").to_string())
                    }
                };
                (f, state)
            })
            .collect();
        let asker = |r: &dfo_society::social::PendingRow| Asker { acct: r.row.acct.clone(), name: r.row.name.clone() };
        let party = p.party.as_ref().map(|v| Party {
            leader: v.leader.clone(),
            members: v
                .members
                .iter()
                .map(|m| Member {
                    acct: m.row.acct.clone(),
                    name: m.row.name.clone(),
                    online: m.row.online,
                    pose: pose_of(&m.p).map(member_pose),
                })
                .collect(),
        });
        let mut seats = Vec::new();
        for m in p.others() {
            let pose = pose_of(&m.p);
            let h = pose.map(|x| num(x, "h")).filter(|h| h.is_finite());
            let prev = self.last_h.get(&m.row.acct).copied().flatten();
            seats.push(Seat {
                acct: m.row.acct.clone(),
                name: m.row.name.clone(),
                online: m.row.online,
                seen: m.row.seen,
                pose: pose.map(hud_pose),
                face: None,
                hit: matches!((h, prev), (Some(h), Some(was)) if h < was && m.row.online),
                effects: pose.filter(|_| m.row.online).map(pose_effects).unwrap_or_default(),
            });
            self.last_h.insert(m.row.acct.clone(), h);
        }
        SocialView {
            now,
            me,
            requests_in: p.incoming.iter().map(asker).collect(),
            requests_out: p.outgoing.iter().map(asker).collect(),
            friends,
            leads: p.leads(),
            can_lead: self.lead_ok,
            invites: invites
                .iter()
                .map(|i| Invitation {
                    party: i.party.clone(),
                    from: i.from.name.clone(),
                    members: i.members.iter().map(|w| w.name.clone()).collect(),
                    expires: i.expires,
                })
                .collect(),
            size: p.party.as_ref().map_or(0, |v| v.members.len()),
            party,
            seats,
            error: p.last_error.clone().unwrap_or_default(),
        }
    }
}

/// `partyNoteTab`: a party's news goes to the Party tab while I sit in a party, except the note that ends my seat.
pub fn party_note_tab(note: &Note, p: &Picture, fallback: &str) -> String {
    if !note.code.starts_with("party.") || p.party.is_none() {
        return fallback.into();
    }
    if note.code == "party.kicked" && note.acct.is_some() && note.acct == p.acct {
        return fallback.into();
    }
    "party".into()
}

/// One frame's worded picture: the Friends and Party tabs' state and the party HUD's.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SocialView {
    pub now: f64,
    pub me: String,
    pub requests_in: Vec<Asker>,
    pub requests_out: Vec<Asker>,
    /// Each friend with its invite state (can, why not).
    pub friends: Vec<(Friend, (bool, String))>,
    pub party: Option<Party>,
    pub leads: bool,
    pub can_lead: bool,
    pub invites: Vec<Invitation>,
    pub error: String,
    pub seats: Vec<Seat>,
    pub size: usize,
}

impl SocialState for SocialView {
    fn now(&self) -> f64 {
        self.now
    }
    fn me(&self) -> String {
        self.me.clone()
    }
    fn requests_in(&self) -> Vec<Asker> {
        self.requests_in.clone()
    }
    fn requests_out(&self) -> Vec<Asker> {
        self.requests_out.clone()
    }
    fn friends(&self) -> Vec<Friend> {
        self.friends.iter().map(|(f, _)| f.clone()).collect()
    }
    fn in_my_party(&self, acct: &str) -> bool {
        self.party.as_ref().is_some_and(|p| p.members.iter().any(|m| m.acct == acct))
    }
    fn invite_state(&self, f: &Friend) -> (bool, String) {
        self.friends.iter().find(|(x, _)| x.acct == f.acct).map_or((false, "offline".into()), |(_, s)| s.clone())
    }
    fn party(&self) -> Option<Party> {
        self.party.clone()
    }
    fn leads(&self) -> bool {
        self.leads
    }
    fn can_lead(&self) -> bool {
        self.can_lead
    }
    fn invites(&self) -> Vec<Invitation> {
        self.invites.clone()
    }
    fn error(&self) -> String {
        self.error.clone()
    }
}

impl PartyHudState for SocialView {
    fn seats(&self) -> Vec<Seat> {
        self.seats.clone()
    }
    fn size(&self) -> usize {
        self.size
    }
    fn leader(&self) -> String {
        self.party.as_ref().map(|p| p.leader.clone()).unwrap_or_default()
    }
    fn here(&self) -> Option<Pose> {
        // shortcut: my own pose is the game's (the host composes it); the game layer reads it, not the net book
        None
    }
    fn now(&self) -> f64 {
        self.now
    }
}

/// The Letters tab's read of the box (`src/net/mail.js` MailBox, dfo-economy's port) at `now_ms` on the relay's clock
/// (`mail.now()`): its state worded as the panel words it (`letterWordText`), each letter's age and whether a reply
/// can reach its sender (`handleShapeOk`).
pub fn mail_view(b: &MailBox, now_ms: f64) -> MailView {
    let word = |e: &str| {
        if e == "signed-out" {
            dfo_ui_social::social::LETTERS_SIGNED_OUT_TEXT.to_string()
        } else {
            crate::account::account_refusal_text(e).to_string()
        }
    };
    let state = match b.state {
        BoxIs::SignedOut => BoxState::SignedOut,
        BoxIs::Guest => BoxState::Guest(crate::account::account_refusal_text("mail-needs-account").into()),
        BoxIs::Unknown => BoxState::Unknown,
        BoxIs::Error => BoxState::Error(word(b.error.as_deref().unwrap_or("server"))),
        BoxIs::Ready => BoxState::Ready,
    };
    let letter = |h: &dfo_economy::mail::LetterHead| Letter {
        id: h.id.clone(),
        from: h.from.clone(),
        subject: h.subject.clone(),
        read: h.read,
        age: letter_age_text(h.sent_at, now_ms),
        reply_ok: dfo_wire::account::handle_shape_ok(&h.from),
    };
    MailView {
        state,
        letters: b.letters.iter().map(letter).collect(),
        max: if b.max.is_finite() && b.max > 0.0 { b.max as usize } else { 0 },
        opened: b
            .opened
            .iter()
            .map(|(id, l)| {
                // shortcut: the sender's title key is not worded (src/ui/playerBadge.js titleBadge's table); add it when the
                // titles' words are ported
                (id.clone(), OpenLetter { letter: letter(&l.head), title: None, body: l.body.clone() })
            })
            .collect(),
    }
}

/// The Letters tab's state for one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailView {
    pub state: BoxState,
    pub letters: Vec<Letter>,
    pub max: usize,
    pub opened: HashMap<String, OpenLetter>,
}

impl MailState for MailView {
    fn state(&self) -> BoxState {
        self.state.clone()
    }
    fn letters(&self) -> Vec<Letter> {
        self.letters.clone()
    }
    fn max(&self) -> usize {
        self.max
    }
    fn opened(&self, id: &str) -> Option<OpenLetter> {
        self.opened.get(id).cloned()
    }
}
