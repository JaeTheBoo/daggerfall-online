//! The seam between the window and the world. The window shows what a [`WorldSource`] hands it (where the player is,
//! the mobiles round them, the HUD's values) and hands back [`Intent`]s: requests only, never amounts, damage, prices
//! or outcomes. The network thread (dfo-net) fills a source from the relay's and the game server's frames; dfo-app's
//! offline viewer fills one with no server at all.
//!
//! Plain data only: no render, scene or ARENA2 types. The window turns a [`Place`] into geometry itself.

use serde::{Deserialize, Serialize};

/// Where the player is: the window loads this place's geometry when it changes.
///
/// A place of the world (`Exterior`, `Dungeon`) is keyed by its map pixel `(px, py)`, as worldPlaces.js keys its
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

/// A map pixel the wire carries lies within this of the Bay's corner, either way, on both axes (wire.js
/// WORLD_PIXEL_BOUND, worldGrid.js WORLD_PIXEL_SPAN).
pub const WORLD_PIXEL_SPAN: i32 = 8192;

/// wire.js worldPixelOk: one axis of a map pixel of the world.
pub fn world_pixel_ok(v: i32) -> bool {
    v.abs() < WORLD_PIXEL_SPAN
}

/// worldGrid.js worldPixelKey: one whole number for every pixel of the world's grid, unlike MapsFile's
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
    /// The climate's winter here (the sun's winter scale, bare trees): the season's, unless the climate has none.
    #[serde(default)]
    pub winter: bool,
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
    /// The accessory slot (0..12) it is worn in; None in the pack.
    pub worn: Option<u8>,
}

/// One skill row of the character sheet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub value: i32,
    /// The sheet's page: 1 primary, 2 major, 3 minor, 4 miscellaneous.
    pub page: u8,
}

/// One spell in the player's spellbook.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spell {
    pub name: String,
    /// The spell point cost the book shows.
    pub cost: i32,
    /// Up to three effects, each as (group, subgroup) labels.
    pub effects: Vec<(String, String)>,
}

/// An open conversation: the NPC's lines and the player's keyed answers (none: a message any key closes).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Talk {
    pub lines: Vec<String>,
    pub options: Vec<String>,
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
    pub items: Vec<Item>,
    /// The active quests' journal entries, each a list of lines.
    pub quests: Vec<Vec<String>>,
    /// The notebook's entries.
    pub notes: Vec<Vec<String>>,
    pub spells: Vec<Spell>,
    /// The conversation the server has open, if any.
    pub talk: Option<Talk>,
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
}

/// One request from the player, named after the JS's input actions (src/systems/inputActions.js).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Intent {
    /// The keys held this tick (MoveForwards, MoveBackwards, MoveLeft, MoveRight, FloatUp, FloatDown, Run).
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
            winter: true,
            climate: Some(231),
            weather_style: Some(5),
            overworld: false,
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
        ];
        let back: Vec<Intent> = serde_json::from_str(&serde_json::to_string(&intents).unwrap()).unwrap();
        assert_eq!(back, intents);
        let player = Player {
            name: "Mara".into(),
            stats: [(50, 55); 8],
            items: vec![Item { id: 4, name: "Dagger".into(), worn: Some(2), ..Item::default() }],
            spells: vec![Spell { name: "Heal".into(), cost: 9, effects: vec![("Heal".into(), "Health".into())] }],
            talk: Some(Talk { lines: vec!["Well met.".into()], options: vec!["Rumors".into()] }),
            ..Player::default()
        };
        let back: Player = serde_json::from_str(&serde_json::to_string(&player).unwrap()).unwrap();
        assert_eq!(back, player);
        let book = Event::Book("BOK00000.TXT".into());
        assert_eq!(serde_json::from_str::<Event>(&serde_json::to_string(&book).unwrap()).unwrap(), book);
    }

    #[test]
    fn a_pixel_keys_one_place_anywhere_in_tamriel() {
        // worldGrid.js: past the Bay two pixels a thousand apart share MapsFile's y * 1000 + x, never a world key.
        assert_ne!(world_pixel_key(-5, 250), world_pixel_key(995, 249));
        assert_eq!(world_pixel_key(1 - WORLD_PIXEL_SPAN, 1 - WORLD_PIXEL_SPAN), (2 * WORLD_PIXEL_SPAN + 1) as u32);
        assert_eq!(world_pixel_key(0, 0), (WORLD_PIXEL_SPAN * 2 * WORLD_PIXEL_SPAN + WORLD_PIXEL_SPAN) as u32);
        let at = |px, py| Place::Exterior { px, py, region: String::new(), location: String::new() };
        assert_eq!(at(-862, 300).pixel(), Some((-862, 300)), "past the Bay");
        assert_eq!(at(WORLD_PIXEL_SPAN, 0).pixel(), None, "off the world's grid");
        assert_eq!(Place::Block { name: "A.RDB".into() }.pixel(), None);
    }
}
