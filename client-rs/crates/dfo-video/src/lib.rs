//! Video playback for the Rust client, ported from `src/ui/videoPlayer.js` (VID: the splash, the death video and the
//! quest videos) and `src/ui/flcPlayer.js` (FLC/CEL: the chargen class art and the Daedra summoning window). The
//! decoders are dfo-assets' `vid` and `flc` readers; this crate only decides when a block is read, when a frame
//! changes, when an audio clip starts and when playback ends. Frames come out as RGBA, top row first, for dfo-ui or
//! dfo-render to draw; audio clips come out as samples with a start time on the audio clock, mixed by [`ClipMixer`].
//!
//! The host owns the loop, as `playVideo` does in the JS: each frame it calls [`VideoPlayer::next`], draws
//! [`VideoPlayer::frame`] stretched over the 320x200 native panel on a black letterbox, and stops when
//! [`should_close`] says so. While a video plays the host mutes the music and the ambient effects, and unmutes them
//! on every way out (end of file, a key, an error). The client displays; nothing here decides game outcomes.

pub mod clips;
pub mod flc;
pub mod vid;

pub use clips::ClipMixer;
pub use flc::FlcPlayer;
pub use vid::{Clip, VideoPlayer};

/// The start splash (`DaggerfallUI` splashVideo). It plays after the game data loads and before the start menu, unless
/// the player turned on "Skip start video" or the page asked for `?novideo`.
pub const SPLASH_VIDEO: &str = "ANIM0001.VID";
/// The death video. It plays when the character dies, then the start menu comes back.
pub const DEATH_VIDEO: &str = "ANIM0012.VID";

/// The videos the boot plays, in order, before the start menu: only the splash, and none when it is skipped.
pub fn intro_sequence(skip_start_video: bool) -> &'static [&'static str] {
    if skip_start_video {
        &[]
    } else {
        &[SPLASH_VIDEO]
    }
}

/// `shouldClose`: any key ends a video that allows it, Escape ends every video, and so does the end of the file while
/// playing. The splash and the death video end on any key; quest, vampire and werewolf videos only on Escape.
pub fn should_close(any_key: bool, end_on_any_key: bool, back: bool, end_of_file: bool, playing: bool) -> bool {
    (end_on_any_key && any_key) || back || (end_of_file && playing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_rules_match_the_js() {
        assert!(should_close(true, true, false, false, true));
        assert!(!should_close(true, false, false, false, true), "a quest video ignores a plain key");
        assert!(should_close(false, false, true, false, true), "Escape skips even a quest video");
        assert!(should_close(false, true, false, true, true));
        assert!(!should_close(false, true, false, true, false));
        assert_eq!(intro_sequence(false), &[SPLASH_VIDEO]);
        assert!(intro_sequence(true).is_empty());
    }
}
