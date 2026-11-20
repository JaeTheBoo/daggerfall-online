//! The Plus (DOM) windows' shots.
use dfo_ui::Quads;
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
