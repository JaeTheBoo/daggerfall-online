//! The Brass Remnant's voice on the engine (src/scenes/superDungeon/sdRemnantVoice.js's `play`): each cue the reader
//! (dfo-hosts `RemnantVoice`, stepped by the Hour's host) heard this frame, played where it sounds with a linear fall
//! over its reach.

use dfo_audio::cues::Cue;
use dfo_hosts::halls::remnant_voice::Play;

use super::play3d;

/// The plays as the engine's cues (audio.play3d with maxDistance, the linear model and the pitch).
pub fn cues_of(heard: &[Play]) -> Vec<Cue> {
    heard.iter().map(|p| play3d(p.cue.clip, p.at, p.cue.volume, p.cue.reach, p.cue.pitch)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_hosts::halls::remnant_voice::STEP;

    #[test]
    fn a_stride_plays_where_it_stands() {
        let cues = cues_of(&[Play { cue: STEP, at: [1.0, 2.0, 3.0] }]);
        assert_eq!(
            cues[0].line(),
            "3d 222 1.000000 2.000000 3.000000 v=1.200000 max=50.000000 p=0.500000 model=linear"
        );
    }
}
