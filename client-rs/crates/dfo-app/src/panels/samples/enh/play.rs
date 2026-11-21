//! Snapshots of the play group.
use super::{ask_of, Shot, ShotArt};
use dfo_intent::Intent;
use dfo_ui_enhanced::kit::Rect;
use dfo_ui_enhanced::play::helm::{self, Helm, HelmData};
use dfo_ui_enhanced::play::hotbar::{self, HotbarData, Kind, Mode, Shape, Slot};
use dfo_ui_enhanced::play::hud::{
    self, CompassMark, Foe, HudData, Poise, PoiseState, QuickCell, Renown, SpellChip, StatusTile, Temp, TileKind, Vital,
};
use dfo_ui_enhanced::play::hud_text::{self, HudTextData, MidLine};
use dfo_ui_enhanced::play::notice::{self, NoticeData, Panel, Row};
use dfo_ui_enhanced::play::saddle::{self, Horse, Saddle, SaddleData};
use dfo_ui_enhanced::play::stranded::{self, StrandedData};
use dfo_ui_enhanced::play::timers::{self, TimerGroup, TimerRow, TimersData};
use dfo_ui_enhanced::play::travel::{self, Dial, TravelData};
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_enhanced::tones::c;

/// A screen over the world picture.
fn over<R: Clone + std::fmt::Debug>(v: &View, art: &ShotArt, s: Sheet<R>) -> Sheet<Intent> {
    let mut out = Sheet::new();
    out.image(v.screen(), art.world);
    out.extend(s.map(|r| ask_of(&r)));
    out
}

/// Two sheets over the world picture, the second on top.
fn over2<A: Clone + std::fmt::Debug, B: Clone + std::fmt::Debug>(
    v: &View,
    art: &ShotArt,
    a: Sheet<A>,
    b: Sheet<B>,
) -> Sheet<Intent> {
    let mut out = over(v, art, a);
    out.extend(b.map(|r| ask_of(&r)));
    out
}

pub fn shots(v: &View, art: &ShotArt) -> Vec<Shot> {
    let hud_d = hud_sample();
    let (foot, diamond) = hud::docks(v, &hud_d);
    let bar = |shape, mode| HotbarData { foot, diamond: Some(diamond), ..hotbar_sample(shape, mode) };
    // the hotbar up puts the diamond and its spell chip away (`.hud-quick.hotbarmode`)
    let hud_bar = HudData { quick: None, spell: None, ..hud_sample() };
    let with_hud = |s: Sheet<hotbar::HotbarRequest>| over2(v, art, hud::sheet(v, &hud_bar), s);
    let mut arranging = bar(Shape::Crossbar, Mode::Dropping);
    arranging.arranging = true;
    arranging.in_hand = Some(1);
    let mut timers_d = timers_sample();
    let profile = Rect::new(v.w - 260.0, 16.0, 240.0, 48.0);
    let mut timers_s = timers::sheet(v, &timers_d);
    timers_s.extend(timers::mark_sheet(v, profile, true));
    timers_d.showing = "world".into();
    // a long list scrolled part way: the clip and the thumb
    let mut long = timers_sample();
    let row = long.groups[1].rows[0].clone();
    long.groups[1].rows = (0..10).map(|i| TimerRow { id: format!("e{i}"), ..row.clone() }).collect();
    long.scroll = 140.0;
    // a freed mouse over the first status tile: its hover card
    let tip_d = {
        let mut d = HudData { ending: true, ..hud_sample() };
        d.status[0].endable = Some(1);
        d
    };
    let tile =
        hud::sheet(v, &tip_d).hits().into_iter().find(|(_, q)| *q == hud::HudRequest::EndSpell(1)).map(|(r, _)| r);
    let mut tip_v = *v;
    if let Some(r) = tile {
        tip_v.pointer.x = r.x + r.w / 2.0;
        tip_v.pointer.y = r.y + r.h / 2.0;
    }
    vec![
        ("play-hud".into(), over(v, art, hud::sheet(v, &hud_d))),
        ("play-hotbar".into(), with_hud(hotbar::sheet(v, &bar(Shape::Row, Mode::Play)))),
        ("play-hotbar-gems".into(), with_hud(hotbar::sheet(v, &bar(Shape::Gems, Mode::Editing)))),
        // the diamond hotbar is the bar's first four slots where the quickslot diamond stood
        (
            "play-hotbar-diamond".into(),
            over2(
                v,
                art,
                hud::sheet(v, &HudData { gem_dock: true, ..hud_bar.clone() }),
                hotbar::sheet(v, &bar(Shape::Diamond, Mode::Play)),
            ),
        ),
        ("play-hotbar-crossbar".into(), with_hud(hotbar::sheet(v, &bar(Shape::Crossbar, Mode::Play)))),
        // dropping is the drop layer over an open window: no HUD under it
        ("play-hotbar-arrange".into(), over(v, art, hotbar::sheet(v, &arranging))),
        ("play-notice".into(), over(v, art, notice::sheet(v, &notice_sample()))),
        ("play-hudtext".into(), over(v, art, hud_text::sheet(v, &hud_text_sample()))),
        ("play-timers".into(), over(v, art, timers_s)),
        ("play-timers-world".into(), over(v, art, timers::sheet(v, &timers_d))),
        ("play-timers-scroll".into(), over(v, art, timers::sheet(v, &long))),
        ("play-hud-tip".into(), over(v, art, hud::sheet(&tip_v, &tip_d))),
        ("play-travel".into(), over(v, art, travel::sheet(v, &travel_sample()))),
        ("play-helm".into(), over(v, art, helm::sheet(v, &helm_sample()))),
        ("play-saddle".into(), over2(v, art, hud::sheet(v, &hud_d), saddle::sheet(v, &saddle_sample(v)))),
        (
            "play-stranded".into(),
            over(
                v,
                art,
                stranded::sheet(
                    v,
                    &StrandedData {
                        name: "Aldric".into(),
                        busy: false,
                        at: Rect::new(v.w / 2.0 - 280.0, v.h / 2.0 - 24.0, 560.0, 48.0),
                    },
                ),
            ),
        ),
    ]
}

fn hotbar_sample(shape: Shape, mode: Mode) -> HotbarData {
    let mut slots: Vec<Slot> =
        (0..hotbar::HOTBAR_CAPACITY).map(|i| Slot { key: ((i + 1) % 10).to_string(), ..Slot::default() }).collect();
    slots[0] = Slot { kind: Kind::Item, name: "Potion of Healing".into(), count: Some(4), ..slots[0].clone() };
    slots[1] = Slot {
        kind: Kind::Spell,
        name: "Fireball".into(),
        element: Some(0),
        range: Some(2),
        active: true,
        ..slots[1].clone()
    };
    slots[2] = Slot { kind: Kind::Item, name: "Steel Longsword".into(), condition: Some(30.0), ..slots[2].clone() };
    slots[4] =
        Slot { kind: Kind::Spell, name: "Balyna's Balm".into(), element: Some(2), range: Some(0), ..slots[4].clone() };
    HotbarData { shape, mode, slots, caption: Some(("Fireball".into(), false, 1.0)), ..HotbarData::default() }
}

fn notice_sample() -> NoticeData {
    NoticeData {
        panels: vec![
            Panel::boxed(vec![Row::plain("You are healthy."), Row::Cells(vec!["Gold".into(), "1,204".into()])]),
            Panel::toast(vec![Row::plain("Your Long Blade skill has increased.")]),
        ],
        block_foot_top: None,
    }
}

fn hud_text_sample() -> HudTextData {
    HudTextData {
        mid: Some(MidLine { text: "You are now in the Daggerfall region.".into(), top: None, prison: false }),
        labels: vec![MidLine { text: "Sir Edward".into(), top: Some(200.0), prison: false }],
        status: Some("Reconnecting...".into()),
        scale: 1.0,
    }
}

fn timers_sample() -> TimersData {
    let row = |id: &str, kind: &str, title: &str, live: bool, door: Option<&str>| TimerRow {
        id: id.into(),
        kind: kind.into(),
        title: title.into(),
        place: Some("Daggerfall".into()),
        detail: None,
        live,
        count: "01:12:09".into(),
        when: "21:40".into(),
        door: door.map(String::from),
    };
    TimersData {
        groups: vec![
            TimerGroup {
                id: "world".into(),
                rows: vec![
                    row("g", "gate", "Oblivion Gate", true, None),
                    row("s", "serpent", "Sea Serpent", false, None),
                ],
                live: 1,
            },
            TimerGroup {
                id: "spire".into(),
                rows: vec![row("e", "elite", "Elite Breach", false, Some("board"))],
                live: 0,
            },
        ],
        showing: "all".into(),
        scroll: 0.0,
    }
}

fn travel_sample() -> TravelData {
    TravelData {
        showing: true,
        destination: "Daggerfall".into(),
        accel: 40,
        held: Some(5),
        held_why: "foes".into(),
        on_road: true,
        minutes_left: 125.0,
        from: Some((100.0, 50.0)),
        to: Some((130.0, 90.0)),
        message: "You are ambushed!".into(),
        pace: Some([Dial { value: 40, down: true, up: true }, Dial { value: 5, down: false, up: true }]),
        hud_scale: 1.0,
        ..TravelData::default()
    }
}

fn helm_sample() -> HelmData {
    HelmData {
        helm: Some(Helm {
            hull: Some(2),
            has_sails: true,
            sails_up: true,
            manual_trim: true,
            has_square: true,
            time_dial: true,
            time_scale: 2.0,
            time_scale_index: 1.0,
            time_scale_max: 3.0,
            cargo: true,
            way: Some(3.2),
            ..Helm::default()
        }),
        keys: vec![
            ("MoveForwards".into(), "W".into()),
            ("MoveBackwards".into(), "S".into()),
            ("MoveLeft".into(), "A".into()),
            ("MoveRight".into(), "D".into()),
        ],
        free_key: "Y".into(),
        hud_scale: 1.0,
        ..HelmData::default()
    }
}

fn saddle_sample(v: &View) -> SaddleData {
    SaddleData {
        saddle: Some(Saddle {
            mode: "Horse".into(),
            name: "Shadowmere".into(),
            speed: Some(5.0),
            near: true,
            oats: 3,
            apples: 2,
            view: true,
            hcc: true,
            horse: Some(Horse {
                breath: Some(0.8),
                hunger_key: "fed".into(),
                hunger: "Fed".into(),
                fed_hours: 5.5,
                team: 1,
                bond: 30.0,
                tier_at: 20.0,
                tier: "Friendly".into(),
                next: Some((60.0, "Loyal".into())),
                ..Horse::default()
            }),
            ..Saddle::default()
        }),
        mode: "always".into(),
        keys: vec![("Run".into(), "Shift".into())],
        free_key: "Y".into(),
        bottom: v.h - 150.0,
        top: 80.0,
        ..SaddleData::default()
    }
}

fn hud_sample() -> HudData {
    let cell = |name: Option<&str>, count: Option<u32>, wear: Option<f64>, key: &str| QuickCell {
        name: name.map(String::from),
        count,
        wear,
        key: Some(key.into()),
        ..QuickCell::default()
    };
    let tile = |kind, name: &str, foot: &str| StatusTile {
        key: name.into(),
        kind,
        name: name.into(),
        foot: Some(foot.into()),
        ..StatusTile::default()
    };
    HudData {
        scale: 1.0,
        heading: 0.06,
        marks: vec![
            CompassMark { bearing: 0.1, color: c("rgb(154,24,8)"), wedge: true },
            CompassMark { bearing: 0.02, color: c("#e8c170"), wedge: false },
        ],
        foe: Some(Foe {
            name: "Orc Warlord".into(),
            traits: vec!["Warded".into(), "Enraged".into()],
            health: 46.0,
            max_health: 100.0,
            ward: 12.0,
            fade: 1.0,
            ghost: Some(58.0),
            blade: false,
            poise: Some(Poise { state: PoiseState::Windup, fill: 0.6, word: "Winding up".into() }),
        }),
        vitals: [
            Vital { now: 52.0, max: 80.0, ghost: None },
            Vital { now: 21.0, max: 100.0, ghost: Some(34.0) },
            Vital { now: 900.0, max: 1000.0, ghost: None },
        ],
        breath: Some((0.45, false)),
        renown: Some(Renown { level: 12, bar: true, frac: 0.39, ghost: 0.08, text: "5,420 / 13,800 XP".into() }),
        advance: (2, 1),
        temp: Some(Temp {
            text: "-12".into(),
            label: "Cold".into(),
            level: "warn".into(),
            side: "cold".into(),
            at: 0.3,
        }),
        corner_word: Some("Steal".into()),
        cross: true,
        readied: Some("Fireball".into()),
        spell: Some(SpellChip { name: Some("Heal Self".into()), key: Some("Q".into()), ..SpellChip::default() }),
        quick: Some([
            cell(Some("Potion of Healing"), Some(3), None, "1"),
            cell(Some("Leather Shield"), None, Some(80.0), "R"),
            cell(Some("Steel Longsword"), None, Some(30.0), "H"),
            cell(None, None, None, "2"),
        ]),
        status: vec![
            tile(TileKind::Buff, "Shield", "12"),
            tile(TileKind::Buff, "Levitate", "4"),
            tile(TileKind::Debuff, "Poisoned", "7"),
            StatusTile { cost: true, ..tile(TileKind::Danger, "Hungry", "") },
            tile(TileKind::Warn, "Tired", "2h"),
        ],
        ..HudData::default()
    }
}
