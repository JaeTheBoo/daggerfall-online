//! The friends and party panel (`src/ui/socialPanel.js`), drawn with the classic [`page`](dfo_ui::page) kit: the
//! Friends tab (requests to me and from me, then every friend online first with Invite, Letter and the two-press
//! Remove), the Party tab (the seats, Make leader and Kick for the leader, the mentoring line, the journey's buttons,
//! Leave party, and the invitations with their countdowns), the Letters tab (the box, one letter, the form) and the
//! Guild tab's head (the name, the arms in words and the crest) and its door. The invitation toast draws on its own
//! while the panel is shut ([`SocialPanel::draw_toast`]).
//!
//! Every rule is the state's ([`SocialState`], [`MailState`]): who may be invited and why not, who leads, the party,
//! the letters. Every press is a [`SocialRequest`]. The words a row says are the JS's (`lastOnlineText`,
//! `inviteLeftText`, `partyPoseText` are ported here and checked against the JS).
//!
//! Departures: the page kit stands in for the DOM panel beside the chat (one panel over the screen, its tabs on the
//! rail); a presence dot is the row's tone and its "Online" line; a refused button's reason is drawn on the note line
//! under the row; the Guild tab's Open row opens the guild window (`dfo_ui::guild`) instead of drawing its pages
//! here; glyphs beside a sender's name are not drawn.
pub(crate) use dfo_js::round as js_round;
use dfo_ui::native::{draw_rect, native_metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone, CELL_BG, DIM_COLOR, TITLE_COLOR};
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::Quads;

pub const PARTY_MAX: usize = 8;
pub const NO_FRIENDS_TEXT: &str =
    "No friends yet. Click a name in the chat roster, or press the interact key on a player.";
pub const NO_PARTY_TEXT: &str = "You are not in a party.";
pub const TRY_AGAIN_TEXT: &str = "Try again in a moment";
pub const MAKE_LEADER_TEXT: &str = "Make leader";
pub const NO_LETTERS_TEXT: &str = "No letters yet. Letters sent while you are away wait here.";
pub const LETTERS_SIGNED_OUT_TEXT: &str = "Sign in to an account to send and read letters.";
pub const LETTERS_LOOKING_TEXT: &str = "Looking for letters...";
pub const LETTER_KEPT_NOTE: &str = "A copy is in your journal, under Notes.";
/// `src/net/letterLaw.js` bounds and `HANDLE_MAX_LEN`.
pub const LETTER_SUBJECT_MAX: usize = 60;
pub const LETTER_BODY_MAX: usize = 800;
pub const LETTER_LINES_MAX: usize = 40;
pub const HANDLE_MAX_LEN: usize = 24;

/// `agoLadder`: how long `ms` is, as a row says it.
pub fn ago_ladder(ms: f64) -> String {
    let ago = ms.max(0.0);
    let (min, hour) = (60_000.0, 3_600_000.0);
    let (day, week) = (24.0 * hour, 7.0 * 24.0 * hour);
    if ago < min {
        "just now".into()
    } else if ago < hour {
        format!("{} min ago", (ago / min).floor())
    } else if ago < day {
        format!("{} h ago", (ago / hour).floor())
    } else if ago < 2.0 * day {
        "yesterday".into()
    } else if ago < week * 2.0 {
        format!("{} days ago", (ago / day).floor())
    } else if ago < 365.0 * day {
        format!("{} weeks ago", (ago / week).floor())
    } else {
        "long ago".into()
    }
}

/// `lastOnlineText` (`now` and `seen` in ms).
pub fn last_online_text(online: bool, seen: Option<f64>, now: f64) -> String {
    if online {
        return "Online".into();
    }
    match seen.filter(|s| s.is_finite()) {
        None => "Never online".into(),
        Some(s) => format!("Last online {}", ago_ladder(now - s)),
    }
}

/// `inviteLeftText`: "1:58 left", "12s left", "expired".
pub fn invite_left_text(ms: f64) -> String {
    let s = (if ms.is_finite() { ms } else { 0.0 } / 1000.0).ceil() as i64;
    if s <= 0 {
        "expired".into()
    } else if s < 60 {
        format!("{s}s left")
    } else {
        format!("{}:{:02} left", s / 60, s % 60)
    }
}

/// A party member's last pose as the Party tab reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MemberPose {
    pub h: f64,
    pub hm: f64,
    pub loc: String,
    /// The member's level (shown so mentoring is no surprise).
    pub level: Option<i32>,
}

/// A long note as several note rows: the kit cuts a row, a sentence must be read whole. The width is in characters
/// of the classic small font (about 44 fill the content column).
fn notes(text: &str, push: &mut impl FnMut(Row, Act)) {
    for line in wrap_chars(text, NOTE_CHARS) {
        push(Row::note(line), Act::None);
    }
}

pub(crate) const NOTE_CHARS: usize = 44;

/// Words joined greedily into lines of at most `n` characters; a longer word stands alone.
pub fn wrap_chars(text: &str, n: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for w in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + w.chars().count() > n {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() || out.is_empty() {
        out.push(line);
    }
    out
}

/// `partyPoseText`: "Lv 12 - Daggerfall - 50/60 HP".
pub fn party_pose_text(p: Option<&MemberPose>) -> String {
    let Some(p) = p else { return String::new() };
    let hp = format!("{}/{} HP", dfo_js::num_str(js_round(p.h)), dfo_js::num_str(js_round(p.hm)));
    let loc = p.loc.trim();
    let at = if loc.is_empty() { hp } else { format!("{loc} - {hp}") };
    match p.level {
        Some(l) => format!("Lv {l} - {at}"),
        None => at,
    }
}

/// One person on the Friends tab.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Friend {
    pub acct: String,
    pub name: String,
    pub online: bool,
    /// When last seen, ms (none: never).
    pub seen: Option<f64>,
}

/// `friendOrder`: online first, then by name (case-insensitive, digits as numbers), then by account.
pub fn friend_order(mut rows: Vec<Friend>) -> Vec<Friend> {
    rows.sort_by(|a, b| {
        b.online.cmp(&a.online).then_with(|| name_order(&a.name, &b.name)).then_with(|| a.acct.cmp(&b.acct))
    });
    rows
}

/// `NAME_ORDER`: a case-insensitive comparison that reads runs of digits as numbers.
pub fn name_order(a: &str, b: &str) -> std::cmp::Ordering {
    fn chunks(s: &str) -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = Vec::new();
        for c in s.to_lowercase().chars() {
            let d = c.is_ascii_digit();
            match out.last_mut() {
                Some((was, t)) if *was == d => t.push(c),
                _ => out.push((d, c.to_string())),
            }
        }
        out
    }
    let (x, y) = (chunks(a), chunks(b));
    for (p, q) in x.iter().zip(&y) {
        let o = if p.0 && q.0 {
            let (m, n) = (p.1.trim_start_matches('0'), q.1.trim_start_matches('0'));
            m.len().cmp(&n.len()).then_with(|| m.cmp(n))
        } else {
            p.1.cmp(&q.1)
        };
        if o.is_ne() {
            return o;
        }
    }
    x.len().cmp(&y.len())
}

/// A request to or from me (no presence on it: the asker must not learn when I am about).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Asker {
    pub acct: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Member {
    pub acct: String,
    pub name: String,
    pub online: bool,
    pub pose: Option<MemberPose>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Party {
    pub leader: String,
    pub members: Vec<Member>,
}

/// An invitation standing to me.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Invitation {
    pub party: String,
    pub from: String,
    pub members: Vec<String>,
    /// When it lapses, ms on the relay's clock.
    pub expires: f64,
}

/// The party journey's status (`src/systems/party/partyTravel.js status()`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Journey {
    pub leader_role: bool,
    pub leader: String,
    pub outdoors: bool,
    /// The hub carries rounds.
    pub hub: bool,
    /// A round of mine is still held for its followers.
    pub held: bool,
    pub gathered: bool,
    pub round: Option<Round>,
    pub following: bool,
    pub away: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Round {
    pub dest: String,
    pub set: bool,
    /// "2 of 3 gathered".
    pub count: String,
    pub ready: bool,
    pub staying: bool,
    pub gathered: bool,
}

/// The Friends and Party tabs' reads (`src/net/social.js`).
pub trait SocialState {
    /// The relay's clock, ms.
    fn now(&self) -> f64;
    fn me(&self) -> String;
    fn requests_in(&self) -> Vec<Asker>;
    fn requests_out(&self) -> Vec<Asker>;
    fn friends(&self) -> Vec<Friend>;
    fn in_my_party(&self, acct: &str) -> bool;
    /// Can this friend be invited, and the reason if not ("offline", "the party is full").
    fn invite_state(&self, f: &Friend) -> (bool, String);
    fn party(&self) -> Option<Party>;
    /// I lead the party.
    fn leads(&self) -> bool;
    /// The hub knows the lead hand-over.
    fn can_lead(&self) -> bool {
        false
    }
    fn invites(&self) -> Vec<Invitation>;
    /// What mentoring does for me now, or nothing.
    fn mentor_note(&self) -> String {
        String::new()
    }
    fn journey(&self) -> Option<Journey> {
        None
    }
    /// The hub's last refusal, in its words.
    fn error(&self) -> String {
        String::new()
    }
}

/// The letterbox's state (`src/net/mail.js`).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum BoxState {
    SignedOut,
    /// A guest account: the service's refusal in words.
    Guest(String),
    #[default]
    Unknown,
    Error(String),
    Ready,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Letter {
    pub id: String,
    pub from: String,
    pub subject: String,
    pub read: bool,
    /// `letterAgeText`: "5 min ago".
    pub age: String,
    /// The sender is a username a reply can reach.
    pub reply_ok: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct OpenLetter {
    pub letter: Letter,
    /// The sender's title, in words.
    pub title: Option<String>,
    pub body: String,
}

pub trait MailState {
    fn state(&self) -> BoxState;
    fn letters(&self) -> Vec<Letter>;
    fn max(&self) -> usize;
    fn opened(&self, id: &str) -> Option<OpenLetter>;
    fn unread(&self) -> usize {
        self.letters().iter().filter(|l| !l.read).count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SocialTab {
    #[default]
    Friends,
    Party,
    Letters,
    Guild,
}

/// The journey's acts, as the chat's `/leader` and `/travel` would say them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JourneyAct {
    CallOff,
    OpenMap,
    Ready,
    StayBehind,
    TravelToLeader,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocialRequest {
    None,
    Close,
    /// The Letters tab opened: look at the box unless it was read a moment ago.
    LookAtLetters,
    /// The Guild tab: the guild window takes over.
    OpenGuild,
    FriendAccept(String),
    FriendDecline(String),
    FriendCancel(String),
    FriendRemove(String),
    Invite(String),
    PartyAccept(String),
    PartyDecline(String),
    PartyLead(String),
    PartyKick(String),
    PartyLeave,
    Journey(JourneyAct),
    OpenLetter(String),
    DeleteLetter(String),
    KeepLetter(String),
    SendLetter {
        to: String,
        account: Option<String>,
        subject: String,
        body: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LetterField {
    #[default]
    To,
    Subject,
    Body,
}

/// The letter form's words, kept on every keystroke so a repaint never loses one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Draft {
    pub to: String,
    /// A friend's account: the letter goes to the account, `to` is only the name it is shown by.
    pub account: Option<String>,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
enum LettersView {
    #[default]
    List,
    Read(String),
    Write,
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Req(SocialRequest),
    Arm(String),
    Write(String, String, Option<String>),
    Field(LetterField),
    Send,
    Back,
    ArmDelete(String),
    Keep(String),
}

/// The Guild tab's head (src/ui/socialPanel.js `.dfguild-head`): the guild's name, its arms in words, and its crest
/// (dfo-ui-marks' `draw_guild_crest`, uploaded by the app) on the head's right.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuildHead {
    pub name: String,
    pub arms: String,
    pub crest: Option<dfo_ui::TexId>,
    /// The arms' field colour (rgb), washed over the head from its left (`--dfguild-field`), else the CSS's grey.
    pub field: Option<[f64; 3]>,
}

/// The head's wash at `t` (0 its left, 1 its right): `.dfsocial-guildhead`'s gradient, the field at 34% to brass at 5%
/// by 55% to nothing.
fn head_wash(field: [f64; 3], t: f64) -> [f64; 4] {
    const BRASS: [f64; 3] = [192.0 / 255.0, 138.0 / 255.0, 62.0 / 255.0];
    if t <= 0.55 {
        let k = t / 0.55;
        let mix = |i: usize| field[i] + (BRASS[i] - field[i]) * k;
        [mix(0), mix(1), mix(2), 0.34 + (0.05 - 0.34) * k]
    } else {
        [BRASS[0], BRASS[1], BRASS[2], 0.05 * (1.0 - (t - 0.55) / 0.45)]
    }
}

#[derive(Debug, Default)]
pub struct SocialPanel {
    /// The Guild tab's head, set by the app from the player's guild.
    pub guild_head: Option<GuildHead>,
    pub tab: SocialTab,
    /// The friend whose Remove is armed.
    pub confirm: Option<String>,
    /// The hub's or the box's last word under the title.
    pub note: String,
    pub draft: Draft,
    pub field: LetterField,
    /// A letter is out: Send holds down.
    pub sending: bool,
    /// Letters kept in the journal this sitting.
    pub kept: Vec<String>,
    view: LettersView,
    delete: Option<String>,
    kit: Page,
}

fn btn(label: &str, enabled: bool) -> Cell {
    Cell::Button { label: label.into(), enabled }
}

impl SocialPanel {
    /// The act a `send` refused at the rate gate: the button stays, the note says try again.
    pub fn refused(&mut self) {
        self.note = TRY_AGAIN_TEXT.into();
    }

    /// Into the form, addressed (a friend's row, a reply), or with the words already there.
    pub fn write_to(&mut self, to: Option<(&str, &str, Option<&str>)>) {
        if let Some((to, subject, account)) = to {
            self.draft = Draft {
                to: to.into(),
                account: account.map(String::from),
                subject: subject.into(),
                body: String::new(),
            };
        }
        self.tab = SocialTab::Letters;
        self.view = LettersView::Write;
        self.field = if self.draft.to.is_empty() {
            LetterField::To
        } else if self.draft.subject.is_empty() {
            LetterField::Subject
        } else {
            LetterField::Body
        };
        self.note.clear();
    }

    /// The service answered a send: back to the box with its word, or the refusal kept on the form.
    pub fn sent(&mut self, ok: bool, word: &str) {
        self.sending = false;
        self.note = word.into();
        if ok {
            self.draft = Draft::default();
            self.view = LettersView::List;
        }
    }

    /// Typed text into the form's field in focus, each held to its bound.
    pub fn type_text(&mut self, text: &str) {
        if self.view != LettersView::Write || self.tab != SocialTab::Letters {
            return;
        }
        let (f, max) = match self.field {
            LetterField::To => {
                self.draft.account = None;
                (&mut self.draft.to, HANDLE_MAX_LEN)
            }
            LetterField::Subject => (&mut self.draft.subject, LETTER_SUBJECT_MAX),
            LetterField::Body => (&mut self.draft.body, LETTER_BODY_MAX),
        };
        for c in text.chars().filter(|c| *c == '\n' || !c.is_control()) {
            if f.chars().count() >= max || (c == '\n' && max != LETTER_BODY_MAX) {
                break;
            }
            f.push(c);
        }
    }

    fn view(&self, s: &dyn SocialState, mail: Option<&dyn MailState>, has_guild: bool) -> (PageView, Vec<Act>) {
        let mut rows = Vec::new();
        let mut acts = Vec::new();
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        let err = s.error();
        if !err.is_empty() {
            push(Row { label: err, tone: Tone::Bad, ..Row::default() }, Act::None);
        }
        match self.tab {
            SocialTab::Friends => self.friends_rows(s, mail.is_some(), &mut push),
            SocialTab::Party => self.party_rows(s, &mut push),
            SocialTab::Letters => match mail {
                Some(m) => self.letters_rows(m, &mut push),
                None => push(Row::note(LETTERS_SIGNED_OUT_TEXT), Act::None),
            },
            SocialTab::Guild => {
                match &self.guild_head {
                    Some(h) => {
                        push(Row::title(h.name.clone()), Act::None);
                        push(Row::note(h.arms.clone()), Act::None);
                    }
                    None => push(Row::title("Guild"), Act::None),
                }
                push(Row::plain("Your guild", vec![btn("Open", true)]), Act::Req(SocialRequest::OpenGuild));
            }
        }
        let badge = |label: &str, n: usize| if n > 0 { format!("{label} {n}") } else { label.to_string() };
        let mut tabs = vec![badge("Friends", s.requests_in().len()), badge("Party", s.invites().len())];
        let mut order = vec![SocialTab::Friends, SocialTab::Party];
        if let Some(m) = mail {
            tabs.push(badge("Letters", m.unread()));
            order.push(SocialTab::Letters);
        }
        if has_guild {
            tabs.push("Guild".into());
            order.push(SocialTab::Guild);
        }
        let tab = order.iter().position(|t| *t == self.tab).unwrap_or(0);
        let v = PageView { title: "Social".into(), tabs, tab, rows, foot: self.note.clone() };
        (v, acts)
    }

    fn friends_rows(&self, s: &dyn SocialState, letters: bool, push: &mut impl FnMut(Row, Act)) {
        let (ins, outs) = (s.requests_in(), s.requests_out());
        if !ins.is_empty() || !outs.is_empty() {
            push(Row::title("Requests"), Act::None);
            for r in ins {
                let cells = vec![btn("Accept", true), btn("Decline", true)];
                push(Row::plain(r.name, cells), Act::Arm(format!("in:{}", r.acct)));
                push(Row::note("wants to be your friend"), Act::None);
            }
            for r in outs {
                push(Row::plain(r.name, vec![btn("Cancel", true)]), Act::Arm(format!("out:{}", r.acct)));
                push(Row::note("request sent"), Act::None);
            }
        }
        let rows = friend_order(s.friends());
        push(Row::title(format!("Friends ({})", rows.len())), Act::None);
        if rows.is_empty() {
            notes(NO_FRIENDS_TEXT, push);
        }
        for f in rows {
            let (can, why) = s.invite_state(&f);
            let mut cells = vec![btn("Invite", can)];
            if letters {
                cells.push(btn("Letter", true));
            }
            let armed = self.confirm.as_deref() == Some(&f.acct);
            cells.push(btn(if armed { "Sure?" } else { "Remove" }, true));
            let tone = if s.in_my_party(&f.acct) { Tone::Good } else { Tone::Plain };
            push(Row { label: f.name.clone(), tone, cells, selected: false }, Act::Arm(format!("friend:{}", f.acct)));
            let mut sub = last_online_text(f.online, f.seen, s.now());
            if !can && !why.is_empty() {
                sub = format!("{sub} - Invite: {why}");
            }
            notes(&sub, push);
        }
    }

    fn party_rows(&self, s: &dyn SocialState, push: &mut impl FnMut(Row, Act)) {
        match s.party() {
            None => push(Row::note(NO_PARTY_TEXT), Act::None),
            Some(p) => {
                push(Row::title(format!("Your party ({}/{PARTY_MAX})", p.members.len())), Act::None);
                let leads = s.leads();
                for m in &p.members {
                    let me = m.acct == s.me();
                    let mut cells = Vec::new();
                    if !me && leads && s.can_lead() {
                        cells.push(btn(MAKE_LEADER_TEXT, m.online));
                    }
                    if !me && leads {
                        cells.push(btn("Kick", true));
                    }
                    let lead = if m.acct == p.leader { " (Leader)" } else { "" };
                    let tone = if me { Tone::Plain } else { Tone::Good };
                    let row = Row { label: format!("{}{lead}", m.name), tone, cells, selected: false };
                    push(row, Act::Arm(format!("member:{}", m.acct)));
                    let mut sub = party_pose_text(m.pose.as_ref());
                    if !m.online {
                        sub = if sub.is_empty() { "offline".into() } else { format!("{sub} - offline") };
                    }
                    if !sub.is_empty() {
                        push(Row::note(sub), Act::None);
                    }
                }
                let mentor = s.mentor_note();
                if !mentor.is_empty() {
                    notes(&mentor, push);
                }
                if let Some(j) = s.journey() {
                    journey_rows(&j, push);
                }
                // the kit's cell is too narrow for the JS button's two words: the row says them, the button acts
                push(Row::plain("Leave party", vec![btn("Leave", true)]), Act::Req(SocialRequest::PartyLeave));
            }
        }
        let invites = s.invites();
        if !invites.is_empty() {
            push(Row::title("Party invitations"), Act::None);
            for inv in invites {
                let left = invite_left_text(inv.expires - s.now());
                push(Row::plain(format!("{} invites you", inv.from), vec![Cell::Text(left)]), Act::None);
                let row = Row {
                    label: inv.members.join(", "),
                    tone: Tone::Note,
                    cells: vec![btn("Accept", true), btn("Decline", true)],
                    selected: false,
                };
                push(row, Act::Arm(format!("party:{}", inv.party)));
            }
        }
    }

    fn letters_rows(&self, m: &dyn MailState, push: &mut impl FnMut(Row, Act)) {
        match &self.view {
            LettersView::List => {
                match m.state() {
                    BoxState::SignedOut => return push(Row::note(LETTERS_SIGNED_OUT_TEXT), Act::None),
                    BoxState::Guest(w) => return push(Row::note(w), Act::None),
                    _ => {}
                }
                push(Row::plain("", vec![btn("Write a letter", true)]), Act::Write(String::new(), String::new(), None));
                if let BoxState::Error(e) = m.state() {
                    push(Row { label: e, tone: Tone::Bad, ..Row::default() }, Act::None);
                }
                if m.state() == BoxState::Unknown {
                    return push(Row::note(LETTERS_LOOKING_TEXT), Act::None);
                }
                let letters = m.letters();
                push(Row::title(format!("Letters ({}/{})", letters.len(), m.max())), Act::None);
                if letters.is_empty() {
                    notes(NO_LETTERS_TEXT, push);
                }
                for l in letters {
                    let tone = if l.read { Tone::Dim } else { Tone::Plain };
                    let label = format!("{}{}", if l.read { "" } else { "* " }, l.from);
                    let row = Row { label, tone, cells: vec![Cell::Text(l.age.clone())], selected: false };
                    push(row, Act::Req(SocialRequest::OpenLetter(l.id.clone())));
                    push(Row::note(l.subject), Act::Req(SocialRequest::OpenLetter(l.id)));
                }
            }
            LettersView::Read(id) => {
                push(Row::plain("", vec![btn("Back", true)]), Act::Back);
                let Some(o) = m.opened(id) else { return push(Row::note(LETTERS_LOOKING_TEXT), Act::None) };
                let l = &o.letter;
                push(Row::title(l.subject.clone()), Act::None);
                let title = o.title.as_ref().map(|t| format!(" - {t}")).unwrap_or_default();
                push(Row::note(format!("From {}{title}", l.from)), Act::None);
                push(Row::note(format!("Sent {}", l.age)), Act::None);
                for line in o.body.split('\n') {
                    push(Row::plain(line, vec![]), Act::None);
                }
                let kept = self.kept.contains(&l.id);
                if kept {
                    push(Row::note(LETTER_KEPT_NOTE), Act::None);
                }
                let armed = self.delete.as_deref() == Some(&l.id);
                let reply = Act::Write(l.from.clone(), reply_subject(&l.subject), None);
                push(Row::plain("", vec![btn("Reply", l.reply_ok)]), reply);
                if !l.reply_ok {
                    push(Row::note("Reply: no username"), Act::None);
                }
                let keep = btn(if kept { "Kept in your journal" } else { "Keep in my journal" }, !kept);
                push(Row::plain("", vec![keep]), Act::Keep(l.id.clone()));
                push(
                    Row::plain("", vec![btn(if armed { "Sure?" } else { "Delete" }, true)]),
                    Act::ArmDelete(l.id.clone()),
                );
            }
            LettersView::Write => {
                let d = &self.draft;
                let field = |label: &str, value: &str, f: LetterField| {
                    let caret = if self.field == f { "_" } else { "" };
                    Row { label: format!("{label}: {value}{caret}"), selected: self.field == f, ..Row::default() }
                };
                push(field("To", &d.to, LetterField::To), Act::Field(LetterField::To));
                push(field("Subject", &d.subject, LetterField::Subject), Act::Field(LetterField::Subject));
                push(Row::note("Letter:"), Act::Field(LetterField::Body));
                let lines: Vec<&str> = d.body.split('\n').collect();
                for (i, line) in lines.iter().enumerate() {
                    let caret = if self.field == LetterField::Body && i + 1 == lines.len() { "_" } else { "" };
                    let row = Row {
                        label: format!("{line}{caret}"),
                        selected: self.field == LetterField::Body,
                        ..Row::default()
                    };
                    push(row, Act::Field(LetterField::Body));
                }
                push(Row::note(letter_count(&d.body)), Act::None);
                let send = btn(if self.sending { "Sending..." } else { "Send" }, !self.sending);
                push(Row::plain("", vec![send, btn("Cancel", !self.sending)]), Act::Send);
            }
        }
    }

    pub fn click(
        &mut self,
        s: &dyn SocialState,
        mail: Option<&dyn MailState>,
        guild: bool,
        vx: f64,
        vy: f64,
    ) -> SocialRequest {
        let (v, acts) = self.view(s, mail, guild);
        let hit = self.kit.hit(&v, vx, vy);
        let (row, cell) = match hit {
            Some(PageHit::Close) => return SocialRequest::Close,
            Some(PageHit::Tab(i)) => {
                let mut order = vec![SocialTab::Friends, SocialTab::Party];
                if mail.is_some() {
                    order.push(SocialTab::Letters);
                }
                if guild {
                    order.push(SocialTab::Guild);
                }
                let t = order[i];
                if t == self.tab {
                    return SocialRequest::None;
                }
                (self.tab, self.kit, self.confirm) = (t, Page::default(), None);
                // the Guild tab shows its head first; its Open row opens the guild window
                return match t {
                    SocialTab::Letters => SocialRequest::LookAtLetters,
                    _ => SocialRequest::None,
                };
            }
            Some(PageHit::Cell { row, cell, .. }) => (row, Some(cell)),
            Some(PageHit::Row(row)) => (row, None),
            _ => return SocialRequest::None,
        };
        let act = acts[row].clone();
        match (act, cell) {
            (Act::Req(SocialRequest::OpenLetter(id)), _) => {
                self.view = LettersView::Read(id.clone());
                self.delete = None;
                self.note.clear();
                SocialRequest::OpenLetter(id)
            }
            (Act::Req(r), _) => r,
            (Act::Field(f), _) => {
                self.field = f;
                SocialRequest::None
            }
            (Act::Write(to, subject, account), Some(_)) => {
                self.write_to(Some((&to, &subject, account.as_deref())));
                SocialRequest::None
            }
            (Act::Back, Some(_)) => {
                self.view = LettersView::List;
                self.note.clear();
                SocialRequest::None
            }
            (Act::Keep(id), Some(_)) => {
                self.kept.push(id.clone());
                SocialRequest::KeepLetter(id)
            }
            (Act::ArmDelete(id), Some(_)) => {
                if self.delete.as_deref() == Some(&id) {
                    self.delete = None;
                    self.view = LettersView::List;
                    SocialRequest::DeleteLetter(id)
                } else {
                    self.delete = Some(id);
                    SocialRequest::None
                }
            }
            (Act::Send, Some(0)) => {
                if self.sending {
                    return SocialRequest::None;
                }
                self.sending = true;
                let d = self.draft.clone();
                SocialRequest::SendLetter { to: d.to, account: d.account, subject: d.subject, body: d.body }
            }
            (Act::Send, Some(_)) => {
                self.draft = Draft::default();
                self.view = LettersView::List;
                self.note.clear();
                SocialRequest::None
            }
            (Act::Arm(key), Some(c)) => self.row_act(s, &v.rows[row], &key, c, mail.is_some()),
            _ => SocialRequest::None,
        }
    }

    fn row_act(&mut self, s: &dyn SocialState, row: &Row, key: &str, cell: usize, letters: bool) -> SocialRequest {
        let (kind, id) = key.split_once(':').unwrap_or((key, ""));
        let id = id.to_string();
        let label = match &row.cells[cell] {
            Cell::Button { label, .. } => label.as_str(),
            _ => return SocialRequest::None,
        };
        match (kind, label) {
            ("in", "Accept") => SocialRequest::FriendAccept(id),
            ("in", "Decline") => SocialRequest::FriendDecline(id),
            ("out", _) => SocialRequest::FriendCancel(id),
            ("friend", "Invite") => SocialRequest::Invite(id),
            ("friend", "Letter") if letters => {
                let name = s.friends().into_iter().find(|f| f.acct == id).map(|f| f.name).unwrap_or_default();
                self.write_to(Some((&name, "", Some(&id))));
                SocialRequest::None
            }
            ("friend", "Sure?") => {
                self.confirm = None;
                SocialRequest::FriendRemove(id)
            }
            ("friend", "Remove") => {
                self.confirm = Some(id);
                SocialRequest::None
            }
            ("member", "Kick") => SocialRequest::PartyKick(id),
            ("member", MAKE_LEADER_TEXT) => SocialRequest::PartyLead(id),
            ("party", "Accept") => SocialRequest::PartyAccept(id),
            ("party", "Decline") => SocialRequest::PartyDecline(id),
            ("journey", l) => journey_act(l).map_or(SocialRequest::None, SocialRequest::Journey),
            _ => SocialRequest::None,
        }
    }

    pub fn key_down(
        &mut self,
        s: &dyn SocialState,
        mail: Option<&dyn MailState>,
        guild: bool,
        code: &str,
    ) -> SocialRequest {
        let writing = self.tab == SocialTab::Letters && self.view == LettersView::Write;
        match code {
            "Escape" => SocialRequest::Close,
            "Backspace" if writing => {
                match self.field {
                    LetterField::To => {
                        self.draft.account = None;
                        self.draft.to.pop()
                    }
                    LetterField::Subject => self.draft.subject.pop(),
                    LetterField::Body => self.draft.body.pop(),
                };
                SocialRequest::None
            }
            "Enter" if writing && self.field == LetterField::Body => {
                self.type_text("\n");
                SocialRequest::None
            }
            "Tab" if writing => {
                self.field = match self.field {
                    LetterField::To => LetterField::Subject,
                    LetterField::Subject => LetterField::Body,
                    LetterField::Body => LetterField::To,
                };
                SocialRequest::None
            }
            _ => {
                let (v, _) = self.view(s, mail, guild);
                self.kit.key(&v, code);
                SocialRequest::None
            }
        }
    }

    pub fn wheel(&mut self, s: &dyn SocialState, mail: Option<&dyn MailState>, guild: bool, dir: i32) {
        let (v, _) = self.view(s, mail, guild);
        self.kit.scroll_by(&v, dir);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        out: &mut Quads,
        s: &dyn SocialState,
        mail: Option<&dyn MailState>,
        guild: bool,
        width: f64,
        height: f64,
        font: &Font,
    ) {
        let (v, _) = self.view(s, mail, guild);
        let from = out.len();
        let m = self.kit.draw(out, &v, width, height, font);
        let head = self.guild_head.as_ref().filter(|_| self.tab == SocialTab::Guild && self.kit.scroll == 0);
        if let Some(h) = head {
            let [cx, cy, cw, _] = dfo_ui::page::CONTENT;
            // the head is the page's first two rows (the name, the arms); .dfguild-crest is 76 px (44 px in a small
            // window) on its right, standing down past the head beside the door's cell, so the cell stays clear
            let head_h = 2.0 * dfo_ui::page::ROW_H * m.s;
            let px = if width <= 760.0 || height <= 520.0 { 44.0 } else { 76.0 };
            let (x1, y0) = (m.ox + (cx + cw) * m.s, m.oy + cy * m.s);
            let door = dfo_ui::page::cell_rect(cy + 2.0 * dfo_ui::page::ROW_H, 0, 1);
            let crest_right = m.ox + door[0] * m.s;
            let x0 = m.ox + cx * m.s;
            // the wash a pixel column at a time, from the field's colour on the left
            let field = h.field.unwrap_or([0x5a as f64 / 255.0, 0x5f as f64 / 255.0, 0x68 as f64 / 255.0]);
            let n = (x1 - x0).ceil().max(1.0) as usize;
            let wash: Vec<dfo_ui::Quad> = (0..n)
                .map(|i| dfo_ui::Quad {
                    tex: None,
                    x: x0 + i as f64,
                    y: y0,
                    w: 1.0,
                    h: head_h,
                    uv: dfo_ui::FULL_UV,
                    color: head_wash(field, (i as f64 + 0.5) / n as f64),
                })
                .collect();
            // over the page's backdrop and plate (its first two quads), under its bars and words
            let at = (from + 2).min(out.len());
            out.splice(at..at, wash);
            if let Some(tex) = h.crest {
                let quad = dfo_ui::Quad {
                    tex: Some(tex),
                    x: crest_right - px - 4.0,
                    y: y0 + 2.0,
                    w: px,
                    h: px,
                    uv: dfo_ui::FULL_UV,
                    color: [1.0; 4],
                };
                // the crest's round rim is soft (its antialiased edge), not cut at half cover
                out.push(quad.soft());
            }
        }
    }

    /// The toast's invitation: the first live one, while the panel is shut.
    fn toast_of(s: &dyn SocialState) -> Option<Invitation> {
        s.invites().into_iter().find(|i| s.now() < i.expires)
    }

    /// The toast's rect and its two buttons, virtual pixels (centred at the top of the screen).
    pub const TOAST: [f64; 4] = [40.0, 4.0, 240.0, 27.0];
    pub const TOAST_YES: [f64; 4] = [202.0, 16.0, 37.0, 10.0];
    pub const TOAST_NO: [f64; 4] = [241.0, 16.0, 37.0, 10.0];

    /// The invitation toast over the world: who asks, who is in it and the time left, Accept and Decline.
    pub fn draw_toast(&self, out: &mut Quads, s: &dyn SocialState, width: f64, height: f64, font: &Font) {
        let Some(inv) = Self::toast_of(s) else { return };
        let m = native_metrics(width, height);
        let [x, y, w, h] = Self::TOAST;
        draw_rect(out, m, x, y, w, h, [0.08, 0.06, 0.04, 0.92]);
        let name = format!("{} invites you to a party", inv.from);
        let sub = if self.note.is_empty() {
            format!("{} - {}", inv.members.join(", "), invite_left_text(inv.expires - s.now()))
        } else {
            self.note.clone()
        };
        let fit = |t: &str, w: f64| dfo_ui::page::fit(font, t, w);
        let title = Label { color: TITLE_COLOR, ..Label::default() };
        shadow_text(out, font, &fit(&name, w - 8.0), m, x + 4.0, y + 4.0, title);
        let sub_w = Self::TOAST_YES[0] - x - 6.0;
        shadow_text(out, font, &fit(&sub, sub_w), m, x + 4.0, y + 17.0, Label { color: DIM_COLOR, ..Label::default() });
        for (r, t) in [(Self::TOAST_YES, "Accept"), (Self::TOAST_NO, "Decline")] {
            draw_rect(out, m, r[0], r[1], r[2], r[3], CELL_BG);
            let l = Label { center_in: Some(r[2]), color: DEFAULT_TEXT_COLOR, ..Label::default() };
            shadow_text(out, font, t, m, r[0], r[1] + 2.0, l);
        }
    }

    /// A press on the toast at virtual `(vx, vy)`.
    pub fn click_toast(&self, s: &dyn SocialState, vx: f64, vy: f64) -> SocialRequest {
        let Some(inv) = Self::toast_of(s) else { return SocialRequest::None };
        let inside = |r: [f64; 4]| vx >= r[0] && vy >= r[1] && vx < r[0] + r[2] && vy < r[1] + r[3];
        if inside(Self::TOAST_YES) {
            SocialRequest::PartyAccept(inv.party)
        } else if inside(Self::TOAST_NO) {
            SocialRequest::PartyDecline(inv.party)
        } else {
            SocialRequest::None
        }
    }
}

/// The form's count: the characters, and past the bound the lines as they will be kept.
pub fn letter_count(body: &str) -> String {
    let lines = clean_lines(body);
    let over = lines > LETTER_LINES_MAX;
    let n = body.encode_utf16().count();
    if over {
        format!("{n}/{LETTER_BODY_MAX} - {lines}/{LETTER_LINES_MAX} lines")
    } else {
        format!("{n}/{LETTER_BODY_MAX}")
    }
}

/// The lines `cleanBody` keeps: runs of blank lines folded to one, the ends' blanks dropped.
fn clean_lines(body: &str) -> usize {
    let mut kept: Vec<&str> = Vec::new();
    for l in body.split('\n').map(str::trim) {
        if l.is_empty() && kept.last().is_none_or(|p| p.is_empty()) {
            continue;
        }
        kept.push(l);
    }
    while kept.last().is_some_and(|l| l.is_empty()) {
        kept.pop();
    }
    kept.len().max(1)
}

/// `replySubject`: "Re: " once, within the bound.
pub fn reply_subject(subject: &str) -> String {
    let mut s = subject;
    while s.len() >= 3 && s.is_char_boundary(3) && s[..3].eq_ignore_ascii_case("re:") {
        s = s[3..].trim_start();
    }
    format!("Re: {s}").chars().take(LETTER_SUBJECT_MAX).collect()
}

fn journey_act(label: &str) -> Option<JourneyAct> {
    Some(match label {
        "Call off" => JourneyAct::CallOff,
        "Travel map" => JourneyAct::OpenMap,
        "Ready" => JourneyAct::Ready,
        "Stay behind" => JourneyAct::StayBehind,
        l if l.starts_with("Travel to ") => JourneyAct::TravelToLeader,
        _ => return None,
    })
}

/// `journeyBody`: the leader's round or its map, a member's answer, a journey under way, a leader elsewhere.
fn journey_rows(st: &Journey, push: &mut impl FnMut(Row, Act)) {
    let mut rows: Vec<(Row, String)> = Vec::new();
    let key = "journey:".to_string();
    if st.leader_role {
        if let Some(r) = st.round.as_ref().filter(|r| r.set) {
            rows.push((Row::plain(format!("Setting out for {}", r.dest), vec![]), String::new()));
        } else if let Some(r) = &st.round {
            rows.push((Row::plain(format!("To {}", r.dest), vec![btn("Call off", true)]), key.clone()));
            rows.push((Row::note(r.count.clone()), String::new()));
        } else {
            let why = if !st.outdoors {
                "Step outside"
            } else if !st.hub {
                "Needs the server's next update"
            } else if st.held {
                "The party is still on its way"
            } else if !st.gathered {
                "Gather the party first"
            } else {
                ""
            };
            rows.push((Row::plain("Travel together", vec![btn("Travel map", why.is_empty())]), key.clone()));
            let sub = "Choose a destination on the travel map. The party gathered with you is asked to come along.";
            for line in wrap_chars(sub, NOTE_CHARS) {
                rows.push((Row::note(line), String::new()));
            }
            if !why.is_empty() {
                rows.push((Row::note(format!("Travel map: {why}")), String::new()));
            }
        }
    } else if let Some(r) = &st.round {
        let sub = if r.ready {
            "You are ready.".to_string()
        } else if r.staying {
            "You stay behind.".to_string()
        } else {
            format!("{} asks the party to come along.", st.leader)
        };
        let why = if r.gathered { String::new() } else { format!("Gather with {} to answer", st.leader) };
        let mut cells = Vec::new();
        if !r.ready {
            cells.push(btn("Ready", why.is_empty()));
        }
        if !r.staying {
            cells.push(btn("Stay behind", why.is_empty()));
        }
        rows.push((Row::plain(format!("To {}", r.dest), cells), key.clone()));
        rows.push((Row::note(sub), String::new()));
        if !why.is_empty() {
            rows.push((Row::note(why), String::new()));
        }
    } else if st.following {
        rows.push((Row::plain(format!("Following {}", st.leader), vec![]), String::new()));
        rows.push((Row::note("You travel once they arrive."), String::new()));
    } else if st.away {
        let cells = vec![btn(&format!("Travel to {}", st.leader), st.outdoors)];
        rows.push((Row::plain(format!("{} is elsewhere", st.leader), cells), key.clone()));
        if !st.outdoors {
            rows.push((Row::note(format!("Travel to {}: Step outside", st.leader)), String::new()));
        }
    }
    if rows.is_empty() {
        return;
    }
    push(Row::title("Journey"), Act::None);
    for (r, k) in rows {
        push(r, if k.is_empty() { Act::None } else { Act::Arm(k) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct Hub {
        party: bool,
    }
    impl SocialState for Hub {
        fn now(&self) -> f64 {
            1_000_000.0
        }
        fn me(&self) -> String {
            "me".into()
        }
        fn requests_in(&self) -> Vec<Asker> {
            vec![Asker { acct: "a1".into(), name: "Ada".into() }]
        }
        fn requests_out(&self) -> Vec<Asker> {
            vec![]
        }
        fn friends(&self) -> Vec<Friend> {
            vec![
                Friend { acct: "b".into(), name: "bob".into(), online: false, seen: Some(1_000_000.0 - 300_000.0) },
                Friend { acct: "c".into(), name: "Cy".into(), online: true, seen: None },
            ]
        }
        fn in_my_party(&self, acct: &str) -> bool {
            acct == "c"
        }
        fn invite_state(&self, f: &Friend) -> (bool, String) {
            if f.online {
                (true, String::new())
            } else {
                (false, "offline".into())
            }
        }
        fn party(&self) -> Option<Party> {
            self.party.then(|| Party {
                leader: "me".into(),
                members: vec![
                    Member { acct: "me".into(), name: "Me".into(), online: true, pose: None },
                    Member { acct: "c".into(), name: "Cy".into(), online: true, pose: None },
                ],
            })
        }
        fn leads(&self) -> bool {
            true
        }
        fn invites(&self) -> Vec<Invitation> {
            vec![Invitation {
                party: "p9".into(),
                from: "Dee".into(),
                members: vec!["Dee".into()],
                expires: 1_090_000.0,
            }]
        }
    }

    fn y(r: usize) -> f64 {
        CONTENT[1] + r as f64 * ROW_H + 2.0
    }
    const RIGHT: f64 = CONTENT[0] + CONTENT[2] - 4.0;

    #[test]
    fn words_match_the_js() {
        assert_eq!(invite_left_text(118_000.0), "1:58 left");
        assert_eq!(invite_left_text(11_200.0), "12s left");
        assert_eq!(invite_left_text(0.0), "expired");
        assert_eq!(last_online_text(false, None, 0.0), "Never online");
        assert_eq!(last_online_text(false, Some(0.0), 300_000.0), "Last online 5 min ago");
        assert_eq!(ago_ladder(30.0 * 3_600_000.0), "yesterday");
        let p = MemberPose { h: 49.5, hm: 60.0, loc: " Daggerfall ".into(), level: Some(12) };
        assert_eq!(party_pose_text(Some(&p)), "Lv 12 - Daggerfall - 50/60 HP");
        assert_eq!(reply_subject("RE: re: Hello"), "Re: Hello");
        assert_eq!(letter_count("a\n\n\nb"), "5/800");
        let names: Vec<String> = friend_order(Hub { party: false }.friends()).into_iter().map(|f| f.name).collect();
        assert_eq!(names, ["Cy", "bob"]);
        assert!(name_order("Player9", "Player10").is_lt());
        assert!(name_order("bob", "Bob").is_eq());
    }

    #[test]
    fn friends_rows_answer() {
        let hub = Hub { party: false };
        let mut p = SocialPanel::default();
        // title, Ada (Accept, Decline), note, Friends title, Cy, note, bob
        assert_eq!(p.click(&hub, None, false, RIGHT - 60.0, y(1)), SocialRequest::FriendAccept("a1".into()));
        assert_eq!(p.click(&hub, None, false, RIGHT, y(1)), SocialRequest::FriendDecline("a1".into()));
        assert_eq!(p.click(&hub, None, false, RIGHT - 60.0, y(4)), SocialRequest::Invite("c".into()));
        assert_eq!(p.click(&hub, None, false, RIGHT, y(4)), SocialRequest::None);
        assert_eq!(p.confirm.as_deref(), Some("c"));
        assert_eq!(p.click(&hub, None, false, RIGHT, y(4)), SocialRequest::FriendRemove("c".into()));
        // bob is offline: Invite is dead and the reason is on his note line
        assert_eq!(p.click(&hub, None, false, RIGHT - 60.0, y(6)), SocialRequest::None);
    }

    #[test]
    fn party_and_toast() {
        let hub = Hub { party: true };
        let mut p = SocialPanel { tab: SocialTab::Party, ..SocialPanel::default() };
        // title, Me (Leader), Cy (Kick), Leave, invitations title, Dee invites you, members (Accept, Decline)
        assert_eq!(p.click(&hub, None, false, RIGHT, y(2)), SocialRequest::PartyKick("c".into()));
        assert_eq!(p.click(&hub, None, false, RIGHT, y(3)), SocialRequest::PartyLeave);
        assert_eq!(p.click(&hub, None, false, RIGHT, y(6)), SocialRequest::PartyDecline("p9".into()));
        let t = SocialPanel::TOAST_YES;
        assert_eq!(p.click_toast(&hub, t[0] + 1.0, t[1] + 1.0), SocialRequest::PartyAccept("p9".into()));
    }

    struct Box1;
    impl MailState for Box1 {
        fn state(&self) -> BoxState {
            BoxState::Ready
        }
        fn letters(&self) -> Vec<Letter> {
            vec![Letter {
                id: "L1".into(),
                from: "Ada".into(),
                subject: "Hi".into(),
                reply_ok: true,
                ..Letter::default()
            }]
        }
        fn max(&self) -> usize {
            50
        }
        fn opened(&self, _id: &str) -> Option<OpenLetter> {
            Some(OpenLetter { letter: self.letters()[0].clone(), title: None, body: "Hello".into() })
        }
    }

    #[test]
    fn letters_flow() {
        let hub = Hub { party: false };
        let mut p = SocialPanel { tab: SocialTab::Letters, ..SocialPanel::default() };
        // Write a letter, Letters title, Ada, subject
        assert_eq!(p.click(&hub, Some(&Box1), false, CONTENT[0] + 20.0, y(2)), SocialRequest::OpenLetter("L1".into()));
        assert_eq!(p.view, LettersView::Read("L1".into()));
        // Back, title, From, Sent, body, Reply, Keep, Delete
        assert_eq!(p.click(&hub, Some(&Box1), false, RIGHT, y(6)), SocialRequest::KeepLetter("L1".into()));
        assert_eq!(p.click(&hub, Some(&Box1), false, RIGHT, y(8)), SocialRequest::None);
        assert_eq!(p.click(&hub, Some(&Box1), false, RIGHT, y(8)), SocialRequest::DeleteLetter("L1".into()));
        assert_eq!(p.view, LettersView::List);
        p.click(&hub, Some(&Box1), false, RIGHT, y(0));
        assert_eq!(p.view, LettersView::Write);
        p.type_text("Ada");
        p.key_down(&hub, Some(&Box1), false, "Tab");
        p.type_text("Hello");
        p.key_down(&hub, Some(&Box1), false, "Tab");
        p.type_text("Body");
        // To, Subject, Letter:, Body, count, Send/Cancel
        let send = p.click(&hub, Some(&Box1), false, RIGHT - 60.0, y(5));
        assert_eq!(
            send,
            SocialRequest::SendLetter { to: "Ada".into(), account: None, subject: "Hello".into(), body: "Body".into() }
        );
        assert!(p.sending);
        p.sent(true, "Your letter to Ada is on its way.");
        assert_eq!(p.view, LettersView::List);
    }
}
