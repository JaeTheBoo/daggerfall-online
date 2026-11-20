//! A player's private report to the developers: its law (net/reportLaw.js), the one the account service and the
//! client both read. The form refuses what the service would; the service never trusts the form.

use std::sync::LazyLock;

use dfo_wire::relay::law::core::visible_text_str;
use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use super::re;
use crate::js::{is_safe_integer, js_slice, trim};

/// `REPORT_KINDS`: what a report is about.
pub const REPORT_KINDS: [&str; 3] = ["exploit", "bug", "security"];
/// `REPORT_STATES`: a report's state.
pub const REPORT_STATES: [&str; 4] = ["open", "fixed", "wontfix", "duplicate"];
/// `REPORT_SUBJECT_MIN` / `_MAX`: a title's bounds in code points, after cleaning.
pub const REPORT_SUBJECT_MIN: usize = 3;
pub const REPORT_SUBJECT_MAX: usize = 80;
/// `REPORT_WORDS_MIN` / `_MAX`: the words' bounds in code points, after cleaning.
pub const REPORT_WORDS_MIN: usize = 10;
pub const REPORT_WORDS_MAX: usize = 3000;
/// `REPORT_BODY_BYTES`: the send's request bound in bytes.
pub const REPORT_BODY_BYTES: usize = 24 * 1024;
/// `REPORT_SEND_MAX` reports an account may send in `REPORT_WINDOW_S` seconds.
pub const REPORT_SEND_MAX: usize = 5;
pub const REPORT_WINDOW_S: f64 = 3600.0;
/// `REPORT_OPEN_MAX`: reports one account may hold open.
pub const REPORT_OPEN_MAX: usize = 20;
/// `REPORT_MINE_MAX` / `REPORT_INBOX_MAX`: a reporter's list and a reader's inbox page.
pub const REPORT_MINE_MAX: usize = 20;
pub const REPORT_INBOX_MAX: usize = 100;
/// `REPORT_INBOX_PAGES`: the inbox pages a reader may ask for.
pub const REPORT_INBOX_PAGES: usize = 100;

static ID: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Za-z0-9_-]{16,40}$"));
static RID: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Za-z0-9_-]{8,40}$"));
static LINE_BREAK: LazyLock<Regex> = LazyLock::new(|| re("\r\n|\r|\n|\u{2028}|\u{2029}"));
static SPACES: LazyLock<Regex> = LazyLock::new(|| re(r"\s+"));
static UPDATE: LazyLock<Regex> = LazyLock::new(|| re(r"^[0-9A-Za-z.+-]{1,24}$"));
static BUILD: LazyLock<Regex> = LazyLock::new(|| re(r"^[0-9a-f]{7,40}$"));

/// `REPORT_ID_RE`: a report's id.
pub fn report_id_ok(s: &str) -> bool {
    ID.is_match(s)
}
/// `REPORT_RID_RE`: a send's own id.
pub fn report_rid_ok(s: &str) -> bool {
    RID.is_match(s)
}

/// `charsOf`: a length in code points, as the table's CHECK counts one.
pub fn chars_of(s: &str) -> usize {
    s.chars().count()
}

/// JS `trimEnd`.
fn trim_end(s: &str) -> &str {
    s.trim_end_matches(|c: char| c != '\u{85}' && c.is_whitespace() || c == '\u{feff}')
}

/// `cleanBody`: line by line through the house's text law, each line's trailing space and the blank lines at
/// either end gone.
fn clean_body(s: &str) -> String {
    let joined = LINE_BREAK
        .split(s)
        .map(|l| trim_end(&visible_text_str(&l.replace('\t', " "))).to_string())
        .collect::<Vec<_>>()
        .join("\n");
    trim(joined.trim_matches('\n')).to_string()
}

/// `cleanSubject`: one line, its whitespace collapsed.
fn clean_subject(s: &str) -> String {
    let one = LINE_BREAK.split(s).collect::<Vec<_>>().join(" ").replace('\t', " ");
    trim(&SPACES.replace_all(&visible_text_str(&one), " ")).to_string()
}

/// A report's words, cleaned and bounded.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReportWords {
    pub kind: String,
    pub subject: String,
    pub body: String,
}

/// `reportWordsOf({ kind, subject, body })`: the words cleaned and bounded, or the word for what is wrong:
/// `report-kind`, `report-subject`, `report-body`.
pub fn report_words_of(kind: &Value, subject: &Value, body: &Value) -> Result<ReportWords, &'static str> {
    let kind = kind.as_str().filter(|k| REPORT_KINDS.contains(k)).ok_or("report-kind")?;
    let s = subject.as_str().map(clean_subject).unwrap_or_default();
    if !(REPORT_SUBJECT_MIN..=REPORT_SUBJECT_MAX).contains(&chars_of(&s)) {
        return Err("report-subject");
    }
    let b = body.as_str().map(clean_body).unwrap_or_default();
    if !(REPORT_WORDS_MIN..=REPORT_WORDS_MAX).contains(&chars_of(&b)) {
        return Err("report-body");
    }
    Ok(ReportWords { kind: kind.into(), subject: s, body: b })
}

/// What rides with a report besides its words: the update, the build and where it ran.
#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct ReportContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}

/// `reportContextOf(raw)`: each field kept only in its own shape (anything else dropped, never refused), or `None`
/// when nothing is left.
pub fn report_context_of(raw: &Value) -> Option<ReportContext> {
    let o = raw.as_object()?;
    let s = |k: &str| o.get(k).and_then(Value::as_str);
    let out = ReportContext {
        update: s("update").filter(|u| UPDATE.is_match(u)).map(str::to_string),
        build: s("build").filter(|b| BUILD.is_match(b)).map(str::to_string),
        app: s("app").filter(|a| *a == "desktop" || *a == "browser").map(str::to_string),
    };
    (out != ReportContext::default()).then_some(out)
}

/// A report as a reporter's list (and, with `from`, a reader's inbox) carries it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportHead {
    pub id: String,
    pub kind: String,
    pub subject: String,
    pub sent_at: f64,
    pub read: bool,
    pub state: String,
}

/// `reportHead(p)`: a reporter's own report as their list carries it, checked on the way in, or `None`.
pub fn report_head(p: &Value) -> Option<ReportHead> {
    let o = p.as_object()?;
    let s = |k: &str| o.get(k).and_then(Value::as_str);
    let id = s("id").filter(|i| report_id_ok(i))?;
    let kind = s("kind").filter(|k| REPORT_KINDS.contains(k))?;
    let state = s("state").filter(|k| REPORT_STATES.contains(k))?;
    let subject = s("subject").filter(|t| !t.is_empty() && chars_of(t) <= REPORT_SUBJECT_MAX)?;
    let sent_at = o.get("sentAt").and_then(Value::as_f64).filter(|v| is_safe_integer(*v))?;
    Some(ReportHead {
        id: id.into(),
        kind: kind.into(),
        subject: subject.into(),
        sent_at,
        read: o.get("read") == Some(&Value::Bool(true)),
        state: state.into(),
    })
}

/// A report as a reader's inbox carries it: a head and who sent it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReportInboxHead {
    #[serde(flatten)]
    pub head: ReportHead,
    pub from: Option<String>,
}

/// `reportInboxHead(p)`.
pub fn report_inbox_head(p: &Value) -> Option<ReportInboxHead> {
    let head = report_head(p)?;
    let from = p.get("from").and_then(Value::as_str).filter(|f| !f.is_empty()).map(|f| js_slice(f, 40));
    Some(ReportInboxHead { head, from })
}

/// A whole report, opened (`/v1/report/read`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReportWhole {
    #[serde(flatten)]
    pub head: ReportInboxHead,
    pub body: String,
    pub context: Option<ReportContext>,
}

/// `reportWhole(p)`: its inbox head (read), its words and its context, or `None`.
pub fn report_whole(p: &Value) -> Option<ReportWhole> {
    let mut head = report_inbox_head(p)?;
    let body = p.get("body").and_then(Value::as_str).filter(|b| !b.is_empty() && chars_of(b) <= REPORT_WORDS_MAX)?;
    head.head.read = true;
    Some(ReportWhole { head, body: body.into(), context: report_context_of(p.get("context").unwrap_or(&Value::Null)) })
}
