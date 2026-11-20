//! The kinds of shared event (`src/systems/features.js` EVENT_KINDS, the kinds' one home) and the board's lists derived
//! from them (`src/systems/eventBoard.js`, `src/systems/eventNotices.js`).

/// One kind of shared event: its id, its name on a card and a chip, whether it stands as a row on the board, and
/// whether it has one event at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventKind {
    pub id: &'static str,
    pub label: &'static str,
    pub row: bool,
    pub single: bool,
}

/// Every kind, in the board's order (`EVENT_KIND_ORDER`).
pub const EVENT_KINDS: [EventKind; 7] = [
    EventKind { id: "gate", label: "Dagon's Breach", row: true, single: true },
    EventKind { id: "serpent", label: "Sea Serpent", row: true, single: true },
    EventKind { id: "super", label: "Abyss Dungeon", row: true, single: true },
    EventKind { id: "star", label: "Starfall", row: true, single: false },
    EventKind { id: "raid", label: "Town Raid", row: true, single: false },
    EventKind { id: "festival", label: "Witches' Festival", row: false, single: true },
    EventKind { id: "season", label: "Season", row: false, single: true },
];

/// A kind by its id.
pub fn event_kind(id: &str) -> Option<&'static EventKind> {
    EVENT_KINDS.iter().find(|k| k.id == id)
}

/// `EVENT_KIND_ORDER`: the kinds' ids in the board's order. Also `EVENT_NOTICE_KINDS`.
pub fn event_kind_order() -> Vec<&'static str> {
    EVENT_KINDS.iter().map(|k| k.id).collect()
}

/// `EVENT_BOARD_KINDS`: the kinds the board carries as rows.
pub fn event_board_kinds() -> Vec<&'static str> {
    EVENT_KINDS.iter().filter(|k| k.row).map(|k| k.id).collect()
}

/// `EVENT_SINGLE_KINDS`: the kinds with one event at a time, whose lines need no id.
pub fn event_single_kinds() -> Vec<&'static str> {
    EVENT_KINDS.iter().filter(|k| k.single).map(|k| k.id).collect()
}

/// Whether a kind has one event at a time.
pub fn is_single(kind: &str) -> bool {
    event_kind(kind).is_some_and(|k| k.single)
}

/// `eventKindPref`: a kind's own switch on the prefs shelf (`eventBoard-star`).
pub fn event_kind_pref(kind: &str) -> String {
    format!("eventBoard-{kind}")
}

/// `EVENT_KIND_TEXT`: a card's heading per kind (its label); none for a kind not listed.
pub fn event_kind_text(kind: &str) -> Option<&'static str> {
    event_kind(kind).map(|k| k.label)
}
