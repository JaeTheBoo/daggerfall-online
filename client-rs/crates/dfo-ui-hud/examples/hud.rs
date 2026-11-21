//! `cargo run -p dfo-ui-hud --example hud -- <out-dir> <version>`: the HUD pieces with sample state, drawn offscreen as
//! `<out-dir>/uia-rs-hud-<piece>-<version>.png` beside the JS shots of client-rs/conformance/shots/uia/hud-*.js.
//! Needs ARENA2.
mod common;

use common::{Shots, H, W};
use dfo_ui::Quads;
use dfo_ui_hud::iliac::*;
use dfo_ui_hud::kit::{fill, rgb};

fn back(name: &str) -> Face {
    Face { name: name.into(), ..Face::default() }
}

fn iliac_model() -> IliacModel {
    let hold =
        |name: &str, text: &str, power, lead, open, target, mine: Vec<Face>, theirs: Vec<Face>, staged: Vec<Face>| {
            Holding { id: None, name: name.into(), text: text.into(), power, mine, theirs, staged, lead, open, target }
        };
    IliacModel {
        phase: Phase::Playing,
        title: "Card table: Iliac Hand".into(),
        note: Some("A game against another player in the room.".into()),
        holdings: vec![
            hold(
                "Wayrest Docks",
                "Units here have +1 power.",
                [5, 3],
                Some(Lead::Mine),
                [2, 3],
                true,
                vec![back("Dock Hand"), back("Bosun")],
                vec![back("Smuggler")],
                vec![],
            ),
            hold(
                "Daggerfall Keep",
                "Spells cannot be played here.",
                [2, 6],
                Some(Lead::Theirs),
                [3, 2],
                false,
                vec![back("Squire")],
                vec![back("Knight"), back("Archer")],
                vec![Face { staged: Some(0), ..back("Guard") }],
            ),
            hold("Sentinel Market", "Nothing special.", [0, 0], None, [4, 4], true, vec![], vec![], vec![]),
        ],
        hand: vec![
            HandCard { face: back("Fire Bolt"), picked: true, staged: false, playable: true },
            HandCard { face: back("Guard"), picked: false, staged: true, playable: false },
            HandCard { face: back("Mage"), picked: false, staged: false, playable: true },
            HandCard { face: back("Giant"), picked: false, staged: false, playable: false },
        ],
        tone: Some(Tone::Turn),
        dealt: true,
        them: ("Ysolda".into(), 4, 11, true),
        magicka: 4,
        spend: 1,
        turn: 3,
        turns: 6,
        sides: ["you".into(), "them".into()],
        actions: vec![
            Action { id: "commit".into(), label: "Commit 1 play".into(), enabled: true, kind: Kind::Primary },
            Action { id: "clear".into(), label: "Clear".into(), enabled: true, kind: Kind::Plain },
            Action { id: "stand".into(), label: "Stand up".into(), enabled: true, kind: Kind::Quiet },
        ],
        message: "Turn 3 of 6 - your magicka 3 of 4.".into(),
        log: vec!["Ysolda plays a card face down.".into(), "You stage Guard at Daggerfall Keep.".into()],
        ..IliacModel::default()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = Shots::new()?;
    let v = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let view = (f64::from(W), f64::from(H));
    let only = std::env::args().nth(3);
    let want = |n: &str| only.as_deref().is_none_or(|o| o == n);

    if want("iliac") {
        let mut q = Quads::new();
        fill(&mut q, [0.0, 0.0, view.0, view.1], rgb(0x2a2f24, 1.0));
        let mut panel = IliacPanel::default();
        let frame = dfo_ui_enhanced::kit::frame_rgba();
        let n = dfo_ui_enhanced::kit::FRAME_N as u32;
        let tex = shots.upload(&dfo_ui::image::UiImage { width: n, height: n, rgba: frame });
        panel.kit_art = Some(dfo_ui_enhanced::kit::KitArt { frame: tex });
        for h in [LANE_CARD_H, HAND_CARD_H, PLACE_CARD_H] {
            let (w, hh) = ((h * CARD_ASPECT).round() as u32, h as u32);
            for grey in [false, true] {
                let mut rgba = dfo_ui_hud::iliac_back::iliac_back_rgba(w, hh).ok_or("card back")?;
                if grey {
                    dfo_ui_hud::iliac_back::greyscale(&mut rgba, 0.6);
                }
                let tex = shots.upload(&dfo_ui::image::UiImage { width: w, height: hh, rgba });
                panel.backs.push((hh, grey, dfo_ui::hud::Art { tex, w: f64::from(w), h: f64::from(hh) }));
            }
        }
        panel.draw(&mut q, &iliac_model(), &shots.f3, view);
        shots.save(&format!("uia-rs-hud-iliac-{v}"), &q)?;
    }
    if want("layout") {
        // the stand-in HUD of hud-layout.js: plain boxes, the bars three rows
        let seen: Vec<dfo_ui_hud::layout::Seen> = vec![
            ("compass", [380.0, 8.0, 200.0, 28.0]),
            ("foe", [330.0, 56.0, 300.0, 18.0]),
            ("vitals", [16.0, 516.0, 220.0, 40.0]),
            ("hotbar", [300.0, 540.0, 360.0, 44.0]),
            // the dummy pieces' stand-ins, where the JS page's flow stacks them
            ("tracker", [0.0, 0.0, 960.0, 54.0]),
            ("notices", [0.0, 54.0, 960.0, 36.0]),
            ("midtext", [0.0, 90.0, 960.0, 18.0]),
            ("netstatus", [0.0, 108.0, 960.0, 18.0]),
        ];
        let mut q = Quads::new();
        fill(&mut q, [0.0, 0.0, view.0, view.1], rgb(0x2a2f24, 1.0));
        for (_, r) in &seen[..4] {
            fill(&mut q, *r, rgb(0x3a4031, 1.0));
        }
        for i in 0..3 {
            fill(&mut q, [16.0, 516.0 + 14.0 * f64::from(i), 220.0, 10.0], rgb(0x5a6048, 1.0));
        }
        let prefs = dfo_ui_hud::layout::HudPrefs { locked: false, ..Default::default() };
        let layout = dfo_ui_hud::layout::HudLayout::default();
        let mut editor = dfo_ui_hud::layout::HudEditor::new();
        editor.ghosts = vec!["tracker", "notices", "midtext", "netstatus"];
        editor.draw(&mut q, &prefs, &layout, &seen, &shots.f3, view);
        shots.save(&format!("uia-rs-hud-layout-{v}"), &q)?;
    }
    if want("town") {
        let mut q = Quads::new();
        fill(&mut q, [0.0, 0.0, view.0, view.1], rgb(0x2a2f24, 1.0));
        let town = dfo_ui_hud::town_panel::TownView {
            name: "Daggerfall".into(),
            lines: vec!["The Mages Guild holds the town.".into(), "Prosperity: thriving.".into()],
            unseen: 2,
            bounty: true,
        };
        dfo_ui_hud::town_panel::TownPanel::default().draw(&mut q, &shots.f3, &town, view, (view.0 / 2.0, 52.0));
        shots.save(&format!("uia-rs-hud-town-{v}"), &q)?;
    }
    if want("events") {
        use dfo_ui_hud::event_board::{draw, BoardView, NewsView, RowView};
        let mut q = Quads::new();
        fill(&mut q, [0.0, 0.0, view.0, view.1], rgb(0x2a2f24, 1.0));
        let row = |kind: &str, title: &str, clock: &str, live, where_: &str, detail: &str| RowView {
            kind: kind.into(),
            title: title.into(),
            clock: clock.into(),
            live,
            where_: where_.into(),
            detail: detail.into(),
        };
        let board = BoardView {
            title: "World Events".into(),
            news: vec![NewsView {
                kind: "star".into(),
                heading: "Starfall \u{b7} Under way".into(),
                row: Some(row("star", "Fallen star near Wayrest", "12:04 left", true, "4.2 km NE \u{b7} Wayrest", "")),
                notes: vec!["The star still burns. Its guardians wake.".into()],
            }],
            rows: vec![
                row("gate", "Dagon's Breach", "in 4:30", false, "12 km W \u{b7} Daggerfall", ""),
                row("raid", "Orc raid on Sentinel", "9:12 left", true, "31 km S \u{b7} Sentinel", "Raiders: 14/40"),
            ],
            more: "1 more in Timers".into(),
        };
        draw(&mut q, &shots.f3, &board, view.0, 240.0);
        shots.save(&format!("uia-rs-hud-events-{v}"), &q)?;
    }
    if want("escort") {
        use dfo_ui_hud::escort::*;
        let mut pal = dfo_assets::palette::DfPalette::new();
        pal.load(&common::read_arena2("ART_PAL.COL").ok_or("ART_PAL.COL")?, "ART_PAL.COL")?;
        let face = |uid, race, gender, face_index, faction_face_index| FaceDetails {
            quest_uid: uid,
            target_person: Some(format!("p{uid}")),
            target_foe: None,
            target_race: race,
            gender,
            is_child: false,
            face_index,
            faction_face_index,
        };
        let mut faces = EscortFaces::new();
        faces.restore(Some(vec![face(1, 1, 0, 0, 5), face(2, 1, 0, 3, -1), face(3, 2, 1, 2, -1)]));
        let mut arts = std::collections::HashMap::new();
        for f in &faces.faces {
            let fa = resolve_face_image(f);
            if !arts.contains_key(&fa.file) {
                let mut up = |p: &dfo_ui::image::UiImage| shots.upload(p);
                arts.insert(
                    fa.file.clone(),
                    dfo_ui::image::load_cif_arts(&common::read_arena2, &pal, &fa.file, &mut up)?,
                );
            }
        }
        let mut q = Quads::new();
        // the game renderer's clear colour behind the JS column
        fill(&mut q, [0.0, 0.0, view.0, view.1], rgb(0x87b3eb, 1.0));
        let look = |fa: &FaceArt| arts.get(&fa.file).and_then(|a| a.get(fa.record as usize)).copied();
        faces.draw(&mut q, &NoWatch, &look, dfo_ui::hud::hud_scale(view.0, view.1));
        shots.save(&format!("uia-rs-hud-escort-{v}"), &q)?;
    }
    if want("dialclassic") {
        use dfo_ui_hud::dial_classic_art::*;
        use dfo_ui_hud::pixel_dial::{DialEntry, Dir, PixelDial};
        let mut pal = dfo_assets::palette::DfPalette::new();
        pal.load(&common::read_arena2("ART_PAL.COL").ok_or("ART_PAL.COL")?, "ART_PAL.COL")?;
        // a Breton man at face 3, as client-rs/conformance/shots/uia/hud-dialclassic.js
        let face = face_source_of("Breton", false, 3, HeadCurse::None);
        let art = read_classic_dial(&common::read_arena2, &pal, &face, None);
        let mut arts = Vec::new();
        for name in ["skills", "magic", "items", "map"] {
            let p = art.get(name).ok_or(name)?;
            let (w, h) = p.drawn();
            arts.push(dfo_ui::hud::Art { tex: shots.upload(&p.image), w, h });
        }
        // the four pictures in a row at their drawn sizes, 40 px apart, tops at y 40
        let mut q = Quads::new();
        let mut x = 40.0;
        for a in &arts {
            dfo_ui::native::draw_img(&mut q, *a, dfo_ui::native::Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, x, 40.0);
            x += a.w + 40.0;
        }
        shots.save(&format!("uia-rs-hud-dialclassic-{v}"), &q)?;
        // the quick dial wearing them (Rust only: the JS wears them under the Grimoire dress)
        let entry = |dir, label: &str, a: dfo_ui::hud::Art| DialEntry { dir, label: label.into(), art: Some(a) };
        let mut dial = PixelDial::new(&[
            entry(Dir::N, "Map", arts[3]),
            entry(Dir::E, "Items", arts[2]),
            entry(Dir::S, "Magic", arts[1]),
            entry(Dir::W, "Skills", arts[0]),
        ]);
        dial.selected = Some(Dir::W);
        let mut q = Quads::new();
        dial.draw(&mut q, &shots.f3, view);
        shots.save(&format!("uia-rs-hud-dialrose-{v}"), &q)?;
    }
    Ok(())
}
