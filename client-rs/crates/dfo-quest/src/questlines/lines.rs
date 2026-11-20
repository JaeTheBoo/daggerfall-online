//! The questlines (`qlLines.js`) and what the account service pays each (`net/questlineClaims.js`): data, read by
//! id. A line's words are the window's; this keeps each line's and step's English title, which the host translates
//! by its key (`ql.line.<id>`, `ql.step.<QUEST>`).

/// What a step's deed needs (`LineNeed`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Need {
    /// Loot rarity on.
    LootRarity,
    /// The King's Gambit on.
    KingsGambit,
    /// Naval combat on.
    Naval,
    /// The Renown a revenant comes at.
    Renown,
    /// The Starfall running.
    Starfall,
}

/// A line's step: its quest and title.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The step's quest.
    pub quest: &'static str,
    /// Its English title.
    pub title: &'static str,
    /// What its deed needs.
    pub needs: &'static [Need],
}

/// When a line opens (`LineOpens`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Opens {
    /// The character's level at least.
    pub level: Option<i64>,
    /// Another line done first.
    pub after: Option<&'static str>,
    /// Only where the account service answers.
    pub online: bool,
    /// A registered account.
    pub account: bool,
    /// A seasonal line's event.
    pub event: Option<Need>,
}

/// A questline.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// Its id.
    pub id: &'static str,
    /// `cycle`, `hour`, `coil`, `ketch`, `intro` or `festival`.
    pub group: &'static str,
    /// Its tier.
    pub tier: i64,
    /// Where it is posted besides the Quests tab.
    pub post: Option<&'static str>,
    /// Its English title.
    pub title: &'static str,
    /// When it opens.
    pub opens: Opens,
    /// Its steps.
    pub steps: &'static [Step],
}

const fn s(quest: &'static str, title: &'static str) -> Step {
    Step {
        quest,
        title,
        needs: &[],
    }
}
const fn sn(quest: &'static str, title: &'static str, needs: &'static [Need]) -> Step {
    Step {
        quest,
        title,
        needs,
    }
}
const fn o(level: Option<i64>, after: Option<&'static str>, online: bool, account: bool) -> Opens {
    Opens {
        level,
        after,
        online,
        account,
        event: None,
    }
}

/// The lines, in the window's order (`QL_LINES`).
pub const QL_LINES: [Line; 15] = [
    Line {
        id: "burningDoors",
        group: "cycle",
        tier: 3,
        post: Some("magery"),
        title: "The Burning Doors",
        opens: o(Some(10), None, true, true),
        steps: &[
            s("QLBD01", "A Letter from Wayrest"),
            s("QLBD02", "The Faithful"),
            s("QLBD03", "Breaking the Rite"),
            s("QLBD04", "Through the Burning Door"),
            s("QLBD05", "The Caged Broker"),
        ],
    },
    Line {
        id: "covensHoard",
        group: "cycle",
        tier: 3,
        post: Some("magery"),
        title: "The Covens\u{2019} Hoard",
        opens: o(None, Some("burningDoors"), true, true),
        steps: &[
            s("QLCH01", "Gold-Lit"),
            s("QLCH02", "The Lieutenant"),
            s("QLCH03", "What the Key Opens"),
        ],
    },
    Line {
        id: "weirRoad",
        group: "cycle",
        tier: 4,
        post: Some("tavern"),
        title: "The Weir Road",
        opens: o(None, Some("covensHoard"), true, true),
        steps: &[
            s("QLWR01", "The Weir Gate"),
            s("QLWR02", "The Torn Halls"),
            s("QLWR03", "A Warrior Duke"),
            s("QLWR04", "The Battlemage\u{2019}s Account"),
        ],
    },
    Line {
        id: "hourThatWasNot",
        group: "hour",
        tier: 4,
        post: Some("temple"),
        title: "The Hour That Was Not",
        opens: o(Some(12), None, true, true),
        steps: &[
            s("QLHR01", "Brass at Dusk"),
            s("QLHR02", "The Orrery of Endings"),
        ],
    },
    Line {
        id: "skyKetch",
        group: "ketch",
        tier: 4,
        post: Some("tavern"),
        title: "The Sky-Ketch",
        opens: o(Some(12), None, true, true),
        steps: &[
            s("QLSK01", "The Ketch That Never Lands"),
            s("QLSK02", "The Starved Engine"),
            s("QLSK03", "The Tonal Warden"),
            s("QLSK04", "What the Lodestone Answers"),
        ],
    },
    Line {
        id: "oldCoil",
        group: "coil",
        tier: 3,
        post: Some("tavern"),
        title: "The Old Coil",
        opens: o(Some(8), None, true, true),
        steps: &[
            s("QLOC01", "The Sailors\u{2019} Tale"),
            s("QLOC02", "The Packet Lanes"),
            s("QLOC03", "The Shed Skin"),
        ],
    },
    Line {
        id: "thirteenthFrostfall",
        group: "festival",
        tier: 3,
        post: None,
        title: "The Thirteenth of Frostfall",
        opens: Opens {
            level: Some(6),
            after: None,
            online: true,
            account: true,
            event: Some(Need::Starfall),
        },
        steps: &[
            sn("QLTF01", "Music in the Woods", &[Need::Starfall]),
            s("QLTF02", "The Coven on the Bluff"),
            sn("QLTF03", "Three Stars", &[Need::Starfall]),
            s("QLTF04", "What the Thread Is Worth"),
        ],
    },
    Line {
        id: "introCrafts",
        group: "intro",
        tier: 1,
        post: Some("board"),
        title: "The Court Crafter",
        opens: o(Some(2), None, true, true),
        steps: &[
            s("QLIP01", "Of Rod and Root"),
            s("QLIP02", "Ore and Timber"),
            s("QLIP03", "Made by Hand"),
        ],
    },
    Line {
        id: "introGear",
        group: "intro",
        tier: 1,
        post: Some("board"),
        title: "The Smith\u{2019}s Secrets",
        opens: o(Some(4), None, false, false),
        steps: &[
            sn("QLIG01", "A Stone in the Setting", &[Need::LootRarity]),
            sn("QLIG02", "Tempered Again", &[Need::LootRarity]),
        ],
    },
    Line {
        id: "introSea",
        group: "intro",
        tier: 2,
        post: Some("board"),
        title: "The Harbormaster\u{2019}s Word",
        opens: o(Some(5), None, false, false),
        steps: &[
            sn("QLIS01", "Under Sail", &[Need::Naval]),
            sn("QLIS02", "A Hold Full", &[Need::Naval]),
            sn("QLIS03", "Strike Your Colors", &[Need::Naval]),
        ],
    },
    Line {
        id: "introRoad",
        group: "intro",
        tier: 1,
        post: Some("board"),
        title: "The Merchant\u{2019}s Road",
        opens: o(Some(3), None, false, false),
        steps: &[
            s("QLIR01", "A Wagon\u{2019}s Load"),
            s("QLIR02", "The Long Haul"),
        ],
    },
    Line {
        id: "introTables",
        group: "intro",
        tier: 1,
        post: Some("board"),
        title: "A Seat at the Table",
        opens: o(Some(2), None, false, false),
        steps: &[
            s("QLIT01", "A Hand of Cards"),
            sn("QLIT02", "The King\u{2019}s Gambit", &[Need::KingsGambit]),
        ],
    },
    Line {
        id: "introArena",
        group: "intro",
        tier: 2,
        post: Some("board"),
        title: "The Herald\u{2019}s Call",
        opens: o(Some(6), None, true, false),
        steps: &[
            s("QLIA01", "First Blood"),
            s("QLIA02", "A Name in the Sand"),
        ],
    },
    Line {
        id: "introBay",
        group: "intro",
        tier: 2,
        post: Some("board"),
        title: "The Bay\u{2019}s Troubles",
        opens: o(Some(6), None, true, false),
        steps: &[
            s("QLIW01", "Raiders at the Gate"),
            sn("QLIW02", "The Kneeling Dead", &[Need::Renown]),
        ],
    },
    Line {
        id: "introFirmament",
        group: "intro",
        tier: 1,
        post: Some("board"),
        title: "Written in the Stars",
        opens: o(Some(3), None, true, false),
        steps: &[
            s("QLIF01", "The First Star"),
            s("QLIF02", "A Constellation of Your Own"),
        ],
    },
];

/// `lineById`.
pub fn line_by_id(id: &str) -> Option<&'static Line> {
    QL_LINES.iter().find(|l| l.id == id)
}

/// `lineStepOf`: the line and step a quest is.
pub fn line_step_of(quest_name: &str) -> Option<(&'static Line, usize)> {
    let up = quest_name.to_uppercase();
    QL_LINES
        .iter()
        .find_map(|l| l.steps.iter().position(|s| s.quest == up).map(|i| (l, i)))
}

/// What the service pays a line (`QL_SERVICE_LINES`): its witnessed steps, its title and step, the key's step.
#[derive(Clone, Copy, Debug)]
pub struct ServiceLine {
    /// The line.
    pub id: &'static str,
    /// Each witnessed step and its witness kind.
    pub witness: &'static [(usize, &'static str)],
    /// The title it pays.
    pub title: &'static str,
    /// The step that pays it.
    pub title_at: usize,
    /// The key's step, if it pays one.
    pub key_at: Option<usize>,
}

/// The lines the service pays.
pub const QL_SERVICE_LINES: [ServiceLine; 7] = [
    ServiceLine {
        id: "burningDoors",
        witness: &[(2, "rite"), (3, "breach")],
        title: "doorwarden",
        title_at: 3,
        key_at: None,
    },
    ServiceLine {
        id: "covensHoard",
        witness: &[],
        title: "covenbane",
        title_at: 2,
        key_at: Some(2),
    },
    ServiceLine {
        id: "weirRoad",
        witness: &[(0, "redoubt"), (1, "redoubts3"), (2, "valkynaz")],
        title: "weirwalker",
        title_at: 2,
        key_at: None,
    },
    ServiceLine {
        id: "hourThatWasNot",
        witness: &[(1, "hour")],
        title: "hourwitness",
        title_at: 1,
        key_at: None,
    },
    ServiceLine {
        id: "oldCoil",
        witness: &[(2, "serpent")],
        title: "satakalwitness",
        title_at: 2,
        key_at: None,
    },
    ServiceLine {
        id: "thirteenthFrostfall",
        witness: &[(0, "star"), (2, "stars3")],
        title: "starwarden",
        title_at: 2,
        key_at: None,
    },
    ServiceLine {
        id: "skyKetch",
        witness: &[(2, "ketch")],
        title: "skyfarer",
        title_at: 2,
        key_at: None,
    },
];

/// `lineServiceOf`.
pub fn line_service_of(id: &str) -> Option<&'static ServiceLine> {
    QL_SERVICE_LINES.iter().find(|l| l.id == id)
}

/// `witnessOf`: a step's witness kind.
pub fn witness_of(id: &str, step: usize) -> Option<&'static str> {
    line_service_of(id)?
        .witness
        .iter()
        .find(|w| w.0 == step)
        .map(|w| w.1)
}

/// `qlStepClaimed`: the service pays something at this step (a witness, the title, the key).
pub fn ql_step_claimed(id: &str, step: usize) -> bool {
    line_service_of(id).is_some_and(|l| {
        l.witness.iter().any(|w| w.0 == step) || l.title_at == step || l.key_at == Some(step)
    })
}

/// What a line's gate asks (`LineProbe`).
pub trait LineProbe {
    /// The character's level.
    fn level(&self) -> i64;
    /// A line done.
    fn line_done(&self, id: &str) -> bool;
    /// Online.
    fn online(&self) -> bool;
    /// A registered account.
    fn registered(&self) -> bool;
    /// A need holds now.
    fn need(&self, n: Need) -> bool;
}

/// `unmetNeeds`: the needs of step `index` that do not hold now.
pub fn unmet_needs(l: &Line, index: usize, p: &dyn LineProbe) -> Vec<Need> {
    l.steps
        .get(index)
        .map(|s| s.needs.iter().copied().filter(|&n| !p.need(n)).collect())
        .unwrap_or_default()
}

/// `eventHolds`.
pub fn event_holds(l: &Line, p: &dyn LineProbe) -> bool {
    l.opens.event.is_none_or(|e| p.need(e))
}

/// `lineOpens`: the line opens for this player now.
pub fn line_opens(l: &Line, p: &dyn LineProbe) -> bool {
    let o = &l.opens;
    !(o.online && !p.online()
        || o.account && !p.registered()
        || o.level.is_some_and(|lv| p.level() < lv)
        || o.after.is_some_and(|a| !p.line_done(a))
        || !event_holds(l, p))
        && unmet_needs(l, 0, p).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_found_by_quest() {
        assert_eq!(
            line_step_of("qlch02").map(|(l, i)| (l.id, i)),
            Some(("covensHoard", 1))
        );
        assert!(ql_step_claimed("covensHoard", 2) && !ql_step_claimed("covensHoard", 0));
        assert_eq!(witness_of("weirRoad", 1), Some("redoubts3"));
    }
}
