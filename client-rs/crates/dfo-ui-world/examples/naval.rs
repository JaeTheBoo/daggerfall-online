//! `cargo run -p dfo-ui-world --example naval -- <out-dir> <version>`: the sea's screens with sample state (the helm's
//! readout, a taken ship's window, the shipwright's yard and exchange, the Fleet page, the Ether chart), drawn offscreen
//! and written as `<out-dir>/worldui-<screen>-<version>.png`. Needs ARENA2 for the classic fonts.
mod common;

use common::{Shots, H, W};
use dfo_ui::Quads;
use dfo_ui_world::etherchart as ec;
use dfo_ui_world::fleet as fl;
use dfo_ui_world::naval::hud as h;
use dfo_ui_world::naval::plunder as pl;
use dfo_ui_world::naval::yard as yd;

/// A sea and a sky under the overlays, as the 3D frame would be.
fn sea(q: &mut Quads) {
    let m = dfo_ui::native::Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
    dfo_ui::native::draw_rect(q, m, 0.0, 0.0, W as f64, H as f64 * 0.42, [0.32, 0.42, 0.55, 1.0]);
    dfo_ui::native::draw_rect(q, m, 0.0, H as f64 * 0.42, W as f64, H as f64 * 0.58, [0.08, 0.2, 0.3, 1.0]);
}

fn hud_model() -> h::NavalModel {
    let bat = |side: &str, ready: bool, progress: f64| h::Battery {
        side: side.into(),
        gun: "long".into(),
        guns: 6,
        loaded: Some(ready),
        ready,
        progress,
        active: side == "starboard",
        shot: Some("round".into()),
        left: if ready { 0.0 } else { 4.0 },
        ..Default::default()
    };
    h::NavalModel {
        armed: true,
        aiming: true,
        ship: Some(h::OwnShip {
            name: "Wren".into(),
            spirits: Some("steady".into()),
            hull: 0.72,
            sail: Some(0.9),
            crew: Some(0.85),
            stores: 0.6,
            ..Default::default()
        }),
        batteries: vec![
            bat("bow", true, 1.0),
            bat("port", false, 0.4),
            bat("starboard", true, 1.0),
            bat("stern", true, 1.0),
        ],
        aim: Some(h::Aim {
            side: "starboard".into(),
            shot: Some("round".into()),
            range: 180.0,
            max: 260.0,
            ..Default::default()
        }),
        target: Some(h::ShipSeen {
            name: "Sea Hawk".into(),
            state: "afloat".into(),
            faction: "pirate".into(),
            hostile: true,
            class_line: Some("Pirate Brigantine".into()),
            captain: Some("Orla Vane".into()),
            distance: Some(210.0),
            hull: Some(0.45),
            sail: Some(0.7),
            crew: Some(0.6),
            ..Default::default()
        }),
        crown: "Wayrest".into(),
        tally: Some(h::Tally { hits: 4, balls: 6, holed: 3, rig: 1, men: 2 }),
        ..Default::default()
    }
}

fn hud_shot(sh: &mut Shots, font: &dfo_ui::text::Font, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut q = Quads::new();
    sea(&mut q);
    let keys = h::Keys { aim: Some("Mouse1".into()), board: Some("E".into()), brace: Some("C".into()) };
    let t = h::naval_hud_text(&hud_model(), &keys, false);
    let v = h::HudView { w: W as f64, h: H as f64, scale: 1.0 };
    h::draw_naval_hud(&mut q, font, &t, v);
    let tag = |i: usize, name: &str, x: f64, y: f64, d: f64, hostile: bool| h::ShipSeen {
        id: Some(format!("s{i}")),
        name: name.into(),
        state: "afloat".into(),
        faction: "navy".into(),
        hostile,
        line: Some("Navy Cutter".into()),
        bound: Some("bound for Wayrest".into()),
        distance: Some(d),
        hull: Some(0.8),
        x,
        y,
        ..Default::default()
    };
    let tags = vec![
        tag(0, "Sea Hawk", 300.0, 260.0, 210.0, true),
        tag(1, "Gull", 640.0, 250.0, 420.0, false),
        tag(2, "Tern", 660.0, 255.0, 500.0, false),
    ];
    let laid = h::layout_naval_tags(&tags, 1.0, Some((480.0, 300.0)), &Default::default());
    h::draw_naval_tags(&mut q, font, &tags, &laid, 1.0, 600.0);
    let bars = vec![
        h::CrewBar { x: 420.0, y: 360.0, name: Some("Bosun".into()), health: 0.8, distance: 8.0, mate: true },
        h::CrewBar { x: 520.0, y: 370.0, name: None, health: 0.4, distance: 20.0, mate: false },
    ];
    h::draw_crew_bars(&mut q, font, &bars, 1.0);
    let mut mem = h::CrewSayMemory::default();
    let says = vec![h::SayPoint {
        x: 420.0,
        y: 340.0,
        text: "Hard to starboard, lads!".into(),
        name: Some("Bosun".into()),
        who: Some("b".into()),
        kind: h::SayKind::Talk,
        distance: 8.0,
    }];
    let lines = h::layout_crew_lines(&says, 1.0, Some(&mut mem), 0.0, 0.0);
    h::draw_crew_lines(&mut q, font, &lines, 1.0);
    sh.save(path, &q)
}

struct Prize;
impl pl::PlunderState for Prize {
    fn name(&self) -> String {
        "Sea Hawk".into()
    }
    fn class_line(&self) -> Option<String> {
        Some("Pirate Brigantine".into())
    }
    fn captain(&self) -> Option<String> {
        Some("Orla Vane".into())
    }
    fn raid(&self) -> bool {
        false
    }
    fn items(&self) -> Vec<String> {
        [
            "Silk",
            "Iron Longsword",
            "Barrel of Rum",
            "Spices",
            "Gold Ring",
            "Ebony Ingot",
            "Map Fragment",
            "Lockbox",
            "Rope",
            "Sailcloth",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect()
    }
    fn mine(&self) -> Option<String> {
        Some("Wren".into())
    }
    fn offers(&self) -> Vec<pl::Offer> {
        vec![
            pl::Offer {
                id: "guns".into(),
                title: "Her long guns".into(),
                detail: "Six long guns for your broadside.".into(),
                useful: true,
            },
            pl::Offer {
                id: "sail".into(),
                title: "Her canvas".into(),
                detail: "A full suit of sails.".into(),
                useful: false,
            },
        ]
    }
    fn chosen(&self) -> Option<String> {
        None
    }
    fn claim_offer(&self) -> Option<String> {
        Some("She joins your fleet as a brigantine, her hull at half.".into())
    }
}

struct Quay;
impl yd::YardState for Quay {
    fn name(&self) -> String {
        "Wren".into()
    }
    fn ship(&self) -> yd::ShipNow {
        yd::ShipNow {
            hull: 300.0,
            max_hull: 420.0,
            sail: 80.0,
            max_sail: 100.0,
            crew: 18,
            max_crew: 24,
            barrels: 2,
            wrecked: false,
        }
    }
    fn offer(&self) -> yd::YardOffer {
        let row = |id: &str, missing: i64, price: f64| yd::OfferRow {
            id: id.into(),
            missing,
            price,
            afford: missing,
            cost: price * missing as f64,
            whole: price * missing as f64,
            ..Default::default()
        };
        yd::YardOffer {
            gold: 5200.0,
            rows: vec![row("hull", 120, 4.0), row("sail", 20, 3.0), row("crew", 6, 50.0)],
            paid: 840.0,
        }
    }
    fn provisions(&self) -> Vec<yd::OfferRow> {
        vec![
            yd::OfferRow {
                id: "stores".into(),
                missing: 30,
                price: 2.0,
                afford: 30,
                cost: 60.0,
                whole: 60.0,
                have: 12.0,
                ..Default::default()
            },
            yd::OfferRow {
                id: "grog".into(),
                missing: 1,
                price: 25.0,
                afford: 1,
                cost: 25.0,
                whole: 25.0,
                have: 0.0,
                ..Default::default()
            },
        ]
    }
    fn has_barrels(&self) -> bool {
        true
    }
    fn office(&self) -> Option<yd::Office> {
        None
    }
    fn exchange(&self) -> Option<yd::Exchange> {
        let good = |id: &str, name: &str, stand: &str, sell: f64, buy: f64, have: i64| yd::Good {
            id: id.into(),
            name: name.into(),
            stand: stand.into(),
            sells: 40,
            sell,
            buys: 40,
            buy,
            unit: "crate".into(),
            units: "crates".into(),
            have,
            ..Default::default()
        };
        Some(yd::Exchange {
            port: "Wayrest".into(),
            weight: Some(40.0),
            room: Some(120.0),
            gold: 5200.0,
            band: Some("thriving".into()),
            rows: vec![
                good("silk", "Silk", "makes", 30.0, 22.0, 4),
                good("spice", "Spices", "wants", 55.0, 48.0, 0),
                good("iron", "Iron", "neither", 12.0, 9.0, 10),
            ],
        })
    }
}

struct Fleet;
impl fl::FleetState for Fleet {
    fn ships(&self) -> Vec<fl::Ship> {
        let status = fl::Status {
            hull: 300.0,
            max_hull: 420.0,
            sail: 90.0,
            max_sail: 100.0,
            crew: 18,
            max_crew: 24,
            stores: 60,
            ..Default::default()
        };
        vec![
            fl::Ship {
                uid: "a".into(),
                label: "Brigantine".into(),
                name: Some("Wren".into()),
                hull_name: "Brigantine".into(),
                value: 18000.0,
                place: fl::Where::Here,
                docked: Some("Wayrest".into()),
                metres: Some(120.0),
                status: Some(status.clone()),
                crewed: true,
                upgrades: vec![("hold".into(), 2), ("rigging".into(), 1)],
                named: true,
                hold: true,
                hands: vec![fl::Hand {
                    name: "Bosun Hale".into(),
                    role: "bosun".into(),
                    rank: "Veteran".into(),
                    fights: 4,
                    boardings: 1,
                    ..Default::default()
                }],
                ..Default::default()
            },
            fl::Ship {
                uid: "b".into(),
                label: "Cutter".into(),
                hull_name: "Cutter".into(),
                value: 6000.0,
                place: fl::Where::LaidUp,
                port: Some("Daggerfall".into()),
                can: fl::Refusals { summon: Some("You need to be at a port.".into()), ..Default::default() },
                ..Default::default()
            },
        ]
    }
    fn at_port(&self) -> bool {
        true
    }
    fn offer(&self, _uid: &str) -> Option<fl::RefitOffer> {
        let next = fl::NextRefit {
            share: 0.6,
            gold: 12500.0,
            mats: vec![fl::Mat { kind: "timber".into(), label: "timber".into(), n: 4, have: 2, ..Default::default() }],
            locked: false,
            level: 0,
        };
        Some(fl::RefitOffer {
            why: None,
            gold: 5200.0,
            level: 12,
            rows: vec![fl::RefitRow {
                id: "hold".into(),
                label: "Hold".into(),
                tier: 2,
                max: 5,
                what: "More cargo before the ship slows".into(),
                share: 0.4,
                afford: false,
                next: Some(next),
            }],
        })
    }
    fn flag_choices(&self, _uid: &str, _draft: &[(String, usize)]) -> Vec<fl::Choice> {
        Vec::new()
    }
    fn paint_choices(&self, _uid: &str, _draft: &[(String, usize)]) -> Vec<fl::Choice> {
        Vec::new()
    }
}

struct Chart(ec::ChartWord);
impl ec::EtherChartState for Chart {
    fn word(&self) -> ec::ChartWord {
        self.0.clone()
    }
    fn overworld_shown(&self) -> bool {
        true
    }
}

fn chart_word() -> ec::ChartWord {
    let home = ec::Isle {
        key: "800,249".into(),
        name: "Veilhaven".into(),
        kind: "port".into(),
        px: 8068.0,
        py: -5185.0,
        r: 1.0,
        good: None,
    };
    let isle = |k: &str, name: &str, kind: &str, px: f64, py: f64| ec::Isle {
        key: k.into(),
        name: name.into(),
        kind: kind.into(),
        px,
        py,
        r: 1.0,
        good: None,
    };
    let mut charted = vec![home.clone()];
    charted.extend([
        isle("790,245", "Aelmere", "port", 7968.0, -5225.0),
        isle("795,252", "Syrveth", "ruin", 8018.0, -5155.0),
        isle("788,250", "Oruis", "wild", 7948.0, -5175.0),
        isle("792,255", "Thalond", "rock", 7988.0, -5125.0),
        isle("785,240", "Mirael", "wild", 7918.0, -5275.0),
    ]);
    ec::ChartWord {
        px: 8010.0,
        py: -5190.0,
        yaw: 0.8,
        charted,
        home,
        stats: ec::Stats { charted: 6, deepest: 4, crossings: 2, legends: 0 },
        pvp: true,
        storm: Some(ec::Storm { x: 7900.0, y: -5150.0, r: 20.0 }),
        ..Default::default()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).cloned().unwrap_or_else(|| "/home/user/wt2/reports".into());
    let ver = args.get(2).cloned().unwrap_or_else(|| "v1".into());
    let path = |screen: &str| format!("{dir}/worldui-{screen}-{ver}.png");
    let mut sh = Shots::new()?;
    let font = sh.font("FONT0003.FNT")?;
    let (w, hh) = (W as f64, H as f64);

    hud_shot(&mut sh, &font, &path("navalhud"))?;

    let mut win = pl::PlunderWindow::default();
    win.say(pl::taken_text(Some(&pl::Taken { taken: 4, left: 2, to_hold: true }), Some("Wren")), false);
    let built = win.build(&Prize, &font);
    let mut q = Quads::new();
    sea(&mut q);
    win.page.draw(&mut q, &built.view, w, hh, &font);
    sh.save(&path("plunder"), &q)?;

    let mut yard = yd::YardWindow::default();
    for (tab, name) in [(yd::YardTab::Yard, "yard"), (yd::YardTab::Trade, "yard-trade")] {
        yard.tab = tab;
        let built = yard.build(&Quay, &font);
        let mut q = Quads::new();
        sea(&mut q);
        yard.page.draw(&mut q, &built.view, w, hh, &font);
        sh.save(&path(name), &q)?;
    }

    let mut fleet = fl::FleetPage { open: Some(("a".into(), fl::Panel::Refit)), ..Default::default() };
    fleet.say("a", true, "Summoned to Wayrest's quay.");
    let built = fleet.build(&Fleet, &font);
    let mut q = Quads::new();
    sea(&mut q);
    fleet.page.draw(&mut q, &built.view, w, hh, &font);
    sh.save(&path("fleet"), &q)?;

    let chart = Chart(chart_word());
    let mut cw = ec::EtherChartWindow::new(&chart.0);
    cw.view.zoom = 3;
    cw.pick = Some("790,245".into());
    let mut q = Quads::new();
    sea(&mut q);
    {
        let mut up = |img: &dfo_ui::image::UiImage| sh.upload(img);
        cw.draw(&mut q, &chart, &font, w, hh, &mut up);
    }
    sh.save(&path("etherchart"), &q)?;
    Ok(())
}
