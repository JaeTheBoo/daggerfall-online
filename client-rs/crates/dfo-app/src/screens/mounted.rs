//! The full-screen widgets the classic screens never built, mounted on the world's word that opens each in the JS:
//! blood on a hard hit (src/ui/bloodScreen.js), the death veil at health none (src/ui/deathScreen.js), the prison
//! days at the prison door (src/ui/prisonScreen.js), the loading screen over a place move (src/ui/loadingScreen.js)
//! and the classic loot panel on a loot arrival (src/ui/classicLootPanel.js). The widgets are dfo-ui-frame's and
//! dfo-ui-cards'; this only feeds and draws them over the world, under the windows.

pub mod blood_art;
pub mod boxes;
pub mod doors;
pub mod load_classic;
pub mod loot_pick;
pub mod maker;
pub mod pixel_ground;
pub mod widgets;

use boxes::{BoxAnswer, DecisionBox, InputBox};
use dfo_intent::{Event, Hud, Intent, Player};
use dfo_ui::native::native_metrics;
use dfo_ui::text::{shadow_text, Font, Label};
use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_cards::daedra::{DaedraAct, DaedraSummoned, Token};
use dfo_ui_cards::loot_panel::{draw_loot_panel, LootFrame, LootRow};
use dfo_ui_cards::page_window::{page_view, PageRequest, PageWindow};
use dfo_ui_frame::blood::{screen_drops, BloodScreen};
use dfo_ui_frame::loading::{tip_at, Loading};
use dfo_ui_frame::prison::{PrisonOut, PrisonScreen};

/// How long a loot arrival's panel stays up, s, where no pile is under the crosshair.
const LOOT_HOLD: f64 = 4.0;
/// The door name the world opens the prison at (`Player::door`).
pub const PRISON_DOOR: &str = "prison";
/// The death screen's words (deathScreen.js `death.title`).
const DEATH_TITLE: &str = "YOU HAVE DIED";
/// `DEATH_TIME_BEFORE_RESET`, `DEATH_FADE_DURATION` (playerDeath.js).
const DEATH_TIME_BEFORE_RESET: f64 = 3.0;
const DEATH_FADE_DURATION: f64 = 2.0;
/// `DEATH_AUTO_RISE_S`: online the screen rises on its own after this; Enter rises at once (`DEATH_RISE_MIN_S` 0).
const DEATH_AUTO_RISE_S: f64 = 10.0;
/// `DIM`: the hint's ink.
const DEATH_DIM: [f64; 4] = [0.5, 0.5, 0.45, 1.0];

/// The death screen's sequence (deathScreen.js DeathScreen over playerDeath.js PlayerDeathSequence): the fade over
/// two seconds, then classic offline DFU's reset three seconds in; online the hold is the screen's own, risen at
/// DEATH_AUTO_RISE_S or on Enter.
#[derive(Debug, Clone, Default)]
struct Death {
    /// The sequence's clock (`sequence.elapsed`), held short of its reset while the screen holds it.
    elapsed: f64,
    /// The screen's own clock online (`clock`).
    clock: f64,
    online: bool,
    /// The reset ran: the rise or the end was asked.
    reset: bool,
    /// DEATH3: the enhanced skin's fall backwards, in place of DFU's sink (taken as the death began).
    fall: bool,
    /// The pitch the player had as the fall began, eased toward the sky from there (`_view`).
    pitch_from: Option<f32>,
}

/// deathScreen.js FALL_REST_EYE: the eye of a body lying on its back, metres.
const FALL_REST_EYE: f64 = 0.25;
/// FALL_TIME: seconds from standing to the ground.
const FALL_TIME: f64 = 0.75;
/// FALL_LOOK_UP: radians of pitch at rest.
const FALL_LOOK_UP: f64 = 1.3;
/// FALL_LOOK_TIME: the head tips back a beat slower than the body drops.
const FALL_LOOK_TIME: f64 = 1.25;

/// deathScreen.js `fallCurve(elapsed)`: the fall's share of its drop, and the look's toward the sky.
fn fall_curve(elapsed: f64) -> (f64, f64) {
    let e = elapsed.max(0.0);
    let p = (e / FALL_TIME).clamp(0.0, 1.0);
    let mut drop = p * p;
    let after = e - FALL_TIME;
    if after > 0.0 && after < 0.28 {
        drop -= 0.07 * (after / 0.28 * std::f64::consts::PI).sin();
    }
    let q = (e / FALL_LOOK_TIME).clamp(0.0, 1.0);
    let mut look = 1.0 - (1.0 - q).powi(3);
    if after > 0.0 && after < 0.35 {
        look += 0.06 * (after / 0.35 * std::f64::consts::PI).sin();
    }
    (drop, look)
}

impl Death {
    fn fade(&self) -> f64 {
        (self.elapsed / DEATH_FADE_DURATION).min(1.0)
    }

    /// `drop`: how far the eye has gone down, metres. The classic sinks at DEATH_FALL_SPEED to a quarter of the
    /// capsule below the feet (playerDeath.js); the enhanced falls backwards to lie on the ground.
    fn drop(&self) -> f64 {
        use dfo_scene::build::EYE_HEIGHT;
        // playerDeath.js DEATH_FALL_SPEED, and deathCameraTarget(CAPSULE_HEIGHT): a quarter capsule below the feet
        const DEATH_FALL_SPEED: f64 = 2.5;
        const CAPSULE_HEIGHT: f64 = 1.8;
        let death_camera_target = |h: f64| h - h * 1.25;
        if self.fall {
            return fall_curve(self.elapsed).0 * (EYE_HEIGHT - FALL_REST_EYE).max(0.0);
        }
        (DEATH_FALL_SPEED * self.elapsed).min(EYE_HEIGHT - death_camera_target(CAPSULE_HEIGHT))
    }

    /// `tiltView(cam)`: the fall's pitch from the one the player had; None on the classic skin or once reset.
    fn tilt(&mut self, pitch: f32) -> Option<f32> {
        if !self.fall || self.reset {
            return None;
        }
        let from = f64::from(*self.pitch_from.get_or_insert(pitch));
        let look = fall_curve(self.elapsed).1;
        Some((from + (FALL_LOOK_UP - from) * look) as f32)
    }

    /// `tick(dt)`: true on the frame the reset is due.
    fn tick(&mut self, dt: f64) -> bool {
        if self.reset {
            return false;
        }
        if !self.online {
            self.elapsed += dt;
            self.reset = self.elapsed > DEATH_TIME_BEFORE_RESET;
            return self.reset;
        }
        self.clock += dt.max(0.0);
        if self.clock >= DEATH_AUTO_RISE_S {
            self.reset = true;
            return true;
        }
        self.elapsed += dt.max(0.0).min(DEATH_TIME_BEFORE_RESET - 1e-3 - self.elapsed).max(0.0);
        false
    }

    /// `respawnIn`: whole seconds left online.
    fn respawn_in(&self) -> Option<u32> {
        self.online.then(|| (DEATH_AUTO_RISE_S - self.clock).ceil().max(0.0) as u32)
    }

    /// The hint under the title: online the hold said out loud, offline the keys.
    fn hint(&self) -> String {
        match self.respawn_in() {
            Some(n) => format!("RISING IN {n}   ENTER now"),
            None => "ENTER end   F11 load".into(),
        }
    }
}

/// What the mounted widgets hand back to the client.
#[derive(Debug, Clone, PartialEq)]
pub enum MountOut {
    /// The prison sentence was served (prisonScreen.js `onServed`): the days.
    Served(i64),
}

/// A modal widget the world opens at a door (`Player::door`), with its keys.
enum Modal {
    /// `daedra`: src/ui/daedraSummonedWindow.js.
    Daedra(DaedraSummoned),
    /// `page`: src/ui/pageWindow.js.
    Page(PageWindow),
    /// `decision`: src/ui/decisionBox.js.
    Decision(DecisionBox),
    /// `input`: src/ui/inputMessageBox.js.
    Input(InputBox),
    /// `loadclassic`: src/ui/loadClassicWindow.js.
    Load(load_classic::LoadClassic),
    /// The tavern, the leveling question, the virtue level-up, the chapter's roll.
    Door(doors::DoorWindow),
}

/// The door names the modals open at.
pub const DAEDRA_DOOR: &str = "daedra";
pub const PAGE_DOOR: &str = "page";
pub const DECISION_DOOR: &str = "decision";
pub const INPUT_DOOR: &str = "input";
pub const LOAD_DOOR: &str = "loadclassic";

#[derive(Default)]
pub struct Mounted {
    modal: Option<(String, Modal)>,
    /// The intents the modals' answers send.
    pub intents: Vec<Intent>,
    blood: BloodScreen,
    last_health: Option<f32>,
    /// Since when health has been none (s on the mount clock).
    dead_since: Option<f64>,
    death: Option<Death>,
    /// The world plays online (the client's front is up): the death holds and rises rather than ending the run.
    pub online: bool,
    /// The Enhanced skins are on: the death's face is the enhanced one (panels draw it).
    pub enhanced: bool,
    /// The daedra's words went to the Enhanced skins' ported window, which answers for it.
    daedra_ported: bool,
    /// The place a move is bound for, or the one stood in (loadingScreen.js `loadingPlaceOf`): the screen's place line.
    pub place: String,
    /// The loading screen's faces (the `--data` face at 44, 15 and 14 px), once rasterised.
    loading_faces: Option<[dfo_ui_enhanced::webfont::WebFace; 3]>,
    /// The screenshot the screen lays under its plate (shotGallery.js loadingShot): its picture since when, and its
    /// caption; and one handed over and not yet uploaded.
    shot: Option<(dfo_ui_frame::loading::Still, f64, String)>,
    shot_waiting: Option<(Vec<u8>, String)>,
    /// The screen up now has asked the gallery for its picture (once a screen).
    shot_asked: bool,
    prison: Option<PrisonScreen>,
    loading: Option<Loading>,
    loot: Option<(LootFrame, f64)>,
    clock: f64,
    seed: u64,
    /// The screen last drawn on, pixels.
    size: (f64, f64),
    /// The classic widgets opened by a key or a door (widgets.rs).
    pub widgets: widgets::Widgets,
    art: Option<widgets::WidgetArt>,
    /// The blood atlas's texture and its spatter cells (bloodArt.js), once made.
    blood_art: Option<(dfo_ui::TexId, Vec<[f64; 4]>)>,
    /// The loading screen's floor, the menu's pixel night (pixelGround.js), drawn once per window size: the size
    /// it was drawn for, and the size the screen stands at now.
    ground: Option<(dfo_ui::TexId, (f64, f64))>,
    ground_want: (f64, f64),
    /// The pile under the crosshair this frame (classicLootFrame): its body's key and frame, over a loot arrival's.
    pub pile: Option<(u64, LootFrame)>,
    /// The place a move is bound for is a building's inside: its load is the hotbar's ring (interiorLoadMark.js).
    pub interior_door: bool,
    interior: dfo_ui_hud::interior_load::InteriorLoad,
    /// The place stood in, once loaded, was a building's inside.
    inside: bool,
    /// The pile row the activate key took (the quick door's take), for the client to ask of the body.
    pub pile_take: Option<(u64, usize)>,
    /// The pile's lit row and the body it was lit on (quickLoot.js's selection, moved by the wheel).
    pile_lit: (u64, usize),
}

impl Mounted {
    pub fn new() -> Mounted {
        Mounted { loading: Some(Loading::new(false)), seed: 0x9e37_79b9_7f4a_7c15, ..Mounted::default() }
    }

    fn roll(&mut self) -> f64 {
        // xorshift; CLIENT-DECIDES: the drops' places are paint only.
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The world's vitals and doors this frame (bloodScreen.js `spatter` on a hit's share of the health; deathScreen.js
    /// `show` at health none; prisonScreen.js at the prison door).
    pub fn watch(&mut self, hud: &Hud, player: Option<&Player>, busy: bool) {
        let (now, most) = hud.health;
        if let Some(was) = self.last_health {
            if now < was && most > 0.0 {
                let share = f64::from((was - now) / most);
                if screen_drops(share) > 0 {
                    let mut seed = self.seed;
                    let mut rng = || {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        (seed >> 11) as f64 / (1u64 << 53) as f64
                    };
                    // bloodScreen.js spatter: each drop's cell picked from the atlas with the same roll (`pickCell`)
                    match self.blood_art.as_ref().map(|a| a.1.clone()) {
                        Some(cells) => {
                            let mut pick = |r: &mut dyn FnMut() -> f64| blood_art::pick_cell(&cells, r);
                            self.blood.spatter(share, &mut rng, Some(&mut pick));
                        }
                        None => {
                            self.blood.spatter(share, &mut rng, None);
                        }
                    }
                    self.seed = seed;
                    self.roll();
                }
            }
        }
        if now <= 0.0 && most > 0.0 {
            self.dead_since.get_or_insert(self.clock);
            let online = self.online;
            let fall = self.enhanced;
            self.death.get_or_insert_with(|| Death { online, fall, ..Death::default() });
        } else {
            self.dead_since = None;
            self.death = None;
            if now > 0.0 && self.last_health.is_some_and(|w| w <= 0.0) {
                self.blood.clear();
            }
        }
        self.last_health = Some(now);
        let at_prison = player.and_then(|p| p.door.as_deref()) == Some(PRISON_DOOR);
        match (&self.prison, at_prison) {
            // the verdict's days (prison_days); a door with none shows one day
            (None, true) => {
                let days = player.and_then(|p| p.prison_days).unwrap_or(1).max(1);
                self.prison = Some(PrisonScreen::new(days, None));
            }
            (Some(_), false) => self.prison = None,
            _ => {}
        }
        let door = player.and_then(|p| p.door.clone());
        self.widgets.door(door.as_deref(), player);
        self.widgets.spell_points(hud.magicka.1);
        if self.modal.as_ref().map(|(d, _)| d) != door.as_ref() {
            // the rows the door carries (Player.door_rows), else the prompt's
            // shortcut: no realm answer writes a daedra offer's or a shown page's rows yet; upgrade as each opener
            // is ported.
            let rows: Vec<String> = match player {
                Some(p) if !p.door_rows.is_empty() => p.door_rows.clone(),
                _ => player.and_then(|p| p.prompt.as_ref()).map(|q| q.rows.clone()).unwrap_or_default(),
            };
            self.daedra_ported = false;
            self.modal = match door.as_deref() {
                Some(DAEDRA_DOOR) => {
                    let t: Vec<Token> = rows.into_iter().flat_map(|r| [Token::Text(r), Token::Break]).collect();
                    Some((DAEDRA_DOOR.into(), Modal::Daedra(DaedraSummoned::new(&t))))
                }
                Some(PAGE_DOOR) => {
                    let v = page_view(None, None, rows, false, true);
                    Some((PAGE_DOOR.into(), Modal::Page(PageWindow::new("", v))))
                }
                Some(DECISION_DOOR) => {
                    let ok = player.and_then(|p| p.prompt.as_ref()).is_some_and(|q| !q.yes_no);
                    Some((DECISION_DOOR.into(), Modal::Decision(DecisionBox::new(rows, ok))))
                }
                // courtHeld.js's plea and defence boxes, on the rows the court's answer wrote
                Some(d @ (crate::online::court::COURT_DOOR | crate::online::court::DEFENCE_DOOR)) => {
                    let rows = player.map(|p| p.door_rows.clone()).unwrap_or_default();
                    Some((d.into(), Modal::Decision(DecisionBox::new(rows, false))))
                }
                Some(INPUT_DOOR) => {
                    let b = InputBox::new(rows, "", "", boxes::DEFAULT_INPUT_MAX, false);
                    Some((INPUT_DOOR.into(), Modal::Input(b)))
                }
                Some(LOAD_DOOR) => {
                    let slots = rows.into_iter().map(|r| Some(r).filter(|r| !r.is_empty())).collect();
                    Some((LOAD_DOOR.into(), Modal::Load(load_classic::LoadClassic::new(slots))))
                }
                Some(d) => doors::open(d, player).map(|w| (d.to_string(), Modal::Door(w))),
                None => None,
            };
        }
        let now_ms = self.clock * 1000.0;
        // interiorLoadMark.js: a building's door loads under a ring over the hotbar, the full screen aside
        // ...going in or coming out: the place stood in before the move was a building's inside too
        if busy && (self.interior_door || self.inside) && !self.interior.on() {
            self.interior.mark(true, now_ms);
        }
        if !busy {
            self.inside = self.interior_door;
        }
        self.interior.sync(busy);
        let busy = busy && !self.interior.aside();
        if let Some(l) = self.loading.as_mut() {
            l.sync(now_ms, busy, &self.place, "Loading");
            if !l.shown() && !l.held() {
                (self.shot, self.shot_waiting, self.shot_asked) = (None, None, false);
            }
        }
    }

    /// A key's down edge (`code` the JS's `e.code`): true when a modal took it.
    pub fn key(&mut self, code: &str, ch: Option<char>) -> bool {
        // deathScreen.js input('confirm'): Enter ends the run offline, rises at once online
        if let Some(d) = self.death.as_mut().filter(|d| !d.reset) {
            if code == "Enter" || code == "NumpadEnter" {
                d.reset = true;
                self.death_reset();
            }
            // the screen holds the top: no other window takes a key under it but the quickload (its F11 hint)
            return code != "F11";
        }
        if self.daedra_ported && matches!(self.modal, Some((_, Modal::Daedra(_)))) {
            return false;
        }
        let Some((door, m)) = self.modal.as_mut() else { return false };
        let ask = |verb: &str, args: Vec<String>| crate::panels::ask_named(door, verb, args);
        match m {
            Modal::Daedra(d) => match d.key(code) {
                Some(DaedraAct::Answer(yes)) => self.intents.push(ask("Answer", vec![yes.to_string()])),
                Some(DaedraAct::Close) => self.intents.push(ask("Close", Vec::new())),
                None => {}
            },
            Modal::Decision(b) => {
                if let Some(a) = b.key(code) {
                    self.intents.push(box_intent(door, a));
                }
            }
            Modal::Input(b) => {
                if let Some(a) = b.key(code, ch) {
                    self.intents.push(box_intent(door, a));
                }
            }
            Modal::Load(_) if code == "Escape" => self.intents.push(crate::panels::ask_named(door, "Exit", Vec::new())),
            Modal::Load(_) => {}
            Modal::Door(w) => {
                let out = w.key(door, code);
                self.intents.extend(out);
            }
            Modal::Page(p) => match p.key(code) {
                Some(PageRequest::Keep) => self.intents.push(ask("Keep", Vec::new())),
                Some(PageRequest::Close) => self.intents.push(ask("Close", Vec::new())),
                None => {}
            },
        }
        true
    }

    /// The widgets' pictures, read once on the first draw with ARENA2 at hand.
    pub fn load_art(
        &mut self,
        gpu: &dfo_render::Gpu,
        ui: &mut dfo_ui::gpu::UiRenderer,
        arena2: Option<&std::path::Path>,
    ) {
        if self.art.is_none() {
            self.art = Some(arena2.map(|a| widgets::WidgetArt::load(gpu, ui, a)).unwrap_or_default());
        }
        if self.loading_faces.is_none() {
            let mut face = |px: f64| {
                let r = dfo_ui_enhanced::webfont::rasterise(px, 500);
                let tex = ui.upload(gpu, r.atlas.width, r.atlas.height, &r.atlas.rgba);
                r.face(tex, 0.0)
            };
            self.loading_faces = Some([face(44.0), face(15.0), face(14.0)]);
        }
        if let Some((blob, caption)) = self.shot_waiting.take() {
            if let Some((w, h, rgba)) = decode_png(&blob) {
                let still =
                    dfo_ui_frame::loading::Still { tex: ui.upload(gpu, w, h, &rgba), w: f64::from(w), h: f64::from(h) };
                self.shot = Some((still, self.clock * 1000.0, caption));
            }
        }
        // groundFor: drawn again only when the window's size moved, while a loading screen stands
        let want = self.ground_want;
        if self.loading.is_some() && want.0 > 0.0 && self.ground.is_none_or(|g| g.1 != want) {
            // shortcut: a size's texture is not freed when the next is drawn (the renderer frees none); a resize
            // during a load is rare, upgrade with the renderer's texture free
            let (gw, gh, rgba) = pixel_ground::draw(want.0, want.1, 0.0);
            self.ground = Some((ui.upload(gpu, gw, gh, &rgba), want));
        }
        if self.blood_art.is_none() {
            let a = blood_art::build();
            self.blood_art = Some((ui.upload(gpu, a.width, a.height, &a.rgba), a.spatter));
        }
    }

    /// A key down or up for the classic widgets, `actions` the key's bindings: the UseMagicItem key opens the
    /// use-magic-item window (src/ui/input.js `case 'UseMagicItem'`). True when a widget took it.
    pub fn widget_key(
        &mut self,
        code: &str,
        ch: Option<char>,
        down: bool,
        actions: &[&str],
        p: Option<&Player>,
    ) -> bool {
        let closes = code == "Escape" || actions.contains(&"UseMagicItem");
        if let Some(out) = self.widgets.key(code, ch, down, closes) {
            self.intents.extend(out);
            return true;
        }
        // the quick door: the activate key takes the pile's lit row (the first), one piece of its stack
        if down && self.modal.is_none() && actions.contains(&"ActivateCenterObject") {
            if let Some((key, _)) = &self.pile {
                self.pile_take = Some((*key, self.lit_row()));
                return true;
            }
        }
        if down && self.modal.is_none() && actions.contains(&"UseMagicItem") {
            if let Some(p) = p {
                self.widgets.open_magic(p);
                return self.widgets.is_open();
            }
        }
        false
    }

    /// A press at window pixels `(x, y)` for the classic widgets: true when one is up.
    pub fn widget_click(&mut self, x: f64, y: f64, font: &Font) -> bool {
        if !self.widgets.is_open() {
            return false;
        }
        let n = native_metrics(self.size.0, self.size.1);
        let (vx, vy) = ((x - n.ox) / n.s, (y - n.oy) / n.s);
        if let Some(out) = self.widgets.click(font, vx, vy, self.clock) {
            self.intents.extend(out);
        }
        true
    }

    /// A press at window pixels `(x, y)` on a `w` x `h` screen: true when a modal took it.
    pub fn click(&mut self, x: f64, y: f64) -> bool {
        let (w, h) = self.size;
        if self.daedra_ported && matches!(self.modal, Some((_, Modal::Daedra(_)))) {
            return false;
        }
        let Some((door, m)) = self.modal.as_mut() else { return false };
        let n = native_metrics(w, h);
        let (vx, vy) = ((x - n.ox) / n.s, (y - n.oy) / n.s);
        let a = match m {
            Modal::Decision(b) => b.click(vx, vy).map(|a| box_intent(door, a)),
            Modal::Page(p) => p.click(vx, vy).map(|r| {
                let verb = if r == PageRequest::Keep { "Keep" } else { "Close" };
                crate::panels::ask_named(door, verb, Vec::new())
            }),
            Modal::Daedra(d) => d.click().map(|a| match a {
                DaedraAct::Answer(y) => crate::panels::ask_named(door, "Answer", vec![y.to_string()]),
                DaedraAct::Close => crate::panels::ask_named(door, "Close", Vec::new()),
            }),
            Modal::Input(_) => None,
            Modal::Door(w) => {
                let out = w.click(door, vx, vy);
                self.intents.extend(out);
                None
            }
            Modal::Load(l) => l.click(vx, vy, false).map(|a| match a {
                load_classic::LoadAct::Select(i) => crate::panels::ask_named(door, "Select", vec![i.to_string()]),
                load_classic::LoadAct::Load(i) => crate::panels::ask_named(door, "Load", vec![i.to_string()]),
                load_classic::LoadAct::Exit => crate::panels::ask_named(door, "Exit", Vec::new()),
            }),
        };
        self.intents.extend(a);
        true
    }

    /// A world event: a loot arrival puts the classic loot panel up (classicLootPanel.js `show`).
    pub fn event(&mut self, e: &Event) {
        if let Event::Loot(list) = e {
            let rows =
                list.iter().map(|a| LootRow { name: a.name.clone(), stack: a.count.max(1), mine: true }).collect();
            let frame = LootFrame { title: "Loot".into(), rows, above: 0, rest: 0 };
            self.loot = Some((frame, self.clock + LOOT_HOLD));
        }
    }

    pub fn frame(&mut self, dt: f64) -> Option<MountOut> {
        self.clock += dt;
        self.blood.tick(dt);
        if self.death.as_mut().is_some_and(|d| d.tick(dt)) {
            self.death_reset();
        }
        if let Some((_, Modal::Daedra(d))) = self.modal.as_mut() {
            d.tick(dt);
        }
        if self.loot.as_ref().is_some_and(|(_, until)| self.clock >= *until) {
            self.loot = None;
        }
        if let Some(l) = self.loading.as_mut() {
            l.tick(self.clock * 1000.0);
        }
        self.prison.as_mut().and_then(|p| p.tick(dt, false)).map(|PrisonOut::Served(d)| MountOut::Served(d))
    }

    /// Whether the loading screen up wants its screenshot (`loadingMode() === 'shots'`, asked once a screen).
    pub fn wants_shot(&self) -> bool {
        !self.shot_asked && self.loading.as_ref().is_some_and(|l| l.shown())
    }

    /// The gallery's pick for the screen (`loadingShot`): its picture and its caption (`shotCaption`), or none.
    pub fn offer_shot(&mut self, shot: Option<dfo_ui_frame::gallery::ShotRecord>) {
        self.shot_asked = true;
        self.shot_waiting = shot.filter(|s| !s.blob.is_empty()).map(|s| {
            let caption = shot_caption(&s.place, s.at);
            (s.blob, caption)
        });
    }

    /// The daedra's words for the Enhanced skins' ported window, once a summoning; from then on that window answers.
    pub fn take_daedra(&mut self) -> Option<DaedraSummoned> {
        match &self.modal {
            Some((_, Modal::Daedra(d))) if self.enhanced && !self.daedra_ported => {
                self.daedra_ported = true;
                Some(d.clone())
            }
            _ => None,
        }
    }

    /// The death screen as the enhanced face reads it (deathScreen.js's DeathScreen fields), while one is up.
    /// The death's eye for the camera (world.js `cam.pos[1] -= overlay.drop`, `tiltView`): the eye's drop and the
    /// pitch to show, from the pitch the player holds. None while no death stands.
    pub fn death_eye(&mut self, pitch: f32) -> Option<(f32, f32)> {
        let d = self.death.as_mut()?;
        let tilt = d.tilt(pitch).unwrap_or(pitch);
        Some((d.drop() as f32, tilt))
    }

    /// The pile's lit row, on the body under the crosshair now (a new body lights its first).
    fn lit_row(&self) -> usize {
        match &self.pile {
            Some((key, f)) if *key == self.pile_lit.0 => self.pile_lit.1.min(f.rows.len().saturating_sub(1)),
            _ => 0,
        }
    }

    /// The wheel over a pile (quickLoot.js `scroll`): the lit row moves one a notch, held to the rows. True when
    /// a pile took it.
    pub fn pile_wheel(&mut self, dy: f64) -> bool {
        let Some((key, f)) = &self.pile else { return false };
        let (key, n) = (*key, f.rows.len());
        let at = self.lit_row();
        let next = if dy > 0.0 { (at + 1).min(n.saturating_sub(1)) } else { at.saturating_sub(1) };
        self.pile_lit = (key, next);
        true
    }

    pub fn death_data(&self) -> Option<dfo_ui_enhanced::talk::death::DeathData> {
        let d = self.death.as_ref().filter(|d| !d.reset)?;
        Some(dfo_ui_enhanced::talk::death::DeathData {
            online: d.online,
            hint: "ENTER end   F11 load".into(),
            respawn_in: d.respawn_in(),
            can_rise: true,
            fade: d.fade(),
            ..Default::default()
        })
    }

    /// The death's reset (deathScreen.js onReset): online the rise, offline the end of the run (the death video and
    /// the title menu), each asked of the world under the screen's name.
    fn death_reset(&mut self) {
        let online = self.death.as_ref().is_some_and(|d| d.online);
        let verb = if online { "rise" } else { "end" };
        self.intents.push(crate::panels::ask_named("death", verb, Vec::new()));
    }

    /// Something of these is drawn (the HUD's own layers step aside under the death, prison and loading veils).
    pub fn veiled(&self) -> bool {
        self.dead_since.is_some()
            || self.modal.is_some()
            || self.widgets.is_open()
            || self.prison.is_some()
            || self.loading.as_ref().is_some_and(|l| l.hud_veiled())
    }

    /// The widgets over a `w` x `h` screen.
    pub fn draw(&mut self, q: &mut Quads, font: &Font, art: Option<&dfo_ui::msgbox::MsgBoxArt>, w: f64, h: f64) {
        self.size = (w, h);
        let m = native_metrics(w, h);
        if let Some((tex, _)) = &self.blood_art {
            self.blood.draw(q, *tex, blood_art::BLOOD_BASE, w, h);
        }
        if let Some((_, f)) = &self.pile {
            draw_loot_panel(q, m, font, f, Some(self.lit_row()), None, None, None);
        } else if let Some((f, _)) = &self.loot {
            draw_loot_panel(q, m, font, f, None, None, None, None);
        }
        if let Some(d) = self.death.as_ref().filter(|_| !self.enhanced) {
            // FadeHUDToBlack: the world dims to black behind the words
            let a = 0.35 + 0.6 * d.fade();
            q.push(Quad { tex: None, x: 0.0, y: 0.0, w, h, uv: FULL_UV, color: [0.05, 0.01, 0.01, a] });
            let centre = dfo_ui::native::NATIVE_H / 2.0;
            let title =
                Label { center_in: Some(dfo_ui::native::NATIVE_W), color: [0.9, 0.2, 0.15, 1.0], ..Label::default() };
            shadow_text(q, font, DEATH_TITLE, m, 0.0, centre - 10.0, title);
            let hint = Label { center_in: Some(dfo_ui::native::NATIVE_W), color: DEATH_DIM, ..Label::default() };
            shadow_text(q, font, &d.hint(), m, 0.0, centre + 6.0, hint);
        }
        match self.modal.as_mut() {
            Some((_, Modal::Daedra(_))) if self.daedra_ported => {}
            Some((_, Modal::Daedra(d))) => d.draw(q, None, m, font),
            Some((_, Modal::Page(p))) => p.draw(q, m, font),
            Some((_, Modal::Decision(b))) => b.draw(q, font, art, w, h),
            Some((_, Modal::Input(b))) => b.draw(q, font, w, h),
            Some((_, Modal::Load(l))) => l.draw(q, font, self.art.as_ref().and_then(|a| a.load), w, h),
            Some((_, Modal::Door(d))) => d.draw(q, font, w, h),
            None => {}
        }
        if let Some(a) = &self.art {
            self.widgets.draw(q, font, a, w, h);
        }
        if let Some(p) = &self.prison {
            p.draw(q, None, font, w, h);
        }
        // the ring over the hotbar, 108 px up at the HUD's scale (interiorLoadMark.js)
        self.interior.draw(q, (w / 2.0, h - 108.0), self.clock * 1000.0);
        if let Some(l) = &self.loading {
            let now = self.clock * 1000.0;
            let a = l.opacity(now);
            if let Some([place, line, tip]) = &self.loading_faces {
                let faces = dfo_ui_frame::loading::LoadingFaces { place, line, tip };
                let shot = self.shot.as_ref().map(|(st, since, _)| (*st, *since));
                let caption = self.shot.as_ref().map(|(_, _, c)| c.as_str()).filter(|c| !c.is_empty());
                self.ground_want = (w, h);
                let tex = self.ground.map(|g| g.0);
                let from = q.len();
                l.draw(q, &faces, w, h, now, tex, shot, caption);
                // `.px-ground`: 150% of the screen from -25%, drifting to 4%, 2% of itself over 160 s and back
                if let Some(g) = q[from..].iter_mut().find(|g| g.tex.is_some() && g.tex == tex) {
                    let t = (self.clock / 160.0) % 2.0;
                    let k = if t <= 1.0 { t } else { 2.0 - t };
                    let (gw, gh) = (w * 1.5, h * 1.5);
                    (g.x, g.y, g.w, g.h) = (-w * 0.25 + gw * 0.04 * k, -h * 0.25 + gh * 0.02 * k, gw, gh);
                }
            } else if a > 0.0 {
                q.push(Quad { tex: None, x: 0.0, y: 0.0, w, h, uv: FULL_UV, color: [0.055, 0.063, 0.075, a] });
                let lb = Label { center_in: Some(dfo_ui::native::NATIVE_W), ..Label::default() };
                shadow_text(q, font, "LOADING", m, 0.0, 95.0, lb);
                shadow_text(q, font, tip_at(now), m, 0.0, 180.0, lb);
            }
        }
    }
}

/// A PNG's size and RGBA, as the gallery keeps its pictures (host/shots.rs).
fn decode_png(blob: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(blob));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    (info.color_type == png::ColorType::Rgba).then_some((info.width, info.height, buf))
}

/// `shotCaption(shot)`: the place and the day it was taken, `Place · 3 Mar 2026`.
// shortcut: the day is read in UTC, not the machine's zone; upgrade with a local-time source.
fn shot_caption(place: &str, at_ms: f64) -> String {
    caption_at(place, at_ms + local_offset_s(at_ms) * 1000.0)
}

/// The zone's offset from UTC at `at_ms`, seconds (`Date`'s local getters).
#[cfg(unix)]
fn local_offset_s(at_ms: f64) -> f64 {
    let t = (at_ms / 1000.0).floor() as libc::time_t;
    // SAFETY: localtime_r writes only the `tm` handed it, and reads only `t`.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return 0.0;
    }
    tm.tm_gmtoff as f64
}

// shortcut: no zone read off unix, so the date is UTC's; upgrade with the platform's zone where one ships.
#[cfg(not(unix))]
fn local_offset_s(_at_ms: f64) -> f64 {
    0.0
}

/// shotCaption's words for a moment already in the zone's own time.
fn caption_at(place: &str, at_ms: f64) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    // days since the epoch to the civil date (Howard Hinnant's days_from_civil, inverted)
    let z = (at_ms / 86_400_000.0).floor() as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let day = format!("{d} {} {y}", MONTHS[(m - 1) as usize]);
    [place, day.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" \u{b7} ")
}

/// A box's answer as the door's request (`Yes`, `No`, `Text <value>`, `Cancel`).
fn box_intent(door: &str, a: BoxAnswer) -> Intent {
    match a {
        BoxAnswer::Yes => crate::panels::ask_named(door, "Yes", Vec::new()),
        BoxAnswer::No => crate::panels::ask_named(door, "No", Vec::new()),
        BoxAnswer::Text(t) => crate::panels::ask_named(door, "Text", vec![t]),
        BoxAnswer::Cancel => crate::panels::ask_named(door, "Cancel", Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hud(h: f32) -> Hud {
        Hud { health: (h, 100.0), ..Hud::default() }
    }

    #[test]
    fn a_hard_hit_spatters_and_death_veils() {
        let mut m = Mounted::new();
        m.watch(&hud(100.0), None, false);
        m.watch(&hud(50.0), None, false);
        assert!(!m.blood.drops.is_empty());
        m.watch(&hud(0.0), None, false);
        assert!(m.veiled());
        m.watch(&hud(100.0), None, false);
        assert!(m.dead_since.is_none());
    }

    #[test]
    fn the_death_screen_ends_offline_and_rises_online() {
        let ask = |v: &str| crate::panels::ask_named("death", v, Vec::new());
        // offline: DFU's three seconds, then the end of the run
        let mut m = Mounted::new();
        m.watch(&hud(100.0), None, false);
        m.watch(&hud(0.0), None, false);
        m.frame(2.0);
        assert!(m.intents.is_empty());
        assert_eq!(m.death.as_ref().map(|d| d.hint()), Some("ENTER end   F11 load".into()));
        m.frame(1.5);
        assert_eq!(m.intents, vec![ask("end")]);
        // online: held, counted down, risen on its own at ten seconds or at once on Enter
        let mut m = Mounted { online: true, ..Mounted::new() };
        m.watch(&hud(100.0), None, false);
        m.watch(&hud(0.0), None, false);
        m.frame(5.0);
        assert!(m.intents.is_empty());
        assert_eq!(m.death.as_ref().map(|d| d.hint()), Some("RISING IN 5   ENTER now".into()));
        assert!(m.key("KeyW", None), "the screen holds the keys");
        assert!(!m.key("F11", None), "but the quickload");
        assert!(m.key("Enter", None));
        assert_eq!(m.intents, vec![ask("rise")]);
        m.frame(10.0);
        assert_eq!(m.intents.len(), 1, "one reset");
    }

    #[test]
    fn the_loading_screen_names_its_place_and_asks_for_one_shot() {
        assert_eq!(caption_at("Daggerfall", 1_772_496_000_000.0), "Daggerfall \u{b7} 3 Mar 2026");
        assert_eq!(caption_at("", 0.0), "1 Jan 1970");
        // the zone's offset moves the day: the caption reads the same moment as the zone's clock does
        let at = 1_772_496_000_000.0 + 43_200_000.0;
        assert_eq!(shot_caption("", at), caption_at("", at + local_offset_s(at) * 1000.0));
        let mut m = Mounted { place: "Wayrest".into(), ..Mounted::new() };
        m.watch(&hud(100.0), None, true);
        m.frame(1.0);
        m.watch(&hud(100.0), None, true);
        assert_eq!(m.loading.as_ref().map(|l| l.place.as_str()), Some("Wayrest"));
        if m.wants_shot() {
            m.offer_shot(None);
        }
        assert!(!m.wants_shot(), "one ask a screen");
    }

    #[test]
    fn the_prison_door_mounts_the_prison() {
        let mut m = Mounted::new();
        let p = Player { door: Some(PRISON_DOOR.into()), ..Player::default() };
        m.watch(&hud(100.0), Some(&p), false);
        assert!(m.prison.is_some());
        assert_eq!(m.frame(10.0), Some(MountOut::Served(1)));
    }

    #[test]
    fn the_daedra_door_asks_and_answers() {
        let mut m = Mounted::new();
        let q = dfo_intent::Prompt { rows: vec!["Serve me.".into()], ..Default::default() };
        let p = Player { door: Some(DAEDRA_DOOR.into()), prompt: Some(q), ..Player::default() };
        m.watch(&hud(100.0), Some(&p), false);
        assert!(m.key("KeyY", None));
        assert_eq!(m.intents.len(), 1);
        m.watch(&hud(100.0), Some(&Player::default()), false);
        assert!(!m.key("KeyY", None));
    }

    #[test]
    fn the_decision_door_reads_the_rows_the_door_carries() {
        let mut m = Mounted::new();
        let rows = vec!["You are poisoned.".to_string(), "Rest anyway?".to_string()];
        let p = Player { door: Some(DECISION_DOOR.into()), door_rows: rows.clone(), ..Player::default() };
        m.watch(&hud(100.0), Some(&p), false);
        assert!(matches!(&m.modal, Some((_, Modal::Decision(b))) if b.rows == rows));
    }

    #[test]
    fn the_page_door_closes_on_escape() {
        let mut m = Mounted::new();
        let p = Player { door: Some(PAGE_DOOR.into()), ..Player::default() };
        m.watch(&hud(100.0), Some(&p), false);
        assert!(m.key("Escape", None));
        assert!(matches!(&m.intents[0], Intent::Ui(a) if a.verb == "Close"));
    }

    #[test]
    fn the_input_door_types_and_sends_its_text() {
        let mut m = Mounted::new();
        let p = Player { door: Some(INPUT_DOOR.into()), ..Player::default() };
        m.watch(&hud(100.0), Some(&p), false);
        m.key("KeyA", Some('a'));
        m.key("Enter", None);
        assert!(matches!(&m.intents[0], Intent::Ui(a) if a.verb == "Text"));
    }

    #[test]
    fn a_loot_arrival_shows_the_panel_a_while() {
        let mut m = Mounted::new();
        m.event(&Event::Loot(vec![dfo_intent::LootArrival { name: "Dagger".into(), count: 1, ..Default::default() }]));
        assert!(m.loot.is_some());
        m.frame(LOOT_HOLD + 0.1);
        assert!(m.loot.is_none());
    }

    #[test]
    fn the_death_sinks_classic_and_falls_enhanced() {
        let mut d = Death { elapsed: 0.4, ..Death::default() };
        assert!((d.drop() - 1.0).abs() < 1e-9, "the classic sinks at 2.5 m/s");
        d.elapsed = 2.9;
        assert!((d.drop() - 2.15).abs() < 1e-9, "to a quarter capsule below the feet");
        assert_eq!(d.tilt(0.2), None, "the classic keeps its look");
        let mut f = Death { fall: true, elapsed: FALL_TIME, ..Death::default() };
        assert!((f.drop() - 1.45).abs() < 1e-9, "the eye lies just off the ground");
        f.elapsed = 0.0;
        assert_eq!(f.tilt(0.2), Some(0.2));
        f.elapsed = 3.0;
        assert!((f.tilt(-0.5).unwrap() - 1.3).abs() < 1e-6, "the pitch held from the first call eases to the sky");
    }

    #[test]
    fn a_buildings_door_loads_under_the_ring_not_the_screen() {
        let mut m = Mounted { interior_door: true, ..Mounted::default() };
        m.watch(&Hud::default(), None, true);
        assert!(m.interior.on() && m.interior.aside());
        m.watch(&Hud::default(), None, false);
        assert!(!m.interior.on());
        // coming out: the move's place is outside, the one left a building's
        m.interior_door = false;
        m.watch(&Hud::default(), None, true);
        assert!(m.interior.on(), "the ring on the way out too");
        m.watch(&Hud::default(), None, false);
        m.watch(&Hud::default(), None, true);
        assert!(!m.interior.aside(), "outside to outside: the full screen");
    }

    #[test]
    fn the_prison_door_counts_the_courts_days() {
        let mut m = Mounted::default();
        let p = Player { door: Some(PRISON_DOOR.into()), prison_days: Some(5), ..Player::default() };
        m.watch(&Hud::default(), Some(&p), false);
        assert_eq!(m.prison.as_ref().map(|p| p.days), Some(5));
    }
}
