//! The chat's book (`src/net/chat.js` ChatLog): the tabs, each tab's lines (the newest [`CHAT_KEEP`]), the unread and
//! ping counts, the front tab and the closed panel's peek, read by the chat window as its [`ChatState`].
//!
//! The relay's lines come in through [`ChatLog::push`] (a line said on a tab) and [`ChatLog::push_all`] (a line the game
//! says on every tab). Nothing here decides an outcome: a roll's dice are the relay's, checked by the wire's own law.

use dfo_ui_social::chat::{ChatLine, ChatState, ChatTab, LineKind, CHAT_TABS};
use serde_json::Value;

/// `CHAT_KEEP`: the lines a tab keeps.
pub const CHAT_KEEP: usize = 200;
/// How far a Local line carries, scene units (`CHAT_SAY_RANGE`).
pub const CHAT_SAY_RANGE: f64 = 60.0;
/// `CHAT_FADE_MS`: a peeked line's life.
pub const CHAT_FADE_MS: f64 = 20000.0;
/// `CHAT_PEEK`: the closed panel's lines.
pub const CHAT_PEEK: usize = 5;

/// The tabs hidden until joined (`hidden`), and those whose every line peeks (`peekAll`).
const HIDDEN: [&str; 5] = ["lang", "trade", "lfg", "party", "guild"];
const PEEK_ALL: [&str; 2] = ["party", "guild"];

/// One kept line: the window's line, and what the log keeps beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    pub line: ChatLine,
    /// The local clock when it was kept (`t`), and the relay's stamp (`at`), ms.
    pub t: f64,
    pub at: f64,
    /// The speaker's verified account (`sub`), where the relay said it.
    pub sub: Option<String>,
    /// The relay's stamp on the line (`sg`), and its words as stamped (`raw`) where they differ from the drawn ones:
    /// what a report carries.
    pub sg: Option<String>,
    pub raw: Option<String>,
}

#[derive(Debug, Clone)]
struct Tab {
    tab: ChatTab,
    lines: Vec<Kept>,
    peek_all: bool,
}

/// What a line says (`_line`'s fields).
#[derive(Debug, Clone, Default)]
pub struct Said {
    pub id: String,
    pub name: String,
    pub text: String,
    pub at: Option<f64>,
    pub mine: bool,
    pub system: bool,
    pub red: bool,
    pub dm: bool,
    pub me: bool,
    pub sub: Option<String>,
    /// The relay's stamp (`sg`) and the words it stamped (`raw`).
    pub sg: Option<String>,
    pub raw: Option<String>,
    /// The relay's roll (`{n, m, k, dice, total}`); a roll that breaks the dice's law keeps no line.
    pub roll: Option<Value>,
}

impl Said {
    /// A relay chat line (the session's [`crate::relay::Event::Chat`] record).
    pub fn of_relay(line: &Value) -> Said {
        let s = |k: &str| line.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Said {
            id: s("id"),
            name: s("name"),
            text: s("text"),
            at: line.get("at").and_then(Value::as_f64),
            mine: line.get("mine") == Some(&Value::Bool(true)),
            me: line.get("me") == Some(&Value::Bool(true)),
            sub: line.get("sub").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string),
            sg: line.get("sg").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string),
            raw: line.get("raw").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string),
            ..Said::default()
        }
    }
}

/// The chat's book.
#[derive(Debug, Clone)]
pub struct ChatLog {
    tabs: Vec<Tab>,
    /// My name, which a ping names (`self`).
    pub me: String,
    pub active: Option<String>,
    pub open: bool,
    /// Bumps on every change the panel would show.
    pub version: u64,
    keep: usize,
    seq: u64,
    /// The local time zone's offset east of UTC, minutes, which a line's clock reads in.
    pub tz_minutes: i64,
    /// The accounts the player blocked (`hears`): their lines are not kept.
    pub blocked: std::collections::HashSet<String>,
    /// The player's staff seat, which a line's menu reads (src/scenes/chatSafetyHost.js `glyphs`, `follow`, `teleport`).
    pub safety: crate::chat_safety::SafetySeat,
    now: f64,
}

impl Default for ChatLog {
    fn default() -> Self {
        Self::new(CHAT_KEEP)
    }
}

/// `isOocText`.
pub fn is_ooc_text(text: &str) -> bool {
    crate::hud_events::is_ooc_text(text)
}

/// `isRpText`: an asterisk at each end, and just inside the last something that is neither one nor a space.
pub fn is_rp_text(text: &str) -> bool {
    let t = text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let Some(inner) = t.strip_prefix('*').and_then(|r| r.strip_suffix('*')) else { return false };
    inner.chars().last().is_some_and(|c| c != '*' && !c.is_whitespace())
}

/// `mentions(text, name)`: `@name` as a word of its own, case folded.
pub fn mentions(text: &str, name: &str) -> bool {
    let n = name.trim();
    if n.encode_utf16().count() < 2 {
        return false;
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let (hay, needle) = (text.to_lowercase(), format!("@{}", n.to_lowercase()));
    let mut from = 0;
    while let Some(i) = hay[from..].find(&needle) {
        let at = from + i;
        let before = hay[..at].chars().last();
        let after = hay[at + needle.len()..].chars().next();
        if !before.is_some_and(word) && !after.is_some_and(word) {
            return true;
        }
        from = at + needle.len().max(1);
    }
    false
}

/// `rollText(r)`.
fn roll_text(r: &Value) -> String {
    let f = |k: &str| r.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let (n, m, k, total) = (f("n"), f("m"), f("k"), f("total"));
    // a valid roll's numbers are integers, which JSON writes as JS does
    let num = |x: f64| crate::js::stringify(&crate::js::num(x));
    let spec = format!(
        "{}d{}{}",
        num(n),
        num(m),
        if k > 0.0 {
            format!("+{}", num(k))
        } else if k < 0.0 {
            num(k)
        } else {
            String::new()
        }
    );
    let dice: Vec<String> =
        r.get("dice").and_then(Value::as_array).into_iter().flatten().map(|d| num(d.as_f64().unwrap_or(0.0))).collect();
    let md = if k > 0.0 {
        format!(" +{}", num(k))
    } else if k < 0.0 {
        format!(" {}", num(k))
    } else {
        String::new()
    };
    if n == 1.0 && k == 0.0 {
        format!("rolls {spec}: {}", num(total))
    } else {
        format!("rolls {spec}: {}{md} = {}", dice.join(" + "), num(total))
    }
}

/// `clockOf(at)`: `HH:MM` at the local clock.
pub fn clock_of(at: f64, tz_minutes: i64) -> String {
    if !at.is_finite() {
        return "NaN:NaN".into();
    }
    let mins = ((at / 60000.0).floor() as i64).saturating_add(tz_minutes).rem_euclid(1440);
    format!("{:02}:{:02}", mins / 60, mins % 60)
}

impl ChatLog {
    /// The log with the game's tabs, each keeping `keep` lines.
    pub fn new(keep: usize) -> Self {
        let tabs: Vec<Tab> = CHAT_TABS
            .iter()
            .map(|(id, label, hint)| Tab {
                tab: ChatTab {
                    id: (*id).into(),
                    label: (*label).into(),
                    hint: (*hint).into(),
                    shown: !HIDDEN.contains(id),
                    ..ChatTab::default()
                },
                lines: Vec::new(),
                peek_all: PEEK_ALL.contains(id),
            })
            .collect();
        let active = tabs.iter().find(|t| t.tab.shown).map(|t| t.tab.id.clone());
        ChatLog {
            tabs,
            me: String::new(),
            active,
            open: false,
            version: 0,
            keep: keep.max(1),
            seq: 0,
            tz_minutes: 0,
            blocked: Default::default(),
            safety: Default::default(),
            now: 0.0,
        }
    }

    /// The local clock, ms (`_now`): call before a push or a peek.
    pub fn set_now(&mut self, now: f64) {
        self.now = now;
    }

    fn tab_mut(&mut self, id: &str) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.tab.id == id)
    }

    /// `addTab(row)`: a tab its host adds after the bar's own rows (the Staff tab), once. `hidden`: off the bar until
    /// set shown; `peek_all`: every line it keeps peeks. Whether it was added.
    pub fn add_tab(&mut self, id: &str, label: &str, hint: &str, hidden: bool, peek_all: bool) -> bool {
        if self.tab_mut(id).is_some() {
            return false;
        }
        let tab =
            ChatTab { id: id.into(), label: label.into(), hint: hint.into(), shown: !hidden, ..ChatTab::default() };
        self.tabs.push(Tab { tab, lines: Vec::new(), peek_all });
        self.version += 1;
        true
    }

    /// `_line`: the record, or None for nothing to say.
    fn line(&mut self, s: &Said, tab: &str) -> Option<Kept> {
        let rolled = match &s.roll {
            Some(r) if dfo_wire::relay::law::peers::valid_roll(r) == Value::Bool(true) => Some(r),
            Some(_) => return None,
            None => None,
        };
        let text = rolled.map_or_else(|| s.text.clone(), roll_text);
        if text.is_empty() {
            return None;
        }
        let sys = s.system || s.red || s.dm;
        let kind = if rolled.is_some() {
            LineKind::Roll
        } else if sys {
            LineKind::Say
        } else if s.me {
            LineKind::Me
        } else if is_ooc_text(&text) {
            LineKind::Ooc
        } else if is_rp_text(&text) {
            LineKind::Rp
        } else {
            LineKind::Say
        };
        self.seq += 1;
        let at = s.at.filter(|a| a.is_finite()).unwrap_or(self.now);
        // the stamp is kept only beside a spoken line's account, and its words only where they differ
        let said = !sys && s.sub.is_some();
        let sg = s.sg.clone().filter(|_| said);
        let raw = s.raw.clone().filter(|r| sg.is_some() && *r != text);
        Some(Kept {
            line: ChatLine {
                seq: self.seq,
                tab: tab.to_string(),
                time: clock_of(at, self.tz_minutes),
                id: s.id.clone(),
                name: s.name.clone(),
                text,
                mine: s.mine,
                system: sys,
                red: s.red,
                dm: s.dm,
                kind,
                ping: false,
            },
            t: self.now,
            at,
            sub: if sys { None } else { s.sub.clone() },
            sg,
            raw,
        })
    }

    fn keep_on(keep: usize, tab: &mut Tab, k: Kept) {
        tab.lines.push(k);
        if tab.lines.len() > keep {
            let over = tab.lines.len() - keep;
            tab.lines.drain(..over);
        }
    }

    /// `push(tabId, fields, {quiet})`: a line said on a tab; the kept line, or None.
    pub fn push(&mut self, tab_id: &str, s: &Said, quiet: bool) -> Option<ChatLine> {
        self.tab_mut(tab_id)?;
        if !s.mine && s.sub.as_ref().is_some_and(|sub| self.blocked.contains(sub)) {
            return None;
        }
        let mut k = self.line(s, tab_id)?;
        let front = self.open && self.active.as_deref() == Some(tab_id);
        let ping = !k.line.mine && !k.line.system && mentions(&k.line.text, &self.me);
        k.line.ping = ping;
        let (keep, out) = (self.keep, k.line.clone());
        let tab = self.tab_mut(tab_id)?;
        Self::keep_on(keep, tab, k);
        if !quiet && !front {
            tab.tab.unread += 1;
        }
        if ping && !front {
            tab.tab.pings += 1;
        }
        self.version += 1;
        Some(out)
    }

    /// `pushAll(fields)`: a line the game says, kept on every tab and unread on the front one.
    pub fn push_all(&mut self, s: &Said) -> Option<ChatLine> {
        let said = Said { system: true, ..s.clone() };
        let k = self.line(&said, "")?;
        let keep = self.keep;
        for t in &mut self.tabs {
            let mut k = k.clone();
            k.line.tab = String::new();
            Self::keep_on(keep, t, k);
        }
        let open = self.open;
        if let Some(a) = self.active.clone().and_then(|a| self.tab_mut(&a)) {
            if !open {
                a.tab.unread += 1;
            }
        }
        self.version += 1;
        Some(k.line)
    }

    /// `setShown(id, shown)`.
    pub fn set_shown(&mut self, id: &str, shown: bool) -> bool {
        let Some(t) = self.tab_mut(id) else { return false };
        if t.tab.shown == shown {
            return false;
        }
        t.tab.shown = shown;
        if !shown {
            t.tab.unread = 0;
            t.tab.pings = 0;
            if self.active.as_deref() == Some(id) {
                self.active = self.tabs.iter().find(|t| t.tab.shown).map(|t| t.tab.id.clone());
                if let (true, Some(a)) = (self.open, self.active.clone()) {
                    self.mark_read(&a);
                }
            }
        }
        self.version += 1;
        true
    }

    /// `setRoom(id, room, place)`'s place: the Region tab's region name.
    pub fn set_place(&mut self, id: &str, place: Option<String>) {
        if let Some(t) = self.tab_mut(id) {
            if t.tab.place != place {
                t.tab.place = place;
                self.version += 1;
            }
        }
    }

    /// `select(id)`.
    pub fn select(&mut self, id: &str) -> bool {
        let shown = self.tabs.iter().any(|t| t.tab.id == id && t.tab.shown);
        if !shown || self.active.as_deref() == Some(id) {
            return false;
        }
        self.active = Some(id.to_string());
        if self.open {
            self.mark_read(id);
        }
        self.version += 1;
        true
    }

    /// `setOpen(open)`.
    pub fn set_open(&mut self, open: bool) {
        if open == self.open {
            return;
        }
        self.open = open;
        if let (true, Some(a)) = (open, self.active.clone()) {
            self.mark_read(&a);
        }
        self.version += 1;
    }

    /// `markRead(id)`.
    pub fn mark_read(&mut self, id: &str) {
        if let Some(t) = self.tab_mut(id) {
            if t.tab.unread > 0 || t.tab.pings > 0 {
                t.tab.unread = 0;
                t.tab.pings = 0;
                self.version += 1;
            }
        }
    }

    /// `unreadTotal()`.
    pub fn unread_total(&self) -> u32 {
        self.tabs.iter().filter(|t| t.tab.shown).map(|t| t.tab.unread).sum()
    }

    /// `forgetSpeaker(sub)`: a blocked account's lines, off every tab (my own stay).
    pub fn forget_speaker(&mut self, sub: &str) -> usize {
        if sub.is_empty() {
            return 0;
        }
        let mut gone = 0;
        for t in &mut self.tabs {
            let before = t.lines.len();
            t.lines.retain(|k| k.sub.as_deref() != Some(sub) || k.line.mine);
            gone += before - t.lines.len();
        }
        if gone > 0 {
            self.version += 1;
        }
        gone
    }

    /// `reportLines(sub, {seq, max, before})`: what a report of `sub` carries - their stamped lines on any tab, each with
    /// up to `before` stamped lines ahead of it for context, none heard more than REPORT_PICK_AGE_MS ago by the log's
    /// clock, at most `max` (their own newest first past the bound), in the log's order. `seq` narrows it to one line.
    // `!(age > max)` keeps the JS's reading of a clock that is no number: fresh
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn report_lines(&self, sub: &str, seq: Option<u64>, max: usize, before: usize) -> Vec<Value> {
        let fresh = |k: &Kept| !(self.now - k.t > crate::chat_safety::REPORT_PICK_AGE_MS);
        let mut picked: std::collections::BTreeMap<u64, &Kept> = std::collections::BTreeMap::new();
        for t in &self.tabs {
            for (i, l) in t.lines.iter().enumerate() {
                if l.sub.as_deref() != Some(sub) || l.sg.is_none() || seq.is_some_and(|q| l.line.seq != q) || !fresh(l)
                {
                    continue;
                }
                for k in &t.lines[i.saturating_sub(before)..=i] {
                    if k.sg.is_some() && k.sub.is_some() && fresh(k) {
                        picked.entry(k.line.seq).or_insert(k);
                    }
                }
            }
        }
        let out: Vec<&Kept> = picked.into_values().collect();
        let own: Vec<u64> = out.iter().filter(|k| k.sub.as_deref() == Some(sub)).map(|k| k.line.seq).collect();
        let mut keep: std::collections::HashSet<u64> = own[own.len().saturating_sub(max)..].iter().copied().collect();
        for k in out.iter().rev() {
            if keep.len() >= max {
                break;
            }
            keep.insert(k.line.seq);
        }
        out.iter()
            .filter(|k| keep.contains(&k.line.seq))
            .map(|k| {
                serde_json::json!({
                    "tab": k.line.tab, "sub": k.sub, "name": k.line.name, "at": crate::js::num(k.at),
                    "text": k.raw.as_ref().unwrap_or(&k.line.text), "sg": k.sg,
                })
            })
            .collect()
    }

    /// Whether any tab holds a stamped line of `sub`, stale or not: a report with nothing to carry is then the
    /// service's `report-stale`, else `report-no-line` (src/scenes/chatSafetyHost.js report's `heard`).
    pub fn heard_stamped(&self, sub: &str) -> bool {
        self.tabs.iter().any(|t| t.lines.iter().any(|l| l.sub.as_deref() == Some(sub) && l.sg.is_some()))
    }

    /// `peek({count, fade})`: the closed panel's lines and their fade, at the log's clock.
    pub fn peek_at(&self, count: usize, fade: f64) -> Vec<(ChatLine, f64)> {
        let mut heard: Vec<&Kept> = Vec::new();
        for t in self.tabs.iter().filter(|t| t.tab.shown) {
            let from = t.lines.len().saturating_sub(count);
            let front = self.active.as_deref() == Some(t.tab.id.as_str());
            for k in &t.lines[from..] {
                if (front || t.peek_all || k.line.ping) && !heard.iter().any(|h| h.line.seq == k.line.seq) {
                    heard.push(k);
                }
            }
        }
        heard.sort_by_key(|k| k.line.seq);
        let from = heard.len().saturating_sub(count);
        heard[from..]
            .iter()
            .filter_map(|k| {
                let age = self.now - k.t;
                if age >= fade {
                    return None;
                }
                let hold = fade * 0.75;
                let alpha = if age < hold { 1.0 } else { (1.0 - (age - hold) / (fade - hold)).max(0.0) };
                Some((k.line.clone(), alpha))
            })
            .collect()
    }

    /// A tab's kept lines with what the log keeps beside them.
    pub fn kept(&self, tab: &str) -> &[Kept] {
        self.tabs.iter().find(|t| t.tab.id == tab).map_or(&[], |t| &t.lines)
    }
}

impl ChatState for ChatLog {
    fn tabs(&self) -> Vec<ChatTab> {
        self.tabs.iter().map(|t| t.tab.clone()).collect()
    }

    fn active(&self) -> String {
        self.active.clone().unwrap_or_default()
    }

    fn lines(&self, tab: &str) -> Vec<ChatLine> {
        self.kept(tab).iter().map(|k| k.line.clone()).collect()
    }

    fn peek(&self) -> Vec<(ChatLine, f64)> {
        self.peek_at(CHAT_PEEK, CHAT_FADE_MS)
    }

    fn line_actions(&self, line: &ChatLine) -> Vec<dfo_ui_social::chat::LineAct> {
        let sub = self.kept(&line.tab).iter().find(|k| k.line.seq == line.seq).and_then(|k| k.sub.clone());
        crate::chat_safety::line_actions(&self.safety, line, sub.as_deref(), &self.blocked)
    }
}

/// `inEarshot`: the speaker's feet within `range` of the listener's on the ground plane (x and z).
pub fn in_earshot(listener: Option<[f64; 3]>, speaker: Option<[f64; 3]>, range: f64) -> bool {
    let (Some(l), Some(s)) = (listener, speaker) else { return false };
    let (dx, dz) = (s[0] - l[0], s[2] - l[2]);
    dx.is_finite() && dz.is_finite() && dx * dx + dz * dz <= range * range
}

/// `localLineHeard`: a line on the presence room is heard when it is mine, or its speaker is one of the bodies the
/// host can place (`near`: each peer's id and feet) within earshot of `here`. A speaker nobody can place is not near.
pub fn local_line_heard(line: &Value, near: &[(String, [f64; 3])], here: Option<[f64; 3]>, range: f64) -> bool {
    // `line?.mine`, truthy as the JS reads it
    if line.get("mine").is_some_and(crate::js::truthy) {
        return true;
    }
    let id = line.get("id");
    let who = near.iter().find(|(p, _)| id.and_then(Value::as_str) == Some(p.as_str()));
    who.is_some_and(|(_, feet)| in_earshot(here, Some(*feet), range))
}
