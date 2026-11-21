//! The account card, ported from `src/ui/accountFlow.js` (its stages, fields, agreements and the client's own
//! refusals) and the card `src/ui/enhanced/enhancedAccount.js` draws over it: sign in, create an account, recover
//! with a code, change the password, make new recovery codes, sign in through Discord, and the codes shown once.
//! Drawn with the classic [`page`](dfo_ui::page) kit in place of the DOM card.
//!
//! The flow itself (the requests to the account service, its answers, the session) is the network crate's: the
//! card reads an [`AccountState`] and answers an [`AccountRequest`]. What the player types lives only in the card's
//! buffers, for display; a secret field draws as stars, the buffers are wiped whenever the stage changes, and the
//! values leave only inside [`AccountRequest::Submit`], whose `Debug` never prints a secret.
//!
//! Departures: the signed-in card shows the account rows the state hands it; its wardrobe, Patreon, shop, Aurum and
//! season panels are other screens. A document opens as a request for the host to open the link.

use std::fmt;

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::{wrap_text, Font};
use dfo_ui::Quads;

/// `STAGES`: every stage the card can be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stage {
    #[default]
    Loading,
    Out,
    Register,
    Login,
    Recover,
    /// The recovery codes, readable once; the only way on is "I have written them down".
    Code,
    In,
    Password,
    Discord,
    DiscordNew,
    Codes,
}

/// One field a stage asks for (`FIELD_SPEC`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Handle,
    Password,
    Confirm,
    OldPassword,
    Code,
}

impl Field {
    pub fn label(self) -> &'static str {
        match self {
            Field::Handle => "Username",
            Field::Password => "Password",
            Field::Confirm => "Repeat password",
            Field::OldPassword => "Current password",
            Field::Code => "Recovery code",
        }
    }

    pub fn hint(self) -> String {
        match self {
            Field::Handle => "One word, 3 to 24 characters, starting with a letter.".into(),
            Field::Password => format!("At least {PASSWORD_MIN_LEN} characters."),
            Field::Code => "One of the recovery codes you wrote down.".into(),
            Field::Confirm | Field::OldPassword => String::new(),
        }
    }

    /// A secret draws as stars: a recovery code or password read off a shoulder is the account.
    pub fn secret(self) -> bool {
        matches!(self, Field::Password | Field::Confirm | Field::OldPassword)
    }

    pub fn max(self) -> usize {
        match self {
            Field::Handle => 24,
            Field::Code => 40,
            _ => 200,
        }
    }
}

pub const PASSWORD_MIN_LEN: usize = 8;
pub const TERMS_URL: &str = "https://daggerfalljs.dev/terms/";
pub const PRIVACY_URL: &str = "https://daggerfalljs.dev/privacy/";

/// `FIELDS`: the fields each stage asks for, in order.
pub fn fields(stage: Stage) -> &'static [Field] {
    use Field::*;
    match stage {
        Stage::Register => &[Handle, Password, Confirm],
        Stage::Login => &[Handle, Password],
        Stage::Recover => &[Handle, Code, Password, Confirm],
        Stage::Password => &[OldPassword, Password, Confirm],
        Stage::Codes => &[OldPassword, Code],
        _ => &[],
    }
}

/// The documents a new account agrees to (`AGREEMENT_SPEC`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agreement {
    Terms,
    Privacy,
}

impl Agreement {
    pub fn label(self) -> &'static str {
        match self {
            Agreement::Terms => "Terms of Service",
            Agreement::Privacy => "Privacy Policy",
        }
    }

    pub fn url(self) -> &'static str {
        match self {
            Agreement::Terms => TERMS_URL,
            Agreement::Privacy => PRIVACY_URL,
        }
    }
}

/// `AGREEMENTS`: only the stages that make an account ask.
pub fn agreements(stage: Stage) -> &'static [Agreement] {
    match stage {
        Stage::Register | Stage::DiscordNew => &[Agreement::Terms, Agreement::Privacy],
        _ => &[],
    }
}

/// `HANDLE_RE`: a letter, then 2 to 23 characters that are not white space.
pub fn handle_shape_ok(h: &str) -> bool {
    let mut c = h.chars();
    let n = h.chars().count();
    c.next().is_some_and(|f| f.is_ascii_alphabetic()) && (3..=24).contains(&n) && !h.chars().any(char::is_whitespace)
}

/// `localRefusal`: the checks the service cannot make, in the order a player meets them. A handle is trimmed; a
/// password never is.
pub fn local_refusal(
    stage: Stage,
    value: &dyn Fn(Field) -> String,
    agreed: &dyn Fn(Agreement) -> bool,
) -> Option<String> {
    let f = fields(stage);
    let has = |k| f.contains(&k);
    let v = |k| value(k).trim().to_string();
    if has(Field::Handle) && v(Field::Handle).is_empty() {
        return Some("Type your username.".into());
    }
    if has(Field::Handle) && !handle_shape_ok(&v(Field::Handle)) {
        return Some("A username is one word, 3 to 24 characters, starting with a letter, and no spaces.".into());
    }
    if has(Field::Code) && v(Field::Code).is_empty() {
        return Some("Type the recovery code you were given.".into());
    }
    if has(Field::OldPassword) && value(Field::OldPassword).is_empty() {
        return Some("Type your password.".into());
    }
    if has(Field::Password) && value(Field::Password).is_empty() {
        return Some("Type your password.".into());
    }
    if has(Field::Password) && value(Field::Password).chars().count() < PASSWORD_MIN_LEN {
        return Some(format!("A password is at least {PASSWORD_MIN_LEN} characters."));
    }
    if has(Field::Confirm) && value(Field::Password) != value(Field::Confirm) {
        return Some("Those two passwords are not the same.".into());
    }
    for &a in agreements(stage) {
        if !agreed(a) {
            return Some(format!("Read and agree to the {} to create an account.", a.label()));
        }
    }
    None
}

/// `recoveryCodesText`: the codes as the file the player keeps, a code a line, numbered.
pub fn recovery_codes_text(handle: &str, codes: &[String]) -> String {
    let mut s = format!(
        "DFO Online recovery codes for {}\nEach code works once, if you forget your password. Keep this file somewhere safe.\n\n",
        if handle.is_empty() { "?" } else { handle }
    );
    for (i, c) in codes.iter().enumerate() {
        s.push_str(&format!("{}. {c}\n", i + 1));
    }
    s
}

/// `recoveryCodesFileName`: the account's name in it, so two accounts' files never overwrite each other.
pub fn recovery_codes_file_name(handle: &str) -> String {
    let h: String = handle.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect::<String>();
    let h = h.to_lowercase();
    format!("dfo-recovery-codes-{}.txt", if h.is_empty() { "account" } else { &h })
}

/// `playedText`: hours and minutes, never seconds.
pub fn played_text(s: f64) -> String {
    let m = (if s.is_finite() && s > 0.0 { s } else { 0.0 } / 60.0).floor() as i64;
    let h = m / 60;
    if h > 0 {
        format!("{h}h {}m", m % 60)
    } else {
        format!("{m}m")
    }
}

/// The signed-in account, its rows already in words where the service formats them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AccountInfo {
    /// None for a guest.
    pub handle: Option<String>,
    pub guest_name: String,
    pub registered: Option<String>,
    pub played_s: f64,
    /// Recovery codes left; none for an account made through Discord (no password, no codes).
    pub recovery_left: Option<i32>,
    /// The record: duels, breaches closed and the rest, label and value.
    pub record: Vec<(String, String)>,
}

/// The flow's reads.
pub trait AccountState {
    fn stage(&self) -> Stage;
    fn busy(&self) -> bool;
    /// A refusal sentence, and a sentence that is not a failure.
    fn error(&self) -> String;
    fn note(&self) -> String;
    fn account(&self) -> Option<AccountInfo>;
    /// The codes on the `Code` stage; never stored.
    fn recovery_codes(&self) -> Vec<String>;
    /// Discord: offered, and the only way in.
    fn discord(&self) -> (bool, bool);
    /// The device has not signed in through Discord before.
    fn discord_first(&self) -> bool;
    /// Discord's link while its answer is waited for.
    fn discord_link(&self) -> Option<String>;
}

/// What the player typed, sent with a submission. `Debug` prints the field names only.
#[derive(Clone, PartialEq, Default)]
pub struct Values(pub Vec<(Field, String)>);

impl Values {
    pub fn get(&self, f: Field) -> &str {
        self.0.iter().find(|(k, _)| *k == f).map_or("", |(_, v)| v)
    }
}

impl fmt::Debug for Values {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.0.iter().map(|(k, _)| k)).finish()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AccountRequest {
    None,
    Close,
    /// Move to a stage (the flow wipes what belonged to the one left).
    Go(Stage),
    /// The one submission door, after the card's own checks passed; the agreed boxes are all ticked.
    Submit(Values),
    DiscordSignIn,
    /// Open a link outside the game: Discord's, or a document.
    OpenLink(String),
    SignOut {
        everywhere: bool,
    },
    /// "I have written them down": the codes are dropped.
    Acknowledge,
    /// The codes to the clipboard, or saved as `recovery_codes_file_name` with `recovery_codes_text`.
    CopyCodes,
    SaveCodes,
    /// The Skins card: who the player is drawn as (skinCard.js, on the profile).
    Skins,
}

#[derive(Debug, Clone, PartialEq)]
enum Act {
    None,
    Field(usize),
    Agree(usize),
    Do(AccountRequest),
    Submit,
}

/// The card: the page kit, the typed buffers and the field being typed into.
#[derive(Default)]
pub struct AccountCard {
    kit: Page,
    stage: Stage,
    values: Vec<String>,
    agreed: Vec<bool>,
    pub focus: usize,
    local_error: String,
}

impl fmt::Debug for AccountCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccountCard").field("stage", &self.stage).field("focus", &self.focus).finish()
    }
}

const STARS: char = '*';
/// The widest a row's words run on a page without tabs.
const WRAP_W: f64 = 300.0;

impl AccountCard {
    /// Follows the flow's stage; a move wipes the buffers and the ticks, so a box is only ticked on its own stage.
    fn sync(&mut self, s: &dyn AccountState) {
        let st = s.stage();
        if st != self.stage || self.values.len() != fields(st).len() {
            self.stage = st;
            self.values = vec![String::new(); fields(st).len()];
            self.agreed = vec![false; agreements(st).len()];
            (self.focus, self.local_error, self.kit) = (0, String::new(), Page::default());
        }
        if st == Stage::Out && self.discord_first(s) && self.agreed.len() != 2 {
            self.agreed = vec![false; 2];
        }
    }

    fn discord_first(&self, s: &dyn AccountState) -> bool {
        let (_, only) = s.discord();
        self.stage == Stage::Out && only && s.discord_first()
    }

    fn boxes(&self, s: &dyn AccountState) -> &'static [Agreement] {
        if self.discord_first(s) {
            &[Agreement::Terms, Agreement::Privacy]
        } else {
            agreements(self.stage)
        }
    }

    fn view(&self, s: &dyn AccountState, font: &Font) -> (PageView, Vec<Act>) {
        let (mut rows, mut acts) = (Vec::new(), Vec::new());
        let mut push = |r: Row, a: Act| {
            rows.push(r);
            acts.push(a);
        };
        // a sentence the player must read whole (the codes are shown once) wraps rather than being cut
        let said = |push: &mut dyn FnMut(Row, Act), text: &str, tone: Tone, a: Act| {
            for line in wrap_text(&font.fnt, text, WRAP_W) {
                push(Row { label: line, tone, ..Row::default() }, a.clone());
            }
        };
        let st = self.stage;
        let (title, blurb) = stage_copy(st);
        if st == Stage::Code {
            push(Row::title("Write these down"), Act::None);
        }
        push(Row::title(title), Act::None);
        if !blurb.is_empty() {
            said(&mut push, blurb, Tone::Note, Act::None);
        }
        if st == Stage::In {
            if let Some(a) = s.account() {
                // a value in a 56-pixel cell would be cut ("Sep 21, 20..."), so each row reads "Label: value"
                let mut line =
                    |label: &str, value: &str| push(Row::plain(format!("{label}: {value}"), vec![]), Act::None);
                for (label, value) in &a.record {
                    line(label, value);
                }
                match &a.handle {
                    Some(h) => line("Username", h),
                    None => line("Name", &format!("{} (a guest)", a.guest_name)),
                }
                line("Kind", if a.handle.is_some() { "Registered" } else { "Guest" });
                if let Some(r) = &a.registered {
                    line("Registered", r);
                }
                line("Time played", &played_text(a.played_s));
                if let Some(n) = a.recovery_left {
                    line("Recovery codes", &format!("{n} left"));
                }
                if a.handle.is_none() {
                    said(
                        &mut push,
                        "Adding a username keeps everything this account already has.",
                        Tone::Note,
                        Act::None,
                    );
                }
            }
        }
        if st == Stage::Code {
            for (i, c) in s.recovery_codes().iter().enumerate() {
                push(Row::plain(format!("{}. {c}", i + 1), vec![]), Act::None);
            }
        }
        for (i, &f) in fields(st).iter().enumerate() {
            push(Row::plain(f.label(), vec![]), Act::Field(i));
            let v = &self.values[i];
            let shown = if f.secret() { STARS.to_string().repeat(v.chars().count()) } else { v.clone() };
            let caret = if i == self.focus { "_" } else { "" };
            let mut r = Row::plain(format!("{shown}{caret}"), vec![]);
            r.selected = i == self.focus;
            push(r, Act::Field(i));
            if !f.hint().is_empty() {
                said(&mut push, &f.hint(), Tone::Note, Act::Field(i));
            }
        }
        if self.discord_first(s) || st == Stage::DiscordNew {
            said(&mut push, "First time here? Tick both boxes, then sign in with Discord.", Tone::Note, Act::None);
        }
        for (i, a) in self.boxes(s).iter().enumerate() {
            let cells = vec![Cell::Button { label: "Read".into(), enabled: true }, Cell::Toggle(self.agreed[i])];
            push(Row::plain(format!("I have read and agree to the {}", a.label()), cells), Act::Agree(i));
        }
        let error = if self.local_error.is_empty() { s.error() } else { self.local_error.clone() };
        if !error.is_empty() {
            said(&mut push, &error, Tone::Bad, Act::None);
        } else if !s.note().is_empty() {
            said(&mut push, &s.note(), Tone::Good, Act::None);
        }
        let busy = s.busy();
        let mut act = |label: &str, a: Act, primary: bool, enabled: bool| {
            let mut r = Row::plain(label, vec![]);
            r.selected = primary;
            if !enabled {
                r.tone = Tone::Dim;
            }
            push(r, if enabled { a } else { Act::None });
        };
        use AccountRequest as Q;
        let (discord_on, discord_only) = s.discord();
        match st {
            Stage::Out if discord_only => act("Sign in with Discord", Act::Do(Q::DiscordSignIn), true, !busy),
            Stage::Out => {
                act("Create account", Act::Do(Q::Go(Stage::Register)), true, !busy);
                act("Sign in", Act::Do(Q::Go(Stage::Login)), false, !busy);
                if discord_on {
                    act("Sign in with Discord", Act::Do(Q::DiscordSignIn), false, !busy);
                }
            }
            Stage::Discord => {
                let link = s.discord_link().filter(|l| l.starts_with("https://discord.com/"));
                let ok = link.is_some();
                act("Open Discord", Act::Do(Q::OpenLink(link.unwrap_or_default())), true, ok);
                act("Back", Act::Do(Q::Go(Stage::Out)), false, true);
            }
            Stage::In => {
                if s.account().is_some_and(|a| a.recovery_left.is_some()) {
                    act("Make new codes", Act::Do(Q::Go(Stage::Codes)), false, !busy);
                }
                match s.account().and_then(|a| a.handle.map(|_| a.recovery_left)) {
                    Some(Some(_)) => act("Change password", Act::Do(Q::Go(Stage::Password)), false, !busy),
                    Some(None) => {}
                    None => act("Give it a username", Act::Do(Q::Go(Stage::Register)), true, !busy),
                }
                act("Skins", Act::Do(Q::Skins), false, true);
                act(
                    if busy { "Signing out..." } else { "Sign out" },
                    Act::Do(Q::SignOut { everywhere: false }),
                    false,
                    !busy,
                );
                act("Sign out everywhere", Act::Do(Q::SignOut { everywhere: true }), false, !busy);
            }
            Stage::Code => {
                act("Copy", Act::Do(Q::CopyCodes), false, true);
                act("Save as a file", Act::Do(Q::SaveCodes), false, true);
                act("I have written them down", Act::Do(Q::Acknowledge), true, true);
            }
            Stage::Loading => {}
            _ => {
                let (submit, back) = stage_acts(st);
                act(if busy { "Working..." } else { submit }, Act::Submit, true, !busy);
                act("Back", Act::Do(Q::Go(back)), false, !busy);
                if st == Stage::Login {
                    act("Lost your password?", Act::Do(Q::Go(Stage::Recover)), false, !busy);
                }
            }
        }
        // no Close over the codes: "I have written them down" is the only way off them
        if st != Stage::Code {
            act("Close", Act::Do(Q::Close), false, !busy);
        }
        (PageView { title: "Account".into(), tabs: vec![], tab: 0, rows, foot: String::new() }, acts)
    }

    fn submit(&mut self, s: &dyn AccountState) -> AccountRequest {
        let f = fields(self.stage);
        let value = |k: Field| f.iter().position(|&x| x == k).map_or(String::new(), |i| self.values[i].clone());
        let boxes = self.boxes(s);
        let agreed = |a: Agreement| boxes.iter().position(|&x| x == a).is_some_and(|i| self.agreed[i]);
        if let Some(why) = local_refusal(self.stage, &value, &agreed) {
            self.local_error = why;
            return AccountRequest::None;
        }
        AccountRequest::Submit(Values(f.iter().map(|&k| (k, value(k))).collect()))
    }

    fn act(&mut self, s: &dyn AccountState, a: Act, cell: Option<usize>) -> AccountRequest {
        match a {
            Act::Field(i) => {
                self.focus = i;
                AccountRequest::None
            }
            Act::Agree(i) if cell == Some(0) => AccountRequest::OpenLink(self.boxes(s)[i].url().into()),
            Act::Agree(i) => {
                self.agreed[i] = !self.agreed[i];
                self.local_error.clear();
                AccountRequest::None
            }
            Act::Submit => self.submit(s),
            // Discord-first ticks ride the sign-in itself
            Act::Do(AccountRequest::DiscordSignIn) if self.discord_first(s) && self.agreed.iter().any(|t| !t) => {
                let missing = self.boxes(s).iter().zip(&self.agreed).find(|(_, t)| !**t).map(|(a, _)| *a);
                if let Some(a) = missing {
                    self.local_error = format!("Read and agree to the {} to create an account.", a.label());
                }
                AccountRequest::None
            }
            Act::Do(r) => r,
            Act::None => AccountRequest::None,
        }
    }

    pub fn click(&mut self, s: &dyn AccountState, font: &Font, vx: f64, vy: f64) -> AccountRequest {
        self.sync(s);
        let (v, acts) = self.view(s, font);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) if self.stage != Stage::Code && !s.busy() => AccountRequest::Close,
            Some(PageHit::Row(r)) => self.act(s, acts[r].clone(), None),
            Some(PageHit::Cell { row, cell, .. }) => self.act(s, acts[row].clone(), Some(cell)),
            _ => AccountRequest::None,
        }
    }

    /// Typing goes to the focused field; Tab moves on, Return submits, Escape closes (never over the codes).
    pub fn key_down(&mut self, s: &dyn AccountState, font: &Font, code: &str, ch: Option<char>) -> AccountRequest {
        self.sync(s);
        let f = fields(self.stage);
        match code {
            "Escape" if self.stage != Stage::Code && !s.busy() => return AccountRequest::Close,
            "Enter" | "NumpadEnter" if !f.is_empty() && !s.busy() => return self.submit(s),
            "Tab" if !f.is_empty() => {
                self.focus = (self.focus + 1) % f.len();
                return AccountRequest::None;
            }
            _ => {}
        }
        let Some(buf) = self.values.get_mut(self.focus) else {
            let (v, _) = self.view(s, font);
            self.kit.key(&v, code);
            return AccountRequest::None;
        };
        if code == "Backspace" {
            buf.pop();
        } else if let Some(c) = ch.filter(|c| !c.is_control()) {
            if buf.chars().count() < f[self.focus].max() {
                buf.push(c);
            }
        }
        self.local_error.clear();
        AccountRequest::None
    }

    pub fn wheel(&mut self, s: &dyn AccountState, font: &Font, dir: i32) {
        self.sync(s);
        let (v, _) = self.view(s, font);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn AccountState, width: f64, height: f64, font: &Font) {
        self.sync(s);
        let (v, _) = self.view(s, font);
        self.kit.draw(out, &v, width, height, font);
    }
}

/// `STAGE_COPY`: each stage's title and the one line a player cannot guess.
pub fn stage_copy(st: Stage) -> (&'static str, &'static str) {
    match st {
        Stage::Loading => ("One moment", ""),
        Stage::Out => ("Your account", ""),
        Stage::Register => ("Create an account", ""),
        Stage::Login => ("Sign in", ""),
        Stage::Recover => ("Use your recovery code", "This signs every device out, including this one."),
        Stage::Code => (
            "Your recovery codes",
            "These codes are shown only now. Each works once if you forget your password. You can make new ones from your profile.",
        ),
        Stage::In => ("Signed in", ""),
        Stage::Password => ("Change your password", "Every other device will be signed out."),
        Stage::Codes => (
            "New recovery codes",
            "Type your password and one of your current recovery codes. Those codes will stop working.",
        ),
        Stage::Discord => (
            "Sign in with Discord",
            "Open Discord and say yes there. Then come back: this card signs you in by itself.",
        ),
        Stage::DiscordNew => ("Create account", ""),
    }
}

/// `STAGE_ACTS`: the button a form stage submits with, and where Back goes.
pub fn stage_acts(st: Stage) -> (&'static str, Stage) {
    match st {
        Stage::Register => ("Create account", Stage::Out),
        Stage::Login => ("Sign in", Stage::Out),
        Stage::Recover => ("Set a new password", Stage::Login),
        Stage::Password => ("Change password", Stage::In),
        Stage::Codes => ("Make new codes", Stage::In),
        _ => ("Sign in with Discord", Stage::Out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};
    use dfo_ui::text::Font;

    /// FONT0003 from ARENA2 (`sh tools/fetch-data.sh`); the card wraps by it.
    fn font() -> Option<Font> {
        let bytes = std::fs::read(dfo_assets::arena2_path()?.join("FONT0003.FNT")).ok()?;
        Some(Font { fnt: dfo_assets::fnt::FntFile::load(&bytes).ok()?, tex: dfo_ui::TexId(0) })
    }

    struct Flow(Stage);
    impl AccountState for Flow {
        fn stage(&self) -> Stage {
            self.0
        }
        fn busy(&self) -> bool {
            false
        }
        fn error(&self) -> String {
            String::new()
        }
        fn note(&self) -> String {
            String::new()
        }
        fn account(&self) -> Option<AccountInfo> {
            None
        }
        fn recovery_codes(&self) -> Vec<String> {
            vec!["abc-123".into()]
        }
        fn discord(&self) -> (bool, bool) {
            (false, false)
        }
        fn discord_first(&self) -> bool {
            true
        }
        fn discord_link(&self) -> Option<String> {
            None
        }
    }

    fn y(r: usize) -> f64 {
        CONTENT[1] + r as f64 * ROW_H + 2.0
    }

    #[test]
    fn refusals_in_order() {
        let vals = |h: &'static str, p: &'static str, c: &'static str| {
            move |f: Field| match f {
                Field::Handle => h.to_string(),
                Field::Password => p.to_string(),
                Field::Confirm => c.to_string(),
                _ => String::new(),
            }
        };
        let yes = |_| true;
        let r = |h, p, c| local_refusal(Stage::Register, &vals(h, p, c), &yes);
        assert_eq!(r("", "", "").unwrap(), "Type your username.");
        assert!(r("1abc", "", "").unwrap().starts_with("A username is one word"));
        assert_eq!(r("Ysolde", "short", "short").unwrap(), "A password is at least 8 characters.");
        assert_eq!(r("Ysolde", "longenough", "longenougH").unwrap(), "Those two passwords are not the same.");
        assert_eq!(r(" Ysolde ", " spaced pw ", " spaced pw "), None);
        let no = |a: Agreement| a == Agreement::Terms;
        let why = local_refusal(Stage::Register, &vals("Ysolde", "longenough", "longenough"), &no).unwrap();
        assert_eq!(why, "Read and agree to the Privacy Policy to create an account.");
        assert!(handle_shape_ok("Abc") && !handle_shape_ok("Ab") && !handle_shape_ok("Ab c"));
    }

    #[test]
    fn words_and_files() {
        assert_eq!(played_text(59.0), "0m");
        assert_eq!(played_text(3720.0), "1h 2m");
        assert_eq!(recovery_codes_file_name("Sir Mc.Mob"), "dfo-recovery-codes-sirmcmob.txt");
        assert_eq!(recovery_codes_file_name(""), "dfo-recovery-codes-account.txt");
        assert!(recovery_codes_text("x", &["a".into(), "b".into()]).ends_with("1. a\n2. b\n"));
    }

    #[test]
    fn typing_masks_and_submits() {
        let Some(f) = font() else { return };
        let s = Flow(Stage::Login);
        let mut c = AccountCard::default();
        for ch in "Ysolde".chars() {
            c.key_down(&s, &f, "KeyX", Some(ch));
        }
        c.key_down(&s, &f, "Tab", None);
        for ch in "hunter22".chars() {
            c.key_down(&s, &f, "KeyX", Some(ch));
        }
        let (v, _) = c.view(&s, &f);
        assert!(v.rows.iter().any(|r| r.label == "********_"));
        assert!(!v.rows.iter().any(|r| r.label.contains("hunter")));
        let req = c.key_down(&s, &f, "Enter", None);
        let AccountRequest::Submit(vals) = &req else { panic!("{req:?}") };
        assert_eq!(vals.get(Field::Password), "hunter22");
        assert!(!format!("{req:?}").contains("hunter"));
        // a new stage wipes the buffers
        let s2 = Flow(Stage::Register);
        c.key_down(&s2, &f, "KeyX", Some('Q'));
        assert_eq!(c.values[0], "Q");
    }

    #[test]
    fn rows_answer() {
        let Some(f) = font() else { return };
        let s = Flow(Stage::Register);
        let mut c = AccountCard::default();
        // title, then handle (label, value, hint), password (3), confirm (label, value), terms, privacy
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        c.click(&s, &f, 20.0, y(4));
        assert_eq!(c.focus, 1);
        assert_eq!(c.click(&s, &f, right, y(9)), AccountRequest::None);
        assert!(c.agreed[0]);
        let read = right - 58.0;
        assert_eq!(c.click(&s, &f, read, y(10)), AccountRequest::OpenLink(PRIVACY_URL.into()));
        let s = Flow(Stage::Code);
        let mut c = AccountCard::default();
        c.sync(&s);
        let (v, acts) = c.view(&s, &f);
        assert!(v.rows.iter().all(|r| r.label != "Close"));
        let ack = acts.iter().position(|a| *a == Act::Do(AccountRequest::Acknowledge)).unwrap();
        assert_eq!(c.click(&s, &f, 20.0, y(ack)), AccountRequest::Acknowledge);
        assert_eq!(c.key_down(&s, &f, "Escape", None), AccountRequest::None);
    }
}
