//! The Collections page's parts (`src/ui/collections/`): the account's wardrobe a kind a part (titles, auras, the aura
//! armory, icons, glyphs: `src/ui/collections/wardrobePart.js` over `src/ui/collections/wardrobeCatalogue.js`), the character's looks (`src/ui/collections/appearancesPart.js`)
//! and what a character gathers (`src/ui/collections/gatheredPart.js`: trophies, fish, tunes, the annals). Drawn with the
//! [`page`](dfo_ui::page) kit: the parts are the rail, a part's filters a row of buttons, a source a section title, a
//! thing a row with its tags, and a row pressed opens the whole of it beneath.
//!
//! The catalogue, what the account holds and every availability are handed in through [`CollectionsState`]; a Wear
//! is the account flow's own press, returned as a [`CollRequest`]. The words are the JS's.

use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::text::Font;
use dfo_ui::Quads;

// ---- small helpers the four screens of this lane share ------------------------------------------------------------

/// A sentence broken into page rows at spaces. shortcut: breaks by a character count (the page's rows hold about 46
/// classic glyphs), not by the font's measure, so the click and the draw see the same rows without a font; measure
/// with `dfo_ui::text::wrap_text` if a long word ever spills.
pub(crate) fn wrap_rows(text: &str, tone: Tone) -> Vec<Row> {
    const COLS: usize = 46;
    let mut rows = Vec::new();
    let mut line = String::new();
    for w in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + w.chars().count() > COLS {
            rows.push(Row { label: std::mem::take(&mut line), tone, ..Row::default() });
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(w);
    }
    if !line.is_empty() {
        rows.push(Row { label: line, tone, ..Row::default() });
    }
    rows
}

/// `{n, number}` in en-US: thousands with commas.
pub(crate) fn num(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// The UTC day a row was first gathered on, as `YYYY-MM-DD` (`dateOf`: `new Date(day * 86400000)`).
pub fn date_of(day: i64) -> String {
    // Howard Hinnant's civil_from_days.
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The classic fonts hold ASCII alone: the JS's typographic marks are drawn as their ASCII twins (the words stay the
/// JS's; only the glyphs change).
pub(crate) fn classic(s: &str) -> String {
    s.replace('·', "-").replace(['’', '‘'], "'").replace('…', "...").replace(['–', '—'], "-")
}

/// How many glyphs a page-kit cell says whole (56 pixels of the classic font).
pub(crate) const CELL_CHARS: usize = 10;

/// A press's cell: its label when it fits the cell, else `short` in the cell and the whole label on a row beneath
/// (a refusal word such as "Need 2,550 more gold" is never cut).
pub(crate) fn press_cell(label: String, short: &str, enabled: bool) -> (Cell, Option<Row>) {
    if label.chars().count() <= CELL_CHARS {
        return (Cell::Button { label, enabled }, None);
    }
    (Cell::Button { label: short.into(), enabled }, Some(Row { label, tone: Tone::Bad, ..Row::default() }))
}

/// A page built with what each row answers when pressed.
pub(crate) struct Built<T> {
    pub view: PageView,
    pub targets: Vec<Option<T>>,
    /// A row of buttons that answer one each: its row and each cell's target.
    pub choices: Option<(usize, Vec<T>)>,
}

impl<T: Clone> Built<T> {
    pub fn new(title: impl Into<String>, tabs: Vec<String>, tab: usize) -> Built<T> {
        let tabs = tabs.iter().map(|t| classic(t)).collect();
        Built {
            view: PageView { title: classic(&title.into()), tabs, tab, ..PageView::default() },
            targets: Vec::new(),
            choices: None,
        }
    }
    pub fn push(&mut self, mut row: Row, target: Option<T>) {
        row.label = classic(&row.label);
        for c in &mut row.cells {
            match c {
                Cell::Text(t) | Cell::Step(t) | Cell::Button { label: t, .. } => *t = classic(t),
                Cell::Toggle(_) => {}
            }
        }
        self.view.rows.push(row);
        self.targets.push(target);
    }
    pub fn extend(&mut self, rows: Vec<Row>) {
        for r in rows {
            self.push(r, None);
        }
    }
    pub fn foot(&mut self, text: &str) {
        self.view.foot = classic(text);
    }
    pub fn target(&self, row: usize) -> Option<T> {
        self.targets.get(row).cloned().flatten()
    }
}

// ---- the words ------------------------------------------------------------------------------------------------------

/// The wardrobe's kinds (`WARDROBE_KINDS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WardrobeKind {
    Title,
    Aura,
    Armory,
    Icon,
    Glyph,
}

impl WardrobeKind {
    pub const ALL: [WardrobeKind; 5] =
        [WardrobeKind::Title, WardrobeKind::Aura, WardrobeKind::Armory, WardrobeKind::Icon, WardrobeKind::Glyph];
    /// The catalogue's id.
    pub fn id(self) -> &'static str {
        ["title", "aura", "armory", "icon", "glyph"][self as usize]
    }
    /// `WARDROBE_KIND_WORD`: singular, for a "comes with" press.
    pub fn word(self) -> &'static str {
        ["Title", "Aura", "Aura Armory", "Icon", "Glyph"][self as usize]
    }
}

/// What a character gathers (`GATHERED_PARTS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gathered {
    Trophies,
    Fish,
    Tunes,
    Annals,
}

/// A part of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollPart {
    Wardrobe(WardrobeKind),
    Appearances,
    Gathered(Gathered),
}

/// `COLLECTION_PARTS` in the switch's order, without the codex and the cards (`src/ui/collectionsPage.js` draws those).
pub const COLLECTION_PARTS: [(CollPart, &str); 10] = [
    (CollPart::Wardrobe(WardrobeKind::Title), "Titles"),
    (CollPart::Wardrobe(WardrobeKind::Aura), "Auras"),
    (CollPart::Wardrobe(WardrobeKind::Armory), "Aura Armory"),
    (CollPart::Wardrobe(WardrobeKind::Icon), "Icons"),
    (CollPart::Wardrobe(WardrobeKind::Glyph), "Glyphs"),
    (CollPart::Appearances, "Appearances"),
    (CollPart::Gathered(Gathered::Trophies), "Trophies"),
    (CollPart::Gathered(Gathered::Fish), "Fish"),
    (CollPart::Gathered(Gathered::Tunes), "Tunes"),
    (CollPart::Gathered(Gathered::Annals), "Annals"),
];

/// `WARDROBE_SOURCES`: where things come from, in the page's order.
pub const WARDROBE_SOURCES: [(&str, &str); 20] = [
    ("spire", "The Elite Breach"),
    ("abyss", "The Abyss Dungeons"),
    ("serpent", "The Sea Serpent"),
    ("dragon", "The Dwarven Dragon"),
    ("broker", "The Sigil Broker"),
    ("questlines", "Questlines"),
    ("hunt", "The Hunt"),
    ("mastery", "Marks of Mastery"),
    ("festival", "The Witches’ Festival"),
    ("pass", "The Folios"),
    ("seats", "The Seats"),
    ("chapters", "The Guild Chapters"),
    ("ranked", "The Arena and the Card Tables"),
    ("world", "Around Tamriel"),
    ("account", "Your Account"),
    ("guild", "The Guild Shop"),
    ("shop", "The Shop"),
    ("patrons", "Patrons"),
    ("staff", "The Game’s Staff"),
    ("bestowed", "Bestowed by Name"),
];

/// `sourceName`.
pub fn source_name(id: &str) -> &str {
    WARDROBE_SOURCES.iter().find(|(s, _)| *s == id).map_or(id, |(_, n)| n)
}

/// `AVAIL_NOW`: the availabilities a player can act on now (the Obtainable filter).
pub const AVAIL_NOW: [&str; 9] = ["open", "chance", "ranked", "seasonal", "patron", "shop", "store", "pass", "daily"];

/// `AVAIL_TAG`: an availability's chip.
pub fn avail_tag(avail: &str) -> &'static str {
    match avail {
        "open" => "Obtainable",
        "chance" => "By chance",
        "ranked" => "Ranked",
        "seasonal" => "Seasonal",
        "offseason" => "Out of season",
        "patron" => "Patron reward",
        "dormant" => "Not yet available",
        "auto" => "Automatic",
        "staff" => "Staff only",
        "bestowed" => "Bestowed",
        "closed" => "Closed",
        "retired" => "No longer obtainable",
        "shop" | "store" => "In the shop",
        "pass" => "Folios",
        "daily" => "Daily wares",
        _ => "",
    }
}

/// `AVAIL_LINE`: an availability in a sentence; `date` the open festival's last day.
pub fn avail_sentence(avail: &str, date: &str) -> String {
    match avail {
        "open" => "You can earn it now.".into(),
        "chance" => "You can earn it now, by chance - it may take many tries.".into(),
        "ranked" => "Held only while you stay on top.".into(),
        "seasonal" => format!("Only during the Witches’ Festival - on now, until {date}."),
        "offseason" => "Only during the Witches’ Festival, which is not on now.".into(),
        "patron" => "Held while your pledge stands.".into(),
        "dormant" => "Not open to players yet.".into(),
        "auto" => "Given to every new account by itself - it cannot be earned later.".into(),
        "staff" => "Held by the game’s staff alone.".into(),
        "bestowed" => "It cannot be earned.".into(),
        "closed" => {
            "Closed to newcomers: only someone who played before it closed can still bring it to an account.".into()
        }
        "retired" => "It can no longer be obtained. Those who hold it keep it.".into(),
        "shop" => "Sold in the shop during the pre-alpha only. Those who buy it keep it.".into(),
        "store" => "Sold in the shop. Those who buy it keep it.".into(),
        "pass" => "Bought with Aurum from the Folios. They never close, and those who buy it keep it.".into(),
        "daily" => "Sold for Aurum in the shop’s daily wares when it comes round. Those who buy it keep it.".into(),
        _ => String::new(),
    }
}

/// `WARDROBE_FILTERS`, in their row's order.
pub const WARDROBE_FILTERS: [(&str, &str); 4] =
    [("all", "All"), ("held", "Held"), ("missing", "Not held"), ("now", "Obtainable")];
/// `LOOK_FILTERS`: the looks part opens on Held.
pub const LOOK_FILTERS: [(&str, &str); 3] = [("held", "Held"), ("all", "All"), ("missing", "Not held")];

// ---- the state ------------------------------------------------------------------------------------------------------

/// Where the visit's read of the account stands (`accountLine`).
#[derive(Debug, Clone, PartialEq, Default)]
pub enum AccountStage {
    /// The host gives no account flow (a lab): the catalogue alone, nothing held.
    #[default]
    NoFlow,
    Loading,
    /// Signed out; `error` why, when the service said.
    Out {
        error: Option<String>,
    },
    /// Signed in, but the wardrobe could not be read.
    Unread {
        error: Option<String>,
    },
    Guest,
    /// Read. `busy` while a press is out; `said` the flow's last word (ok, text) about this kind.
    In {
        busy: bool,
        said: Option<(bool, String)>,
    },
}

/// One thing of a wardrobe kind, as the catalogue and the account say it now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WardrobeEntry {
    pub key: String,
    pub name: String,
    /// A `WARDROBE_SOURCES` id.
    pub src: String,
    /// `wardrobeAvail`'s answer now (the season and the shop card already read).
    pub avail: String,
    /// The entry's own availability sentence, where its kind's would mislead.
    pub note: Option<String>,
    pub held: bool,
    pub worn: bool,
    /// `wardrobeKnown`: false for a character's own (a guild's mark), never kept by the account.
    pub known: bool,
    /// `wardrobeCounted`.
    pub counted: bool,
    /// Held with this title's name (the "With ..." tag); never worn on its own.
    pub via: Option<String>,
    /// What it looks like (an aura).
    pub look: Option<String>,
    pub how: String,
    /// What comes with it: kind, key, name.
    pub with: Vec<(WardrobeKind, String, String)>,
}

/// One look of the character's (`lookGroups`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LookRow {
    /// `lookCode`.
    pub key: String,
    pub name: String,
    pub held: bool,
    pub worn: bool,
    /// `everyMintMakes`: loot, a corpse and the smith make it too.
    pub every_mint_makes: bool,
    /// `wardrobeFee`: the shop's fee to wear it (the rules' figure, shown).
    pub fee: i64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LookGroup {
    /// `kindName`.
    pub kind: String,
    pub held: i64,
    pub total: i64,
    pub looks: Vec<LookRow>,
}

/// One gathered row. `day` is the UTC day it was first gathered (None: not yet).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GatheredRow {
    pub name: String,
    pub day: Option<i64>,
    /// Times taken (trophies) or hauls (fish).
    pub n: i64,
    /// An annals page's text, found.
    pub text: String,
    /// An annals page given at a lord's first fall (else hidden in the Breach's halls).
    pub lord: bool,
}

pub trait CollectionsState {
    fn account(&self) -> AccountStage;
    /// The catalogue of a kind, in its order.
    fn entries(&self, kind: WardrobeKind) -> Vec<WardrobeEntry>;
    /// `festivalUntilText`: the open festival's last day in words, or "".
    fn festival_until(&self) -> String;
    fn look_groups(&self) -> Vec<LookGroup>;
    /// `gatheredCount`'s total and the rows of a part (annals: every page; held pages have `day`).
    fn gathered(&self, part: Gathered) -> Vec<GatheredRow>;
}

impl AccountStage {
    fn wardrobe_read(&self) -> bool {
        matches!(self, AccountStage::In { .. } | AccountStage::Guest)
    }
}

/// `wardrobeFilterPasses`.
pub fn wardrobe_filter_passes(filter: &str, e: &WardrobeEntry) -> bool {
    match filter {
        "held" => e.held,
        "missing" => e.known && !e.held,
        "now" => AVAIL_NOW.contains(&e.avail.as_str()),
        _ => true,
    }
}

/// `availLine`.
pub fn avail_line(e: &WardrobeEntry, festival_until: &str) -> String {
    e.note.clone().unwrap_or_else(|| avail_sentence(&e.avail, festival_until))
}

/// `stateWord`.
pub fn state_word(kind: WardrobeKind, e: &WardrobeEntry) -> String {
    if let Some(via) = &e.via {
        return format!("With {via}");
    }
    let glyph = kind == WardrobeKind::Glyph;
    match (e.worn, glyph) {
        (true, true) => "Shown",
        (true, false) => "Worn",
        (false, true) => "Hidden",
        (false, false) => "Held",
    }
    .into()
}

/// `wearPress`'s word.
pub fn wear_word(kind: WardrobeKind, worn: bool) -> &'static str {
    match (kind == WardrobeKind::Glyph, worn) {
        (true, true) => "Hide",
        (true, false) => "Show",
        (false, true) => "Take off",
        (false, false) => "Wear",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollRequest {
    None,
    /// The part shown changed (rail press).
    Part(usize),
    /// The account flow's own press: equip, wearAura, wearArmory (in its slot), wearIcon or toggleGlyph.
    Wear {
        kind: WardrobeKind,
        key: String,
    },
    /// Read the account again (the "Try again" press).
    Retry,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    Filter(&'static str),
    Open(String),
    Wear(WardrobeKind, String),
    With(WardrobeKind, String),
    Retry,
}

/// The page. `reset` is a new visit (`resetWardrobePart` / `resetAppearancesPart`).
#[derive(Debug)]
pub struct CollectionsWindow {
    pub part: usize,
    filter: &'static str,
    look_filter: &'static str,
    open: Option<String>,
    page: Page,
}

impl Default for CollectionsWindow {
    fn default() -> Self {
        CollectionsWindow { part: 0, filter: "all", look_filter: "held", open: None, page: Page::default() }
    }
}

impl CollectionsWindow {
    pub fn reset(&mut self) {
        *self = CollectionsWindow { part: self.part, ..CollectionsWindow::default() };
    }

    /// `openWardrobeRow`: a row to open (a landing), the filter back to All.
    pub fn open_row(&mut self, kind: WardrobeKind, key: &str) {
        self.part = COLLECTION_PARTS.iter().position(|(p, _)| *p == CollPart::Wardrobe(kind)).unwrap_or(0);
        self.open = Some(format!("{}:{key}", kind.id()));
        self.filter = "all";
    }

    fn build(&mut self, s: &dyn CollectionsState) -> Built<Target> {
        let tabs = COLLECTION_PARTS.iter().map(|(_, n)| n.to_string()).collect();
        let mut b = Built::new("Collections", tabs, self.part);
        match COLLECTION_PARTS[self.part.min(COLLECTION_PARTS.len() - 1)].0 {
            CollPart::Wardrobe(kind) => self.wardrobe_part(&mut b, s, kind),
            CollPart::Appearances => self.looks_part(&mut b, s),
            CollPart::Gathered(g) => gathered_part(&mut b, s, g),
        }
        b
    }

    fn filter_row(b: &mut Built<Target>, filters: &[(&'static str, &str)], on: &str, read: bool) {
        // the page kit's cells stand right-aligned: one row of buttons, the chosen one bracketed
        let shown: Vec<_> = filters.iter().filter(|(id, _)| read || !matches!(*id, "held" | "missing")).collect();
        let cells = shown
            .iter()
            .map(|(id, l)| Cell::Button {
                label: if *id == on { format!("[{l}]") } else { l.to_string() },
                enabled: true,
            })
            .collect();
        b.push(Row::plain("", cells), None);
        b.choices = Some((b.view.rows.len() - 1, shown.iter().map(|(id, _)| Target::Filter(id)).collect()));
    }

    fn wardrobe_part(&mut self, b: &mut Built<Target>, s: &dyn CollectionsState, kind: WardrobeKind) {
        let acct = s.account();
        let read = acct.wardrobe_read();
        let line = |t: &str, tone| wrap_rows(t, tone);
        match &acct {
            AccountStage::NoFlow => {}
            AccountStage::Loading => b.extend(line("Reading your account…", Tone::Note)),
            AccountStage::Out { error } => {
                if let Some(e) = error {
                    b.extend(line(e, Tone::Bad));
                }
                b.extend(line("Sign in from your profile to see which of these your account holds.", Tone::Note));
            }
            AccountStage::Unread { error } => {
                b.extend(line(error.as_deref().unwrap_or("Your account could not be read just now."), Tone::Bad));
                b.push(
                    Row::plain("", vec![Cell::Button { label: "Try again".into(), enabled: true }]),
                    Some(Target::Retry),
                );
            }
            AccountStage::Guest => b.extend(line(
                "A guest account keeps none of these but the sprout: add a username from your profile to earn them.",
                Tone::Note,
            )),
            AccountStage::In { busy, said } => {
                b.extend(line("Held by your account, on every character.", Tone::Note));
                if *busy {
                    b.extend(line("Asking your account…", Tone::Plain));
                } else if let Some((ok, t)) = said {
                    b.extend(line(t, if *ok { Tone::Plain } else { Tone::Bad }));
                }
            }
        }
        let entries = s.entries(kind);
        let until = s.festival_until();
        if !until.is_empty() && entries.iter().any(|e| e.avail == "seasonal") {
            b.extend(line(
                &format!("The Witches’ Festival is on until {until}: its pieces can be had now."),
                Tone::Good,
            ));
        }
        if !read && matches!(self.filter, "held" | "missing") {
            self.filter = "all";
        }
        Self::filter_row(b, &WARDROBE_FILTERS, self.filter, read);
        let shown: Vec<_> = entries.iter().filter(|e| wardrobe_filter_passes(self.filter, e)).collect();
        if shown.is_empty() {
            b.push(Row::note("Nothing here."), None);
            return;
        }
        for (src, _) in WARDROBE_SOURCES {
            let rows: Vec<_> = shown.iter().filter(|e| e.src == src).collect();
            if rows.is_empty() {
                continue;
            }
            let counted: Vec<_> = entries.iter().filter(|e| e.src == src && e.counted).collect();
            let held = counted.iter().filter(|e| e.held).count();
            let head = if counted.is_empty() {
                source_name(src).to_string()
            } else {
                let held = if read { held.to_string() } else { "–".into() };
                format!("{} - {held}/{}", source_name(src), counted.len())
            };
            b.push(Row::title(head), None);
            for e in rows {
                let id = format!("{}:{}", kind.id(), e.key);
                let open = self.open.as_deref() == Some(id.as_str());
                let mut cells = Vec::new();
                if e.held {
                    cells.push(Cell::Text(state_word(kind, e)));
                } else if !e.known {
                    cells.push(Cell::Text("Per character".into()));
                }
                cells.push(Cell::Text(avail_tag(&e.avail).into()));
                let tone = if e.held || !e.known { Tone::Plain } else { Tone::Dim };
                b.push(Row { label: e.name.clone(), tone, cells, selected: open }, Some(Target::Open(id)));
                if open {
                    self.whole(b, kind, e, &acct, &until);
                }
            }
        }
    }

    fn whole(&self, b: &mut Built<Target>, kind: WardrobeKind, e: &WardrobeEntry, acct: &AccountStage, until: &str) {
        if let Some(look) = &e.look {
            b.extend(wrap_rows(look, Tone::Note));
        }
        b.push(Row::title("How to get it"), None);
        b.extend(wrap_rows(&e.how, Tone::Plain));
        b.push(Row::title("Availability"), None);
        b.extend(wrap_rows(&avail_line(e, until), Tone::Plain));
        if !e.known {
            b.extend(wrap_rows(
                "It shows beside the name of each member of such a guild, on that character - your account does not keep it.",
                Tone::Good,
            ));
        } else if acct.wardrobe_read() {
            let (t, tone) = if e.held {
                ("Your account holds this.", Tone::Good)
            } else {
                ("Your account does not hold this yet.", Tone::Dim)
            };
            b.extend(wrap_rows(t, tone));
        }
        if !e.with.is_empty() {
            b.push(Row::title("Comes with"), None);
            for (k, key, name) in &e.with {
                let label = format!("{}: {name}", k.word());
                b.push(Row { label, tone: Tone::Plain, ..Row::default() }, Some(Target::With(*k, key.clone())));
            }
        }
        if let AccountStage::In { busy, .. } = acct {
            if e.held && e.via.is_none() {
                let label = wear_word(kind, e.worn).to_string();
                b.push(
                    Row::plain("", vec![Cell::Button { label, enabled: !busy }]),
                    Some(Target::Wear(kind, e.key.clone())),
                );
            }
        }
    }

    fn looks_part(&mut self, b: &mut Built<Target>, s: &dyn CollectionsState) {
        b.extend(wrap_rows(
            "Every armour piece, shield and weapon you hold adds its look here. A Clothing Store, an Armorer or a Weaponsmith can give a piece you wear any look of its kind, for gold.",
            Tone::Note,
        ));
        Self::filter_row(b, &LOOK_FILTERS, self.look_filter, true);
        let groups = s.look_groups();
        for g in &groups {
            let rows: Vec<_> = g
                .looks
                .iter()
                .filter(|l| match self.look_filter {
                    "held" => l.held,
                    "missing" => !l.held,
                    _ => true,
                })
                .collect();
            if self.look_filter == "held" && rows.is_empty() {
                continue;
            }
            b.push(Row::title(format!("{} - {} / {}", g.kind, g.held, g.total)), None);
            for l in rows {
                let open = self.open.as_deref() == Some(l.key.as_str());
                let cells = if l.worn {
                    vec![Cell::Text("Worn".into())]
                } else if l.held {
                    vec![Cell::Text("Held".into())]
                } else {
                    vec![]
                };
                let tone = if l.held { Tone::Plain } else { Tone::Dim };
                b.push(Row { label: l.name.clone(), tone, cells, selected: open }, Some(Target::Open(l.key.clone())));
                if open {
                    b.push(Row::title("How to get it"), None);
                    let how = if l.held {
                        "Collected.".to_string()
                    } else if l.every_mint_makes {
                        format!("To collect {}: buy it, find it or make it.", l.name)
                    } else {
                        format!("To collect {}: buy it at a shop.", l.name)
                    };
                    b.extend(wrap_rows(&how, Tone::Plain));
                    b.push(Row::title("Wearing it"), None);
                    b.extend(wrap_rows(
                        &format!(
                            "Over any piece of its kind ({}), at a Clothing Store, an Armorer or a Weaponsmith, for {} gold.",
                            g.kind,
                            num(l.fee)
                        ),
                        Tone::Plain,
                    ));
                }
            }
        }
        let held: i64 = groups.iter().map(|g| g.held).sum();
        if self.look_filter == "held" && held == 0 {
            b.extend(wrap_rows("None collected yet.", Tone::Note));
        }
    }

    pub fn click(&mut self, s: &dyn CollectionsState, vx: f64, vy: f64) -> CollRequest {
        let b = self.build(s);
        match self.page.hit(&b.view, vx, vy) {
            Some(PageHit::Close) => CollRequest::Close,
            Some(PageHit::Tab(i)) => {
                if i != self.part {
                    self.part = i;
                    self.open = None;
                    self.page.scroll = 0;
                }
                CollRequest::Part(i)
            }
            Some(PageHit::Cell { row, cell, .. }) if b.choices.as_ref().is_some_and(|(r, _)| *r == row) => {
                let Some(Target::Filter(id)) = b.choices.and_then(|(_, c)| c.into_iter().nth(cell)) else {
                    return CollRequest::None;
                };
                if matches!(COLLECTION_PARTS[self.part].0, CollPart::Appearances) {
                    self.look_filter = id;
                } else {
                    self.filter = id;
                }
                CollRequest::None
            }
            Some(PageHit::Row(r) | PageHit::Cell { row: r, .. }) => match b.target(r) {
                Some(Target::Open(id)) => {
                    self.open = if self.open.as_deref() == Some(id.as_str()) { None } else { Some(id) };
                    CollRequest::None
                }
                Some(Target::With(kind, key)) => {
                    self.open_row(kind, &key);
                    self.page.scroll = 0;
                    CollRequest::Part(self.part)
                }
                Some(Target::Wear(kind, key)) => CollRequest::Wear { kind, key },
                Some(Target::Retry) => CollRequest::Retry,
                Some(Target::Filter(_)) | None => CollRequest::None,
            },
            _ => CollRequest::None,
        }
    }

    /// The page kit scrolls with the arrows and the page keys; Escape leaves.
    pub fn key_down(&mut self, s: &dyn CollectionsState, code: &str) -> CollRequest {
        if code == "Escape" {
            return CollRequest::Close;
        }
        let b = self.build(s);
        self.page.key(&b.view, code);
        CollRequest::None
    }

    pub fn wheel(&mut self, s: &dyn CollectionsState, dir: i32) {
        let b = self.build(s);
        self.page.scroll_by(&b.view, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn CollectionsState, width: f64, height: f64, font: &Font) {
        let b = self.build(s);
        self.page.draw(out, &b.view, width, height, font);
    }
}

fn gathered_part(b: &mut Built<Target>, s: &dyn CollectionsState, g: Gathered) {
    let rows = s.gathered(g);
    let held = rows.iter().filter(|r| r.day.is_some()).count();
    let total = rows.len();
    let (head, how) = match g {
        Gathered::Trophies => (
            format!("Trophies - {held} of {total} beasts"),
            "A named beast from a bounty board gives one, and so does a Trophy Hunter's clean pelt of a grade 5 or 6 body.",
        ),
        Gathered::Fish => {
            (format!("Fish - {held} of {total} kinds"), "Cast a Fishing-Net in water. Each water has its own fish.")
        }
        Gathered::Tunes => (
            format!("Tunes - {held} of {total} songs"),
            "Foes sometimes drop sheet music. Use a sheet to add its tune. Make a placed piece a Music box in your house to play them.",
        ),
        Gathered::Annals => (String::new(), ""),
    };
    if g == Gathered::Annals {
        // the account keeps the pages: unread, its count is a dash
        let read = s.account().wardrobe_read();
        let n = if read { held.to_string() } else { "–".into() };
        b.push(Row::title(format!("The Annals of 3E 398 - {n} of {total} pages")), None);
        if !read {
            b.extend(wrap_rows("Sign in to your account to read the pages it keeps.", Tone::Note));
        }
    } else {
        b.push(Row::title(head), None);
        b.extend(wrap_rows(how, Tone::Note));
    }
    for r in rows {
        let found = r.day.is_some();
        let (name, sub) = match (g, r.day) {
            (Gathered::Trophies, Some(d)) => (r.name, format!("{} taken · first on {}", r.n, date_of(d))),
            (Gathered::Trophies, None) => (r.name, "No trophy yet".into()),
            (Gathered::Fish, Some(d)) => (r.name, format!("{} hauls · first on {}", r.n, date_of(d))),
            (Gathered::Fish, None) => (r.name, "Not caught yet".into()),
            (Gathered::Tunes, Some(d)) => (r.name, format!("Learned on {}", date_of(d))),
            (Gathered::Tunes, None) => (r.name, "Not found yet".into()),
            (Gathered::Annals, Some(_)) => (r.name, r.text),
            (Gathered::Annals, None) => (
                "Unfound".into(),
                if r.lord { "Given at a lord's first fall" } else { "Hidden in the Elite Breach's halls" }.into(),
            ),
        };
        b.push(Row { label: name, tone: if found { Tone::Plain } else { Tone::Dim }, ..Row::default() }, None);
        b.extend(wrap_rows(&sub, Tone::Note));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    struct S(AccountStage);
    impl CollectionsState for S {
        fn account(&self) -> AccountStage {
            self.0.clone()
        }
        fn entries(&self, _k: WardrobeKind) -> Vec<WardrobeEntry> {
            vec![
                WardrobeEntry {
                    key: "a".into(),
                    name: "Kynbane".into(),
                    src: "spire".into(),
                    avail: "open".into(),
                    held: true,
                    known: true,
                    counted: true,
                    how: "Win.".into(),
                    ..WardrobeEntry::default()
                },
                WardrobeEntry {
                    key: "b".into(),
                    name: "Wyrm".into(),
                    src: "spire".into(),
                    avail: "retired".into(),
                    known: true,
                    counted: true,
                    ..WardrobeEntry::default()
                },
            ]
        }
        fn festival_until(&self) -> String {
            String::new()
        }
        fn look_groups(&self) -> Vec<LookGroup> {
            vec![]
        }
        fn gathered(&self, _g: Gathered) -> Vec<GatheredRow> {
            vec![GatheredRow { name: "Wolf".into(), day: Some(20_000), n: 2, ..GatheredRow::default() }]
        }
    }

    fn y_of(row: usize) -> f64 {
        CONTENT[1] + row as f64 * ROW_H + 2.0
    }

    #[test]
    fn words_and_filters() {
        assert_eq!(num(1234567), "1,234,567");
        assert_eq!(num(999), "999");
        assert_eq!(date_of(0), "1970-01-01");
        assert_eq!(date_of(20_000), "2024-10-04");
        let e = WardrobeEntry { avail: "chance".into(), known: true, ..WardrobeEntry::default() };
        assert!(wardrobe_filter_passes("now", &e) && wardrobe_filter_passes("missing", &e));
        assert!(!wardrobe_filter_passes("held", &e));
        assert_eq!(wrap_rows("a b", Tone::Note).len(), 1);
        assert_eq!(wrap_rows(&"word ".repeat(30), Tone::Note).len(), 4);
    }

    #[test]
    fn a_row_opens_and_wears() {
        let s = S(AccountStage::In { busy: false, said: None });
        let mut w = CollectionsWindow::default();
        // rows: the account line, filters, source title, Kynbane, Wyrm
        let b = w.build(&s);
        assert_eq!(b.view.rows[2].label, "The Elite Breach - 1/2");
        assert_eq!(w.click(&s, CONTENT[0] + 10.0, y_of(3)), CollRequest::None);
        let b = w.build(&s);
        assert!(b.view.rows[3].selected);
        let wear = b.targets.iter().position(|t| matches!(t, Some(Target::Wear(..)))).unwrap();
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        assert_eq!(w.click(&s, right, y_of(wear)), CollRequest::Wear { kind: WardrobeKind::Title, key: "a".into() });
        // the Held filter (second cell of four) hides Wyrm
        let filter_x = CONTENT[0] + CONTENT[2] - 2.0 - 3.0 * 58.0 + 2.0 + 5.0;
        w.click(&s, filter_x, y_of(1));
        assert_eq!(w.filter, "held");
        assert!(w.build(&s).view.rows.iter().all(|r| r.label != "Wyrm"));
    }

    #[test]
    fn unread_hides_held_filters_and_gathered_dates() {
        let s = S(AccountStage::NoFlow);
        let mut w = CollectionsWindow::default();
        let b = w.build(&s);
        assert_eq!(b.view.rows[0].cells.len(), 2); // All, Obtainable
        assert_eq!(b.view.rows[1].label, "The Elite Breach - -/2");
        w.part = 6;
        let b = w.build(&s);
        assert_eq!(b.view.rows[0].label, "Trophies - 1 of 1 beasts");
        assert!(b.view.rows.iter().any(|r| r.label == "2 taken - first on 2024-10-04"));
    }
}
