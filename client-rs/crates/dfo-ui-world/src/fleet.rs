//! The Fleet page on the pause menu's Holdings rail, ported from `src/ui/fleetPage.js` onto the page kit: a card for
//! every ship the player holds (where she is, her worth, her hull, canvas and crew, her refits) with her acts
//! (Summon, Send away, Repair, Shipwright, Hold, Refit, Rename, Show name, Crew, Colours, Deck, Paint, Figurehead)
//! and the one panel open under her card (refits, crew posts, rename, colours, paint).
//!
//! Each act comes back as a [`FleetRequest`]; the host's answer comes back through [`FleetPage::say`] and stands
//! under her card. Departures: no deed or parts picture, meters are counts, and the flag and paint previews are not
//! drawn (their designers are steppers over the choices the state hands in). An act the host would refuse is drawn
//! dim with its reason under the card, where the JS keeps it pressable with the reason as a tooltip.

use dfo_ui::page::Page;
use dfo_ui::text::Font;

use crate::kit::{Cell, PageHit, Row, Tone};
use crate::naval::{gold, ActPage, WIDE_LABEL_W};

/// Come Sail Away's pictures: a held deed's (209/5), a ship's packed parts (212/11).
pub const DEED_ART: (u32, u32) = (209, 5);
pub const PARTS_ART: (u32, u32) = (212, 11);
/// systems/fleet.js SHIP_NAME_MAX.
pub const SHIP_NAME_MAX: usize = 24;
/// systems/fleet.js REFIT_NUMERALS.
pub const REFIT_NUMERALS: [&str; 13] = ["-", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"];
/// systems/fleet.js UPGRADE_LINES, `(id, label)`.
pub const UPGRADE_LINES: [(&str, &str); 4] =
    [("hold", "Hold"), ("rigging", "Rigging"), ("hull", "Hull"), ("guns", "Guns")];
/// systems/naval/shipCrew.js CREW_ROLES.
pub const CREW_ROLES: [&str; 7] = ["First Mate", "Bosun", "Gunner", "Carpenter", "Lookout", "Cook", "Deckhand"];

/// Where a ship is.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Where {
    /// At the player's helm.
    Sailing,
    /// Lying near.
    Here,
    /// Afloat or moored far off.
    Away,
    LaidUp,
    /// Her parts in the pack.
    Packed,
    #[default]
    Lost,
}

/// Her hull, canvas and crew against their whole.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Status {
    pub hull: f64,
    pub max_hull: f64,
    pub sail: f64,
    pub max_sail: f64,
    pub crew: i64,
    pub max_crew: i64,
    pub wrecked: bool,
    pub fire: bool,
    pub stores: i64,
}

/// Why an act would be refused, each `None` when it would go.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Refusals {
    pub summon: Option<String>,
    pub away: Option<String>,
    pub repair: Option<String>,
    pub yard: Option<String>,
}

/// A named hand: his post, and his service in words (shipCrew.js veteranOf's label; postWords while he holds it).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Hand {
    pub name: String,
    pub role: String,
    pub bard: bool,
    pub ashore: bool,
    pub rank: String,
    pub fights: i64,
    pub boardings: i64,
    /// His post's worth to her while he is its best holder, else empty.
    pub worth: String,
}

/// One ship's card (scenes/fleetHost.js model's).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ship {
    pub uid: String,
    pub label: String,
    pub name: Option<String>,
    pub hull_name: String,
    pub value: f64,
    pub loan_owed: Option<f64>,
    pub place: Where,
    /// Moored at a quay: its port's name ("" for a quay with none).
    pub docked: Option<String>,
    pub metres: Option<f64>,
    pub way: Option<String>,
    pub port: Option<String>,
    pub status: Option<Status>,
    pub crewed: bool,
    /// Her refits, `(line id, tier)`.
    pub upgrades: Vec<(String, usize)>,
    pub can: Refusals,
    pub hold: bool,
    pub plaque: bool,
    pub named: bool,
    pub flag: bool,
    pub flown: bool,
    pub fittings: i64,
    pub paints: bool,
    pub carvable: bool,
    pub hands: Vec<Hand>,
}

/// A material a refit asks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mat {
    pub kind: String,
    pub label: String,
    pub n: i64,
    pub have: i64,
    pub melt: i64,
    pub hint: String,
}

/// The next refit of a line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NextRefit {
    pub share: f64,
    pub gold: f64,
    pub mats: Vec<Mat>,
    pub locked: bool,
    pub level: i64,
}

/// A refit line's row (fleetHost.js offer's).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RefitRow {
    pub id: String,
    pub label: String,
    pub tier: usize,
    pub max: usize,
    pub what: String,
    pub share: f64,
    pub afford: bool,
    pub next: Option<NextRefit>,
}

/// A ship's refit offer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RefitOffer {
    pub why: Option<String>,
    pub gold: f64,
    pub level: i64,
    pub rows: Vec<RefitRow>,
}

/// One choice of a designer (a flag's or a livery's): its word, its choices' names, the one chosen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Choice {
    pub key: String,
    pub word: String,
    pub names: Vec<String>,
    pub value: usize,
}

/// The fleet host (scenes/fleetHost.js through holdingsPages.js).
pub trait FleetState {
    fn ships(&self) -> Vec<Ship>;
    fn at_port(&self) -> bool;
    fn offer(&self, uid: &str) -> Option<RefitOffer>;
    /// The flag designer's choices for `draft` (each key's value; empty is her colours as flown), laid by
    /// shipFlag.js fitFlag (a division's second colour only with a division, and so on).
    fn flag_choices(&self, uid: &str, draft: &[(String, usize)]) -> Vec<Choice>;
    /// The paint designer's choices, as `flag_choices`.
    fn paint_choices(&self, uid: &str, draft: &[(String, usize)]) -> Vec<Choice>;
}

/// What the page asks of the host.
#[derive(Debug, Clone, PartialEq)]
pub enum FleetRequest {
    /// An act on a ship by the host's verb: `summon`, `away`, `repair`, `yard`, `hold`, `deckPlan`.
    Act {
        uid: String,
        verb: &'static str,
    },
    Refit {
        uid: String,
        line: String,
    },
    Rename {
        uid: String,
        name: String,
    },
    Plaque {
        uid: String,
        show: bool,
    },
    Role {
        uid: String,
        hand: String,
        role: String,
    },
    /// Raise the flag designed (`None` strikes it).
    Colours {
        uid: String,
        design: Option<Vec<(String, usize)>>,
    },
    /// Apply the livery designed (`None` strips it).
    Paint {
        uid: String,
        livery: Option<Vec<(String, usize)>>,
    },
    Figurehead {
        uid: String,
    },
}

/// QUAYS: a port's quay in words.
fn quay_words(port: &str) -> String {
    if port.is_empty() {
        "a quay".into()
    } else {
        format!("{port}'s quay")
    }
}

/// holdingsPages.js farWords.
pub fn far_words(m: Option<f64>) -> String {
    match m {
        None => "away from here".into(),
        Some(m) if m < 1000.0 => format!("{m} m away"),
        Some(m) => format!("{:.1} km away", m / 1000.0),
    }
}

/// `whereWords`: `(state, line)`.
pub fn where_words(s: &Ship) -> (String, String) {
    let far = far_words(s.metres);
    let way = s.way.as_ref().map(|w| format!(" to the {w}")).unwrap_or_default();
    match s.place {
        Where::Sailing => ("At your helm".into(), "You are at the helm.".into()),
        Where::Here => match &s.docked {
            Some(p) => ("Moored".into(), format!("Moored at {}, {far}.", quay_words(p))),
            None => ("Afloat".into(), format!("Lying {far}.")),
        },
        Where::Away => match &s.docked {
            Some(p) => (
                "Moored".into(),
                format!(
                    "Moored at {}{}.",
                    quay_words(p),
                    if s.metres.is_none() { String::new() } else { format!(", {far}{way}") }
                ),
            ),
            None => (
                "Afloat".into(),
                if s.metres.is_none() { "Afloat far from here.".into() } else { format!("Afloat {far}{way}.") },
            ),
        },
        Where::LaidUp => (
            "Laid up".into(),
            match &s.port {
                Some(p) => format!("Laid up at {p}. It can be summoned to any port."),
                None => "Laid up. It can be summoned to any port.".into(),
            },
        ),
        Where::Packed => ("Packed".into(), "The parts are in your pack. Use them to launch the ship.".into()),
        Where::Lost => ("Lost".into(), String::new()),
    }
}

/// `refitLine`: "Hold II · Rigging I", or `None`.
pub fn refit_line(upgrades: &[(String, usize)]) -> Option<String> {
    let parts: Vec<String> = UPGRADE_LINES
        .iter()
        .filter_map(|(id, label)| {
            let t = upgrades.iter().find(|(u, _)| u == id).map(|u| u.1).unwrap_or(0);
            (t > 0).then(|| format!("{label} {}", REFIT_NUMERALS.get(t).map_or(t.to_string(), |s| s.to_string())))
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// `refitRowWords`'s words.
#[derive(Debug, Clone, PartialEq)]
pub struct RefitWords {
    pub name: String,
    pub gain: String,
    pub asks: Option<String>,
    pub melt: Option<String>,
    pub lock: Option<String>,
}

pub fn refit_row_words(r: &RefitRow) -> RefitWords {
    let pc = |x: f64| crate::naval::js_round(x * 100.0) as i64;
    let name = if r.tier > 0 {
        format!("{} {}", r.label, REFIT_NUMERALS.get(r.tier).map_or(r.tier.to_string(), |s| s.to_string()))
    } else {
        r.label.clone()
    };
    let Some(n) = &r.next else {
        return RefitWords {
            name,
            gain: format!("{}: +{}%.", r.what, pc(r.share)),
            asks: None,
            melt: None,
            lock: None,
        };
    };
    let mats =
        n.mats.iter().map(|m| format!("{} {} (you have {})", m.n, m.label, m.have)).collect::<Vec<_>>().join(", ");
    let melted: Vec<String> = n.mats.iter().filter(|m| m.melt > 0).map(|m| format!("{} {}", m.melt, m.label)).collect();
    RefitWords {
        name,
        gain: format!("{}: +{}% now, +{}% with the next refit.", r.what, pc(r.share), pc(n.share)),
        asks: Some(format!("Next: {}, {mats}.", gold(n.gold))),
        melt: (!melted.is_empty()).then(|| {
            format!(
                "Melts down weapons and armor you carry for {}. Worn, enchanted and quest items are never used.",
                melted.join(", ")
            )
        }),
        lock: n.locked.then(|| format!("Needs captain level {}.", n.level)),
    }
}

/// `handService`: a hand's line under his name.
pub fn hand_service(h: &Hand) -> String {
    let deeds = [
        (h.fights > 0).then(|| format!("{} fight{} won", h.fights, if h.fights == 1 { "" } else { "s" })),
        (h.boardings > 0).then(|| format!("{} boarding{}", h.boardings, if h.boardings == 1 { "" } else { "s" })),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    [h.rank.clone(), deeds, h.worth.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" - ")
}

/// The one panel open, on one ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Refit,
    Crew,
    Rename,
    Colours,
    Paint,
}

/// The Fleet page's own state: the panel open, the drafts, the last act's word, the scroll.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FleetPage {
    pub page: Page,
    pub open: Option<(String, Panel)>,
    pub said: Option<(String, bool, String)>,
    pub draft: String,
    pub design: Vec<(String, usize)>,
}

/// What a page row's cells do inside the page itself (panels, drafts) or ask of the host.
#[derive(Debug, Clone, PartialEq)]
pub enum FleetPress {
    Ask(FleetRequest),
    Toggle(String, Panel),
    Keep,
    SaveName(String),
    Step { key: String, count: usize },
    Close,
}

impl FleetPage {
    /// `resetFleetPage`: a visit's words forgotten.
    pub fn reset(&mut self) {
        *self = FleetPage::default();
    }

    /// The host's answer to an act on `uid`, said under her card.
    pub fn say(&mut self, uid: &str, ok: bool, text: &str) {
        self.said = Some((uid.into(), ok, text.into()));
    }

    fn is_open(&self, uid: &str, p: Panel) -> bool {
        self.open.as_ref().is_some_and(|(u, q)| u == uid && *q == p)
    }

    pub fn build(&self, s: &dyn FleetState, font: &Font) -> ActPage<FleetPress> {
        let w = WIDE_LABEL_W;
        let ships = s.ships();
        let mut p = ActPage::default();
        p.view.title = format!("Fleet ({})", ships.len());
        if ships.is_empty() {
            p.text(
                font,
                "You don't own a ship. Buy one at a port shipyard, or capture one by boarding. A ship you buy waits at the port where you bought it.",
                Tone::Plain,
                w,
            );
            return p;
        }
        for sh in &ships {
            self.card(&mut p, s, sh, font);
        }
        p.view.foot = if s.at_port() {
            "You are at a port. Summoned ships come to its quay, and its shipwright can repair and refit them."
        } else {
            "Summon a ship to refit it at a port. The crew can repair it anywhere if there are carpenter's stores aboard."
        }
        .into();
        p
    }

    fn card(&self, p: &mut ActPage<FleetPress>, s: &dyn FleetState, sh: &Ship, font: &Font) {
        let w = WIDE_LABEL_W;
        let (state, line) = where_words(sh);
        let away = matches!(sh.place, Where::Away | Where::LaidUp | Where::Packed);
        p.row(Row { label: sh.label.clone(), tone: Tone::Title, cells: vec![Cell::Text(state)], ..Row::default() });
        let sub = [
            sh.name.as_ref().map(|_| sh.hull_name.clone()),
            Some(format!("worth {}", gold(sh.value))),
            sh.loan_owed.map(|o| format!("the bank is owed {}", gold(o))),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        p.text(font, &sub, Tone::Dim, w);
        if !line.is_empty() {
            p.text(font, &line, if away { Tone::Dim } else { Tone::Plain }, w);
        }
        if let Some(st) = &sh.status {
            let meter =
                |label: &str, a: f64, b: f64| Row::plain(label, vec![Cell::Text(format!("{} of {}", a.floor(), b))]);
            p.row(Row {
                tone: if st.hull < st.max_hull * 0.35 { Tone::Bad } else { Tone::Plain },
                ..meter("Hull", st.hull, st.max_hull)
            });
            if st.max_sail > 0.0 {
                p.row(meter("Canvas", st.sail, st.max_sail));
            }
            if sh.crewed {
                p.row(meter("Crew", st.crew as f64, st.max_crew as f64));
            }
            let notes = [
                st.wrecked.then(|| "Crippled".to_string()),
                st.fire.then(|| "On fire".to_string()),
                (sh.crewed || st.stores > 0).then(|| {
                    format!("{} carpenter's store{} aboard", st.stores, if st.stores == 1 { "" } else { "s" })
                }),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
            if !notes.is_empty() {
                p.text(font, &notes.join(" · "), if st.wrecked || st.fire { Tone::Bad } else { Tone::Dim }, w);
            }
        }
        if let Some(r) = refit_line(&sh.upgrades) {
            p.text(font, &format!("Refits: {r}"), Tone::Dim, w);
        }
        if let Some((uid, ok, text)) = &self.said {
            if *uid == sh.uid {
                p.text(font, text, if *ok { Tone::Good } else { Tone::Bad }, w);
            }
        }
        // the acts, four to a row
        let uid = sh.uid.clone();
        let ask = |verb| FleetPress::Ask(FleetRequest::Act { uid: uid.clone(), verb });
        let c = &sh.can;
        let mut acts: Vec<(String, Option<String>, FleetPress)> = Vec::new();
        if matches!(sh.place, Where::LaidUp | Where::Away) {
            acts.push(("Summon".into(), c.summon.clone(), ask("summon")));
        }
        if matches!(sh.place, Where::Here | Where::Away) {
            acts.push(("Send away".into(), c.away.clone(), ask("away")));
        }
        if sh.crewed && sh.place != Where::Packed {
            acts.push(("Repair".into(), c.repair.clone(), ask("repair")));
        }
        if !matches!(sh.place, Where::Packed | Where::Away) {
            acts.push(("Shipwright".into(), c.yard.clone(), ask("yard")));
        }
        if sh.hold {
            acts.push(("Hold".into(), None, ask("hold")));
        }
        let open = |q| self.is_open(&uid, q);
        acts.push((
            if open(Panel::Refit) { "Close refits" } else { "Refit" }.into(),
            None,
            FleetPress::Toggle(uid.clone(), Panel::Refit),
        ));
        acts.push(("Rename".into(), None, FleetPress::Toggle(uid.clone(), Panel::Rename)));
        acts.push((
            if sh.plaque { "Hide name" } else { "Show name" }.into(),
            (!sh.named).then(|| "Give the ship a name first.".to_string()),
            FleetPress::Ask(FleetRequest::Plaque { uid: uid.clone(), show: !sh.plaque }),
        ));
        if sh.crewed && sh.place != Where::Packed {
            acts.push((
                if open(Panel::Crew) { "Close crew" } else { "Crew" }.into(),
                None,
                FleetPress::Toggle(uid.clone(), Panel::Crew),
            ));
        }
        if sh.flag {
            acts.push(("Colours".into(), None, FleetPress::Toggle(uid.clone(), Panel::Colours)));
        }
        acts.push((
            if sh.fittings > 0 { format!("Deck ({})", sh.fittings) } else { "Deck".into() },
            None,
            ask("deckPlan"),
        ));
        if sh.paints {
            acts.push(("Paint".into(), None, FleetPress::Toggle(uid.clone(), Panel::Paint)));
        }
        if sh.carvable {
            acts.push(("Figurehead".into(), None, FleetPress::Ask(FleetRequest::Figurehead { uid: uid.clone() })));
        }
        for chunk in acts.chunks(4) {
            let cells =
                chunk.iter().map(|(l, why, _)| Cell::Button { label: l.clone(), enabled: why.is_none() }).collect();
            let reqs = chunk.iter().map(|(_, why, r)| why.is_none().then(|| r.clone())).collect();
            p.push(Row::plain("", cells), reqs);
        }
        for (_, why, _) in &acts {
            if let Some(why) = why {
                p.text(font, why, Tone::Dim, w);
            }
        }
        match &self.open {
            Some((u, panel)) if *u == sh.uid => match panel {
                Panel::Refit => self.refit_panel(p, s, sh, font),
                Panel::Crew => crew_panel(p, sh, font),
                Panel::Rename => {
                    p.row(Row::plain(format!("Ship name: {}_", self.draft), vec![]));
                    let cells = vec![
                        Cell::Button { label: "Save name".into(), enabled: true },
                        Cell::Button { label: "Keep".into(), enabled: true },
                    ];
                    p.push(
                        Row::plain("", cells),
                        vec![Some(FleetPress::SaveName(uid.clone())), Some(FleetPress::Keep)],
                    );
                }
                Panel::Colours | Panel::Paint => {
                    let paint = *panel == Panel::Paint;
                    let choices = if paint {
                        s.paint_choices(&sh.uid, &self.design)
                    } else {
                        s.flag_choices(&sh.uid, &self.design)
                    };
                    for c in &choices {
                        let name = c.names.get(c.value).cloned().unwrap_or_default();
                        p.push(
                            Row::plain(c.word.clone(), vec![Cell::Step(name)]),
                            vec![Some(FleetPress::Step { key: c.key.clone(), count: c.names.len() })],
                        );
                    }
                    let design: Vec<(String, usize)> = choices.iter().map(|c| (c.key.clone(), c.value)).collect();
                    let (go, strip) =
                        if paint { ("Apply paint", "Remove paint") } else { ("Raise flag", "Remove flag") };
                    let (apply, remove) = if paint {
                        (
                            FleetRequest::Paint { uid: uid.clone(), livery: Some(design) },
                            FleetRequest::Paint { uid: uid.clone(), livery: None },
                        )
                    } else {
                        (
                            FleetRequest::Colours { uid: uid.clone(), design: Some(design) },
                            FleetRequest::Colours { uid: uid.clone(), design: None },
                        )
                    };
                    let mut cells = vec![Cell::Button { label: go.into(), enabled: true }];
                    let mut reqs = vec![Some(FleetPress::Ask(apply))];
                    if paint || sh.flown {
                        cells.push(Cell::Button { label: strip.into(), enabled: true });
                        reqs.push(Some(FleetPress::Ask(remove)));
                    }
                    cells.push(Cell::Button { label: "Close".into(), enabled: true });
                    reqs.push(Some(FleetPress::Close));
                    p.push(Row::plain("", cells), reqs);
                }
            },
            _ => {}
        }
    }

    fn refit_panel(&self, p: &mut ActPage<FleetPress>, s: &dyn FleetState, sh: &Ship, font: &Font) {
        let w = WIDE_LABEL_W;
        let Some(o) = s.offer(&sh.uid) else { return };
        if let Some(why) = &o.why {
            p.text(font, why, Tone::Bad, w);
        }
        let mut kinds: Vec<&Mat> = Vec::new();
        for r in &o.rows {
            for m in r.next.iter().flat_map(|n| &n.mats) {
                if !kinds.iter().any(|k| k.kind == m.kind) {
                    kinds.push(m);
                }
            }
        }
        if !kinds.is_empty() {
            let held = kinds.iter().map(|m| format!("{} {}", m.have, m.label)).collect::<Vec<_>>().join(", ");
            p.text(
                font,
                &format!("You hold {held} (your pack and the ship's hold), and {}.", gold(o.gold)),
                Tone::Dim,
                w,
            );
            for m in &kinds {
                let least = o
                    .rows
                    .iter()
                    .flat_map(|r| r.next.iter().flat_map(|n| &n.mats))
                    .filter(|x| x.kind == m.kind)
                    .map(|x| x.n)
                    .min()
                    .unwrap_or(0);
                if m.have < least {
                    p.text(font, &format!("{}: {}.", m.label, m.hint), Tone::Bad, w);
                }
            }
        }
        if o.rows.iter().any(|r| r.next.as_ref().is_some_and(|n| n.level > 1)) {
            p.text(
                font,
                &format!(
                    "Captain level {}. Refits past grade III use metals (Steel up to Daedric) and need a captain's level.",
                    o.level.max(1)
                ),
                Tone::Dim,
                w,
            );
        }
        for r in &o.rows {
            let words = refit_row_words(r);
            let state = if r.tier >= r.max { "Done".to_string() } else { format!("{} of {}", r.tier, r.max) };
            p.row(Row::plain(words.name.clone(), vec![Cell::Text(state)]));
            p.text(font, &words.gain, Tone::Dim, w);
            if r.next.is_some() {
                for line in [&words.asks, &words.melt].into_iter().flatten() {
                    p.text(font, line, Tone::Dim, w);
                }
                if let Some(lock) = &words.lock {
                    p.text(font, lock, Tone::Bad, w);
                }
                let why =
                    o.why.clone().or(words.lock.clone()).or((!r.afford).then(|| "You don't have the materials".into()));
                if let Some(why) = &why {
                    if o.why.is_none() && words.lock.is_none() {
                        p.text(font, why, Tone::Bad, w);
                    }
                }
                p.push(
                    Row::plain("", vec![Cell::Button { label: "Refit".into(), enabled: why.is_none() }]),
                    vec![why
                        .is_none()
                        .then(|| FleetPress::Ask(FleetRequest::Refit { uid: sh.uid.clone(), line: r.id.clone() }))],
                );
            }
        }
    }

    /// A press on the page: panels and drafts change here, the rest is asked of the host.
    pub fn press(&mut self, s: &dyn FleetState, built: &ActPage<FleetPress>, hit: PageHit) -> Option<FleetRequest> {
        let dir = match hit {
            PageHit::Cell { dir, .. } => dir,
            _ => 0,
        };
        match built.request(hit)? {
            FleetPress::Ask(r) => {
                if matches!(r, FleetRequest::Colours { .. } | FleetRequest::Paint { .. }) {
                    self.open = None;
                    self.design.clear();
                }
                if matches!(r, FleetRequest::Figurehead { .. }) {
                    self.open = None;
                    self.said = None;
                }
                Some(r)
            }
            FleetPress::Toggle(uid, panel) => {
                let was = self.is_open(&uid, panel);
                if panel == Panel::Rename {
                    self.draft =
                        s.ships().iter().find(|x| x.uid == uid).and_then(|x| x.name.clone()).unwrap_or_default();
                }
                if matches!(panel, Panel::Rename | Panel::Colours | Panel::Paint) {
                    self.said = None;
                }
                self.design.clear();
                self.open = if was && panel != Panel::Rename { None } else { Some((uid, panel)) };
                None
            }
            FleetPress::Keep | FleetPress::Close => {
                self.open = None;
                self.design.clear();
                None
            }
            FleetPress::SaveName(uid) => {
                self.open = None;
                Some(FleetRequest::Rename { uid, name: self.draft.trim().to_string() })
            }
            FleetPress::Step { key, count } => {
                let count = count.max(1);
                let (uid, panel) = self.open.clone()?;
                let base = match self.design.iter().find(|(k, _)| *k == key) {
                    Some(d) => d.1,
                    None => {
                        let choices = if panel == Panel::Paint {
                            s.paint_choices(&uid, &self.design)
                        } else {
                            s.flag_choices(&uid, &self.design)
                        };
                        choices.iter().find(|c| c.key == key).map_or(0, |c| c.value)
                    }
                };
                let next = (base as i64 + dir as i64).rem_euclid(count as i64) as usize;
                self.design.retain(|(k, _)| *k != key);
                self.design.push((key, next));
                None
            }
        }
    }

    /// Typing into the rename field: characters, Backspace, Enter saves, Escape keeps.
    pub fn type_key(&mut self, code: &str, ch: Option<char>) -> Option<FleetRequest> {
        let (uid, Panel::Rename) = self.open.clone()? else { return None };
        match code {
            "Enter" => {
                self.open = None;
                Some(FleetRequest::Rename { uid, name: self.draft.trim().to_string() })
            }
            "Escape" => {
                self.open = None;
                None
            }
            "Backspace" => {
                self.draft.pop();
                None
            }
            _ => {
                if let Some(c) = ch.filter(|c| !c.is_control()) {
                    if self.draft.chars().count() < SHIP_NAME_MAX {
                        self.draft.push(c);
                    }
                }
                None
            }
        }
    }
}

fn crew_panel(p: &mut ActPage<FleetPress>, sh: &Ship, font: &Font) {
    let w = WIDE_LABEL_W;
    if sh.hands.is_empty() {
        p.text(font, "This ship has no crew aboard. Hire crew at a shipwright.", Tone::Dim, w);
        return;
    }
    p.text(
        font,
        "Each crew member works at a post: the First Mate at the helm, the Bosun at the mainmast, the Carpenter by the hatch, the Cook in the galley, the Gunners at the guns and the Lookout at the bow. Experienced crew do better at their posts, and fights and boardings raise them to Seasoned, Veteran and Old Salt. A small crew fills the Bosun, Gunner and Carpenter posts first, so assign the Lookout and the Cook here.",
        Tone::Dim,
        w,
    );
    for h in &sh.hands {
        let roles: Vec<&str> = CREW_ROLES
            .iter()
            .copied()
            .filter(|r| !(h.bard && *r == "Lookout"))
            .chain(h.bard.then_some("Bard"))
            .collect();
        p.row(Row::plain(h.name.clone(), vec![Cell::Text(h.role.clone())]));
        p.text(font, &format!("{}{}", hand_service(h), if h.ashore { " - ashore with you" } else { "" }), Tone::Dim, w);
        let i = roles.iter().position(|r| *r == h.role).unwrap_or(0);
        let (prev, next) = (roles[(i + roles.len() - 1) % roles.len()], roles[(i + 1) % roles.len()]);
        let cells = vec![
            Cell::Button { label: prev.into(), enabled: true },
            Cell::Button { label: next.into(), enabled: true },
        ];
        let role = |r: &str| {
            Some(FleetPress::Ask(FleetRequest::Role { uid: sh.uid.clone(), hand: h.name.clone(), role: r.into() }))
        };
        p.push(Row::plain("Post", cells), vec![role(prev), role(next)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_and_refits() {
        let s = Ship {
            place: Where::Away,
            docked: Some("Wayrest".into()),
            metres: Some(2300.0),
            way: Some("east".into()),
            ..Ship::default()
        };
        assert_eq!(where_words(&s).1, "Moored at Wayrest's quay, 2.3 km away to the east.");
        let s = Ship { place: Where::Here, metres: Some(40.0), ..Ship::default() };
        assert_eq!(where_words(&s).1, "Lying 40 m away.");
        assert_eq!(refit_line(&[("rigging".into(), 1), ("hold".into(), 2)]).unwrap(), "Hold II · Rigging I");
        assert_eq!(refit_line(&[]), None);
    }
}
