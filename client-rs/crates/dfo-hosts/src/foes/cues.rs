//! The sounds and camera shakes of a foe's beats (src/scenes/exteriorFoes.js: a revenant's last stand, tear-away, kneel and
//! execution, its signature and arts' casts; src/scenes/foeShaft.js: a foe's arrow at the player). Each function answers what
//! the beat plays; that the beat happens, and any damage or kill it carries, is the server's.

/// A clip: DAGGER.SND's record index (audio.play3d) or a sound id the engine resolves first (audio.play3dId).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    Index(u32),
    Id(u32),
}

/// One sound: positional when `pos` is set (audio.play3d), else a one-shot (audio.playOneShot).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub clip: Clip,
    pub pos: Option<[f64; 3]>,
    pub volume: f64,
    pub max_distance: Option<f64>,
    pub pitch: Option<f64>,
}

/// A beat: its sounds in play order and the camera's shake (none: no shake).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Beat {
    pub sounds: Vec<Sound>,
    pub shake: Option<f64>,
}

// src/systems/soundClips.js SOUND's indices.
const BODY_FALL: u32 = 15;
const SWING_LOW_PITCH: u32 = 105;
const HIT2: u32 = 109;
const BURNING: u32 = 420;

/// src/systems/enemySpells.js SPELL_CAST_SOUND: a cast's sound id by element (fire, cold, poison, shock, magic).
pub const SPELL_CAST_SOUND: [u32; 5] = [352, 353, 350, 351, 349];

fn at(clip: Clip, pos: [f64; 3], volume: f64, max_distance: f64) -> Sound {
    Sound { clip, pos: Some(pos), volume, max_distance: Some(max_distance), pitch: None }
}

/// A cast's sound by element at `pos`, heard to 16 m (the signature's pyre and the arts'); an unknown element sounds
/// as magic.
pub fn spell_cast(element: i32, pos: [f64; 3]) -> Sound {
    let id =
        usize::try_from(element).ok().and_then(|e| SPELL_CAST_SOUND.get(e)).copied().unwrap_or(SPELL_CAST_SOUND[4]);
    at(Clip::Id(id), pos, 1.0, 16.0)
}

/// The last stand: the foe's bark (its basics' barkSound, if it has one) low, and a light shake.
pub fn last_stand(feet: [f64; 3], bark: Option<u32>) -> Beat {
    let sounds = bark.map(|b| Sound { pitch: Some(0.6), ..at(Clip::Index(b), feet, 1.0, 24.0) }).into_iter().collect();
    Beat { sounds, shake: Some(0.8) }
}

/// The tear-away into the smoke.
pub fn tear_away(feet: [f64; 3]) -> Beat {
    Beat { sounds: vec![at(Clip::Index(BURNING), feet, 0.8, 16.0)], shake: None }
}

/// The kneel: it drops to its knees.
pub fn kneel(feet: [f64; 3]) -> Beat {
    Beat { sounds: vec![at(Clip::Index(BODY_FALL), feet, 0.8, 16.0)], shake: None }
}

/// The player chose to kill: the swing and the shake.
pub fn execution(feet: [f64; 3]) -> Beat {
    Beat { sounds: vec![at(Clip::Index(SWING_LOW_PITCH), feet, 1.0, 16.0)], shake: Some(1.4) }
}

/// The execution's burst: the blow and the burning, and a hard shake. The blood is dfo-hosts::marks' splash at the
/// foe's centre, thrown as the heaviest blow.
pub fn execution_burst(feet: [f64; 3]) -> Beat {
    Beat {
        sounds: vec![at(Clip::Index(HIT2), feet, 1.0, 20.0), at(Clip::Index(BURNING), feet, 0.7, 20.0)],
        shake: Some(3.0),
    }
}

/// A foe's arrow at the player (foeShaftOnPlayer): a hit rings the weapon's hit sound as a one-shot at the player's
/// hit volume; a miss rings the miss sound at the shooter, a little above its feet. `hit_clip` and `miss_clip` are
/// src/systems/soundClips.js hitSoundFor and enemyMissSound of the bow; `dmg` is the server's.
pub fn shaft(dmg: f64, hit_clip: u32, miss_clip: u32, shooter_feet: Option<[f64; 3]>) -> Option<Sound> {
    if dmg > 0.0 {
        return Some(Sound { clip: Clip::Index(hit_clip), pos: None, volume: 1.0, max_distance: None, pitch: None });
    }
    let f = shooter_feet?;
    Some(at(Clip::Index(miss_clip), [f[0], f[1] + 0.9, f[2]], 1.0, 16.0))
}

/// The fate window's press over a kneeling revenant (src/scenes/exteriorFoes.js chooseFate): kill or spare, by the foe's id. The
/// server plays the execution or the oath, and the beats above follow its word.
pub fn fate_ask(foe: &str, kill: bool) -> dfo_intent::Intent {
    let verb = if kill { "kill" } else { "spare" };
    dfo_intent::Intent::Ui(dfo_intent::UiAsk { screen: "fate".into(), verb: verb.into(), args: vec![foe.into()] })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fate_press() {
        match fate_ask("7", false) {
            dfo_intent::Intent::Ui(a) => {
                assert_eq!((a.screen.as_str(), a.verb.as_str(), a.args), ("fate", "spare", vec!["7".into()]))
            }
            i => panic!("{i:?}"),
        }
    }

    #[test]
    fn beats() {
        let f = [1.0, 2.0, 3.0];
        assert_eq!(spell_cast(0, f).clip, Clip::Id(352));
        assert_eq!(spell_cast(9, f).clip, Clip::Id(349));
        assert_eq!(spell_cast(-1, f).clip, Clip::Id(349));
        let ls = last_stand(f, Some(244));
        assert_eq!(ls.shake, Some(0.8));
        assert_eq!(ls.sounds[0].pitch, Some(0.6));
        assert_eq!(ls.sounds[0].max_distance, Some(24.0));
        assert!(last_stand(f, None).sounds.is_empty());
        let b = execution_burst(f);
        assert_eq!(b.sounds.iter().map(|s| s.clip).collect::<Vec<_>>(), [Clip::Index(109), Clip::Index(420)]);
        assert_eq!(b.shake, Some(3.0));
        assert_eq!(kneel(f).sounds[0].clip, Clip::Index(15));
        assert_eq!(execution(f).sounds[0].clip, Clip::Index(105));
    }

    #[test]
    fn shafts() {
        let hit = shaft(5.0, 110, 106, Some([0.0; 3])).unwrap();
        assert_eq!((hit.clip, hit.pos), (Clip::Index(110), None));
        let miss = shaft(0.0, 110, 106, Some([1.0, 0.0, 0.0])).unwrap();
        assert_eq!(miss.pos, Some([1.0, 0.9, 0.0]));
        assert_eq!(shaft(0.0, 110, 106, None), None);
    }
}
