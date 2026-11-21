//! `cargo run -p dfo-ui-world --example gate -- <out-dir> <version>`: the gate's, the Elite Breach's and the
//! Firmament's screens with sample state, drawn offscreen and written as `<out-dir>/worldui-<screen>-<version>.png`.
//! Needs ARENA2 for the classic fonts (`sh tools/fetch-data.sh`).
mod common;

use common::{Shots, H, W};
use dfo_ui::Quads;
use dfo_ui_world::elitegates as eg;
use dfo_ui_world::firmament::{FirmEdge, FirmNode, FirmamentState, FirmamentWindow, NodeKind, StatLine, Tip};
use dfo_ui_world::gate as g;

/// A dim ground under the overlays, as the 3D frame would be.
fn ground(q: &mut Quads, hud: g::Hud) {
    hud.rect(q, 0.0, 0.0, hud.w, hud.h, [0.18, 0.2, 0.22, 1.0]);
    hud.rect(q, 0.0, hud.h * 0.55, hud.w, hud.h * 0.45, [0.12, 0.1, 0.08, 1.0]);
}

struct Boards;
impl eg::BoardState for Boards {
    fn view(&self, tab: &str) -> eg::BoardView {
        let row = |i: usize, who: &str, val: &str| eg::BoardRow {
            rank: format!("{i}."),
            who: who.into(),
            sub: format!("Hall {} - The Upper Halls", 30 - i),
            val: val.into(),
            you: i == 3,
            flame: i == 1,
        };
        eg::BoardView {
            season: eg::board_text::season(Some(4), Some(12)),
            note: String::new(),
            rows: if tab == "deepest" {
                Vec::new()
            } else {
                vec![row(1, "Ann, Bo, Cy", "41:02"), row(2, "Dagny", "44:10"), row(3, "Sir Mcmobdon", "52:47")]
            },
            pinned: None,
            foot: vec![
                eg::board_text::proclamation("The Ashen Tithe", "rests heal less"),
                eg::board_text::best(27, 3167.0),
            ],
        }
    }
}

struct Start;
impl eg::StartState for Start {
    fn model(&self) -> eg::StartModel {
        let d =
            |id: i64, name: &str, line: &str, held: bool| eg::Decree { id, name: name.into(), line: line.into(), held };
        eg::StartModel {
            keys: 2,
            quest_due: true,
            rehearsal: true,
            board: true,
            starts: vec![
                eg::StartTile {
                    ew: 0,
                    name: "Hall 1".into(),
                    band: "The Upper Halls".into(),
                    marks: vec![("Ann".into(), true), ("Bo".into(), true)],
                    missing: vec![],
                },
                eg::StartTile {
                    ew: 2,
                    name: "Redoubt 2".into(),
                    band: "The Halls of the Dead".into(),
                    marks: vec![("Ann".into(), true), ("Bo".into(), false)],
                    missing: vec!["Bo".into()],
                },
            ],
            wager: vec![3],
            families: vec![
                (
                    "blows".into(),
                    "the blows".into(),
                    vec![
                        d(1, "Keen Edges", "Blows strike harder.", false),
                        d(2, "Iron Hide", "Foes take less.", false),
                    ],
                ),
                ("ground".into(), "the ground".into(), vec![d(3, "Ember Floor", "The floor burns.", true)]),
            ],
        }
    }
}

struct Sky {
    nodes: Vec<FirmNode>,
    edges: Vec<FirmEdge>,
}

impl Sky {
    fn new() -> Sky {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let node =
            |key: String, x: f64, y: f64, kind, life, name: &str| FirmNode { key, x, y, kind, life, name: name.into() };
        nodes.push(node("serpent.start".into(), 0.0, 0.0, NodeKind::Start, false, "The Serpent"));
        for s in 0..6 {
            let a = s as f64 / 6.0 * std::f64::consts::TAU;
            let sk = format!("s{s}.start");
            nodes.push(node(sk.clone(), 150.0 * a.cos(), 150.0 * a.sin(), NodeKind::Start, false, "Sign"));
            edges.push(FirmEdge { a: "serpent.start".into(), b: sk.clone(), arc: None });
            let mut prev = sk;
            for (i, (r, kind)) in [
                (245.0, NodeKind::Small),
                (330.0, NodeKind::Small),
                (400.0, NodeKind::Notable),
                (530.0, NodeKind::Small),
                (660.0, NodeKind::Small),
                (800.0, NodeKind::Keystone),
            ]
            .iter()
            .enumerate()
            {
                let k = format!("s{s}.{i}");
                nodes.push(node(k.clone(), r * a.cos(), r * a.sin(), *kind, false, "Star"));
                edges.push(FirmEdge { a: prev.clone(), b: k.clone(), arc: None });
                prev = k;
            }
            for (i, r) in [900.0, 1000.0, 1130.0, 1290.0].iter().enumerate() {
                let k = format!("s{s}.l{i}");
                let kind = if i == 3 { NodeKind::Keystone } else { NodeKind::Small };
                nodes.push(node(k.clone(), r * (a + 0.25).cos(), r * (a + 0.25).sin(), kind, true, "Craft"));
                edges.push(FirmEdge { a: prev.clone(), b: k.clone(), arc: None });
                prev = k;
            }
            let (a1, b1) = (format!("s{s}.2"), format!("s{}.2", (s + 1) % 6));
            edges.push(FirmEdge { a: a1, b: b1, arc: Some((0.0, 0.0, 400.0)) });
        }
        Sky { nodes, edges }
    }
}

impl FirmamentState for Sky {
    fn nodes(&self) -> &[FirmNode] {
        &self.nodes
    }
    fn edges(&self) -> &[FirmEdge] {
        &self.edges
    }
    fn held(&self, key: &str) -> bool {
        ["s0.start", "s0.0", "s0.1", "s0.2"].contains(&key)
    }
    fn choosing_sign(&self) -> bool {
        false
    }
    fn sign_key(&self) -> Option<String> {
        Some("s0.start".into())
    }
    fn path_to(&self, key: &str) -> Vec<String> {
        if key == "s0.4" {
            vec!["s0.3".into(), "s0.4".into()]
        } else {
            vec![key.into()]
        }
    }
    fn refund_takes(&self, key: &str) -> Vec<String> {
        vec![key.into()]
    }
    fn purse(&self) -> (i64, i64, i64, i64) {
        (5, 8, 2, 2)
    }
    fn changes(&self) -> usize {
        3
    }
    fn can_respec(&self) -> bool {
        true
    }
    fn summary(&self) -> (String, String, Vec<StatLine>, Vec<StatLine>) {
        let l = |t: &str, neg| StatLine { text: t.into(), neg, capped: false };
        (
            "The Warrior".into(),
            "Those born under the Warrior are skilled with weapons of all kinds.".into(),
            vec![
                l("+6% weapon damage", false),
                l("+4% damage taken", true),
                StatLine { text: "+30% spell damage".into(), neg: false, capped: true },
            ],
            vec![],
        )
    }
    fn tip(&self, _key: &str) -> Tip {
        Tip {
            name: "Minor star".into(),
            kind: "Combat star \u{b7} The Warrior".into(),
            lines: vec![StatLine { text: "+2% weapon damage".into(), neg: false, capped: false }],
            text: String::new(),
            foot: "Click to learn. Cost: 2 Stars.".into(),
            refused: false,
        }
    }
    fn matches(&self, _query: &str) -> Vec<String> {
        vec!["s2.2".into()]
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: gate <out-dir> <version>")?;
    let ver = args.next().unwrap_or_else(|| "v1".into());
    let mut shots = Shots::new()?;
    let font = shots.font("FONT0003.FNT")?;
    let (w, h) = (W as f64, H as f64);
    let hud = g::Hud::new(w, h);
    let mut out: Vec<(&str, Quads)> = Vec::new();

    // the street banner and the boss's bar
    let mut q = Quads::new();
    ground(&mut q, hud);
    let bar = g::BossBar {
        name: "Mehrunes' Warden".into(),
        title: "Keeper of the Breach".into(),
        epithet: "the Burning".into(),
        epithet_color: Some([1.0, 0.45, 0.15]),
        frac: 0.42,
        marks: vec![0.66, 0.33],
        spent: vec![true, false],
        halves: Some(vec![
            g::BarHalf {
                name: "His Blade".into(),
                frac: 0.6,
                state: "Kneels - 3s".into(),
                kneels: true,
                warded: false,
                color: None,
            },
            g::BarHalf {
                name: "His Flame".into(),
                frac: 0.3,
                state: "Warded".into(),
                kneels: false,
                warded: true,
                color: Some([1.0, 0.55, 0.1]),
            },
        ]),
        chips: vec![
            g::MarkChip { name: "Burning".into(), color: [1.0, 0.45, 0.15] },
            g::MarkChip { name: "Colossal".into(), color: [0.95, 0.85, 0.77] },
        ],
        warded: true,
        fallen: false,
        callout: Some(g::Callout {
            text: "Ground Slam".into(),
            color: [1.0, 0.6, 0.2],
            t: Some(0.6),
            dagon: false,
            aimed: true,
        }),
        wrath: Some(g::boss_text::wrath_in(&g::countdown_text(45_000.0))),
        wrath_near: true,
        fighters: 4,
        reckon_in: Some(g::boss_text::reckon_in("1:10")),
        host: Some(g::boss_text::host(3)),
        alpha: 1.0,
        low: false,
        theme: g::BarTheme::Gate,
    };
    g::draw_boss_bar(&mut q, &font, hud, &bar);
    out.push(("gate-bossbar", q));
    let mut q = Quads::new();
    ground(&mut q, hud);
    g::draw_gate_banner(&mut q, &font, hud, "Oblivion Gate - opens in 3:12", false);
    out.push(("gate-banner", q));

    // the damage chart
    let mut q = Quads::new();
    ground(&mut q, hud);
    let dm: Vec<g::DmRow> = (0..12)
        .map(|i| g::DmRow {
            n: format!("Fighter {i}"),
            l: 30 + i,
            d: 52_000.0 - 3900.0 * i as f64,
            h: 80.0 - i as f64,
            b: 1400.0,
            x: (i % 3) as f64,
            f: (i % 2) as f64,
            a: Some(120.0),
            hl: None,
        })
        .collect();
    let m = g::damage_chart_model(&dm, Some(14), "The Warden", Some("Fighter 11"), 0.0, 5000.0, "Crystals").unwrap();
    g::draw_damage_chart(&mut q, &font, hud, &m);
    out.push(("gate-damagechart", q));

    // his ground, a peril and the title card
    let mut q = Quads::new();
    ground(&mut q, hud);
    let gi = g::GroundIn {
        inside: true,
        ground: "Burning ground".into(),
        color: Some([1.0, 0.4, 0.1]),
        now: 1000.0,
        peril: Some(g::Peril { name: "Meteor".into(), t: 0.7, arrow: Some(60.0), ..g::Peril::default() }),
        ..g::GroundIn::default()
    };
    g::draw_ground_view(&mut q, &font, hud, &g::ground_view_model(&gi).unwrap());
    let beat = g::Beat {
        kind: "wake".into(),
        at: 0.0,
        until: 3000.0,
        kicker: "Phase two".into(),
        main: "He wakes".into(),
        sub: "The ward rises.".into(),
        color: None,
    };
    g::draw_title_card(&mut q, &font, hud, &g::title_card_model(&beat, 1000.0).unwrap());
    out.push(("gate-ground-title", q));

    // the marks card and the veil's label
    let mut q = Quads::new();
    ground(&mut q, hud);
    let row = |id: &str, name: &str, text: &str| g::MarkRow {
        id: id.into(),
        name: name.into(),
        text: text.into(),
        tip: g::mark_tip(id).into(),
        color: None,
    };
    let card = g::MarksCard {
        alpha: g::marks_card_alpha(true, 0.0, 2000.0).unwrap(),
        sub: g::marks_card_sub("The Warden", "Burning"),
        aspect: g::MarkRow {
            color: Some([1.0, 0.45, 0.15]),
            ..row("burning", "Burning", "His blows set the floor alight.")
        },
        element: g::aspect_element("burning").into(),
        trials: vec![
            row("colossal", "Colossal", "His Ground Slam reaches further."),
            row("vengeful", "Vengeful", "He strikes harder as he weakens."),
        ],
        portents: vec![row("x", "Blood Moon", "The night favours him.")],
    };
    g::draw_marks_card(&mut q, &font, hud, &card);
    out.push(("gate-marks", q));
    let mut q = Quads::new();
    ground(&mut q, hud);
    g::draw_veil_label(&mut q, &font, hud, "Hall 6 - The Court", 0.8);
    out.push(("gate-veil", q));

    // the boards
    let mut q = Quads::new();
    let mut board = eg::EgBoardWindow::default();
    board.draw(&mut q, &Boards, w, h, &font);
    out.push(("eg-board", q));

    // the start window, the Wager open
    let mut q = Quads::new();
    let mut start = eg::EgStartWindow::default();
    (start.pick, start.wager_open) = (Some(0), true);
    start.draw(&mut q, &Start, w, h, &font);
    out.push(("eg-start", q));

    // the panel: an offer and a question
    let mut q = Quads::new();
    let pm = eg::PanelModel {
        cards: vec![
            eg::OfferCard {
                key: 1,
                name: "Ember Edge I".into(),
                line: "Blows burn for 3 seconds.".into(),
                accord: "Takes an Accord with Bo's Cinder Ward.".into(),
                completes: String::new(),
            },
            eg::OfferCard {
                key: 2,
                name: "Stone Skin II".into(),
                line: "Take 6% less from blows.".into(),
                accord: String::new(),
                completes: "Completes Bulwark: Bastion.".into(),
            },
        ],
        n: 1,
        surplus: 1,
        asks: vec![eg::Ask {
            q: "ready".into(),
            title: "Ready to descend?".into(),
            line: String::new(),
            opts: vec!["Not yet".into(), "Ready".into()],
            left: 24_000.0,
            mine: Some(1),
            tally: vec![1, 2],
        }],
    };
    eg::EgPanel::default().draw(&mut q, &pm, w, h, &font);
    out.push(("eg-panel", q));

    // the recap
    let mut q = Quads::new();
    let recap = eg::Recap {
        title: "Hall 17 - Redoubt 3 - The Halls of the Dead".into(),
        time: eg::eg_count_text(2_460_000.0),
        why_text: "The company walked home.".into(),
        circles: vec!["Circle 1: + + + + *".into(), "Circle 2: + + x + * (a fall)".into()],
        members: vec![
            eg::RecapMember {
                numeral: "I".into(),
                name: "Ann".into(),
                falls: 0,
                recall: "held".into(),
                left: "home".into(),
                share: Some("52%".into()),
                healed: Some(1200.0),
            },
            eg::RecapMember {
                numeral: "II".into(),
                name: "Bo".into(),
                falls: 1,
                recall: "spent".into(),
                left: "fallen".into(),
                share: Some("48%".into()),
                healed: None,
            },
        ],
        vestiges: vec!["Ember Edge II".into()],
        capstones: vec![],
        accords: vec!["Cinder Pact".into()],
        opened: 3,
        board: eg::eg_board_line("descent", "few", 4),
    };
    eg::EgRecap::default().draw(&mut q, &recap, w, h, &font);
    out.push(("eg-recap", q));

    // the tracker over the world and the Spire's HUD
    let mut q = Quads::new();
    ground(&mut q, hud);
    let co = vec![
        eg::Member {
            sub: "a".into(),
            name: "Ann".into(),
            n: 1,
            alive: true,
            inside: true,
            recall: true,
            ..eg::Member::default()
        },
        eg::Member {
            sub: "b".into(),
            name: "Bo".into(),
            n: 2,
            alive: true,
            inside: true,
            recall: false,
            ..eg::Member::default()
        },
    ];
    let tracker = eg::EgHud {
        kicker: "Elite Breach - The Upper Halls".into(),
        title: "Circle 2 - Hall 3: The Shattered Library".into(),
        count: "Held 14:20".into(),
        count_cls: eg::eg_hud_count_class(false, true, 860_000.0).into(),
        line: "Silence each caster: stand on its plate, or slay it.".into(),
        sub: "Casters left: 2.".into(),
        company: format!("2 of 2 standing\n{}", eg::eg_company_rows(&co)),
        run: "Reliquaries 2 - lumen 40".into(),
        dec: "Decrees: Keen Edges".into(),
        mark: "Fire-touched 4s".into(),
    };
    eg::draw_eg_hud(&mut q, &font, hud, &tracker);
    let spire = eg::SpireHud {
        ff: "desktop".into(),
        chip: Some(eg::CountChip {
            text: "1:45".into(),
            tone: eg::eg_chip_tone(105_000.0).into(),
            held: false,
            seal: false,
        }),
        rel: eg::pres::reliquaries(2),
        standing: eg::pres::standing(2, 3),
        recall: eg::pres::RECALL_SPENT.into(),
        dec: vec!["Keen Edges".into(), "Ember Floor".into()],
        objective: "Close the rifts.".into(),
        progress: "Rifts 1 of 3 closed".into(),
        riddles: String::new(),
        lord: Some(eg::LordBar { name: "Xivkyn Lord".into(), frac: 0.7, phase: "II".into(), ward: true }),
        door: Some(eg::eg_door_marker(0.0, 0.0, 20.0, 4.0, 0.0)),
        touch: eg::eg_touch_buttons(true, false, false, 2500.0),
        ..eg::SpireHud::default()
    };
    eg::SpireHudView::default().draw(&mut q, &font, hud, &spire);
    out.push(("eg-hud-spire", q));

    // the fall
    let mut q = Quads::new();
    ground(&mut q, hud);
    let fall = eg::eg_fall_model(&eg::Fall { at: 0.0, down: false, fin: false, lost: 2 }, 2400.0, false).unwrap();
    eg::draw_eg_fall(&mut q, &font, hud, &fall);
    out.push(("eg-fall", q));
    let mut q = Quads::new();
    ground(&mut q, hud);
    let dither = eg::eg_fall_model(&eg::Fall { at: 0.0, ..eg::Fall::default() }, 3850.0, false).unwrap();
    eg::draw_eg_fall(&mut q, &font, hud, &dither);
    out.push(("eg-fall-dither", q));

    // the Firmament
    let mut q = Quads::new();
    let sky = Sky::new();
    let mut fw = FirmamentWindow::new(w, h);
    let (hx, hy) = fw.to_screen(530.0 * 1.0, 0.0);
    fw.pointer_move(&sky, hx, hy);
    fw.query = "weapon".into();
    let mut up = |img: &dfo_ui::image::UiImage| shots.upload(img);
    fw.draw(&mut q, &font, &sky, &mut up);
    out.push(("firmament", q));

    for (name, quads) in out {
        shots.save(&format!("{dir}/worldui-{name}-{ver}.png"), &quads)?;
    }
    Ok(())
}
