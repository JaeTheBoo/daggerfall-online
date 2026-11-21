//! The desktop client: a winit window running [`client::Client`]'s frame over a [`dfo_intent::WorldSource`].
//! Until the network thread's source lands, the offline viewer flies a place from ARENA2 (ARENA2_PATH):
//!
//! - `--place Region/Location` or `--place px,py`: the location's town on its map pixel's ground (a world pixel past
//!   the Bay: its bare ground);
//! - `--dungeon Region/Location` or `--dungeon px,py,kind`: the location's dungeon (past the Bay: the lair of MAPS
//!   location type `kind` on that pixel's lair cell);
//! - `--interior NAME.RMB:record`: a building's interior, by its block and its record in that block;
//! - `--town Region/Location`: the town's blocks alone; `--block NAME.RDB|NAME.RMB`: one block;
//! - nothing: a built-in demo scene, no game data needed.
//!
//! `--pose x,y,z,yaw,pitch` (metres, degrees) moves the start; `--snapshot <out.png>` renders offscreen after
//! `--frames N` frames of 1/60 s (default 0) and exits, for headless checks; `--walk` holds the forward key through
//! those frames (across a pixel's border, the stream builds the ring ahead). Build with `--features audio` for sound.
//! The window plays the start splash first (any key or click skips it), then the title and the start menu;
//! `--no-intro` leaves all three out; `--no-mobiles` leaves out the viewer's sample creatures.
//! `--screen <name>` with `--snapshot` draws that screen over the place (title,
//! menu, pause, inventory, charsheet, travelmap, automap, journal, notebook, spellbook, book, talk, controls,
//! settings, merchant, repair, hall, trade, guild, vendor, levelup, prompt, and loot: the pack with a body's loot
//! open); a screen the world opens is staged by the offline viewer first. The DFO windows take their own names (`panels::PanelId::NAMES`: chat, social, notice,
//! market, professions, heldmap, firmament, poieditor ...) and open over the offline samples; `hud` draws the HUD's
//! layers over the samples with no window up, `hudedit` the same with the HUD editor up.
//! `--skin classic|enhanced-plain|enhanced` picks the skin for the run, `--dress grimoire` the DFO Grimoire dress over Enhanced Plus. `--press x,y;x,y` presses the window up (window
//! pixels) before the shot.
//! `--online` signs in and plays: the sign-in form, the account's characters, then the picked one's place over the
//! relay and the game server (src/online). A session kept from an earlier run makes it the default; `--offline` keeps
//! the viewer. `DFO_RELAY` names another relay (a local one, `ws://127.0.0.1:...`).

mod audio;
mod bindings;
mod client;
mod doll;
mod exterior;
mod film;
mod host;
mod hosts;
mod hud;
mod input;
mod intro;
mod itemart;
mod junction;
#[allow(dead_code)] // land_view_read waits on the world host reading the radius (outdoor.rs keeps DFU's 3)
mod land_view;
// pkg-worldhosts: stood for the travel view, which dfo-app does not mount yet
#[allow(dead_code)]
mod map_places;
mod offline;
mod online;
mod outdoor;
#[allow(dead_code)] // no worn UI pack is chosen in the app yet; the classic art loaders ask PackArt once one is
mod pack_art;
mod panels;
mod places;
mod rate;
mod screenart;
mod screens;
mod sound;
mod sprites;
mod store;
mod world;

use std::sync::Arc;
use std::time::Instant;

use dfo_intent::{Intent, Place, Pose};
use dfo_render::{wgpu, Gpu};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use client::Client;
use film::{Door, FrontDoor};
use input::Button;
use intro::Intro;
use offline::OfflineViewer;
use screens::{Ctx, Screen};

/// What the command line asks for.
#[derive(Debug, Default, PartialEq)]
struct Args {
    place: Option<Place>,
    /// An exterior on its ground (`--place`), not alone (`--town`).
    ground: bool,
    pose: Option<Pose>,
    snapshot: Option<String>,
    frames: u32,
    /// `--walk`: the forward key held through the frames.
    walk: bool,
    /// travelview: `--overworld`: the travel view raised before the frames.
    overworld: bool,
    /// `--size WxH`: the snapshot's size (960x540 when absent), to match a JS shot.
    size: Option<(u32, u32)>,
    no_intro: bool,
    /// The offline viewer walks no sample creatures (for clean shots of a place).
    no_mobiles: bool,
    /// The screen `--snapshot` draws over the place.
    screen: Option<Screen>,
    /// The DFO window `--snapshot` draws over the place.
    panel: Option<panels::PanelId>,
    /// `--screen hud`: the HUD's layers over the samples.
    hud_layers: bool,
    /// `--screen hudedit`: the same with the HUD editor up and a piece moved.
    hud_edit: bool,
    /// `--screen frontdoor:<t>`: the front door's film frozen at score time t.
    front_door: Option<f64>,
    /// `--press x,y;x,y`: presses (window pixels) on the window up before the shot (a tab, a speaker's name).
    presses: Vec<(f64, f64)>,
    /// `--screen loot`: the pack with the sample body's loot open.
    loot: bool,
    /// `--screen mouse` / `joystick`: the Controls window with that popup up (true: the joystick's).
    pop: Option<bool>,
    /// `--screen enh:<name>`: one of dfo-ui-enhanced's sample screens (`goods-pack`, `menu-pause-system` ...).
    enh_shot: Option<String>,
    /// `--skin classic|enhanced-plain|enhanced`: the skin for this run.
    skin: Option<String>,
    /// `--dress grimoire|none`: the Plus dress for this run.
    dress: Option<String>,
    /// `--scene town|dungeon|sea|elite|wilds|gs`: a place with what the world frame's hosts show in it.
    scene: Option<String>,
    /// `--host newera`: an exterior host's offline sample (hosts/exterior; `combat` the combat hosts'), its word as the relay would give it.
    host: Option<String>,
    /// `--online` / `--offline`: the online build, or the viewer whatever is kept.
    online: bool,
    offline: bool,
}

/// The pixel of a place the command line names by `Region/Location`: off the world's grid, so it is found by its
/// names (places.rs, the Bay's own).
const NAMES_ONLY: i32 = dfo_intent::WORLD_PIXEL_SPAN;

fn parse(args: &[String]) -> Result<Args, String> {
    let value = |flag: &str| -> Result<Option<&str>, String> {
        match args.iter().position(|a| a == flag) {
            Some(i) => args.get(i + 1).map(|v| Some(v.as_str())).ok_or_else(|| format!("{flag} needs a value")),
            None => Ok(None),
        }
    };
    // `Region/Location`, or a world pixel and, for a dungeon, its kind: (px, py, kind, region, location).
    let named = |flag: &str, v: &str, kind: bool| -> Result<(i32, i32, u8, String, String), String> {
        if let Some((r, l)) = v.split_once('/') {
            return Ok((NAMES_ONLY, NAMES_ONLY, 0, r.to_owned(), l.to_owned()));
        }
        let usage = || format!("{flag} takes Region/Location or px,py{}", if kind { ",kind" } else { "" });
        let n: Vec<i32> = v.split(',').map(|p| p.trim().parse()).collect::<Result<_, _>>().map_err(|_| usage())?;
        match (&n[..], kind) {
            (&[px, py], false) => Ok((px, py, 0, String::new(), String::new())),
            (&[px, py, k], true) => Ok((px, py, u8::try_from(k).map_err(|_| usage())?, String::new(), String::new())),
            _ => Err(usage()),
        }
    };
    let mut out = Args::default();
    let mut places = 0;
    if let Some(v) = value("--block")? {
        out.place = Some(Place::Block { name: v.to_owned() });
        places += 1;
    }
    for (flag, ground) in [("--town", false), ("--place", true)] {
        if let Some(v) = value(flag)? {
            let (px, py, _, region, location) = named(flag, v, false)?;
            out.place = Some(Place::Exterior { px, py, region, location });
            out.ground = ground;
            places += 1;
        }
    }
    if let Some(v) = value("--dungeon")? {
        let (px, py, kind, region, location) = named("--dungeon", v, true)?;
        out.place = Some(Place::Dungeon { px, py, kind, region, location });
        places += 1;
    }
    if let Some(v) = value("--interior")? {
        let (block, record) = v.split_once(':').ok_or("--interior takes NAME.RMB:record")?;
        let record = record.parse().map_err(|e| format!("--interior: {e}"))?;
        out.place = Some(Place::Interior { block: block.to_owned(), record });
        places += 1;
    }
    if let Some(v) = value("--scene")? {
        // `--scene gs`: a dungeon, with the game server's first words routed through its hosts
        let (place, ground) = world::scenes::place(if v == "gs" { "dungeon" } else { v })
            .ok_or_else(|| format!("--scene takes one of {}, gs", world::scenes::NAMES.join(", ")))?;
        if v == "elite" {
            out.pose = Some(world::scenes::elite_entry());
        }
        if v == "hour" {
            out.pose = Some(hosts::dungeon::hour::hour_entry());
        }
        out.place = place;
        out.ground = ground;
        out.scene = Some(v.to_owned());
        places += 1;
    }
    if places > 1 {
        return Err("give one of --block, --town, --place, --dungeon, --interior, --scene".into());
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
    out.host = value("--host")?.map(str::to_owned);
    out.no_intro = args.iter().any(|a| a == "--no-intro");
    out.no_mobiles = args.iter().any(|a| a == "--no-mobiles");
    out.walk = args.iter().any(|a| a == "--walk");
    out.overworld = args.iter().any(|a| a == "--overworld");
    out.online = args.iter().any(|a| a == "--online");
    out.offline = args.iter().any(|a| a == "--offline");
    if let Some(v) = value("--screen")? {
        out.loot = v == "loot";
        out.pop = [("mouse", false), ("joystick", true)].into_iter().find(|(n, _)| *n == v).map(|(_, j)| j);
        out.screen = match (out.loot, out.pop) {
            (true, _) => Some(Screen::Inventory),
            (_, Some(_)) => Some(Screen::Controls),
            _ => Screen::from_name(v),
        };
        out.panel = panels::PanelId::from_name(v);
        out.hud_edit = v == "hudedit";
        out.hud_layers = v == "hud" || out.hud_edit;
        out.enh_shot = v.strip_prefix("enh:").map(str::to_owned);
        out.front_door = v.strip_prefix("frontdoor:").and_then(|t| t.parse().ok());
        let shot = out.enh_shot.is_some() || out.front_door.is_some();
        if out.screen.is_none() && out.panel.is_none() && !out.hud_layers && !shot {
            let mut names: Vec<&str> = Screen::NAMES.iter().map(|(n, _)| *n).collect();
            names.extend(panels::PanelId::NAMES.iter().map(|(n, _)| *n));
            names.extend(["hud", "hudedit", "loot", "mouse", "joystick", "enh:<sample screen>", "frontdoor:<t>"]);
            return Err(format!("--screen takes one of {}", names.join(", ")));
        }
    }
    if let Some(v) = value("--press")? {
        for p in v.split(';') {
            let xy = p.split_once(',').and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)));
            out.presses.push(xy.ok_or_else(|| format!("--press takes x,y;x,y, not {v}"))?);
        }
    }
    out.skin = value("--skin")?.map(str::to_owned);
    out.dress = value("--dress")?.map(str::to_owned);
    if let Some(t) = out.skin.as_deref().filter(|t| panels::Skin::parse(t).is_none()) {
        return Err(format!("--skin takes classic, enhanced-plain or enhanced, not {t}"));
    }
    if let Some(v) = value("--size")? {
        let wh = v.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
        out.size = Some(wh.ok_or_else(|| format!("--size takes WxH, not {v}"))?);
    }
    out.frames = value("--frames")?.map(|v| v.parse().map_err(|e| format!("--frames: {e}"))).transpose()?.unwrap_or(0);
    Ok(out)
}

fn main() {
    let raw: Vec<String> = std::env::args().collect();
    let result = parse(&raw).map_err(Into::into).and_then(|args| match &args.snapshot {
        Some(out) => {
            let (w, h) = args.size.unwrap_or((960, 540));
            snapshot(out, w, h, &args)
        }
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
    let v = OfflineViewer::new(args.place.clone(), start);
    if args.no_mobiles {
        v.without_mobiles()
    } else {
        v
    }
}

/// `--scene elite`: the hall no place of the world names, shown while the source names none. `--scene abyss`: the
/// Hollow's word its dungeon's end stands with, held before the dungeon is shown.
fn stage_hall(client: &mut Client, args: &Args) -> Result<(), String> {
    let wall_ms =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
    client.dungeon.abyss_word = (args.scene.as_deref() == Some("abyss")).then(|| hosts::dungeon::sample_word(wall_ms));
    if args.scene.as_deref() == Some("gs") {
        client.combat.feed.gs = hosts::combat::gs::GsFeed {
            mode: Some(dfo_net::gs_hosts::Mode::Dungeon),
            events: hosts::gs::GsDisplay::sample(),
            ..Default::default()
        };
    }
    if args.scene.as_deref() == Some("elite") {
        let arena2 = dfo_assets::arena2_path().ok_or("--scene elite needs ARENA2 (set ARENA2_PATH)")?;
        client.staged = Some(world::scenes::elite_hall(&arena2)?);
    }
    if args.scene.as_deref() == Some("hour") {
        let arena2 = dfo_assets::arena2_path().ok_or("--scene hour needs ARENA2 (set ARENA2_PATH)")?;
        client.staged = Some(hosts::dungeon::hour::hour_hall(&arena2)?);
        client.dungeon.hour = true;
    }
    Ok(())
}

/// `--scene`: what the world frame's hosts show, round where the eye stands after the place's first frame.
fn stage_scene(client: &mut Client, args: &Args) {
    if let Some(h) = &args.host {
        let wall =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64);
        client.hosts.stage(h, wall);
        client.combat.stage(h);
    }
    if let Some(name) = &args.scene {
        let eye = client.source.view().pose.eye.map(f64::from);
        client.world.scene = world::scenes::stage(name, eye, 0.0);
        if world::scenes::presses_follow(name) {
            client.follow_key();
        }
    }
}

fn snapshot(out: &str, w: u32, h: u32, args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Gpu::headless()?;
    let format = dfo_render::OFFSCREEN_FORMAT;
    let mut viewer = source(args);
    if let Some(s) = args.screen {
        viewer.stage(s);
    }
    if args.loot {
        viewer.stage_loot();
    }
    let mut client =
        Client::new(&gpu, format, Box::new(viewer), dfo_assets::arena2_path(), args.ground, w as f32 / h as f32);
    if let Some(t) = args.front_door {
        let a = dfo_assets::arena2_path().ok_or("the front door needs ARENA2 (its font)")?;
        let door = FrontDoor::frozen(&gpu, format, &a, client.audio.engine.clone(), t).ok_or("no FONT0003")?;
        let target = dfo_ui::gpu::offscreen_target(&gpu, w, h);
        door.draw(&gpu, &target.create_view(&Default::default()), w, h);
        let rgba = dfo_ui::gpu::read_rgba(&gpu, &target);
        let mut enc = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(out)?), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&rgba)?;
        println!("wrote {out} ({w}x{h}): the front door at {t} s");
        return Ok(());
    }
    client.skin_override = args.skin.clone();
    client.dress_override = args.dress.clone();
    stage_hall(&mut client, args)?;
    client.frame(&gpu, 0.0)?;
    stage_scene(&mut client, args);
    // Each frame is drawn as the window draws it: the hosts that step as the frame is drawn (the boats' sails, the
    // grass) see every frame's clock, not one leap at the end.
    let scratch = (args.frames > 0).then(|| dfo_ui::gpu::offscreen_target(&gpu, w, h));
    if args.walk {
        client.key(KeyCode::KeyW, true, false);
    }
    if args.overworld {
        client.travel_view_toggle();
    }
    for _ in 0..args.frames {
        client.frame(&gpu, 1.0 / 60.0)?;
        if let Some(t) = &scratch {
            client.draw(&gpu, &t.create_view(&Default::default()), w, h);
        }
    }
    if args.scene.is_some() {
        // A staged foe struck now, so the still shows its flash (a frame for the drop to be seen, one to draw it).
        world::scenes::strike(&mut client.world.scene);
        client.frame(&gpu, 1.0 / 60.0)?;
    }
    client.settle_ground(&gpu);
    // Under the Enhanced skins the map keys' screens are the held map (heldMapWorn), not the classic windows.
    let held = args.screen.and_then(|s| client.held_map(s));
    if let Some(screen) = args.screen.filter(|_| held.is_none()) {
        show(&gpu, &mut client, screen)?;
        if let Some(joy) = args.pop {
            client.screens.controls_pop(joy);
        }
        // Under the Enhanced skins the screen hands over to its twin, as it does in play.
        client.twins();
    }
    if let Some(name) = &args.enh_shot {
        client.panels.mount(Box::new(panels::enh::EnhPanel::shot(name)));
    }
    let panel = args.panel.or(held);
    if args.hud_edit {
        // The editor up, the compass moved down (clear of the sample invitation at the top) and the fatigue bar switched
        // off, as a player might leave them.
        let store = &mut client.screens.store;
        store.set(panels::hudedit::LOCKED, "False".into());
        store.set(panels::hudedit::LAYOUT, r#"{"compass":{"y":110,"s":1.3},"fatigue":{"off":true}}"#.into());
    }
    if panel.is_some() || args.hud_layers || args.enh_shot.is_some() {
        client.sample_feed(&gpu);
        let player = Ctx::of(&*client.source).player.clone();
        if let Some(id) = panel {
            let skin = client.skin();
            if !client.panels.open(id, skin, &player) {
                return Err(format!("the {} window did not open (its sample needs ARENA2)", id.name()).into());
            }
        }
        // A draw lays the window out (the firmament fits itself, the held map is made), then a second of frames
        // lets it settle (the held map is raised into view) before the shot.
        let target = dfo_ui::gpu::offscreen_target(&gpu, w, h);
        client.draw(&gpu, &target.create_view(&Default::default()), w, h);
        for &(x, y) in &args.presses {
            client.click(x, y, false);
            client.release(x, y, false);
            client.draw(&gpu, &target.create_view(&Default::default()), w, h);
        }
        if args.enh_shot.is_some() && client.panels.targets().is_empty() {
            return Err(format!(
                "no sample screen enh:{} (see dfo-ui-enhanced's enh example)",
                args.enh_shot.as_deref().unwrap_or("")
            )
            .into());
        }
        for _ in 0..60 {
            client.frame(&gpu, 1.0 / 60.0)?;
        }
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

/// Open `screen` as the game would: a talk by talking to the offline viewer, a book by reading its sample book.
fn show(gpu: &Gpu, client: &mut Client, screen: Screen) -> Result<(), String> {
    let ask = match screen {
        Screen::Talk => Some(Intent::Interact),
        Screen::Book => Some(Intent::UseItem { item: offline::BOOK_ITEM }),
        _ => None,
    };
    match ask {
        Some(i) => {
            client.input.push(i);
            client.frame(gpu, client::TICK)?;
        }
        // What the world opens (staged by the viewer) opened at the first frame.
        // (or its Enhanced twin, which it handed over to).
        None if client.screens.shown() == Some(screen) || client.panels.is_open() => {}
        None => {
            client.screens.open(screen, &Ctx::of(&*client.source));
        }
    }
    match client.screens.shown() {
        Some(s) if s == screen => Ok(()),
        None if client.panels.is_open() => Ok(()),
        _ => Err(format!("the {screen:?} screen did not open (it needs ARENA2)")),
    }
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
    /// The start splash while it plays: the world waits behind it.
    intro: Option<Intro>,
    /// The front door's film after the splash, until its title lands.
    door: Option<FrontDoor>,
    /// The score carried the title in: the first press on the title ducks it.
    duck: bool,
    /// A key or click since the last frame, to skip the splash.
    skip: bool,
    grabbed: bool,
    /// travelview: the travel view stood at the last event (its fall ends in the frame, so the cursor is taken back
    /// on the event after).
    overworld: bool,
    /// The pointer, window pixels, for the screens' clicks.
    cursor: (f64, f64),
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
        let a = &self.args;
        let online = !a.offline && a.snapshot.is_none() && (a.online || (a.place.is_none() && online::kept_session()));
        let front = online.then(online::front::Front::default);
        let world: Box<dyn online::AppSource> = match &front {
            Some(f) => Box::new(online::OnlineWorld::live(f.clone()).map_err(|e| format!("online: {e}"))?),
            None => Box::new(source(&self.args)),
        };
        let mut client = Client::new(
            &gpu,
            config.format,
            world,
            dfo_assets::arena2_path(),
            self.args.ground,
            config.width as f32 / config.height as f32,
        );
        client.front = front;
        // the online build's front is its sign-in form: no film or title before it. The splash plays before the
        // first online sign-in only (src/ui/intro/introScreen.js shows it until a session is kept), the form under it.
        // CLIENT-DECIDES: "first sign-in" is no kept session on this machine.
        let no_intro = self.args.no_intro || online;
        let first_online = online && !self.args.no_intro && !online::kept_session();
        let intro = match dfo_assets::arena2_path() {
            Some(a) if !no_intro || first_online => Intro::open(&gpu, config.format, &a, client.audio.engine.clone()),
            _ => None,
        };
        let door = match dfo_assets::arena2_path() {
            Some(a) if !no_intro => FrontDoor::open(&gpu, config.format, &a, client.audio.engine.clone(), None),
            _ => None,
        };
        // Behind the splash the first place loads at its first frame after it, not before it shows.
        // online the windows read the world's rows (online/mod.rs frame_hooks), never the viewer's samples
        if !online {
            client.sample_feed(&gpu);
        }
        client.skin_override = self.args.skin.clone();
        client.dress_override = self.args.dress.clone();
        stage_hall(&mut client, &self.args)?;
        if intro.is_none() && door.is_none() {
            client.frame(&gpu, 0.0)?;
            stage_scene(&mut client, &self.args);
        } else if door.is_none() && !online {
            // The title and the start menu follow the splash, as in the JS.
            client.screens.open(Screen::Title, &Ctx::of(&*client.source));
        }
        let cursor = (0.0, 0.0);
        Ok(Shown {
            window,
            surface,
            config,
            gpu,
            client,
            intro,
            door,
            duck: false,
            skip: false,
            grabbed: false,
            overworld: false,
            cursor,
            last: Instant::now(),
        })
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
        let dt = (now - self.last).as_secs_f64();
        self.last = now;
        if let Some(intro) = &mut self.intro {
            // A stall is not a leap here either: late audio blocks would all start at once.
            self.client.audio.advance(dt.min(client::MAX_DT));
            if !intro.frame(&self.gpu, std::mem::take(&mut self.skip)) {
                self.intro = None;
            }
        }
        if let (None, Some(door)) = (&self.intro, &mut self.door) {
            if !door.revealed() {
                self.client.audio.advance(dt.min(client::MAX_DT));
                if let Door::Reveal { duck } = door.frame(&self.gpu) {
                    self.duck = duck;
                    self.client.screens.open(Screen::Title, &Ctx::of(&*self.client.source));
                }
            }
        }
        let fading = self.door.as_ref().is_some_and(FrontDoor::revealed);
        // The world's frame runs from the front door's last frame on, so it is never drawn unloaded.
        if self.intro.is_none() && (self.door.is_none() || fading) {
            self.client.frame(&self.gpu, dt)?;
            // The score is the front door's and the menu's: a game chosen (no title or menu up) ends it.
            if !matches!(self.client.screens.shown(), Some(Screen::Title | Screen::Menu)) {
                if let Ok(mut e) = self.client.audio.engine.lock() {
                    e.stop_theme();
                }
            }
        }
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.gpu.device, &self.config);
                return Ok(());
            }
            _ => return Ok(()), // timeout or occluded: try the next frame
        };
        let view = frame.texture.create_view(&Default::default());
        let (w, h) = (self.config.width, self.config.height);
        match (&self.intro, &mut self.door) {
            (Some(intro), _) => intro.draw(&self.gpu, &view, w, h),
            (None, Some(door)) if door.revealed() => {
                // the title fades in over the held film (introScreen.js onReveal, DOORS_FADE_MS)
                self.client.draw(&self.gpu, &door.menu_target(&self.gpu, w, h), w, h);
                if door.draw_fading(&self.gpu, &view, w, h) {
                    self.door = None;
                }
            }
            (None, Some(door)) => door.draw(&self.gpu, &view, w, h),
            (None, None) => self.client.draw(&self.gpu, &view, w, h),
        }
        if std::mem::take(&mut self.client.shot_asked) && self.intro.is_none() && self.door.is_none() {
            // The surface cannot be read back: the frame is drawn again offscreen for the gallery.
            let (w, h) = (self.config.width, self.config.height);
            let target = dfo_ui::gpu::offscreen_target(&self.gpu, w, h);
            self.client.draw(&self.gpu, &target.create_view(&Default::default()), w, h);
            let rgba = dfo_ui::gpu::read_rgba(&self.gpu, &target);
            let place = self.client.place_name();
            let at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_millis() as f64);
            if self.client.shots.take(&rgba, w, h, &place, at).is_none() {
                eprintln!("dfo-app: the screenshot did not encode");
            }
        }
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
        if s.intro.is_some() {
            // While the splash plays a key or a click skips it, Escape too, and does nothing else.
            match event {
                WindowEvent::KeyboardInput {
                    event: KeyEvent { state: ElementState::Pressed, repeat: false, .. },
                    ..
                }
                | WindowEvent::MouseInput { state: ElementState::Pressed, .. } => {
                    s.skip = true;
                    return;
                }
                WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. } => return,
                _ => {}
            }
        } else if let Some(door) = s.door.as_mut() {
            // The front door takes every key and press while it stands.
            let (w, h) = (s.config.width as f64, s.config.height as f64);
            match &event {
                WindowEvent::KeyboardInput {
                    event: KeyEvent { state: ElementState::Pressed, repeat, logical_key, .. },
                    ..
                } => {
                    let name = match logical_key {
                        Key::Named(NamedKey::Escape) => "Escape",
                        Key::Named(NamedKey::Enter) => "Enter",
                        Key::Named(NamedKey::Space) => " ",
                        _ => "",
                    };
                    door.key(name, *repeat);
                    return;
                }
                WindowEvent::MouseInput { state: ElementState::Pressed, .. } => {
                    door.click(s.cursor.0, s.cursor.1, w, h);
                    return;
                }
                WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. } => return,
                WindowEvent::CursorMoved { position, .. } => s.cursor = (position.x, position.y),
                _ => {}
            }
        } else if s.duck
            && matches!(
                event,
                WindowEvent::KeyboardInput { event: KeyEvent { state: ElementState::Pressed, .. }, .. }
                    | WindowEvent::MouseInput { state: ElementState::Pressed, .. }
            )
        {
            s.duck = false;
            film::duck(&s.client.audio.engine);
        }
        // The sign-in form and the character pick take every key while they are up, and the mouse stays free.
        if let Some(front) = s.client.front.clone().filter(|f| f.lock().up()) {
            match &event {
                WindowEvent::KeyboardInput { event: k, .. } => {
                    if k.state == ElementState::Pressed && front.lock().winit_key(&k.logical_key, k.text.as_deref()) {
                        el.exit();
                    }
                    return;
                }
                WindowEvent::MouseInput { .. } => return,
                _ => {}
            }
        }
        let was_open = s.client.covered();
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                s.config.width = size.width;
                s.config.height = size.height;
                s.surface.configure(&s.gpu.device, &s.config);
            }
            WindowEvent::CursorMoved { position, .. } => {
                s.cursor = (position.x, position.y);
                s.client.pointer(position.x, position.y);
            }
            WindowEvent::CursorLeft { .. } => s.client.pointer_lost(),
            WindowEvent::Touch(t) => {
                let phase = match t.phase {
                    TouchPhase::Started => 0,
                    TouchPhase::Moved => 1,
                    TouchPhase::Ended => 2,
                    TouchPhase::Cancelled => 3,
                };
                s.client.touch(phase, t.id, t.location.x, t.location.y);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => -y as f64,
                    // A notch is the browser's 40 pixels.
                    MouseScrollDelta::PixelDelta(p) => -p.y / 40.0,
                };
                s.client.wheel(dy);
            }
            // pkg-staff input: the open POI editor frees the cursor; its left, middle and right presses are the editor's
            WindowEvent::MouseInput { state, button, .. } if !was_open && s.client.staff_editor_open() => {
                if s.grabbed {
                    s.grab(false);
                }
                let b = match button {
                    MouseButton::Left => 0,
                    MouseButton::Middle => 1,
                    MouseButton::Right => 2,
                    _ => return,
                };
                s.client.staff_button(b, state == ElementState::Pressed);
            }
            // travelview: the Overworld frees the cursor; a press drags its orbit, a still one is a click on it
            WindowEvent::MouseInput { state, .. } if !was_open && s.client.travel_view.active() => {
                s.client.travel_view.button(state == ElementState::Pressed, s.cursor.0, s.cursor.1);
            }
            WindowEvent::MouseInput { state, button, .. } if was_open => {
                // A screen takes the presses; the game sees only the releases, so no button stays down.
                if state == ElementState::Pressed {
                    s.client.click(s.cursor.0, s.cursor.1, button == MouseButton::Right);
                } else {
                    s.client.release(s.cursor.0, s.cursor.1, button == MouseButton::Right);
                    s.client.button(Button::Mouse(button), false);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                // The first click captures the mouse; once captured, clicks are the bound actions.
                if !s.grabbed {
                    if state == ElementState::Pressed {
                        s.grab(true);
                    }
                } else {
                    s.client.button(Button::Mouse(button), state == ElementState::Pressed);
                }
            }
            WindowEvent::Focused(false) => s.grab(false),
            // The OS's key repeat reaches the screens (a held arrow pages a book), never the game.
            WindowEvent::KeyboardInput {
                event: KeyEvent { physical_key: PhysicalKey::Code(code), state, repeat, .. },
                ..
            } => {
                let down = state == ElementState::Pressed;
                // Without ARENA2 there is no pause window: Escape frees the mouse, then quits.
                if !s.client.key(code, down, repeat) && code == KeyCode::Escape && down && !repeat {
                    if s.grabbed {
                        s.grab(false)
                    } else {
                        el.exit()
                    }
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
        // A screen frees the mouse while it is up; closing it captures the mouse again, as the JS relocks it.
        let open = s.client.covered();
        // travelview: the Overworld frees the cursor as a screen does, and its fall gives it back
        let overworld = s.client.travel_view.active();
        if (open || overworld) && s.grabbed {
            s.grab(false);
        } else if (was_open || s.overworld) && !open && !overworld && s.window.has_focus() {
            s.grab(true);
        }
        s.overworld = overworld;
        if s.client.screens.quit {
            el.exit();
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
        let (region, location) = ("Daggerfall".to_owned(), "Daggerfall".to_owned());
        let names = Place::Dungeon { px: NAMES_ONLY, py: NAMES_ONLY, kind: 0, region, location };
        assert_eq!(d.place, Some(names));
        let lair = args("--dungeon -300,250,7").unwrap().place;
        assert_eq!(lair, Some(Place::Dungeon { px: -300, py: 250, kind: 7, region: "".into(), location: "".into() }));
        let past = args("--place -300,250").unwrap().place.unwrap();
        assert_eq!(past.pixel(), Some((-300, 250)));
        assert!(args("--dungeon -300,250").is_err() && args("--place 1,2,3").is_err());
        assert!(args("--no-intro").unwrap().no_intro && !args("--block A.RDB").unwrap().no_intro);
        assert!(args("--no-mobiles").unwrap().no_mobiles && !args("--no-intro").unwrap().no_mobiles);
        assert!(args("--snapshot a.png --frames 9 --walk").unwrap().walk && !args("--frames 9").unwrap().walk);
        assert!(args("--place Daggerfall/Daggerfall").unwrap().ground);
        assert!(!args("--town Daggerfall/Daggerfall").unwrap().ground);
        assert_eq!(args("--block N0000000.RDB").unwrap().place, Some(Place::Block { name: "N0000000.RDB".into() }));
        assert_eq!(args("--snapshot a.png --frames 30").unwrap().frames, 30);
        assert!(args("--block A.RDB --dungeon A/B").is_err(), "one place at a time");
        assert!(args("--dungeon Daggerfall").is_err());
        let i = args("--interior TVRNAS03.RMB:2").unwrap().place;
        assert_eq!(i, Some(Place::Interior { block: "TVRNAS03.RMB".into(), record: 2 }));
        assert!(args("--interior TVRNAS03.RMB").is_err());
        assert_eq!(args("--snapshot a.png --screen inventory").unwrap().screen, Some(Screen::Inventory));
        assert!(args("--screen nope").is_err());
        let p = args("--pose 1,2,3,90,0").unwrap().pose.unwrap();
        assert!((p.yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6 && p.eye == [1.0, 2.0, 3.0]);
    }
}
