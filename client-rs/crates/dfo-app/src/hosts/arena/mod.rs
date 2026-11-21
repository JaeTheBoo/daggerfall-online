//! The arena's scene on this client (src/scenes/arena/arenaBouts.js, scenes/arena/arenaOnline.js goTo): the bout I
//! joined in the hall's book mirrored from its floor room's words, and its HUD's model.

pub mod draw;
pub mod puppets;
pub mod relay_bout;
pub mod sound;
pub mod stands;

use dfo_arena::arena::scenes::HudModel;
use dfo_arena::duel::arena_law::ArenaOut;
use dfo_intent::{Intent, Place};
use dfo_scene::arena::floor::{Arrive, Banner, Banners, ARENA_FLOOR_BLOCK};
use relay_bout::{RelayAsk, RelayBout};
use serde_json::Value;

/// The floor's place for a bout of `kind` (pvp, watch or pve) on my `side` (arenaOnline.js goTo): the stands to
/// watch, the Blue's mark for a pvp bout's side 1, else the Red's; with the banners hung (arenaBouts.js floorBanners:
/// the hall's billing, mine the realm's on my own side).
pub fn floor_name(kind: &str, side: Option<i64>, billed: &[Option<String>; 2], mine: Option<&str>) -> String {
    let at = match (kind, side) {
        ("watch", _) => "watch",
        ("pvp", Some(1)) => "rival",
        _ => "ladder",
    };
    let me = match kind {
        "watch" => None,
        "pvp" => Some(side.unwrap_or(0).clamp(0, 1) as usize),
        _ => Some(0),
    };
    let mut b = billed.clone().map(|b| b.filter(|b| b == "red" || b == "blue"));
    if let (Some(i), Some(m)) = (me, mine.filter(|m| *m == "red" || *m == "blue")) {
        b[i] = Some(m.to_string());
    }
    let [w, e] = b.map(|b| b.unwrap_or_else(|| "-".into()));
    format!("{ARENA_FLOOR_BLOCK}#{at}#{w}#{e}")
}

/// The floor's arrival and banners a place's block name asks for, None for any other block.
pub fn floor_of(name: &str) -> Option<(Arrive, Option<Banners>)> {
    let mut parts = name.strip_prefix(ARENA_FLOOR_BLOCK)?.strip_prefix('#')?.split('#');
    let kind = match parts.next()? {
        "watch" => Arrive::Watch,
        "rival" => Arrive::Rival,
        "ladder" => Arrive::Ladder,
        _ => return None,
    };
    let banner = |b: Option<&str>| match b {
        Some("red") => Some(Banner::Red),
        Some("blue") => Some(Banner::Blue),
        _ => None,
    };
    let (west, east) = (banner(parts.next()), banner(parts.next()));
    Some((kind, Some(Banners { west, east })))
}

/// arenaFighters.js drawName: a name on DFU's stream seeded `seed`, Monster1's monsterName for bank 8, else personName.
fn draw_name(seed: u32, bank: i64, gender: i64) -> String {
    let mut rng = dfo_items::dfrandom::DfRandom::new(if seed == 0 { 1 } else { seed });
    if bank == dfo_arena::arena::fighters::BANK_MONSTER1 {
        return dfo_tail::revenant::record::monster_name(&mut rng, 8, gender == 1);
    }
    dfo_netrest::names::region::person_name(&mut rng, bank as f64, gender as f64, None, -1.0, None).unwrap_or_default()
}

/// world.js's deps.names: relay fighter `i` of mobile `mob` billed by fighterIdentity on the bout's seed.
fn bill(seed: f64, i: i64, mob: i64) -> dfo_arena::duel::arena_link::FighterIdentity {
    let id = dfo_arena::arena::fighters::fighter_identity(seed, i, mob, &mut draw_name);
    dfo_arena::duel::arena_link::FighterIdentity { name: Some(id.name), home: Some(id.home), epithet: Some(id.epithet) }
}

/// The floor's ways out in its level's frame.
pub fn exit_doors() -> Vec<dfo_actors::player::doors::Door> {
    use dfo_scene::arena::floor as fl;
    let c = fl::floor_centre(fl::arena_block_json());
    fl::arena_exit_doors(c)
        .into_iter()
        .map(|d| dfo_actors::player::doors::Door { matrix: d.matrix, centre: d.centre, normal: d.normal, size: d.size })
        .collect()
}

/// What a frame of the arena asks of the game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaFrame {
    /// What the relay struck me for this frame (the pain cry's), and the health it set.
    pub struck: f64,
    pub my_health: Option<(f64, f64)>,
    /// The Herald's and the stands' cue names (arenaSound.js), with their volumes.
    pub cues: Vec<(String, f64)>,
    /// The Herald's lines over the middle of the screen.
    pub lines: Vec<String>,
    /// The verdict's notice to me, in the town talk.
    pub notice: Vec<String>,
}

#[derive(Default)]
pub struct ArenaHost {
    pub bout: Option<RelayBout>,
    /// The HUD's model now, None with no bout or one done.
    pub hud: Option<HudModel>,
    /// The stands' presses as last drawn.
    pub hit: Option<draw::StandsHit>,
    /// The floor's place, from a bout's start until I walk out of one of its ways (`floor_name`).
    pub floor: Option<String>,
    /// The bout whose floor I last stood on, so a floor left is not entered again for it.
    floor_of_bout: Option<String>,
    /// The stands heard.
    pub sound: sound::CrowdSound,
    /// The relay's AI fighters on the floor.
    pub puppets: puppets::Puppets,
    /// The flats thrown at the verdict, the bout's (gone with it).
    pub throws: Vec<stands::Throw>,
    /// ARENA2, for the thrown flats' sizes.
    pub arena2: Option<std::path::PathBuf>,
    /// The stands filled for the bout, and the bout they were filled for.
    pub stands: Option<(String, stands::Stands)>,
    last: Option<f64>,
}

impl ArenaHost {
    /// The book's bout this frame: its id and its floor. A new bout's floor is entered (worldModes.js enterArenaFloor);
    /// the floor stays when the bout goes, as the JS's instance does, until a way out is taken.
    pub fn book(&mut self, bout: Option<(&str, String)>) {
        if let Some((o, name)) = bout {
            if self.floor_of_bout.as_deref() != Some(o) {
                self.floor_of_bout = Some(o.to_owned());
                self.floor = Some(name);
            }
        }
    }

    /// arenaHolds: a live bout I fight in keeps me on the floor.
    fn holds(&self) -> bool {
        self.bout.as_ref().is_some_and(|b| {
            b.you().is_some() && b.mirror.as_ref().is_some_and(|m| m.b.phase != "done" && m.b.result.is_none())
        })
    }

    /// A press on the floor's ways out (arenaFloor.js arenaExitDoors, taken as a dungeon's exit door): out to the
    /// street, refused while a bout holds me (leaveArenaFloor). `on_floor` is whether the floor is the place shown.
    pub fn take_door(&mut self, mut intents: Vec<Intent>, on_floor: bool, eye: [f64; 3], dir: [f64; 3]) -> Vec<Intent> {
        use crate::hosts::interior::doors::{pick, DOOR_REACH};
        let Some(at) = intents.iter().position(|i| *i == Intent::Activate) else { return intents };
        if !on_floor || self.floor.is_none() {
            return intents;
        }
        let Some((_, t)) = pick(eye, dir, &exit_doors()) else { return intents };
        if t > DOOR_REACH || self.holds() {
            return intents;
        }
        intents.remove(at);
        (self.floor, self.stands) = (None, None);
        intents
    }

    /// The place to show for the source's `source`: the floor's level while a bout stands, entered from the street only
    /// (worldModes.js enterArenaFloor: `mode !== 'exterior'` refuses), left when the bout goes.
    pub fn want(&mut self, source: Option<Place>) -> Option<Place> {
        match (&self.floor, &source) {
            (Some(name), Some(Place::Exterior { .. })) => Some(Place::Block { name: name.clone() }),
            // the street's source moved away (a death, a travel): the floor is left with it
            _ => {
                (self.floor, self.stands) = (None, None);
                source
            }
        }
    }

    /// Whether a bout's stands wait to be filled.
    pub fn wants_stands(&self) -> bool {
        self.floor.is_some()
            && self
                .bout
                .as_ref()
                .is_some_and(|b| b.mirror.is_some() && self.stands.as_ref().is_none_or(|(o, _)| *o != b.ask.o))
    }

    /// buildCrowd once a bout's state stands (its first `st`), on the floor's tiers `height_at` finds; the stands stay
    /// with the floor until another bout fills them.
    pub fn fill_stands(&mut self, arena2: &std::path::Path, nudity: bool, height_at: &dyn Fn(f64, f64) -> Option<f64>) {
        let Some(b) = self.bout.as_ref().filter(|b| b.mirror.is_some()) else { return };
        if self.stands.as_ref().is_some_and(|(o, _)| *o == b.ask.o) {
            return;
        }
        self.stands = Some((
            b.ask.o.clone(),
            stands::Stands::build(arena2, b.ask.next.as_ref(), b.ask.ex, nudity, &b.halves(), height_at),
        ));
    }

    /// The stands' figures now.
    pub fn crowd_frames(&self, now: f64) -> Vec<(dfo_mobiles::size::SpriteFrame, [f32; 3])> {
        use dfo_scene::arena::floor as fl;
        let Some((_, s)) = &self.stands else { return Vec::new() };
        let crowd = self.bout.as_ref().and_then(|b| b.crowd.as_ref());
        let c = fl::floor_centre(fl::arena_block_json());
        let mut out = s.frames(crowd, now, c);
        out.extend(self.throws.iter().map(|t| (t.frame(now, c), [1.0; 3])));
        out
    }

    /// The frame's cues heard and the bed set at the crowd's mood, `near` 1 in the floor's level (relayFrame `C.near ?? 1`),
    /// the bed stopped with no bout (stopBout's `sound.stop()`).
    pub fn heard(
        &mut self,
        cues: &[(String, f64)],
        engine: &std::sync::Arc<std::sync::Mutex<dfo_audio::engine::AudioEngine>>,
    ) -> Vec<dfo_audio::cues::Cue> {
        let mood = self.bout.as_ref().and_then(|b| b.crowd.as_ref()).map(|c| c.mood);
        if mood.is_some() {
            self.sound.ensure(engine);
        }
        self.sound.bed(mood, 1.0, engine);
        self.sound.cue(cues, 1.0)
    }

    /// The stands' press `dir` (1 cheer, -1 boo), `send` asking the relay: the crowd's cue names, None refused.
    pub fn shout(&mut self, dir: i64, now: f64, send: &mut dyn FnMut(i64) -> bool) -> Option<Vec<(String, f64)>> {
        let cues = self.bout.as_mut()?.cheer(dir, now, send)?;
        Some(cues.into_iter().map(|c| (c.s, c.v)).collect())
    }

    /// One frame at `now`: `joined` the book's bout (what startRelay is asked), `words` the floor room's arena words,
    /// `me` my health and whole.
    pub fn step(&mut self, now: f64, joined: Option<RelayAsk>, words: &[Value], me: Option<(f64, f64)>) -> ArenaFrame {
        let mut out = ArenaFrame::default();
        match joined {
            Some(a) if self.bout.as_ref().is_some_and(|b| b.ask.o == a.o) => {}
            Some(a) => self.bout = Some(RelayBout::start(a)),
            None => self.bout = None,
        }
        let dt = self.last.map_or(0.0, |l| (now - l) / 1000.0);
        self.last = Some(now);
        let centre = {
            use dfo_scene::arena::floor as fl;
            fl::floor_centre(fl::arena_block_json())
        };
        let Some(b) = self.bout.as_mut() else {
            self.hud = None;
            self.throws.clear();
            self.puppets.frame(None, &[], now, centre, &|_, _| false);
            return out;
        };
        let mut atk = Vec::new();
        let mut thrown = Vec::new();
        let seed = f64::from(dfo_arena::duel::arena_brain::arena_bout_seed(&b.ask.o));
        let names = |i: i64, mob: i64| Some(bill(seed, i, mob));
        for w in words {
            let Ok(w) = serde_json::from_value::<ArenaOut>(w.clone()) else { continue };
            let Some(h) = b.word(&w, now, me, &names) else { continue };
            out.struck += h.struck.unwrap_or(0.0);
            out.my_health = h.my_health.or(out.my_health);
            out.cues.extend(h.cues.into_iter().map(|c| (c.s, c.v)));
            atk.extend(h.atk);
            let said = b.hear(&h.events, now, &mut crate::online::driver::rand01);
            out.cues.extend(said.cues.into_iter().map(|c| (c.s, c.v)));
            out.lines.extend(said.lines);
            out.notice.extend(said.notice);
            if let Some((winners, losers, t)) = said.throws {
                thrown.push((winners, losers, t));
            }
        }
        // relayFrame: the crowd settles each frame
        if let Some(c) = b.crowd.as_mut() {
            dfo_arena::arena::crowd::crowd_tick(c, dt);
        }
        self.hud = b.hud(now, None);
        let female = |i: i64, mob: i64| {
            dfo_arena::arena::fighters::fighter_identity(seed, i, mob, &mut draw_name).gender == "female"
        };
        self.puppets.frame(self.bout.as_ref(), &atk, now, centre, &female);
        // relayVerdict: flowers at the winners, refuse at everyone, from the stands (only where they stand filled)
        for (winners, losers, t) in thrown {
            let (Some(a2), true) = (self.arena2.as_deref(), self.stands.is_some()) else { continue };
            let at = |ids: &[String]| -> Vec<[f64; 2]> {
                ids.iter().filter_map(|id| self.puppets.feet_of(id, centre)).collect()
            };
            use dfo_arena::arena::crowd::{THROWN_FLOWERS, THROWN_REFUSE};
            self.throws.extend(stands::throw_at(a2, &at(&winners), t.flowers, &THROWN_FLOWERS, now));
            let all: Vec<String> = losers.iter().chain(&winners).cloned().collect();
            self.throws.extend(stands::throw_at(a2, &at(&all), t.refuse, &THROWN_REFUSE, now));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bout_stands_while_the_book_holds_it_and_goes_with_it() {
        let mut h = ArenaHost::default();
        h.step(0.0, Some(RelayAsk { o: "b1".into(), ..RelayAsk::default() }), &[], None);
        assert_eq!(h.bout.as_ref().map(|b| b.ask.o.as_str()), Some("b1"));
        let hp = serde_json::json!({ "k": "hp", "h": [["p1", 50, 100]] });
        assert_eq!(
            h.step(1.0, Some(RelayAsk { o: "b1".into(), ..RelayAsk::default() }), &[hp], Some((40.0, 40.0))).struck,
            0.0,
            "no state yet"
        );
        h.step(2.0, None, &[], None);
        assert!(h.bout.is_none() && h.hud.is_none());
    }

    #[test]
    fn the_floor_stands_over_the_street_while_a_bout_is_held() {
        let street = Some(Place::Exterior { px: 1, py: 2, region: String::new(), location: String::new() });
        let mut h = ArenaHost::default();
        assert_eq!(h.want(street.clone()), street);
        h.floor = Some(floor_name("pvp", Some(1), &[Some("red".into()), None], Some("blue")));
        let Some(Place::Block { name }) = h.want(street) else { panic!("the floor") };
        let (at, banners) = floor_of(&name).expect("the floor");
        assert_eq!(at, Arrive::Rival);
        assert_eq!(banners, Some(Banners { west: Some(Banner::Red), east: Some(Banner::Blue) }), "mine on my side");
        let watch =
            floor_of(&floor_name("watch", None, &[None, Some("green".into())], Some("red"))).expect("the stands");
        assert_eq!(watch, (Arrive::Watch, Some(Banners { west: None, east: None })), "a watcher hangs none of theirs");
        assert_eq!(floor_of("N0000008.RDB"), None);
        let room = Some(Place::Interior { block: "B".into(), record: 0 });
        assert_eq!(h.want(room.clone()), room, "never from indoors");
        assert!(h.floor.is_none(), "left with the street");
    }

    #[test]
    fn the_floor_outlives_its_bout_and_is_not_entered_twice() {
        let street = Some(Place::Exterior { px: 1, py: 2, region: String::new(), location: String::new() });
        let mut h = ArenaHost::default();
        h.book(Some(("b1", floor_name("watch", None, &[None, None], None))));
        h.book(None);
        assert!(matches!(h.want(street.clone()), Some(Place::Block { .. })), "the bout gone, the floor stays");
        h.floor = None;
        h.book(Some(("b1", floor_name("watch", None, &[None, None], None))));
        assert!(matches!(h.want(street), Some(Place::Exterior { .. })), "left, not entered again");
        assert_eq!(exit_doors().len(), 3);
    }
}
