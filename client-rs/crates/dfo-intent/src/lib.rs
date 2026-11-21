//! The seam between the window and the world. The window shows what a [`WorldSource`] hands it (where the player is,
//! the mobiles round them, the HUD's values) and hands back [`Intent`]s: requests only, never amounts, damage, prices
//! or outcomes. The network thread (dfo-net) fills a source from the relay's and the game server's frames; dfo-app's
//! offline viewer fills one with no server at all.
//!
//! Plain data only: no render, scene or ARENA2 types. The window turns a [`Place`] into geometry itself.

use serde::{Deserialize, Serialize};

/// Where the player is: the window loads this place's geometry when it changes.
///
/// A place of the world (`Exterior`, `Dungeon`) is keyed by its map pixel `(px, py)`, as src/world/worldWide/worldPlaces.js keys its
/// places ([`world_pixel_key`]): the Bay's own coordinates, negative west and north of the Bay, anywhere in Tamriel.
/// `region` and `location` are its names, for display.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// Outside the place on map pixel (px, py): its ground and its town blocks.
    Exterior { px: i32, py: i32, region: String, location: String },
    /// Inside the dungeon of the place on map pixel (px, py). `kind` is the place's MAPS location type (WorldPlace
    /// `type`): past the Bay it picks the lair's template; on the Bay the game's own row is read instead.
    Dungeon { px: i32, py: i32, kind: u8, region: String, location: String },
    /// Inside a building: the RMB block that holds it and the building's record in that block.
    Interior { block: String, record: u32 },
    /// One BLOCKS.BSA block on its own (a viewer's place; a server never sends it).
    Block { name: String },
}

impl Place {
    /// The world pixel a place of the world stands on, when it is a whole pixel of the world's grid.
    pub fn pixel(&self) -> Option<(i32, i32)> {
        match *self {
            Place::Exterior { px, py, .. } | Place::Dungeon { px, py, .. } => {
                (world_pixel_ok(px) && world_pixel_ok(py)).then_some((px, py))
            }
            Place::Interior { .. } | Place::Block { .. } => None,
        }
    }
}

/// A map pixel the wire carries lies within this of the Bay's corner, either way, on both axes (src/net/wire.js
/// WORLD_PIXEL_BOUND, src/world/worldWide/worldGrid.js WORLD_PIXEL_SPAN).
pub const WORLD_PIXEL_SPAN: i32 = 8192;

/// src/net/wire.js worldPixelOk: one axis of a map pixel of the world.
pub fn world_pixel_ok(v: i32) -> bool {
    v.abs() < WORLD_PIXEL_SPAN
}

/// src/world/worldWide/worldGrid.js worldPixelKey: one whole number for every pixel of the world's grid, unlike MapsFile's
/// `y * 1000 + x`, which only the Bay's own pixels keep apart.
pub fn world_pixel_key(px: i32, py: i32) -> u32 {
    debug_assert!(world_pixel_ok(px) && world_pixel_ok(py), "({px}, {py}) is off the world's grid");
    let side = 2 * WORLD_PIXEL_SPAN;
    ((py + WORLD_PIXEL_SPAN) * side + (px + WORLD_PIXEL_SPAN)) as u32
}

/// The player's eye: metres in the scene's frame, yaw and pitch in radians (yaw 0 looks along +z, north).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pose {
    pub eye: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

/// Which picture a mobile wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MobileKind {
    /// A monster or class foe by its MobileTypes id.
    Monster { mobile_type: u16, female: bool },
    /// A townsperson by its walker archive.
    Person { archive: u16 },
}

/// What the server says a mobile is doing. A change of animation starts it; the same value again continues it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MobileAnim {
    #[default]
    Idle,
    Move,
    /// A melee blow; `roll` (1..100) is the server's pick of the attack sequence.
    Attack {
        roll: i32,
    },
    Ranged,
    Cast,
    Hurt,
}

/// One mobile as the window draws it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mobile {
    pub id: u64,
    pub kind: MobileKind,
    pub anim: MobileAnim,
    /// Where its feet stand, metres.
    pub feet: [f32; 3],
    /// Its facing, radians, the same law as [`Pose::yaw`].
    pub yaw: f32,
}

/// The HUD's values: `(current, max)` each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hud {
    pub health: (f32, f32),
    pub fatigue: (f32, f32),
    pub magicka: (f32, f32),
}

/// The world as it stands now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldView {
    /// None before the world has said where the player is.
    pub place: Option<Place>,
    pub pose: Pose,
    pub mobiles: Vec<Mobile>,
    pub hud: Hud,
    /// The MIDI.BSA song that should sound, if any.
    pub music: Option<String>,
    /// The world's clock: the minute of the day, 0..1440 (the sky follows it).
    pub minute: u16,
    /// The range, metres, of the light in the player's hand (a lit torch's or lantern's), 0 for none.
    #[serde(default)]
    pub torch: f32,
    /// The weather here, by the JS's weather word (`sunny`, `rain`, `snow` ...); empty is fair weather.
    #[serde(default)]
    pub weather: String,
    /// The calendar's season, as the sky reads it: 0 fall, 1 spring, 2 summer, 3 winter.
    #[serde(default)]
    pub season: u8,
    /// The climate's winter here (the sun's winter scale, bare trees); None reads it off `season`.
    #[serde(default)]
    pub winter: Option<bool>,
    /// The climate index at the player's pixel (223..232, MAPS' climate), if known: the sky base, the creatures'
    /// palette, the leaves and the snow read it.
    #[serde(default)]
    pub climate: Option<u16>,
    /// The sky's WeatherStyle as the weather's sky roll left it (0 normal, 4/5 rain, 6/7 snow); None reads it off
    /// the weather word.
    #[serde(default)]
    pub weather_style: Option<u8>,
    /// The travel view (the overworld map): no snow lies and no creatures stand.
    #[serde(default)]
    pub overworld: bool,
    /// The player's transport mode as this client set it (src/player/mountRig.js onMode, the transport window's
    /// `Mode`): `Horse`, `Cart`, `Ship`, `Dragon`; empty or `Foot` on foot.
    #[serde(default)]
    pub transport: String,
}

/// Something that happened once, for the window to play or show.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// A DAGGER.SND sound by id, at a place in the world or in the player's head.
    Sound { id: u32, at: Option<[f32; 3]> },
    /// A line for the HUD's message stack.
    Notice(String),
    /// The player opened a classic book: its file in ARENA2's BOOKS folder (`BOK00000.TXT`). The window reads it.
    Book(String),
    /// The herald's news card under the quest tracker (a quest taken, done or failed), one line a row.
    Herald(Vec<String>),
    /// A level or skill notice (a level reached, a skill raised), one line a row.
    LevelNotice(Vec<String>),
    /// Things the player picked up (a loot pile's take, a gathering haul): the pickup feed's cards.
    Pickup(Vec<Pickup>),
    /// A new piece the player holds, for the loot banner (src/ui/hud/hud.js drawLootBanners' arrivals).
    Loot(Vec<LootArrival>),
    /// An honour won (`announceHonour`): an aura when `aura`, else a title, by its key.
    Honour { aura: bool, key: String },
    /// A line said aloud near the player (a chat line on a spoken tab): the name layer's bubble over the speaker.
    Said { id: String, text: String },
}

/// One card of the pickup feed: an item's name, rarity key (`common`..`legendary`) and count, or gold.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pickup {
    pub name: String,
    pub rarity: Option<String>,
    pub count: u32,
    pub gold: bool,
}

/// One loot banner's arrival: the item's key, rarity key, long name, kicker (the tier label), sub line (the
/// template's name) and count.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LootArrival {
    pub key: String,
    pub tier: String,
    pub name: String,
    pub kicker: String,
    pub sub: String,
    pub count: u32,
}

/// A worn piece as the paper doll draws it: its item template's picture fields and the item's own. The server
/// resolves the template (and a look's drawn piece); the window only picks the record from these.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Look {
    /// 0 men's clothing, 1 women's clothing, 2 armour, 3 weapons, 4 jewellery; anything else wears no layer.
    pub group: u8,
    pub template: i32,
    /// The template's playerTextureArchive, playerTextureRecord, variants and drawOrderOrEffect.
    pub archive: i32,
    pub record: i32,
    pub variants: i32,
    pub draw_order: i32,
    /// The native material (0x0000 leather, 0x0100 chain, 0x0200.. plate) for armour, 0..9 for weapons.
    pub material: i32,
    pub variant: i32,
    /// A clothing piece's dye; None for the default blue.
    pub dye: Option<u8>,
    /// The EquipSlot it is worn in.
    pub slot: i32,
    /// An Either-hand weapon (worn right it takes the next record).
    pub either_hand: bool,
    /// An artifact's own record.
    pub artifact_record: Option<i32>,
    /// Hand wraps: worn on the fists, no layer of their own.
    pub hand_wraps: bool,
}

/// One thing in the player's pack, as the inventory shows it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// The id an item intent names.
    pub id: u64,
    pub name: String,
    /// The inventory tab that lists it: 0 weapons and armour, 1 magic items, 2 clothing, 3 ingredients.
    pub tab: u8,
    /// Its picture: TEXTURE.`archive`, `record`.
    pub icon: (u16, u16),
    pub stack: u32,
    /// The whole stack's weight, kg.
    pub weight: f32,
    /// The EquipSlot it is worn in (0..12 the accessory buttons; a body piece its [`Look::slot`]); None in the pack.
    pub worn: Option<u8>,
    /// How the paper doll draws it while worn; None for a piece with no layer (a ring, a potion).
    #[serde(default)]
    pub look: Option<Look>,
    /// The item's own dye (`item.dye`, a DyeColors value), drawn on its icon when it has no look to carry it.
    #[serde(default)]
    pub dye: Option<u8>,
    /// The enhanced pack's page (src/ui/packPages.js `pageOf`, an index into PACK_PAGES: weapons .. misc); None: the
    /// window derives it from `tab` and the look.
    #[serde(default)]
    pub page: Option<u8>,
    /// `(currentCondition, maxCondition)`, for the condition word and the wear bar; None for a piece that shows
    /// neither.
    #[serde(default)]
    pub condition: Option<(i32, i32)>,
    /// A ware's price as the trader states it (the server prices; the window only shows it).
    #[serde(default)]
    pub price: Option<i64>,
    /// useMagicItemWindow.js usableMagicItems: an enchanted piece with a CastWhenUsed power, or a potion.
    #[serde(default)]
    pub usable: bool,
    /// src/systems/loot/lootRarity.js `rarityOf`'s tier id ("common" .. "gilded"); empty when the world has not said.
    #[serde(default)]
    pub rarity: String,
    /// src/systems/materialsBag.js `isMaterialItem`: the Materials Bag takes this piece.
    #[serde(default)]
    pub material_item: bool,
}

/// One skill row of the character sheet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub value: i32,
    /// The sheet's page: 1 primary, 2 major, 3 minor, 4 miscellaneous.
    pub page: u8,
    /// The skill is one of the character's mastered skills (masterSkills.js isMasteredSkill).
    #[serde(default)]
    pub mastered: bool,
}

/// One spell in the player's spellbook.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spell {
    pub name: String,
    /// The spell point cost the book shows.
    pub cost: i32,
    /// Up to three effects, each as (group, subgroup) labels.
    pub effects: Vec<(String, String)>,
    /// The spell's icon on ICON00I0, its target (0 caster .. 4 area at range) and its element (0 fire .. 4 magic),
    /// as the book's icons show them.
    #[serde(default)]
    pub icon: u16,
    #[serde(default)]
    pub target: u8,
    #[serde(default)]
    pub element: u8,
}

/// An open conversation: the NPC's lines and the player's keyed answers (none: a message any key closes).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Talk {
    pub lines: Vec<String>,
    pub options: Vec<String>,
    // pkg-winrows-talk: the Living World resident spoken to (legacyHost.js topicRows' `res`, as JSON text), and the topic keys of
    // the options' last rows, in order (the legacy Topic press each row sends).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resident: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub topics: Vec<String>,
}

/// What the player's screens show: the character sheet, the pack, the journal, the spells and an open talk.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub race: String,
    pub class: String,
    pub level: i32,
    pub gold: i64,
    /// `(live, permanent)` per stat, Strength to Luck.
    pub stats: [(i32, i32); 8],
    /// The carried weight and the most the player can carry, kg.
    pub encumbrance: (i32, i32),
    pub skills: Vec<Skill>,
    /// The skill pages' Master Skills row (charsheet.js SOFTCAP3/4), pages 1..4 in order: the row's words and the rows
    /// its OK box says when M is pressed. Empty where the world does not say.
    #[serde(default)]
    pub master_rows: Vec<(String, Vec<String>)>,
    /// The career pages' skills that can be mastered now (masteryCandidates), pages 1..3: each skill's index and the
    /// rows its Yes/No box asks with (masteryChoiceRows).
    #[serde(default)]
    pub master_picks: Vec<Vec<(u32, Vec<String>)>>,
    pub items: Vec<Item>,
    /// The active quests' journal entries, each a list of lines.
    pub quests: Vec<Vec<String>>,
    /// The notebook's entries.
    pub notes: Vec<Vec<String>>,
    /// The finished quests' entries (the notebook's `finishedQuestEntries`).
    #[serde(default)]
    pub finished: Vec<Vec<String>>,
    pub spells: Vec<Spell>,
    /// The conversation the server has open, if any.
    pub talk: Option<Talk>,
    /// The body the paper doll wears: a female body set, and the face (0..9) on the race's FACE CIF.
    #[serde(default)]
    pub female: bool,
    #[serde(default)]
    pub face: u8,
    /// The shopkeeper or guild hall popup the server has open.
    #[serde(default)]
    pub shop: Option<Shop>,
    /// The trade window the server has open: buying, selling, repairing or identifying.
    #[serde(default)]
    pub trade: Option<Trade>,
    /// The player's own guild, as its window shows it; None for a player in no guild.
    #[serde(default)]
    pub guild: Option<Guild>,
    /// The notice board's traders page, while the player stands at a board.
    #[serde(default)]
    pub vendor: Option<Vendor>,
    /// vendorPage.js `vendorPageShown`: a realm character with the market open (vendorHost.js `vendorMarketOpen`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vendor_shown: bool,
    /// The level-up rollout, while one is open.
    #[serde(default)]
    pub level_up: Option<LevelUp>,
    /// The character's back story (the save's `backStory`), as the history window pages it.
    #[serde(default)]
    pub history: Vec<String>,
    /// The quest the HUD's tracker card shows.
    #[serde(default)]
    pub tracker: Option<Tracker>,
    /// A question the server asks (a hall's offer, the level-30 PvP question); answered by [`Intent::Answer`].
    #[serde(default)]
    pub prompt: Option<Prompt>,
    /// The DFO window the world has opened at a door the player used (a notice board, the broker, a bounty board, the
    /// wardrobe counter, a yard...), by the name `--screen` takes (`notice`, `broker`, `bounty` ...). The window's
    /// rows are the screens' feed; this only says it is open. None offline.
    #[serde(default)]
    pub door: Option<String>,
    /// The days a court sentenced the player to, while the prison door stands (prisonScreen.js `daysInPrison`).
    #[serde(default)]
    pub prison_days: Option<i64>,
    /// The rows the client itself read for the door's window (a Hall of Records' page); the prompt's rows otherwise.
    #[serde(default)]
    pub door_rows: Vec<String>,
    /// The circles the travel map draws: each held bounty's and each revenant lair heard of (src/ui/bounty/bountyMapMark.js).
    #[serde(default)]
    pub map_marks: Vec<MapMark>,
    /// The paper doll's seven armour numbers (head, right arm, left arm, chest, hands, legs, feet), as the classic
    /// window labels them, and the overall figure the Enhanced doll's plate shows; None where the world sends none.
    #[serde(default)]
    pub armour: Option<[i32; 7]>,
    #[serde(default)]
    pub armour_figure: Option<f32>,
    /// A container the player opened (a body, a chest, a pile): its loot window.
    #[serde(default)]
    pub loot: Option<Loot>,
    /// The wagon's pieces while the inventory shows the wagon (nativeInventory.js usingWagon), None while it does not.
    #[serde(default)]
    pub wagon: Option<Vec<Item>>,
    /// The ship the player owns (`ownedShip`) and one a quest lends (`lentShip`), by the bank's ship numbers; None for
    /// none (src/systems/banking.js SHIP_NONE).
    #[serde(default)]
    pub owned_ship: Option<f64>,
    #[serde(default)]
    pub lent_ship: Option<f64>,
    /// The places the character has discovered, by their discovery keys (src/systems/discovery.js `discoveryKeyOf`:
    /// a Bay place's map id's low 20 bits); None where the world keeps no set (every place shows).
    #[serde(default)]
    pub discovered: Option<Vec<u32>>,
}

/// An open container's side of the pack: its window title and what it holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Loot {
    pub title: String,
    pub items: Vec<Item>,
}

/// A circle on the travel map at a world pixel (`cx`, `cy`, its centre; `r` its radius in map pixels).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MapMark {
    pub kind: MapMarkKind,
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub label: String,
}

/// Whose circle a [`MapMark`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapMarkKind {
    #[default]
    Bounty,
    Revenant,
}

/// A request from one of the DFO windows beyond the classic ones: the window (its `--screen` name), the verb (the
/// press's request, as the window's crate names it) and the press's arguments (ids, rows, keys, counts the player
/// chose). Never a price or an outcome: the server looks those up.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UiAsk {
    pub screen: String,
    pub verb: String,
    pub args: Vec<String>,
}

/// A question from the server: its rows, and Yes/No answers or a single press.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Prompt {
    pub id: u32,
    pub rows: Vec<String>,
    pub yes_no: bool,
    /// A list to pick one from (ServiceFlowWindow's `picker`), answered as `Ui { screen: "prompt", verb: "pick",
    /// args: [id, index] }`; empty for none.
    #[serde(default)]
    pub pick: Vec<String>,
    /// A digits field's label and its first value (the `field` box), answered as `Ui { screen: "prompt", verb:
    /// "input", args: [id, text] }`.
    #[serde(default)]
    pub field: Option<(String, String)>,
}

/// Which shop popup is open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ShopKind {
    /// A shopkeeper (GNRC01I0): Talk, the shop's service (its label: Sell, Buy, Identify ...) and Exit.
    Merchant { service: String },
    /// A smith (REPR01I0): Repair, Talk, Sell and Exit.
    Repair,
    /// A guild hall (GILD00I0, GILD01I0 for a member): Join, Talk, the hall's service and its extra rows.
    Hall { member: bool, service: String, key: Option<char>, reforge: bool, lift: bool, heal_curse: bool },
}

/// A shop popup and the extra rows under its panel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shop {
    pub kind: ShopKind,
    pub portal: Option<String>,
    pub wardrobe: Option<String>,
}

/// The trade window's mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeKind {
    #[default]
    Buy,
    Sell,
    SellMagic,
    Repair,
    Identify,
}

/// An open trade. The server prices it: `cost` is the staged basket's price, `offer` the words the confirm box
/// asks with.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trade {
    pub mode: TradeKind,
    /// The right-hand list: the shop's wares when buying, otherwise the staged basket.
    pub remote: Vec<Item>,
    /// A repair row's label (its time and price) by its index in `remote`.
    pub repair: Vec<String>,
    pub cost: i64,
    pub offer: Vec<String>,
    /// The trader's own name for the window's title (`shopName`); None says "Shop".
    #[serde(default)]
    pub title: Option<String>,
}

/// A ware of the guild shop.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GuildWare {
    pub key: String,
    pub name: String,
    pub for_hall: bool,
    pub state: String,
    pub price: String,
    pub held: bool,
    /// Why the player may not buy it.
    pub why: Option<String>,
}

/// The player's guild as its window shows it. Every word and right is the guild service's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Guild {
    pub name: String,
    /// The guild's tag (the view's `tag`), as heraldry lookups key a guild.
    #[serde(default)]
    pub tag: String,
    /// The approved logo's id (the view's `logo`), its picture served at `/v1/guilds/logo/:id`.
    #[serde(default)]
    pub logo: Option<String>,
    /// The shop, or why it could not be read.
    pub shop_error: Option<String>,
    pub shop_open: bool,
    pub marks: i64,
    pub guild_marks: i64,
    pub wares: Vec<GuildWare>,
    pub rank_names: Vec<String>,
    pub rank_counts: Vec<usize>,
    pub master: bool,
    /// Each power: its key, its words, and whether each rank holds it.
    pub powers: Vec<(String, String, Vec<bool>)>,
    pub can_add_rank: bool,
    pub can_remove_rank: bool,
    pub requests: Vec<String>,
    pub can_answer: bool,
    pub logo_state: String,
    pub logo_send: bool,
    pub logo_withdraw: bool,
    pub logo_take_down: bool,
    /// The line under the window: the last act's answer.
    pub foot: String,
    /// The guild's arms as the guild service holds them (src/net/heraldryLaw.js `heraldryOf` checks them); None: none drawn
    /// yet.
    #[serde(default)]
    pub arms: Option<GuildArms>,
}

/// A guild's arms, unchecked: the field, the border and the device (colour and device keys), and the division, its
/// second colour and the device's own colour where the arms have them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GuildArms {
    pub field: String,
    pub border: String,
    pub device: String,
    #[serde(default)]
    pub division: Option<String>,
    #[serde(default)]
    pub field2: Option<String>,
    #[serde(default)]
    pub charge: Option<String>,
}

/// One piece on a trader, or one sold: its name, its price and its time (server seconds: when it lapses, or when
/// it sold).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VendorPiece {
    pub name: String,
    pub price: i64,
    pub at: f64,
    /// The market's listing id (a piece on a trader's), for its Take back; empty for a sale or a hit.
    #[serde(default)]
    pub id: String,
}

/// One of the player's traders.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trader {
    pub town: String,
    pub pieces: Vec<VendorPiece>,
}

/// The notice board's traders page: the player's traders, what sold, and the search.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vendor {
    /// The server's clock, seconds, for the pieces' times.
    pub now: f64,
    pub traders: Vec<Trader>,
    pub error: Option<String>,
    pub sold: Vec<VendorPiece>,
    pub takings: i64,
    pub query: String,
    pub region: String,
    /// The search's hits (name, where, price) and whether each is the waypoint.
    pub hits: Vec<(VendorPiece, String, bool)>,
    pub waypoint: Option<String>,
}

/// One attribute row of the level-up rollout.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LevelRow {
    pub label: String,
    pub value: i32,
    pub live: i32,
    pub delta: i32,
    pub can_raise: bool,
    pub can_lower: bool,
    pub capped: bool,
}

/// The level-up rollout: the server's character rules fill it, and answer each raise and lower.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LevelUp {
    pub crown: String,
    pub rows: Vec<LevelRow>,
    pub pool: i32,
    pub all_maxed: bool,
    pub vitals: Vec<(String, String)>,
    pub ribbon: Vec<String>,
    /// levelProgress: the bar's label, its points now and at the next level, and whether the cap is reached.
    #[serde(default)]
    pub progress: Option<(String, f64, f64, bool)>,
    /// riseRibbon's facts beside each `ribbon` name: the shown value, whether it just rose, its career group.
    #[serde(default)]
    pub ribbon_facts: Vec<(i32, bool, String)>,
}

/// The quest the tracker card shows, worded by the quest lens.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tracker {
    pub title: String,
    pub main: bool,
    pub pinned: bool,
    pub opening: String,
    pub place: String,
    pub note: String,
    pub time: String,
    pub urgent: bool,
}

/// A shop popup's press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShopAsk {
    Talk,
    Service,
    Repair,
    Sell,
    Portal,
    Wardrobe,
    Join,
    Reforge,
    Lift,
    HealCurse,
    Exit,
}

/// A trade window's press. `Pick` names an item of the pack (`remote` false) or of the right-hand list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeAsk {
    Pick {
        item: u64,
        remote: bool,
    },
    /// Yes on the confirm box: buy, sell, repair or identify the basket.
    Confirm,
    Clear,
    Steal,
    Close,
}

/// A guild window's request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GuildAsk {
    Buy(String),
    ReadShop,
    RenameRank { rank: usize, name: String },
    AddRank,
    RemoveRank,
    TogglePower { power: String, rank: usize },
    Answer { index: usize, accept: bool },
    PickLogo,
    WithdrawLogo,
    TakeDownLogo,
}

/// The traders page's request. `TakeBack` names a piece by its trader's and its own index.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum VendorAsk {
    TakeBack {
        trader: usize,
        piece: usize,
    },
    Collect,
    Search(String),
    /// The previous (-1) or next (1) region to search.
    Region(i32),
    Waypoint(usize),
    ClearWaypoint,
    Close,
}

/// The rollout's request: a point on or off an attribute row, or done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LevelAsk {
    Raise(usize),
    Lower(usize),
    Ascend,
}

/// The movement keys held during a tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveKeys {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub run: bool,
    /// The motor's sneak bit: Sneak held, or walk mode latched (`held(keys, 'Sneak') || walkModeOn()`).
    #[serde(default)]
    pub sneak: bool,
}

/// One request from the player, named after the JS's input actions (src/systems/inputActions.js).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Intent {
    /// The keys held this tick (MoveForwards, MoveBackwards, MoveLeft, MoveRight, FloatUp, FloatDown, Run, Sneak).
    Move(MoveKeys),
    /// Where the player looks now, radians.
    Look {
        yaw: f32,
        pitch: f32,
    },
    Jump,
    Crouch,
    /// ActivateCenterObject: use what is under the crosshair.
    Activate,
    Interact,
    /// SwingWeapon.
    Attack,
    ReadyWeapon,
    SwitchHand,
    CastSpell,
    RecastSpell,
    AbortSpell,
    UseMagicItem,
    Rest,
    Transport,
    /// A hotbar slot (QuickUse1, QuickUse2, QuickSpell, QuickOffHand, Hotbar5..Hotbar10). The server validates
    /// 1..10: the client sends what the key names.
    Hotbar(u8),
    /// The inventory's requests, by [`Item::id`]: wear it, take it off, use it, drop it.
    Equip {
        item: u64,
    },
    Unequip {
        item: u64,
    },
    UseItem {
        item: u64,
    },
    DropItem {
        item: u64,
    },
    /// The travel map's request to travel to the place on map pixel (px, py) ([`world_pixel_key`]'s pixels).
    Travel {
        px: i32,
        py: i32,
    },
    /// The spellbook's request to ready the player's spell by its index in [`Player::spells`].
    ReadySpell {
        spell: u32,
    },
    /// The open talk's answer, by its index in [`Talk::options`].
    TalkPick(u8),
    /// The open talk was closed.
    Goodbye,
    Shop(ShopAsk),
    Trade(TradeAsk),
    Guild(GuildAsk),
    Vendor(VendorAsk),
    LevelUp(LevelAsk),
    /// The answer to [`Player::prompt`] `id`: Yes (or the press of a single-button prompt) or No.
    Answer {
        id: u32,
        yes: bool,
    },
    /// A DFO window's request ([`UiAsk`]).
    Ui(UiAsk),
}

/// What the window draws from. Never blocks.
pub trait WorldSource {
    /// The intents gathered over one tick of `dt` seconds, oldest first.
    fn tick(&mut self, dt: f64, intents: &[Intent]);
    /// The world now.
    fn view(&self) -> &WorldView;
    /// What happened since the last call.
    fn drain_events(&mut self) -> Vec<Event> {
        Vec::new()
    }
    /// The window has loaded `place`; `entry` is where its data puts a player who walks in (a dungeon's start
    /// marker, a town's spawn). A server-fed source keeps its own pose and ignores it.
    fn arrived(&mut self, _place: &Place, _entry: Pose) {}
    /// What the player's screens show; None before the world has said.
    fn player(&self) -> Option<&Player> {
        None
    }
    /// The world frame's online rows at `now_ms` (the wall clock) for a source that hears the relay, in that source's
    /// own rows type for the app to downcast (dfo-net's `scene_feed::SceneRows`); None for a source that hears none.
    fn scene_rows(&mut self, _now_ms: f64) -> Option<Box<dyn std::any::Any>> {
        None
    }
    /// The game server's word since the last call, drained once, past the room guard (a welcome or a frame of an old
    /// room's session is dropped): dfo-net's `gs_feed::GsRows`, its events in order for `gs_hosts::GsHosts::route`, and
    /// `GsRows::frames(host)` for a host that only shows them. None for a source that hears no game server.
    fn gs_rows(&mut self) -> Option<Box<dyn std::any::Any>> {
        None
    }

    /// The approved POIs the world's POI host stands (src/scenes/poiHost.js over src/poi/poiFeed.js), in that source's
    /// own rows type for the app to downcast (dfo-net's `poi_feed::PoiRows`); None for a source that hears no feed.
    fn poi_rows(&self) -> Option<Box<dyn std::any::Any>> {
        None
    }

    /// The gathering host's ground at `now_ms` (the shared clock's wall time): the profession book's word and each stood
    /// pixel's and the dungeon's nodes of the day, in the source's own rows type for the app to downcast (dfo-net's
    /// `prof_ground::GatherGround`); None for a source with no profession book.
    fn gather_ground(&mut self, _now_ms: f64) -> Option<Box<dyn std::any::Any>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_and_intents_cross_a_wire_unchanged() {
        let view = WorldView {
            place: Some(Place::Dungeon {
                px: -300,
                py: 120,
                kind: 7,
                region: "Skyrim".into(),
                location: "A lair".into(),
            }),
            pose: Pose { eye: [1.0, 2.0, 3.0], yaw: 0.5, pitch: -0.1 },
            mobiles: vec![Mobile {
                id: 7,
                kind: MobileKind::Monster { mobile_type: 15, female: false },
                anim: MobileAnim::Attack { roll: 42 },
                feet: [4.0, 0.0, 5.0],
                yaw: 3.0,
            }],
            hud: Hud { health: (5.0, 10.0), ..Hud::default() },
            music: Some("DUNGEON.HMI".into()),
            minute: 720,
            torch: 14.0,
            weather: "rain".into(),
            season: 3,
            winter: Some(false),
            climate: Some(231),
            weather_style: Some(5),
            overworld: false,
            transport: "Horse".into(),
        };
        let back: WorldView = serde_json::from_str(&serde_json::to_string(&view).unwrap()).unwrap();
        assert_eq!(back, view);
        let intents = vec![
            Intent::Move(MoveKeys { forward: true, ..MoveKeys::default() }),
            Intent::Hotbar(3),
            Intent::Equip { item: 9 },
            Intent::Travel { px: -300, py: 120 },
            Intent::ReadySpell { spell: 2 },
            Intent::TalkPick(1),
            Intent::Trade(TradeAsk::Pick { item: 3, remote: true }),
            Intent::Guild(GuildAsk::RenameRank { rank: 2, name: "Warden".into() }),
            Intent::Vendor(VendorAsk::Search("silver".into())),
            Intent::LevelUp(LevelAsk::Raise(4)),
            Intent::Answer { id: 9, yes: false },
        ];
        let back: Vec<Intent> = serde_json::from_str(&serde_json::to_string(&intents).unwrap()).unwrap();
        assert_eq!(back, intents);
        let player = Player {
            name: "Mara".into(),
            stats: [(50, 55); 8],
            items: vec![Item { id: 4, name: "Dagger".into(), worn: Some(2), ..Item::default() }],
            spells: vec![Spell {
                name: "Heal".into(),
                cost: 9,
                effects: vec![("Heal".into(), "Health".into())],
                icon: 3,
                ..Spell::default()
            }],
            talk: Some(Talk { lines: vec!["Well met.".into()], options: vec!["Rumors".into()], ..Talk::default() }),
            shop: Some(Shop { kind: ShopKind::Merchant { service: "Sell".into() }, portal: None, wardrobe: None }),
            trade: Some(Trade { mode: TradeKind::Repair, cost: 40, ..Trade::default() }),
            level_up: Some(LevelUp { pool: 3, ..LevelUp::default() }),
            prompt: Some(Prompt { id: 9, rows: vec!["Join?".into()], yes_no: true, ..Prompt::default() }),
            ..Player::default()
        };
        let back: Player = serde_json::from_str(&serde_json::to_string(&player).unwrap()).unwrap();
        assert_eq!(back, player);
        let book = Event::Book("BOK00000.TXT".into());
        assert_eq!(serde_json::from_str::<Event>(&serde_json::to_string(&book).unwrap()).unwrap(), book);
    }

    #[test]
    fn a_pixel_keys_one_place_anywhere_in_tamriel() {
        // src/world/worldWide/worldGrid.js: past the Bay two pixels a thousand apart share MapsFile's y * 1000 + x, never a world key.
        assert_ne!(world_pixel_key(-5, 250), world_pixel_key(995, 249));
        assert_eq!(world_pixel_key(1 - WORLD_PIXEL_SPAN, 1 - WORLD_PIXEL_SPAN), (2 * WORLD_PIXEL_SPAN + 1) as u32);
        assert_eq!(world_pixel_key(0, 0), (WORLD_PIXEL_SPAN * 2 * WORLD_PIXEL_SPAN + WORLD_PIXEL_SPAN) as u32);
        let at = |px, py| Place::Exterior { px, py, region: String::new(), location: String::new() };
        assert_eq!(at(-862, 300).pixel(), Some((-862, 300)), "past the Bay");
        assert_eq!(at(WORLD_PIXEL_SPAN, 0).pixel(), None, "off the world's grid");
        assert_eq!(Place::Block { name: "A.RDB".into() }.pixel(), None);
    }
}
