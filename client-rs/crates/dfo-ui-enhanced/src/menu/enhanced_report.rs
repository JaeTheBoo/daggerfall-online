//! Ports `src/ui/enhanced/enhancedReport.js`: the private report form and the readers' inbox, three panes drawn in the
//! mailbox's window (`enhanced_post`): `Compose` (the form, what is sent with it, and the player's own reports),
//! `Inbox` (a reader's open or closed reports) and `Reading` (one report, and its closes).
//!
//! Departures: the fields are drawn as the kit's inputs and typed into by the app (a press answers `Focus`); the desk
//! (`src/net/privateReport.js`) is the app's and comes in as data. `reportStateText` and `reportKindText` (that module's)
//! are ported here because the panes are their only reader. The radio's dot is the kit's chosen surface.

use crate::kit::{Look, Rect, Role};
use crate::menu::parts::{acts, Act, Flow, ACT_H};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// `REPORT_KINDS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportKind {
    Exploit,
    Bug,
    Security,
}

impl ReportKind {
    pub const ALL: [ReportKind; 3] = [ReportKind::Exploit, ReportKind::Bug, ReportKind::Security];
    pub fn id(self) -> &'static str {
        match self {
            ReportKind::Exploit => "exploit",
            ReportKind::Bug => "bug",
            ReportKind::Security => "security",
        }
    }
    /// `KIND_CHOICES`: the name and the hint the form shows.
    pub fn choice(self) -> (&'static str, &'static str) {
        match self {
            ReportKind::Exploit => (
                "An exploit",
                "something players could abuse: gold or items from nothing, a duplicate, a way past a limit",
            ),
            ReportKind::Bug => ("A bug", "something that does not work as it should"),
            ReportKind::Security => {
                ("Account or server security", "a way into someone else's account, saves or the servers")
            }
        }
    }
    /// `reportKindText`: the word a list says.
    pub fn word(self) -> &'static str {
        match self {
            ReportKind::Exploit => "Exploit",
            ReportKind::Bug => "Bug",
            ReportKind::Security => "Security",
        }
    }
}

/// `REPORT_STATES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportState {
    Open,
    Fixed,
    WontFix,
    Duplicate,
}

impl ReportState {
    pub fn id(self) -> &'static str {
        match self {
            ReportState::Open => "open",
            ReportState::Fixed => "fixed",
            ReportState::WontFix => "wontfix",
            ReportState::Duplicate => "duplicate",
        }
    }
}

/// `reportStateText`.
pub fn report_state_text(s: ReportState) -> &'static str {
    match s {
        ReportState::Open => "Open",
        ReportState::Fixed => "Fixed",
        ReportState::WontFix => "Won't fix",
        ReportState::Duplicate => "Duplicate",
    }
}

/// `myReportStateText`: whether an open report has been read, else how it was closed.
pub fn my_report_state_text(read: bool, state: ReportState) -> &'static str {
    match state {
        ReportState::Open if read => "Read by the developers",
        ReportState::Open => "Sent",
        s => report_state_text(s),
    }
}

/// What rides with a report (`reportContextOf`): the update, the build tag and where it runs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReportContext {
    pub update: Option<String>,
    pub build: Option<String>,
    /// `"desktop"`, `"browser"` or neither.
    pub app: Option<String>,
}

/// `reportBuildText`.
pub fn report_build_text(ctx: &ReportContext) -> String {
    if ctx.update.is_none() && ctx.build.is_none() {
        return "an unknown build".into();
    }
    let name = match &ctx.update {
        Some(u) => format!("DFO Online {u}"),
        None => "DFO Online".into(),
    };
    let where_ = match ctx.app.as_deref() {
        Some("desktop") => Some("desktop app"),
        Some("browser") => Some("in a browser"),
        _ => None,
    };
    let mut parts = vec![name];
    if let Some(b) = &ctx.build {
        parts.push(format!("({b})"));
    }
    if let Some(w) = where_ {
        parts.push(w.into());
    }
    parts.join(" ")
}

/// Which list the inbox shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Open,
    Closed,
}

/// The box's session, as the form reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Session {
    In,
    Guest,
    SignedOut,
}

/// `reportPaneKey`: the key a pane stands under.
pub fn report_pane_key(view: &ReportView) -> String {
    match view {
        ReportView::Reading(r) => format!("reading:{}", r.id),
        ReportView::Inbox(i) => format!("inbox:{}", if i.which == Which::Closed { "closed" } else { "open" }),
        ReportView::Compose(cmp) => format!(
            "report:{}",
            match cmp.session {
                Session::Guest => "guest",
                Session::SignedOut => "out",
                Session::In => "in",
            }
        ),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Subject,
    Body,
}

/// One of the player's own reports under the form.
#[derive(Debug, Clone, PartialEq)]
pub struct MyReport {
    pub subject: String,
    pub kind: ReportKind,
    pub day: String,
    pub read: bool,
    pub state: ReportState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComposeData {
    pub session: Session,
    pub kind: Option<ReportKind>,
    pub subject: String,
    pub body: String,
    pub focus: Option<Field>,
    pub context: ReportContext,
    pub sending: bool,
    /// `None` while looking; the error flag says the look failed.
    pub mine: Option<Vec<MyReport>>,
    pub mine_error: bool,
}

/// A report's line in the inbox.
#[derive(Debug, Clone, PartialEq)]
pub struct InboxRow {
    pub id: String,
    pub subject: String,
    pub kind: ReportKind,
    pub from: Option<String>,
    pub day: String,
    pub read: bool,
    pub state: ReportState,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InboxData {
    pub which: Which,
    pub open_count: u32,
    pub rows: Option<Vec<InboxRow>>,
    /// The refusal's words, when the last look failed.
    pub error: Option<String>,
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FullReport {
    pub subject: String,
    pub kind: ReportKind,
    pub from: Option<String>,
    pub day: String,
    pub state: ReportState,
    pub context: ReportContext,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReadingData {
    pub id: String,
    pub report: Option<FullReport>,
    pub failed: bool,
    pub closing: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReportView {
    Compose(ComposeData),
    Inbox(InboxData),
    Reading(ReadingData),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReportRequest {
    /// Back to the post, or from a report to the inbox.
    Back,
    Kind(ReportKind),
    Focus(Field),
    Send,
    Tab(Which),
    LookAgain,
    More,
    Open(String),
    Retry,
    Close(String, ReportState),
}

/// `fromLine`: a report's kind, who sent it and when, and its state where given.
pub fn from_line(kind: ReportKind, from: Option<&str>, day: &str, state: Option<&str>) -> String {
    let k = kind.word();
    match (from, state) {
        (None, _) => [Some(k), Some(day), state].into_iter().flatten().collect::<Vec<_>>().join(" - "),
        (Some(f), Some(s)) => format!("{k} - from {f} - {day} - {s}"),
        (Some(f), None) => format!("{k} - from {f} - {day}"),
    }
}

/// The window's title over a pane (`report.title` / `report.inboxDoor`).
pub fn title(view: &ReportView) -> &'static str {
    match view {
        ReportView::Compose(_) => "Report privately",
        _ => "Private reports",
    }
}

const SUBJECT_MAX: usize = 80;
/// `REPORT_WORDS_MAX`.
pub const REPORT_WORDS_MAX: usize = 3000;

/// The pane in `area` (the mailbox window's body under its head).
pub fn sheet(v: &View, area: Rect, view: &ReportView, scroll: f64) -> Sheet<ReportRequest> {
    let mut s = Sheet::new();
    let mut f = Flow::new(area, scroll);
    f.gap(6.0);
    match view {
        ReportView::Compose(d) => compose(&mut s, v, &mut f, d),
        ReportView::Inbox(d) => inbox(&mut s, v, &mut f, d),
        ReportView::Reading(d) => reading(&mut s, v, &mut f, d),
    }
    s
}

fn foot(s: &mut Sheet<ReportRequest>, v: &View, f: &mut Flow, list: &[Act<ReportRequest>]) {
    if let Some(r) = f.take(ACT_H, 10.0) {
        acts(s, v, r.x, r.y, r.w, list);
    }
}

fn compose(s: &mut Sheet<ReportRequest>, v: &View, f: &mut Flow, d: &ComposeData) {
    let k = v.kit();
    let back = Act::new("Back", ReportRequest::Back);
    if d.session != Session::In {
        let why = if d.session == Session::Guest {
            "Private reports need a username and a password, so the developers can follow up with you. Give this account one, then send it."
        } else {
            "Sign in to an account to send a private report."
        };
        f.para(s, v, why, Face::Small, k.dim());
        f.gap(10.0);
        foot(s, v, f, &[back]);
        return;
    }
    f.para(s, v, "Found an exploit, a bug or a security hole? Tell the developers here, and only they can read it. Please keep exploits out of chat, Discord and the Notice Board until they are fixed.", Face::Small, k.dim());
    f.gap(10.0);
    f.para(s, v, "What is it?", Face::Small, k.dim());
    f.gap(6.0);
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    for kind in ReportKind::ALL {
        let (name, hint) = kind.choice();
        let hint_lines = v.measure.wrap(Face::Small, hint, f.area.w - 48.0);
        let h = 16.0 + lb + 2.0 + hint_lines.len() as f64 * ls;
        if let Some(r) = f.take(h, 6.0) {
            let chosen = d.kind == Some(kind);
            let look = Look { on: chosen, ..v.look_at(r) };
            s.boxed(r, Role::ListRow, look);
            let dot = Rect::new(r.x + 10.0, r.y + 10.0, 18.0, 18.0);
            s.boxed(dot, if chosen { Role::Chosen } else { Role::Input }, Look::REST);
            s.text(r.x + 38.0, r.y + 8.0, name, Face::Body, k.body(), Align::Left);
            for (i, line) in hint_lines.iter().enumerate() {
                s.text(r.x + 38.0, r.y + 10.0 + lb + i as f64 * ls, line.clone(), Face::Small, k.dim(), Align::Left);
            }
            s.hit(r, ReportRequest::Kind(kind));
        }
    }
    f.gap(4.0);
    let field = |s: &mut Sheet<ReportRequest>, f: &mut Flow, label: &str, text: &str, h: f64, which: Field| {
        f.para(s, v, label, Face::Small, k.dim());
        f.gap(6.0);
        if let Some(r) = f.take(h, 10.0) {
            s.boxed(r, Role::Input, Look { focus: d.focus == Some(which), ..Look::REST });
            let inner = Rect::new(r.x + 12.0, r.y + 10.0, r.w - 24.0, r.h - 20.0);
            let lines = v.measure.wrap(Face::Body, text, inner.w);
            let fit = ((inner.h + 2.0) / lb).floor().max(1.0) as usize;
            for (i, line) in lines.iter().take(fit).enumerate() {
                s.text(inner.x, inner.y + i as f64 * lb, line.clone(), Face::Body, k.body(), Align::Left);
            }
            if text.is_empty() && which == Field::Body {
                s.text(
                    inner.x,
                    inner.y,
                    "What happens, where, and the steps that make it happen again.",
                    Face::Small,
                    k.dim(),
                    Align::Left,
                );
            }
            s.hit(r, ReportRequest::Focus(which));
        }
    };
    let subject: String = d.subject.chars().take(SUBJECT_MAX).collect();
    field(s, f, "A short title", &subject, 44.0, Field::Subject);
    field(s, f, "What happens, and how to make it happen", &d.body, 140.0, Field::Body);
    if let Some(r) = f.take(ls, 6.0) {
        let count = format!("{} / {}", d.body.chars().count(), REPORT_WORDS_MAX);
        s.text(r.right(), r.y, count, Face::Small, k.dim(), Align::Right);
    }
    let sends = format!("Sent with it: your username and this game's build ({}).", report_build_text(&d.context));
    f.para(s, v, &sends, Face::Small, k.dim());
    f.gap(10.0);
    let send =
        Act::primary(if d.sending { "Sending..." } else { "Send privately" }, ReportRequest::Send).disabled(d.sending);
    foot(s, v, f, &[back, send]);
    f.gap(4.0);
    if let Some(r) = f.take(ls, 6.0) {
        s.text(r.x, r.y, "YOUR REPORTS", Face::Small, k.dim(), Align::Left);
    }
    match &d.mine {
        None => {
            let w =
                if d.mine_error { "Your reports could not be read right now." } else { "Looking for your reports..." };
            f.para(s, v, w, Face::Small, k.dim());
        }
        Some(list) if list.is_empty() => f.para(s, v, "You have not sent any.", Face::Small, k.dim()),
        Some(list) => {
            for p in list {
                if let Some(r) = f.take(16.0 + lb + ls, 0.0) {
                    s.boxed(r, Role::Rule, Look::REST);
                    s.text(r.x + 10.0, r.y + 8.0, p.subject.clone(), Face::Body, k.body(), Align::Left);
                    s.text(
                        r.x + 10.0,
                        r.y + 8.0 + lb,
                        format!("{} - {}", p.kind.word(), p.day),
                        Face::Small,
                        k.dim(),
                        Align::Left,
                    );
                    let st = my_report_state_text(p.read, p.state);
                    s.text(r.right() - 10.0, r.y + 8.0, st, Face::Small, state_ink(v, p.state), Align::Right);
                }
            }
        }
    }
}

fn state_ink(v: &View, st: ReportState) -> crate::kit::Ink {
    let k = v.kit();
    if st == ReportState::Fixed {
        k.tinted(c("#9fe8b4"))
    } else {
        k.dim()
    }
}

fn inbox(s: &mut Sheet<ReportRequest>, v: &View, f: &mut Flow, d: &InboxData) {
    let k = v.kit();
    let open_word = if d.open_count > 0 { format!("Open ({})", d.open_count) } else { "Open".into() };
    let tabs = [
        Act::new(open_word, ReportRequest::Tab(Which::Open)).on(d.which == Which::Open),
        Act::new("Closed", ReportRequest::Tab(Which::Closed)).on(d.which == Which::Closed),
    ];
    if let Some(r) = f.take(ACT_H, 10.0) {
        let mut x = r.x;
        for t in &tabs {
            let w = crate::menu::parts::act_w(v, &t.label);
            s.button(v, Rect::new(x, r.y, w, ACT_H), &t.label, Role::Tab, Look::on(t.on), t.req.clone());
            x += w + 8.0;
        }
    }
    let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
    match &d.rows {
        None => {
            let w = d.error.clone().unwrap_or_else(|| "Looking for reports...".into());
            f.para(s, v, &w, Face::Small, k.dim());
            if d.error.is_some() {
                f.gap(8.0);
                foot(s, v, f, &[Act::new("Look again", ReportRequest::LookAgain)]);
            }
        }
        Some(rows) if rows.is_empty() => {
            let w = if d.which == Which::Open { "No open reports." } else { "No closed reports yet." };
            f.para(s, v, w, Face::Small, k.dim());
        }
        Some(rows) => {
            for p in rows {
                if let Some(r) = f.take(20.0 + lb + ls, 0.0) {
                    s.boxed(r, Role::ListRow, v.look_at(r));
                    if !p.read {
                        s.fill(
                            Rect::new(r.x + 10.0, r.y + r.h / 2.0 - 4.0, 8.0, 8.0),
                            c(crate::tones::frame::BRASS_HI),
                        );
                    }
                    let ink = if p.read { k.body() } else { k.tinted(c("#fff4e0")) };
                    s.text(r.x + 30.0, r.y + 10.0, p.subject.clone(), Face::Body, ink, Align::Left);
                    let line = from_line(p.kind, p.from.as_deref(), &p.day, None);
                    s.text(r.x + 30.0, r.y + 10.0 + lb, line, Face::Small, k.dim(), Align::Left);
                    if d.which == Which::Closed {
                        s.text(
                            r.right() - 10.0,
                            r.y + 10.0,
                            report_state_text(p.state),
                            Face::Small,
                            state_ink(v, p.state),
                            Align::Right,
                        );
                    }
                    s.hit(r, ReportRequest::Open(p.id.clone()));
                }
            }
        }
    }
    f.gap(8.0);
    let mut list = vec![Act::new("Back", ReportRequest::Back)];
    if d.rows.is_some() && d.more {
        list.push(Act::new("Show older reports", ReportRequest::More));
    }
    foot(s, v, f, &list);
}

fn reading(s: &mut Sheet<ReportRequest>, v: &View, f: &mut Flow, d: &ReadingData) {
    let k = v.kit();
    let back = Act::new("Back", ReportRequest::Back);
    let Some(r) = &d.report else {
        let w = if d.failed { "This report could not be opened." } else { "Opening..." };
        f.para(s, v, w, Face::Small, k.dim());
        f.gap(10.0);
        let mut list = vec![back];
        if d.failed {
            list.push(Act::new("Try again", ReportRequest::Retry));
        }
        foot(s, v, f, &list);
        return;
    };
    f.para(s, v, &r.subject, Face::Title, k.body());
    f.gap(8.0);
    let state = report_state_text(r.state);
    f.para(s, v, &from_line(r.kind, r.from.as_deref(), &r.day, Some(state)), Face::Small, k.dim());
    f.para(s, v, &format!("Sent from {}", report_build_text(&r.context)), Face::Small, k.dim());
    f.gap(6.0);
    f.para(s, v, &r.body, Face::Body, k.tinted(c(crate::tones::plus::STONE_DIM)));
    f.gap(10.0);
    let mut list = vec![back];
    let close =
        |st: ReportState, word: &str| Act::new(word, ReportRequest::Close(d.id.clone(), st)).disabled(d.closing);
    if r.state == ReportState::Open {
        for st in [ReportState::Fixed, ReportState::WontFix, ReportState::Duplicate] {
            list.push(close(st, report_state_text(st)));
        }
    } else {
        list.push(close(ReportState::Open, "Open again"));
    }
    if let Some(row) = f.take(ACT_H, 0.0) {
        let h = acts(s, v, row.x, row.y, row.w, &list);
        f.gap(h - ACT_H);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    #[test]
    fn words_match_the_js() {
        assert_eq!(my_report_state_text(true, ReportState::Open), "Read by the developers");
        assert_eq!(my_report_state_text(false, ReportState::Open), "Sent");
        assert_eq!(my_report_state_text(false, ReportState::WontFix), "Won't fix");
        let ctx =
            ReportContext { update: Some("412".into()), build: Some("abc123".into()), app: Some("desktop".into()) };
        assert_eq!(report_build_text(&ctx), "DFO Online 412 (abc123) desktop app");
        assert_eq!(report_build_text(&ReportContext::default()), "an unknown build");
        assert_eq!(from_line(ReportKind::Bug, None, "8 Oct", None), "Bug - 8 Oct");
        assert_eq!(from_line(ReportKind::Bug, Some("Ann"), "8 Oct", Some("Fixed")), "Bug - from Ann - 8 Oct - Fixed");
    }

    #[test]
    fn a_kind_press_lands_and_a_guest_sees_only_back() {
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::EnhancedPlus, None), &m);
        let d = ComposeData {
            session: Session::In,
            kind: None,
            subject: String::new(),
            body: String::new(),
            focus: None,
            context: ReportContext::default(),
            sending: false,
            mine: Some(vec![]),
            mine_error: false,
        };
        let area = Rect::new(100.0, 50.0, 500.0, 2000.0);
        let s = sheet(&v, area, &ReportView::Compose(d.clone()), 0.0);
        let reqs: Vec<_> = s.hits().into_iter().map(|(_, q)| q).collect();
        assert!(reqs.contains(&ReportRequest::Kind(ReportKind::Bug)));
        assert!(reqs.contains(&ReportRequest::Send));
        let guest = sheet(&v, area, &ReportView::Compose(ComposeData { session: Session::Guest, ..d }), 0.0);
        assert_eq!(guest.hits().into_iter().map(|(_, q)| q).collect::<Vec<_>>(), vec![ReportRequest::Back]);
    }
}
