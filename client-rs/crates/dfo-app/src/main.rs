//! The desktop window: a winit window with the dfo-render device on its surface and a free-fly camera.
//! `--snapshot <out.png>` renders one frame offscreen and exits (for headless checks).
//! `--block NAME.RDB|NAME.RMB` or `--town Region/Location` shows that ARENA2 block or town (ARENA2 from ARENA2_PATH)
//! instead of the demo; `--pose x,y,z,yaw,pitch` (metres, degrees) moves its start.
//!
//! It displays what its [`world::WorldSource`] hands it and sends intents only; no game rules live here.

mod block;
mod fly;
mod world;

use std::sync::Arc;
use std::time::Instant;

use block::BlockWorld;
use dfo_render::{wgpu, Camera, Gpu, Renderer, SkyPanorama};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use fly::Fly;
use world::{DemoWorld, WorldSource};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let result = world_from(&args).and_then(|(world, sky)| {
        match args.iter().position(|a| a == "--snapshot") {
            Some(i) => match args.get(i + 1) {
                Some(out) => snapshot(out, 960, 540, world, sky),
                None => Err("--snapshot needs an output path".into()),
            },
            None => run_window(world, sky),
        }
    });
    if let Err(e) = result {
        eprintln!("dfo-app: {e}");
        std::process::exit(1);
    }
}

/// A world to show and the sky it wants, when not the default.
type WorldAndSky = (Box<dyn WorldSource>, Option<SkyPanorama>);

/// The world to show: `--block NAME.RDB|NAME.RMB` or `--town Region/Location` from ARENA2, else the demo; and the
/// sky it wants, when not the default.
fn world_from(args: &[String]) -> Result<WorldAndSky, Box<dyn std::error::Error>> {
    for (flag, town) in [("--block", false), ("--town", true)] {
        if let Some(i) = args.iter().position(|a| a == flag) {
            let what = args
                .get(i + 1)
                .ok_or_else(|| format!("{flag} needs a value"))?;
            let mut world = BlockWorld::load(what, town)?;
            if let Some(pose) = args
                .iter()
                .position(|a| a == "--pose")
                .and_then(|i| args.get(i + 1))
            {
                world.set_pose(pose)?;
            }
            let sky = world.sky();
            return Ok((Box::new(world), sky));
        }
    }
    Ok((Box::new(DemoWorld::new()), None))
}

fn camera_at(world: &dyn WorldSource, aspect: f32) -> Camera {
    let (eye, yaw, pitch) = world.start_pose();
    Camera {
        eye,
        yaw,
        pitch,
        ..Camera::new(aspect)
    }
}

/// Take the source's new scene, if any, onto the renderer.
fn pull(world: &mut dyn WorldSource, gpu: &Gpu, renderer: &mut Renderer) -> Result<(), String> {
    if let Some(update) = world.poll() {
        for t in &update.textures {
            renderer.add_texture(
                gpu,
                t.key,
                t.width,
                t.height,
                &t.rgba,
                t.emission.as_deref(),
            );
        }
        renderer.load_scene(gpu, &update.scene)?;
    }
    Ok(())
}

fn snapshot(
    out: &str,
    w: u32,
    h: u32,
    mut world: Box<dyn WorldSource>,
    sky: Option<SkyPanorama>,
) -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, dfo_render::OFFSCREEN_FORMAT);
    if let Some(sky) = &sky {
        renderer.set_sky(&gpu, sky);
    }
    pull(world.as_mut(), &gpu, &mut renderer)?;
    let cam = camera_at(world.as_ref(), w as f32 / h as f32);
    let rgba = renderer.render_to_rgba(&gpu, w, h, &cam, &world.lighting());
    let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&rgba)?;
    println!("wrote {out} ({w}x{h}) on {}", gpu.adapter.get_info().name);
    Ok(())
}

fn run_window(
    world: Box<dyn WorldSource>,
    sky: Option<SkyPanorama>,
) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App {
        world,
        sky,
        state: None,
        error: None,
    };
    event_loop.run_app(&mut app)?;
    match app.error {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}

struct App {
    world: Box<dyn WorldSource>,
    sky: Option<SkyPanorama>,
    state: Option<Shown>,
    error: Option<String>,
}

/// Everything that lives with the window.
struct Shown {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    renderer: Renderer,
    fly: Fly,
    grabbed: bool,
    last: Instant,
}

impl App {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<Shown, String> {
        let window = Arc::new(
            el.create_window(Window::default_attributes().with_title("DFO Online"))
                .map_err(|e| e.to_string())?,
        );
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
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
        let mut renderer = Renderer::new(&gpu, config.format);
        if let Some(sky) = &self.sky {
            renderer.set_sky(&gpu, sky);
        }
        pull(self.world.as_mut(), &gpu, &mut renderer)?;
        let fly = Fly::new(camera_at(
            self.world.as_ref(),
            config.width as f32 / config.height as f32,
        ));
        Ok(Shown {
            window,
            surface,
            config,
            gpu,
            renderer,
            fly,
            grabbed: false,
            last: Instant::now(),
        })
    }
}

impl Shown {
    fn grab(&mut self, on: bool) {
        let mode = if on {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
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
    }

    fn draw(&mut self, world: &mut dyn WorldSource) -> Result<(), String> {
        pull(world, &self.gpu, &mut self.renderer)?;
        let now = Instant::now();
        self.fly.step((now - self.last).as_secs_f32().min(0.1));
        self.last = now;
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.gpu.device, &self.config);
                return Ok(());
            }
            _ => return Ok(()), // timeout or occluded: try the next frame
        };
        let view = frame.texture.create_view(&Default::default());
        self.renderer.render(
            &self.gpu,
            &view,
            self.config.width,
            self.config.height,
            &self.fly.cam,
            &world.lighting(),
        );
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
                s.fly.cam.aspect = size.width as f32 / size.height as f32;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => s.grab(true),
            WindowEvent::Focused(false) => s.grab(false),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        ..
                    },
                ..
            } => {
                if code == KeyCode::Escape && state == ElementState::Pressed {
                    if s.grabbed {
                        s.grab(false)
                    } else {
                        el.exit()
                    }
                } else {
                    s.fly.key(code, state == ElementState::Pressed);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = s.draw(self.world.as_mut()) {
                    self.error = Some(e);
                    el.exit();
                }
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _el: &ActiveEventLoop,
        _id: winit::event::DeviceId,
        event: DeviceEvent,
    ) {
        if let (Some(s), DeviceEvent::MouseMotion { delta }) = (self.state.as_mut(), event) {
            if s.grabbed {
                s.fly.look(delta.0, delta.1);
            }
        }
    }

    fn about_to_wait(&mut self, _el: &ActiveEventLoop) {
        if let Some(s) = &self.state {
            s.window.request_redraw();
        }
    }
}
