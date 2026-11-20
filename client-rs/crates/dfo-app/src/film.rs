//! The front door (`src/ui/intro/introScreen.js` runCinematicFrontDoor and runIntro) between the splash and the title: the gate,
//! the score-led film and the landed title. The screen's state machine and overlay are dfo-ui-intro's
//! (`IntroScreen`); this host answers its asks. The score is dfo-audio's theme (theme.mp3, decoded on its own
//! thread), the city and continent are built on another (`film_build`), and the film draws once both are in. The
//! audio needs no gesture to unlock natively, so Begin starts the score at once.

use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use dfo_assets::fnt::FntFile;
use dfo_audio::engine::AudioEngine;
use dfo_audio::theme::{ThemeClip, INTRO_THEME_GAIN, MENU_THEME_GAIN};
use dfo_render::{wgpu, Gpu};
use dfo_scene::build::read_arena2;
use dfo_ui::gpu::UiRenderer;
use dfo_ui::text::{build_font_atlas, Font};
use dfo_ui::Quads;
use dfo_ui_intro::film_build::build_film_data;
use dfo_ui_intro::intro_cue::{intro_camera_at, Land, MENU_FADE_SECONDS};
use dfo_ui_intro::intro_film::{FilmData, IntroFilm};
use dfo_ui_intro::intro_screen::{IntroArt, IntroAsk, IntroHit, IntroScreen, CITY_WAIT_MS};
use dfo_ui_intro::intro_sky::{sky_uniforms, IntroSky};

/// theme.mp3, the repo's own asset (`src/assets/intro`).
// shortcut: read from the repo at run time like the dragon's art; ship it beside the binary when the app is packaged.
fn theme_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/assets/intro/theme.mp3")
}

/// What the front door tells the window after a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// The film still stands.
    Playing,
    /// The title landed: open the title and its menu. `duck`: the score carried it, so the first press ducks it.
    Reveal { duck: bool },
}

pub struct FrontDoor {
    screen: IntroScreen,
    ui: UiRenderer,
    font: Font,
    sky: IntroSky,
    film: Option<IntroFilm>,
    land: Option<Land>,
    format: wgpu::TextureFormat,
    built: Option<Receiver<Box<FilmData>>>,
    decoded: Option<Receiver<Option<ThemeClip>>>,
    clip: Option<Option<ThemeClip>>,
    opened: Instant,
    engine: Arc<Mutex<AudioEngine>>,
    duck: bool,
    revealed: bool,
}

impl FrontDoor {
    /// The gate, with the city's build and the score's decode started; None without FONT0003.
    pub fn open(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        arena2: &Path,
        engine: Arc<Mutex<AudioEngine>>,
        freeze_at: Option<f64>,
    ) -> Option<FrontDoor> {
        let fnt = FntFile::load(&read_arena2(arena2, "FONT0003.FNT").ok()?).ok()?;
        let mut ui = UiRenderer::new(gpu, format);
        let (w, h, atlas) = build_font_atlas(&fnt);
        let font = Font { tex: ui.upload(gpu, w, h, &atlas), fnt };
        let (city_tx, built) = channel();
        std::thread::spawn(move || {
            let _ = city_tx.send(Box::new(build_film_data()));
        });
        let (theme_tx, decoded) = channel();
        std::thread::spawn(move || {
            let clip = std::fs::read(theme_path()).ok().and_then(ThemeClip::decode);
            if clip.is_none() {
                eprintln!("dfo-app: [intro] music unavailable");
            }
            theme_tx.send(clip)
        });
        let (screen, _) = IntroScreen::new(false, false, freeze_at);
        Some(FrontDoor {
            screen,
            ui,
            font,
            sky: IntroSky::new(gpu, format),
            film: None,
            land: None,
            format,
            built: Some(built),
            decoded: Some(decoded),
            clip: None,
            opened: Instant::now(),
            engine,
            duck: false,
            revealed: false,
        })
    }

    /// The film frozen at score time `t` (the JS's `introat` review), the city built before it answers: a still.
    pub fn frozen(
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        arena2: &Path,
        engine: Arc<Mutex<AudioEngine>>,
        t: f64,
    ) -> Option<FrontDoor> {
        let mut d = FrontDoor::open(gpu, format, arena2, engine, Some(t))?;
        let data = d.built.take()?.recv().ok()?;
        d.land = Some(data.land);
        d.film = Some(IntroFilm::new(gpu, &data, format));
        d.clip = Some(None);
        d.frame(gpu);
        Some(d)
    }

    /// A press at window pixels `x`, `y` of a `w` x `h` window.
    pub fn click(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let on_skip = self.screen.hit(w, h, x, y) == Some(IntroHit::Skip);
        let asks = self.screen.click(on_skip);
        self.answer(asks);
    }

    /// A key by its DOM name (`Escape`, `Enter`, `" "`).
    pub fn key(&mut self, key: &str, repeat: bool) {
        let asks = self.screen.key(key, repeat, false);
        self.answer(asks);
    }

    fn answer(&mut self, asks: Vec<IntroAsk>) {
        for ask in asks {
            match ask {
                IntroAsk::UnlockAndPrepare => {
                    let clip = self.clip.clone().flatten();
                    let started = clip.is_some();
                    if let (Some(c), Ok(mut e)) = (clip, self.engine.lock()) {
                        e.start_theme(c, INTRO_THEME_GAIN);
                    }
                    let next = self.screen.begun(true, started, started, false);
                    self.answer(next);
                }
                IntroAsk::StartAtMenuLevel => {
                    if let (Some(Some(c)), Ok(mut e)) = (self.clip.clone(), self.engine.lock()) {
                        if e.theme_time().is_none() {
                            e.start_theme(c, MENU_THEME_GAIN);
                        }
                    }
                }
                IntroAsk::SetLevel { gain, secs } => {
                    if let Ok(mut e) = self.engine.lock() {
                        e.set_theme_level(gain, secs);
                    }
                }
                IntroAsk::DuckAtFirstPress => self.duck = true,
                // shortcut: the menu opens at once over the window, not faded over the held film; fade it when the
                // title screen can draw over a landscape.
                IntroAsk::Reveal { .. } => self.revealed = true,
                IntroAsk::HoldTitle(_) | IntroAsk::FocusMenu | IntroAsk::Release => {}
            }
        }
    }

    /// One frame: the build and the decode polled, the gate opened once both are in (or the city's wait ran out),
    /// the screen stepped at the score's time.
    pub fn frame(&mut self, gpu: &Gpu) -> Door {
        if let Some(rx) = &self.built {
            if let Ok(data) = rx.try_recv() {
                self.land = Some(data.land);
                self.film = Some(IntroFilm::new(gpu, &data, self.format));
                self.built = None;
            }
        }
        if let Some(rx) = &self.decoded {
            if let Ok(clip) = rx.try_recv() {
                self.clip = Some(clip);
                self.decoded = None;
            }
        }
        let waited = self.opened.elapsed().as_secs_f64() * 1000.0 >= CITY_WAIT_MS;
        if self.clip.is_some() && (self.film.is_some() || waited) {
            self.screen.prepared();
        }
        let time = self.engine.lock().ok().and_then(|e| e.theme_time());
        let land = self.land.unwrap_or(Land { centre: [0.0, 0.0], span: [1.0, 1.0] });
        let asks = self.screen.frame_at(land, time.unwrap_or(0.0), time.is_some(), false);
        self.answer(asks);
        if self.revealed {
            Door::Reveal { duck: self.duck }
        } else {
            Door::Playing
        }
    }

    /// The film under the overlay: the GPU landscape once built (the sky alone before), or the gate's overlay alone.
    pub fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView, width: u32, height: u32) {
        let (w, h) = (width as f64, height as f64);
        let t = self.screen.frame.as_ref().map_or(0.0, |f| f.time);
        let mut q = Quads::new();
        let shown = self.screen.film_shown() && self.land.is_some();
        if shown {
            match &self.film {
                Some(f) => f.draw(gpu, target, t, w, h, false),
                None => {
                    let cam = intro_camera_at(
                        self.land.unwrap_or(Land { centre: [0.0; 2], span: [1.0; 2] }),
                        t,
                        w / h,
                        false,
                    );
                    self.sky.draw(gpu, target, &sky_uniforms(&cam, t, w, h, false));
                }
            }
            self.screen.draw_over(&mut q, &self.font, &IntroArt::default(), w, h);
            self.ui.draw(gpu, target, width, height, &q, None);
        } else {
            self.screen.draw(&mut q, &self.font, &IntroArt::default(), w, h);
            self.ui.draw(gpu, target, width, height, &q, Some(wgpu::Color::BLACK));
        }
    }
}

/// The first press on the title after a carried landing ducks the score (`duck`), over the menu's fade.
pub fn duck(engine: &Mutex<AudioEngine>) {
    if let Ok(mut e) = engine.lock() {
        e.set_theme_level(MENU_THEME_GAIN, MENU_FADE_SECONDS);
    }
}
