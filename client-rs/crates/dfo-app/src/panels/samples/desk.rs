//! Offline sample state for the desk windows, from the crate's own example (dfo-ui-desk examples/desk.rs), each
//! with the JS mount's own data.
#![allow(dead_code, unused_imports, clippy::all)]

use dfo_arena::pvp::kit::kit_slot_of;
use dfo_ui::inventory::ItemCell;
use dfo_ui_desk::bank::{price_row, PurchaseRow};
use dfo_ui_desk::itemmaker::{EnchantRow, ItemMakerState, MakerLabels, MakerTab};
use dfo_ui_desk::lockpick::{LockView, Pin, PinPhase};
use dfo_ui_desk::profile::{ProfileState, ProfileView};
use dfo_ui_desk::pvpmenu::PvpMenuView;
use dfo_ui_desk::shipyard::{ForSale, ShipyardModel, ShipyardState};
use dfo_ui_desk::sky::{tone_life, tone_main, SkyLore, SkyStar, SkyState, SkyTone, SkyWords};
use dfo_ui_desk::social::PeerActions;
use dfo_ui_desk::spyglass::{GlassCard, GlassKeys, GlassModel, GlassTone};
use dfo_ui_desk::stats::{Attribute, Damage, Headline, Resist, StatsView, Swing, SwingFoe, Terms};
use dfo_ui_desk::wyrd::{Held, Today, Worn, WyrdState};
use dfo_ui_world::canvas::hex;
use dfo_ui_world::firmament::{NodeKind, StatLine};
use dfo_ui_world::naval::yard::YardState;

use crate::panels::desk::LockDoor;
use crate::panels::feed::Feed;

/// Every desk window's sample, as the example's shots draw them.
pub fn fill(f: &mut Feed) {
    let rows = [10, 14, 20]
        .iter()
        .map(|r| PurchaseRow { text: price_row("Price : %s gold", &(r * 1280).to_string()), model: None })
        .collect();
    f.bank = Some((false, rows));
    f.item_maker = Some(Box::new(EmptyPack));
    let acts = PeerActions {
        can_invite: true,
        why_not_friend: Some("already friends".into()),
        can_inspect: Some(true),
        can_trade: Some(false),
        why_not_trade: Some("too far".into()),
        ..PeerActions::default()
    };
    f.peer_menu = Some(("Ada".into(), "p1".into(), acts));
    let card = GlassCard {
        title: "The Gull".into(),
        tone: GlassTone::Pirate,
        sub: "A sloop, flying no flag".into(),
        study: 0.5,
        rows: vec![("Crew".into(), "about a dozen".into()), ("Cargo".into(), "low in the water".into())],
        hint: "Hold the glass on her to learn more".into(),
    };
    f.glass = Some((GlassModel { card: Some(card), zoom: 4.0 }, GlassKeys { glass: Some("G".into()), zoom: None }));
    let pin = |phase, y| Pin { phase, y, spool: false, false_set: false };
    f.lock = Some(LockDoor {
        what: "door".into(),
        difficulty: "Hard".into(),
        seed: 1234,
        gentle: false,
        answer: None,
        view: LockView {
            pins: vec![pin(PinPhase::Rising, 0.5), pin(PinPhase::Set, 1.0), pin(PinPhase::Rest, 0.0)],
            next: 1,
            picks: 3,
            skill: 40,
            ..LockView::default()
        },
    });
    f.wyrd = Some(Box::new(Night));
    f.shipyard = Some(Box::new(Slips));
    f.profile_card = Some((
        "p1".into(),
        ProfileView {
            name: "Ada".into(),
            line: "Level 12 Breton Mage".into(),
            attrs: Some([55, 60, 48, 52, 45, 50, 40, 65]),
            vitals: [90, 140, 120],
            state: ProfileState::Answered,
            ..ProfileView::default()
        },
    ));
    f.stats_card = Some(wanderer());
    // client-rs/conformance/shots/uia/desk-captain.js: level 4, 1,234 of 2,500 XP, three points, two stars held.
    let info = dfo_ui_desk::captain::CaptainInfo { xp: 1234.0, level: 4, points: 3, next: Some(2500.0) };
    f.captain = Some(crate::panels::desk::captain_data(info, vec!["helm".into(), "m_way1".into()]));
    if let Ok(rv) = Revenant::load() {
        f.sky = Some(Box::new(rv));
    }
    let made = vec![
        kit_slot_of(&serde_json::json!({ "id": "damage", "pick": 0, "icon": 2 }), 0),
        kit_slot_of(&serde_json::json!({ "id": "heal", "icon": 3 }), 1),
    ];
    f.pvp_kit = Some(PvpMenuView { made, lock_ms: 0.0, armed: None });
    f.coven = true;
    // The panesb mounts' own rows (dfo-ui-panes examples/panes/classic2.rs).
    use dfo_ui_panes::classic::{bank::BankView, potion::PotionView};
    f.bank_ledger = Some(BankView {
        account: "1250".into(),
        inventory: "300 (+40)".into(),
        loan_due: "200".into(),
        loan_by: "3 Rain's Hand".into(),
        has_loan: true,
    });
    let cell = |stack| ItemCell { stack, ..ItemCell::default() };
    let potion = PotionView {
        ingredients: [3, 1, 12, 2, 1, 5, 1].map(cell).to_vec(),
        cauldron: vec![cell(1); 3],
        name: "Potion of Healing".into(),
        gold: 850,
    };
    f.potion = Some((potion, ["Potion of Healing", "Potion of Stamina", "Orc Strength"].map(String::from).to_vec()));
    f.teleport = Some("Daggerfall".into());
    cards(f);
}

/// The panesc mounts' own rows (dfo-ui-panes examples/panes/plus2.rs).
fn cards(f: &mut Feed) {
    use dfo_ui_panes::cards::guild_ranks::RanksView;
    use dfo_ui_panes::cards::skin::{SkinSet, SkinSets, SkinWorn};
    use dfo_ui_panes::cards::tutorials::{Page, TutorialsView};
    let held = |r: &[usize]| r.to_vec();
    let powers = [
        ("invite", held(&[1])),
        ("remove", held(&[1])),
        ("promote", held(&[1])),
        ("deposit", held(&[1, 2, 3])),
        ("withdraw", held(&[])),
        ("vaultGrant", held(&[])),
        ("shop", held(&[])),
        ("logo", held(&[])),
        ("hallEntry", held(&[1])),
        ("decorate", held(&[1])),
        ("notes", held(&[1])),
    ];
    f.ranks = Some(RanksView {
        id: "g0123456789".into(),
        names: ["Guildmaster", "Officer", "Member", "Recruit"].map(String::from).to_vec(),
        counts: vec![1, 0, 0, 1],
        powers: powers.into_iter().map(|(p, r)| (p.to_string(), r)).collect(),
        master: true,
        busy: false,
    });
    // The sets' pictures are the vendored mods' PNGs, which the app does not load yet: the card draws them blank.
    let set = |index: usize, name: &str| SkinSet { index, name: name.into(), art: None };
    let riders = ["Light Fighter (female)", "Medium Fighter (male)", "Medium Fighter (female)", "Heavy Fighter (male)"];
    let sets = SkinSets {
        foot: vec![set(0, "Light Fighter (female)")],
        horse: riders.iter().enumerate().map(|(i, n)| set(i, n)).collect(),
        layered: vec![set(1, "Female"), set(2, "Male")],
    };
    f.skin_card = Some((sets, SkinWorn { on: true, layered: 3, ..SkinWorn::default() }));
    let rows = [
        ("welcome", "basics", "Welcome to DFO"),
        ("movement", "basics", "Moving Around"),
        ("interacting", "basics", "Using Things"),
        ("hud", "basics", "The Bars and the Compass"),
        ("combat", "combat", "Fighting"),
        ("spellbook", "combat", "Casting Spells"),
    ];
    let mut pages: Vec<Page> = rows
        .iter()
        .map(|(id, g, t)| Page { id: id.to_string(), group: g.to_string(), title: t.to_string(), ..Page::default() })
        .collect();
    pages[0].trigger = "Part of the welcome tour.".into();
    pages[0].body = vec!["Your story begins with the Emperor's sealed orders, your commission.".into()];
    f.tutorials = Some(TutorialsView {
        pages,
        groups: vec![("basics".into(), "Getting Started".into()), ("combat".into(), "Combat & Magic".into())],
        seen: Default::default(),
        popups_on: true,
    });
    f.home_door = Some(crate::panels::cards::HomeDoor { map_id: 7, building: 42, giving: None, answer: None });
    f.transport = Some(dfo_ui_cards::transport::Owned { horse: true, cart: false, ship: true, dragon: false });
    f.ask_box = Some(crate::panels::uicards::AskBox {
        rows: vec!["A message from the staff:".into(), "The server restarts in ten minutes.".into()],
        ok_only: true,
    });
    f.wait = Some(("Resting".into(), 8.0));
}

/// The item maker's JS mount: an empty pack and 1500 gold.
struct EmptyPack;

impl ItemMakerState for EmptyPack {
    fn items(&self, _: MakerTab) -> Vec<ItemCell> {
        Vec::new()
    }
    fn selected(&self) -> Option<ItemCell> {
        None
    }
    fn powers(&self) -> Vec<EnchantRow> {
        Vec::new()
    }
    fn side_effects(&self) -> Vec<EnchantRow> {
        Vec::new()
    }
    fn labels(&self) -> MakerLabels {
        MakerLabels { available_gold: "1500".into(), ..MakerLabels::default() }
    }
}

/// The Wyrd Sister's JS mount: 12 cakes, nothing held, 3 given and 1 taken, at night.
struct Night;

impl WyrdState for Night {
    fn held(&self) -> Held {
        Held { cakes: Some(12), wares: Vec::new(), given: Some(3), taken: Some(1) }
    }
    fn worn(&self) -> Worn {
        Worn::default()
    }
    fn shut(&self) -> Option<String> {
        None
    }
    fn last_day(&self) -> String {
        "the 2nd of Evening Star".into()
    }
    fn night(&self) -> bool {
        true
    }
    fn today(&self) -> Option<Today> {
        None
    }
    fn name(&self, kind: &str, key: &str) -> String {
        let named = match kind {
            "title" => dfo_ui_social::badge::TITLES.iter().find(|t| t.key == key).map(|t| t.text),
            "aura" => dfo_ui_social::badge::aura(key).map(|a| a.0),
            _ => dfo_ui_social::profile_icons::icon_text(key),
        };
        named.unwrap_or(key).into()
    }
    fn card_lines(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
}

/// The shipyard's JS mount: a cutter and a galleon for sale, 5000 gold.
struct Slips;

impl ShipyardState for Slips {
    fn model(&self, _: dfo_ui_desk::shipyard::YardPage, _: Option<&str>) -> ShipyardModel {
        let cutter = ForSale {
            hull: 0,
            name: "Cutter".into(),
            line: "Quick and light.".into(),
            length: 14.0,
            beam: 4.0,
            hull_hp: 400,
            sail_hp: 200,
            docks: true,
            asked: 4000.0,
            ..ForSale::default()
        };
        let galleon = ForSale {
            hull: 2,
            name: "Galleon".into(),
            line: "A floating fort.".into(),
            length: 42.0,
            beam: 11.0,
            crew: 12,
            hands: 4,
            guns: 8,
            barrels: true,
            ram: true,
            hull_hp: 2400,
            sail_hp: 900,
            docks: false,
            asked: 60000.0,
            why: Some("You need 55,000 more gold.".into()),
        };
        ShipyardModel {
            title: "Shipyard".into(),
            keeper: Some("Halvor".into()),
            gold: 5000.0,
            ships: vec![cutter, galleon],
            ..ShipyardModel::default()
        }
    }
    fn yard(&self) -> Option<&dyn YardState> {
        None
    }
}

/// The stats card's JS mount: a fresh Breton Wanderer, bare hands. The numbers are computeCombatStats's for that
/// character, read off node with the mount's own producers.
fn wanderer() -> StatsView {
    let dmg = Damage { min: 1, max: 2, avg: 1.5, crit_min: 1, crit_max: 3, roll: [1, 2], ..Damage::default() };
    let head = [
        (0.2264, 0.3516, 30.0, -16.0),
        (0.03, 0.0462, 0.0, -16.0),
        (0.03, 0.0462, -50.0, -16.0),
        (0.0356, 0.0574, 60.0, -66.0),
    ]
    .map(|(hit, per_swing, armour, other)| Headline {
        dmg: dmg.clone(),
        hit,
        per_swing,
        terms: Terms { base: 8.0, armour, dodge: 17.0, other },
    })
    .to_vec();
    let swing = |key: &str, label: &str, dm: f64, hm: f64, by: [(i64, i64, f64, f64); 4]| Swing {
        key: key.into(),
        label: label.into(),
        damage_mod: dm,
        hit_mod: hm,
        by_foe: by.map(|(min, max, hit, per_swing)| SwingFoe { min, max, hit, per_swing }).to_vec(),
    };
    let attr = |name: &str, value: i64, effect: &str| Attribute {
        name: name.into(),
        value,
        base: value,
        effect: (!effect.is_empty()).then(|| effect.into()),
    };
    let resist = |label: &str, save: f64| Resist { label: label.into(), save, ward: 0.0, immune: false };
    StatsView {
        ok: true,
        weapon: None,
        skill_name: "Hand-to-Hand".into(),
        skill: 5,
        level: 1,
        foes: ["Soft monster", "Tough monster", "Armored monster", "Human foe"].map(String::from).to_vec(),
        head,
        crit_damage: true,
        crit_chance: 0.08,
        crit_hit_bonus: 8.0,
        crit_damage_mult: 1.3,
        crit_skill: 32,
        backstab_chance: 0.05,
        backstab_mult: 3.0,
        backstab_skill: 5,
        swings: vec![
            swing(
                "StrikeLeft",
                "Sideways",
                0.0,
                0.0,
                [(1, 2, 0.2264, 0.3516), (1, 2, 0.03, 0.0462), (1, 2, 0.03, 0.0462), (1, 2, 0.0356, 0.0574)],
            ),
            swing(
                "StrikeUp",
                "Thrust up",
                -4.0,
                10.0,
                [(0, 0, 0.3264, 0.0), (0, 0, 0.0356, 0.0), (0, 0, 0.03, 0.0), (0, 0, 0.1264, 0.0)],
            ),
            swing(
                "StrikeDownRight",
                "Down-right",
                -2.0,
                5.0,
                [(0, 0, 0.2764, 0.0), (0, 0, 0.0316, 0.0), (0, 0, 0.03, 0.0), (0, 0, 0.0764, 0.0)],
            ),
            swing(
                "StrikeDownLeft",
                "Down-left",
                2.0,
                -5.0,
                [(3, 4, 0.1764, 0.6374), (3, 4, 0.03, 0.1074), (3, 4, 0.03, 0.1074), (3, 4, 0.0316, 0.1146)],
            ),
            swing(
                "StrikeDown",
                "Overhead",
                4.0,
                -10.0,
                [(5, 6, 0.1264, 0.7192), (5, 6, 0.03, 0.1686), (5, 6, 0.03, 0.1686), (5, 6, 0.03, 0.1686)],
            ),
        ],
        headline_key: "StrikeLeft".into(),
        is_bow: false,
        overhaul: true,
        doll: [0; 7],
        overall_armour: 0.0,
        dodging: 22,
        avoid_hit: 0.0,
        health: 37.0,
        max_health: 37.0,
        resists: vec![
            resist("Fire", 55.0),
            resist("Frost", 55.0),
            resist("Shock", 55.0),
            resist("Magic", 85.0),
            resist("Poison", 55.0),
            resist("Disease", 55.0),
            resist("Paralysis", 85.0),
        ],
        attributes: vec![
            attr("Strength", 57, "Damage ±0"),
            attr("Intelligence", 57, ""),
            attr("Willpower", 56, "Magic resist +5"),
            attr("Agility", 56, "Hit +1"),
            attr("Endurance", 56, "Health ±0 / level"),
            attr("Personality", 56, ""),
            attr("Speed", 56, "Hit ±0"),
            attr("Luck", 56, "Hit ±0"),
        ],
        carry: 85.0,
        temperature: Vec::new(),
        boons: Vec::new(),
    }
}

/// The revenant sky's JS mount (Mara, level 4, the Oath and one Blade star, three points). Its stars, lines, names and
/// summary come from conformance/shots/uia/desk-sky.json, dumped from src/systems/revenant/revenantStars.js by node.
struct Revenant {
    stars: Vec<SkyStar>,
    secs: Vec<(String, String, String)>,
    edges: Vec<(String, String)>,
    summary: Vec<StatLine>,
}

impl Revenant {
    fn load() -> Result<Revenant, Box<dyn std::error::Error>> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/shots/uia/desk-sky.json");
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        let st = |s: &serde_json::Value, k: &str| s[k].as_str().unwrap_or_default().to_string();
        let mut stars = Vec::new();
        let mut secs = Vec::new();
        for s in v["stars"].as_array().ok_or("no stars")? {
            let kind = match s["kind"].as_str() {
                Some("start") => NodeKind::Start,
                Some("notable") => NodeKind::Notable,
                Some("keystone") => NodeKind::Keystone,
                _ => NodeKind::Small,
            };
            stars.push(SkyStar {
                id: st(s, "id"),
                kind,
                x: s["x"].as_f64().unwrap_or(0.0),
                y: s["y"].as_f64().unwrap_or(0.0),
            });
            secs.push((st(s, "id"), st(s, "sec"), st(s, "name")));
        }
        let edges = v["edges"]
            .as_array()
            .ok_or("no edges")?
            .iter()
            .map(|e| (e[0].as_str().unwrap_or_default().into(), e[1].as_str().unwrap_or_default().into()))
            .collect();
        let summary = v["summary"]
            .as_array()
            .ok_or("no summary")?
            .iter()
            .map(|l| StatLine { text: st(l, "text"), neg: l["neg"].as_bool().unwrap_or(false), capped: false })
            .collect();
        Ok(Revenant { stars, secs, edges, summary })
    }
}

impl SkyState for Revenant {
    fn label(&self) -> String {
        "Mara's Stars".into()
    }
    fn stars(&self) -> &[SkyStar] {
        &self.stars
    }
    fn edges(&self) -> &[(String, String)] {
        &self.edges
    }
    fn edge(&self) -> f64 {
        820.0
    }
    fn seed(&self) -> u32 {
        31337
    }
    fn start(&self) -> String {
        "oath".into()
    }
    fn held(&self, ids: &[String], _: i64) -> Vec<String> {
        ids.to_vec()
    }
    fn way_to(&self, _: &[String], _: &str) -> Option<Vec<String>> {
        None
    }
    fn takes_back(&self, _: &[String], _: &str) -> Vec<String> {
        Vec::new()
    }
    fn points(&self) -> i64 {
        3
    }
    fn committed(&self) -> Vec<String> {
        vec!["oath".into(), "b_hp1".into()]
    }
    fn name(&self, id: &str) -> String {
        self.secs.iter().find(|s| s.0 == id).map_or(id.into(), |s| s.2.clone())
    }
    fn kind_words(&self, _: &str) -> String {
        String::new()
    }
    fn stat_lines(&self, _: &str) -> Vec<StatLine> {
        Vec::new()
    }
    fn summary(&self, _: &[String]) -> Vec<StatLine> {
        self.summary.clone()
    }
    fn refusal(&self, _: &[String], _: &str, _: i64) -> Option<String> {
        None
    }
    fn tone(&self, id: &str) -> SkyTone {
        match self.secs.iter().find(|s| s.0 == id).map(|s| s.1.as_str()) {
            Some("road") => tone_life(),
            // src/ui/revenantStarsWindow.js GRAVE_TONE's plus dress
            Some("grave") => SkyTone {
                edge: [132.0 / 255.0, 104.0 / 255.0, 176.0 / 255.0, 0.45],
                edge_lit: hex(0xd8432f, 1.0),
                path: [216.0 / 255.0, 67.0 / 255.0, 47.0 / 255.0, 0.5],
                rim: hex(0x7a62a8, 1.0),
                lit: hex(0xd4bcff, 1.0),
                lit_rim: hex(0x6b4fa0, 1.0),
            },
            _ => tone_main(),
        }
    }
    fn chips(&self, pending: &[String]) -> Vec<String> {
        let left = 3 - (pending.len() as i64 - 1);
        vec!["Level 4 1,200 of 2,000 XP".into(), format!("* {} of 3", left.max(0))]
    }
    fn figures(&self) -> Vec<(String, f64, f64)> {
        vec![("THE BLADE".into(), 0.0, -700.0), ("THE GRAVE".into(), 606.0, 350.0), ("THE ROAD".into(), -606.0, 350.0)]
    }
    fn words(&self) -> SkyWords {
        SkyWords {
            forget: "Discard changes".into(),
            accept: "Accept".into(),
            summary: "Summary".into(),
            home: "Oath".into(),
            close: "Close".into(),
            hint: "Click a star to take it and the stars on the way to it - Right-click to remove - Drag to pan - Scroll to zoom - H: back to the Oath".into(),
            ..SkyWords::default()
        }
    }
    fn accept_n(&self, n: usize) -> String {
        format!("Accept ({n})")
    }
    fn back_many(&self, n: usize) -> String {
        format!("Right-click to remove it and the {n} stars after it.")
    }
    fn take(&self, n: usize) -> String {
        format!("Click to take: {n} points.")
    }
    fn lore(&self) -> SkyLore {
        SkyLore {
            head: Some("What its stars do".into()),
            parts: vec![
                ("The Blade".into(), "Its body: health and damage.".into()),
                (
                    "The Grave".into(),
                    "Its art: how strong it is, how often it can use it, and an art for a revenant born without one."
                        .into(),
                ),
                ("The Road".into(), "Missions and loyalty: mission odds, loot, travel time, loyalty and rest.".into()),
            ],
            notes: vec![
                "Changing its stars is free, but not while it's away. Its health and damage change at once.".into()
            ],
        }
    }
}
