//! Ports `src/ui/enhanced/enhancedPost.js`: the envelope beside the hourglass on the pause face (its count while
//! anything waits) and the Mailbox window it opens - the list, a piece opened with its item to claim or its gift, Claim
//! all, Throw away - and the private report's doors, whose panes (`enhanced_report`) the window shows in place of the
//! post.
//!
//! Departures: the box (`src/net/serverPost.js`) is the app's and comes in as data; `postDayText` reads the browser's
//! clock, so each piece carries its day already said. The window stands at its largest height (the JS sizes it to its
//! rows, up to the same cap) and scrolls by `scroll`. A receipt's ware tag is drawn as its name (`shopWareTag` is the
//! shop's).

use crate::kit::{Look, Rect, Role};
use crate::menu::enhanced_report::{self, ReportRequest, ReportView};
use crate::menu::parts::{act_w, acts, press, px_window, stage_veil, Act, Flow, ACT_H};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// `POST_TICK_MS`.
pub const POST_TICK_MS: u64 = 500;

/// `postRefusalText`: the window's own words, else the account's (`REFUSALS`), else the fallback.
pub fn post_refusal_text(w: Option<&str>) -> &'static str {
    match w {
        Some("signed-out") => "Sign in to an account to receive post.",
        Some("busy") => "A claim is already under way.",
        Some("post-needs-account") => {
            "The mailbox needs a username and a password. Give this account one and the developers can send you post."
        }
        _ => "The mailbox could not do that right now. Try again in a moment.",
    }
}

/// `postRarity`: a rung's word, or `None` for anything the sheet could read as more.
pub fn post_rarity(r: Option<&str>) -> Option<&str> {
    r.filter(|r| (1..=16).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_lowercase()))
}

/// The badge's text and the mark's label (`setPostCount`).
pub fn post_count_text(count: i64) -> (String, String) {
    let n = count.max(0);
    let badge = match n {
        0 => String::new(),
        n if n > 99 => "99+".into(),
        n => n.to_string(),
    };
    let label = if n > 0 { format!("Mailbox: {n} waiting") } else { "Mailbox".into() };
    (badge, label)
}

/// An item a piece carries.
#[derive(Debug, Clone, PartialEq)]
pub struct PostItem {
    pub name: String,
    pub rarity: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PostPiece {
    pub id: String,
    pub subject: String,
    pub from: String,
    pub day: String,
    pub read: bool,
    pub claimed: bool,
    pub item: Option<PostItem>,
    /// A receipt's ware, by name.
    pub ware: Option<String>,
    /// A letter's gift, each part in words (`postGiftWords`).
    pub gift: Vec<String>,
}

/// The box's read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostBoxState {
    Unknown,
    SignedOut,
    Guest,
    Error,
    Ready,
}

/// A piece opened: its body once read, or that it could not be.
#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    pub id: String,
    pub body: Option<String>,
    pub failed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PostData {
    pub state: PostBoxState,
    pub post: Vec<PostPiece>,
    pub busy: bool,
    pub claiming_all: bool,
    pub opened: Option<Opened>,
    /// The line said under the head, and whether it is good news.
    pub said: Option<(String, bool)>,
    /// The report doors: `None` where the box has no desk; `Some(None)` for a player, `Some(Some(n))` for a reader.
    pub reports: Option<Option<u32>>,
    /// A report pane in place of the post.
    pub report: Option<ReportView>,
    pub scroll: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PostRequest {
    /// The envelope on the pause face.
    OpenWindow,
    Close,
    Open(String),
    Back,
    Claim(String),
    ClaimAll,
    Throw(String),
    Retry,
    ReportDoor,
    InboxDoor,
    Report(ReportRequest),
}

/// `postMark`: the envelope and its count (`.px-postmark`, 44px; the envelope 30x24; the badge 18px).
pub fn mark(v: &View, r: Rect, count: i64, open: bool) -> Sheet<PostRequest> {
    let mut s = Sheet::new();
    let look = Look { on: open, ..v.look_at(r) };
    let env = r.centre(30.0, 24.0).shift(0.0, if look.hover { -2.0 } else { 0.0 });
    s.fill(env.shift(2.0, 2.0), c("rgba(0,0,0,0.8)"));
    s.fill(env, c(crate::tones::frame::BRASS));
    s.fill(env.inset(3.0), c(crate::tones::tokens::ACT_WORD));
    // the flap: a stepped V of brass
    for i in 0..4 {
        let fi = i as f64;
        s.fill(Rect::new(env.x + 3.0 + fi * 3.0, env.y + 3.0 + fi * 3.0, 3.0, 3.0), c(crate::tones::frame::BRASS));
        s.fill(
            Rect::new(env.right() - 6.0 - fi * 3.0, env.y + 3.0 + fi * 3.0, 3.0, 3.0),
            c(crate::tones::frame::BRASS),
        );
    }
    let (badge, _) = post_count_text(count);
    if !badge.is_empty() {
        let w = (v.measure.width(Face::Small, &badge) + 10.0).max(18.0);
        let b = Rect::new(r.right() + 4.0 - w, r.y + 2.0, w, 18.0);
        s.fill(b.grow(2.0), c("#0a0c11"));
        s.fill(b, c("#b8322b"));
        s.label(v, b, &badge, Face::Small, v.kit().tinted(c("#fff4e0")));
    }
    s.hit(r, PostRequest::OpenWindow);
    s
}

/// `postWindow`.
pub fn sheet(v: &View, d: &PostData) -> Sheet<PostRequest> {
    let mut s = Sheet::new();
    stage_veil(&mut s, v);
    let win = px_window(v.screen(), 560.0, (v.h * 0.86).min(680.0));
    s.boxed(win, Role::Window, Look::REST);
    let body =
        if v.w <= 560.0 { win.inset(16.0) } else { Rect::new(win.x + 24.0, win.y + 20.0, win.w - 48.0, win.h - 42.0) };
    let k = v.kit();
    let title = match &d.report {
        Some(r) => enhanced_report::title(r),
        None => "Mailbox",
    };
    let (head, rest) = body.cut_top(ACT_H);
    s.text(
        head.x,
        head.y + (ACT_H - v.measure.line_h(Face::Title)) / 2.0,
        title.to_uppercase(),
        Face::Title,
        k.body(),
        Align::Left,
    );
    let close = Act::new("Close", PostRequest::Close);
    let cw = act_w(v, &close.label);
    press(&mut s, v, Rect::new(head.right() - cw, head.y, cw, ACT_H), &close);
    let ls = v.measure.line_h(Face::Small);
    let (say, rest) = rest.cut_top(ls.max(16.0) + 10.0);
    if let Some((line, ok)) = &d.said {
        let ink = k.tinted(c(if *ok { "#9fe8b4" } else { "#e8a49c" }));
        s.text(say.x, say.y + 6.0, line.clone(), Face::Small, ink, Align::Left);
    }
    if let Some(view) = &d.report {
        s.extend(enhanced_report::sheet(v, rest, view, d.scroll).map(PostRequest::Report));
        return s;
    }
    let mut f = Flow::new(rest, d.scroll);
    match &d.opened {
        Some(o) => piece(&mut s, v, &mut f, d, o),
        None => list(&mut s, v, &mut f, d),
    }
    s
}

fn empty(s: &mut Sheet<PostRequest>, v: &View, f: &mut Flow, text: &str) {
    f.para(s, v, text, Face::Small, v.kit().dim());
}

fn list(s: &mut Sheet<PostRequest>, v: &View, f: &mut Flow, d: &PostData) {
    let k = v.kit();
    match d.state {
        PostBoxState::Unknown => return empty(s, v, f, "Looking in your mailbox..."),
        PostBoxState::SignedOut => return empty(s, v, f, post_refusal_text(Some("signed-out"))),
        PostBoxState::Guest => return empty(s, v, f, post_refusal_text(Some("post-needs-account"))),
        PostBoxState::Error if d.post.is_empty() => {
            empty(s, v, f, "The mailbox could not be read right now.");
            f.gap(8.0);
            if let Some(r) = f.take(ACT_H, 0.0) {
                acts(s, v, r.x, r.y, r.w, &[Act::new("Try again", PostRequest::Retry)]);
            }
            return;
        }
        _ => {}
    }
    if d.post.is_empty() {
        empty(s, v, f, "Your mailbox is empty.");
    } else {
        let waiting = d.post.iter().filter(|p| p.item.is_some() && !p.claimed).count();
        if waiting >= 2 {
            let word = if d.claiming_all { "Claiming...".to_string() } else { format!("Claim all ({waiting})") };
            if let Some(r) = f.take(ACT_H, 8.0) {
                let a = Act::primary(word, PostRequest::ClaimAll).disabled(d.busy || d.claiming_all);
                let w = act_w(v, &a.label);
                press(s, v, Rect::new(r.right() - w, r.y, w, ACT_H), &a);
            }
        }
        let (lb, ls) = (v.measure.line_h(Face::Body), v.measure.line_h(Face::Small));
        for p in &d.post {
            if let Some(r) = f.take(20.0 + lb + ls, 0.0) {
                s.boxed(r, Role::ListRow, v.look_at(r));
                let gift = p.item.is_some() && !p.claimed;
                if !p.read || gift {
                    s.fill(Rect::new(r.x + 10.0, r.y + r.h / 2.0 - 4.0, 8.0, 8.0), c(crate::tones::frame::BRASS_HI));
                }
                let ink = if p.read { k.body() } else { k.tinted(c("#fff4e0")) };
                s.text(r.x + 30.0, r.y + 10.0, p.subject.clone(), Face::Body, ink, Align::Left);
                s.text(
                    r.x + 30.0,
                    r.y + 10.0 + lb,
                    format!("{} - {}", p.from, p.day),
                    Face::Small,
                    k.dim(),
                    Align::Left,
                );
                let chip = if let Some(it) = &p.item {
                    Some((it.name.clone(), if p.claimed { "Claimed" } else { "Waiting" }))
                } else if let Some(w) = &p.ware {
                    Some((w.clone(), "On your account"))
                } else if !p.gift.is_empty() {
                    Some((p.gift.join(", "), "On your account"))
                } else {
                    None
                };
                if let Some((name, state)) = chip {
                    s.text(r.right() - 10.0, r.y + 10.0, name, Face::Small, k.body(), Align::Right);
                    s.text(r.right() - 10.0, r.y + 10.0 + ls, state, Face::Small, k.dim(), Align::Right);
                }
                s.hit(r, PostRequest::Open(p.id.clone()));
            }
        }
    }
    if let Some(reader) = d.reports {
        if d.state != PostBoxState::Unknown && d.state != PostBoxState::SignedOut {
            f.gap(12.0);
            let mut doors = vec![Act::new("Report a bug or exploit", PostRequest::ReportDoor)];
            if let Some(n) = reader {
                let w = if n > 0 { format!("Private reports ({n} new)") } else { "Private reports".into() };
                doors.push(Act::new(w, PostRequest::InboxDoor));
            }
            if let Some(r) = f.take(ACT_H, 0.0) {
                let h = acts(s, v, r.x, r.y, r.w, &doors);
                f.gap(h - ACT_H);
            }
        }
    }
}

fn piece(s: &mut Sheet<PostRequest>, v: &View, f: &mut Flow, d: &PostData, o: &Opened) {
    let k = v.kit();
    let Some(head) = d.post.iter().find(|p| p.id == o.id) else {
        return list(s, v, f, d);
    };
    f.gap(6.0);
    f.para(s, v, &head.subject, Face::Title, k.body());
    f.para(s, v, &format!("From {} - {}", head.from, head.day), Face::Small, k.dim());
    f.gap(8.0);
    if o.failed {
        f.para(s, v, "This message could not be opened.", Face::Body, k.dim());
        if let Some(r) = f.take(ACT_H, 8.0) {
            acts(s, v, r.x, r.y, r.w, &[Act::new("Try again", PostRequest::Retry)]);
        }
    } else {
        let body = o.body.as_deref().unwrap_or("Opening...");
        f.para(s, v, body, Face::Body, k.tinted(c(crate::tones::plus::STONE_DIM)));
        f.gap(8.0);
    }
    let card =
        |s: &mut Sheet<PostRequest>, f: &mut Flow, name: &str, state: Option<&str>, claim: Option<Act<PostRequest>>| {
            if let Some(r) = f.take(ACT_H + 24.0, 8.0) {
                s.boxed(r, Role::Panel, Look::REST);
                let cy = r.y + (r.h - v.measure.line_h(Face::Body)) / 2.0;
                s.text(r.x + 14.0, cy, name.to_string(), Face::Body, k.body(), Align::Left);
                if let Some(st) = state {
                    let sy = r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0;
                    s.text(r.right() - 14.0, sy, st.to_string(), Face::Small, k.dim(), Align::Right);
                }
                if let Some(a) = claim {
                    let w = act_w(v, &a.label);
                    press(s, v, Rect::new(r.right() - 14.0 - w, r.y + 12.0, w, ACT_H), &a);
                }
            }
        };
    if let Some(it) = &head.item {
        if head.claimed {
            card(s, f, &it.name, Some("Claimed."), None);
        } else {
            let a = Act::primary(if d.busy { "Claiming..." } else { "Claim" }, PostRequest::Claim(head.id.clone()))
                .disabled(d.busy || d.claiming_all);
            card(s, f, &it.name, None, Some(a));
        }
    } else if let Some(w) = &head.ware {
        card(s, f, w, Some("Wear it from your profile."), None);
    } else {
        for g in &head.gift {
            card(s, f, g, Some("On your account"), None);
        }
    }
    let mut foot = vec![Act::new("Back", PostRequest::Back)];
    if head.item.is_none() || head.claimed {
        foot.push(Act::warn("Throw away", PostRequest::Throw(head.id.clone())));
    }
    if let Some(r) = f.take(ACT_H, 0.0) {
        acts(s, v, r.x, r.y, r.w, &foot);
    }
}

/// Escape: a report pane goes back, else the window closes (src/ui/enhanced/enhancedMenu.js onKey answers the window first).
pub fn key(d: &PostData, escape: bool) -> Option<PostRequest> {
    escape.then(|| if d.report.is_some() || d.opened.is_some() { PostRequest::Back } else { PostRequest::Close })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    fn sample() -> PostData {
        let piece = |id: &str, item: bool| PostPiece {
            id: id.into(),
            subject: format!("Spoils {id}"),
            from: "The Spire".into(),
            day: "8 Oct".into(),
            read: false,
            claimed: false,
            item: item.then(|| PostItem { name: "Ebony Dagger".into(), rarity: Some("rare".into()) }),
            ware: None,
            gift: vec![],
        };
        PostData {
            state: PostBoxState::Ready,
            post: vec![piece("a", true), piece("b", true), piece("c", false)],
            busy: false,
            claiming_all: false,
            opened: None,
            said: None,
            reports: Some(Some(2)),
            report: None,
            scroll: 0.0,
        }
    }

    #[test]
    fn helpers_match_the_js() {
        assert_eq!(post_count_text(0), (String::new(), "Mailbox".into()));
        assert_eq!(post_count_text(120).0, "99+");
        assert_eq!(post_count_text(3).1, "Mailbox: 3 waiting");
        assert_eq!(post_rarity(Some("legendary")), Some("legendary"));
        assert_eq!(post_rarity(Some("Rare")), None);
        assert_eq!(post_refusal_text(Some("nope")), "The mailbox could not do that right now. Try again in a moment.");
    }

    #[test]
    fn list_presses_and_a_busy_claim_has_no_hit() {
        let m = MonoMeasure { glyph: 6.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let s = sheet(&v, &sample());
            let reqs: Vec<_> = s
                .hits()
                .into_iter()
                .map(|(r, q)| {
                    assert!(r.x >= 0.0 && r.right() <= w && r.bottom() <= h, "{r:?}");
                    q
                })
                .collect();
            assert!(reqs.contains(&PostRequest::ClaimAll));
            assert!(reqs.contains(&PostRequest::Open("b".into())));
        }
        let m = MonoMeasure { glyph: 6.0 };
        let v = View::new(960.0, 600.0, Dress::new(Skin::Enhanced, None), &m);
        let mut d = sample();
        d.busy = true;
        d.opened = Some(Opened { id: "a".into(), body: Some("Yours.".into()), failed: false });
        let s = sheet(&v, &d);
        let reqs: Vec<_> = s.hits().into_iter().map(|(_, q)| q).collect();
        assert!(!reqs.contains(&PostRequest::Claim("a".into())));
        assert!(reqs.contains(&PostRequest::Back));
    }
}
