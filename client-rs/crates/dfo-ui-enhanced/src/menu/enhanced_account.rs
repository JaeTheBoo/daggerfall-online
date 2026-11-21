//! Ports `src/ui/enhanced/enhancedAccount.js`: the account card, in the pause window's frame (src/ui/enhanced/enhancedMenu.js
//! `accountWindow`). One card through every stage of `src/ui/accountFlow.js`: out (Create account, Sign in, Discord), the
//! forms (register, login, recover, password, codes), the recovery codes shown once, and signed in - the record, the
//! characters' Renown, the account's facts, the name the room reads, and the presses that sign out.
//!
//! Departures: the flow is the app's and comes in as data (the record's numbers already said by their `*RecordText`
//! readers, a date already said in the player's calendar). The face, the wardrobe of glyphs and titles, the Patreon
//! link and the copy/save of the codes act through the app; the card draws their presses, not their pictures. Typed
//! fields are drawn as the kit's inputs and typed into by the app (a press answers `Focus`).

use crate::kit::{Look, Rect, Role};
use crate::menu::parts::{self, acts, stage_veil, stats, Act, Flow, ACT_H};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::{c, tokens};

/// `STAGES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Loading,
    Out,
    Register,
    Login,
    Recover,
    Code,
    In,
    Password,
    Discord,
    DiscordNew,
    Codes,
}

impl Stage {
    pub const ALL: [Stage; 11] = [
        Stage::Loading,
        Stage::Out,
        Stage::Register,
        Stage::Login,
        Stage::Recover,
        Stage::Code,
        Stage::In,
        Stage::Password,
        Stage::Discord,
        Stage::DiscordNew,
        Stage::Codes,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Stage::Loading => "loading",
            Stage::Out => "out",
            Stage::Register => "register",
            Stage::Login => "login",
            Stage::Recover => "recover",
            Stage::Code => "code",
            Stage::In => "in",
            Stage::Password => "password",
            Stage::Discord => "discord",
            Stage::DiscordNew => "discordNew",
            Stage::Codes => "codes",
        }
    }
}

/// `STAGE_COPY`: a stage's tag, title and blurb.
pub fn stage_copy(s: Stage) -> (&'static str, &'static str, &'static str) {
    match s {
        Stage::Loading => ("Account", "One moment", ""),
        Stage::Out => ("Account", "Your account", ""),
        Stage::Register => ("Account", "Create an account", ""),
        Stage::Login => ("Account", "Sign in", ""),
        Stage::Recover => ("Account", "Use your recovery code", "This signs every device out, including this one."),
        Stage::Code => (
            "Write these down",
            "Your recovery codes",
            "These codes are shown only now. Each works once if you forget your password. You can make new ones from your profile.",
        ),
        Stage::In => ("Account", "Signed in", ""),
        Stage::Password => ("Account", "Change your password", "Every other device will be signed out."),
        Stage::Codes => (
            "Account",
            "New recovery codes",
            "Type your password and one of your current recovery codes. Those codes will stop working.",
        ),
        Stage::Discord => (
            "Account",
            "Sign in with Discord",
            "Open Discord and say yes there. Then come back: this card signs you in by itself.",
        ),
        Stage::DiscordNew => ("Account", "Create account", ""),
    }
}

/// `STAGE_ACTS`: a form stage's submit word and the stage Back goes to.
pub fn stage_acts(s: Stage) -> Option<(&'static str, Stage)> {
    match s {
        Stage::Register => Some(("Create account", Stage::Out)),
        Stage::Login => Some(("Sign in", Stage::Out)),
        Stage::Recover => Some(("Set a new password", Stage::Login)),
        Stage::Password => Some(("Change password", Stage::In)),
        Stage::Codes => Some(("Make new codes", Stage::In)),
        Stage::DiscordNew => Some(("Sign in with Discord", Stage::Out)),
        _ => None,
    }
}

/// `FIELDS`' keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKey {
    Handle,
    Password,
    Confirm,
    Code,
    OldPassword,
}

/// `FIELDS`: what a stage asks for, in order.
pub fn fields(s: Stage) -> &'static [FieldKey] {
    use FieldKey::*;
    match s {
        Stage::Register => &[Handle, Password, Confirm],
        Stage::Login => &[Handle, Password],
        Stage::Recover => &[Handle, Code, Password, Confirm],
        Stage::Password => &[OldPassword, Password, Confirm],
        Stage::Codes => &[OldPassword, Code],
        _ => &[],
    }
}

/// `PASSWORD_MIN_LEN` (src/net/accountClient.js).
pub const PASSWORD_MIN_LEN: u32 = 8;

/// `FIELD_SPEC`: label, secret, max, hint.
pub fn field_spec(f: FieldKey) -> (&'static str, bool, usize, Option<String>) {
    match f {
        FieldKey::Handle => {
            ("Username", false, 24, Some("One word, 3 to 24 characters, starting with a letter.".into()))
        }
        FieldKey::Password => ("Password", true, 200, Some(format!("At least {PASSWORD_MIN_LEN} characters."))),
        FieldKey::Confirm => ("Repeat password", true, 200, None),
        FieldKey::OldPassword => ("Current password", true, 200, None),
        FieldKey::Code => ("Recovery code", true, 40, Some("One of the recovery codes you wrote down.".into())),
    }
}

/// `AGREEMENTS` for a stage, with `AGREEMENT_SPEC`'s words.
pub fn agreements(s: Stage) -> &'static [&'static str] {
    match s {
        Stage::Register | Stage::DiscordNew => &["Terms of Service", "Privacy Policy"],
        _ => &[],
    }
}

/// `NAME_AS_CHOICES`.
pub const NAME_AS_CHOICES: [(&str, &str); 2] = [("account", "Account name"), ("character", "Character name")];

/// `GLYPH_LABEL`: what a glyph is called on the card.
pub const GLYPH_LABEL: [(&str, &str); 34] = [
    ("sprout", "New account"),
    ("dev", "Developer"),
    ("mod", "Moderator"),
    ("dm", "Dungeon Master"),
    ("disciple", "Disciple"),
    ("apostle", "Apostle"),
    ("hierophant", "Hierophant"),
    ("shadowfang", "Shadow Fang"),
    ("penitent", "Penitent"),
    ("herald", "Herald"),
    ("tower", "A seat's Charter"),
    ("crownDF", "The Crown of Daggerfall"),
    ("crownWR", "The Crown of Wayrest"),
    ("crownSN", "The Crown of Sentinel"),
    ("crownSK", "The Crown of Skyrim"),
    ("crownMW", "The Crown of Morrowind"),
    ("crownSU", "The Crown of Summerset"),
    ("crownVW", "The Crown of Valenwood"),
    ("crownEW", "The Crown of Elsweyr"),
    ("crownBM", "The Crown of Black Marsh"),
    ("crownCY", "The Crown of Cyrodiil"),
    ("laurel", "Arena Champion"),
    ("aegis", "Aegis of Oblivion"),
    ("primarch", "Primarch"),
    ("crystalfist", "Crystal Fist"),
    ("wikimaid", "WikiMaid"),
    ("nirnrootsage", "Nirnroot Sage"),
    ("coldharbour", "Blood of Coldharbour"),
    ("origin", "Origin"),
    ("oblivion", "Oblivion Sigil"),
    ("gatesigil", "Gate Sigil"),
    ("gearcrown", "Brass Crown"),
    ("tonalfork", "Tonal Fork"),
    ("cog", "Dwemer Cog"),
];

/// `playedText`: hours and minutes, never seconds.
pub fn played_text(s: f64) -> String {
    let m = ((if s.is_finite() && s > 0.0 { s } else { 0.0 }) / 60.0).floor() as u64;
    let h = m / 60;
    if h > 0 {
        format!("{h}h {}m", m % 60)
    } else {
        format!("{m}m")
    }
}

/// A character's Renown on the card.
#[derive(Debug, Clone, PartialEq)]
pub struct RenownTrack {
    pub name: Option<String>,
    /// The level's word (`renownText(level)`); empty for a level that names nothing.
    pub level: String,
    pub xp: i64,
    pub progress: String,
}

/// `renownTracksOfCard`: the tracks with a level that names something and a whole, non-negative xp.
pub fn renown_tracks_of_card(r: &[RenownTrack]) -> Vec<RenownTrack> {
    r.iter().filter(|t| !t.level.is_empty() && t.xp >= 0).cloned().collect()
}

/// The record's rows (`account.card.*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    Duels,
    Gates,
    Raids,
    Serpents,
    Dragons,
    Hours,
    Stars,
    Voyages,
    Silver,
}

impl Deed {
    pub fn label(self) -> &'static str {
        match self {
            Deed::Duels => "Duels",
            Deed::Gates => "Breaches closed",
            Deed::Raids => "Towns defended",
            Deed::Serpents => "Serpents slain",
            Deed::Dragons => "Dragons slain",
            Deed::Hours => "Hours broken",
            Deed::Stars => "Stars held",
            Deed::Voyages => "Voyages sailed",
            Deed::Silver => "Silver",
        }
    }
}

/// A signed-in account, as the card reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountInfo {
    pub name: String,
    pub handle: Option<String>,
    pub guest_name: Option<String>,
    /// `"linked"` or `"guest"`.
    pub kind: Option<String>,
    pub registered: Option<String>,
    pub played_s: f64,
    pub recovery_left: Option<u32>,
    pub record: Vec<(Deed, String)>,
    /// Duels won and lost, for the bar under them.
    pub duels: Option<(u32, u32)>,
    pub renown: Vec<RenownTrack>,
    pub name_as: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AccountData {
    pub stage: Stage,
    pub busy: bool,
    pub error: Option<String>,
    pub note: Option<String>,
    /// Each field's typed text (secret ones drawn as dots).
    pub values: Vec<(FieldKey, String)>,
    pub focus: Option<FieldKey>,
    pub agreed: [bool; 2],
    pub discord_on: bool,
    pub discord_only: bool,
    pub discord_first: bool,
    pub discord_link: bool,
    pub account: Option<AccountInfo>,
    pub codes: Vec<String>,
    /// A close press: the card stands in a window that may be left (not while codes show).
    pub closable: bool,
    pub scroll: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AccountRequest {
    Go(Stage),
    Submit,
    Focus(FieldKey),
    Agree(usize),
    Discord,
    OpenDiscord,
    SignOut { everywhere: bool },
    Copy,
    Save,
    Acknowledge,
    NameAs(&'static str),
    Close,
}

/// The card's presses for its stage, in the JS's order.
pub fn stage_presses(d: &AccountData) -> Vec<Act<AccountRequest>> {
    use AccountRequest as Q;
    let busy = d.busy;
    let mut a = Vec::new();
    match d.stage {
        Stage::Out if d.discord_only => a.push(Act::primary("Sign in with Discord", Q::Discord).disabled(busy)),
        Stage::Out => {
            a.push(Act::primary("Create account", Q::Go(Stage::Register)).disabled(busy));
            a.push(Act::new("Sign in", Q::Go(Stage::Login)).disabled(busy));
            if d.discord_on {
                a.push(Act::new("Sign in with Discord", Q::Discord).disabled(busy));
            }
        }
        Stage::Discord => {
            a.push(Act::primary("Open Discord", Q::OpenDiscord).disabled(!d.discord_link));
            a.push(Act::new("Back", Q::Go(Stage::Out)));
        }
        Stage::In => {
            let registered = d.account.as_ref().map(|x| x.handle.is_some()).unwrap_or(false);
            if registered {
                if d.account.as_ref().and_then(|x| x.recovery_left).is_some() {
                    a.push(Act::new("Change password", Q::Go(Stage::Password)).disabled(busy));
                }
            } else {
                a.push(Act::primary("Give it a username", Q::Go(Stage::Register)).disabled(busy));
            }
            a.push(
                Act::new(if busy { "Signing out…" } else { "Sign out" }, Q::SignOut { everywhere: false })
                    .disabled(busy),
            );
            a.push(Act::new("Sign out everywhere", Q::SignOut { everywhere: true }).disabled(busy));
        }
        Stage::Code => {
            a.push(Act::new("Copy", Q::Copy));
            a.push(Act::new("Save as a file", Q::Save));
            a.push(Act::primary("I have written them down", Q::Acknowledge));
        }
        Stage::Loading => {}
        s => {
            if let Some((submit, back)) = stage_acts(s) {
                a.push(Act::primary(if busy { "Working…" } else { submit }, Q::Submit).disabled(busy));
                a.push(Act::new("Back", Q::Go(back)).disabled(busy));
                if s == Stage::Login {
                    a.push(Act::new("Lost your password?", Q::Go(Stage::Recover)).disabled(busy));
                }
            }
        }
    }
    if d.closable && d.stage != Stage::Code {
        a.push(Act::new("Close", Q::Close).disabled(busy));
    }
    a
}

/// The card in `area`.
pub fn card(v: &View, area: Rect, d: &AccountData) -> Sheet<AccountRequest> {
    let mut s = Sheet::new();
    let k = v.kit();
    let mut f = Flow::new(area, d.scroll);
    let (tag, title, blurb) = stage_copy(d.stage);
    let signed = d.stage == Stage::In && d.account.is_some();
    let heading = if signed { d.account.as_ref().map(|a| a.name.as_str()).unwrap_or(title) } else { title };
    if tag != "Account" {
        if let Some(r) = f.take(v.measure.line_h(Face::Small), 4.0) {
            s.text(r.x, r.y, tag.to_uppercase(), Face::Small, k.brass(), Align::Left);
        }
    }
    if let Some(r) = f.take(v.measure.line_h(Face::Title), 8.0) {
        s.text(r.x, r.y, heading, Face::Title, k.body(), Align::Left);
        if let Some(t) = d.account.as_ref().and_then(|a| renown_tracks_of_card(&a.renown).into_iter().next()) {
            let chip = format!("Renown {}", t.level);
            s.text(r.right(), r.y + 6.0, chip, Face::Small, k.brass(), Align::Right);
        }
    }
    if !blurb.is_empty() {
        f.para(&mut s, v, blurb, Face::Small, k.dim());
        f.gap(10.0);
    }
    if signed {
        signed_in(&mut s, v, &mut f, d);
    }
    if d.stage == Stage::Code {
        for code in &d.codes {
            if let Some(r) = f.take(v.measure.line_h(Face::Body) + 8.0, 4.0) {
                s.boxed(r, Role::Well, Look::REST);
                s.text(r.x + 10.0, r.y + 4.0, code.clone(), Face::Body, k.gold(), Align::Left);
            }
        }
        f.gap(8.0);
    }
    for key in fields(d.stage) {
        let (label, secret, max, hint) = field_spec(*key);
        if let Some(r) = f.take(v.measure.line_h(Face::Small), 4.0) {
            s.text(r.x, r.y, label, Face::Small, k.dim(), Align::Left);
        }
        if let Some(r) = f.take(44.0, 4.0) {
            s.boxed(r, Role::Input, Look { focus: d.focus == Some(*key), disabled: d.busy, ..Look::REST });
            let typed = d.values.iter().find(|(f, _)| f == key).map(|(_, t)| t.as_str()).unwrap_or("");
            let shown: String =
                if secret { "*".repeat(typed.chars().count().min(max)) } else { typed.chars().take(max).collect() };
            s.text(
                r.x + 12.0,
                r.y + (44.0 - v.measure.line_h(Face::Body)) / 2.0,
                shown,
                Face::Body,
                k.body(),
                Align::Left,
            );
            if !d.busy {
                s.hit(r, AccountRequest::Focus(*key));
            }
        }
        if let Some(h) = hint {
            f.para(&mut s, v, &h, Face::Small, k.dim());
        }
        f.gap(8.0);
    }
    let discord_first = d.stage == Stage::Out && d.discord_only && d.discord_first;
    if discord_first || d.stage == Stage::DiscordNew {
        f.para(&mut s, v, "First time here? Tick both boxes, then sign in with Discord.", Face::Small, k.dim());
        f.gap(6.0);
    }
    let agree_stage = if discord_first { Stage::DiscordNew } else { d.stage };
    for (i, doc) in agreements(agree_stage).iter().enumerate() {
        if let Some(r) = f.take(32.0, 4.0) {
            let tick = Rect::new(r.x, r.y + 6.0, 20.0, 20.0);
            s.boxed(tick, if d.agreed[i] { Role::Chosen } else { Role::Input }, Look::REST);
            s.text(
                r.x + 30.0,
                r.y + 6.0,
                format!("I have read and agree to the {doc}"),
                Face::Body,
                k.body(),
                Align::Left,
            );
            s.hit(r, AccountRequest::Agree(i));
        }
    }
    if let Some(e) = &d.error {
        f.para(&mut s, v, e, Face::Small, k.tinted(c("#e8a49c")));
    } else if let Some(n) = &d.note {
        f.para(&mut s, v, n, Face::Small, k.tinted(c("#9fe8b4")));
    }
    f.gap(10.0);
    let list = stage_presses(d);
    if let Some(r) = f.take(ACT_H, 0.0) {
        let h = acts(&mut s, v, r.x, r.y, r.w, &list);
        f.gap(h - ACT_H);
    }
    s
}

fn signed_in(s: &mut Sheet<AccountRequest>, v: &View, f: &mut Flow, d: &AccountData) {
    let k = v.kit();
    let Some(a) = &d.account else { return };
    let section = |s: &mut Sheet<AccountRequest>, f: &mut Flow, word: &str| {
        f.gap(6.0);
        if let Some(r) = f.take(v.measure.line_h(Face::Small) + 6.0, 6.0) {
            s.text(r.x, r.y, word.to_uppercase(), Face::Small, k.brass(), Align::Left);
            s.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), c(tokens::ACT_EDGE));
        }
    };
    if !a.record.is_empty() {
        section(s, f, "Record");
        let pairs: Vec<(String, String)> = a.record.iter().map(|(d, t)| (d.label().to_string(), t.clone())).collect();
        stats(s, v, f, &pairs);
        if let Some((won, lost)) = a.duels.filter(|(w, l)| w + l > 0) {
            let pct = (100.0 * won as f64 / (won + lost) as f64).round();
            f.para(s, v, &format!("{pct}% of duels won"), Face::Small, k.dim());
            if let Some(r) = f.take(10.0, 8.0) {
                crate::menu::parts::meter(
                    s,
                    r,
                    won as f64,
                    (won + lost) as f64,
                    crate::menu::parts::Tone::Verdigris.rgba(),
                );
            }
        }
    }
    let tracks = renown_tracks_of_card(&a.renown);
    if !tracks.is_empty() {
        section(s, f, "Characters");
        let pairs: Vec<(String, String)> = tracks
            .iter()
            .map(|t| {
                let name = t.name.clone().unwrap_or_else(|| "A character".into());
                ("Renown".to_string(), format!("{name} - Renown {}, {}", t.level, t.progress))
            })
            .collect();
        stats(s, v, f, &pairs);
    }
    section(s, f, "Account");
    let mut pairs = Vec::new();
    match &a.handle {
        Some(h) => pairs.push(("Username".to_string(), h.clone())),
        None => pairs.push((
            "Name".to_string(),
            format!("{} (a guest)", a.guest_name.clone().unwrap_or_else(|| a.name.clone())),
        )),
    }
    if let Some(kind) = &a.kind {
        pairs.push(("Kind".into(), if kind == "linked" { "Registered".into() } else { "Guest".into() }));
    }
    if let Some(j) = &a.registered {
        pairs.push(("Registered".into(), j.clone()));
    }
    pairs.push(("Time played".into(), played_text(a.played_s)));
    stats(s, v, f, &pairs);
    if a.handle.is_none() {
        f.para(s, v, "Adding a username keeps everything this account already has.", Face::Small, k.dim());
    }
    if let Some(left) = a.recovery_left.filter(|_| a.handle.is_some()) {
        f.gap(6.0);
        f.para(s, v, &format!("Recovery codes: {left} left"), Face::Small, k.dim());
        if let Some(r) = f.take(ACT_H, 6.0) {
            acts(s, v, r.x, r.y, r.w, &[Act::new("Make new codes", AccountRequest::Go(Stage::Codes)).disabled(d.busy)]);
        }
    }
    if let Some(now) = a.name_as.as_deref().filter(|n| *n == "account" || *n == "character") {
        f.gap(6.0);
        f.para(s, v, "Name in game", Face::Small, k.dim());
        let list: Vec<Act<AccountRequest>> = NAME_AS_CHOICES
            .iter()
            .map(|(id, label)| Act::new(*label, AccountRequest::NameAs(id)).on(*id == now).disabled(d.busy))
            .collect();
        if let Some(r) = f.take(ACT_H, 6.0) {
            acts(s, v, r.x, r.y, r.w, &list);
        }
        let line = if now == "character" {
            format!("Others see the name of the character you play online, or {} where it cannot be shown.", a.name)
        } else {
            format!("Others see {} over your head and in chat.", a.name)
        };
        f.para(s, v, &line, Face::Small, k.dim());
    }
    f.gap(10.0);
}

/// `accountWindow`: the card in the pause window's frame, over a veil (`.px-acctwin`).
pub fn sheet(v: &View, d: &AccountData) -> Sheet<AccountRequest> {
    let mut s = Sheet::new();
    stage_veil(&mut s, v);
    // `.px-acctstage` / `.px-acctwin`: below the logo, as tall as its card up to a cap, on a solid ground
    let short = v.h <= 560.0;
    let top = if short { 10.0 } else { (v.h * 0.33).clamp(270.0, 400.0) };
    let cap = if short {
        v.h - 20.0
    } else if d.stage == Stage::In && d.account.is_some() {
        720.0_f64.min(v.h - top - 84.0)
    } else {
        580.0_f64.min(v.h * 0.58)
    };
    let w = 500.0_f64.min(v.w * 0.92);
    let (pad_x, pad_top, pad_foot) = (26.0, 22.0, 24.0);
    let inner_w = w - 2.0 * pad_x;
    let foot =
        parts::sheet_foot(v, &card(v, Rect::new(0.0, 0.0, inner_w, 1.0e6), &AccountData { scroll: 0.0, ..d.clone() }));
    let h = (foot.max(0.0) + pad_top + pad_foot).min(cap.max(120.0));
    // departure: where the card does not fit under the logo, the window rises over it rather than lose its Close
    let top = top.min(v.h - 24.0 - h).max(10.0);
    let h = h.min(v.h - top - 10.0);
    let win = Rect::new(((v.w - w) / 2.0).floor(), top, w, h);
    s.fill(win, c("#0a0c11"));
    s.boxed(win, Role::Window, Look::REST);
    let body = Rect::new(win.x + pad_x, win.y + pad_top, inner_w, h - pad_top - pad_foot);
    s.clip(body);
    s.extend(card(v, body, d));
    s.unclip();
    s
}

/// Escape closes the window, but not while the codes show (src/ui/enhanced/enhancedMenu.js onKey).
pub fn key(d: &AccountData, escape: bool) -> Option<AccountRequest> {
    (escape && d.stage != Stage::Code).then_some(AccountRequest::Close)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    fn data(stage: Stage) -> AccountData {
        AccountData {
            stage,
            busy: false,
            error: None,
            note: None,
            values: vec![(FieldKey::Handle, "Ann".into()), (FieldKey::Password, "secret".into())],
            focus: Some(FieldKey::Handle),
            agreed: [true, false],
            discord_on: true,
            discord_only: false,
            discord_first: false,
            discord_link: false,
            account: None,
            codes: vec![],
            closable: true,
            scroll: 0.0,
        }
    }

    #[test]
    fn helpers_match_the_js() {
        assert_eq!(played_text(59.0), "0m");
        assert_eq!(played_text(3725.0), "1h 2m");
        assert_eq!(fields(Stage::Recover), &[FieldKey::Handle, FieldKey::Code, FieldKey::Password, FieldKey::Confirm]);
        assert_eq!(stage_acts(Stage::Codes), Some(("Make new codes", Stage::In)));
        let r = |l: &str, xp| RenownTrack { name: None, level: l.into(), xp, progress: String::new() };
        assert_eq!(renown_tracks_of_card(&[r("", 1), r("Known", -1), r("Known", 0)]).len(), 1);
    }

    #[test]
    fn stages_press_and_codes_hold_escape() {
        let m = MonoMeasure { glyph: 6.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let s = sheet(&v, &data(Stage::Login));
            let reqs: Vec<_> = s
                .hits()
                .into_iter()
                .map(|(r, q)| {
                    assert!(r.x >= 0.0 && r.right() <= w && r.bottom() <= h, "{r:?}");
                    q
                })
                .collect();
            assert!(reqs.contains(&AccountRequest::Focus(FieldKey::Password)));
            assert!(reqs.contains(&AccountRequest::Submit));
        }
        let mut busy = data(Stage::Login);
        busy.busy = true;
        assert!(stage_presses(&busy).iter().all(|a| a.disabled));
        assert_eq!(key(&data(Stage::Code), true), None);
        assert_eq!(key(&data(Stage::Out), true), Some(AccountRequest::Close));
    }
}
