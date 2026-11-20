//! The two automap windows, ported from `src/ui/automap/automapChrome.js` (the shared AMAP00I0 chrome: nine button
//! rects, two verb tables and the press-hold machine), `buildMicroMap` (`src/ui/automap/automapWindow.js`, the
//! dungeon's block micro-map) and `buildExteriorLayout` (`src/ui/exteriorAutomapWindow.js`, the town's layout from
//! each RMB block's 64x64 automap bytes, [`dfo_assets::blocks`]).
//!
//! The chrome decides nothing: it answers DFU's verb NAMES (`ActionMoveForward` ...), once per frame per held
//! button, and the caller runs them on its camera. What the panel shows is the caller's: the 3D pass is the
//! renderer's ([`AutomapWindow::draw`] takes it as a texture), or [`rasterize_plan`]'s top view over the revealed
//! geometry the caller hands it. Departures: no tooltips drawn (the chrome still answers which rect has rested);
//! [`rasterize_plan`] fills flat colours where DFU draws the level's textures from above.

use crate::hud::{draw_compass_strip, Art};
use crate::image::UiImage;
use crate::native::{draw_img, draw_rect, Metrics, NATIVE_W};
use crate::text::{shadow_text, Font, Label};
use crate::{Quad, Quads, TexId, FULL_UV, WHITE};

/// A rect in virtual pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    const fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// The chrome's named rects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Chrome {
    Panel,
    Grid,
    Forward,
    Backward,
    Left,
    Right,
    RotateLeft,
    RotateRight,
    Upstairs,
    Downstairs,
    Exit,
    Compass,
}

impl Chrome {
    /// `CHROME_RECTS` (DaggerfallAutomapWindow.cs:358-475).
    pub fn rect(self) -> Rect {
        match self {
            Chrome::Panel => Rect::new(1.0, 1.0, 318.0, 169.0),
            Chrome::Compass => Rect::new(3.0, 172.0, 76.0, 17.0),
            Chrome::Grid => Rect::new(78.0, 171.0, 27.0, 19.0),
            Chrome::Forward => Rect::new(105.0, 171.0, 21.0, 19.0),
            Chrome::Backward => Rect::new(126.0, 171.0, 21.0, 19.0),
            Chrome::Left => Rect::new(149.0, 171.0, 21.0, 19.0),
            Chrome::Right => Rect::new(170.0, 171.0, 21.0, 19.0),
            Chrome::RotateLeft => Rect::new(193.0, 171.0, 21.0, 19.0),
            Chrome::RotateRight => Rect::new(214.0, 171.0, 21.0, 19.0),
            Chrome::Upstairs => Rect::new(237.0, 171.0, 21.0, 19.0),
            Chrome::Downstairs => Rect::new(258.0, 171.0, 21.0, 19.0),
            Chrome::Exit => Rect::new(281.0, 171.0, 28.0, 19.0),
        }
    }

    /// RIGHT_DOWN_GUARD: which `alreadyIn` flag a right press checks (the rotate buttons check the LEFT one, DFU's
    /// quirk in both windows).
    fn right_guard(self) -> Side {
        if matches!(self, Chrome::RotateLeft | Chrome::RotateRight) {
            Side::Left
        } else {
            Side::Right
        }
    }
}

/// `microMap`: the 28x28 overlay (not in the hit scan: a point under it is the panel's).
pub const MICRO_MAP: Rect = Rect::new(0.0, 52.0, 28.0, 28.0);
/// labelHoverText's row.
pub const HOVER_LABEL_Y: f64 = 192.0;
pub const TOOL_TIP_DELAY: f64 = 1.0;
pub const DOUBLE_CLICK_TIME: f64 = 0.3;

/// The eight held buttons, in DFU's Update() poll order.
pub const HOLD_BUTTONS: [Chrome; 8] = [
    Chrome::Forward,
    Chrome::Backward,
    Chrome::Left,
    Chrome::Right,
    Chrome::RotateLeft,
    Chrome::RotateRight,
    Chrome::Upstairs,
    Chrome::Downstairs,
];
/// The three buttons that act on a click.
pub const CLICK_BUTTONS: [Chrome; 3] = [Chrome::Grid, Chrome::Exit, Chrome::Compass];

/// One rect's verbs: left/right click, left/right hold, wheel up/down.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Verbs {
    pub left_click: Option<&'static str>,
    pub right_click: Option<&'static str>,
    pub left_hold: Option<&'static str>,
    pub right_hold: Option<&'static str>,
    pub wheel_up: Option<&'static str>,
    pub wheel_down: Option<&'static str>,
}

const fn hold(l: &'static str, r: &'static str) -> Verbs {
    Verbs {
        left_click: None,
        right_click: None,
        left_hold: Some(l),
        right_hold: Some(r),
        wheel_up: None,
        wheel_down: None,
    }
}

const fn click(l: &'static str, r: Option<&'static str>) -> Verbs {
    Verbs { left_click: Some(l), right_click: r, left_hold: None, right_hold: None, wheel_up: None, wheel_down: None }
}

/// Which window's table the chrome answers with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    Dungeon,
    Exterior,
}

impl Table {
    /// `DUNGEON_ACTIONS` / `EXTERIOR_ACTIONS`: the same rects, different verbs.
    pub fn verbs(self, c: Chrome) -> Option<Verbs> {
        Some(match (self, c) {
            (_, Chrome::Panel) => return None,
            (Table::Dungeon, Chrome::Grid) => Verbs {
                wheel_up: Some("ActionIncreaseCameraFieldOfView"),
                wheel_down: Some("ActionDecreaseCameraFieldOfView"),
                ..click("ActionChangeAutomapGridMode", Some("ActionResetRotationPivotAxis"))
            },
            (Table::Dungeon, Chrome::Forward) => hold("ActionMoveForward", "ActionMoveRotationPivotAxisForward"),
            (Table::Dungeon, Chrome::Backward) => hold("ActionMoveBackward", "ActionMoveRotationPivotAxisBackward"),
            (Table::Dungeon, Chrome::Left) => hold("ActionMoveLeft", "ActionMoveRotationPivotAxisLeft"),
            (Table::Dungeon, Chrome::Right) => hold("ActionMoveRight", "ActionMoveRotationPivotAxisRight"),
            (Table::Dungeon, Chrome::RotateLeft) => hold("ActionRotateLeft", "ActionRotateCameraLeft"),
            (Table::Dungeon, Chrome::RotateRight) => hold("ActionRotateRight", "ActionRotateCameraRight"),
            (Table::Dungeon, Chrome::Upstairs) => hold("ActionMoveUpstairs", "ActionIncreaseSliceLevel"),
            (Table::Dungeon, Chrome::Downstairs) => hold("ActionMoveDownstairs", "ActionDecreaseSliceLevel"),
            (Table::Dungeon, Chrome::Compass) => click("ActionSwitchFocusToNextBeaconObject", Some("ActionResetView")),
            (Table::Exterior, Chrome::Grid) => {
                click("ActionSwitchToNextExteriorAutomapViewMode", Some("ActionClickSoundOnly"))
            }
            (Table::Exterior, Chrome::Forward) => hold("ActionMoveForward", "ActionMoveToNorthLocationBorder"),
            (Table::Exterior, Chrome::Backward) => hold("ActionMoveBackward", "ActionMoveToSouthLocationBorder"),
            (Table::Exterior, Chrome::Left) => hold("ActionMoveLeft", "ActionMoveToWestLocationBorder"),
            (Table::Exterior, Chrome::Right) => hold("ActionMoveRight", "ActionMoveToEastLocationBorder"),
            (Table::Exterior, Chrome::RotateLeft) => hold("ActionRotateLeft", "ActionRotateAroundPlayerPosLeft"),
            (Table::Exterior, Chrome::RotateRight) => hold("ActionRotateRight", "ActionRotateAroundPlayerPosRight"),
            (Table::Exterior, Chrome::Upstairs) => hold("ActionMoveUpstairs", "ActionApplyMaxZoom"),
            (Table::Exterior, Chrome::Downstairs) => hold("ActionMoveDownstairs", "ActionApplyMinZoom"),
            (Table::Exterior, Chrome::Compass) => click("ActionFocusPlayerPosition", Some("ActionResetView")),
            (_, Chrome::Exit) => click("ActionExit", None),
        })
    }
}

/// `hitChrome`: the click buttons, then the held ones, then the panel.
pub fn hit_chrome(nx: f64, ny: f64) -> Option<Chrome> {
    if nx < 0.0 || ny < 0.0 {
        return None;
    }
    CLICK_BUTTONS
        .iter()
        .chain(HOLD_BUTTONS.iter())
        .copied()
        .find(|c| c.rect().contains(nx, ny))
        .or_else(|| Chrome::Panel.rect().contains(nx, ny).then_some(Chrome::Panel))
}

/// `compassHeading01`: the MAP camera's yaw (degrees) as the compass strip's 0..1.
pub fn compass_heading01(map_yaw_deg: f64) -> f64 {
    ((map_yaw_deg % 360.0) + 360.0) % 360.0 / 360.0
}

/// A mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Middle,
    Right,
}

/// A press's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
}

/// A drag over the panel: left pans, right rotates, middle slices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Drag {
    Pan(f64, f64),
    Rotate(f64, f64),
    Slice(f64, f64),
}

/// What one pointer event answers: click verbs (fired on release), a drag delta, a double click on the panel, and
/// whether DFU plays ButtonClick.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PointerOut {
    pub verbs: Vec<&'static str>,
    pub drag: Option<Drag>,
    pub double_click: bool,
    pub sound: bool,
}

#[derive(Debug, Clone, Copy, Default)]
struct Flags {
    left: bool,
    right: bool,
    middle: bool,
}

impl Flags {
    fn get(&mut self, s: Side) -> &mut bool {
        match s {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
            Side::Middle => &mut self.middle,
        }
    }
}

/// `AutomapChrome`: the press-hold machine. Pure: `tick(dt)` is its clock.
#[derive(Debug, Clone)]
pub struct AutomapChrome {
    pub table: Table,
    held_left: Vec<Chrome>,
    held_right: Vec<Chrome>,
    panel_drag: Flags,
    already_in: Flags,
    suppress: Vec<Chrome>,
    pub hover: Option<Chrome>,
    pub hover_t: f64,
    pub time: f64,
    pressed: Option<(Side, Chrome)>,
    last_down: Option<(f64, Side)>,
    drag_at: Option<(f64, f64)>,
    last_move: Option<(f64, f64)>,
}

impl AutomapChrome {
    pub fn new(table: Table) -> AutomapChrome {
        AutomapChrome {
            table,
            held_left: Vec::new(),
            held_right: Vec::new(),
            panel_drag: Flags::default(),
            already_in: Flags::default(),
            suppress: Vec::new(),
            hover: None,
            hover_t: 0.0,
            time: 0.0,
            pressed: None,
            last_down: None,
            drag_at: None,
            last_move: None,
        }
    }

    /// `inDragMode`: any button held down on the render panel.
    pub fn in_drag_mode(&self) -> bool {
        self.panel_drag.left || self.panel_drag.right || self.panel_drag.middle
    }

    /// `releaseAll`: what a window calls when it loses the pointer.
    pub fn release_all(&mut self) {
        self.held_left.clear();
        self.held_right.clear();
        self.panel_drag = Flags::default();
        self.already_in = Flags::default();
        self.suppress.clear();
        self.pressed = None;
        self.drag_at = None;
    }

    fn held(&mut self, s: Side) -> Option<&mut Vec<Chrome>> {
        match s {
            Side::Left => Some(&mut self.held_left),
            Side::Right => Some(&mut self.held_right),
            Side::Middle => None,
        }
    }

    /// `pointer(phase, nx, ny, button)` at a native point.
    pub fn pointer(&mut self, phase: Phase, nx: f64, ny: f64, side: Side) -> PointerOut {
        let name = hit_chrome(nx, ny);
        let mut out = PointerOut::default();
        match phase {
            Phase::Down => {
                let Some(name) = name else { return out };
                if name == Chrome::Panel {
                    if *self.already_in.get(side) {
                        return out;
                    }
                    *self.already_in.get(side) = true;
                    out.double_click =
                        self.last_down.is_some_and(|(t, s)| s == side && self.time - t <= DOUBLE_CLICK_TIME);
                    self.last_down = Some((self.time, side));
                    *self.panel_drag.get(side) = true;
                    self.drag_at = Some((nx, ny));
                    return out;
                }
                if self.table.verbs(name).is_none() || self.in_drag_mode() {
                    return out;
                }
                if CLICK_BUTTONS.contains(&name) {
                    self.pressed = Some((side, name));
                    return out;
                }
                // The JS throws here (no middle held set); refusing keeps the left guard from latching for good.
                if side == Side::Middle {
                    return out;
                }
                let guard = if side == Side::Right { name.right_guard() } else { Side::Left };
                if *self.already_in.get(guard) {
                    return out;
                }
                *self.already_in.get(guard) = true;
                if let Some(h) = self.held(side) {
                    if !h.contains(&name) {
                        h.push(name);
                    }
                }
                if !self.suppress.contains(&name) {
                    self.suppress.push(name);
                }
                out.sound = true;
            }
            Phase::Move => {
                if name != self.hover || self.last_move != Some((nx, ny)) {
                    self.hover_t = 0.0;
                }
                self.last_move = Some((nx, ny));
                self.hover = name;
                if let (true, Some((ax, ay))) = (self.in_drag_mode(), self.drag_at) {
                    let (dx, dy) = (nx - ax, ny - ay);
                    self.drag_at = Some((nx, ny));
                    out.drag = Some(if self.panel_drag.left {
                        Drag::Pan(dx, dy)
                    } else if self.panel_drag.right {
                        Drag::Rotate(dx, dy)
                    } else {
                        Drag::Slice(dx, dy)
                    });
                }
            }
            Phase::Up => {
                if *self.panel_drag.get(side) {
                    *self.panel_drag.get(side) = false;
                    self.drag_at = None;
                    *self.already_in.get(side) = false;
                }
                if let Some((s, pressed)) = self.pressed.filter(|(s, _)| *s == side) {
                    self.pressed = None;
                    if Some(pressed) == name && !self.in_drag_mode() {
                        let v = self.table.verbs(pressed).unwrap_or_default();
                        if let Some(verb) = if s == Side::Right { v.right_click } else { v.left_click } {
                            out.verbs.push(verb);
                            out.sound = true;
                        }
                    }
                }
                let held = self.held(side).map(std::mem::take).unwrap_or_default();
                for h in held {
                    let guard = if side == Side::Right { h.right_guard() } else { Side::Left };
                    *self.already_in.get(guard) = false;
                    self.suppress.retain(|&x| x != h);
                }
            }
        }
        out
    }

    /// `syncDragAnchor`: a camera tween keeps the drag anchor under the pointer.
    pub fn sync_drag_anchor(&mut self, nx: f64, ny: f64) {
        if self.in_drag_mode() {
            self.drag_at = Some((nx, ny));
        }
    }

    /// `wheel(nx, ny, dir)`: only the dungeon grid button answers one.
    pub fn wheel(&mut self, nx: f64, ny: f64, dir: f64) -> Option<&'static str> {
        self.hover_t = 0.0;
        if self.in_drag_mode() {
            return None;
        }
        let v = self.table.verbs(hit_chrome(nx, ny)?)?;
        if dir < 0.0 {
            v.wheel_up
        } else {
            v.wheel_down
        }
    }

    /// `tick(dt)`: every held verb once, left then right in poll order, and the rect whose tooltip has rested.
    pub fn tick(&mut self, dt: f64) -> (Vec<&'static str>, Option<Chrome>) {
        self.time += dt;
        let mut verbs = Vec::new();
        for (held, right) in [(&self.held_left, false), (&self.held_right, true)] {
            for b in HOLD_BUTTONS.iter().filter(|b| held.contains(b)) {
                let v = self.table.verbs(*b).unwrap_or_default();
                verbs.extend(if right { v.right_hold } else { v.left_hold });
            }
        }
        let resting = self.hover.filter(|h| !self.suppress.contains(h));
        if resting.is_some() {
            self.hover_t += dt;
        } else {
            self.hover_t = 0.0;
        }
        (verbs, resting.filter(|_| self.hover_t >= TOOL_TIP_DELAY))
    }
}

/// microMapBlockSizeInPixels and sizeMin.
pub const MICRO_BLOCK_PX: i64 = 2;
pub const MICRO_SIZE_MIN: i64 = 7;
/// RDB_SIDE: one dungeon block's side in world units.
pub const RDB_SIDE: f64 = 2048.0 * 0.025;
const MICRO_YELLOW: [u8; 4] = [255, 255, 0, 255];
const MICRO_GREEN: [u8; 4] = [0, 255, 0, 255];
const MICRO_RED: [u8; 4] = [255, 0, 0, 255];
/// The default inner and border block colours (DunMicMapInnerColor / DunMicMapBorderColor), RGBA.
pub const MICRO_INNER: [u8; 4] = [0xd4, 0x87, 0xd0, 0xff];
pub const MICRO_BORDER: [u8; 4] = [0xfa, 0xb4, 0x03, 0xff];

/// One dungeon block on the grid (DungeonBlock's x, z and RDB name).
#[derive(Debug, Clone, PartialEq)]
pub struct MicroBlock {
    pub x: i64,
    pub z: i64,
    pub name: String,
}

/// `buildMicroMap`: the dungeon's blocks, 2 pixels each on a square of at least 7 blocks with a 1-block margin;
/// border blocks ("B" names) in `border`, the rest in `inner` (yellow with QoL off); the entrance (green) and the
/// player (red) as one pixel each at half-block resolution. `entrance`/`player` are world `(x, z)`. Row 0 is north.
pub fn build_micro_map(
    blocks: &[MicroBlock],
    entrance: Option<(f64, f64)>,
    player: Option<(f64, f64)>,
    qol: bool,
    inner: [u8; 4],
    border: [u8; 4],
) -> Option<UiImage> {
    let x_min = blocks.iter().map(|b| b.x).min()?;
    let x_max = blocks.iter().map(|b| b.x).max()?;
    let z_min = blocks.iter().map(|b| b.z).min()?;
    let z_max = blocks.iter().map(|b| b.z).max()?;
    let (ox, oz) = (1 - x_min, 1 - z_min);
    let size = MICRO_SIZE_MIN.max((x_max + 1 + ox).max(z_max + 1 + oz));
    let (w, h) = (size * MICRO_BLOCK_PX, size * MICRO_BLOCK_PX);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut put = |x: i64, y_bottom: i64, c: [u8; 4]| {
        if x >= 0 && x < w && y_bottom >= 0 && y_bottom < h {
            let o = (((h - 1 - y_bottom) * w + x) * 4) as usize;
            rgba[o..o + 4].copy_from_slice(&c);
        }
    };
    for b in blocks {
        let c = if !qol {
            MICRO_YELLOW
        } else if b.name.starts_with('B') {
            border
        } else {
            inner
        };
        let (px, py) = ((ox + b.x) * MICRO_BLOCK_PX, (oz + b.z) * MICRO_BLOCK_PX);
        for i in 0..MICRO_BLOCK_PX {
            for j in 0..MICRO_BLOCK_PX {
                put(px + i, py + j, c);
            }
        }
    }
    let half = |(x, z): (f64, f64)| {
        (((x / RDB_SIDE + ox as f64) * 2.0).floor() as i64, ((z / RDB_SIDE + oz as f64) * 2.0).floor() as i64)
    };
    if let Some(p) = entrance {
        let (x, y) = half(p);
        put(x, y, MICRO_GREEN);
    }
    if let Some(p) = player {
        let (x, y) = half(p);
        put(x, y, MICRO_RED);
    }
    Some(UiImage { width: w as u32, height: h as u32, rgba })
}

/// blockSizeWidth/Height of the town layout.
pub const BLOCK_PX: usize = 64;

/// A town quarter's colour group (`src/ui/town/townQuarters.js`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quarter {
    Temple,
    Shop,
    Tavern,
    House,
}

/// `quarterOf`: classic's ladder over an automap byte (BuildingTypes + 1). Byte 8 (the Furniture Store) is a shop:
/// the port opened it, where DFU groups it with the houses.
pub fn quarter_of(byte: u8) -> Option<Quarter> {
    match byte {
        12 | 15 => Some(Quarter::Temple),
        1 | 3 | 4 | 6 | 7 | 8 | 9 | 10 | 11 | 13 | 14 => Some(Quarter::Shop),
        16 => Some(Quarter::Tavern),
        2 | 5 | 17..=24 => Some(Quarter::House),
        _ => None,
    }
}

/// Ships and specials: drawn in the house colour only in the show-all modes.
pub fn is_show_all_byte(byte: u8) -> bool {
    matches!(byte, 25 | 117 | 224 | 250 | 251)
}

/// The ground-flat byte the "original" and "extra" modes strip.
pub const GROUND_FLAT_BYTE: u8 = 0xfb;
/// A Tamriel capital's closed cell: the town map paints none.
pub const CAPITAL_CLOSED_BYTE: u8 = 0xfe;

/// The exterior window's view modes (showAll, removeGroundFlats) = (f,t) (t,t) (t,f).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Original,
    Extra,
    All,
}

impl ViewMode {
    /// ActionSwitchToNextExteriorAutomapViewMode: Original, Extra, All, then Original again.
    pub fn next(self) -> ViewMode {
        match self {
            ViewMode::Original => ViewMode::Extra,
            ViewMode::Extra => ViewMode::All,
            ViewMode::All => ViewMode::Original,
        }
    }
}

/// DFU's four default quarter colours (CLASSIC_ARGB), as RGBA.
pub const CLASSIC_COLOURS: [[u8; 4]; 4] = [
    [0xc3, 0x7d, 0x45, 0xff], // temple
    [0x18, 0x55, 0xbe, 0xff], // shop
    [0x30, 0x75, 0x55, 0xff], // tavern
    [0x28, 0x3c, 0x45, 0xff], // house
];

/// One RMB block of the town: its grid place and its 64x64 automap bytes (`BlockRecord::auto_map`).
pub struct LayoutBlock<'a> {
    pub x: usize,
    pub y: usize,
    pub auto_map: &'a [u8],
}

/// `buildExteriorLayout`: the town's layout picture, `colours` in [`Quarter`] order. Row 0 is north (a block's
/// byte rows flip into world rows, then the picture flips); byte 0 is transparent; an unknown byte is DFU's debug
/// red (255, 0, byte).
pub fn build_exterior_layout(
    grid_w: usize,
    grid_h: usize,
    blocks: &[LayoutBlock],
    mode: ViewMode,
    colours: [[u8; 4]; 4],
) -> UiImage {
    let show_all = mode != ViewMode::Original;
    let strip_flats = mode != ViewMode::All;
    let (w, h) = (grid_w * BLOCK_PX, grid_h * BLOCK_PX);
    let mut rgba = vec![0u8; w * h * 4];
    for b in blocks {
        for y in 0..BLOCK_PX {
            for x in 0..BLOCK_PX {
                let mut byte = b.auto_map.get(y * BLOCK_PX + x).copied().unwrap_or(0);
                if strip_flats && byte == GROUND_FLAT_BYTE {
                    byte = 0;
                }
                if byte == 0 || byte == CAPITAL_CLOSED_BYTE {
                    continue;
                }
                let c = match quarter_of(byte) {
                    Some(q) => colours[q as usize],
                    None if is_show_all_byte(byte) => {
                        if !show_all {
                            continue;
                        }
                        colours[Quarter::House as usize]
                    }
                    None => [255, 0, byte, 255],
                };
                let world_row = b.y * BLOCK_PX + (BLOCK_PX - 1 - y);
                let (px, py) = (b.x * BLOCK_PX + x, h.wrapping_sub(1 + world_row));
                if px < w && py < h {
                    let o = (py * w + px) * 4;
                    rgba[o..o + 4].copy_from_slice(&c);
                }
            }
        }
    }
    UiImage { width: w as u32, height: h as u32, rgba }
}

/// A revealed triangle of the level seen from above: world `(x, z)` corners, its height, its flat colour, and
/// whether it was visited this run (DFU's colour pass) or only revealed before (the gray pass).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanTri {
    pub xz: [(f64, f64); 3],
    pub y: f64,
    pub rgb: [u8; 3],
    pub visited: bool,
}

/// The top view: the world point at the panel's centre, pixels per world unit, the yaw (degrees, the exterior
/// lens's sign) and the slice height above which geometry is cut away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanView {
    pub centre: (f64, f64),
    pub scale: f64,
    pub yaw_deg: f64,
    pub slice_y: f64,
}

/// The grey a previously revealed cell takes (DFU's BELOW_GRAY pass: the colour pulled to grey).
fn plan_grey(c: [u8; 3]) -> [u8; 3] {
    let l = (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    [(l / 2 + 40) as u8, (l / 2 + 40) as u8, (l / 2 + 40) as u8]
}

/// The 2D automap (View2D) of the caller's revealed geometry onto a `w` x `h` picture, lower triangles first so
/// an upper floor covers the one below, everything above the slice cut away. North (+z) is up at yaw 0.
pub fn rasterize_plan(tris: &[PlanTri], view: PlanView, w: u32, h: u32) -> UiImage {
    let (wf, hf) = (w as f64, h as f64);
    let yaw = view.yaw_deg.to_radians();
    let (c, s) = (yaw.cos(), yaw.sin());
    let to_px = |(x, z): (f64, f64)| {
        let (dx, dz) = (x - view.centre.0, z - view.centre.1);
        let (sx, sy) = (dx * c - dz * s, dx * s + dz * c);
        (wf / 2.0 + sx * view.scale, hf / 2.0 - sy * view.scale)
    };
    let mut order: Vec<&PlanTri> = tris.iter().filter(|t| t.y <= view.slice_y).collect();
    order.sort_by(|a, b| a.y.total_cmp(&b.y));
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for t in order {
        let p = t.xz.map(to_px);
        let rgb = if t.visited { t.rgb } else { plan_grey(t.rgb) };
        let (x0, x1) = (p.iter().map(|q| q.0).fold(f64::MAX, f64::min), p.iter().map(|q| q.0).fold(f64::MIN, f64::max));
        let (y0, y1) = (p.iter().map(|q| q.1).fold(f64::MAX, f64::min), p.iter().map(|q| q.1).fold(f64::MIN, f64::max));
        let edge = |a: (f64, f64), b: (f64, f64), x: f64, y: f64| (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        let area = edge(p[0], p[1], p[2].0, p[2].1);
        if area == 0.0 {
            continue;
        }
        for py in (y0.floor().max(0.0) as u32)..(y1.ceil().min(hf) as u32) {
            for px in (x0.floor().max(0.0) as u32)..(x1.ceil().min(wf) as u32) {
                let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
                let e = [edge(p[0], p[1], x, y), edge(p[1], p[2], x, y), edge(p[2], p[0], x, y)];
                if e.iter().all(|v| v * area >= 0.0) {
                    let o = ((py * w + px) * 4) as usize;
                    rgba[o..o + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                }
            }
        }
    }
    UiImage { width: w, height: h, rgba }
}

/// The town's layout picture ([`build_exterior_layout`]) seen through `view`, onto a `w` x `h` picture. The view's
/// frame is the layout's pixels about its centre, north (+z, row 0) up; a pixel off the layout is transparent.
pub fn view_layout(layout: &UiImage, view: PlanView, w: u32, h: u32) -> UiImage {
    let (lw, lh) = (layout.width as f64, layout.height as f64);
    let yaw = view.yaw_deg.to_radians();
    let (c, s) = (yaw.cos(), yaw.sin());
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for py in 0..h {
        for px in 0..w {
            // rasterize_plan's turn, undone
            let sx = (px as f64 + 0.5 - w as f64 / 2.0) / view.scale;
            let sy = (h as f64 / 2.0 - (py as f64 + 0.5)) / view.scale;
            let (x, z) = (sx * c + sy * s + view.centre.0, -sx * s + sy * c + view.centre.1);
            let (lx, ly) = ((x + lw / 2.0).floor(), (lh / 2.0 - z).floor());
            if lx < 0.0 || ly < 0.0 || lx >= lw || ly >= lh {
                continue;
            }
            let i = ((ly as u32 * layout.width + lx as u32) * 4) as usize;
            let o = ((py * w + px) * 4) as usize;
            rgba[o..o + 4].copy_from_slice(&layout.rgba[i..i + 4]);
        }
    }
    UiImage { width: w, height: h, rgba }
}

/// The window's art: AMAP00I0 and the HUD compass pair.
#[derive(Debug, Clone, Copy)]
pub struct AutomapArt {
    pub background: Art,
    pub compass: Art,
    pub compass_box: Art,
}

/// The four panel backgrounds (`alt` 0..3): the original (none: the art shows through) and three fills. The
/// exterior's third is gold.
pub fn background_fill(table: Table, alt: usize) -> Option<[f64; 4]> {
    match (alt, table) {
        (1, _) => Some([0.0, 0.0, 0.0, 1.0]),
        (2, _) => Some([0.2, 0.1, 0.3, 1.0]),
        (3, Table::Exterior) => Some([0.7, 0.52, 0.18, 1.0]),
        (3, Table::Dungeon) => Some([0.3, 0.1, 0.2, 1.0]),
        _ => None,
    }
}

/// The classic automap window: AMAP00I0, the caller's view in the panel, the micro-map (dungeon), the compass on the
/// MAP camera's yaw, and the hover label. `view` is the panel's texture (the 3D pass or [`rasterize_plan`]).
#[allow(clippy::too_many_arguments)]
pub fn draw_window(
    out: &mut Quads,
    art: &AutomapArt,
    m: Metrics,
    fill: Option<[f64; 4]>,
    view: Option<TexId>,
    micro: Option<TexId>,
    map_yaw_deg: f64,
    hover_text: &str,
    font: &Font,
) {
    draw_window_marked(out, art, m, fill, view, micro, map_yaw_deg, hover_text, font, None);
}

/// The player marker over a top view: the plan's camera, the player's place in its frame, the player's yaw
/// (radians) and the marker's art.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marked {
    pub view: PlanView,
    pub at: (f64, f64),
    pub yaw: f64,
    pub art: crate::automapcam::MarkerArt,
}

/// [`draw_window`] with the player marker: the circle and the stamp under the view, the arrow over it, as the town
/// map's `_drawMap` orders them.
#[allow(clippy::too_many_arguments)]
pub fn draw_window_marked(
    out: &mut Quads,
    art: &AutomapArt,
    m: Metrics,
    fill: Option<[f64; 4]>,
    view: Option<TexId>,
    micro: Option<TexId>,
    map_yaw_deg: f64,
    hover_text: &str,
    font: &Font,
    marker: Option<Marked>,
) {
    use crate::automapcam::{draw_marker_arrow, draw_marker_under};
    draw_img(out, art.background, m, 0.0, 0.0);
    let p = Chrome::Panel.rect();
    let panel = [m.ox + p.x * m.s, m.oy + p.y * m.s, p.w * m.s, p.h * m.s];
    if let Some(c) = fill {
        draw_rect(out, m, p.x, p.y, p.w, p.h, c);
    }
    if let Some(k) = marker {
        draw_marker_under(out, panel, &k.view, k.at, k.yaw, k.art);
    }
    if let Some(tex) = view {
        let q = Quad {
            tex: Some(tex),
            x: m.ox + p.x * m.s,
            y: m.oy + p.y * m.s,
            w: p.w * m.s,
            h: p.h * m.s,
            uv: FULL_UV,
            color: WHITE,
        };
        out.push(q);
    }
    if let Some(k) = marker {
        draw_marker_arrow(out, panel, &k.view, k.at, k.art);
    }
    if let Some(tex) = micro {
        let r = MICRO_MAP;
        out.push(Quad {
            tex: Some(tex),
            x: m.ox + r.x * m.s,
            y: m.oy + r.y * m.s,
            w: r.w * m.s,
            h: r.h * m.s,
            uv: FULL_UV,
            color: WHITE,
        });
    }
    let c = Chrome::Compass.rect();
    draw_compass_strip(
        out,
        art.compass,
        art.compass_box,
        m.ox + c.x * m.s,
        m.oy + c.y * m.s,
        m.s,
        compass_heading01(map_yaw_deg),
    );
    let label = Label { center_in: Some(NATIVE_W), shadow_offset: 0.0, ..Label::default() };
    shadow_text(out, font, hover_text, m, 0.0, HOVER_LABEL_Y, label);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 x 2 layout, row 0 north: its NW texel red, its SE texel blue.
    fn layout() -> UiImage {
        let mut rgba = vec![0u8; 16];
        rgba[0..4].copy_from_slice(&[255, 0, 0, 255]);
        rgba[12..16].copy_from_slice(&[0, 0, 255, 255]);
        UiImage { width: 2, height: 2, rgba }
    }

    fn view(yaw_deg: f64) -> PlanView {
        PlanView { centre: (0.0, 0.0), scale: 2.0, yaw_deg, slice_y: f64::INFINITY }
    }

    #[test]
    fn the_layout_is_seen_north_up_and_turned_with_the_view() {
        let px = |img: &UiImage, x: u32, y: u32| img.rgba[((y * img.width + x) * 4) as usize..][..4].to_vec();
        let up = view_layout(&layout(), view(0.0), 4, 4);
        assert_eq!(px(&up, 0, 0), [255, 0, 0, 255], "the north-west texel at the top left");
        assert_eq!(px(&up, 3, 3), [0, 0, 255, 255], "the south-east texel at the bottom right");
        assert_eq!(px(&up, 3, 0), [0; 4], "byte 0 stays clear");
        // turned half round: north-west now at the bottom right
        let round = view_layout(&layout(), view(180.0), 4, 4);
        assert_eq!(px(&round, 3, 3), [255, 0, 0, 255]);
        // off the layout is clear
        let far = PlanView { centre: (50.0, 50.0), ..view(0.0) };
        assert!(view_layout(&layout(), far, 4, 4).rgba.iter().all(|&b| b == 0));
    }
}
