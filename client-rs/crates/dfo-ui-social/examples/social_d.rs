//! `cargo run -p dfo-ui-social --example social_d -- [out-dir] [version]`: the account card, the save window, the
//! credits and the character-creation screens with sample state, drawn offscreen as
//! `<out-dir>/social-<screen>-v<version>.png`. Needs ARENA2 (`sh tools/fetch-data.sh`).
mod shared;

use dfo_assets::palette::DfPalette;
use dfo_ui::hud::Art;
use dfo_ui::msgbox::BoxRow;
use dfo_ui::Quads;
use dfo_ui_social::account::{AccountCard, AccountInfo, AccountState, Stage};
use dfo_ui_social::chargen::{
    ChargenScreen, ChargenView, CustomSub, CustomView, PickView, QuestionView, SkillGroupView, StatsView, Step,
};
use dfo_ui_social::chargen_art::{ChargenArt, RACES};
use dfo_ui_social::credits::{CreditsPage, CreditsState, TranslationCredit};
use dfo_ui_social::save::{SaveInfo, SaveMode, SaveRow, SaveState, SaveWindow};

struct Flow(Stage);
impl AccountState for Flow {
    fn stage(&self) -> Stage {
        self.0
    }
    fn busy(&self) -> bool {
        false
    }
    fn error(&self) -> String {
        if self.0 == Stage::Login {
            "That username and password do not match.".into()
        } else {
            String::new()
        }
    }
    fn note(&self) -> String {
        String::new()
    }
    fn account(&self) -> Option<AccountInfo> {
        Some(AccountInfo {
            handle: Some("Ysolde".into()),
            guest_name: String::new(),
            registered: Some("Sep 21, 2026".into()),
            played_s: 41_000.0,
            recovery_left: Some(6),
            record: vec![("Duels".into(), "12".into()), ("Breaches closed".into(), "3".into())],
        })
    }
    fn recovery_codes(&self) -> Vec<String> {
        (1..=8).map(|i| format!("k{i}q7-xm2p-{i}d4r")).collect()
    }
    fn discord(&self) -> (bool, bool) {
        (true, false)
    }
    fn discord_first(&self) -> bool {
        false
    }
    fn discord_link(&self) -> Option<String> {
        None
    }
}

struct Store;
impl SaveState for Store {
    fn player_name(&self) -> String {
        "Ysolde".into()
    }
    fn most_recent_character(&self) -> Option<String> {
        Some("Ysolde".into())
    }
    fn saves(&self, _: &str) -> Vec<SaveRow> {
        let names = ["Before the Mages Guild", "Quicksave", "Privateer's Hold", "Daggerfall docks"];
        names
            .iter()
            .enumerate()
            .map(|(i, n)| SaveRow { key: i as i64 + 3, name: (*n).into(), real_time: i as f64 })
            .collect()
    }
    fn characters(&self) -> Vec<String> {
        vec!["Ysolde".into(), "Brand".into()]
    }
    fn info(&self, _: i64) -> Option<SaveInfo> {
        Some(SaveInfo {
            version: 2,
            real_time: "Friday, November 20, 2026".into(),
            game_time: "Morndas, 4 Rain's Hand".into(),
        })
    }
    fn screenshot(&self, _: i64) -> Option<Art> {
        None
    }
    fn has_classic(&self) -> bool {
        true
    }
}

struct Langs;
impl CreditsState for Langs {
    fn translations(&self) -> Vec<TranslationCredit> {
        vec![TranslationCredit {
            title: "Deutsch".into(),
            author: "Claude (Anthropic)".into(),
            what: "Machine translation by Claude, still being checked. Corrections from native speakers are welcome."
                .into(),
            terms: None,
            link: None,
        }]
    }
}

fn rows(text: &[&str]) -> Vec<BoxRow> {
    text.iter().map(|t| BoxRow::centred(*t)).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| "/home/user/wt2/reports".into());
    let ver = args.next().unwrap_or_else(|| "1".into());
    let mut kit = shared::Kit::new()?;
    let (w, h) = (shared::W as f64, shared::H as f64);
    let arena2 = kit.arena2.clone();
    let read = move |n: &str| shared::read_arena2(&arena2, n);
    let pal = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let mut art = {
        let (gpu, ui) = (&kit.gpu, &mut kit.ui);
        ChargenArt::load(&read, &pal, &mut |p| ui.upload(gpu, p.width, p.height, &p.rgba))?
    };
    {
        let (gpu, ui) = (&kit.gpu, &mut kit.ui);
        art.load_faces(&read, &pal, RACES[0], true, &mut |p| ui.upload(gpu, p.width, p.height, &p.rgba))?;
    }
    let mut shots: Vec<(String, Quads)> = Vec::new();
    let f3 = &kit.f3;

    // the account card on three stages
    for (name, stage) in [("account-out", Stage::Out), ("account-login", Stage::Login), ("account-code", Stage::Code)] {
        let mut card = AccountCard::default();
        let flow = Flow(stage);
        if stage == Stage::Login {
            for c in "Ysolde".chars() {
                card.key_down(&flow, f3, "KeyX", Some(c));
            }
            card.key_down(&flow, f3, "Tab", None);
            for c in "hunter22".chars() {
                card.key_down(&flow, f3, "KeyX", Some(c));
            }
        }
        let mut q = Quads::new();
        card.draw(&mut q, &flow, w, h, f3);
        shots.push((name.into(), q));
    }
    let mut card = AccountCard::default();
    let mut q = Quads::new();
    card.draw(&mut q, &Flow(Stage::In), w, h, f3);
    shots.push(("account-in".into(), q));

    // the save window in load mode, the newest save selected
    let mut save = SaveWindow::new(SaveMode::Load, &Store, false);
    let mut q = Quads::new();
    save.draw(&mut q, &Store, &art.boxes, w, h, f3);
    shots.push(("save".into(), q));

    let mut credits = CreditsPage::default();
    let mut q = Quads::new();
    credits.draw(&mut q, &Langs, w, h, f3);
    shots.push(("credits".into(), q));

    // the wizard
    let skills = |names: &[&str], sel: usize, pool: i32| SkillGroupView {
        rows: names.iter().enumerate().map(|(i, n)| ((*n).to_string(), 30 + i as i32 * 3, i == sel)).collect(),
        selected: sel,
        pool,
    };
    let stats = StatsView {
        values: [55, 61, 48, 70, 52, 45, 66, 50],
        rolled: [55, 58, 48, 70, 52, 45, 66, 50],
        cursor: 1,
        pool: 4,
        free_edit: false,
    };
    let base = ChargenView {
        race_name: "Breton".into(),
        female: true,
        name: "Ysolde".into(),
        face: 3,
        stats: stats.clone(),
        derived: Some(["+0", "165", "1.00x", "0", "+0", "+0", "4"].map(String::from)),
        skills: [
            skills(&["Destruction", "Alteration", "Mysticism"], 0, 6),
            skills(&["Restoration", "Illusion", "Thaumaturgy"], 1, 4),
            skills(&["Short Blade", "Etiquette", "Medical", "Streetwise", "Running", "Swimming"], 2, 8),
        ],
        reflexes: 2,
        class_list: PickView {
            names: ["Mage", "Spellsword", "Battlemage", "Sorcerer", "Healer", "Nightblade", "Bard", "Burglar", "Rogue"]
                .iter()
                .chain(
                    ["Acrobat", "Thief", "Assassin", "Monk", "Archer", "Ranger", "Barbarian", "Warrior", "Knight"]
                        .iter(),
                )
                .chain(["Custom"].iter())
                .map(|s| s.to_string())
                .collect(),
            scroll: 0,
            selected: 2,
        },
        ..ChargenView::default()
    };
    let race_box = Some(art.text_rows(RACES[0].description_id));
    let mut views: Vec<(&str, ChargenView)> = vec![
        ("race", ChargenView { step: Step::Race, race_box, ..base.clone() }),
        ("gender", ChargenView { step: Step::Gender, ..base.clone() }),
        ("class", ChargenView { step: Step::Class, ..base.clone() }),
        ("method", ChargenView { step: Step::ClassMethod, ..base.clone() }),
    ];
    let question = QuestionView {
        lines: [
            "1. You have been commissioned by a wealthy",
            "merchant to escort his daughter to a",
            "distant town. Do you:",
            "a) Insist on meeting her first",
            "b) Ask for half the pay in advance",
            "c) Read about the route in the library",
        ]
        .map(String::from)
        .to_vec(),
        label_y: 16.0,
        frame: 0,
        a: 3,
        b: 4,
        c: 5,
    };
    views.push(("questions", ChargenView { step: Step::ClassQuestions, question: Some(question), ..base.clone() }));
    let custom = CustomView {
        class_name: "Wayfarer".into(),
        stats: StatsView { free_edit: true, ..stats.clone() },
        skills: ["Archery", "Running", "Stealth", "Climbing", "Swimming", "Jumping"]
            .iter()
            .map(|s| Some(s.to_string()))
            .chain(std::iter::repeat_n(None, 6))
            .collect(),
        hp: 18,
        difficulty: 12.0,
        sub: CustomSub::Rep { reps: [3, -2, 0, 5, -4], points: 2 },
        info: None,
    };
    views.push(("custom", ChargenView { step: Step::CustomClass, custom: Some(custom), ..base.clone() }));
    views.push(("stats", ChargenView { step: Step::Stats, ..base.clone() }));
    views.push(("skills", ChargenView { step: Step::Skills, ..base.clone() }));
    views.push(("reflexes", ChargenView { step: Step::Reflexes, reflex_info: art.text_rows(307), ..base.clone() }));
    views.push(("summary", ChargenView { step: Step::Summary, ..base.clone() }));
    views.push(("name", ChargenView { step: Step::Name, ..base.clone() }));
    views.push(("face", ChargenView { step: Step::Face, ..base.clone() }));
    let biog = (
        vec!["As a child, where did you spend most".to_string(), "of your time?".to_string()],
        ["In the library", "At the docks", "In the woods", "At the temple"].map(String::from).to_vec(),
    );
    views.push(("biography", ChargenView { step: Step::Biography, biog: Some(biog), biog_cursor: 1, ..base.clone() }));
    views.push((
        "pool",
        ChargenView {
            step: Step::Summary,
            pool_box: Some(rows(&["You must distribute your bonus points."])),
            ..base.clone()
        },
    ));
    let mut screen = ChargenScreen::default();
    for (name, v) in views {
        let mut q = Quads::new();
        screen.draw(&mut q, &art, &v, w, h, f3);
        shots.push((format!("chargen-{name}"), q));
    }

    for (name, q) in shots {
        kit.shoot(&format!("{dir}/social-{name}-v{ver}.png"), &q)?;
    }
    Ok(())
}
