//! Offline sample state for the DFO windows, from the crate's own example (examples/gate.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use dfo_ui::Quads;
use dfo_ui_world::elitegates as eg;
use dfo_ui_world::firmament::{FirmEdge, FirmNode, FirmamentState, FirmamentWindow, NodeKind, StatLine, Tip};
use dfo_ui_world::gate as g;

/// A dim ground under the overlays, as the 3D frame would be.
pub fn ground(q: &mut Quads, hud: g::Hud) {
    hud.rect(q, 0.0, 0.0, hud.w, hud.h, [0.18, 0.2, 0.22, 1.0]);
    hud.rect(q, 0.0, hud.h * 0.55, hud.w, hud.h * 0.45, [0.12, 0.1, 0.08, 1.0]);
}

pub struct Boards;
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

pub struct Start;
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

pub struct Sky {
    pub nodes: Vec<FirmNode>,
    pub edges: Vec<FirmEdge>,
}

impl Sky {
    pub fn new() -> Sky {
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
