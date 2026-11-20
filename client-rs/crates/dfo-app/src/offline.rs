//! The offline viewer: a [`WorldSource`] with no server. It flies the camera where the intents ask (free-fly, no
//! collision) and walks a few sample mobiles round the entry, so the window is usable before networking lands.
//! It also stands in for the server behind the screens: a sample character, pack, journal and spellbook, a talk on
//! Interact, a book on using the sample book, and a trip on a travel request. Nothing here is a game rule: the
//! answers are samples, so every screen shows something.

use dfo_audio::songs::Playlist;
use dfo_intent::{
    Event, Hud, Intent, Item, Mobile, MobileAnim, MobileKind, MoveKeys, Place, Player, Pose, Skill, Spell, Talk,
    WorldSource, WorldView,
};

/// Metres a second; Run is four times it.
pub const SPEED: f32 = 6.0;
/// The eye stands this far over the feet (dfo-scene EYE_HEIGHT).
const EYE_HEIGHT: f32 = 1.7;
/// One sample mobile's cycle (s): walking half of it, then standing, then a blow.
const CYCLE: f64 = 4.0;
/// A lit torch in hand: the Torch item template's (247) capacityOrTarget, the range playerTorch.js gives it.
const TORCH_RANGE: f32 = 14.0;
/// The sample mobiles' row: metres ahead of the entry, between homes, and each one's circle.
const AHEAD: f32 = 6.0;
const APART: f32 = 3.0;
const CIRCLE: f32 = 0.8;
/// The sample book's item id, and the book it opens.
pub const BOOK_ITEM: u64 = 7;
const BOOK_FILE: &str = "BOK00000.TXT";

/// The sample character: a Breton spellsword with a little in the pack (the icons are the item templates' pictures).
pub(crate) fn sample_player() -> Player {
    let item =
        |id, name: &str, tab, icon, weight, worn| Item { id, name: name.into(), tab, icon, stack: 1, weight, worn };
    let skill = |name: &str, value, page| Skill { name: name.into(), value, page };
    let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
    Player {
        name: "Aldric Selvane".into(),
        race: "Breton".into(),
        class: "Spellsword".into(),
        level: 7,
        gold: 1240,
        stats: [(55, 55), (62, 62), (48, 50), (57, 57), (50, 50), (60, 55), (45, 45), (52, 52)],
        encumbrance: (21, 165),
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
            item(1, "Longsword", 0, (234, 12), 5.0, None),
            item(2, "Dagger", 0, (234, 5), 1.5, None),
            item(3, "Cuirass", 0, (245, 3), 12.0, None),
            item(4, "Ring", 1, (216, 4), 0.1, Some(4)),
            item(5, "Torch", 2, (210, 6), 1.0, None),
            item(6, "Ruby", 3, (254, 0), 0.1, None),
            item(BOOK_ITEM, "The First Scroll of Baan Dar", 2, (209, 2), 0.5, None),
        ],
        quests: vec![
            vec!["Lady Brisienna asked me to meet her".into(), "at the Rusty Relic in Daggerfall.".into()],
            vec!["The Fighters Guild wants the rats in".into(), "Privateer's Hold cleared out.".into()],
        ],
        notes: vec![vec!["Buy a better shield.".into()], vec!["Ask about Lysandus.".into()]],
        spells: vec![
            Spell { name: "Fireball".into(), cost: 18, effects: vec![pair("Damage", "Health")] },
            Spell { name: "Heal".into(), cost: 9, effects: vec![pair("Heal", "Health")] },
            Spell { name: "Levitate".into(), cost: 50, effects: vec![pair("Levitate", "")] },
            Spell { name: "Light".into(), cost: 5, effects: vec![pair("Light", "")] },
        ],
        talk: None,
    }
}

/// The sample talk Interact opens, and its answers' replies.
fn sample_talk() -> Talk {
    Talk {
        lines: vec!["Greetings, traveller.".into(), "What brings you here?".into()],
        options: vec!["Where am I?".into(), "Any news?".into(), "Goodbye.".into()],
    }
}
const REPLIES: [&str; 2] = [
    "You stand in the Iliac Bay, friend, where every road leads to trouble.",
    "They say a band of brigands waits by the old bridge at night.",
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
                self.player.talk = REPLIES.get(n as usize).map(|r| Talk { lines: vec![r.to_string()], options: vec![] })
            }
            Intent::Goodbye => self.player.talk = None,
            Intent::Equip { item } => {
                let taken: Vec<u8> = self.player.items.iter().filter_map(|i| i.worn).collect();
                let free = (0..12).find(|s| !taken.contains(s));
                if let (Some(slot), Some(it)) = (free, self.item(item)) {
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
            _ => {} // nothing to strike or cast offline
        }
    }

    /// The flight over `dt` seconds with the held keys: along the look, pitch and all, as the old free-fly camera.
    fn fly(&mut self, dt: f32) {
        let k = self.keys;
        let p = &mut self.view.pose;
        let s = dt * SPEED * if k.run { 4.0 } else { 1.0 };
        let (sy, cy, sp, cp) = (p.yaw.sin(), p.yaw.cos(), p.pitch.sin(), p.pitch.cos());
        // mat4.js's handedness law: forward (sin yaw, , cos yaw); screen-right (cos yaw, 0, -sin yaw)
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
            match *i {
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
        assert!(matches!(v.drain_events()[..], [Event::Notice(_)]));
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
        v.tick(1.0, &[fwd]);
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
