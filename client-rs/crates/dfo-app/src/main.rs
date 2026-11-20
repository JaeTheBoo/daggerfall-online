//! The desktop client: a winit window running [`client::Client`]'s frame over a [`dfo_intent::WorldSource`].
//! Until the network thread's source lands, the offline viewer flies a place from ARENA2 (ARENA2_PATH):
//!
//! - `--place Region/Location`: the location's town on its map pixel's ground;
//! - `--dungeon Region/Location`: the location's dungeon;
//! - `--interior NAME.RMB:record`: a building's interior, by its block and its record in that block;
//! - `--town Region/Location`: the town's blocks alone; `--block NAME.RDB|NAME.RMB`: one block;
//! - nothing: a built-in demo scene, no game data needed.
//!
//! `--pose x,y,z,yaw,pitch` (metres, degrees) moves the start; `--snapshot <out.png>` renders offscreen after
//! `--frames N` frames of 1/60 s (default 0) and exits, for headless checks. Build with `--features audio` for sound.

mod audio;
mod client;
mod exterior;
mod hud;
mod input;
mod offline;
mod places;
mod rate;
mod sprites;
mod world;

use std::sync::Arc;
use std::time::Instant;

use dfo_intent::{Place, Pose};
use dfo_render::{wgpu, Gpu};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use client::Client;
use input::Button;
use offline::OfflineViewer;

/// What the command line asks for.
#[derive(Debug, Default, PartialEq)]
struct Args {
    place: Option<Place>,
    /// An exterior on its ground (`--place`), not alone (`--town`).
    ground: bool,
    pose: Option<Pose>,
    snapshot: Option<String>,
    frames: u32,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let value = |flag: &str| -> Result<Option<&str>, String> {
        match args.iter().position(|a| a == flag) {
            Some(i) => args.get(i + 1).map(|v| Some(v.as_str())).ok_or_else(|| format!("{flag} needs a value")),
            None => Ok(None),
        }
    };
    let named = |flag: &str, v: &str| -> Result<(String, String), String> {
        let (r, l) = v.split_once('/').ok_or_else(|| format!("{flag} takes Region/Location"))?;
        Ok((r.to_owned(), l.to_owned()))
    };
    let mut out = Args::default();
    let mut places = 0;
    if let Some(v) = value("--block")? {
        out.place = Some(Place::Block { name: v.to_owned() });
        places += 1;
    }
    for (flag, ground) in [("--town", false), ("--place", true)] {
        if let Some(v) = value(flag)? {
            let (region, location) = named(flag, v)?;
            out.place = Some(Place::Exterior { region, location });
            out.ground = ground;
            places += 1;
        }
    }
    if let Some(v) = value("--dungeon")? {
        let (region, location) = named("--dungeon", v)?;
        out.place = Some(Place::Dungeon { region, location });
        places += 1;
    }
    if let Some(v) = value("--interior")? {
        let (block, record) = v.split_once(':').ok_or("--interior takes NAME.RMB:record")?;
        let record = record.parse().map_err(|e| format!("--interior: {e}"))?;
        out.place = Some(Place::Interior { block: block.to_owned(), record });
        places += 1;
    }
    if places > 1 {
        return Err("give one of --block, --town, --place, --dungeon, --interior".into());
    }
    if let Some(v) = value("--pose")? {
        let n: Vec<f32> = v
            .split(',')
            .map(|p| p.trim().parse::<f32>())
            .collect::<Result<_, _>>()
            .map_err(|e| format!("--pose: {e}"))?;
        let [x, y, z, yaw, pitch] = n[..] else {
            return Err("--pose takes x,y,z,yaw,pitch".into());
        };
        out.pose = Some(Pose { eye: [x, y, z], yaw: yaw.to_radians(), pitch: pitch.to_radians() });
    }
    out.snapshot = value("--snapshot")?.map(str::to_owned);
    out.frames = value("--frames")?.map(|v| v.parse().map_err(|e| format!("--frames: {e}"))).transpose()?.unwrap_or(0);
    Ok(out)
}

fn main() {
    let raw: Vec<String> = std::env::args().collect();
    let result = parse(&raw).map_err(Into::into).and_then(|args| match &args.snapshot {
        Some(out) => snapshot(out, 960, 540, &args),
        None => run_window(args),
    });
    if let Err(e) = result {
        eprintln!("dfo-app: {e}");
        std::process::exit(1);
    }
}

/// The offline viewer for the command line's place; with none, the demo scene from its own start.
fn source(args: &Args) -> OfflineViewer {
    let start = args.pose.or_else(|| args.place.is_none().then_some(world::DEMO_ENTRY));
    OfflineViewer::new(args.place.clone(), start)
}

fn snapshot(out: &str, w: u32, h: u32, args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Gpu::headless()?;
    let format = dfo_render::OFFSCREEN_FORMAT;
    let mut client =
        Client::new(&gpu, format, Box::new(source(args)), dfo_assets::arena2_path(), args.ground, w as f32 / h as f32);
    client.frame(&gpu, 0.0)?;
    for _ in 0..args.frames {
        client.frame(&gpu, 1.0 / 60.0)?;
    }
    let target = dfo_ui::gpu::offscreen_target(&gpu, w, h);
    client.draw(&gpu, &target.create_view(&Default::default()), w, h);
    let rgba = dfo_ui::gpu::read_rgba(&gpu, &target);
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    let p = client.source.view().pose;
    println!(
        "wrote {out} ({w}x{h}) on {}; eye {:?}, yaw {:.1}, pitch {:.1}",
        gpu.adapter.get_info().name,
        p.eye,
        p.yaw.to_degrees(),
        p.pitch.to_degrees()
    );
    Ok(())
}

fn run_window(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App { args, state: None, error: None };
    event_loop.run_app(&mut app)?;
    match app.error {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}

struct App {
    args: Args,
    state: Option<Shown>,
    error: Option<String>,
}

/// Everything that lives with the window.
struct Shown {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    client: Client,
    grabbed: bool,
    last: Instant,
}

impl App {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<Shown, String> {
        let window = Arc::new(
            el.create_window(Window::default_attributes().with_title("DFO Online")).map_err(|e| e.to_string())?,
        );
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let gpu = Gpu::for_surface(instance, &surface).map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or("the surface does not suit this adapter")?;
        // Not sRGB: the JS's canvas writes the shader's bytes as they are (gpu.rs OFFSCREEN_FORMAT).
        let caps = surface.get_capabilities(&gpu.adapter);
        if let Some(f) = caps.formats.iter().find(|f| !f.is_srgb()) {
            config.format = *f;
        }
        surface.configure(&gpu.device, &config);
        let mut client = Client::new(
            &gpu,
            config.format,
            Box::new(source(&self.args)),
            dfo_assets::arena2_path(),
            self.args.ground,
            config.width as f32 / config.height as f32,
        );
        client.frame(&gpu, 0.0)?;
        Ok(Shown { window, surface, config, gpu, client, grabbed: false, last: Instant::now() })
    }
}

impl Shown {
    fn grab(&mut self, on: bool) {
        let mode = if on { CursorGrabMode::Locked } else { CursorGrabMode::None };
        // Locked is not on every platform; Confined is the fallback.
        let ok = self.window.set_cursor_grab(mode).or_else(|_| {
            if on {
                self.window.set_cursor_grab(CursorGrabMode::Confined)
            } else {
                Ok(())
            }
        });
        self.grabbed = on && ok.is_ok();
        self.window.set_cursor_visible(!self.grabbed);
        if !self.grabbed {
            self.client.input.release_all();
        }
        if let Some(h) = &mut self.client.hud {
            h.values.cursor = !self.grabbed;
        }
    }

    fn redraw(&mut self) -> Result<(), String> {
        let now = Instant::now();
        self.client.frame(&self.gpu, (now - self.last).as_secs_f64())?;
        self.last = now;
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.gpu.device, &self.config);
                return Ok(());
            }
            _ => return Ok(()), // timeout or occluded: try the next frame
        };
        let view = frame.texture.create_view(&Default::default());
        self.client.draw(&self.gpu, &view, self.config.width, self.config.height);
        self.gpu.queue.present(frame);
        Ok(())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.state.is_none() {
            match self.open(el) {
                Ok(s) => self.state = Some(s),
                Err(e) => {
                    self.error = Some(e);
                    el.exit();
                }
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(s) = self.state.as_mut() else { return };
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                s.config.width = size.width;
                s.config.height = size.height;
                s.surface.configure(&s.gpu.device, &s.config);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                // The first click captures the mouse; once captured, clicks are the bound actions.
                if !s.grabbed {
                    if state == ElementState::Pressed {
                        s.grab(true);
                    }
                } else {
                    s.client.input.button(Button::Mouse(button), state == ElementState::Pressed);
                }
            }
            WindowEvent::Focused(false) => s.grab(false),
            // The OS's key repeat is no new press, even for a key held through a focus change.
            WindowEvent::KeyboardInput {
                event: KeyEvent { physical_key: PhysicalKey::Code(code), state, repeat: false, .. },
                ..
            } => {
                if code == KeyCode::Escape {
                    if state == ElementState::Pressed {
                        if s.grabbed {
                            s.grab(false)
                        } else {
                            el.exit()
                        }
                    }
                } else {
                    s.client.input.button(Button::Key(code), state == ElementState::Pressed);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = s.redraw() {
                    self.error = Some(e);
                    el.exit();
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _el: &ActiveEventLoop, _id: winit::event::DeviceId, event: DeviceEvent) {
        if let (Some(s), DeviceEvent::MouseMotion { delta }) = (self.state.as_mut(), event) {
            if s.grabbed {
                s.client.input.mouse(delta.0, delta.1);
            }
        }
    }

    fn about_to_wait(&mut self, _el: &ActiveEventLoop) {
        if let Some(s) = &self.state {
            s.window.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Result<Args, String> {
        parse(&std::iter::once("dfo-app").chain(s.split(' ')).map(String::from).collect::<Vec<_>>())
    }

    #[test]
    fn each_flag_names_its_place() {
        let d = args("--dungeon Daggerfall/Daggerfall").unwrap();
        assert_eq!(d.place, Some(Place::Dungeon { region: "Daggerfall".into(), location: "Daggerfall".into() }));
        assert!(args("--place Daggerfall/Daggerfall").unwrap().ground);
        assert!(!args("--town Daggerfall/Daggerfall").unwrap().ground);
        assert_eq!(args("--block N0000000.RDB").unwrap().place, Some(Place::Block { name: "N0000000.RDB".into() }));
        assert_eq!(args("--snapshot a.png --frames 30").unwrap().frames, 30);
        assert!(args("--block A.RDB --dungeon A/B").is_err(), "one place at a time");
        assert!(args("--dungeon Daggerfall").is_err());
        let i = args("--interior TVRNAS03.RMB:2").unwrap().place;
        assert_eq!(i, Some(Place::Interior { block: "TVRNAS03.RMB".into(), record: 2 }));
        assert!(args("--interior TVRNAS03.RMB").is_err());
        let p = args("--pose 1,2,3,90,0").unwrap().pose.unwrap();
        assert!((p.yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6 && p.eye == [1.0, 2.0, 3.0]);
    }
}
