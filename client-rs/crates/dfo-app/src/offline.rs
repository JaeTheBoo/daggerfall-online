//! The offline viewer: a [`WorldSource`] with no server. It flies the camera where the intents ask (free-fly, no
//! collision) and walks a few sample mobiles round the entry, so the window is usable before networking lands.
//! It also stands in for the server behind the screens: a sample character in gear, pack, journal, spellbook, guild
//! and tracked quest, a talk on Interact, a book on using the sample book, a trip on a travel request, a shopkeeper
//! on Activate (a merchant, then a smith, then a guild hall, in turn), the rollout on Rest (after the level-30
//! question) and the notice board's traders page on Transport. Nothing here is a game rule: the answers are samples,
//! so every screen shows something.

use dfo_audio::songs::Playlist;
use dfo_intent::{
    Event, Guild, GuildAsk, GuildWare, Hud, Intent, Item, LevelAsk, LevelRow, LevelUp, Look, Loot, MapMark,
    MapMarkKind, Mobile, MobileAnim, MobileKind, MoveKeys, Place, Player, Pose, Prompt, Shop, ShopAsk, ShopKind, Skill,
    Spell, Talk, Tracker, Trade, TradeAsk, TradeKind, Trader, Vendor, VendorAsk, VendorPiece, WorldSource, WorldView,
};

use crate::screens::Screen;

/// Metres a second; Run is four times it.
pub const SPEED: f32 = 6.0;
/// The eye stands this far over the feet (dfo-scene EYE_HEIGHT).
const EYE_HEIGHT: f32 = 1.7;
/// One sample mobile's cycle (s): walking half of it, then standing, then a blow.
const CYCLE: f64 = 4.0;
/// A lit torch in hand: the Torch item template's (247) capacityOrTarget, the range src/systems/playerTorch.js gives it.
const TORCH_RANGE: f32 = 14.0;
/// The sample mobiles' row: metres ahead of the entry, between homes, and each one's circle.
const AHEAD: f32 = 6.0;
const APART: f32 = 3.0;
const CIRCLE: f32 = 0.8;
/// The sample book's item id, and the book it opens.
pub const BOOK_ITEM: u64 = 7;
const BOOK_FILE: &str = "BOK00000.TXT";
/// The level-30 question's id.
const PVP_ASK: u32 = 30;
/// The sample traders' clock (server seconds).
const NOW: f64 = 1_000_000.0;
/// A sample basket's price a piece.
const PIECE_PRICE: i64 = 25;

/// A worn piece's look: (group, template, archive, record, variants, draw order, material, slot).
type LookRow = (u8, i32, i32, i32, i32, i32, i32, i32);

/// A worn piece's look from its row.
fn look((group, template, archive, record, variants, draw_order, material, slot): LookRow) -> Look {
    let either_hand = group == 3 && crate::itemart::either_hand("Weapons", template as i64);
    Look { group, template, archive, record, variants, draw_order, material, slot, either_hand, ..Look::default() }
}

/// A pack item's picture with no look (a ring, a gem, a book): the picture law's for its template.
fn world(group: &str, template: i64) -> (u16, u16) {
    let it = dfo_items::Item::new(group, template);
    crate::itemart::law_key(&it, dfo_items::picture::Identity::default()).map_or((0, 0), |k| (k.0, k.1))
}

/// The sample character: a Breton spellsword with a little in the pack (the icons are the item templates' pictures).
pub(crate) fn sample_player() -> Player {
    // page: src/ui/packPages.js's index (0 weapons, 1 armour, 2 clothing, 6 books, 7 valuables, 8 misc); full condition
    let item = |id, name: &str, tab, icon, weight, worn, page: u8, condition: i32| Item {
        id,
        name: name.into(),
        tab,
        icon,
        stack: 1,
        weight,
        worn,
        page: Some(page),
        condition: Some((condition, condition)),
        ..Item::default()
    };
    // The worn ones: an iron cuirass and greaves, a cloak, a longsword and a kite shield.
    // a piece with a look leaves its picture unset: the app draws it by the picture law, for either body
    let wear = |it: Item, l: LookRow| Item { worn: Some(l.7 as u8), look: Some(look(l)), icon: (0, 0), ..it };
    // A piece in the pack carries its picture fields too: the list draws it by them.
    let carry = |it: Item, l: LookRow| Item { look: Some(look(l)), icon: (0, 0), ..it };
    let skill = |name: &str, value, page| Skill { name: name.into(), value, page, mastered: false };
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    Player {
        name: "Aldric Selvane".into(),
        race: "Breton".into(),
        class: "Spellsword".into(),
        level: 7,
        gold: 1240,
        stats: [(55, 55), (62, 62), (48, 50), (57, 57), (50, 50), (60, 55), (45, 45), (52, 52)],
        encumbrance: (34, 75),
        skills: vec![
            skill("Long Blade", 42, 1),
            skill("Destruction", 38, 1),
            skill("Block", 30, 1),
            skill("Alteration", 27, 2),
            skill("Restoration", 25, 2),
            skill("Dodging", 22, 2),
            skill("Etiquette", 18, 3),
            skill("Mercantile", 15, 3),
            skill("Running", 20, 3),
            skill("Axe", 9, 4),
            skill("Climbing", 12, 4),
            skill("Swimming", 14, 4),
        ],
        items: vec![
            wear(item(1, "Longsword", 0, (234, 12), 4.5, None, 0, 3200), (3, 120, 234, 12, 0, 100, 3, 19)),
            carry(item(2, "Dagger", 0, (234, 5), 0.5, None, 0, 1600), (3, 113, 234, 5, 0, 100, 0, 19)),
            wear(item(3, "Cuirass", 0, (245, 3), 12.5, None, 1, 4096), (2, 102, 245, 3, 5, 50, 0x200, 18)),
            wear(item(8, "Greaves", 0, (245, 10), 2.5, None, 1, 3072), (2, 104, 245, 10, 7, 30, 0x200, 23)),
            wear(item(9, "Casual Cloak", 2, (239, 21), 1.0, None, 2, 140), (0, 154, 239, 21, 6, 90, 0, 14)),
            wear(item(10, "Kite Shield", 0, (245, 35), 7.5, None, 1, 2048), (2, 111, 245, 35, 0, 110, 0x200, 21)),
            item(4, "Ring", 1, world("Jewellery", 135), 0.25, Some(4), 7, 1200),
            item(5, "Torch", 2, world("UselessItems2", 247), 0.5, None, 8, 50),
            item(6, "Ruby", 3, world("Gems", 0), 0.25, None, 7, 1000),
            item(BOOK_ITEM, "The First Scroll of Baan Dar", 2, world("Books", 277), 2.0, None, 6, 20),
        ],
        // The doll's numbers and figure for this kit, as the JS sample character's (dollArmour, armourPlaque).
        armour: Some([0, 0, 3, 7, 3, 10, 0]),
        armour_figure: Some(4.3),
        quests: vec![
            vec!["Lady Brisienna asked me to meet her".into(), "at the Rusty Relic in Daggerfall.".into()],
            vec!["The Fighters Guild wants the rats in".into(), "Privateer's Hold cleared out.".into()],
        ],
        notes: vec![vec!["Buy a better shield.".into()], vec!["Ask about Lysandus.".into()]],
        spells: vec![
            spell("Fireball", 18, pair("Damage", "Health"), (12, 3, 0)),
            spell("Heal", 9, pair("Heal", "Health"), (5, 0, 4)),
            spell("Levitate", 50, pair("Levitate", ""), (30, 0, 4)),
            spell("Light", 5, pair("Light", ""), (8, 0, 4)),
        ],
        guild: Some(sample_guild()),
        // A bounty held near Daggerfall and a lair heard of to its east.
        map_marks: vec![
            MapMark { cx: 205.5, cy: 210.5, r: 1.5, label: "Bounty".into(), ..MapMark::default() },
            MapMark { kind: MapMarkKind::Revenant, cx: 226.5, cy: 205.5, r: 1.5, label: "Revenant lair".into() },
        ],
        tracker: Some(Tracker {
            title: "The Rusty Relic".into(),
            main: true,
            pinned: true,
            opening: "Meet Lady Brisienna at the Rusty Relic.".into(),
            place: "Daggerfall, Daggerfall".into(),
            time: "Main Quest - 2 days left".into(),
            ..Tracker::default()
        }),
        ..Player::default()
    }
}

fn spell(name: &str, cost: i32, effect: (String, String), (icon, target, element): (u16, u8, u8)) -> Spell {
    Spell { name: name.into(), cost, effects: vec![effect], icon, target, element }
}

fn sample_guild() -> Guild {
    let ware = |name: &str, price: &str, held: bool, why: Option<&str>| GuildWare {
        key: name.into(),
        name: name.into(),
        for_hall: !held,
        state: if held { "You own this.".into() } else { "The guild owns 0 of 1. 0 set down.".into() },
        price: price.into(),
        held,
        why: why.map(String::from),
    };
    Guild {
        name: "The Iron Oath".into(),
        shop_open: true,
        marks: 120,
        guild_marks: 900,
        wares: vec![
            ware("Banner of the Oath", "300 marks", false, None),
            ware("Oak Table", "80 marks", false, Some("Your rank may not buy hall furniture.")),
            ware("Guild Tabard", "40 marks", true, None),
        ],
        rank_names: vec!["Guildmaster".into(), "Warden".into(), "Member".into()],
        rank_counts: vec![1, 2, 5],
        master: true,
        powers: vec![("invite".into(), "Invite members".into(), vec![true, true, false])],
        can_add_rank: true,
        can_remove_rank: true,
        requests: vec!["Mara asks to join.".into()],
        can_answer: true,
        logo_state: "The guild has no logo yet.".into(),
        logo_send: true,
        // The JS crest sample's wolf: gold on azure.
        arms: Some(dfo_intent::GuildArms {
            field: "azure".into(),
            border: "gold".into(),
            device: "wolf".into(),
            ..dfo_intent::GuildArms::default()
        }),
        ..Guild::default()
    }
}

/// The sample shops in the order Activate opens them.
fn sample_shop(n: usize) -> Shop {
    let kind = match n % 3 {
        0 => ShopKind::Merchant { service: "Sell".into() },
        1 => ShopKind::Repair,
        _ => ShopKind::Hall {
            member: true,
            service: "Training".into(),
            key: Some('T'),
            reforge: true,
            lift: false,
            heal_curse: true,
        },
    };
    let rows = n.is_multiple_of(3);
    Shop { kind, portal: rows.then(|| "Portal Stone".into()), wardrobe: rows.then(|| "Wardrobe".into()) }
}

/// The sample trader's stock (the JS sample's `stock()`: a steel longsword and dagger, a chain cuirass), priced as the
/// server would state it.
fn sample_stock() -> Vec<Item> {
    // the picture is the law's from the look, as for the pack's pieces
    let ware = |id, name: &str, weight, price, condition, l: LookRow| Item {
        id,
        name: name.into(),
        stack: 1,
        weight,
        look: Some(look(l)),
        condition: Some((condition, condition)),
        price: Some(price),
        ..Item::default()
    };
    vec![
        ware(101, "Longsword", 5.5, 123, 3200, (3, 120, 234, 12, 0, 100, 1, 19)),
        ware(102, "Dagger", 0.5, 8, 1600, (3, 113, 234, 5, 0, 100, 1, 19)),
        ware(103, "Cuirass", 12.5, 273, 4096, (2, 102, 245, 3, 5, 50, 0x100, 18)),
    ]
}

fn sample_trade(mode: TradeKind) -> Trade {
    let remote = match mode {
        TradeKind::Buy => sample_stock(),
        _ => Vec::new(),
    };
    Trade { mode, remote, title: Some("The Item Art Shop".into()), ..Trade::default() }
}

/// A body's loot: the trader's stock and a ruby (the JS sample's `lootPile()`).
pub(crate) fn sample_loot() -> Loot {
    let mut items: Vec<Item> = sample_stock().into_iter().map(|i| Item { price: None, ..i }).collect();
    items.push(Item {
        id: 104,
        name: "Ruby".into(),
        tab: 3,
        icon: world("Gems", 0),
        stack: 1,
        weight: 0.25,
        page: Some(7),
        condition: Some((1000, 1000)),
        ..Item::default()
    });
    Loot { title: "Loot".into(), items }
}

fn sample_vendor() -> Vendor {
    let piece = |name: &str, price, at| VendorPiece { name: name.into(), price, at, ..VendorPiece::default() };
    Vendor {
        now: NOW,
        traders: vec![Trader {
            town: "Daggerfall".into(),
            pieces: vec![
                piece("Dwarven Longsword", 900, NOW + 3.0 * 86_400.0),
                piece("Silver Ring", 140, NOW + 5.0 * 3600.0),
            ],
        }],
        sold: vec![piece("Elven Dagger", 380, NOW - 2.0 * 3600.0)],
        takings: 380,
        region: "Daggerfall".into(),
        ..Vendor::default()
    }
}

fn sample_level_up(level: i32) -> LevelUp {
    let names = ["Strength", "Intelligence", "Willpower", "Agility", "Endurance", "Personality", "Speed", "Luck"];
    let row = |(i, n): (usize, &&str)| LevelRow {
        label: n.to_string(),
        value: 50 + i as i32,
        live: 50 + i as i32,
        can_raise: true,
        ..LevelRow::default()
    };
    LevelUp {
        crown: format!("You have risen to level {}", level + 1),
        rows: names.iter().enumerate().map(row).collect(),
        pool: 3,
        vitals: vec![("Health".into(), "+9".into()), ("Magicka".into(), "+4".into())],
        ribbon: vec!["Long Blade 42 -> 43".into()],
        ..LevelUp::default()
    }
}

/// The sample talk Interact opens, and its answers' replies.
fn sample_talk() -> Talk {
    Talk {
        lines: vec!["Greetings, traveller.".into(), "What brings you here?".into()],
        // Enough topics that the list scrolls, as a town's speaker's does; the last one ends the talk.
        options: [
            "Where am I?",
            "Any news?",
            "Where is the Mages Guild?",
            "Where is a tavern?",
            "Who rules here?",
            "Tell me about Lysandus.",
            "Any work for me?",
            "Goodbye.",
        ]
        .map(String::from)
        .to_vec(),
        ..Talk::default()
    }
}
/// The level-30 question the rollout waits on.
fn pvp_question() -> Prompt {
    Prompt {
        id: PVP_ASK,
        rows: vec!["You can now fight other players.".into(), "Take part in PvP?".into()],
        yes_no: true,
        ..Prompt::default()
    }
}

const REPLIES: [&str; 7] = [
    "You stand in the Iliac Bay, friend, where every road leads to trouble.",
    "They say a band of brigands waits by the old bridge at night.",
    "The Mages Guild hall stands by the north gate.",
    "The Rusty Relic is down by the docks.",
    "Queen Aubk-i rules here from Daggerfall Castle.",
    "Lysandus was our king. Some say his ghost walks at night.",
    "The Fighters Guild always needs a strong arm.",
];

pub struct OfflineViewer {
    view: WorldView,
    /// A start the command line asked for, in place of the entry.
    start: Option<Pose>,
    keys: MoveKeys,
    clock: f64,
    /// Each sample mobile's home: where it circles.
    homes: Vec<[f32; 3]>,
    events: Vec<Event>,
    player: Player,
    /// The shops Activate has opened so far.
    shops: usize,
    /// The sample mobiles walk (off for clean shots of a place).
    mobiles: bool,
}

impl OfflineViewer {
    pub fn new(place: Option<Place>, start: Option<Pose>) -> OfflineViewer {
        OfflineViewer {
            view: WorldView {
                place,
                pose: start.unwrap_or_default(),
                // Noon, and sample values so the bars show.
                minute: 12 * 60,
                hud: Hud { health: (80.0, 100.0), fatigue: (60.0, 100.0), magicka: (45.0, 60.0) },
                torch: TORCH_RANGE,
                // shortcut: summer, fair weather and a temperate climate; a server sends its own.
                season: 2,
                winter: Some(false),
                climate: Some(231),
                weather_style: Some(0),
                overworld: false,
                ..WorldView::default()
            },
            start,
            keys: MoveKeys::default(),
            clock: 0.0,
            homes: Vec::new(),
            events: Vec::new(),
            player: sample_player(),
            shops: 0,
            mobiles: true,
        }
    }

    /// The viewer with no sample mobiles.
    pub fn without_mobiles(mut self) -> OfflineViewer {
        self.mobiles = false;
        self
    }

    /// csa: the eye set over `feet` (a helm taken or left, a deck carrying its helmsman; the look turns with the input's).
    pub fn pin_feet(&mut self, feet: [f64; 3]) {
        self.view.pose.eye = [feet[0] as f32, (feet[1] + f64::from(EYE_HEIGHT)) as f32, feet[2] as f32];
    }

    /// Open `screen`'s sample state at once, as the server would (for `--screen` snapshots).
    pub fn stage(&mut self, screen: Screen) {
        let p = &mut self.player;
        match screen {
            Screen::Merchant => p.shop = Some(sample_shop(0)),
            Screen::Repair => p.shop = Some(sample_shop(1)),
            Screen::Hall => p.shop = Some(sample_shop(2)),
            Screen::Trade => p.trade = Some(sample_trade(TradeKind::Buy)),
            Screen::Vendor => p.vendor = Some(sample_vendor()),
            Screen::LevelUp => p.level_up = Some(sample_level_up(p.level)),
            Screen::Prompt => p.prompt = Some(pvp_question()),
            _ => {}
        }
    }

    /// A body's loot open beside the pack, as the server would open it (for `--screen loot`).
    pub fn stage_loot(&mut self) {
        self.player.loot = Some(sample_loot());
    }

    /// The sample basket's price, as the server would set it.
    fn price(&mut self) {
        if let Some(t) = &mut self.player.trade {
            t.cost = t.remote.len() as i64 * PIECE_PRICE;
            t.offer = vec![format!("The price is {} gold.", t.cost), "Agreed?".into()];
        }
    }

    fn item(&mut self, id: u64) -> Option<&mut Item> {
        self.player.items.iter_mut().find(|i| i.id == id)
    }

    fn say(&mut self, text: String) {
        self.events.push(Event::Notice(text));
    }

    /// A screen's request, answered with the sample's change and a notice.
    fn answer(&mut self, i: Intent) {
        match i {
            Intent::Interact => self.player.talk = Some(sample_talk()),
            Intent::TalkPick(n) => {
                self.player.talk = REPLIES.get(n as usize).map(|r| Talk {
                    lines: vec![r.to_string()],
                    options: vec![],
                    ..Talk::default()
                })
            }
            Intent::Goodbye => self.player.talk = None,
            Intent::Equip { item } => {
                let taken: Vec<u8> = self.player.items.iter().filter_map(|i| i.worn).collect();
                let free = (0..12).find(|s| !taken.contains(s));
                // A body piece goes to its own slot, whatever stood there going back to the pack.
                let own = self.item(item).and_then(|i| i.look.as_ref()).map(|l| l.slot as u8);
                if let Some(slot) = own {
                    self.player.items.iter_mut().filter(|i| i.worn == Some(slot)).for_each(|i| i.worn = None);
                }
                if let (Some(slot), Some(it)) = (own.or(free), self.item(item)) {
                    it.worn = Some(slot);
                    let text = format!("You equip the {}.", it.name);
                    self.say(text);
                }
            }
            Intent::Unequip { item } => {
                if let Some(it) = self.item(item) {
                    it.worn = None;
                    let text = format!("You take off the {}.", it.name);
                    self.say(text);
                }
            }
            Intent::UseItem { item } if item == BOOK_ITEM => self.events.push(Event::Book(BOOK_FILE.into())),
            Intent::UseItem { item } => {
                if let Some(name) = self.item(item).map(|i| i.name.clone()) {
                    self.say(format!("You use the {name}."));
                }
            }
            Intent::DropItem { item } => {
                if let Some(at) = self.player.items.iter().position(|i| i.id == item) {
                    let it = self.player.items.remove(at);
                    self.say(format!("You drop the {}.", it.name));
                }
            }
            Intent::ReadySpell { spell } => {
                if let Some(s) = self.player.spells.get(spell as usize) {
                    let text = format!("{} is ready.", s.name);
                    self.say(text);
                }
            }
            Intent::Travel { px, py } => {
                self.view.place = Some(Place::Exterior { px, py, region: String::new(), location: String::new() });
            }
            Intent::Activate => {
                self.player.shop = Some(sample_shop(self.shops));
                self.shops += 1;
            }
            Intent::Rest => self.player.prompt = Some(pvp_question()),
            Intent::Transport => self.player.vendor = Some(sample_vendor()),
            Intent::Answer { id, yes } => {
                self.player.prompt = None;
                if id == PVP_ASK {
                    self.say(if yes { "You will take part in PvP." } else { "You stay out of PvP." }.into());
                    self.player.level_up = Some(sample_level_up(self.player.level));
                }
            }
            Intent::Shop(a) => self.shop(a),
            Intent::Trade(a) => self.trade(a),
            Intent::Guild(a) => self.guild(a),
            Intent::Vendor(a) => self.vendor(a),
            Intent::LevelUp(a) => self.level_up(a),
            _ => {} // nothing to strike or cast offline
        }
    }

    fn shop(&mut self, a: ShopAsk) {
        let mode = match a {
            ShopAsk::Exit => {
                self.player.shop = None;
                return;
            }
            ShopAsk::Service | ShopAsk::Sell => TradeKind::Sell,
            ShopAsk::Repair => TradeKind::Repair,
            ShopAsk::Talk => {
                self.player.talk = Some(sample_talk());
                return;
            }
            other => {
                self.say(format!("Offline: {other:?} is the server's."));
                return;
            }
        };
        self.player.trade = Some(sample_trade(mode));
        self.price();
    }

    fn trade(&mut self, a: TradeAsk) {
        let Some(t) = &mut self.player.trade else { return };
        match a {
            TradeAsk::Pick { item, remote: false } => {
                if let Some(at) = self.player.items.iter().position(|i| i.id == item) {
                    t.remote.push(self.player.items.remove(at));
                }
            }
            TradeAsk::Pick { item, remote: true } => {
                if let Some(at) = t.remote.iter().position(|i| i.id == item) {
                    self.player.items.push(t.remote.remove(at));
                }
            }
            TradeAsk::Clear => self.player.items.append(&mut t.remote),
            TradeAsk::Confirm => {
                let (cost, mode) = (t.cost, t.mode);
                self.player.gold += if mode == TradeKind::Buy { -cost } else { cost };
                t.remote.clear();
                self.say(format!("Done: {cost} gold."));
            }
            TradeAsk::Steal => self.say("Offline: nobody to steal from.".into()),
            TradeAsk::Close => {
                // The staged pieces go back to the pack.
                self.player.items.append(&mut t.remote);
                self.player.trade = None;
            }
        }
        self.price();
    }

    fn guild(&mut self, a: GuildAsk) {
        let Some(g) = &mut self.player.guild else { return };
        g.foot = match a {
            GuildAsk::Buy(k) => format!("You bought the {k}."),
            GuildAsk::RenameRank { rank, name } => {
                if let Some(n) = g.rank_names.get_mut(rank) {
                    *n = name.clone();
                }
                format!("The rank is now {name}.")
            }
            other => format!("Offline: {other:?} is the guild service's."),
        };
    }

    fn vendor(&mut self, a: VendorAsk) {
        let Some(v) = &mut self.player.vendor else { return };
        match a {
            VendorAsk::Close => self.player.vendor = None,
            VendorAsk::Collect => {
                self.player.gold += v.takings;
                v.takings = 0;
            }
            VendorAsk::TakeBack { trader, piece } => {
                if let Some(t) = v.traders.get_mut(trader).filter(|t| piece < t.pieces.len()) {
                    t.pieces.remove(piece);
                }
            }
            VendorAsk::Search(q) => {
                let hit = VendorPiece { name: format!("{q} (sample)"), price: 120, at: 0.0, ..VendorPiece::default() };
                v.hits = vec![(hit, "Wayrest".into(), false)];
                v.query = q;
            }
            VendorAsk::Region(d) => v.region = if d < 0 { "Wayrest".into() } else { "Sentinel".into() },
            VendorAsk::Waypoint(i) => {
                v.waypoint = v.hits.get(i).map(|h| h.1.clone());
                v.hits.iter_mut().enumerate().for_each(|(j, h)| h.2 = j == i);
            }
            VendorAsk::ClearWaypoint => {
                v.waypoint = None;
                v.hits.iter_mut().for_each(|h| h.2 = false);
            }
        }
    }

    fn level_up(&mut self, a: LevelAsk) {
        let Some(l) = &mut self.player.level_up else { return };
        match a {
            LevelAsk::Raise(i) if l.pool > 0 => {
                if let Some(r) = l.rows.get_mut(i) {
                    (r.value, r.delta, r.can_lower) = (r.value + 1, r.delta + 1, true);
                    l.pool -= 1;
                }
            }
            LevelAsk::Lower(i) => {
                if let Some(r) = l.rows.get_mut(i).filter(|r| r.delta > 0) {
                    (r.value, r.delta) = (r.value - 1, r.delta - 1);
                    r.can_lower = r.delta > 0;
                    l.pool += 1;
                }
            }
            LevelAsk::Ascend => {
                self.player.level_up = None;
                self.player.level += 1;
                let text = format!("You are now level {}.", self.player.level);
                self.events.push(Event::LevelNotice(vec!["Level up".into(), text]));
            }
            LevelAsk::Raise(_) => {}
        }
    }

    /// The flight over `dt` seconds with the held keys: along the look, pitch and all, as the old free-fly camera.
    fn fly(&mut self, dt: f32) {
        let k = self.keys;
        let p = &mut self.view.pose;
        let s = dt * SPEED * if k.run { 4.0 } else { 1.0 };
        let (sy, cy, sp, cp) = (p.yaw.sin(), p.yaw.cos(), p.pitch.sin(), p.pitch.cos());
        // src/world/mat4.js's handedness law: forward (sin yaw, , cos yaw); screen-right (cos yaw, 0, -sin yaw)
        let f = [sy * cp, sp, cy * cp];
        let r = [cy, 0.0, -sy];
        let axis = |plus: bool, minus: bool| plus as i32 as f32 - minus as i32 as f32;
        let (fw, rt, up) = (axis(k.forward, k.back), axis(k.right, k.left), axis(k.up, k.down));
        for i in 0..3 {
            p.eye[i] += (f[i] * fw + r[i] * rt) * s;
        }
        p.eye[1] += up * s;
    }

    /// Each sample mobile circles its home: walking for half its cycle, then standing, then striking.
    fn walk_mobiles(&mut self) {
        for (i, (m, home)) in self.view.mobiles.iter_mut().zip(&self.homes).enumerate() {
            let t = self.clock + i as f64 * 1.3;
            let into = t % CYCLE;
            let walked = (t / CYCLE).floor() * 2.0 + into.min(2.0);
            let a = walked as f32;
            m.feet = [home[0] + CIRCLE * a.cos(), home[1], home[2] + CIRCLE * a.sin()];
            m.yaw = (-a.sin()).atan2(a.cos());
            m.anim = match into {
                x if x < 2.0 => MobileAnim::Move,
                x if x < 3.0 => MobileAnim::Idle,
                _ => MobileAnim::Attack { roll: 50 },
            };
        }
    }
}

impl WorldSource for OfflineViewer {
    fn tick(&mut self, dt: f64, intents: &[Intent]) {
        for i in intents {
            match i.clone() {
                Intent::Move(k) => self.keys = k,
                Intent::Look { yaw, pitch } => {
                    self.view.pose.yaw = yaw;
                    self.view.pose.pitch = pitch;
                }
                other => self.answer(other),
            }
        }
        self.fly(dt as f32);
        self.clock += dt;
        self.walk_mobiles();
    }

    fn view(&self) -> &WorldView {
        &self.view
    }

    fn player(&self) -> Option<&Player> {
        Some(&self.player)
    }

    fn drain_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn arrived(&mut self, place: &Place, entry: Pose) {
        let pose = self.start.unwrap_or(entry);
        // The mobiles stand round the entry, on its floor, wherever the camera starts.
        let at = entry;
        let walkers = matches!(place, Place::Exterior { .. } | Place::Interior { .. });
        let mut kinds = vec![
            MobileKind::Monster { mobile_type: 0, female: false },  // rat
            MobileKind::Monster { mobile_type: 7, female: false },  // orc
            MobileKind::Monster { mobile_type: 15, female: false }, // skeletal warrior
            MobileKind::Monster { mobile_type: 18, female: false }, // ghost
        ];
        if walkers {
            kinds.push(MobileKind::Person { archive: dfo_mobiles::person_archive("Breton", false, 0) });
        }
        if !self.mobiles {
            kinds.clear();
        }
        let (sy, cy) = (at.yaw.sin(), at.yaw.cos());
        let n = kinds.len() as f32;
        self.homes = (0..kinds.len())
            .map(|i| {
                let side = (i as f32 - (n - 1.0) / 2.0) * APART;
                [at.eye[0] + sy * AHEAD + cy * side, at.eye[1] - EYE_HEIGHT, at.eye[2] + cy * AHEAD - sy * side]
            })
            .collect();
        self.view.mobiles = kinds
            .into_iter()
            .enumerate()
            .map(|(i, kind)| Mobile { id: i as u64 + 1, kind, anim: MobileAnim::Idle, feet: self.homes[i], yaw: 0.0 })
            .collect();
        self.view.place = Some(place.clone());
        self.view.pose = pose;
        let list = match place {
            Place::Exterior { .. } => Playlist::Sunny,
            Place::Interior { .. } => Playlist::Interior,
            Place::Dungeon { .. } | Place::Block { .. } => Playlist::Dungeon,
        };
        self.view.music = list.songs().first().map(|s| s.to_string());
        self.clock = 0.0;
        self.walk_mobiles();
        let name = match place {
            // A place named by its pixel alone (`--dungeon px,py,kind`) is called by its pixel.
            Place::Exterior { px, py, location, .. } | Place::Dungeon { px, py, location, .. }
                if location.is_empty() =>
            {
                format!("({px}, {py})")
            }
            Place::Exterior { location, .. } | Place::Dungeon { location, .. } => location.clone(),
            Place::Block { name } | Place::Interior { block: name, .. } => name.clone(),
        };
        self.events.push(Event::Notice(format!("Offline viewer: {name}.")));
        self.events.push(Event::Herald(vec!["New quest".into(), "Rats in Privateer's Hold".into()]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dungeon() -> Place {
        Place::Dungeon { px: 0, py: 0, kind: 0, region: "Daggerfall".into(), location: "Privateer's Hold".into() }
    }

    fn arrived() -> OfflineViewer {
        let mut v = OfflineViewer::new(Some(dungeon()), None);
        v.arrived(&dungeon(), Pose { eye: [10.0, 1.7, 20.0], yaw: 0.0, pitch: 0.0 });
        v
    }

    #[test]
    fn it_starts_at_the_entry_with_mobiles_on_the_floor_ahead() {
        let mut v = arrived();
        assert_eq!(v.view().pose.eye, [10.0, 1.7, 20.0]);
        let mobiles = &v.view().mobiles;
        assert!(mobiles.len() >= 3);
        assert!(mobiles.iter().all(|m| m.feet[1] == 0.0 && m.feet[2] > 20.0), "{mobiles:?}");
        assert!(mobiles.iter().all(|m| !matches!(m.kind, MobileKind::Person { .. })), "no walkers in a dungeon");
        // Neighbours' circles keep a sprite's width (about 1.4 m) between them, so none overlap.
        for w in v.homes.windows(2) {
            let d = ((w[0][0] - w[1][0]).powi(2) + (w[0][2] - w[1][2]).powi(2)).sqrt();
            assert!(d - 2.0 * CIRCLE > 1.39, "homes {d} m apart");
        }
        assert!(matches!(v.drain_events()[..], [Event::Notice(_), Event::Herald(_)]));
        assert!(v.drain_events().is_empty());
        assert_eq!(v.view().music.as_deref(), Some("DUNGEON.HMI"));
    }

    #[test]
    fn a_start_from_the_command_line_wins_over_the_entry() {
        let start = Pose { eye: [1.0, 2.0, 3.0], yaw: 0.5, pitch: 0.0 };
        let mut v = OfflineViewer::new(Some(dungeon()), Some(start));
        v.arrived(&dungeon(), Pose::default());
        assert_eq!(v.view().pose, start);
        // The mobiles still stand round the entry, on its floor.
        assert!(v.view().mobiles.iter().all(|m| m.feet[1] == -EYE_HEIGHT), "{:?}", v.view().mobiles);
    }

    #[test]
    fn w_flies_forward_and_d_to_the_right() {
        let mut v = arrived();
        let fwd = Intent::Move(MoveKeys { forward: true, ..MoveKeys::default() });
        v.tick(1.0, std::slice::from_ref(&fwd));
        assert!((v.view().pose.eye[2] - (20.0 + SPEED)).abs() < 1e-4);
        // The keys hold between ticks only as the intents say: an empty tick keeps the last keys.
        v.tick(1.0, &[]);
        assert!((v.view().pose.eye[2] - (20.0 + 2.0 * SPEED)).abs() < 1e-4);
        let right = Intent::Move(MoveKeys { right: true, run: true, ..MoveKeys::default() });
        v.tick(0.5, &[right]);
        assert!((v.view().pose.eye[0] - (10.0 + 2.0 * SPEED)).abs() < 1e-4, "world +x is the screen's right at yaw 0");
        // A look turns the flight: a quarter turn right, forward is +x.
        v.tick(1.0, &[Intent::Look { yaw: std::f32::consts::FRAC_PI_2, pitch: 0.0 }, fwd]);
        assert!((v.view().pose.eye[0] - (10.0 + 3.0 * SPEED)).abs() < 1e-3);
        assert_eq!(v.view().pose.yaw, std::f32::consts::FRAC_PI_2);
    }

    #[test]
    fn the_sample_mobiles_walk_stand_and_strike_in_turn() {
        let mut v = arrived();
        let at0 = v.view().mobiles[0].feet;
        v.tick(0.5, &[]);
        assert_eq!(v.view().mobiles[0].anim, MobileAnim::Move);
        assert_ne!(v.view().mobiles[0].feet, at0);
        v.tick(2.0, &[]);
        assert_eq!(v.view().mobiles[0].anim, MobileAnim::Idle);
        v.tick(1.0, &[]);
        assert!(matches!(v.view().mobiles[0].anim, MobileAnim::Attack { .. }));
    }

    #[test]
    fn a_room_has_a_walker_and_its_own_music() {
        let place = Place::Interior { block: "TVRNAS03.RMB".into(), record: 0 };
        let mut v = OfflineViewer::new(Some(place.clone()), None);
        v.arrived(&place, Pose::default());
        assert!(v.view().mobiles.iter().any(|m| matches!(m.kind, MobileKind::Person { .. })));
        assert_eq!(v.view().music.as_deref(), Playlist::Interior.songs().first().copied());
    }

    #[test]
    fn the_screens_requests_are_answered() {
        let mut v = arrived();
        v.drain_events();
        v.tick(0.05, &[Intent::Interact]);
        assert_eq!(v.player().unwrap().talk, Some(sample_talk()));
        v.tick(0.05, &[Intent::TalkPick(1)]);
        assert_eq!(v.player().unwrap().talk.as_ref().unwrap().lines, [REPLIES[1]]);
        v.tick(0.05, &[Intent::Goodbye, Intent::UseItem { item: BOOK_ITEM }, Intent::DropItem { item: 2 }]);
        assert!(v.player().unwrap().talk.is_none());
        let events = v.drain_events();
        assert_eq!(events[0], Event::Book(BOOK_FILE.into()));
        assert!(v.player().unwrap().items.iter().all(|i| i.id != 2), "dropped");
        v.tick(0.05, &[Intent::Equip { item: 1 }]);
        let sword = v.player().unwrap().items.iter().find(|i| i.id == 1).unwrap().clone();
        assert!(sword.worn.is_some() && sword.worn != Some(4), "a free slot, not the ring's");
        v.tick(0.05, &[Intent::Travel { px: 200, py: 150 }]);
        assert_eq!(v.view().place.as_ref().and_then(Place::pixel), Some((200, 150)));
    }

    #[test]
    fn an_exterior_has_a_walker() {
        let place = Place::Exterior { px: 0, py: 0, region: "Daggerfall".into(), location: "Daggerfall".into() };
        let mut v = OfflineViewer::new(Some(place.clone()), None);
        v.arrived(&place, Pose::default());
        assert!(v.view().mobiles.iter().any(|m| matches!(m.kind, MobileKind::Person { .. })));
    }
}
