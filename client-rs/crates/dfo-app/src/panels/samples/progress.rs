//! Offline sample state for the DFO windows, from the crate's own example (examples/progress.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use dfo_ui::Quads;
use dfo_ui_systems::bounty::*;
use dfo_ui_systems::growth::*;
use dfo_ui_systems::ketch::*;
use dfo_ui_systems::legacy::*;
use dfo_ui_systems::questlines::*;
use dfo_ui_systems::revenant::*;
use dfo_ui_systems::starfall::*;
use dfo_ui_systems::superdungeon::*;

pub fn posting(i: u32, title: &str, foes: &str) -> Posting {
    Posting {
        id: format!("p{i}"),
        slot_key: format!("s{i}"),
        title: title.into(),
        tier: 2,
        tier_label: "Tier 2: levels 10 to 19".into(),
        count: 6,
        foes: foes.into(),
        far: "north-east".into(),
        gold: 1200,
        story:
            "The wolves came down from the hills at the new moon. Three shepherds are gone, and the flocks with them."
                .into(),
        poster: "Halbert, the reeve".into(),
        map_line: "Their den lies north-east of Daggerfall, two days' walk.".into(),
        item: ItemRule { condition: 0.75, magic: true },
        town: "Daggerfall".into(),
        ..Default::default()
    }
}

pub struct Board;
impl BountyState for Board {
    fn town(&self) -> String {
        "Daggerfall".into()
    }
    fn rows(&self) -> Vec<NoticeRow> {
        vec![
            NoticeRow {
                posting: posting(1, "Wolves at the Fold", "Wolves"),
                mates: vec!["Ysolda".into()],
                ..Default::default()
            },
            NoticeRow {
                posting: posting(2, "Rats in the Cellars", "Giant Rats"),
                state: NoticeState::Held,
                held: Some(Held {
                    id: "h2".into(),
                    posting: posting(2, "Rats in the Cellars", "Giant Rats"),
                    killed: 2,
                    left: 300.0,
                    ..Default::default()
                }),
                ..Default::default()
            },
            NoticeRow {
                posting: posting(3, "The Barrow Dead", "Skeletons"),
                state: NoticeState::Paid,
                ..Default::default()
            },
        ]
    }
    fn held(&self) -> Vec<Held> {
        vec![Held {
            id: "h2".into(),
            posting: posting(2, "Rats in the Cellars", "Giant Rats"),
            killed: 2,
            left: 300.0,
            ..Default::default()
        }]
    }
    fn next_day_in(&self) -> f64 {
        185.0
    }
    fn in_party(&self) -> bool {
        true
    }
    fn rank(&self) -> Option<Rank> {
        Some(Rank {
            rung: "stalker".into(),
            clears: 52,
            region: Some(7),
            next: Some(("slayer".into(), 100)),
            from: 40,
            ..Default::default()
        })
    }
    fn mark(&self) -> Option<MarkNotice> {
        Some(MarkNotice {
            posting: Posting { title: "Grushnak the Hollow".into(), ..posting(9, "", "") },
            traits: vec!["Ironhide".into(), "Swift".into()],
            ..Default::default()
        })
    }
}

pub struct Journal;
impl QlJournalState for Journal {
    fn entries(&self) -> Vec<QlEntry> {
        let piece = |n: &str, tier: &str, kind: &str| Piece {
            name: n.into(),
            tier: tier.into(),
            kind: kind.into(),
            stat: "Damage 4-12 \u{b7} One-handed \u{b7} 6.5 kg".into(),
            lines: vec!["+5 Strength".into()],
            ..Default::default()
        };
        vec![
            QlEntry::Offer(Offer {
                id: "o1".into(),
                title: "The Rusty Relic".into(),
                pieces: vec![
                    piece("Dwarven Longsword", "rare", "weapon"),
                    piece("Elven Cuirass", "magic", "armor"),
                    piece("Ruby Amulet", "magic", "jewel"),
                ],
            }),
            QlEntry::Line {
                title: "The Underking's Shadow".into(),
                line: QlLine {
                    lead: "Old bones stir under Wayrest. A scholar wants to know why.".into(),
                    giver: "Magister Aleth".into(),
                    state: "running".into(),
                    steps: vec![
                        Step {
                            title: "The Scholar's Letter".into(),
                            state: "done".into(),
                            outcome: Some("You brought the letter back unopened.".into()),
                            ..Default::default()
                        },
                        Step {
                            title: "Into the Barrow".into(),
                            state: "current".into(),
                            witnessed: true,
                            ..Default::default()
                        },
                        Step { title: "The Last Seal".into(), state: "next".into(), ..Default::default() },
                    ],
                    honour: Some("Barrow-Warden".into()),
                    ..Default::default()
                },
            },
        ]
    }
}

pub struct Rvn;
impl RevenantsState for Rvn {
    fn revenants(&self) -> Vec<Revenant> {
        vec![
            Revenant {
                name: "Grushnak the Twice-Risen".into(),
                rank: 3,
                kind: "Orc Warlord".into(),
                trait_word: Some("brutal".into()),
                elite: true,
                mood: Some(("Proud".into(), "It fights to be seen, and hates to be ignored.".into())),
                kills: 2,
                escapes: 1,
                due_at: 1440.0 * 42.0,
                lair: Some("Castle Grimhold".into()),
                lair_known: true,
                scars: vec!["fire".into(), "blade".into()],
                learned: vec!["mailed".into(), "fireproof".into()],
                took: vec!["Dwarven Longsword".into()],
                wrath: 2,
                weak_known: 1,
                weak_hint: Some("Something in the cold".into()),
                rule_lines: vec![
                    "Its will must be broken. Strike its weakness, stagger it, or evade its blow at the last moment."
                        .into(),
                ],
                history: vec![("slew".into(), None, false, 1440.0 * 38.0), ("fled".into(), None, true, 1440.0 * 39.5)],
                ..Default::default()
            },
            Revenant {
                name: "Vel the Quiet".into(),
                rank: 1,
                kind: "Nightblade".into(),
                sworn: Some(("with".into(), Some((62, "Steady".into())))),
                ..Default::default()
            },
            Revenant {
                name: "Old Harrow".into(),
                rank: 2,
                kind: "Skeleton".into(),
                defeated: true,
                fate: Some("executed".into()),
                defeated_at: Some(1440.0 * 30.0),
                ..Default::default()
            },
        ]
    }
    fn now(&self) -> f64 {
        1440.0 * 40.0
    }
    fn held(&self) -> bool {
        false
    }
    fn on(&self) -> bool {
        true
    }
}

pub struct Grow;
impl GrowthState for Grow {
    fn sections(&self) -> Vec<Section> {
        SECTIONS.to_vec()
    }
    fn due(&self, s: Section) -> u32 {
        match s {
            Section::Level => 1,
            Section::Specs => 1,
            _ => 0,
        }
    }
    fn level(&self) -> LevelFacts {
        LevelFacts { level: 22, owed: true, level_cap: 45, ..Default::default() }
    }
    fn firmament_online(&self) -> bool {
        false
    }
    fn spec_model(&self) -> SpecModel {
        let st = |n: &str, v: i32, state: SkillState| SkillStand {
            name: n.into(),
            value: v,
            group: Some("major".into()),
            mastered: state == SkillState::Mastered,
            state,
        };
        let path = |id: &str, name: &str, pair: &str, state: PathState, a: SkillStand, b: SkillStand| SpecPath {
            id: id.into(),
            name: name.into(),
            pair_text: pair.into(),
            pair: vec![a, b],
            state,
            passive: ("Kindling".into(), "Your fire spells cost 10% less.".into()),
            signature: Signature {
                spell: true,
                name: "Pyre".into(),
                text: "A column of fire at the target.".into(),
                lines: vec!["Target at range - Fire".into()],
            },
        };
        SpecModel {
            master_on: true,
            switchable: true,
            families: vec![
                FamilyModel {
                    id: Family::Arcane,
                    open: 1,
                    possible: true,
                    class_possible: true,
                    skills: vec![
                        st("Destruction", 100, SkillState::Mastered),
                        st("Alteration", 100, SkillState::Mastered),
                        st("Illusion", 64, SkillState::Climb),
                    ],
                    paths: vec![
                        path(
                            "pyro",
                            "Pyromancer",
                            "Destruction + Alteration",
                            PathState::Open,
                            st("Destruction", 100, SkillState::Mastered),
                            st("Alteration", 100, SkillState::Mastered),
                        ),
                        path(
                            "mirage",
                            "Mirage",
                            "Illusion + Alteration",
                            PathState::Reach,
                            st("Illusion", 64, SkillState::Climb),
                            st("Alteration", 100, SkillState::Mastered),
                        ),
                        path(
                            "void",
                            "Voidcaller",
                            "Mysticism + Thaumaturgy",
                            PathState::Never,
                            st("Mysticism", 10, SkillState::Misc),
                            st("Thaumaturgy", 5, SkillState::Misc),
                        ),
                    ],
                    ..Default::default()
                },
                FamilyModel { id: Family::Martial, possible: true, class_possible: true, ..Default::default() },
            ],
            swap_out: vec![(1, "Etiquette".into()), (2, "Streetwise".into())],
            swap_in: vec![(30, "Mysticism".into())],
        }
    }
    fn swap_pick(&self, _out: u32, _inn: u32) -> SwapPick {
        SwapPick { refusal: Some("You need 100,000 gold.".into()), warns: vec![] }
    }
}
