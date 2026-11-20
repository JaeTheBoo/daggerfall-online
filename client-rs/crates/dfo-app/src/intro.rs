//! The start splash (dfo-video) the window plays before the world, as the JS boot does (src/main.js): the video
//! stretched over the 320x200 panel on a black letterbox, its audio blocks scheduled on dfo-audio's engine clock, and
//! the music muted while it plays. Any key or click ends it; so does its end, or a block that will not read.

use std::path::Path;
use std::sync::{Arc, Mutex};

use dfo_audio::engine::AudioEngine;
use dfo_render::{wgpu, Gpu};
use dfo_scene::build::read_arena2;
use dfo_ui::gpu::UiRenderer;
use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img_crop, native_metrics, NATIVE_H, NATIVE_W};
use dfo_ui::Quads;
use dfo_video::VideoPlayer;

/// The SoundVolume and MusicVolume settings' defaults (src/systems/settings/settingsDefaults.js).
const DEFAULT_VOLUME: f64 = 0.5;

pub struct Intro {
    player: VideoPlayer<'static>,
    // shortcut: each new frame is a new texture here (UiRenderer has no replace); the whole renderer goes when the
    // splash ends. Write into one texture if a longer video ever plays this way.
    ui: UiRenderer,
    art: Option<Art>,
    seen: u32,
    engine: Arc<Mutex<AudioEngine>>,
}

impl Intro {
    /// The boot's video (`intro_sequence`: only the splash), drawn into `format` targets; None when it will not open.
    pub fn open(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        arena2: &Path,
        engine: Arc<Mutex<AudioEngine>>,
    ) -> Option<Intro> {
        let name = dfo_video::intro_sequence(false).first()?;
        let bytes = read_arena2(arena2, name).map_err(|e| eprintln!("dfo-app: no intro ({e})")).ok()?;
        // The player borrows its bytes for as long as it plays; the one splash (about 2 MB) is kept for the run.
        let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
        let mut e = engine.lock().ok()?;
        let player = VideoPlayer::play(bytes, e.now(), DEFAULT_VOLUME)?;
        e.set_music_volume(DEFAULT_VOLUME, true);
        drop(e);
        Some(Intro { player, ui: UiRenderer::new(gpu, format), art: None, seen: 0, engine })
    }

    /// One frame: the next block on the engine's clock, its audio scheduled, a changed picture uploaded. False once
    /// the splash is over (its end, `skip` for a key or a click, or a bad block): the music is unmuted then, and the
    /// audio cut when it ended early.
    pub fn frame(&mut self, gpu: &Gpu, skip: bool) -> bool {
        let Ok(mut e) = self.engine.lock() else { return false };
        let early = skip
            || match self.player.next(e.now()) {
                Ok(Some(c)) => {
                    e.schedule_clip(c.samples, c.sample_rate as f64, c.at, c.volume);
                    false
                }
                Ok(None) => false,
                Err(err) => {
                    eprintln!("dfo-app: the intro stopped ({})", err.0);
                    true
                }
            };
        if early || self.player.should_close(false, true, false) {
            if early {
                e.stop_clips();
            }
            e.set_music_volume(DEFAULT_VOLUME, false);
            return false;
        }
        drop(e);
        if self.player.frames_shown() != self.seen {
            self.seen = self.player.frames_shown();
            if let Some(rgba) = self.player.frame() {
                let (w, h) = (self.player.width(), self.player.height());
                self.art = Some(Art { tex: self.ui.upload(gpu, w, h, rgba), w: w as f64, h: h as f64 });
            }
        }
        true
    }

    /// The picture over the panel, the rest black.
    pub fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView, width: u32, height: u32) {
        let mut quads = Quads::new();
        if let Some(art) = self.art {
            let m = native_metrics(width as f64, height as f64);
            draw_img_crop(&mut quads, art, m, [0.0, 0.0, art.w, art.h], [0.0, 0.0, NATIVE_W, NATIVE_H]);
        }
        self.ui.draw(gpu, target, width, height, &quads, Some(wgpu::Color::BLACK));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Audio;

    fn intro() -> Option<(Gpu, Audio, Intro)> {
        let a = dfo_assets::arena2_path()?;
        let gpu = Gpu::headless().map_err(|e| eprintln!("skipped: no GPU ({e:?})")).ok()?;
        let audio = Audio::open(None);
        let intro = Intro::open(&gpu, dfo_render::OFFSCREEN_FORMAT, &a, Arc::clone(&audio.engine))?;
        Some((gpu, audio, intro))
    }

    #[test]
    fn the_splash_plays_on_the_engines_clock_to_its_end() {
        let Some((gpu, mut audio, mut intro)) = intro() else { return };
        let (mut frames, mut lit) = (0, 0);
        while intro.frame(&gpu, false) {
            audio.advance(1.0 / 60.0);
            frames += 1;
            assert!(frames < 60 * 60, "it ends");
            if frames == 5 * 60 {
                // The logo, on the panel scaled 2x and centred (640 x 400 at 160, 70); black round it.
                let target = dfo_ui::gpu::offscreen_target(&gpu, 960, 540);
                intro.draw(&gpu, &target.create_view(&Default::default()), 960, 540);
                let rgba = dfo_ui::gpu::read_rgba(&gpu, &target);
                let px = |x: usize, y: usize| &rgba[(y * 960 + x) * 4..][..3];
                assert!([(5, 5), (150, 270), (810, 270), (480, 60), (480, 475)]
                    .iter()
                    .all(|&(x, y)| px(x, y) == [0; 3]));
                lit = (70..470)
                    .flat_map(|y| (160..800).map(move |x| (x, y)))
                    .filter(|&(x, y)| px(x, y) != [0; 3])
                    .count();
            }
        }
        assert!(lit > 1000, "the splash's picture is drawn: {lit} lit pixels");
        // ANIM0001 runs some 13.5 s of audio clock and shows 190 frames (reports/video.md).
        assert!((12 * 60..15 * 60).contains(&frames), "{frames} frames");
        assert!(intro.seen > 150 && intro.art.is_some());
        assert!(audio.engine.lock().unwrap().now() > 12.0);
    }

    #[test]
    fn a_key_ends_the_splash_and_cuts_its_audio() {
        let Some((gpu, mut audio, mut intro)) = intro() else { return };
        for _ in 0..30 {
            assert!(intro.frame(&gpu, false));
            audio.advance(1.0 / 60.0);
        }
        assert!(audio.engine.lock().unwrap().pending_clips() > 0, "its audio is scheduled ahead");
        assert!(!intro.frame(&gpu, true));
        assert_eq!(audio.engine.lock().unwrap().pending_clips(), 0);
    }
}
