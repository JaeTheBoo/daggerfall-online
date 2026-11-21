//! The Shattered Hour's air on the engine (src/scenes/superDungeon/sdAir.js createSdAir's frame and stop): the void's
//! wind and the Works as flat beds, the Orrery's hum and the arena's gears at their places, and the far events played
//! under the Hour's far name. The levels and events are dfo-audio `SdAir`'s (stepped by the Hour's host).
//!
//! The four beds are made sounds (sd:void, sd:works, sd:hum, sd:gears, dfo-audio build_*): until the engine's owner
//! registers them under their keys the beds name clips the engine does not hold, and stay silent.

use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_audio::sd_air::{
    AirFrame, GEARS_AT, GEARS_CLIP, GEARS_LOOP, GEARS_MAX, GEARS_REF, GEARS_VOLUME, HUM_AT, HUM_CLIP, HUM_LOOP,
    HUM_MAX, HUM_REF, HUM_VOLUME, SD_AIR_FAR, SOURCE_M, VOID_CLIP, VOID_LOOP, WORKS_CLIP, WORKS_LOOP,
};

/// One frame's air as cues.
pub fn cues_of(f: &AirFrame) -> Vec<Cue> {
    let bed = |name, clip: &str, volume| Cue::SetBed { name, clip: Some(clip.into()), volume, pitch: 1.0 };
    let bed3d = |name, clip: &str, pos, volume, ref_distance, max_distance| Cue::SetBed3d {
        name,
        clip: Some(clip.into()),
        pos: Some(pos),
        volume,
        ref_distance,
        max_distance,
    };
    let mut out = vec![
        bed(VOID_LOOP, VOID_CLIP, f.void_volume),
        bed(WORKS_LOOP, WORKS_CLIP, f.works_volume),
        bed3d(HUM_LOOP, HUM_CLIP, HUM_AT, HUM_VOLUME, HUM_REF, HUM_MAX),
        bed3d(GEARS_LOOP, GEARS_CLIP, GEARS_AT, GEARS_VOLUME, GEARS_REF, GEARS_MAX),
    ];
    out.extend(f.events.iter().map(|&(clip, pos, volume, pitch)| Cue::Play3d {
        clip: Clip::Index(clip as u32),
        pos,
        volume,
        opts: Opts3d { ref_distance: Some(SOURCE_M), pitch: Some(pitch), far: Some(SD_AIR_FAR), ..Default::default() },
    }));
    out
}

/// stop: the beds off, the far events let go.
pub fn stop() -> Vec<Cue> {
    let off = |name| Cue::SetBed { name, clip: None, volume: 0.0, pitch: 1.0 };
    let off3d = |name| Cue::SetBed3d { name, clip: None, pos: None, volume: 0.0, ref_distance: 1.0, max_distance: 1.0 };
    vec![off(VOID_LOOP), off(WORKS_LOOP), off3d(HUM_LOOP), off3d(GEARS_LOOP), Cue::FadeFar(SD_AIR_FAR)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beds_play_and_stop() {
        let f = AirFrame { void_volume: 0.2, works_volume: 0.1, events: vec![(433, [0.0; 3], 1.0, 0.5)] };
        let c = cues_of(&f);
        assert_eq!(c.len(), 5);
        assert!(matches!(&c[4], Cue::Play3d { opts, .. } if opts.far == Some(SD_AIR_FAR)));
        assert_eq!(stop().last(), Some(&Cue::FadeFar(SD_AIR_FAR)));
    }
}
