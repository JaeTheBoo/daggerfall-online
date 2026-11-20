//! The seam between the window and the world. The window shows what a [`WorldSource`] hands it (where the player is,
//! the mobiles round them, the HUD's values) and hands back [`Intent`]s: requests only, never amounts, damage, prices
//! or outcomes. The network thread (dfo-net) fills a source from the relay's and the game server's frames; dfo-app's
//! offline viewer fills one with no server at all.
//!
//! Plain data only: no render, scene or ARENA2 types. The window turns a [`Place`] into geometry itself.

use serde::{Deserialize, Serialize};

/// Where the player is: the window loads this place's geometry when it changes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// Outside a location: its map pixel's ground and its town blocks.
    Exterior { region: String, location: String },
    /// Inside a location's dungeon.
    Dungeon { region: String, location: String },
    /// Inside a building: the RMB block that holds it and the building's record in that block.
    Interior { block: String, record: u32 },
    /// One BLOCKS.BSA block on its own (a viewer's place; a server never sends it).
    Block { name: String },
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
}

/// Something that happened once, for the window to play or show.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// A DAGGER.SND sound by id, at a place in the world or in the player's head.
    Sound { id: u32, at: Option<[f32; 3]> },
    /// A line for the HUD's message stack.
    Notice(String),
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
    /// A hotbar slot, 1..10 (QuickUse1, QuickUse2, QuickSpell, QuickOffHand, Hotbar5..Hotbar10).
    Hotbar(u8),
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_and_intents_cross_a_wire_unchanged() {
        let view = WorldView {
            place: Some(Place::Dungeon { region: "Daggerfall".into(), location: "Privateer's Hold".into() }),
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
        };
        let back: WorldView = serde_json::from_str(&serde_json::to_string(&view).unwrap()).unwrap();
        assert_eq!(back, view);
        let intents = vec![Intent::Move(MoveKeys { forward: true, ..MoveKeys::default() }), Intent::Hotbar(3)];
        let back: Vec<Intent> = serde_json::from_str(&serde_json::to_string(&intents).unwrap()).unwrap();
        assert_eq!(back, intents);
    }
}
