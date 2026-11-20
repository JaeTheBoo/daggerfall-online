//! Snapshots of the menu group: the door, the boot shell, the pause window's tabs, Settings, Overhauls (the skin
//! picker), the bindings, and the windows the pause face opens.
use super::{ask_of, Shot};
use dfo_intent::Intent;
use dfo_ui_enhanced::kit::Rect;
use dfo_ui_enhanced::menu::bring_online_button;
use dfo_ui_enhanced::menu::enhanced_account::{AccountData, AccountInfo, Deed, FieldKey, RenownTrack, Stage};
use dfo_ui_enhanced::menu::enhanced_chunk;
use dfo_ui_enhanced::menu::enhanced_controls::{Clash, ControlsData, KeyGroup, KeyRow, Prompt};
use dfo_ui_enhanced::menu::enhanced_menu::*;
use dfo_ui_enhanced::menu::enhanced_pass::{
    self, Challenge, FolioCover, ItemState, PassData, PassItem, PassPage, PassStage, Spread, StageWhen, Track,
};
use dfo_ui_enhanced::menu::enhanced_post::{Opened, PostBoxState, PostData, PostItem, PostPiece};
use dfo_ui_enhanced::menu::enhanced_report::{ComposeData, ReportContext, ReportKind, ReportView, Session};
use dfo_ui_enhanced::menu::enhanced_season::{SeasonData, SeasonDoor, SeasonRow, SeasonSection};
use dfo_ui_enhanced::menu::parts::Tone;
use dfo_ui_enhanced::sheet::{Sheet, View};

fn s(x: &str) -> String {
    x.to_string()
}

fn panel(id: &str, title: &str, effect: &str, opts: &[(&str, &str, &str, &str)], current: usize) -> OverhaulPanel {
    OverhaulPanel {
        id: s(id),
        title: s(title),
        effect: s(effect),
        empty: None,
        options: opts.iter().map(|(i, n, b, bl)| LookOption { id: s(i), name: s(n), by: s(b), blurb: s(bl) }).collect(),
        current: Some(current),
        at: None,
        blocked: None,
    }
}

pub fn data(mode: Mode, section: Section) -> MenuData {
    let row = |key: &str, name: &str, note: Option<&str>, kinds: Vec<Kind>, value: RowValue| SettingRow {
        key: s(key),
        name: s(name),
        note: note.map(s),
        kinds,
        value,
        locked: false,
        picked: false,
    };
    let bar = |l: &[&str], at| RowValue::Bar { labels: l.iter().map(|x| s(x)).collect(), at };
    MenuData {
        mode,
        classic_rail: false,
        section,
        home_level: HomeLevel::Top,
        desktop: false,
        build: s("b7f3a21"),
        pause_tab: PauseTab::System,
        family_shown: true,
        sys: Section::Settings,
        clock: (s("Morndas, 4th of Sun's Height, 3E 405"), s("14:05:12")),
        marks: Marks { timers: true, post: Some(3), season: true, shop: true },
        profile: Some(s("Aldric")),
        window: None,
        confirm: None,
        cards: vec![
            Card {
                title: s("Aldric of Daggerfall"),
                meta: vec![s("Quicksave - Daggerfall, Castle Daggerfall")],
                stats: vec![(s("Level"), s("12")), (s("Saved"), s("2 hours ago")), (s("Played"), s("31h 12m"))],
                acts: vec![CardAct::new("Continue", "continue", true), CardAct::new("Back up", "backup", false)],
                empty: false,
            },
            Card {
                title: s("No game in progress"),
                meta: vec![s("Quicksave with F9 and it appears here.")],
                empty: true,
                ..Card::default()
            },
        ],
        settings: SettingsData {
            categories: [
                ("graphics", "Graphics", 31),
                ("gameplay", "Gameplay", 44),
                ("combat", "Combat", 27),
                ("world", "World", 38),
                ("interface", "Interface", 29),
                ("audio", "Audio", 12),
                ("controls", "Controls", 64),
                ("accessibility", "Accessibility", 9),
                ("mods", "Mods & files", 18),
            ]
            .iter()
            .map(|(a, b, n)| (s(a), s(b), *n))
            .collect(),
            category: 0,
            query: String::new(),
            searching: false,
            filter: 0,
            changed: 4,
            restore_kept: true,
            sections: vec![
                SettingsSection {
                    title: s("Quality"),
                    rows: vec![row(
                        "preset:graphics",
                        "Quality preset",
                        Some("View distance, grass, clouds, ground sharpness, water, wet ground, windows and steady shadows."),
                        vec![],
                        bar(&["Low", "Medium", "High", "Ultra"], 2),
                    )],
                },
                SettingsSection {
                    title: s("Display"),
                    rows: vec![
                        row("Video/FieldOfView", "Field of view", None, vec![Kind::Classic], RowValue::Step(s("65"))),
                        row("feat:render-scale", "Render scale", Some("Draw the world at a lower size."), vec![Kind::Enhanced], bar(&["Off", "75%", "50%"], 0)),
                        row("Video/VSync", "VSync", None, vec![Kind::Classic], bar(&["Off", "On"], 1)),
                        row("port:showFps", "Show frame rate", None, vec![Kind::Enhanced], bar(&["Off", "On"], 0)),
                    ],
                },
            ],
            detail: Detail::Category { title: s("Graphics"), options: 31, changed: 4 },
            controls: None,
            sheet_open: false,
            scroll: 0.0,
        },
        overhauls: OverhaulsData {
            texture: panel(
                "texture",
                "Texture Overhaul",
                "Takes effect when the world next loads.",
                &[
                    ("classic", "Classic", "The original game", "The original game\u{2019}s own textures, for the classic look."),
                    ("vanilla-enhanced", "Vanilla Enhanced", "carademono", "The original game\u{2019}s own textures, remastered and sharper: the ground, trees, rocks, city walls and dungeons."),
                ],
                0,
            ),
            sound: panel(
                "sound",
                "Sound Overhaul",
                "Takes effect at once.",
                &[
                    ("classic", "Classic", "The original game", "The original game\u{2019}s own sounds, for a retro feel."),
                    ("enhanced", "Enhanced", "DFO Online and Immersive Footsteps", "New and improved sounds and ambience."),
                ],
                1,
            ),
            ui_at: None,
            cursor_gauntlet: true,
            item_hover: true,
            crossbar: Crossbar::Auto,
            stick_toggle: true,
            online: false,
        },
        journal: JournalData::default(),
        about: AboutData { update: Some(s("412")), build: s("b7f3a21"), keys: 247, credits: vec![] },
        scroll: 0.0,
    }
}

fn stats_journal() -> JournalData {
    JournalData {
        rail: STATS_SECTIONS
            .iter()
            .map(|(id, l)| JournalRow { id: s(id), label: s(l), heading: None, done: false, timed: false })
            .collect(),
        on: s("character"),
        detail: vec![
            Block::Name(s("Aldric")),
            Block::Meta(vec![s("Breton"), s("Spellsword"), s("Level 12")]),
            Block::Meter { label: s("Health"), now: 84.0, max: 120.0, tone: Tone::Blood },
            Block::Meter { label: s("Fatigue"), now: 140.0, max: 160.0, tone: Tone::Bone },
            Block::Meter { label: s("Magicka"), now: 40.0, max: 95.0, tone: Tone::Verdigris },
            Block::Stats(vec![
                (s("Gold"), s("1,204")),
                (s("Level"), s("12")),
                (s("Encumbrance"), s("88 / 210")),
                (s("Reputation"), s("Respected")),
            ]),
            Block::Skill {
                label: s("Long Blade"),
                value: 112.0,
                mastered: true,
                tick: s("3 / 9 uses to the next point"),
            },
        ],
        doors: vec![
            CardAct::new("Pack", "pack", false),
            CardAct::new("Spellbook", "spellbook", false),
            CardAct::new("Growth (2)", "growth", true),
        ],
    }
}

fn quests_journal() -> JournalData {
    let r = |id: &str, l: &str, h: Option<&str>, done, timed| JournalRow {
        id: s(id),
        label: s(l),
        heading: h.map(s),
        done,
        timed,
    };
    JournalData {
        rail: vec![
            r("q1", "The Wayrest Courier", Some("Active"), false, true),
            r("q2", "A Vampire in the Crypt", None, false, false),
            r("q3", "Lady Brisienna's Letter", Some("Archive"), true, false),
        ],
        on: s("q1"),
        detail: vec![
            Block::Name(s("The Wayrest Courier")),
            Block::Meta(vec![s("Merchants"), s("Time remains: 2 days")]),
            Block::Para(s("Deliver the sealed letter to Lord Kain in Wayrest before the courier's time runs out. The seal must not be broken.")),
            Block::Divider(s("The trail")),
            Block::Entry(s("A merchant in Daggerfall handed you a sealed letter.")),
            Block::Entry(s("The road east is watched by brigands.")),
        ],
        doors: vec![CardAct::new("Track", "track", true)],
    }
}

fn controls() -> ControlsData {
    let k = |a: &str, key: &str, unsaved, clash, subs: Vec<String>| KeyRow {
        action: s(a),
        label: s(a),
        key: s(key),
        unsaved,
        clash,
        subs,
    };
    ControlsData {
        using_primary: true,
        armed: None,
        prompt: Some(Prompt::Replace {
            action: s("Jump"),
            holders: vec![],
            using_primary: true,
            rows: vec![s("Space is already bound to Float up."), s("Move it to Jump?")],
            can_share: true,
        }),
        owed: 1,
        notice: None,
        dupes_ok: true,
        groups: vec![KeyGroup {
            title: s("Movement"),
            rows: vec![
                k("Move forward", "W", false, Clash::None, vec![]),
                k("Jump", "Space", true, Clash::Shared, vec![s("Also: Float up")]),
                k("Crouch", "C", false, Clash::Dupe, vec![]),
            ],
        }],
        fixed: vec![(s("Travel map"), s("V"))],
        scroll: 0.0,
    }
}

fn post() -> PostData {
    let p = |id: &str, subj: &str, from: &str, read, item: Option<&str>| PostPiece {
        id: s(id),
        subject: s(subj),
        from: s(from),
        day: s("8 Oct"),
        read,
        claimed: false,
        item: item.map(|n| PostItem { name: s(n), rarity: Some(s("rare")) }),
        ware: None,
        gift: vec![],
    };
    PostData {
        state: PostBoxState::Ready,
        post: vec![
            p("a", "Spoils of the Hour", "The Spire", false, Some("Ebony Dagger")),
            p("b", "Spoils of the Hour", "The Spire", false, Some("Daedric Boots")),
            p("c", "Welcome to the realm", "The developers", true, None),
        ],
        busy: false,
        claiming_all: false,
        opened: None,
        said: Some((s("Ebony Dagger is in your pack."), true)),
        reports: Some(Some(2)),
        report: None,
        scroll: 0.0,
    }
}

fn pass() -> PassData {
    PassData {
        season_name: s("The Season of Gears"),
        season_look: s("Brass, steam and the Dwemer's old songs."),
        stages: vec![
            PassStage { numeral: s("I"), name: s("Spark"), when: StageWhen::Done(s("1 Nov")) },
            PassStage { numeral: s("II"), name: s("Gear"), when: StageWhen::Open(s("30 Nov")) },
            PassStage { numeral: s("III"), name: s("Engine"), when: StageWhen::Soon(s("1 Dec")) },
        ],
        found: Some((40, 120)),
        cannot: None,
        soon: None,
        note: None,
        covers: vec![
            FolioCover { track: Track::Free, name: s("The Brass Folio"), items: 12, owned: 3, unlock: None },
            FolioCover {
                track: Track::Premium,
                name: s("The Gilded Folio"),
                items: 12,
                owned: 0,
                unlock: Some(ItemState::Afford { price: 1200 }),
            },
        ],
        spread: None,
        challenges: vec![
            Challenge { what: s("Win duels in the Arena"), n: 2, of: 5, aurum: 30, done: false },
            Challenge { what: s("Close a breach"), n: 1, of: 1, aurum: 50, done: true },
        ],
        over: false,
        can_get_aurum: true,
        armed: None,
        going: None,
        scroll: 0.0,
    }
}

fn account(stage: Stage) -> AccountData {
    AccountData {
        stage,
        busy: false,
        error: None,
        note: None,
        values: vec![(FieldKey::Handle, s("aldric")), (FieldKey::Password, s("hunter22"))],
        focus: Some(FieldKey::Password),
        agreed: [true, false],
        discord_on: true,
        discord_only: false,
        discord_first: false,
        discord_link: false,
        account: (stage == Stage::In).then(|| AccountInfo {
            name: s("Aldric"),
            handle: Some(s("aldric")),
            guest_name: None,
            kind: Some(s("linked")),
            registered: Some(s("Sep 21, 2026")),
            played_s: 112_320.0,
            recovery_left: Some(4),
            record: vec![(Deed::Duels, s("14")), (Deed::Gates, s("3")), (Deed::Silver, s("1,240"))],
            duels: Some((9, 5)),
            renown: vec![RenownTrack { name: Some(s("Aldric")), level: s("Known"), xp: 1200, progress: s("40%") }],
            name_as: Some(s("character")),
        }),
        codes: vec![],
        closable: true,
        scroll: 0.0,
    }
}

fn season() -> SeasonData {
    SeasonData {
        sections: Some(vec![
            SeasonSection {
                id: s("arena"),
                title: s("Arena season"),
                sub: s("Season 3"),
                lead: Some(s("The season's best fighters are crowned when it ends.")),
                foot: None,
                left_ms: 31.0 * 86400e3 + 4.0 * 3600e3,
                when: s("Sat 21 Nov 18:00"),
                opens: false,
                rows: vec![
                    SeasonRow {
                        id: s("rank"),
                        name: s("Your rank"),
                        standing: Some(s("#12")),
                        about: s("Win duels to climb."),
                        door: Some(SeasonDoor::Arena),
                    },
                    SeasonRow {
                        id: s("champ"),
                        name: s("Champion"),
                        standing: Some(s("Sureme")),
                        about: s("Holds the laurel."),
                        door: None,
                    },
                ],
            },
            SeasonSection {
                id: s("seats"),
                title: s("The palace seats"),
                sub: s("Guilds hold the seats"),
                lead: None,
                foot: Some(s("Seats change hands when the season turns.")),
                left_ms: 4.0 * 3600e3 + 7.0 * 60e3,
                when: s("Fri 20 Nov 22:00"),
                opens: true,
                rows: vec![SeasonRow {
                    id: s("spire"),
                    name: s("The Spire"),
                    standing: None,
                    about: s("Its boards are open."),
                    door: Some(SeasonDoor::Spire),
                }],
            },
        ]),
        scroll: 0.0,
    }
}

pub fn shots(v: &View, art: &super::ShotArt) -> Vec<Shot> {
    let mut out: Vec<Shot> = Vec::new();
    let mut add = |name: &str, sheet: Sheet<Intent>| out.push((name.to_string(), sheet));
    let over = |sheet: Sheet<Intent>| {
        let mut w = Sheet::new();
        w.image(v.screen(), art.world);
        w.extend(sheet);
        w
    };
    let erase = |sheet: Sheet<MenuRequest>| sheet.map(|r| ask_of(&r));

    let home = data(Mode::Boot, Section::Home);
    add("menu-home", erase(sheet(v, &home)));
    add("menu-home-offline", erase(sheet(v, &MenuData { home_level: HomeLevel::Offline, ..home.clone() })));
    add("menu-shell-continue", erase(sheet(v, &data(Mode::Boot, Section::Continue))));
    add("menu-settings", erase(sheet(v, &data(Mode::Boot, Section::Settings))));
    let mut ovh = data(Mode::Boot, Section::Overhauls);
    ovh.scroll = 0.0;
    add("menu-overhauls", erase(sheet(v, &ovh)));
    let mut ovh2 = ovh.clone();
    ovh2.scroll = 380.0;
    add("menu-overhauls-colours", erase(sheet(v, &ovh2)));
    let mut ctl = data(Mode::Boot, Section::Settings);
    ctl.settings.category = 6;
    ctl.settings.controls = Some(controls());
    add("menu-controls", erase(sheet(v, &ctl)));

    let pause = data(Mode::Pause, Section::Home);
    add("menu-pause-system", over(erase(sheet(v, &pause))));
    let mut scrolled = pause.clone();
    scrolled.settings.scroll = 260.0;
    add("menu-pause-settings-scrolled", over(erase(sheet(v, &scrolled))));
    add("menu-pause-overhauls", over(erase(sheet(v, &MenuData { sys: Section::Overhauls, ..pause.clone() }))));
    add(
        "menu-pause-stats",
        over(erase(sheet(v, &MenuData { pause_tab: PauseTab::Stats, journal: stats_journal(), ..pause.clone() }))),
    );
    add(
        "menu-pause-quests",
        over(erase(sheet(v, &MenuData { pause_tab: PauseTab::Quests, journal: quests_journal(), ..pause.clone() }))),
    );
    add("menu-pause-about", over(erase(sheet(v, &MenuData { sys: Section::About, ..pause.clone() }))));

    let win = |w: Window| MenuData { window: Some(w), ..pause.clone() };
    add("menu-post", over(erase(sheet(v, &win(Window::Post(post()))))));
    let mut opened = post();
    opened.opened = Some(Opened {
        id: s("a"),
        body: Some(s("The Hour broke under your blade. What it held is yours.")),
        failed: false,
    });
    add("menu-post-piece", over(erase(sheet(v, &win(Window::Post(opened))))));
    let mut rep = post();
    rep.said = None;
    rep.report = Some(ReportView::Compose(ComposeData {
        session: Session::In,
        kind: Some(ReportKind::Bug),
        subject: s("Door in Wayrest will not open"),
        body: s("The east door of the Wayrest palace stays shut after the guard talks."),
        focus: Some(dfo_ui_enhanced::menu::enhanced_report::Field::Body),
        context: ReportContext { update: Some(s("412")), build: Some(s("b7f3a21")), app: Some(s("desktop")) },
        sending: false,
        mine: Some(vec![]),
        mine_error: false,
    }));
    add("menu-report", over(erase(sheet(v, &win(Window::Post(rep))))));
    add("menu-season", over(erase(sheet(v, &win(Window::Season(season()))))));
    add(
        "menu-account",
        erase(sheet(v, &MenuData { window: Some(Window::Account(account(Stage::Login))), ..home.clone() })),
    );
    add("menu-account-in", over(erase(sheet(v, &win(Window::Account(account(Stage::In)))))));

    let mut p = Sheet::new();
    p.backdrop(v.screen());
    p.extend(enhanced_pass::sheet(v, Rect::new(40.0, 30.0, v.w - 80.0, v.h - 60.0), &pass()).map(|r| ask_of(&r)));
    add("menu-pass", p);
    let mut sp = pass();
    sp.spread = Some(Spread {
        track: Track::Free,
        name: s("The Brass Folio"),
        premium: false,
        spent: Some(300),
        pages: vec![
            PassPage { numeral: s("I"), lock: None, owned: Some((1, 3)) },
            PassPage { numeral: s("II"), lock: Some(Some(200)), owned: None },
            PassPage { numeral: s("III"), lock: Some(Some(600)), owned: None },
        ],
        page: 0,
        items: vec![
            PassItem {
                grant: s("glyph:cog"),
                name: s("Dwemer Cog"),
                kind: s("Glyph"),
                state: ItemState::Held,
                worn: true,
                look: false,
            },
            PassItem {
                grant: s("icon:aetherium"),
                name: s("Aetherium"),
                kind: s("Icon"),
                state: ItemState::Afford { price: 100 },
                worn: false,
                look: false,
            },
            PassItem {
                grant: s("title:x"),
                name: s("Tinkerer"),
                kind: s("Title"),
                state: ItemState::Short { price: 400, need: 160 },
                worn: false,
                look: false,
            },
        ],
    });
    sp.armed = Some(s("icon:aetherium"));
    sp.scroll = 330.0;
    let mut p = Sheet::new();
    p.backdrop(v.screen());
    p.extend(enhanced_pass::sheet(v, Rect::new(40.0, 30.0, v.w - 80.0, v.h - 60.0), &sp).map(|r| ask_of(&r)));
    add("menu-pass-spread", p);

    add(
        "menu-chunk",
        over(enhanced_chunk::sheet(v, "Failed to fetch dynamically imported module").map(|r| ask_of(&r))),
    );
    let mut b = Sheet::new();
    b.backdrop(v.screen());
    let r = Rect::new(40.0, 40.0, 240.0, 38.0);
    b.extend(
        bring_online_button::sheet(v, r, bring_online_button::bring_online_button(false, false, true))
            .map(|r| ask_of(&r)),
    );
    b.extend(
        bring_online_button::sheet(v, r.shift(0.0, 50.0), bring_online_button::bring_online_button(true, false, false))
            .map(|r| ask_of(&r)),
    );
    add("menu-bring", b);
    out
}
