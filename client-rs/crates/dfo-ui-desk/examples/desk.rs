//! The desk-* shots, matching client-rs/conformance/shots/uia/desk-*.js, each with the JS mount's own data.
//! `cargo run -p dfo-ui-desk --example desk -- <out-dir> <suffix>` writes `uia-rs-desk-<name>-<suffix>.png`.
mod common;

use common::{read_arena2, Shots, H, W};
use dfo_arena::pvp::kit::kit_slot_of;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_sysb::naval::captain_tree;
use dfo_ui::hud::Art;
use dfo_ui::image::img_rgba;
use dfo_ui::image::{load_img_art, UiImage};
use dfo_ui::inventory::ItemCell;
use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::spellbook::spell_icon_rect;
use dfo_ui::Quads;
use dfo_ui_desk::bank::{price_row, BankPurchaseWindow, PurchaseArt, PurchaseRow};
use dfo_ui_desk::captain::{CaptainInfo, CaptainLaw, CaptainSky, CaptainSkyData, CaptainStar};
use dfo_ui_desk::iconpicker::{panel_origin, SpellIconPicker, CLASSIC_ICONS_HEADER};
use dfo_ui_desk::itemmaker::{EnchantRow, ItemMakerArt, ItemMakerState, ItemMakerWindow, MakerLabels, MakerTab};
use dfo_ui_desk::lockpick::{LockView, LockpickWindow, Pin, PinPhase};
use dfo_ui_desk::profile::{ProfileState, ProfileView, ProfileWindow};
use dfo_ui_desk::pvpmenu::{draw_drop_bar, PvpMenuView, PvpSpellMenu};
use dfo_ui_desk::shipyard::{ForSale, ShipyardModel, ShipyardState, ShipyardWindow};
use dfo_ui_desk::sky::{tone_life, tone_main, SkyLore, SkyStar, SkyState, SkyTone, SkyWindow, SkyWords};
use dfo_ui_desk::social::{PeerActions, SocialMenu};
use dfo_ui_desk::spyglass::{tube_image, GlassCard, GlassKeys, GlassModel, GlassTone, SpyglassView};
use dfo_ui_desk::stats::{Attribute, Damage, Headline, Resist, StatsCard, StatsView, Swing, SwingFoe, Terms};
use dfo_ui_desk::wyrd::{Held, Today, Worn, WyrdState, WyrdWindow};
use dfo_ui_world::canvas::hex;
use dfo_ui_world::firmament::{NodeKind, StatLine};
use dfo_ui_world::gate::Hud;
use dfo_ui_world::kit::upload_image;
use dfo_ui_world::naval::yard::YardState;

/// The JS renderer's clear colour behind a canvas window (the sky), read off the JS shot.
const SKY: [f64; 4] = [135.0 / 255.0, 179.0 / 255.0, 235.0 / 255.0, 1.0];

fn sky(out: &mut Quads) {
    draw_rect(out, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, W as f64, H as f64, SKY);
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

/// The captain tree's law from dfo-sysb, as the world fills it.
struct SysbLaw;

impl CaptainLaw for SysbLaw {
    fn held(&self, ids: &[String], points: i64) -> Vec<String> {
        let pts = if points == i64::MAX { f64::INFINITY } else { points as f64 };
        captain_tree::held_stars(&serde_json::json!(ids), pts).into_iter().map(String::from).collect()
    }
    fn way_to(&self, held: &[String], id: &str) -> Option<Vec<String>> {
        captain_tree::way_to(&serde_json::json!(held), id).map(|w| w.into_iter().map(String::from).collect())
    }
    fn takes_back(&self, held: &[String], id: &str) -> Vec<String> {
        captain_tree::takes_back(&serde_json::json!(held), id).into_iter().map(String::from).collect()
    }
    fn star_stats(&self, held: &[String]) -> Vec<(String, f64)> {
        let s = captain_tree::star_stats(&serde_json::json!(held));
        captain_tree::CAPTAIN_STATS.iter().zip(s).map(|(k, v)| (k.to_string(), v)).collect()
    }
}

/// The captain's sky of client-rs/conformance/shots/uia/desk-captain.js: level 4, 1,234 of 2,500 XP, three points,
/// the Helm and Trimmed Sheets held.
fn captain_data() -> CaptainSkyData {
    let kind = |k: &str| match k {
        "start" => NodeKind::Start,
        "notable" => NodeKind::Notable,
        "keystone" => NodeKind::Keystone,
        _ => NodeKind::Small,
    };
    CaptainSkyData {
        stars: captain_tree::captain_stars()
            .iter()
            .map(|st| CaptainStar {
                id: st.id.into(),
                sec: st.sec.into(),
                kind: kind(st.kind),
                x: st.pos[0],
                y: st.pos[1],
                stats: st.stats.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            })
            .collect(),
        edges: captain_tree::captain_edges().into_iter().map(|(a, b)| (a.into(), b.into())).collect(),
        captain: CaptainInfo { xp: 1234.0, level: 4, points: 3, next: Some(2500.0) },
        committed: vec!["helm".into(), "m_way1".into()],
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut s = Shots::new()?;
    let suffix = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let only = std::env::args().nth(3);
    let read = |n: &str| read_arena2(n);
    let pal = DfPalette::from_file(&read("ART_PAL.COL").ok_or("no ART_PAL.COL")?, "ART_PAL.COL")?;
    let (gpu, ui) = (&s.gpu, &mut s.ui);
    let mut up = |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
    let bank = PurchaseArt {
        base: load_img_art(&read, &pal, "BANK01I0.IMG", &mut up)?,
        arrows: Some((
            load_img_art(&read, &pal, "BANK01I1.IMG", &mut up)?,
            load_img_art(&read, &pal, "BANK01I2.IMG", &mut up)?,
        )),
    };
    let maker = ItemMakerArt {
        base: load_img_art(&read, &pal, "ITEM00I0.IMG", &mut up)?,
        tabs: load_img_art(&read, &pal, "ITEM01I0.IMG", &mut up)?,
        boxes: None,
    };
    let icons = load_img_art(&read, &pal, "ICON00I0.IMG", &mut up)?;
    let (w, h) = (W as f64, H as f64);
    let mut shots: Vec<(&str, Quads)> = Vec::new();

    let mut q = Quads::new();
    sky(&mut q);
    let rows: Vec<PurchaseRow> = [10, 14, 20]
        .iter()
        .map(|r| PurchaseRow { text: price_row("Price : %s gold", &(r * 1280).to_string()), model: None })
        .collect();
    let mut win = BankPurchaseWindow::new(false);
    win.selected = Some(1);
    win.draw(&mut q, &bank, &s.f3, &rows, w, h, 0.0);
    shots.push(("bank", q));

    let mut q = Quads::new();
    sky(&mut q);
    let mut picker = SpellIconPicker::new(CLASSIC_ICONS_HEADER);
    let [px, py] = panel_origin();
    picker.hover(px + 2.0 + 25.0, py + 2.0 + 47.0, false);
    picker.draw(&mut q, Some(&s.f3), Some(icons), w, h);
    shots.push(("iconpicker", q));

    let mut q = Quads::new();
    sky(&mut q);
    ItemMakerWindow::default().draw(&mut q, &maker, &EmptyPack, w, h, &s.f3, &s.f4);
    shots.push(("itemmaker", q));

    let hud = Hud::new(w, h);
    let mut q = Quads::new();
    draw_rect(&mut q, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, w, h, [0.0, 0.0, 0.0, 1.0]);
    let acts = PeerActions {
        can_invite: true,
        why_not_friend: Some("already friends".into()),
        can_inspect: Some(true),
        can_trade: Some(false),
        why_not_trade: Some("too far".into()),
        ..PeerActions::default()
    };
    let mut menu = SocialMenu::default();
    menu.show("Ada", "p1", &acts, true);
    menu.draw(&mut q, &s.f3, hud);
    shots.push(("social", q));

    let mut q = Quads::new();
    draw_rect(
        &mut q,
        Metrics { s: 1.0, ox: 0.0, oy: 0.0 },
        0.0,
        0.0,
        w,
        h,
        [58.0 / 255.0, 111.0 / 255.0, 154.0 / 255.0, 1.0],
    );
    let tube = {
        let (gpu, ui) = (&s.gpu, &mut s.ui);
        upload_image(&tube_image(W, H, true), &mut |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba))
    };
    let card = GlassCard {
        title: "The Gull".into(),
        tone: GlassTone::Pirate,
        sub: "A sloop, flying no flag".into(),
        study: 0.5,
        rows: vec![("Crew".into(), "about a dozen".into()), ("Cargo".into(), "low in the water".into())],
        hint: "Hold the glass on her to learn more".into(),
    };
    let keys = GlassKeys { glass: Some("G".into()), zoom: None };
    SpyglassView::default().draw(
        &mut q,
        &s.f3,
        hud,
        [0.0, 0.0, w, h],
        Some(tube),
        &GlassModel { card: Some(card), zoom: 4.0 },
        &keys,
        false,
        false,
    );
    shots.push(("spyglass", q));

    let mut q = Quads::new();
    draw_rect(&mut q, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, w, h, [0.0, 0.0, 0.0, 1.0]);
    let pin = |phase, y| Pin { phase, y, spool: false, false_set: false };
    let lock = LockView {
        pins: vec![pin(PinPhase::Rising, 0.5), pin(PinPhase::Set, 1.0), pin(PinPhase::Rest, 0.0)],
        next: 1,
        picks: 3,
        skill: 40,
        ..LockView::default()
    };
    {
        let (gpu, ui) = (&s.gpu, &mut s.ui);
        let mut up = |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
        LockpickWindow::new("door", "Hard", 1234, false).draw(&mut q, &s.f3, &lock, w, h, 0.0, &mut up);
    }
    shots.push(("lockpick", q));

    let mut q = Quads::new();
    let mut wyrd = WyrdWindow::default();
    let built = wyrd.build(&Night, &s.f3);
    wyrd.draw(&mut q, &s.f3, &Night, &built, w, h);
    shots.push(("wyrd", q));

    let mut q = Quads::new();
    let mut yard = ShipyardWindow::default();
    let built = yard.build(&Slips, &s.f3);
    yard.draw(&mut q, &s.f3, &Slips, &built, w, h);
    shots.push(("shipyard", q));

    let mut q = Quads::new();
    draw_rect(&mut q, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, w, h, [0.0, 0.0, 0.0, 1.0]);
    let mut card = ProfileWindow::default();
    card.show(
        "p1",
        ProfileView {
            name: "Ada".into(),
            line: "Level 12 Breton Mage".into(),
            attrs: Some([55, 60, 48, 52, 45, 50, 40, 65]),
            vitals: [90, 140, 120],
            state: ProfileState::Answered,
            ..ProfileView::default()
        },
    );
    card.draw(&mut q, &s.f3, w, h);
    shots.push(("profile", q));

    let mut q = Quads::new();
    let mut card = StatsCard::default();
    card.flipped = true;
    card.draw(&mut q, &s.f3, &wanderer(), [270.0, 20.0, 420.0, 560.0], w, h);
    shots.push(("stats", q));

    let mut q = Quads::new();
    let rv = Revenant::load()?;
    let mut sky = SkyWindow::new(&rv, w, h, false);
    {
        let (gpu, ui) = (&s.gpu, &mut s.ui);
        let mut up = |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
        sky.draw(&mut q, &s.f3, &rv, &mut up);
    }
    shots.push(("sky", q));

    let mut q = Quads::new();
    let law = SysbLaw;
    let cap = CaptainSky::new(captain_data(), &law);
    let mut sky = SkyWindow::new(&cap, w, h, false);
    {
        let (gpu, ui) = (&s.gpu, &mut s.ui);
        let mut up = |p: &UiImage| ui.upload(gpu, p.width, p.height, &p.rgba);
        sky.draw(&mut q, &s.f3, &cap, &mut up);
    }
    shots.push(("captain", q));

    let mut q = Quads::new();
    draw_rect(&mut q, Metrics { s: 1.0, ox: 0.0, oy: 0.0 }, 0.0, 0.0, w, h, [0.0, 0.0, 0.0, 1.0]);
    // each classic spell icon cut from ICON00I0 and uploaded alone, as the JS's spellIconUrl hands one picture each
    let sheet =
        img_rgba(&ImgFile::load(&read("ICON00I0.IMG").ok_or("no ICON00I0")?, "ICON00I0.IMG", Some(pal.clone()))?)
            .ok_or("ICON00I0 has no picture")?;
    let mut cut: Vec<Art> = Vec::new();
    for i in 0..69 {
        let [sx, sy, sw, sh] = spell_icon_rect(sheet.width as f64, i).ok_or("icon")?.map(|v| v as u32);
        let mut rgba = Vec::with_capacity((sw * sh * 4) as usize);
        for y in sy..sy + sh {
            let at = ((y * sheet.width + sx) * 4) as usize;
            rgba.extend_from_slice(&sheet.rgba[at..at + (sw * 4) as usize]);
        }
        let pic = UiImage { width: sw, height: sh, rgba };
        cut.push(Art { tex: s.upload(&pic), w: sw as f64, h: sh as f64 });
    }
    let made = vec![
        kit_slot_of(&serde_json::json!({ "id": "damage", "pick": 0, "icon": 2 }), 0),
        kit_slot_of(&serde_json::json!({ "id": "heal", "icon": 3 }), 1),
    ];
    let mut menu = PvpSpellMenu::default();
    menu.open_menu();
    menu.draw(&mut q, &s.f3, &PvpMenuView { made, lock_ms: 0.0, armed: None }, w, h, &|i| cut.get(i as usize).copied());
    draw_drop_bar(&mut q, &s.f3, w, h, &[], &|i| cut.get(i as usize).copied());
    shots.push(("pvpmenu", q));

    for (name, q) in shots {
        if only.as_deref().is_none_or(|o| o == name) {
            s.save(&format!("uia-rs-desk-{name}-{suffix}"), &q)?;
        }
    }
    Ok(())
}
