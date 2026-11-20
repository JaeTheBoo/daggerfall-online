//! The approvals queue and a POI's history (`src/ui/poi/poiReviewPanel.js`).
//!
//! The store's queue, the law's report and the diff lines come through [`ReviewState`] as text; the window only lays
//! them out and hands back the approver's word.

use super::{fill, Built};
use dfo_ui::page::{PageHit, Row};

/// A revision's state as the history says it (`revStateText`).
pub fn rev_state_text(state: &str) -> String {
    match state {
        "draft" => "draft",
        "submitted" => "sent for approval",
        "approved" => "approved",
        "rejected" => "sent back",
        "withdrawn" => "taken back by its builder",
        other => other,
    }
    .to_string()
}

/// How long ago, in seconds (`src/ui/saveTile.js` `agoText`): floored, so "1 hour ago" can be reached.
pub fn ago_text(then_s: f64, now_s: f64) -> String {
    if !then_s.is_finite() || !now_s.is_finite() {
        return String::new();
    }
    let d = (now_s - then_s).floor().max(0.0) as u64;
    let unit = |n: u64, one: &str| if n == 1 { format!("1 {one} ago") } else { format!("{n} {one}s ago") };
    if d < 90 {
        return "just now".into();
    }
    if d / 60 < 60 {
        return unit(d / 60, "minute");
    }
    if d / 3600 < 24 {
        return unit(d / 3600, "hour");
    }
    unit(d / 86400, "day")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmissionKind {
    New,
    Change,
    Retire,
}

/// One submission waiting in the queue.
#[derive(Debug, Clone, PartialEq)]
pub struct Submission {
    pub id: String,
    pub rev: u32,
    pub name: String,
    pub kind: SubmissionKind,
    pub author: String,
    pub submitted_at: f64,
    pub stale: bool,
    /// The diff, each line already worded by the caller.
    pub changes: Vec<String>,
    /// `None` for a retirement (no document to check).
    pub law: Option<Law>,
    pub note: String,
    pub deciding: bool,
}

/// The law's report on a submission: its problem lines, and whether the asset checks are still out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Law {
    pub problems: Vec<String>,
    pub checking: bool,
}

/// What the eye shows of the submission being looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Showing {
    Submission,
    Live,
}

pub trait ReviewState {
    /// `None` while the store is asked.
    fn queue(&self) -> Option<&[Submission]>;
    /// More wait past the bounded queue.
    fn more(&self) -> bool;
    /// The submission being looked at in the world, `(id, rev)`, and which side shows.
    fn looking(&self) -> Option<(&str, u32, Showing)>;
    fn now(&self) -> f64;
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReviewRequest {
    Refresh,
    Close,
    Look(String, u32),
    Flip,
    EditNote(String, u32),
    Approve(String, u32),
    SendBack(String, u32),
}

/// The approvals queue's page.
pub fn review_page(s: &dyn ReviewState) -> Built<ReviewRequest> {
    type B = Built<ReviewRequest>;
    let mut b = B::new("Approvals", vec![], 0);
    b.note("Look at each one in the world, then approve it or send it back with a note.");
    b.row(
        Row::plain("", vec![]),
        None,
        vec![B::button("Refresh the list", ReviewRequest::Refresh), B::button("Close", ReviewRequest::Close)],
    );
    let Some(queue) = s.queue() else {
        b.note("Asking the store...");
        return b;
    };
    if queue.is_empty() {
        b.note("Nothing waits for approval.");
    }
    for it in queue {
        let kind = match it.kind {
            SubmissionKind::Retire => "take out of the world",
            SubmissionKind::Change => "a change",
            SubmissionKind::New => "new",
        };
        b.title(it.name.clone());
        let ago = ago_text(it.submitted_at, s.now());
        b.note(fill("{kind} · by {author} · sent {ago}", &[("kind", kind), ("author", &it.author), ("ago", &ago)]));
        if it.stale {
            b.note("Made from an older live revision. Approving it overwrites what went live since.");
        }
        b.row(Row::plain("What it changes", vec![]), None, vec![]);
        if it.changes.is_empty() {
            b.note("Nothing differs from the live one.");
        }
        for c in &it.changes {
            b.note(c.clone());
        }
        if let Some(law) = &it.law {
            b.row(Row::plain("Checks", vec![]), None, vec![]);
            if law.problems.is_empty() {
                b.note(if law.checking { "Checking its models and pictures..." } else { "Nothing wrong." });
            }
            for p in law.problems.iter().take(12) {
                b.note(p.clone());
            }
        }
        let key = (it.id.clone(), it.rev);
        let mut acts = vec![B::button("Look at it", ReviewRequest::Look(key.0.clone(), key.1))];
        if let Some((_, _, showing)) = s.looking().filter(|(id, rev, _)| *id == it.id && *rev == it.rev) {
            let (flip, chip) = match showing {
                Showing::Submission => ("Show the live one", "showing: the submission"),
                Showing::Live => ("Show the submission", "showing: the live one"),
            };
            acts.push(B::button(flip, ReviewRequest::Flip));
            acts.push(B::text(chip));
        }
        b.row(Row::plain("", vec![]), None, acts);
        let note = if it.note.is_empty() {
            "A note for the builder (needed to send it back)".to_string()
        } else {
            it.note.clone()
        };
        b.row(Row::plain(note, vec![]), Some(ReviewRequest::EditNote(key.0.clone(), key.1)), vec![]);
        let decide = if it.deciding {
            vec![B::off("Approve"), B::off("Send back")]
        } else {
            vec![
                B::button("Approve", ReviewRequest::Approve(key.0.clone(), key.1)),
                B::button("Send back", ReviewRequest::SendBack(key.0, key.1)),
            ]
        };
        b.row(Row::plain("", vec![]), None, decide);
    }
    if !queue.is_empty() && s.more() {
        b.note("More submissions are waiting. Decide on these to see the rest.");
    }
    b
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevKind {
    Doc,
    Retire,
    /// A put-back of the revision `base`.
    Rollback {
        base: u32,
    },
}

/// One revision in a POI's history.
#[derive(Debug, Clone, PartialEq)]
pub struct Revision {
    pub rev: u32,
    pub kind: RevKind,
    pub name: String,
    pub state: String,
    pub author: String,
    pub at: f64,
    pub reviewer: Option<String>,
    pub note: String,
    pub has_doc: bool,
}

pub trait HistoryState {
    fn name(&self) -> &str;
    /// `None` while the store is asked.
    fn revisions(&self) -> Option<&[Revision]>;
    fn live_rev(&self) -> Option<u32>;
    fn approver(&self) -> bool;
    /// The revision whose put-back was pressed once.
    fn putting_back(&self) -> Option<u32>;
    /// A put-back is out.
    fn rolling(&self) -> bool;
    fn now(&self) -> f64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryRequest {
    Close,
    Open(u32),
    /// First press asks, the second puts it back.
    PutBack(u32),
}

/// A POI's history page.
pub fn history_page(s: &dyn HistoryState) -> Built<HistoryRequest> {
    type B = Built<HistoryRequest>;
    let mut b = B::new(fill("History: {name}", &[("name", s.name())]), vec![], 0);
    b.row(Row::plain("", vec![]), None, vec![B::button("Close", HistoryRequest::Close)]);
    let Some(revs) = s.revisions() else {
        b.note("Asking the store...");
        return b;
    };
    for r in revs {
        let live = Some(r.rev) == s.live_rev();
        let what = match r.kind {
            RevKind::Retire => "take out of the world".to_string(),
            RevKind::Rollback { base } => fill("put revision {rev} back in the world", &[("rev", &base.to_string())]),
            RevKind::Doc => r.name.clone(),
        };
        b.title(fill("Revision {rev}: {what}", &[("rev", &r.rev.to_string()), ("what", &what)]));
        let ago = ago_text(r.at, s.now());
        b.note(fill(
            "{state} · by {author} · {ago}",
            &[("state", &rev_state_text(&r.state)), ("author", &r.author), ("ago", &ago)],
        ));
        if live {
            b.note("In the world now.");
        }
        if let Some(who) = &r.reviewer {
            b.note(if r.note.is_empty() {
                fill("Decided by {reviewer}.", &[("reviewer", who)])
            } else {
                fill("{reviewer}: {note}", &[("reviewer", who), ("note", &r.note)])
            });
        }
        let mut acts = vec![];
        if r.has_doc {
            acts.push(B::button("Open this one", HistoryRequest::Open(r.rev)));
        }
        if s.approver() && r.state == "approved" && !live && r.kind == RevKind::Doc && r.has_doc {
            let word = if s.putting_back() == Some(r.rev) { "Put it back in the world?" } else { "Put this one back" };
            acts.push(if s.rolling() { B::off(word) } else { B::button(word, HistoryRequest::PutBack(r.rev)) });
        }
        if !acts.is_empty() {
            b.row(Row::plain("", vec![]), None, acts);
        }
    }
    b
}

/// A press on either window: the close is the window's "Close".
pub fn review_hit<A: Clone>(b: &Built<A>, hit: PageHit, close: A) -> Option<A> {
    if hit == PageHit::Close {
        return Some(close);
    }
    b.act(hit)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub struct Queue(pub Vec<Submission>);

    impl ReviewState for Queue {
        fn queue(&self) -> Option<&[Submission]> {
            Some(&self.0)
        }
        fn more(&self) -> bool {
            true
        }
        fn looking(&self) -> Option<(&str, u32, Showing)> {
            Some(("w1", 2, Showing::Submission))
        }
        fn now(&self) -> f64 {
            10_000.0
        }
    }

    pub fn queue() -> Queue {
        Queue(vec![Submission {
            id: "w1".into(),
            rev: 2,
            name: "Old well".into(),
            kind: SubmissionKind::Change,
            author: "Jae".into(),
            submitted_at: 10_000.0 - 3700.0,
            stale: true,
            changes: vec!["Moved: the well's roof".into()],
            law: Some(Law { problems: vec![], checking: false }),
            note: String::new(),
            deciding: false,
        }])
    }

    #[test]
    fn words() {
        assert_eq!(rev_state_text("rejected"), "sent back");
        assert_eq!(rev_state_text("odd"), "odd");
        assert_eq!(ago_text(0.0, 89.0), "just now");
        assert_eq!(ago_text(0.0, 90.0), "1 minute ago");
        assert_eq!(ago_text(0.0, 7199.0), "1 hour ago");
        assert_eq!(ago_text(0.0, 86400.0 * 3.0), "3 days ago");
        let b = review_page(&queue());
        assert!(b.view.rows.iter().any(|r| r.label == "a change · by Jae · sent 1 hour ago"));
        assert!(b.view.rows.iter().any(|r| r.label == "Nothing wrong."));
        assert_eq!(b.view.rows.last().unwrap().label, "More submissions are waiting. Decide on these to see the rest.");
    }
}
