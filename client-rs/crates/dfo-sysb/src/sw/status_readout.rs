//! The live status readout's state and the yield: src/systems/statusReadout.js.
//!
//! One player, one status panel: the JS's module pair (the live box and the host's door out of its slot) is a
//! [`StatusReadout`] keyed by the host's box id. The box itself is UI (src/ui/statusBox.js); the hint's key name is the
//! host's (src/systems/controlsConfig.js `buttonText` of the live Status binding).

/// The actions a readout yields to: the ones that raise a window. Escape is spent closing it.
pub const STATUS_YIELD_ACTIONS: [&str; 12] = [
    "Escape",
    "CharacterSheet",
    "Inventory",
    "LogBook",
    "NoteBook",
    "AutoMap",
    "TravelMap",
    "CastSpell",
    "Rest",
    "Transport",
    "QuickSave",
    "QuickLoad",
];

/// `statusReadoutHint`: the panel's closing hint, naming the live Status key where there is one.
pub fn status_readout_hint(key: Option<&str>) -> String {
    match key.filter(|k| !k.is_empty()) {
        Some(k) => format!("press {k} or ESC to close"),
        None => "press the status key or ESC to close".into(),
    }
}

/// What closing the readout asks of the host: close box `box_id` (its `input()`) and, when it registered one, run
/// its door out of the slot (`drop`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closed {
    /// The box closed.
    pub box_id: u64,
    /// Whether the host's drop door runs.
    pub drop: bool,
}

/// The live readout, if any.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatusReadout {
    live: Option<(u64, bool)>,
}

impl StatusReadout {
    /// `holdStatusReadout`: box `id` is mounted in a host's slot; `drop` whether the host gave its door out.
    pub fn hold(&mut self, id: u64, drop: bool) {
        self.live = Some((id, drop));
    }

    /// `forgetStatusReadout`: the box closed itself.
    pub fn forget(&mut self, id: u64) {
        if self.live.is_some_and(|(l, _)| l == id) {
            self.live = None;
        }
    }

    /// `statusReadoutUp`.
    pub fn up(&self) -> bool {
        self.live.is_some()
    }

    /// `closeStatusReadout`: close the live readout and free the host's slot; None when nothing was up.
    pub fn close(&mut self) -> Option<Closed> {
        let (box_id, drop) = self.live.take()?;
        Some(Closed { box_id, drop })
    }

    /// `statusReadoutTakesAction`: a window-raising action closes the readout. Answers whether the key is spent
    /// here (Escape alone) and what closing asks of the host.
    pub fn takes_action(&mut self, act: &str) -> (bool, Option<Closed>) {
        if !self.up() || !STATUS_YIELD_ACTIONS.contains(&act) {
            return (false, None);
        }
        let closed = self.close();
        (act == "Escape", closed)
    }
}
