//! `cargo run -p dfo-ui-systems --example progress -- <out-dir> <version>`: the progress screens with sample state,
//! drawn offscreen as `<out-dir>/sysui-prog-<screen>-<version>.png`: the bounty board and the payday notice, the
//! questline journal, the revenants page, cards and fate, the Growth tab, the founding question and the Succession,
//! and the HUD's boss bars, star tracker, ketch tracker, marks card and title card. Needs ARENA2.
mod common;

use common::{Shots, H, W};
use dfo_ui::Quads;
use dfo_ui_systems::bounty::*;
use dfo_ui_systems::growth::*;
use dfo_ui_systems::ketch::*;
use dfo_ui_systems::legacy::*;
use dfo_ui_systems::questlines::*;
use dfo_ui_systems::revenant::*;
use dfo_ui_systems::starfall::*;
use dfo_ui_systems::superdungeon::*;

fn posting(i: u32, title: &str, foes: &str) -> Posting {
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

struct Board;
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

struct Journal;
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

struct Rvn;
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

struct Grow;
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = Shots::new()?;
    let ver = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let (w, h) = (W as f64, H as f64);
    let f = &shots.f3;
    let mut out: Vec<(&str, Quads)> = Vec::new();
    let mut q = Quads::new();

    let mut board = BountyBoard::default();
    board.draw(&mut q, &Board, w, h, f);
    out.push(("bounty", std::mem::take(&mut q)));
    let mut board = BountyBoard::default();
    board.picked = Picked::Mark;
    board.draw(&mut q, &Board, w, h, f);
    out.push(("bounty-mark", std::mem::take(&mut q)));
    let notice = PaydayNotice {
        title: "Bounty paid".into(),
        heading: "Wolves at the Fold".into(),
        story: "The reeve counts the pelts and nods. The fold is quiet again.".into(),
        by_mate: Some("Ysolda".into()),
        gold: 1200,
        item: "Steel Longsword".into(),
        tier: "Magic".into(),
        condition: "lightly worn".into(),
    };
    PaydayWindow::default().draw(&mut q, &notice, w, h, f);
    out.push(("payday", std::mem::take(&mut q)));

    QlJournal::default().draw(&mut q, &Journal, w, h, f);
    out.push(("ql-offer", std::mem::take(&mut q)));
    let mut j = QlJournal::default();
    j.picked = 1;
    j.draw(&mut q, &Journal, w, h, f);
    out.push(("ql-line", std::mem::take(&mut q)));

    RevenantsPage::default().draw(&mut q, &Rvn, w, h, f);
    out.push(("revenants", std::mem::take(&mut q)));
    let mut cards = RevenantCards::default();
    cards.show(
        VoiceEvent {
            kind: "taunt".into(),
            kicker: "A revenant returns".into(),
            name: "Grushnak the Twice-Risen".into(),
            rank: 3,
            mood: Some("Proud".into()),
            speech: Some("I remember your face, little thief.".into()),
            body: Some("It is hunting you.".into()),
            ..Default::default()
        },
        true,
    );
    cards.draw(&mut q, w, h, f);
    out.push(("revenant-card", std::mem::take(&mut q)));
    let fate = Fate {
        name: "Grushnak the Twice-Risen".into(),
        sub: "Rank III \u{b7} Orc Warlord".into(),
        speech: Some("Finish it, then. Or let me go.".into()),
        options: vec![
            FateOption {
                id: "kill".into(),
                title: "Execute".into(),
                label: "Kill".into(),
                detail: "It dies for good. You take its trophy.".into(),
                key: "K".into(),
                confirm: "Execute Grushnak?".into(),
                verb: "Execute".into(),
                disabled: false,
            },
            FateOption {
                id: "spare".into(),
                title: "Spare".into(),
                label: "Spare".into(),
                detail: "It swears to you and fights at your side.".into(),
                key: "S".into(),
                confirm: "Spare Grushnak?".into(),
                verb: "Spare".into(),
                disabled: false,
            },
        ],
        ..Default::default()
    };
    let mut fw = FateWindow::default();
    fw.picked = Some("kill".into());
    fw.draw(&mut q, &fate, w, h, f);
    out.push(("fate", std::mem::take(&mut q)));

    GrowthTab::new("growth").draw(&mut q, &Grow, w, h, f);
    out.push(("growth-level", std::mem::take(&mut q)));
    let mut g = GrowthTab::new("specs:arcane");
    let font = &shots.f3;
    g.draw(&mut q, &Grow, w, h, font);
    out.push(("growth-specs", std::mem::take(&mut q)));

    let opts = legacy_model_options(true, 0.2);
    ModelChoice::default().draw(&mut q, &opts, true, w, h, f);
    out.push(("legacy-choice", std::mem::take(&mut q)));
    let succ = Succession {
        title: "Your line goes on".into(),
        lines: vec!["Sir Aldric has died.".into(), "Choose who carries the name now.".into()],
        choices: vec![
            Heir {
                key: "a".into(),
                name: "Maren".into(),
                sub: "Daughter, 19".into(),
                act: "Play as Maren".into(),
                confirm: Some("Yes - play as Maren".into()),
                ..Default::default()
            },
            Heir {
                key: "b".into(),
                name: "Tobin".into(),
                sub: "Son, 12".into(),
                act: "Play as Tobin".into(),
                why: Some("Too young to take up the name.".into()),
                ..Default::default()
            },
        ],
        end: Some(("End the line".into(), "Click again to end the line".into())),
        ..Default::default()
    };
    SuccessionWindow::default().draw(&mut q, &succ, w, h, f);
    out.push(("succession", std::mem::take(&mut q)));

    let now = 100_000.0;
    let fight = RemnantFight {
        fi: 1,
        h: 620.0,
        m: 1000.0,
        ph: 1,
        n: 5,
        ends: now + 200_000.0,
        pair_ms: 10_000.0,
        rem: Some(Blow {
            name: "Stomp".into(),
            key: "stomp".into(),
            at: now + 1000.0,
            windup: 2000.0,
            ..Default::default()
        }),
        ..Default::default()
    };
    draw_boss_bar(&mut q, &remnant_bar_model(&fight, now).unwrap(), w, h, f);
    out.push(("bar-remnant", std::mem::take(&mut q)));
    let master = StarMaster {
        name: "Vexis the Witch-Mother".into(),
        hp: 50.0,
        max: 100.0,
        circle: 2,
        her: true,
        defenders: 3,
        ..Default::default()
    };
    draw_boss_bar(&mut q, &star_bar_model(&master, now), w, h, f);
    let tracker = StarTracker {
        title: "Fallen Star".into(),
        near: "Near Wayrest".into(),
        coven: "Wave 2 of 3".into(),
        phase: "The coven gathers".into(),
        light: 0.6,
        left: "12:30 left".into(),
        ..Default::default()
    };
    draw_star_tracker(&mut q, &tracker, 30.0, w, h, f);
    out.push(("star", std::mem::take(&mut q)));
    let ws = WardenFight {
        fi: 1,
        h: 50.0,
        m: 100.0,
        ph: 3,
        forks: Some((2, 4, now + 9000.0)),
        forks_close_ms: 2000.0,
        blows: vec![KtBlow {
            key: "song".into(),
            name: "Keel-Song".into(),
            at: now + 9000.0,
            windup: 18_000.0,
            ..Default::default()
        }],
        ends: now + 200_000.0,
        n: 2,
        name: "The Tonal Warden".into(),
        phase_name: "The Last Note".into(),
        ..Default::default()
    };
    draw_boss_bar(&mut q, &warden_bar_model(&ws, now, f64::INFINITY).unwrap(), w, h, f);
    let kv = KetchView {
        stage: KtStage::Bridge,
        stage_name: "The Bridge".into(),
        warden: Some(WardenTrack { ph: 3, forks: Some(2), ..Default::default() }),
        crew: 5,
        left_ms: 200_000.0,
        when: "3:20".into(),
        ..Default::default()
    };
    draw_ketch_hud(&mut q, &ketch_hud_model(&kv, true), w, h, f);
    out.push(("ketch", std::mem::take(&mut q)));
    let aspect = SdMark {
        id: "sentinel".into(),
        name: "The Sentinel's Brass".into(),
        tip: sd_aspect_tip("fire", "sentinel"),
        ..Default::default()
    };
    let trials =
        [SdMark { id: "short".into(), name: "Short".into(), tip: sd_mark_tip("short").into(), ..Default::default() }];
    draw_marks_card(&mut q, "Sentinel", &aspect, &trials, w, h, f);
    let card = TitleCard {
        kicker: "The Abyss Dungeon".into(),
        main: "The Shattered Hour".into(),
        sub: sd_ending_epithet("Sentinel"),
        alpha: 1.0,
        color: None,
    };
    draw_title_card(&mut q, &card, w, h, f);
    out.push(("sd-cards", std::mem::take(&mut q)));

    for (name, quads) in out {
        shots.save(&format!("sysui-prog-{name}-{ver}"), &quads)?;
    }
    Ok(())
}
