//! The ported windows' specs, ported from `src/ui/enhanced/enhancedPorts.js` (`PORT_SPECS`): each builds the
//! `PortView` the classic window shows, from the state the app reads off it. Acts are names the app maps to the
//! classic press (the JS's `at(win, rect)`) or method.
//!
//! Every catalogue comes in as display rows (names, prices and costs as the classic window answers them); nothing
//! here prices or computes. Departures: the bank's Silver rows come in already worded (the app owns `marksText` and
//! the day's caps); `cols`' width templates are equal columns.

use dfo_ui::TexId;

use crate::talk::port::{Block, PortButton, PortItem, PortSize, PortView};

/// The kinds `PORT_SPECS` holds.
pub const PORT_KINDS: [&str; 10] =
    ["guild", "coven", "bank", "bankpurchase", "transport", "daedra", "potion", "itemmaker", "spellmaker", "spellshop"];

/// The guild service rows the classic window adds (`REFORGE_ROW`, `LIFT_ROW`, `HEAL_CURSE_ROW`).
pub const REFORGE_ROW: &str = "Reforge";
pub const LIFT_ROW: &str = "Lift Curse";
pub const HEAL_CURSE_ROW: &str = "Heal Curse";
/// `EMPIRE_BANK_OF`.
pub const EMPIRE_BANK_OF: &str = "the Empire";

fn actions(items: Vec<PortButton>) -> Block {
    Block::Actions { items, column: true }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuildState {
    pub title: Option<String>,
    pub member: bool,
    /// `rankNeeds` for a member, `wayBack` for a stranger.
    pub needs: Option<Vec<String>>,
    /// `serviceLabel(service)`, empty when it has none.
    pub service: String,
    pub heal_curse: bool,
    pub reforge: bool,
    pub lift: bool,
}

pub fn guild(w: &GuildState) -> PortView {
    let mut items = Vec::new();
    if !w.member {
        items.push(PortButton::new("Join guild", "join").primary(true));
    }
    items.push(PortButton::new("Talk", "talk"));
    let service = if w.service.is_empty() { "Service" } else { &w.service };
    items.push(PortButton::new(service, "service").primary(w.member));
    if w.heal_curse {
        items.push(PortButton::new(HEAL_CURSE_ROW, "healCurse"));
    }
    if w.reforge {
        items.push(PortButton::new(REFORGE_ROW, "reforge"));
    } else if w.lift {
        items.push(PortButton::new(LIFT_ROW, "lift"));
    }
    let mut blocks = Vec::new();
    if let Some(rows) = &w.needs {
        blocks.push(Block::Text { rows: rows.clone(), center: false });
    }
    blocks.push(actions(items));
    PortView {
        kind: "guild".into(),
        title: w.title.clone().unwrap_or_else(|| "Guild Hall".into()),
        sub: (if w.member { "Member" } else { "Not a member" }).into(),
        size: PortSize::Narrow,
        blocks,
        foot: vec![PortButton::new("Exit", "exit")],
    }
}

pub fn coven() -> PortView {
    PortView {
        kind: "coven".into(),
        title: "Witches' Coven".into(),
        sub: "The daedra answer here".into(),
        size: PortSize::Narrow,
        blocks: vec![actions(vec![
            PortButton::new("Talk", "talk"),
            PortButton::new("Summon daedra", "summon").primary(true),
            PortButton::new("Quest", "quest"),
        ])],
        foot: vec![PortButton::new("Exit", "exit")],
    }
}

/// `TRANSACTION_TYPE` as the bank's entry field names it (`BANK_FIELD_LABEL`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankEntry {
    Deposit,
    Withdraw,
    Letter,
    Repay,
    Borrow,
    Marks,
    Other,
}

pub fn bank_field_label(e: BankEntry) -> &'static str {
    match e {
        BankEntry::Deposit => "Amount to deposit",
        BankEntry::Withdraw => "Amount to withdraw",
        BankEntry::Letter => "Letter of credit for",
        BankEntry::Repay => "Amount to repay",
        BankEntry::Borrow => "Amount to borrow",
        BankEntry::Marks => "Silver to sell",
        BankEntry::Other => "Amount",
    }
}

/// The bank's buttons, by the classic rect's name.
pub const BANK_GOLD: [(&str, &str); 4] = [
    ("depositGold", "Deposit gold"),
    ("withdrawGold", "Withdraw gold"),
    ("depositLetters", "Deposit letters"),
    ("withdrawLetter", "Letter of credit"),
];
pub const BANK_LOANS: [(&str, &str); 6] = [
    ("loanRepay", "Repay loan"),
    ("loanBorrow", "Borrow"),
    ("buyHouse", "Buy house"),
    ("sellHouse", "Sell house"),
    ("buyShip", "Buy ship"),
    ("sellShip", "Sell ship"),
];

/// The Silver group, online: its stats rows, the sell press's words and whether it may sell.
pub type Silver = (Vec<(String, String)>, String, bool);

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BankState {
    pub online: bool,
    pub city: Option<String>,
    pub region_name: Option<String>,
    /// The account row's label (`Empire account`, `Account in <region>` or `Account balance`) is the app's.
    pub account_label: String,
    pub account: String,
    /// `Banked in <region>` rows.
    pub elsewhere: Vec<(String, String)>,
    pub inventory: String,
    pub loan_due: String,
    pub loan_by: String,
    /// Rect names `w.enabled` refuses.
    pub refused: Vec<String>,
    pub silver: Option<Silver>,
    /// The open entry and its typed value.
    pub entry: Option<(BankEntry, String)>,
}

pub fn bank(w: &BankState) -> PortView {
    let busy = w.entry.is_some();
    let btn = |(name, label): &(&str, &str)| {
        PortButton::new(*label, *name).disabled(busy || w.refused.iter().any(|r| r == name))
    };
    let mut stats = vec![(w.account_label.clone(), w.account.clone(), false)];
    stats.extend(w.elsewhere.iter().map(|(a, b)| (a.clone(), b.clone(), false)));
    stats.push(("Gold carried".into(), w.inventory.clone(), false));
    let owed = w.loan_due.trim().parse::<f64>().is_ok_and(|n| n > 0.0);
    stats.push(("Loan owed".into(), w.loan_due.clone(), owed));
    stats.push(((if w.online { "Loan due" } else { "Loan due by" }).into(), w.loan_by.clone(), false));
    let group = |title: &str, items: Vec<PortButton>| Block::Group {
        title: Some(title.into()),
        blocks: vec![actions(items)],
        card: true,
    };
    let mut blocks = vec![
        Block::Stats(stats),
        Block::Cols(vec![
            vec![group("Gold", BANK_GOLD.iter().map(btn).collect())],
            vec![group("Loans & property", BANK_LOANS.iter().map(btn).collect())],
        ]),
    ];
    if let Some((rows, label, may)) = &w.silver {
        blocks.push(Block::Group {
            title: Some("Silver".into()),
            blocks: vec![
                Block::Stats(rows.iter().map(|(a, b)| (a.clone(), b.clone(), false)).collect()),
                actions(vec![PortButton::new(label.clone(), "sellMarks").disabled(!may)]),
            ],
            card: true,
        });
    }
    if let Some((e, value)) = &w.entry {
        blocks.push(Block::Field {
            label: Some(bank_field_label(*e).into()),
            value: value.clone(),
            active: true,
            placeholder: String::new(),
            button: None,
        });
    }
    let title = match (&w.city, w.online) {
        (_, true) => format!("Bank of {EMPIRE_BANK_OF}"),
        (Some(c), false) => format!("Bank of {c}"),
        (None, false) => "The Bank".into(),
    };
    let sub = if w.online { w.city.clone().or_else(|| w.region_name.clone()) } else { w.region_name.clone() };
    PortView {
        kind: "bank".into(),
        title,
        sub: sub.unwrap_or_default(),
        size: PortSize::Medium,
        blocks,
        foot: if busy {
            vec![PortButton::new("Confirm", "confirm").key("Enter").primary(true), PortButton::new("Cancel", "cancel")]
        } else {
            vec![PortButton::new("Exit", "exit")]
        },
    }
}

/// `bankPurchase`: the rows are `priceText(item)`; a row's act is `select:<i>`.
pub fn bank_purchase(ships: bool, rows: &[String], selected: i32, first: usize) -> PortView {
    let items = rows
        .iter()
        .enumerate()
        .map(|(i, r)| PortItem {
            label: r.clone(),
            on: i as i32 == selected,
            act: Some(format!("select:{i}")),
            ..PortItem::default()
        })
        .collect();
    PortView {
        kind: "bankpurchase".into(),
        title: (if ships { "Ships for sale" } else { "Houses for sale" }).into(),
        sub: String::new(),
        size: PortSize::Narrow,
        blocks: vec![Block::Rows {
            title: None,
            items,
            empty: "Nothing is for sale here.".into(),
            first,
            max_h: Some(320.0),
        }],
        foot: vec![
            PortButton::new("Buy", "buy").key("B").primary(true).disabled(selected < 0),
            PortButton::new("Exit", "exit"),
        ],
    }
}

/// `w.enabled` of the transport window; `dragon` carries `transportDragonText()`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TransportState {
    pub horse: bool,
    pub cart: bool,
    pub ship: bool,
    pub dragon: Option<String>,
}

pub fn transport(w: &TransportState) -> PortView {
    let mut items = vec![
        PortButton::new("On foot", "Foot"),
        PortButton::new("Horse", "Horse").disabled(!w.horse),
        PortButton::new("Cart", "Cart").disabled(!w.cart),
        PortButton::new("Ship", "Ship").disabled(!w.ship),
    ];
    if let Some(d) = &w.dragon {
        items.push(PortButton::new(d.clone(), "Dragon"));
    }
    PortView {
        kind: "transport".into(),
        title: "Transport".into(),
        sub: "How will you travel?".into(),
        size: PortSize::Narrow,
        blocks: vec![actions(items)],
        foot: vec![PortButton::new("Exit", "Escape")],
    }
}

/// The daedra speaking: its name, picture, the chunk of words, and whether it asks or is done.
pub fn daedra(
    name: Option<&str>,
    frame: Option<TexId>,
    chunk: &[String],
    last_chunk: bool,
    answer_given: bool,
) -> PortView {
    let foot = if last_chunk && !answer_given {
        vec![PortButton::new("Accept", "KeyY").key("Y").primary(true), PortButton::new("Refuse", "KeyN").key("N")]
    } else {
        vec![PortButton::new(if last_chunk { "Close" } else { "Continue" }, "continue").primary(true)]
    };
    PortView {
        kind: "daedra".into(),
        title: name.unwrap_or("A daedra answers").into(),
        sub: String::new(),
        size: PortSize::Wide,
        blocks: vec![Block::Canvas(frame), Block::Text { rows: chunk.to_vec(), center: true }],
        foot,
    }
}

/// A thing in the pack as a tile shows it: its name (`itemName`), picture and stack.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ware {
    pub name: String,
    pub icon: Option<TexId>,
    pub count: u32,
}

/// `tile`: a ware's tile, its act and how it is dressed.
fn tile(w: &Ware, act: String) -> PortItem {
    PortItem {
        label: w.name.clone(),
        icon: w.icon,
        badge: (w.count > 1).then(|| w.count.to_string()),
        act: Some(act),
        ..PortItem::default()
    }
}

/// The potion maker as the classic window holds it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PotionState {
    pub gold: String,
    /// `nameLabel`: the recipe chosen.
    pub recipe: Option<String>,
    pub ingredients: Vec<Ware>,
    pub cauldron: Vec<Ware>,
}

/// `potionMaker`: acts `add:<i>`, `take:<i>`, `recipes`, `mix`, `exit`.
pub fn potion_maker(w: &PotionState) -> PortView {
    let full = w.cauldron.len() >= 8;
    let ingredients = w
        .ingredients
        .iter()
        .enumerate()
        .map(|(i, it)| PortItem { disabled: full, ..tile(it, format!("add:{i}")) })
        .collect();
    let cauldron = w
        .cauldron
        .iter()
        .enumerate()
        .map(|(i, it)| PortItem { sub: "Take out".into(), ..tile(it, format!("take:{i}")) })
        .collect();
    PortView {
        kind: "potion".into(),
        title: "Potion Maker".into(),
        sub: match &w.recipe {
            Some(r) => format!("Recipe: {r}"),
            None => "Choose ingredients, or a known recipe".into(),
        },
        size: PortSize::Wide,
        blocks: vec![
            Block::Stats(vec![
                ("Gold".into(), w.gold.clone(), false),
                ("In the cauldron".into(), format!("{} / 8", w.cauldron.len()), false),
            ]),
            Block::Cols(vec![
                vec![Block::Tiles {
                    title: Some("Your ingredients".into()),
                    items: ingredients,
                    list: false,
                    empty: "You carry no ingredients.".into(),
                    first: 0,
                    max_h: Some(300.0),
                }],
                vec![
                    Block::Tiles {
                        title: Some("Cauldron".into()),
                        items: cauldron,
                        list: false,
                        empty: "The cauldron is empty.".into(),
                        first: 0,
                        max_h: Some(300.0),
                    },
                    Block::Actions {
                        items: vec![
                            PortButton::new("Recipes", "recipes").key("R"),
                            PortButton::new("Mix", "mix").key("M").primary(true).disabled(w.cauldron.is_empty()),
                        ],
                        column: false,
                    },
                ],
            ]),
        ],
        foot: vec![PortButton::new("Exit", "exit")],
    }
}

/// `TAB_WORDS` in `TAB_PAGES` order, with the classic rect each tab presses.
pub const ITEM_TABS: [(&str, &str); 4] = [
    ("Weapons & armor", "weaponsAndArmor"),
    ("Magic items", "magicItems"),
    ("Clothing & misc", "clothingAndMisc"),
    ("Ingredients", "ingredients"),
];

/// One power or side effect: its name (`enchantmentName`), its secondary (`enchantmentParamName`, or empty), and
/// whether it came with a power (`parentEnchantment`) or is the piece's own (`kept`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EnchantRow {
    pub name: String,
    pub secondary: String,
    pub forced: bool,
    pub kept: bool,
}

/// The item enchanter: the label strings are the window's `labels()`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemMakerState {
    pub gold: String,
    pub gold_cost: String,
    pub points: String,
    pub tab: usize,
    pub items: Vec<Ware>,
    /// Which of `items` is the chosen one, and the chosen piece itself (it may be off this tab).
    pub on: Option<usize>,
    pub selected: Option<Ware>,
    pub item_name: String,
    /// `makerKeepsName`: a Gilded piece keeps its record's name.
    pub keeps_name: bool,
    pub powers: Vec<EnchantRow>,
    pub side_effects: Vec<EnchantRow>,
}

/// `enchantRows`: acts `power:<i>` / `side:<i>`; a forced or kept row has none.
fn enchant_rows(rows: &[EnchantRow], tag: &str) -> Vec<PortItem> {
    rows.iter()
        .enumerate()
        .map(|(i, e)| PortItem {
            label: e.name.clone(),
            sub: e.secondary.clone(),
            muted: e.forced || e.kept,
            hint: (if e.kept {
                "The piece's own"
            } else if e.forced {
                "Added with its power"
            } else {
                "Remove"
            })
            .into(),
            act: (!e.forced && !e.kept).then(|| format!("{tag}:{i}")),
            ..PortItem::default()
        })
        .collect()
}

/// `itemMaker`: acts `tab:<rect>`, `select:<i>`, `deselect`, `nameItem`, `power:<i>`, `side:<i>`, `powersButton`,
/// `sideEffectsButton`, `enchant`, `exit`.
pub fn item_maker(w: &ItemMakerState) -> PortView {
    let sel = w.selected.as_ref();
    let chips = ITEM_TABS
        .iter()
        .enumerate()
        .map(|(i, (word, rect))| PortButton { on: w.tab == i, ..PortButton::new(*word, format!("tab:{rect}")) })
        .collect();
    let items = w
        .items
        .iter()
        .enumerate()
        .map(|(i, it)| PortItem { on: w.on == Some(i), ..tile(it, format!("select:{i}")) })
        .collect();
    let chosen = match sel {
        Some(it) => Block::Tiles {
            title: None,
            items: vec![PortItem { sub: "Put it back".into(), ..tile(it, "deselect".into()) }],
            list: true,
            empty: String::new(),
            first: 0,
            max_h: None,
        },
        None => Block::Text { rows: vec!["No item chosen.".into()], center: true },
    };
    let rename = PortButton::new("Rename", "nameItem").disabled(sel.is_none() || w.keeps_name);
    let field = Block::Field {
        label: Some("Name".into()),
        value: w.item_name.clone(),
        active: false,
        placeholder: sel.map(|s| s.name.clone()).unwrap_or_default(),
        button: Some(rename),
    };
    let list = |title: &str, rows: Vec<PortItem>, empty: &str| Block::Rows {
        title: Some(title.into()),
        items: rows,
        empty: empty.into(),
        first: 0,
        max_h: Some(170.0),
    };
    let add = |label: &str, act: &str| Block::Actions {
        items: vec![PortButton::new(label, act).disabled(sel.is_none())],
        column: false,
    };
    PortView {
        kind: "itemmaker".into(),
        title: "Item Enchanter".into(),
        sub: match sel {
            Some(it) => format!("Enchanting {}", if w.item_name.is_empty() { &it.name } else { &w.item_name }),
            None => "Choose an item to enchant".into(),
        },
        size: PortSize::Wide,
        blocks: vec![
            Block::Stats(vec![
                ("Gold".into(), w.gold.clone(), false),
                ("Gold cost".into(), w.gold_cost.clone(), false),
                ("Enchantment points".into(), w.points.clone(), false),
            ]),
            Block::Cols(vec![
                vec![
                    Block::Chips { label: None, items: chips },
                    Block::Tiles {
                        title: None,
                        items,
                        list: false,
                        empty: "Nothing of that kind in your pack.".into(),
                        first: 0,
                        max_h: Some(300.0),
                    },
                ],
                vec![
                    Block::Group { title: None, blocks: vec![chosen, field], card: true },
                    Block::Cols(vec![
                        vec![
                            list("Powers", enchant_rows(&w.powers, "power"), "No powers yet."),
                            add("Add power", "powersButton"),
                        ],
                        vec![
                            list("Side effects", enchant_rows(&w.side_effects, "side"), "No side effects."),
                            add("Add side effect", "sideEffectsButton"),
                        ],
                    ]),
                ],
            ]),
        ],
        foot: vec![
            PortButton::new("Enchant", "enchant").primary(true).disabled(sel.is_none()),
            PortButton::new("Exit", "exit"),
        ],
    }
}

/// `EDITOR_ROWS`: each group's title and its fields (key, label).
pub const EDITOR_ROWS: [(&str, &[(&str, &str)]); 3] = [
    ("Duration", &[("durationBase", "Base"), ("durationMod", "Plus"), ("durationPerLevel", "Per level")]),
    ("Chance", &[("chanceBase", "Base"), ("chanceMod", "Plus"), ("chancePerLevel", "Per level")]),
    (
        "Magnitude",
        &[
            ("magnitudeBaseLow", "Base min"),
            ("magnitudeBaseHigh", "Base max"),
            ("magnitudeLevelBase", "Plus min"),
            ("magnitudeLevelHigh", "Plus max"),
            ("magnitudePerLevel", "Per level"),
        ],
    ),
];

/// The spellmaker's effect editor: the effect's name, its description rows, each field's value and whether it is
/// enabled (by `EDITOR_ROWS` key), and the cost as the editor answers it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpellEditor {
    pub effect: Option<String>,
    pub description: Vec<String>,
    pub fields: Vec<(String, i32, bool)>,
    pub cost: String,
}

/// The spellmaker as the classic window holds it; the label strings are its `labels()`, the target and element
/// words its tips (`SPELL_MAKER_TIPS`) with whether each is allowed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpellMakerState {
    pub gold: String,
    pub gold_cost: String,
    pub sp_cost: String,
    pub max_sp: String,
    /// The three slots' effect names.
    pub slots: [Option<String>; 3],
    /// `firstFreeSlot() === -1`.
    pub full: bool,
    pub name: String,
    pub targets: Vec<(String, bool)>,
    pub range_type: usize,
    pub elements: Vec<(String, bool)>,
    pub element: usize,
    pub icon: Option<TexId>,
    pub icon_index: usize,
    pub editor: Option<SpellEditor>,
    /// The icon picker is up: every icon's picture.
    pub picker: Option<Vec<Option<TexId>>>,
}

/// `spellMaker` (with `spellEditorView` and `iconPickerView`): acts `effect:<i>`, `addEffect`, `nameSpell`,
/// `target:<i>`, `element:<i>`, `previousIcon`, `selectIcon`, `nextIcon`, `buySpell`, `newSpell`, `exit`; the
/// editor's `down:<field>`, `up:<field>`, `editorExit`; the picker's `icon:<i>`, `iconCancel`.
pub fn spell_maker(w: &SpellMakerState) -> PortView {
    if let Some(ed) = &w.editor {
        let value = |f: &str| w_field(ed, f);
        let mut blocks = vec![Block::Text { rows: ed.description.clone(), center: false }];
        for (title, fields) in EDITOR_ROWS {
            blocks.push(Block::Group {
                title: Some(title.into()),
                blocks: fields
                    .iter()
                    .map(|(f, l)| {
                        let (v, en) = value(f);
                        Block::Spinner {
                            label: l.to_string(),
                            value: v.to_string(),
                            down: format!("down:{f}"),
                            up: format!("up:{f}"),
                            disabled: !en,
                        }
                    })
                    .collect(),
                card: false,
            });
        }
        blocks.push(Block::Stats(vec![("Spell point cost".into(), ed.cost.clone(), false)]));
        return PortView {
            kind: "spellmaker".into(),
            title: ed.effect.clone().unwrap_or_else(|| "Effect".into()),
            sub: "Effect settings".into(),
            size: PortSize::Medium,
            blocks,
            foot: vec![PortButton::new("Done", "editorExit").primary(true)],
        };
    }
    if let Some(icons) = &w.picker {
        let items = icons
            .iter()
            .enumerate()
            .map(|(i, t)| PortItem {
                label: (i + 1).to_string(),
                icon: *t,
                on: i == w.icon_index,
                act: Some(format!("icon:{i}")),
                ..PortItem::default()
            })
            .collect();
        return PortView {
            kind: "spellmaker".into(),
            title: "Choose an icon".into(),
            sub: String::new(),
            size: PortSize::Medium,
            blocks: vec![Block::IconGrid { items, first: 0 }],
            foot: vec![PortButton::new("Cancel", "iconCancel").key("Esc")],
        };
    }
    let slots = w
        .slots
        .iter()
        .enumerate()
        .map(|(i, e)| PortItem {
            label: e.clone().unwrap_or_else(|| "Empty slot".into()),
            sub: if e.is_some() { "Edit or remove".into() } else { String::new() },
            muted: e.is_none(),
            act: e.as_ref().map(|_| format!("effect:{i}")),
            ..PortItem::default()
        })
        .collect();
    // an element's tip ends " based" (Fire based), which the chip drops
    let chips = |list: &[(String, bool)], at: usize, tag: &str| {
        list.iter()
            .enumerate()
            .map(|(i, (l, ok))| PortButton {
                on: at == i,
                ..PortButton::new(l.replace(" based", ""), format!("{tag}:{i}")).disabled(!ok)
            })
            .collect()
    };
    PortView {
        kind: "spellmaker".into(),
        title: "Spellmaker".into(),
        sub: if w.name.is_empty() { "An unnamed spell".into() } else { format!("\u{201c}{}\u{201d}", w.name) },
        size: PortSize::Wide,
        blocks: vec![
            Block::Stats(vec![
                ("Gold".into(), w.gold.clone(), false),
                ("Gold cost".into(), w.gold_cost.clone(), false),
                ("Spell point cost".into(), w.sp_cost.clone(), false),
                ("Your max spell points".into(), w.max_sp.clone(), false),
            ]),
            Block::Cols(vec![
                vec![
                    Block::Rows {
                        title: Some("Effects".into()),
                        items: slots,
                        empty: String::new(),
                        first: 0,
                        max_h: None,
                    },
                    Block::Actions {
                        items: vec![PortButton::new("Add effect", "addEffect").primary(!w.full).disabled(w.full)],
                        column: false,
                    },
                    Block::Field {
                        label: Some("Name".into()),
                        value: w.name.clone(),
                        active: false,
                        placeholder: "Unnamed".into(),
                        button: Some(PortButton::new("Name spell", "nameSpell")),
                    },
                ],
                vec![
                    Block::Chips { label: Some("Target".into()), items: chips(&w.targets, w.range_type, "target") },
                    Block::Chips { label: Some("Element".into()), items: chips(&w.elements, w.element, "element") },
                    Block::Group {
                        title: Some("Icon".into()),
                        blocks: vec![
                            Block::Picture { tex: w.icon, alt: (w.icon_index + 1).to_string() },
                            Block::Actions {
                                items: vec![
                                    PortButton::new("\u{2039}", "previousIcon"),
                                    PortButton::new("Choose", "selectIcon"),
                                    PortButton::new("\u{203a}", "nextIcon"),
                                ],
                                column: false,
                            },
                        ],
                        card: false,
                    },
                ],
            ]),
        ],
        foot: vec![
            PortButton::new("Buy spell", "buySpell").primary(true),
            PortButton::new("New spell", "newSpell"),
            PortButton::new("Exit", "exit"),
        ],
    }
}

fn w_field(ed: &SpellEditor, f: &str) -> (i32, bool) {
    ed.fields.iter().find(|(k, _, _)| k == f).map_or((0, false), |(_, v, en)| (*v, *en))
}

/// The spell on the shop's counter: its name, icon, casting cost and target and element words (`spellFrame`),
/// and its effects (name, numbers) as `effectWords` gives them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShopSpell {
    pub name: String,
    pub icon: Option<TexId>,
    pub cast_cost: i64,
    pub target: Option<String>,
    pub element: Option<String>,
    pub effects: Vec<(String, String)>,
}

/// The spell shop: the gold carried, the shelf (name, the window's own `tradePrice`), the chosen row and spell.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpellShopState {
    pub gold: i64,
    pub shop_name: Option<String>,
    pub shelf: Vec<(String, i64)>,
    pub selected: Option<usize>,
    pub spell: Option<ShopSpell>,
}

/// `spellShop`: acts `row:<i>`, `effect:<k>`, `buy`, `exit`.
pub fn spell_shop(w: &SpellShopState) -> PortView {
    let gold = w.gold;
    let shelf = w
        .shelf
        .iter()
        .enumerate()
        .map(|(i, (name, price))| PortItem {
            label: name.clone(),
            value: Some(format!("{price} gp")),
            on: w.selected == Some(i),
            muted: *price > gold,
            hint: if *price > gold { "More than you have".into() } else { String::new() },
            act: Some(format!("row:{i}")),
            ..PortItem::default()
        })
        .collect();
    let price = w.selected.and_then(|i| w.shelf.get(i)).map_or(0, |r| r.1);
    let can_pay = price <= gold;
    let right = match &w.spell {
        Some(sp) => {
            let fx = sp
                .effects
                .iter()
                .enumerate()
                .map(|(k, (n, sub))| PortItem {
                    label: n.clone(),
                    sub: sub.clone(),
                    hint: "What it does".into(),
                    act: Some(format!("effect:{k}")),
                    ..PortItem::default()
                })
                .collect();
            let dash = |o: &Option<String>| o.clone().unwrap_or_else(|| "-".into());
            vec![
                Block::Group {
                    title: Some(sp.name.clone()),
                    blocks: vec![
                        Block::Picture { tex: sp.icon, alt: sp.name.clone() },
                        Block::Stats(vec![
                            ("Casting cost".into(), format!("{} spell points", sp.cast_cost), false),
                            ("Target".into(), dash(&sp.target), false),
                            ("Element".into(), dash(&sp.element), false),
                        ]),
                    ],
                    card: false,
                },
                Block::Rows {
                    title: Some("Effects".into()),
                    items: fx,
                    empty: "This spell has no effects.".into(),
                    first: 0,
                    max_h: None,
                },
                Block::Text {
                    rows: vec![if can_pay {
                        format!("{price} gold to learn it.")
                    } else {
                        format!("It costs {price} gold. You have {gold}.")
                    }],
                    center: false,
                },
            ]
        }
        None => vec![Block::Text { rows: vec!["Choose a spell on the shelf.".into()], center: true }],
    };
    let chosen = w.spell.is_some();
    PortView {
        kind: "spellshop".into(),
        title: "Buy Spells".into(),
        sub: w
            .shop_name
            .clone()
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "The guild\u{2019}s spells for sale".into()),
        size: PortSize::Wide,
        blocks: vec![
            Block::Stats(vec![
                ("Your gold".into(), format!("{gold} gp"), false),
                ("Spells on offer".into(), w.shelf.len().to_string(), false),
                ("Price".into(), if chosen { format!("{price} gp") } else { "-".into() }, !can_pay),
            ]),
            Block::Cols(vec![
                vec![Block::Rows {
                    title: Some("On the shelf".into()),
                    items: shelf,
                    empty: "Nothing for sale here.".into(),
                    first: 0,
                    max_h: Some(360.0),
                }],
                right,
            ]),
        ],
        foot: vec![
            PortButton::new(if chosen { format!("Buy for {price} gp") } else { "Buy".into() }, "buy")
                .key("B")
                .primary(true)
                .disabled(!chosen),
            PortButton::new("Leave", "exit").key("E"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};
    use crate::talk::port::{sheet, sheet_at, PortRequest};

    fn hits(v: &crate::sheet::View, p: &PortView) -> Vec<String> {
        sheet(v, p)
            .items
            .iter()
            .filter_map(|i| match i {
                crate::sheet::Item::Hit { req: PortRequest::Act(a), .. } => Some(a.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn specs_lay_out_and_press() {
        let g = guild(&GuildState {
            member: false,
            service: String::new(),
            reforge: true,
            lift: true,
            ..Default::default()
        });
        let Block::Actions { items, .. } = &g.blocks[0] else { panic!() };
        assert_eq!(
            items.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(),
            ["Join guild", "Talk", "Service", "Reforge"]
        );
        let b = bank(&BankState {
            entry: Some((BankEntry::Borrow, "12".into())),
            loan_due: "30".into(),
            ..Default::default()
        });
        assert_eq!(b.title, "The Bank");
        let t = transport(&TransportState::default());
        let p = bank_purchase(true, &["Small ship  10000".into()], -1, 0);
        for v in views() {
            for view in [&g, &coven(), &b, &t, &p, &daedra(None, None, &["Will you?".into()], true, false)] {
                assert!(inside(&v, &sheet(&v, view)), "{} at {}x{}", view.kind, v.w, v.h);
            }
            let th = hits(&v, &t);
            assert!(th.contains(&"Foot".into()) && !th.contains(&"Horse".into()), "a disabled mode has no press");
            let bh = hits(&v, &b);
            assert!(bh.contains(&"confirm".into()) && !bh.contains(&"depositGold".into()), "busy: only the entry");
            assert!(!hits(&v, &p).contains(&"buy".into()));
        }
    }

    #[test]
    fn makers_and_the_shop() {
        let ware = |n: &str, c| Ware { name: n.into(), icon: None, count: c };
        let pot = potion_maker(&PotionState {
            gold: "120".into(),
            recipe: None,
            ingredients: vec![ware("Troll blood", 3), ware("Ichor", 1)],
            cauldron: vec![],
        });
        let im = item_maker(&ItemMakerState {
            items: vec![ware("Dwarven mace", 1)],
            powers: vec![EnchantRow { name: "Cast when used".into(), forced: false, ..Default::default() }],
            side_effects: vec![EnchantRow { name: "Extra weight".into(), forced: true, ..Default::default() }],
            ..Default::default()
        });
        let mut sm = SpellMakerState {
            slots: [Some("Damage Health".into()), None, None],
            targets: vec![("Caster only".into(), true), ("By touch".into(), false)],
            elements: vec![("Fire based".into(), true)],
            ..Default::default()
        };
        let main = spell_maker(&sm);
        sm.editor = Some(SpellEditor {
            effect: Some("Damage Health".into()),
            fields: vec![("durationBase".into(), 3, true), ("chanceBase".into(), 0, false)],
            ..Default::default()
        });
        let editor = spell_maker(&sm);
        let shop = spell_shop(&SpellShopState {
            gold: 50,
            shelf: vec![("Fireball".into(), 80), ("Light".into(), 20)],
            selected: Some(0),
            spell: Some(ShopSpell {
                name: "Fireball".into(),
                effects: vec![("Damage Health".into(), "1-10".into())],
                ..Default::default()
            }),
            ..Default::default()
        });
        let Block::Cols(cols) = &main.blocks[1] else { panic!() };
        let Block::Chips { items, .. } = &cols[1][1] else { panic!() };
        assert_eq!(items[0].label, "Fire");
        for v in views() {
            for view in [&pot, &im, &main, &editor, &shop] {
                assert!(inside(&v, &sheet(&v, view)), "{} at {}x{}", view.kind, v.w, v.h);
            }
            assert!(!hits(&v, &pot).contains(&"mix".into()), "an empty cauldron does not mix");
            assert!(hits(&v, &pot).contains(&"add:0".into()));
            assert!(!hits(&v, &im).contains(&"enchant".into()) && !hits(&v, &im).contains(&"side:0".into()));
            assert!(!hits(&v, &main).contains(&"effect:1".into()) && !hits(&v, &main).contains(&"target:1".into()));
            assert!(!hits(&v, &editor).contains(&"up:chanceBase".into()));
            assert!(hits(&v, &shop).contains(&"buy".into()));
        }
        assert_eq!(shop.foot[0].label, "Buy for 80 gp");
        // the editor's eleven spinners overflow a short view: the body scrolls
        let v = &views()[1];
        let s = sheet_at(v, &editor, 1e6);
        assert!(s.hits().iter().any(|(_, r)| matches!(r, PortRequest::Scroll(m) if *m > 0.0)));
        assert!(inside(v, &s));
    }
}
