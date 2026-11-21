//! E at a gathering node, and a finished act's node going: src/scenes/gatherHost.js `press` (the row the plaque has lit,
//! a click, the cast's press passed on, the rows as a list through `deps.choose`, else the first ready row), `pressRow`,
//! `pressable` and `rowLabel`; and `finish`'s end, `blowLanded`, `fallNow`, `fell` and `answered` as they decide when a
//! node goes and stands again (its last blow still in the air, a refusal taking it back, another's harvest under it).
//!
//! The host does what the answers name: it opens a row's loot, starts its act, opens the list, calls the kind's
//! `felled` with the node as its pixel stands it now, says the kind's going sound, stands the node's place again, closes
//! its cracks, hands the refusal to the kinds and hushes the node's sound. `needLine` (each row's `need`) is the host's.

/// One row of a node's menu, as `press` reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub id: String,
    pub verb: String,
    pub rest: Option<String>,
    pub ready: bool,
    /// The row opens something of its own (a body's search, by its loot's key).
    pub open: bool,
    /// A search the press hands on.
    pub loot: bool,
    /// `needLine(row, rank)`: what E says where the row cannot be worked.
    pub need: String,
}

/// `pressable`: an act ready, a search that opens its loot, a search the press hands on.
pub fn pressable(r: &Row) -> bool {
    r.ready || r.open || r.loot
}

/// `rowLabel`: a row as a list says it - its reason after it where it is refused.
pub fn row_label(r: &Row) -> String {
    match r.rest.as_deref() {
        Some(rest) if !pressable(r) && !rest.is_empty() => format!("{} ({rest})", r.verb),
        _ => r.verb.clone(),
    }
}

/// What a press did to the node's rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pressed {
    /// The row's own opening (its loot) by its id.
    Open(String),
    /// The row's act started; `by_press` where a pick or a click chose it.
    Start { id: String, by_press: bool },
}

/// `pressRow(t, plan, byPress)`: true when the press was the node's; a refused row's need kept (`passed_on`).
pub fn press_row(row: Option<&Row>, by_press: bool, passed_on: &mut String) -> (bool, Option<Pressed>) {
    match row {
        Some(r) if r.open => (true, Some(Pressed::Open(r.id.clone()))),
        Some(r) if r.ready => (true, Some(Pressed::Start { id: r.id.clone(), by_press })),
        _ => {
            *passed_on = row.map_or_else(String::new, |r| r.need.clone());
            (false, None)
        }
    }
}

/// What `press` asks of the host this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PressAsk<'a> {
    /// An act plays.
    pub acting: bool,
    /// The activation's click, not E.
    pub click: bool,
    /// A target in reach, the world live and the professions open.
    pub can: bool,
    /// The node the look itself stands (Fishing's cast).
    pub yields: bool,
    /// `deps.lit(menuKey(t))`: the row the plaque has lit.
    pub lit: Option<&'a str>,
}

/// What a press did: whether the press was the node's, the need kept for the host to hand back, the cast passed on,
/// the row pressed, and the ready rows' ids where they were offered as a list (for [`pick`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PressOut {
    pub took: bool,
    pub passed_on: String,
    pub passed_cast: bool,
    pub pressed: Option<Pressed>,
    pub offered: Option<Vec<String>>,
}

/// `press({ click })`. `choose` is `deps.choose` with the rows' labels: true when the list opened.
pub fn press(a: &PressAsk, rows: &[Row], choose: &mut dyn FnMut(&[String]) -> bool) -> PressOut {
    let mut out = PressOut::default();
    if a.acting {
        // E during an act is the act's; a click is the act's own to take
        out.took = !a.click;
        return out;
    }
    if !a.can {
        return out;
    }
    let chosen = a.lit.and_then(|lit| rows.iter().find(|r| r.id == lit));
    if a.click || chosen.is_some() {
        if chosen.is_some() {
            (out.took, out.pressed) = press_row(chosen, a.click, &mut out.passed_on);
        }
        return out;
    }
    let ready: Vec<&Row> = rows.iter().filter(|r| pressable(r)).collect();
    if a.yields && !ready.is_empty() {
        out.passed_cast = true;
        return out;
    }
    if ready.len() > 1 {
        let labels: Vec<String> = ready.iter().map(|r| row_label(r)).collect();
        out.offered = Some(ready.iter().map(|r| r.id.clone()).collect());
        if choose(&labels) {
            out.took = true;
            return out;
        }
    }
    (out.took, out.pressed) = press_row(ready.first().copied().or(rows.first()), false, &mut out.passed_on);
    if !out.took && out.passed_on.is_empty() {
        out.passed_on = rows.iter().map(|r| r.need.clone()).find(|n| !n.is_empty()).unwrap_or_default();
    }
    out
}

/// The list's row `i` picked later: the node's rows read again (`rows_now`), the one of the offered id pressed.
pub fn pick(offered: &[String], i: usize, rows_now: &[Row], passed_on: &mut String) -> Option<Pressed> {
    let id = offered.get(i)?;
    let now = rows_now.iter().find(|r| &r.id == id)?;
    press_row(Some(now), true, passed_on).1
}

/// What the node's going asks of the host, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FallEvent {
    /// The kind's `felled` with the node as its pixel stands it now (a felled tree tips away).
    Felled,
    /// The kind's going sound, kept by the node's key.
    Sound,
    /// The node's place stood again (its cracks gone with it).
    Restand,
    /// The node's cracks closed over: it stands whole.
    Unwork,
    /// The act's beats stopped in the ear: its blow lands on nothing.
    Stop,
    /// The refusal handed to every kind, with its error.
    Refused(Option<String>),
    /// The node's going sound taken back.
    Hush,
    /// A landed blow's answer in the view.
    Feel,
}

/// The node as the host reads it when it may go.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeNow {
    /// `k.gone(node)`: the book counts it gone (taken, or being counted).
    pub gone: bool,
    /// The node still stands on its pixel as stood now (never in a dungeon).
    pub stood: bool,
    /// The kind has a going sound.
    pub sound: bool,
}

/// The service's answer to a harvest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Ok,
    /// Another character's answer, heard after a switch.
    Elsewhere,
    /// Kept to be counted later.
    Kept,
    /// A kept harvest let go unanswered.
    Lapsed,
    Refused(Option<String>),
}

/// A finished act's node: its blow in the air (`landing`), gone (`fell`), or gone from under the blow (`whiff`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActFall {
    /// A loose node (a body): nothing of the host's stands again.
    pub loose: bool,
    pub dungeon: bool,
    pub landing: bool,
    pub fell: bool,
    pub whiff: bool,
}

impl ActFall {
    pub fn new(loose: bool, dungeon: bool) -> Self {
        Self { loose, dungeon, ..Self::default() }
    }

    /// `fell(a, k)`: the fall seen, the going heard, the place stood again.
    fn fell_events(&self, n: &NodeNow, ev: &mut Vec<FallEvent>) {
        if !self.dungeon && n.stood {
            ev.push(FallEvent::Felled);
        }
        if n.sound {
            ev.push(FallEvent::Sound);
        }
        ev.push(FallEvent::Restand);
    }

    /// `fallNow(a)`: gone now, where the book already counts it so - once.
    fn fall_now(&mut self, n: &NodeNow, ev: &mut Vec<FallEvent>) {
        if self.loose || !n.gone {
            return;
        }
        self.fell = true;
        self.fell_events(n, ev);
    }

    /// `finish(a)`'s end: an act with a blow still in the air (`lands`) goes as it lands; any other at once.
    pub fn finish(&mut self, lands: bool, n: &NodeNow) -> Vec<FallEvent> {
        let mut ev = Vec::new();
        if lands {
            self.landing = true;
        } else {
            self.fall_now(n, &mut ev);
        }
        ev
    }

    /// `blowLanded(a)`: a blow through the air where its node went from under it; else the node goes if this was the
    /// last blow, and the view answers it.
    pub fn blow_landed(&mut self, n: &NodeNow) -> Vec<FallEvent> {
        let mut ev = Vec::new();
        if self.whiff {
            return ev;
        }
        if self.landing {
            self.landing = false;
            self.fall_now(n, &mut ev);
        }
        ev.push(FallEvent::Feel);
        ev
    }

    /// `answered(a, r)`: the node's going as the service's answer decides it.
    pub fn answered(&mut self, r: &Answer, n: &NodeNow) -> Vec<FallEvent> {
        let mut ev = Vec::new();
        match r {
            Answer::Elsewhere | Answer::Kept | Answer::Lapsed => {}
            Answer::Ok => {
                // a blow in the air lands first; `fell` is left unmarked, as the host leaves it
                if !self.loose && !self.fell && !self.landing && n.gone {
                    self.fell_events(n, &mut ev);
                }
            }
            Answer::Refused(error) => {
                let taken = error.as_deref() == Some("node-taken");
                if self.landing {
                    self.landing = false;
                    if taken {
                        self.whiff = true;
                        ev.push(FallEvent::Stop);
                    }
                }
                if !self.loose {
                    ev.push(FallEvent::Unwork);
                    if taken || self.fell {
                        ev.push(FallEvent::Restand);
                    }
                }
                ev.push(FallEvent::Refused(error.clone()));
                ev.push(FallEvent::Hush);
            }
        }
        ev
    }
}
