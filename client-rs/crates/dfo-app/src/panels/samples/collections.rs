//! Offline sample state for the DFO windows, from the crate's own example (examples/collections.rs).
#![allow(dead_code, unused_imports, clippy::all)]

use dfo_ui::hud::Art;
use dfo_ui::image::UiImage;
use dfo_ui::Quads;
use dfo_ui_systems::collections::*;
use dfo_ui_systems::decor::*;
use dfo_ui_systems::reforge::*;
use dfo_ui_systems::wardrobe::*;

pub struct Coll;
impl CollectionsState for Coll {
    fn account(&self) -> AccountStage {
        AccountStage::In { busy: false, said: Some((true, "Worn: Kynbane.".into())) }
    }
    fn entries(&self, _k: WardrobeKind) -> Vec<WardrobeEntry> {
        let e = |key: &str, name: &str, src: &str, avail: &str, held, worn| WardrobeEntry {
            key: key.into(),
            name: name.into(),
            src: src.into(),
            avail: avail.into(),
            held,
            worn,
            known: true,
            counted: true,
            how: "Clear the Elite Breach's tenth floor before the season turns.".into(),
            ..WardrobeEntry::default()
        };
        let mut first = e("kynbane", "Kynbane", "spire", "ranked", true, true);
        first.with = vec![(WardrobeKind::Aura, "ember".into(), "Ember Ring".into())];
        vec![
            first,
            e("breachwalker", "Breachwalker", "spire", "open", true, false),
            e("drowned", "The Drowned", "serpent", "chance", false, false),
            e("witch", "Witch of the Fen", "festival", "offseason", false, false),
            e("sprout", "Sprout", "account", "auto", true, false),
        ]
    }
    fn festival_until(&self) -> String {
        String::new()
    }
    fn look_groups(&self) -> Vec<LookGroup> {
        vec![LookGroup {
            kind: "Cuirass".into(),
            held: 2,
            total: 14,
            looks: vec![
                LookRow {
                    key: "c1".into(),
                    name: "Iron Cuirass".into(),
                    held: true,
                    worn: true,
                    every_mint_makes: true,
                    fee: 120,
                },
                LookRow {
                    key: "c2".into(),
                    name: "Elven Cuirass".into(),
                    held: true,
                    worn: false,
                    every_mint_makes: false,
                    fee: 1200,
                },
            ],
        }]
    }
    fn gathered(&self, _g: Gathered) -> Vec<GatheredRow> {
        vec![
            GatheredRow { name: "Grizzly Bear".into(), day: Some(20_390), n: 3, ..GatheredRow::default() },
            GatheredRow { name: "Sabretooth Tiger".into(), day: None, ..GatheredRow::default() },
        ]
    }
}

pub struct Wardrobe(pub Art);
impl WardrobeState for Wardrobe {
    fn gold(&self) -> i64 {
        1450
    }
    fn pieces(&self) -> Vec<WardrobePiece> {
        vec![
            WardrobePiece { name: "Iron Helm".into(), slot: "Head".into(), look_now: None },
            WardrobePiece {
                name: "Steel Cuirass".into(),
                slot: "Chest".into(),
                look_now: Some("Elven Cuirass".into()),
            },
        ]
    }
    fn card(&self, _p: usize) -> WardrobeCard {
        WardrobeCard {
            kind_count: Some(("Helms".into(), 3, 11)),
            wears_other: false,
            looks: vec![
                LookOffer { name: "Steel Helm".into(), fee: 200, on: false, why: None },
                LookOffer { name: "Daedric Helm".into(), fee: 4000, on: false, why: Some("gold".into()) },
            ],
        }
    }
    fn preview(&self, _p: usize, _t: Option<Option<usize>>) -> Option<(Art, String)> {
        Some((self.0, "Steel Helm".into()))
    }
}

pub struct Forge;
impl ReforgeState for Forge {
    fn purse(&self) -> Price {
        Price { shards: 3, gold: 900 }
    }
    fn offers(&self, page: ReforgePage) -> Vec<Offer> {
        let salvage = page == ReforgePage::Salvage;
        let press = |name: &str| {
            salvage.then(|| Press {
                verb: "Salvage".into(),
                ask: Some((ask::break_it(name, 2), "Break it".into())),
                ..Press::default()
            })
        };
        vec![
            Offer {
                name: "Ring of the Fox".into(),
                sub: "Rare".into(),
                price: if salvage { shards_text(2) } else { reforge_price_text(Some(Price { shards: 4, gold: 400 })) },
                press: press("Ring of the Fox"),
            },
            Offer {
                name: "Silver Longsword".into(),
                sub: "Magic".into(),
                price: shards_text(1),
                press: press("Silver Longsword"),
            },
        ]
    }
    fn card(&self, page: ReforgePage, _i: usize) -> Option<ReforgeCard> {
        (page == ReforgePage::Reforge).then(|| {
            let price = Some(Price { shards: 4, gold: 400 });
            ReforgeCard {
                title: "Ring of the Fox".into(),
                lines: vec![
                    (
                        "+6 Agility".into(),
                        Some(Press { verb: "Reforge".into(), why: Some("shards".into()), price, ask: None }),
                    ),
                    (
                        "+4 Speed".into(),
                        Some(Press { verb: "Reforge".into(), why: Some("shards".into()), price, ask: None }),
                    ),
                ],
                notes: vec![reforge_note(Price { shards: 4, gold: 400 })],
            }
        })
    }
    fn every_magic(&self) -> Option<(i64, i64)> {
        Some((1, 1))
    }
}

pub struct Room;
impl DecorState for Room {
    fn tabs(&self) -> DecorTabs {
        DecorTabs { placed: 2, own: 1, base: 6, rent: Some(0), ..DecorTabs::default() }
    }
    fn rows(&self, mode: DecorMode) -> Vec<DecorRow> {
        match mode {
            DecorMode::Catalogue => vec![
                DecorRow {
                    name: "Bed".into(),
                    sub: "Bed - Large".into(),
                    price: Some(decor_price_text(Some(40))),
                    fav: true,
                    hot: false,
                },
                DecorRow {
                    name: "Chest".into(),
                    sub: "Chest - Small - holds things".into(),
                    price: Some(decor_price_text(Some(25))),
                    ..DecorRow::default()
                },
                DecorRow {
                    name: "Candle".into(),
                    sub: "Light - Small - gives light".into(),
                    price: Some(decor_price_text(None)),
                    ..DecorRow::default()
                },
            ],
            DecorMode::Room => vec![
                DecorRow {
                    name: "Chest".into(),
                    sub: "placed for 25 gold - holds things (not empty)".into(),
                    ..DecorRow::default()
                },
                DecorRow { name: "Table".into(), sub: "placed for 30 gold".into(), ..DecorRow::default() },
            ],
            _ => vec![],
        }
    }
    fn side(&self, mode: DecorMode, _row: usize) -> Option<DecorSide> {
        Some(match mode {
            DecorMode::Room => DecorSide::Placed {
                light: false,
                storage: true,
                own_item: false,
                holds: true,
                use_label: "Who may use: Me".into(),
                station: decor_station_words("Alchemy station", 1500, false, false, false),
            },
            _ => DecorSide::Place { why: None, looks: false },
        })
    }
}

/// A stand-in figure for the preview (the game draws the real character).
pub fn figure() -> UiImage {
    let (w, h) = (24u32, 48u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as i32 - 12, y as i32);
            let head = dy < 10 && dx * dx + (dy - 5) * (dy - 5) < 20;
            let body = (10..34).contains(&dy) && dx.abs() < 6;
            let legs = dy >= 34 && (dx.abs() - 3).abs() < 2;
            if head || body || legs {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[180, 170, 150, 255]);
            }
        }
    }
    UiImage { width: w, height: h, rgba }
}
