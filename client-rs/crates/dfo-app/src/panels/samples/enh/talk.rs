//! Snapshots of the talk group.
use super::{ask_of, Shot};
use dfo_intent::Intent;
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_enhanced::talk::*;

fn over_world<R: Clone + std::fmt::Debug>(v: &View, art: &super::ShotArt, s: Sheet<R>) -> Sheet<Intent> {
    let mut out = Sheet::new();
    out.image(v.screen(), art.world);
    out.extend(s.map(|r| ask_of(&r)));
    out
}

struct Talker;

impl talk_panel::TalkState for Talker {
    fn conversation(&self) -> Vec<talk_panel::TalkLine> {
        use talk_panel::TalkLine;
        vec![
            TalkLine { text: "Greetings, traveller. What brings you to Daggerfall?".into(), question: false },
            TalkLine { text: "Where is the Fighters Guild?".into(), question: true },
            TalkLine {
                text: "The Fighters Guild is in the north-east quarter, past the market.".into(),
                question: false,
            },
            TalkLine { text: "Tell me about Lord Woodborne.".into(), question: true },
        ]
    }
    fn conversation_selected(&self) -> i32 {
        2
    }
    fn copied(&self, i: usize) -> bool {
        i == 2
    }
    fn talk_option(&self) -> String {
        "whereIs".into()
    }
    fn last_category(&self) -> String {
        "location".into()
    }
    fn topic_mode(&self) -> String {
        "buildings".into()
    }
    fn npc_name(&self) -> String {
        "Thaurus Mennet".into()
    }
    fn regard(&self) -> Option<talk_panel::Regard> {
        Some(talk_panel::Regard {
            standing: "friend".into(),
            label: "Friendly".into(),
            value: "42".into(),
            share: 0.71,
            words: "They like you. They tell you more and ask less.".into(),
        })
    }
    fn tone(&self) -> usize {
        1
    }
    fn question(&self) -> String {
        "Where is The Bank of Daggerfall?".into()
    }
    fn topics(&self) -> Vec<String> {
        ["The Bank of Daggerfall", "The Fighters Guild", "The Mages Guild", "The Rusty Tankard", "Temple of Arkay"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    }
    fn selected(&self) -> i32 {
        0
    }
}

pub fn shots(v: &View, art: &super::ShotArt) -> Vec<Shot> {
    let mut out: Vec<Shot> = Vec::new();
    let b = dialog::MessageBox {
        rows: vec![
            dialog::DialogRow::line("A save named \"Wayrest road\" already stands."),
            dialog::DialogRow::line("Overwrite it?"),
        ],
        buttons: vec![3, 4],
        image: false,
    };
    out.push(("talk-dialog".into(), over_world(v, art, dialog::sheet(v, &b))));
    let opts = [("KeyY", "Y - yes"), ("KeyN", "N - no"), ("KeyD", "D - debate")]
        .map(|(c, l)| dialog::ChoiceOption { code: c.into(), label: Some(l.into()) });
    let lines = vec!["You stand accused of trespass.".to_string(), "How do you plead?".to_string()];
    out.push(("talk-choice".into(), over_world(v, art, dialog::choice_sheet(v, &lines, &opts, false))));
    let p = talk_panel::talk_panel_model(&Talker);
    let ui = talk_panel::TalkUi { regard_open: true, ..Default::default() };
    out.push(("talk-panel".into(), over_world(v, art, talk_panel::sheet(v, &p, &ui))));
    out.extend(more(v, art));
    out
}

fn more(v: &View, art: &super::ShotArt) -> Vec<Shot> {
    let mut out: Vec<Shot> = Vec::new();
    let mut push = |name: &str, s: Sheet<Intent>| out.push((format!("talk-{name}"), s));
    {
        use picker::*;
        let d = PickerData {
            items: (0..14).map(|i| format!("Skill {i}")).collect(),
            selected: 9,
            allow_cancel: true,
            first: 0,
        };
        push("picker", over_world(v, art, sheet(v, &d)));
    }
    {
        use input_box::*;
        let f = InputBoxFrame {
            rows: vec!["Name your horse:".into()],
            label: "> ".into(),
            value: "Shadowmere".into(),
            cursor: Some(6),
            hint: "Enter to accept".into(),
            caret_on: true,
            ..Default::default()
        };
        push("input", over_world(v, art, sheet(v, &f)));
    }
    {
        use level_up::*;
        let rows = STAT_KEYS
            .iter()
            .enumerate()
            .map(|(i, k)| StatRow {
                label: format!("{}{}", k[..1].to_uppercase(), &k[1..]),
                base: 50,
                value: 50 + (i == 0) as i32 * 2,
                live: 50 + (i == 0) as i32 * 2,
                delta: (i == 0) as i32 * 2,
                cost: 1,
                can_raise: true,
                can_lower: i == 0,
                blurb: "Raises the damage of every hit you land and how much you can carry.".into(),
                ..StatRow::default()
            })
            .collect();
        let f = LevelUpFrame {
            lane: "classic".into(),
            crown: Crown {
                name: "Ysolde".into(),
                race: "Breton".into(),
                career: "Spellsword".into(),
                lane: "classic".into(),
                from: 4,
                to: 5,
                health: Some(9),
                view_only: false,
            },
            progress: Progress { label: "Next level".into(), now: 3.0, max: 15.0, cap: false, carried: 1 },
            pool: 3,
            pool_label: "Points to spend".into(),
            rows,
            ribbon: (0..12)
                .map(|i| RibbonSkill {
                    name: format!("Skill {i}"),
                    value: 20 + i,
                    risen: i % 3 == 0,
                    group: "Primary".into(),
                    note: "Rose by 2".into(),
                })
                .collect(),
            ribbon_at: 4,
            vitals: ["Health", "Fatigue", "Magicka"]
                .iter()
                .zip(["blood", "", "verdigris"])
                .map(|(l, f)| Vital { label: l.to_string(), now: 40.0, max: 60.0, fill: f.into() })
                .collect(),
            ..LevelUpFrame::default()
        };
        push("levelup", over_world(v, art, sheet(v, &f)));
    }
    {
        use leveling_choice::*;
        let opt = |id: &str, title: &str, locked| LevelingOption {
            id: id.into(),
            title: title.into(),
            lines: vec!["Grow as Daggerfall did:".into(), "use skills, then rest to level.".into()],
            locked,
            lock_note: "Not on this realm".into(),
        };
        let d = LevelingData {
            options: vec![opt("classic", "Daggerfall", false), opt("virtue", "Oblivion", true)],
            cursor: 0,
            ..Default::default()
        };
        push("leveling", over_world(v, art, sheet(v, &d)));
    }
    {
        use rest::*;
        push("rest-select", over_world(v, art, sheet(v, &RestCard::Selection)));
        let r = Resting {
            mode: "timed".into(),
            total_hours: 3,
            hours_remaining: 5,
            health: 40.0,
            max_health: 60.0,
            vitals_line: "Health 40/60  Fatigue 80  Magicka 22".into(),
            vitals: Some(["40/60".into(), "80".into(), "22".into()]),
            clock_line: "Morndas, 9 of Sun's Height, 4:00 am".into(),
        };
        push("rest-resting", over_world(v, art, sheet(v, &RestCard::Resting(r))));
        push("rest-hours", over_world(v, art, sheet(v, &RestCard::Hours { loiter: false, value: "8".into() })));
    }
    {
        use death::*;
        let d = DeathData {
            online: true,
            respawn_in: Some(7),
            can_rise: true,
            fade: 1.0,
            wild: vec![
                ("Slain by Vex".into(), WildLine::Slain),
                ("Your pack lies where you fell.".into(), WildLine::Plain),
            ],
            ..Default::default()
        };
        push("death", over_world(v, art, sheet(v, &d)));
    }
    {
        use chargen::*;
        let data =
            |state: &str, pane| ChargenData { state: state.into(), biography_off: false, race_confirm: false, pane };
        push("chargen-gender", over_world(v, art, sheet(v, &data("gender", gender_pane("female")))));
        push("chargen-classmethod", over_world(v, art, sheet(v, &data("classMethod", class_method_pane()))));
        let names = ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];
        let attrs: Vec<Row> =
            names.iter().map(|n| Row { name: n.to_string(), value: Some(50), ..Row::default() }).collect();
        let stats = ChargenPane::Stats {
            pool: 4,
            total: "400 → 404".into(),
            rows: attrs,
            cursor: 0,
            help: ("Strength".into(), "Raises the damage of every hit you land.".into()),
            derived: vec![("Damage".into(), "+0".into()), ("Hit points".into(), "26".into())],
        };
        push("chargen-stats", over_world(v, art, sheet(v, &data("stats", stats))));
        push("chargen-reflexes", over_world(v, art, sheet(v, &data("reflexes", reflex_pane("Average")))));
    }
    {
        use book::*;
        let d = BookData {
            title: "The Real Barenziah".into(),
            author: "Anonymous".into(),
            lines: (0..60)
                .map(|i| BookLine {
                    text: if i == 0 {
                        "The Real Barenziah".into()
                    } else {
                        format!("Line {i} of the tale, set long enough to wrap on the leaf.")
                    },
                    center: i == 0,
                    face: if i == 0 { 5 } else { 4 },
                    color: None,
                })
                .collect(),
            spread: 0,
        };
        push("book", over_world(v, art, sheet(v, &d)));
    }
    {
        use chronicle::*;
        let entry = |i: usize, head: &str| ChronEntry {
            head: Some(head.into()),
            body: vec!["Lady Brisienna asks you to meet her at the Rusty Relic.".into()],
            index: i,
            place: (i == 0).then(|| "Daggerfall".into()),
            clock: (i == 0).then(|| "2 days left".into()),
            actions: vec![EntryAction { label: "Share".into(), act: "share".into() }],
            ..ChronEntry::default()
        };
        let mut folded = std::collections::BTreeSet::new();
        folded.insert(fold_key("quests", 1));
        let d = ChronicleData {
            name: Some("Ysolde".into()),
            people: true,
            section: "quests".into(),
            counts: vec![3, 1, 4, 6, 2],
            groups: vec![ChronGroup {
                chip: None,
                entries: vec![entry(0, "The Lady's Letter"), entry(1, "A Courier"), entry(2, "Old Debts")],
            }],
            folded,
            ..ChronicleData::default()
        };
        push("chronicle", over_world(v, art, sheet(v, &d)));
    }
    {
        use ports::*;
        let guild_view = guild(&GuildState {
            title: Some("The Fighters Guild".into()),
            member: true,
            service: "Training".into(),
            ..Default::default()
        });
        push("port-guild", over_world(v, art, port::sheet(v, &guild_view)));
        let b = BankState {
            city: Some("Daggerfall".into()),
            region_name: Some("Daggerfall".into()),
            account_label: "Account in Daggerfall".into(),
            account: "1200".into(),
            inventory: "340".into(),
            loan_due: "0".into(),
            loan_by: "-".into(),
            ..Default::default()
        };
        push("port-bank", over_world(v, art, port::sheet(v, &bank(&b))));
        let t = TransportState { horse: true, cart: false, ship: false, dragon: None };
        push("port-transport", over_world(v, art, port::sheet(v, &transport(&t))));
        let chunk = vec!["You have summoned me, mortal.".to_string(), "Will you do my bidding?".to_string()];
        push("port-daedra", over_world(v, art, port::sheet(v, &daedra(None, Some(art.swatch), &chunk, true, false))));
        let rows = vec!["Small ship  10000".to_string(), "Large galleon  30000".to_string()];
        push("port-purchase", over_world(v, art, port::sheet(v, &bank_purchase(true, &rows, 0, 0))));
    }
    {
        use start_choice::*;
        let titles = ["Shipwrecked", "Prisoner", "Pilgrim", "Mercenary", "Noble heir", "Thief", "Scholar", "Exile"];
        let d = StartData {
            options: titles
                .iter()
                .enumerate()
                .map(|(i, t)| StartOption {
                    id: t.to_lowercase(),
                    title: t.to_string(),
                    place: "Daggerfall, the Iliac Bay".into(),
                    body: "You wake on a cold shore with nothing but the clothes you wear.".into(),
                    locked: i == 7,
                    lock_note: "Not yet".into(),
                    homeland: i == 2,
                })
                .collect(),
            cursor: 1,
            text: StartText {
                eyebrow: "A new character".into(),
                heading: "Where does it begin?".into(),
                lead: "Choose where your story starts.".into(),
                homeland: "Homeland".into(),
                pick: "Begin here".into(),
                hint: "Click one · up/down and Enter · 1 to 8".into(),
            },
        };
        push("start", over_world(v, art, sheet(v, &d)));
    }
    {
        use pad_binds::*;
        let mut names = vec![None; bind_rows().len()];
        for (i, n) in [
            (0, "A"),
            (1, "RT"),
            (2, "B"),
            (3, "Y"),
            (4, "X"),
            (5, "View"),
            (7, "LT"),
            (8, "Menu"),
            (9, "L3"),
            (10, "R3"),
        ] {
            names[i] = Some(n.to_string());
        }
        let d = BindsData {
            names,
            armed: Some(3),
            note: NOTE_ARMED.into(),
            note_warn: false,
            dpad: pad::PLUS_DPAD_DEFAULTS,
            sens: (1.0, 1.25),
            scroll: 0.0,
        };
        push("binds", over_world(v, art, sheet(v, &d)));
        push("binds-scrolled", over_world(v, art, sheet(v, &BindsData { scroll: 1e6, ..d })));
    }
    {
        use rest::*;
        let cards = [
            ("rest-confirm", RestCard::Confirm { text: "Resting here is a crime. Rest anyway?".into() }),
            (
                "rest-refused",
                RestCard::Refused { lines: vec!["You have not rented a room here.".into()], loiter_offer: true },
            ),
            ("rest-hoursrefused", RestCard::HoursRefused { lines: vec!["You cannot rest that long.".into()] }),
            ("rest-channel", RestCard::Channel { title: "Resting by the fire".into(), frac: 0.4, meditate: false }),
            ("rest-campwait", RestCard::CampWait { title: "Waiting for Aldo".into() }),
            ("rest-ended", RestCard::Ended { lines: vec!["You wake up.".into()] }),
        ];
        for (name, card) in cards {
            push(name, over_world(v, art, sheet(v, &card)));
        }
    }
    {
        use chargen::*;
        use chargen_custom::*;
        let data = |pane| ChargenData { state: "customClass".into(), biography_off: false, race_confirm: false, pane };
        let dagger = Dagger { points: 8, at: 0.42, band: (0.18, 0.86), zero: 0.3, in_range: true, multiplier: 1.3 };
        let b = Builder {
            name: "Spellblade".into(),
            skills: ["Destruction", "Long Blade", "Alteration", "Restoration", "Dodging", "Mysticism"]
                .iter()
                .map(|n| Some(n.to_string()))
                .chain((0..6).map(|i| (i < 3).then(|| format!("Minor skill {i}"))))
                .collect(),
            stats: ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"]
                .iter()
                .enumerate()
                .map(|(i, n)| (n.to_string(), 45 + i as i32))
                .collect(),
            stat_cursor: 1,
            stat_pool: 3,
            help: ("Intelligence".into(), "Raises your spell points.".into()),
            hp: 12,
            advantages: 1,
            disadvantages: 0,
            rep_note: rep_note(&[("Merchants".into(), 2), ("Underworld".into(), -2)]),
            dagger: dagger.clone(),
            io: None,
            scroll: 0.0,
        };
        push("chargen-custom", over_world(v, art, sheet(v, &data(ChargenPane::CustomBuilder(b.clone())))));
        let io = ClassIo { export: false, note: Some("Loaded.".into()), paste: String::new() };
        let bottom = Builder { io: Some(io), scroll: 1e6, ..b };
        push("chargen-custom-io", over_world(v, art, sheet(v, &data(ChargenPane::CustomBuilder(bottom)))));
        let picker = ChargenPane::CustomPicker {
            title: picker_title(false, None, false),
            rows: ["Alchemy", "Alteration", "Archery", "Axe", "Backstabbing", "Blunt Weapon", "Centaurian", "Climbing"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            cursor: 2,
            scroll: 0.0,
        };
        push("chargen-custom-picker", over_world(v, art, sheet(v, &data(picker))));
        let adv = ChargenPane::CustomAdv {
            advantage: true,
            picks: vec![("Expertise".into(), Some("Long Blade".into())), ("Athleticism".into(), None)],
            dagger,
            scroll: 0.0,
        };
        push("chargen-custom-adv", over_world(v, art, sheet(v, &data(adv))));
        let rep = ChargenPane::CustomRep {
            points: 2,
            groups: REP_GROUPS.iter().enumerate().map(|(i, g)| (g.1.to_string(), if i == 0 { 2 } else { 0 })).collect(),
        };
        push("chargen-custom-rep", over_world(v, art, sheet(v, &data(rep))));
        let bx = ChargenPane::CustomBox { lines: vec!["Your class must have a name.".into()] };
        push("chargen-custom-box", over_world(v, art, sheet(v, &data(bx))));
    }
    {
        use ports::*;
        let ware = |n: &str, c| Ware { name: n.into(), icon: art.item(n.len() as u64), count: c };
        let pot = PotionState {
            gold: "340".into(),
            recipe: None,
            ingredients: ["Troll blood", "Ichor", "Wormwood", "Pearl", "Elixir vitae"]
                .iter()
                .map(|n| ware(n, 2))
                .collect(),
            cauldron: vec![ware("Ichor", 1)],
        };
        push("port-potion", over_world(v, art, port::sheet(v, &potion_maker(&pot))));
        let item = ItemMakerState {
            gold: "1200".into(),
            gold_cost: "450".into(),
            points: "300 / 900".into(),
            tab: 0,
            items: vec![ware("Dwarven mace", 1), ware("Steel cuirass", 1)],
            on: Some(0),
            selected: Some(ware("Dwarven mace", 1)),
            item_name: String::new(),
            keeps_name: false,
            powers: vec![EnchantRow {
                name: "Cast when used".into(),
                secondary: "Fireball".into(),
                ..Default::default()
            }],
            side_effects: vec![EnchantRow { name: "Extra weight".into(), forced: true, ..Default::default() }],
        };
        push("port-itemmaker", over_world(v, art, port::sheet(v, &item_maker(&item))));
        let mut sm = SpellMakerState {
            gold: "800".into(),
            gold_cost: "120".into(),
            sp_cost: "25".into(),
            max_sp: "90".into(),
            slots: [Some("Damage Health".into()), None, None],
            full: false,
            name: "Ember".into(),
            targets: ["Caster only", "By touch", "Single target at range", "Area around caster", "Area at range"]
                .iter()
                .enumerate()
                .map(|(i, t)| (t.to_string(), i != 0))
                .collect(),
            range_type: 2,
            elements: ["Fire based", "Cold based", "Poison based", "Shock based", "Magic based"]
                .iter()
                .map(|t| (t.to_string(), true))
                .collect(),
            element: 0,
            icon: art.spell(4),
            icon_index: 4,
            editor: None,
            picker: None,
        };
        push("port-spellmaker", over_world(v, art, port::sheet(v, &spell_maker(&sm))));
        sm.editor = Some(SpellEditor {
            effect: Some("Damage Health".into()),
            description: vec!["Damages the health of the target.".into()],
            fields: EDITOR_ROWS
                .iter()
                .flat_map(|(_, f)| f.iter())
                .map(|(k, _)| (k.to_string(), 2, !k.starts_with("chance")))
                .collect(),
            cost: "25".into(),
        });
        push("port-spelleditor", over_world(v, art, port::sheet(v, &spell_maker(&sm))));
        sm.editor = None;
        sm.picker = Some((0..40).map(|i| art.spell(i)).collect());
        push("port-iconpicker", over_world(v, art, port::sheet(v, &spell_maker(&sm))));
        let shop = SpellShopState {
            gold: 300,
            shop_name: Some("The Mages Guild of Daggerfall".into()),
            shelf: vec![("Fireball".into(), 420), ("Light".into(), 40), ("Heal".into(), 160)],
            selected: Some(0),
            spell: Some(ShopSpell {
                name: "Fireball".into(),
                icon: art.spell(12),
                cast_cost: 30,
                target: Some("Area at range".into()),
                element: Some("Fire".into()),
                effects: vec![("Damage Health".into(), "5-15 \u{00b7} at range".into())],
            }),
        };
        push("port-spellshop", over_world(v, art, port::sheet(v, &spell_shop(&shop))));
    }
    out
}
