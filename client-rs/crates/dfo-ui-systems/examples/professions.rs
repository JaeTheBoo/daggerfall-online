//! `cargo run -p dfo-ui-systems --example professions -- <out-dir> [tag]`: the professions pages, HUD and reticle
//! with sample state, drawn offscreen to `<out-dir>/sysui-prof-<screen>-<tag>.png` (tag `v1` by default). Needs ARENA2.
mod common;

use common::{Shots, H, W};
use dfo_ui::Quads;
use dfo_ui_systems::professions::hall::{OwedFirst, Standing, StoreEntry};
use dfo_ui_systems::professions::hud::{ProfHud, Prompt};
use dfo_ui_systems::professions::master::{MasterNeed, MasterOption, MasterView};
use dfo_ui_systems::professions::reticle::{draw_reticle, hint, ActKind, ActView, FishPhase};
use dfo_ui_systems::professions::*;

struct Book;

fn row(id: &str, name: &str, gathering: bool, rank: i64, rank_name: &str, bar: f64) -> ProfRow {
    ProfRow {
        id: id.into(),
        name: name.into(),
        gathering,
        rank,
        rank_name: rank_name.into(),
        bar,
        xp_line: format!("{} XP · 350 XP to rank {}", rank * 120, rank + 1),
        firsts: if gathering { String::new() } else { "First-time bonuses: 12 of 221 made (+500 XP each)".into() },
    }
}

impl ProfState for Book {
    fn professions(&self) -> Vec<ProfRow> {
        vec![
            row("mining", "Mining", true, 34, "Journeyman", 0.4),
            row("logging", "Logging", true, 12, "Apprentice", 0.7),
            row("herbalism", "Herbalism", true, 5, "Novice", 0.1),
            row("hunting", "Hunting", true, 0, "Novice", 0.0),
            row("fishing", "Fishing", true, 51, "Journeyman", 0.9),
            row("smithing", "Smithing", false, 62, "Adept", 0.3),
            row("building", "Building", false, 8, "Novice", 0.5),
            row("outfitting", "Outfitting", false, 0, "Novice", 0.0),
            row("provisioning", "Provisioning", false, 20, "Apprentice", 0.2),
            row("enchanting", "Enchanting", false, 100, "Master", 1.0),
        ]
    }
    fn pane(&self, id: &str) -> ProfPane {
        let r = self.professions().into_iter().find(|p| p.id == id).unwrap();
        let card = |i: &str, n: &str, t: &str| SpecCard {
            id: i.into(),
            name: n.into(),
            text: t.into(),
            ..SpecCard::default()
        };
        ProfPane {
            crafting: !r.gathering,
            row: r,
            notes: vec!["Smithing is done at a forge and an anvil.".into()],
            raises: vec![
                ("A piece at the anvil or jeweler's bench".into(), "120 XP at grade 4".into()),
                ("Your first piece at each grade".into(), "+500 XP, once each".into()),
                ("Smelting an ingot".into(), "40 XP at grade 4".into()),
            ],
            grade_note: "Each grade is worth 20 experience a piece and 10 an ingot. Work more than two grades below your best (grade 4) earns a quarter.".into(),
            firsts: Some(Standing { all: 221, spent: 12, share: 500, closed: false }),
            owed: (0..10).map(|i| OwedFirst { name: format!("Longsword {i}"), tier: 4, kinds: vec!["Iron".into(), "Steel".into()] }).collect(),
            specs: vec![
                SpecRank {
                    rank: 25,
                    chosen: Some("a".into()),
                    cost: 1000,
                    days: 7,
                    cards: vec![card("a", "Weaponsmith", "Weapons take a finer edge."), card("b", "Armorer", "Armor holds up longer.")],
                    ..SpecRank::default()
                },
                SpecRank {
                    rank: 75,
                    locked: true,
                    cards: vec![card("c", "Master Smith", "A Master's work at the anvil.")],
                    ..SpecRank::default()
                },
            ],
            unlocks: vec![("Steel".into(), 25, true), ("Mithril".into(), 75, false)],
            above_journeyman: (1, 2),
            limit_rule: "Two crafts can rise past Journeyman. The others stop at 50.".into(),
        }
    }
    fn crafts(&self) -> Vec<ProfRow> {
        self.professions().into_iter().filter(|p| !p.gathering).collect()
    }
    fn limit_rule(&self) -> String {
        "Two crafts can rise past Journeyman. The others stop at 50.".into()
    }
    fn station_here(&self) -> bool {
        true
    }
    fn key_name(&self) -> Option<String> {
        Some("K".into())
    }
    fn stations(&self) -> Vec<StationView> {
        vec![
            StationView {
                id: "forge".into(),
                here: true,
                head: "The Forge".into(),
                notes: vec!["The smith's forge - 5 gold a craft.".into()],
                works: vec![WorkRow {
                    id: "smelt:iron".into(),
                    line: "Iron Ore 6 / 2 (6 stored)".into(),
                    verb: "Smelt".into(),
                    most: 3,
                    enabled: true,
                }],
                families: vec![("weapons".into(), "Weapons".into()), ("armor".into(), "Armor".into())],
                recipes: vec![
                    RecipeRow {
                        id: "longsword".into(),
                        name: "Iron Longsword".into(),
                        family: "weapons".into(),
                        rank: 0,
                        open: true,
                        can: true,
                        first: Some(true),
                        ..RecipeRow::default()
                    },
                    RecipeRow {
                        id: "dagger".into(),
                        name: "Steel Dagger".into(),
                        family: "weapons".into(),
                        rank: 25,
                        open: true,
                        raw: true,
                        ..RecipeRow::default()
                    },
                    RecipeRow {
                        id: "claymore".into(),
                        name: "Mithril Claymore".into(),
                        family: "weapons".into(),
                        rank: 75,
                        ..RecipeRow::default()
                    },
                ],
                word: Some("Made an Iron Longsword (Fine).".into()),
                act: None,
            },
            StationView {
                id: "loom".into(),
                here: false,
                head: "The Loom".into(),
                notes: vec!["Outfitting is done at a loom: a Tailor's.".into()],
                ..StationView::default()
            },
            StationView { id: "fire".into(), here: false, head: "The Fire".into(), ..StationView::default() },
        ]
    }
    fn recipe(&self, _station: &str, recipe: &str) -> Option<RecipeDetail> {
        Some(RecipeDetail {
            name: if recipe == "longsword" { "Iron Longsword".into() } else { recipe.into() },
            rank: 0,
            inputs: vec![("Iron Ingot 2 / 3 (2 stored)".into(), true), ("Leather 1 / 1 (4 stored)".into(), false)],
            notes: vec!["Quality chances: Standard 60% | Fine 40%.".into()],
            ready: true,
            most: 4,
            master: Some(MasterView {
                options: vec![
                    MasterOption { key: "dmg".into(), words: "+20 to 40% damage".into(), proc_: false },
                    MasterOption { key: "fire".into(), words: "Burns on hit".into(), proc_: true },
                ],
                goods: vec![MasterNeed { words: "Iron Ingot 3 / 3 (5 stored)".into(), short: false }],
                catalysts: vec![MasterNeed { words: "Heartwood 0 / 1 (Logging's rarest find)".into(), short: true }],
                ready: false,
                ..MasterView::default()
            }),
            ..RecipeDetail::default()
        })
    }
    fn stores(&self) -> Vec<StoreEntry> {
        let e = |m: &str, n: &str, f: &str, tier, own, bought, gold| StoreEntry {
            material: m.into(),
            name: n.into(),
            family: Some(f.into()),
            tier,
            value: tier * 3,
            own,
            bought,
            gold,
            ..StoreEntry::default()
        };
        vec![
            e("ore:iron", "Iron Ore", "metals", 1, 120, 0, 0),
            e("metal:steel", "Steel Ingot", "metals", 2, 14, 6, 0),
            e("log:oak", "Oak Log", "wood", 2, 33, 0, 4),
            e("herb:rose", "Red Rose", "herbs", 1, 9, 0, 0),
        ]
    }
    fn families(&self) -> Vec<(String, String)> {
        vec![
            ("metals".into(), "Ores and Metals".into()),
            ("wood".into(), "Wood".into()),
            ("herbs".into(), "Herbs".into()),
        ]
    }
    fn withdrawable(&self, _m: &str) -> bool {
        true
    }
    fn stores_empty(&self) -> String {
        "Your Stores are empty.".into()
    }
    fn gentle(&self) -> bool {
        false
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut shots = Shots::new()?;
    let tag = std::env::args().nth(2).unwrap_or_else(|| "v1".into());
    let (w, h) = (W as f64, H as f64);
    let book = Book;
    let font = &shots.f3;
    let mut out: Vec<(String, Quads)> = Vec::new();

    let mut win = ProfessionsWindow::open(ProfTab::Professions, Some("smithing"));
    let mut q = Quads::new();
    win.draw(&mut q, &book, w, h, font);
    out.push(("professions".into(), q));
    // the same page scrolled to the cards
    for _ in 0..22 {
        win.wheel(&book, font, 1);
    }
    let mut q = Quads::new();
    win.draw(&mut q, &book, w, h, font);
    out.push(("specs".into(), q));

    let mut win = ProfessionsWindow::open(ProfTab::Crafting, None);
    win.focus_recipe("forge", "longsword");
    for _ in 0..17 {
        win.wheel(&book, font, 1);
    }
    let mut q = Quads::new();
    win.draw(&mut q, &book, w, h, font);
    out.push(("crafting".into(), q));
    for _ in 0..14 {
        win.wheel(&book, font, 1);
    }
    let mut q = Quads::new();
    win.draw(&mut q, &book, w, h, font);
    out.push(("craftbox".into(), q));

    let mut win = ProfessionsWindow::open(ProfTab::Stores, None);
    win.click(&book, font, 84.0, 15.0 + 13.0 * 10.0 + 5.0);
    let mut q = Quads::new();
    win.draw(&mut q, &book, w, h, font);
    out.push(("stores".into(), q));

    let mut hud = ProfHud::default();
    hud.prompt =
        Some(Prompt { key: "E".into(), verb: "Pick Red Rose".into(), rest: "Herbalism 34".into(), alt: String::new() });
    hud.toast("+3 Red Roses to your Stores", true);
    hud.toast("+45 Herbalism XP", false);
    hud.toast("Herbalism 34 -> 35", false);
    hud.chip = "Herbalism 35 - 12 today".into();
    hud.banner("Journeyman");
    let mut q = Quads::new();
    hud.draw(&mut q, w, h, 2.0, font);
    out.push(("hud".into(), q));

    let acts = [
        (
            "mine",
            ActView {
                kind: ActKind::Mine,
                need: 3,
                points: 1,
                glint: Some(2),
                aim: Some([0.5, 0.0]),
                ..ActView::default()
            },
        ),
        ("chop", ActView { kind: ActKind::Chop, need: 4, points: 2, ring: 1.6, band: 0.15, ..ActView::default() }),
        ("steady", ActView { kind: ActKind::Steady, progress: 0.6, window_deg: 1.25, ..ActView::default() }),
        (
            "basket",
            ActView {
                kind: ActKind::Basket,
                spot: Some(1),
                time_left: 0.7,
                hits: vec![true, false],
                ..ActView::default()
            },
        ),
        (
            "trace",
            ActView {
                kind: ActKind::Trace,
                line: vec![[-6.0, 1.0], [-3.0, 0.0], [0.0, 0.5], [3.0, -0.5], [6.0, 0.0]],
                tracing: true,
                reached: 2,
                path: (0..30).map(|i| [-6.0 + i as f64 * 0.3, (i as f64 * 0.3).sin() * 0.5]).collect(),
                slips: 1,
                ..ActView::default()
            },
        ),
        (
            "fish",
            ActView {
                kind: ActKind::Fish,
                phase: FishPhase::Haul,
                band_at: 0.3,
                band_w: 0.25,
                weight: 0.6,
                fill: 0.4,
                slip: 0.2,
                ..ActView::default()
            },
        ),
    ];
    for (name, a) in acts {
        let mut q = Quads::new();
        let said = hint(&a, "", false);
        draw_reticle(&mut q, &a, w / 2.0, h / 2.0 - 40.0, 2.0, 500.0, font, Some(&said));
        // the crosshair itself, as the HUD draws it
        q.push(dfo_ui::Quad {
            tex: None,
            x: w / 2.0 - 1.0,
            y: h / 2.0 - 41.0,
            w: 2.0,
            h: 2.0,
            uv: dfo_ui::FULL_UV,
            color: [1.0; 4],
        });
        out.push((format!("reticle-{name}"), q));
    }
    for (name, q) in out {
        shots.save(&format!("sysui-prof-{name}-{tag}"), &q)?;
    }
    Ok(())
}
