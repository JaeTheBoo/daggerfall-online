//! Snapshots of the goods group.
use super::{ask_of, Shot, ShotArt};
use dfo_intent::Intent;
use dfo_ui_enhanced::goods::char_sheet::{self, SheetModel, SheetView, SkillGroup, SkillRow, Special};
use dfo_ui_enhanced::goods::common::{ItemLine, Rarity};
use dfo_ui_enhanced::goods::inventory::{
    self, CardAct, InventoryData, ItemAct, ItemCard, RemoteKind, RemoteSide, Salvage, Side, WornPanel,
};
use dfo_ui_enhanced::goods::merchant_panel::{self, MerchantButton, MerchantData};
use dfo_ui_enhanced::goods::player_trade::{self, Phase, PlayerTradeData};
use dfo_ui_enhanced::goods::shop::{self, Flow, Press, ShopData, Stage, Ware, WarePanel, WareRow};
use dfo_ui_enhanced::goods::spellbook::{self, BookData, EffectNumbers, EffectRow, SpellRow};
use dfo_ui_enhanced::goods::tavern::{self, MenuRow, TavernData, TavernScreen};
use dfo_ui_enhanced::goods::trade::{self, Mode, TradeData, TradeRow};
use dfo_ui_enhanced::sheet::View;

fn line(id: u64, name: &str) -> ItemLine {
    ItemLine { id, name: name.into(), weight: 1.5, ..Default::default() }
}

fn rich(id: u64, name: &str, rarity: Option<Rarity>, wear: Option<f64>, art: &ShotArt) -> ItemLine {
    ItemLine {
        rarity,
        wear,
        icon: art.item(id),
        icon_cut: art.cut(id),
        material: Some("Steel".into()),
        word: Some("Used".into()),
        ..line(id, name)
    }
}

const NAMES: [&str; 14] = [
    "Dwarven Longsword",
    "Iron Dagger",
    "Steel Claymore",
    "Elven Bow",
    "Arrow",
    "Silver Mace",
    "Ebony Katana",
    "Orcish Axe",
    "Glass Saber",
    "Daedric Dai-Katana",
    "Iron Staff",
    "Steel Shortsword",
    "Mithril Broadsword",
    "Adamantium Flail",
];

fn pack(art: &ShotArt) -> InventoryData {
    let tiers = [None, Some(Rarity::Magic), Some(Rarity::Rare), None, Some(Rarity::Legendary)];
    let page: Vec<ItemLine> = NAMES
        .iter()
        .enumerate()
        .map(|(i, n)| ItemLine {
            stack: if *n == "Arrow" { Some(24) } else { None },
            ..rich(100 + i as u64, n, tiers[i % 5], if i % 3 == 0 { Some(25.0 + i as f64 * 5.0) } else { None }, art)
        })
        .collect();
    InventoryData {
        owner: Some("Aldric".into()),
        open: true,
        tabs: ["Weapons", "Armor", "Clothing", "Magic", "Potions", "Ingredients", "Books", "Valuables", "Misc"]
            .iter()
            .enumerate()
            .map(|(i, l)| (l.to_string(), if i == 0 { 14 } else { (i * 3) % 7 }))
            .collect(),
        tab: 0,
        page,
        marks: vec![(101, "1".into())],
        panels: vec![
            (
                "head",
                WornPanel {
                    top: Some(rich(1, "Steel Helm", None, Some(80.0), art)),
                    held: 1,
                    armour: Some("+5".into()),
                    hood: false,
                },
            ),
            ("cloaks", WornPanel { top: Some(line(9, "Wool Cloak")), held: 2, armour: None, hood: true }),
            (
                "chestarmor",
                WornPanel {
                    top: Some(rich(2, "Chain Cuirass", Some(Rarity::Rare), Some(60.0), art)),
                    held: 1,
                    armour: Some("+7".into()),
                    hood: false,
                },
            ),
            ("shirt", WornPanel { top: Some(line(10, "Plain Shirt")), held: 1, armour: None, hood: false }),
            (
                "rhand",
                WornPanel {
                    top: Some(rich(3, "Dwarven Longsword", Some(Rarity::Magic), Some(35.0), art)),
                    held: 1,
                    armour: None,
                    hood: false,
                },
            ),
            (
                "legarmor",
                WornPanel { top: Some(line(11, "Leather Greaves")), held: 1, armour: Some("+3".into()), hood: false },
            ),
            ("feet", WornPanel { top: Some(line(12, "Boots")), held: 1, armour: None, hood: false }),
        ],
        shelf: vec![
            ("Ring", [Some(rich(4, "Ruby Ring", Some(Rarity::Legendary), None, art)), None]),
            ("Amulet", [Some(line(13, "Amulet")), None]),
        ],
        lantern: None,
        mount: Some(line(5, "Horse")),
        cart: Some(line(6, "Small Cart")),
        using_wagon: false,
        cape_shown: true,
        doll: None,
        carry: (101, 120),
        gold: 18402,
        count: 31,
        picked: None,
        remote: None,
        notice: None,
        salvage: None,
        codex: true,
        batch: true,
        gold_button: true,
        gold_entry: None,
        armour: Some("4.3".into()),
        bag_door: false,
        asking: None,
        scroll: [0.0; 2],
    }
}

fn body_loot(art: &ShotArt) -> RemoteSide {
    RemoteSide {
        kind: RemoteKind::Container,
        title: "Orc Warlord".into(),
        items: ["Orcish Helm", "Gold Ring", "Iron Arrow", "Potion of Healing", "Daedra Heart"]
            .iter()
            .enumerate()
            .map(|(i, n)| ItemLine {
                rarity: if i == 1 { Some(Rarity::Rare) } else { None },
                quest: if i == 4 { Some(String::new()) } else { None },
                ..rich(500 + i as u64, n, None, None, art)
            })
            .collect(),
        weight: 9.25,
        capacity: None,
        pile: vec![
            inventory::PileBody { name: "Orc Warlord".into(), count: 5, open: true },
            inventory::PileBody { name: "Orc".into(), count: 2, open: false },
        ],
        wagon: Some(false),
        bag: None,
        sort: true,
        vault: false,
        filter: None,
        none_match: false,
        menus: Vec::new(),
        menu_open: None,
        typing: false,
    }
}

fn card(art: &ShotArt) -> ItemCard {
    ItemCard {
        line: rich(102, "Steel Claymore", Some(Rarity::Rare), Some(70.0), art),
        big: art.item(102),
        meta: Some("Rare · Steel".into()),
        powers: vec!["+6 Strength".into(), "Absorbs 10% of damage as health".into()],
        notes: vec![],
        stats: vec![
            ("Damage".into(), "3 - 18".into()),
            ("Hands".into(), "Two-handed".into()),
            ("Weight".into(), "9.00 kg".into()),
            ("Condition".into(), "70%".into()),
        ],
        acts: ["Wear", "Drop", "Lock", "Junk", "Salvage", "Info", "Link in chat"]
            .iter()
            .enumerate()
            .map(|(i, l)| CardAct {
                label: l.to_string(),
                act: [
                    ItemAct::Wear,
                    ItemAct::Drop,
                    ItemAct::Lock,
                    ItemAct::Junk,
                    ItemAct::Salvage,
                    ItemAct::Info,
                    ItemAct::Link,
                ][i],
                primary: i == 0,
                on: false,
                disabled: false,
            })
            .collect(),
    }
}

fn sheet_model() -> SheetModel {
    let skill = |n: &str, v: f64| SkillRow {
        name: n.into(),
        text: format!("{v}"),
        base: v,
        mastered: v > 60.0,
        tick: if v < 20.0 { "3 uses to the next point".into() } else { String::new() },
    };
    SheetModel {
        name: "Aldric".into(),
        race: "Breton".into(),
        career: "Spellsword".into(),
        level: 7,
        gold: 1840,
        health: (54, 70),
        fatigue: (120, 140),
        magicka: (30, 88),
        encumbrance: (82, 120),
        attributes: ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"]
            .iter()
            .enumerate()
            .map(|(i, n)| (n.to_string(), 40 + i as i64 * 5))
            .collect(),
        specials: vec![
            Special { label: "Resistance to Magic".into(), advantage: true, race: true },
            Special { label: "Critical weakness to Poison".into(), advantage: false, race: false },
        ],
        groups: vec![
            SkillGroup {
                name: "Primary".into(),
                career: true,
                skills: vec![skill("Long Blade", 64.0), skill("Destruction", 41.0), skill("Restoration", 33.0)],
            },
            SkillGroup {
                name: "Major".into(),
                career: true,
                skills: vec![skill("Block", 28.0), skill("Alteration", 22.0), skill("Medical", 18.0)],
            },
            SkillGroup {
                name: "Minor".into(),
                career: true,
                skills: vec![skill("Etiquette", 12.0), skill("Swimming", 25.0)],
            },
            SkillGroup { name: "Miscellaneous".into(), career: false, skills: vec![skill("Hand-to-Hand", 10.0)] },
        ],
        mentor: None,
        arena: Some((Some("Pit Dog".into()), char_sheet::arena_record(12, 3), None)),
        hand_to_hand: Some("Hand-to-Hand dmg: 1-2".into()),
        master: Some(1),
        growth: 2,
    }
}

fn book(art: &ShotArt) -> BookData {
    let fire = EffectNumbers { magnitude: Some((1, 10, 1, 4, 2)), ..Default::default() };
    BookData {
        magicka: Some(30),
        rows: vec![
            SpellRow {
                name: "Fireball".into(),
                cost: 42,
                effects: vec![EffectRow {
                    group: "Damage".into(),
                    subgroup: "Health".into(),
                    parts: spellbook::effect_parts(fire),
                }],
                target: Some("Area around caster".into()),
                element: Some("Fire".into()),
                initials: "FI".into(),
                ..Default::default()
            },
            SpellRow { name: "Heal".into(), cost: 12, slotted: Some(0), initials: "HE".into(), ..Default::default() },
            SpellRow { name: "Shalidor's Mirror".into(), cost: 25, initials: "SM".into(), ..Default::default() },
        ],
        icons: (0..12).map(|i| art.spell(i)).collect(),
        ..Default::default()
    }
}

fn counter(grid: bool) -> TradeData {
    let row = |id: u64, n: &str, p: Option<f64>| TradeRow { line: line(id, n), price: p, repair: None };
    TradeData {
        shop: Some("The Silver Anvil".into()),
        mode: Mode::Buy,
        grid,
        tab: 0,
        local: vec![row(1, "Iron Dagger", None), row(2, "Leather Boots", None)],
        remote: NAMES
            .iter()
            .take(8)
            .enumerate()
            .map(|(i, n)| row(10 + i as u64, n, Some(40.0 + i as f64 * 25.0)))
            .collect(),
        selected: None,
        lot: 240.0,
        gold: 1840.0,
        steal: Some(true),
        junk: 2,
        action: ("Buy".into(), true),
        boxed: None,
        scroll: [0.0; 2],
    }
}

fn shop_flow() -> Flow {
    Flow { stage: Stage::In, handle: Some("aldric".into()), shop: Some(true), aurum: Some((true, 900)) }
}

fn ware(id: &str, name: &str, price: i64) -> WarePanel {
    let row = WareRow { sale: true, price: Some(price * 3 / 4), deal: true, ..Default::default() };
    let st = shop::ware_state(Some(&shop_flow()), Ware { aurum: true, price, cents: 0 }, Some(row), false, false);
    WarePanel {
        id: id.into(),
        name: name.into(),
        kind: "Aura".into(),
        look: "A cape of blue-violet fire on your back.".into(),
        tier: Some("premium".into()),
        pre_alpha: true,
        window: Some(("Today's deal".into(), String::new(), false)),
        art: None,
        state: st,
        in_aurum: true,
        money: None,
        press: Some((format!("Buy for {} Aurum", shop::num(st.price)), Press::BuyAurum)),
        armed: false,
    }
}

fn shop_data() -> ShopData {
    ShopData {
        balance: Some(900),
        sections: vec![("Daily Deals".into(), 3), ("Auras".into(), 4), ("Bundles".into(), 3)],
        section: 1,
        carousel: vec![ware("aura:eternal", "Eternal Flame", 1200), ware("title:genesis", "Genesis", 800)],
        slide: 0,
        paused: false,
        panels: vec![ware("aura:dominion", "Dominion", 600), ware("aura:frost", "Frostbound", 1000)],
        deals: None,
        say: Some(("Bought.".into(), false)),
        who: shop::shop_who_text(Some(&shop_flow())),
        scroll: 0.0,
        folios: None,
    }
}

fn swap() -> PlayerTradeData {
    PlayerTradeData {
        peer: "Brynja".into(),
        tab: 0,
        pack: vec![line(1, "Iron Dagger"), line(2, "Silver Ring"), line(4, "Elven Bow")],
        offer: vec![line(3, "Potion of Healing")],
        theirs: vec![line(20, "Ebony Katana")],
        my_gold: "100".into(),
        purse: 1840,
        their_gold: 250,
        my_lock: false,
        their_lock: true,
        my_confirm: false,
        both_locked: false,
        has_content: true,
        withdrawing: false,
        phase: Phase::Open,
        status: player_trade::status_text(Phase::Open, "", false, false, false, "Brynja", 8),
        selected: None,
    }
}

pub fn shots(v: &View, art: &ShotArt) -> Vec<Shot> {
    let mut out: Vec<Shot> = Vec::new();
    let world = |s: dfo_ui_enhanced::sheet::Sheet<Intent>| {
        let mut w = dfo_ui_enhanced::sheet::Sheet::new();
        w.image(v.screen(), art.world);
        w.extend(s);
        w
    };
    let d = pack(art);
    out.push(("goods-pack".into(), world(inventory::sheet(v, &d).map(|r| ask_of(&r)))));
    let mut d2 = pack(art);
    d2.remote = Some(body_loot(art));
    d2.picked = Some((102, Side::Local, card(art)));
    out.push(("goods-pack-loot".into(), world(inventory::sheet(v, &d2).map(|r| ask_of(&r)))));
    d2.picked = None;
    d2.scroll = inventory::scroll_max(v, &d2);
    out.push(("goods-pack-loot-scrolled".into(), world(inventory::sheet(v, &d2).map(|r| ask_of(&r)))));
    let mut d3 = pack(art);
    d3.open = false;
    d3.remote = Some(body_loot(art));
    out.push(("goods-loot".into(), world(inventory::sheet(v, &d3).map(|r| ask_of(&r)))));
    let mut d4 = pack(art);
    d4.salvage = Some(Salvage { chosen: vec![101, 102], refused: vec![104], shards: 5, sweeps: vec![(0, 3), (1, 2)] });
    d4.gold_entry = Some("250".into());
    out.push(("goods-pack-salvage".into(), world(inventory::sheet(v, &d4).map(|r| ask_of(&r)))));
    let m = sheet_model();
    for (i, name) in ["character", "attributes", "skills", "specials"].iter().enumerate() {
        out.push((
            format!("goods-sheet-{name}"),
            char_sheet::sheet(v, &m, SheetView { section: i, all_skills: i == 2 }).map(|r| ask_of(&r)),
        ));
    }
    let b = book(art);
    out.push(("goods-spellbook".into(), world(spellbook::sheet(v, &b).map(|r| ask_of(&r)))));
    let mut b2 = book(art);
    b2.choosing_icon = true;
    b2.renaming = Some("Fireball".into());
    out.push(("goods-spellbook-icons".into(), world(spellbook::sheet(v, &b2).map(|r| ask_of(&r)))));
    out.push(("goods-trade".into(), world(trade::sheet(v, &counter(false)).map(|r| ask_of(&r)))));
    let mut t = counter(true);
    let first = t.remote[0].line.clone();
    t.selected = Some((
        first.id,
        trade::Side::Remote,
        trade::Detail {
            line: first,
            bits: "1.50 kg".into(),
            quote: Some("Price 40 gold".into()),
            qty: None,
            ready: None,
        },
    ));
    out.push(("goods-trade-grid".into(), world(trade::sheet(v, &t).map(|r| ask_of(&r)))));
    t.scroll = trade::scroll_max(v, &t);
    out.push(("goods-trade-grid-scrolled".into(), world(trade::sheet(v, &t).map(|r| ask_of(&r)))));
    out.push(("goods-shop".into(), world(shop::sheet(v, &shop_data()).map(|r| ask_of(&r)))));
    let mut sd = shop_data();
    sd.scroll = shop::scroll_max(v, &sd);
    out.push(("goods-shop-scrolled".into(), world(shop::sheet(v, &sd).map(|r| ask_of(&r)))));
    let md = MerchantData {
        title: "The Iron Anvil".into(),
        buttons: ["Repair item", "Talk", "Sell", "Exit"]
            .iter()
            .enumerate()
            .map(|(i, l)| MerchantButton { label: l.to_string(), icon: (i % 2 == 0).then_some(art.swatch) })
            .collect(),
    };
    out.push(("goods-merchant".into(), world(merchant_panel::sheet(v, &md).map(|r| ask_of(&r)))));
    out.push(("goods-player-trade".into(), world(player_trade::sheet(v, &swap()).map(|r| ask_of(&r)))));
    let name = Some("The Bawdy Dragon".to_string());
    let main =
        TavernData { name: name.clone(), screen: TavernScreen::Main { has_room: false, pack_price: 25 }, boxed: None };
    out.push(("goods-tavern".into(), world(tavern::sheet(v, &main).map(|r| ask_of(&r)))));
    let menu = vec![
        MenuRow::Header("- Food -".into()),
        MenuRow::Item { name: "Roast fowl".into(), price: 6 },
        MenuRow::Item { name: "Bread and cheese".into(), price: 2 },
        MenuRow::Header("- Drinks -".into()),
        MenuRow::Item { name: "Ale".into(), price: 1 },
    ];
    let m2 = TavernData { name: name.clone(), screen: TavernScreen::Menu(menu), boxed: None };
    out.push(("goods-tavern-menu".into(), world(tavern::sheet(v, &m2).map(|r| ask_of(&r)))));
    let room = TavernScreen::Room { ask: tavern::DAYS_FALLBACK.into(), days: "3".into() };
    let m3 = TavernData {
        name,
        screen: room,
        boxed: Some((
            vec!["You buy a pack of Iliac Hand cards for 25 gold. Use it from your pack to open it.".into()],
            false,
        )),
    };
    out.push(("goods-tavern-room".into(), world(tavern::sheet(v, &m3).map(|r| ask_of(&r)))));
    out
}
