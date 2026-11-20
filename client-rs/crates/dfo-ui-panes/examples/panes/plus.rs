//! The Plus (DOM) windows' shots.
use dfo_ui::Quads;
use dfo_ui_panes::arena::{self, ArenaModel, ArenaWindow, ArenaWords, Banner, BoutCard, Fighter, Header};
use dfo_ui_panes::gambit::*;

use crate::Ctx;

type R = Result<(), Box<dyn std::error::Error>>;

pub fn shots(ctx: &mut Ctx) -> R {
    if ctx.wants("gambit") {
        let m = gambit_setup();
        let mut q = Quads::new();
        let v = ctx.view();
        GambitPanel::default().sheet(&v, &m, &NoFaces).draw(&ctx.kit, &ctx.fonts, &mut q);
        ctx.save("gambit", &q)?;
    }
    if ctx.wants("arena") {
        let m = arena_bouts();
        let mut q = Quads::new();
        let v = ctx.view();
        ArenaWindow::default().sheet(&v, &m, &ArenaWords::default()).draw(&ctx.kit, &ctx.fonts, &mut q);
        ctx.save("arena", &q)?;
    }
    if ctx.wants("deckplan") {
        deckplan(ctx)?;
    }
    Ok(())
}

/// The same model as conformance/shots/uib/panes-gambit.js.
fn gambit_setup() -> GambitModel {
    GambitModel {
        phase: Phase::Setup,
        what: "A war of pieces on a tavern table: your army against a regular's.".into(),
        title: "King's Gambit".into(),
        message: "Choose a regular to play against.".into(),
        guide: Fold { open: false, head: "How to play".into(), paras: vec![] },
        words: Fold { open: false, head: "Words".into(), paras: vec![] },
        setup: Some(Setup {
            head_regulars: "Regulars".into(),
            head_stake: "Stake".into(),
            head_crown: "Your crown".into(),
            regulars: vec![Regular {
                i: 0,
                name: "Bram the Wide".into(),
                step: 2,
                tier: "Seasoned".into(),
                chosen: true,
                fields: "Plays a wide army.".into(),
                least: "Stakes at least 40 gold.".into(),
                blurb: "He hums when he is winning.".into(),
                night: "He can lose 300 gold more tonight.".into(),
            }],
            crowns: vec![
                Crown { key: "daggerfall".into(), i: 0, name: "Daggerfall".into(), chosen: true },
                Crown { key: "wayrest".into(), i: 1, name: "Wayrest".into(), chosen: false },
            ],
            king_line: "Your King leads your army. If he falls, you lose.".into(),
            ..Setup::default()
        }),
        actions: vec![
            Act { id: "next".into(), label: "Next".into(), enabled: true, kind: Kind::Primary, ..Act::default() },
            Act { id: "holdem".into(), label: "Hold'em".into(), enabled: true, ..Act::default() },
            Act { id: "stand".into(), label: "Stand up".into(), enabled: true, kind: Kind::Quiet, ..Act::default() },
        ],
        ..GambitModel::default()
    }
}

/// The same board as conformance/shots/uib/panes-arena.js.
fn arena_bouts() -> ArenaModel {
    let act = |a: &str, l: &str| arena::Act { act: a.into(), label: l.into(), ..arena::Act::default() };
    let fighter = |name: &str, banner, billing: &str, kind: &str, record: &str, odds: &str, favourite| Fighter {
        name: name.into(),
        banner,
        billing: billing.into(),
        kind: kind.into(),
        record: record.into(),
        odds: odds.into(),
        favourite,
    };
    ArenaModel {
        header: Header {
            season: "Season of the Frost Moon".into(),
            name: "Rhea".into(),
            banner: Banner::Red,
            record: "3 won, 1 lost".into(),
            ..Header::default()
        },
        bouts: vec![
            BoutCard {
                kind: "exhibition".into(),
                title: "Exhibition at 14:00".into(),
                state: "Betting open".into(),
                hour: 14,
                fighters: vec![
                    fighter("Ulfgar", Banner::Red, "The Hammer of Wayrest", "Nord warrior", "7-2", "2:1", true),
                    fighter("Sela", Banner::Blue, "Quick of Sentinel", "Redguard blade", "4-4", "1:2", false),
                ],
                wager: Some("Pick a side and a stake.".into()),
                stakes: vec![10, 50, 100],
                acts: vec![act("watch", "Watch"), act("wager", "Wager")],
                ..BoutCard::default()
            },
            BoutCard {
                kind: "ladder".into(),
                title: "Your next fight".into(),
                state: "Tier 1".into(),
                opponents: Some("Two goblins and a rat.".into()),
                lines: vec!["Win three to face the champion.".into()],
                acts: vec![act("fight", "Fight")],
                ..BoutCard::default()
            },
        ],
        ..ArenaModel::default()
    }
}

/// The same deck and fittings as conformance/shots/uib/panes-deckplan.js, the chest taken up.
fn deckplan(ctx: &mut Ctx) -> R {
    use dfo_scene::naval::deck_fittings::Fitting;
    use dfo_ui_panes::deckplan::*;
    let (nx, nz) = (8usize, 24usize);
    let mut y = vec![0.0; nx * nz];
    for k in 0..nz {
        for i in 0..nx {
            let lost = if k >= 18 { (k - 18) / 2 + 1 } else { 0 };
            let edge = if i == 0 || i == nx - 1 { 0.2 } else { 0.0 };
            y[k * nx + i] = if i < lost || i >= nx - lost { f64::NAN } else { 1.0 + k as f64 * 0.05 + edge };
        }
    }
    let deck = DeckGrid { nx, nz, cell: 0.5, min_x: -2.0, min_z: -6.0, y };
    let fit = |m, x, z, yaw| Fitting { m, x, z, yaw };
    let words = DeckWords::default();
    let mut win =
        DeckPlanWindow::new(vec![fit(41815, -1.0, -3.0, 0), fit(41811, 0.5, 0.0, 2), fit(41816, 1.0, 3.5, 4)], &words);
    let foot: Footprint = &|m| Some(if m == 41811 { [1.0, 0.6] } else { [0.8, 0.8] });
    let v = ctx.view();
    let pr = DeckPlanWindow::plan_rect(&v);
    let view = PlanView::new(&deck, pr.w, pr.h);
    let (sx, sy) = view.to_screen(0.5, 0.0);
    win.press(&view, sx, sy, foot, &|_, _| None, &words);
    win.drop_drag();
    let canvas = paint(&deck, &view, &win, foot, pr.w.round() as u32, pr.h.round() as u32);
    let tex = ctx.upload(&canvas.image());
    let v = ctx.view();
    let mut q = Quads::new();
    win.sheet(&v, Some(tex), &view, "Sea Wren", &words).draw(&ctx.kit, &ctx.fonts, &mut q);
    ctx.save("deckplan", &q)
}
