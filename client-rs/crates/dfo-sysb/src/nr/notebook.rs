//! The player's notebook (src/systems/notebook.js, DFU PlayerNotebook): notes, the 50-message ring, the finished
//! quests' archive, the hidden quests and the save's line lists. What the host's clock and map say (a header's
//! date and place) is handed in as [`NoteDeps`]; a restored header is drawn again by the caller's `render`.

use crate::js::{from_units, units};
use serde_json::{json, Map, Value};

/// `MAX_LINE_LENGTH` (PlayerNotebook.MaxLineLenth).
pub const MAX_LINE_LENGTH: usize = 70;
/// The message ring's size.
pub const MAX_MESSAGE_COUNT: usize = 50;
/// The page line caps the split laws lean on.
pub const MAX_LINES_QUESTS: usize = 20;
pub const MAX_LINES_SMALL: usize = 28;
const PREFIX_DATE_HEADER: &str = "D:";
const PREFIX_QUESTION: &str = "Q:";
const PREFIX_ANSWER: &str = "A:";

/// One token of an entry: its formatting (`text`, `highlight`, `question`, `answer`, `nothing`, `newline`,
/// `center`) and text; a header carries its render data and a filed outcome.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Token {
    pub formatting: String,
    pub text: String,
    pub render: Option<Value>,
    pub outcome: Option<String>,
}

impl Token {
    /// A token of `formatting` and `text`.
    pub fn new(formatting: &str, text: &str) -> Self {
        Token { formatting: formatting.into(), text: text.into(), ..Default::default() }
    }
    fn nothing() -> Self {
        Token::new("nothing", "")
    }
    fn newline() -> Self {
        Token::new("newline", "")
    }
    /// The token as the JS object (`{ formatting, text, render?, outcome? }`).
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("formatting".into(), self.formatting.clone().into());
        m.insert("text".into(), self.text.clone().into());
        if let Some(r) = &self.render {
            m.insert("render".into(), r.clone());
        }
        if let Some(o) = &self.outcome {
            m.insert("outcome".into(), o.clone().into());
        }
        Value::Object(m)
    }
}

/// An entry: a list of tokens.
pub type Entry = Vec<Token>;

/// What the host's clock and map say when a note or a finished quest is filed.
#[derive(Clone, Debug, Default)]
pub struct NoteDeps {
    /// `dateTimeString()`.
    pub date_time: String,
    /// `midDateTimeString()`.
    pub mid_date_time: String,
    /// `cityName()`.
    pub city: String,
    /// `nowMinutes()`.
    pub now_minutes: Option<f64>,
    /// `place()`: `{ mapId, name }` or `{ region, name }`.
    pub place: Option<Value>,
}

/// The quest a finished entry is filed for.
#[derive(Clone, Debug, Default)]
pub struct FinishedQuest {
    pub uid: Option<String>,
    pub display_name: String,
    /// `ownDisplayName`, when the quest carries one (None: read `displayName`).
    pub own_display_name: Option<Option<String>>,
    pub quest_name: Option<String>,
    pub success: bool,
}

fn format2(tpl: &str, args: &[&str]) -> String {
    let mut s = tpl.to_string();
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("{{{i}}}"), a);
    }
    s
}

/// `headerData(h)`: a header's render data, if it is one.
pub fn header_data(h: &Value) -> Option<&Value> {
    let o = h.as_object()?;
    o.get("at").and_then(Value::as_f64).filter(|a| a.is_finite())?;
    match o.get("kind").and_then(Value::as_str) {
        Some("note") if o.get("place").is_some_and(Value::is_object) => Some(h),
        Some("quest") => Some(h),
        _ => None,
    }
}

/// The notebook.
#[derive(Clone, Debug, Default)]
pub struct PlayerNotebook {
    pub deps: NoteDeps,
    pub notes: Vec<Entry>,
    pub finished_quests: Vec<Entry>,
    pub messages: Vec<Entry>,
    pub next_message_index: usize,
    pub hidden_quests: Vec<String>,
}

/// `wrapLinesIntoNote(note, str, formatting)` (WrapLinesIntoNote): break on the last space at or before column 70,
/// every line taking a leading space. Err where the first 71 units hold no space (DFU throws there).
pub fn wrap_lines_into_note(note: &mut Entry, s: &str, formatting: &str) -> Result<(), String> {
    let mut u = units(s);
    while u.len() > MAX_LINE_LENGTH {
        let Some(pos) = u[..=MAX_LINE_LENGTH].iter().rposition(|&c| c == u16::from(b' ')) else {
            return Err(format!("wrapLinesIntoNote: no break point in the first {} characters", MAX_LINE_LENGTH + 1));
        };
        note.push(Token::new(formatting, &format!(" {}", from_units(&u[..pos]))));
        note.push(Token::nothing());
        u = u[pos + 1..].to_vec();
    }
    note.push(Token::new(formatting, &format!(" {}", from_units(&u))));
    note.push(Token::nothing());
    Ok(())
}

// shortcut: a run is cut between code points, where the JS cuts between graphemes (Intl.Segmenter); a combining mark
// or an emoji sequence across a 70-unit cut splits here. Upgrade when the crate takes a grapheme segmenter.
fn pieces(run: &[u16]) -> Vec<u16> {
    let mut out: Vec<Vec<u16>> = vec![Vec::new()];
    for ch in char::decode_utf16(run.iter().copied()) {
        let mut buf = [0u16; 2];
        let g: &[u16] = match ch {
            Ok(c) => c.encode_utf16(&mut buf),
            Err(e) => {
                buf[0] = e.unpaired_surrogate();
                &buf[..1]
            }
        };
        if out.last().map_or(0, Vec::len) + g.len() > MAX_LINE_LENGTH {
            out.push(Vec::new());
        }
        if let Some(l) = out.last_mut() {
            l.extend_from_slice(g);
        }
    }
    out.join(&u16::from(b' '))
}

/// `breakableNote(str)`: every run between spaces longer than a line cut into pieces with a space between.
pub fn breakable_note(s: &str) -> String {
    let u = units(s);
    let mut out = Vec::with_capacity(u.len());
    let mut i = 0;
    while i < u.len() {
        let space = u[i] == u16::from(b' ');
        let j = u[i..].iter().position(|&c| (c == u16::from(b' ')) != space).map_or(u.len(), |k| i + k);
        if !space && j - i > MAX_LINE_LENGTH {
            out.extend(pieces(&u[i..j]));
        } else {
            out.extend_from_slice(&u[i..j]);
        }
        i = j;
    }
    from_units(&out)
}

fn move_in<T>(v: &mut Vec<T>, src: usize, dest: usize) {
    if src >= v.len() {
        return;
    }
    let item = v.remove(src);
    let d = if dest > src { dest - 1 } else { dest };
    v.insert(d.min(v.len()), item);
}

impl PlayerNotebook {
    fn create_note(&self) -> Entry {
        let mut header = Token::new("highlight", &format2("{0} in {1}:", &[&self.deps.date_time, &self.deps.city]));
        let render = json!({ "kind": "note", "at": self.deps.now_minutes, "place": self.deps.place });
        if header_data(&render).is_some() {
            header.render = Some(render);
        }
        vec![header, Token::nothing()]
    }
    /// `addNote(str, index)`: one dated note; None appends.
    pub fn add_note(&mut self, s: &str, index: Option<usize>) -> Result<(), String> {
        if s.is_empty() {
            return Ok(());
        }
        let mut note = self.create_note();
        wrap_lines_into_note(&mut note, s, "text")?;
        match index {
            None => self.notes.push(note),
            Some(i) => self.notes.insert(i.min(self.notes.len()), note),
        }
        Ok(())
    }
    /// `addNoteTokens(texts)`: the talk's Q&A filing, split past `MAX_LINES_SMALL * 2` tokens with no header after.
    pub fn add_note_tokens(&mut self, texts: &[Token]) -> Result<(), String> {
        if texts.is_empty() {
            return Ok(());
        }
        let mut note = self.create_note();
        for t in texts {
            if t.text.is_empty() {
                note.push(Token::newline());
            } else {
                wrap_lines_into_note(&mut note, &t.text, &t.formatting)?;
            }
            if note.len() >= 2 + MAX_LINES_SMALL * 2 {
                self.notes.push(note);
                note = self.create_note();
            }
        }
        self.notes.push(note);
        Ok(())
    }
    /// `removeNote(index)`.
    pub fn remove_note(&mut self, i: usize) {
        if i < self.notes.len() {
            self.notes.remove(i);
        }
    }
    /// `moveNote(src, dest)`: the index correcting down past the source.
    pub fn move_note(&mut self, src: usize, dest: usize) {
        move_in(&mut self.notes, src, dest);
    }
    /// `getMessages()`: oldest first once wrapped.
    pub fn get_messages(&self) -> Vec<&Entry> {
        self.messages[self.next_message_index..].iter().chain(&self.messages[..self.next_message_index]).collect()
    }
    /// `addMessage(str)`: fill to 50, then overwrite the oldest.
    pub fn add_message(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        let m = vec![Token::new("center", ""), Token::new("text", s)];
        if self.messages.len() < MAX_MESSAGE_COUNT {
            self.messages.push(m);
        } else {
            self.messages[self.next_message_index] = m;
            self.next_message_index = (self.next_message_index + 1) % MAX_MESSAGE_COUNT;
        }
    }
    /// `removeFinishedQuest(index)`.
    pub fn remove_finished_quest(&mut self, i: usize) {
        if i < self.finished_quests.len() {
            self.finished_quests.remove(i);
        }
    }
    /// `moveFinishedQuest(src, dest)`.
    pub fn move_finished_quest(&mut self, src: usize, dest: usize) {
        move_in(&mut self.finished_quests, src, dest);
    }
    /// `clearFinishedQuests()`.
    pub fn clear_finished_quests(&mut self) {
        self.finished_quests.clear();
    }
    /// `isQuestHidden(id)`.
    pub fn is_quest_hidden(&self, id: &str) -> bool {
        self.hidden_quests.iter().any(|h| h == id)
    }
    /// `pruneHiddenQuests(liveIds)`: keep the hidden ids of running quests; answers how many went.
    pub fn prune_hidden_quests(&mut self, live: &[String]) -> usize {
        let before = self.hidden_quests.len();
        self.hidden_quests.retain(|id| live.contains(id));
        before - self.hidden_quests.len()
    }
    /// `hideQuest(id)`: whether it was newly hidden.
    pub fn hide_quest(&mut self, id: &str) -> bool {
        if self.is_quest_hidden(id) {
            return false;
        }
        self.hidden_quests.push(id.into());
        true
    }
    /// `unhideQuest(id)`: whether it had been hidden.
    pub fn unhide_quest(&mut self, id: &str) -> bool {
        match self.hidden_quests.iter().position(|h| h == id) {
            Some(i) => {
                self.hidden_quests.remove(i);
                true
            }
            None => false,
        }
    }
    /// `addFinishedQuestTokens(message)`: a raw entry, empty-guarded.
    pub fn add_finished_quest_tokens(&mut self, message: &[Token]) {
        if !message.is_empty() {
            self.finished_quests.push(message.to_vec());
        }
    }
    fn create_finished_quest(&self, name: &str, q: &FinishedQuest) -> Entry {
        let status = if q.success { "completed" } else { "ended" };
        let mut header =
            Token::new("highlight", &format2("{0} {1} at {2}:", &[name, status, &self.deps.mid_date_time]));
        let own = match &q.own_display_name {
            Some(o) => o.clone(),
            None => Some(q.display_name.clone()),
        };
        let render = json!({
            "kind": "quest",
            "quest": q.quest_name,
            "name": own.filter(|s| !s.is_empty()),
            "success": q.success,
            "at": self.deps.now_minutes,
        });
        if header_data(&render).is_some() {
            header.render = Some(render);
        }
        vec![header, Token::nothing()]
    }
    /// `addFinishedQuest(messages)`: the tombstone filing, with DFU's overflow quirk kept whole. `messages` are each
    /// log message's expanded tokens.
    pub fn add_finished_quest(&mut self, q: &FinishedQuest, messages: &[Vec<Token>]) {
        if messages.is_empty() {
            return;
        }
        if let Some(uid) = &q.uid {
            self.unhide_quest(uid);
        }
        let name = if q.display_name.is_empty() { "Quest" } else { q.display_name.as_str() };
        let mut entry = self.create_finished_quest(name, q);
        for msg in messages {
            entry.extend(msg.iter().cloned());
            entry.push(Token::newline());
            if entry.len() >= 2 + MAX_LINES_QUESTS * 2 {
                self.finished_quests.push(entry);
                self.add_finished_quest_tokens(msg);
                entry = Vec::new();
            }
        }
        self.finished_quests.push(entry);
    }
    /// `fileFinishedOutcome(text)`: a quest's outcome on the header filed last; whether it was filed.
    pub fn file_finished_outcome(&mut self, text: &str) -> bool {
        let t = crate::js::trim(text);
        if t.is_empty() {
            return false;
        }
        match self.finished_quests.iter_mut().rev().find(|e| e.first().is_some_and(|h| h.formatting == "highlight")) {
            Some(e) => {
                e[0].outcome = Some(t.to_string());
                true
            }
            None => false,
        }
    }
    /// `clear()`: notes, finished quests and the hidden list; the message ring survives.
    pub fn clear(&mut self) {
        self.notes.clear();
        self.finished_quests.clear();
        self.hidden_quests.clear();
    }
    /// `getSaveData()`.
    pub fn get_save_data(&self) -> Value {
        let mut m = Map::new();
        m.insert("notebookEntries".into(), json!(self.notes.iter().map(|e| convert_entry(e)).collect::<Vec<_>>()));
        m.insert(
            "finishedQuestEntries".into(),
            json!(self.finished_quests.iter().map(|e| convert_entry(e)).collect::<Vec<_>>()),
        );
        header_field(&mut m, "noteHeaders", &self.notes);
        header_field(&mut m, "finishedQuestHeaders", &self.finished_quests);
        let outcomes: Vec<Value> =
            self.finished_quests.iter().map(|e| filed_outcome(e).map_or(Value::Null, Value::from)).collect();
        if outcomes.iter().any(|o| !o.is_null()) {
            m.insert("finishedQuestOutcomes".into(), Value::Array(outcomes));
        }
        if !self.hidden_quests.is_empty() {
            m.insert("hiddenQuestIds".into(), json!(self.hidden_quests));
        }
        Value::Object(m)
    }
    /// `restoreSaveData(data)`: each header with render data drawn again by `render` (textManager's renderHeader).
    pub fn restore_save_data(&mut self, data: &Value, render: &dyn Fn(&Value) -> String) {
        let lists = |k: &str| -> Vec<Entry> {
            data.get(k).and_then(Value::as_array).map(|a| a.iter().map(convert_lines).collect()).unwrap_or_default()
        };
        self.notes = redraw_headers(lists("notebookEntries"), data.get("noteHeaders"), render);
        self.finished_quests = redraw_headers(lists("finishedQuestEntries"), data.get("finishedQuestHeaders"), render);
        if let Some(outs) = data.get("finishedQuestOutcomes").and_then(Value::as_array) {
            for (e, o) in self.finished_quests.iter_mut().zip(outs) {
                if let Some(t) = o.as_str().map(crate::js::trim).filter(|t| !t.is_empty()) {
                    if e.first().is_some_and(|h| h.formatting == "highlight") {
                        e[0].outcome = Some(t.to_string());
                    }
                }
            }
        }
        let mut hidden: Vec<String> = Vec::new();
        for id in data.get("hiddenQuestIds").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let s = match id {
                Value::String(s) => s.clone(),
                Value::Number(n) if n.as_f64().is_some_and(f64::is_finite) => crate::js::value_to_string(id),
                _ => continue,
            };
            if !hidden.contains(&s) {
                hidden.push(s);
            }
        }
        self.hidden_quests = hidden;
    }
}

fn header_field(m: &mut Map<String, Value>, name: &str, entries: &[Entry]) {
    let list: Vec<Value> = entries
        .iter()
        .map(|e| {
            e.first().filter(|h| h.formatting == "highlight").and_then(|h| h.render.clone()).unwrap_or(Value::Null)
        })
        .collect();
    if list.iter().any(|v| !v.is_null()) {
        m.insert(name.into(), Value::Array(list));
    }
}

fn redraw_headers(mut entries: Vec<Entry>, headers: Option<&Value>, render: &dyn Fn(&Value) -> String) -> Vec<Entry> {
    let Some(hs) = headers.and_then(Value::as_array) else { return entries };
    for (e, h) in entries.iter_mut().zip(hs) {
        if let Some(h) = header_data(h) {
            if e.first().is_some_and(|t| t.formatting == "highlight") {
                e[0] =
                    Token { formatting: "highlight".into(), text: render(h), render: Some(h.clone()), outcome: None };
            }
        }
    }
    entries
}

/// `filedOutcome(entry)`: the outcome on a filed entry's header, or None.
pub fn filed_outcome(e: &[Token]) -> Option<&str> {
    e.first().filter(|h| h.formatting == "highlight").and_then(|h| h.outcome.as_deref()).filter(|o| !o.is_empty())
}

/// An entry as a save's line list (D:/Q:/A: prefixes; one non-text token joins, a second lands an empty line).
pub fn convert_entry(entry: &[Token]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line_break = false;
    for t in entry {
        match t.formatting.as_str() {
            "text" => lines.push(t.text.clone()),
            "highlight" => lines.push(format!("{PREFIX_DATE_HEADER}{}", t.text)),
            "question" => lines.push(format!("{PREFIX_QUESTION}{}", t.text)),
            "answer" => lines.push(format!("{PREFIX_ANSWER}{}", t.text)),
            _ if line_break => lines.push(String::new()),
            _ => {
                line_break = true;
                continue;
            }
        }
        line_break = false;
    }
    lines
}

/// A save's line list read back as tokens.
pub fn convert_lines(entry: &Value) -> Entry {
    let mut out = Vec::new();
    for line in entry.as_array().map(Vec::as_slice).unwrap_or_default() {
        let line = line.as_str().unwrap_or("");
        if let Some(t) = line.strip_prefix(PREFIX_DATE_HEADER) {
            out.push(Token::new("highlight", t));
        } else if let Some(t) = line.strip_prefix(PREFIX_QUESTION) {
            out.push(Token::new("question", t));
        } else if let Some(t) = line.strip_prefix(PREFIX_ANSWER) {
            out.push(Token::new("answer", t));
        } else if !line.is_empty() {
            out.push(Token::new("text", line));
        }
        out.push(if line.is_empty() { Token::newline() } else { Token::nothing() });
    }
    out
}
