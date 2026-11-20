//! The front door's controller loop, ported from `src/ui/menu/menuPad.js`: before a scene exists, the d-pad (or the
//! left stick) walks the focus over the menu's controls, A or Start presses, B is the menu's back, left and right
//! step a list box or slider; with the pad cursor on, the left stick steers dfo-ui-systems' cursor instead. The
//! menu sits behind [`DoorUi`] (the JS's page adapter, `domDoorUi`, is the browser's and is not ported).

use dfo_ui_systems::gamepad::{
    linear_pad_cursor_step, pull_target_among, step_pad_cursor, PadCursorState, PadSnapshot, PullTarget,
    CURSOR_PULL_RADIUS,
};

/// `PAD`: the standard-mapping buttons this loop reads.
pub mod pad {
    pub const A: usize = 0;
    pub const B: usize = 1;
    pub const START: usize = 9;
    pub const UP: usize = 12;
    pub const DOWN: usize = 13;
    pub const LEFT: usize = 14;
    pub const RIGHT: usize = 15;
}
pub const STICK_DIRECTION: f64 = 0.5;
pub const REPEAT_DELAY_MS: f64 = 380.0;
pub const REPEAT_MS: f64 = 120.0;
pub const REFOCUS_MS: f64 = 500.0;
pub const REFOCUS_SLOP: f64 = 8.0;
/// `DOOR_CURSOR_DEADZONE`.
pub const DOOR_CURSOR_DEADZONE: f64 = 0.19;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// A control's box `{x, y, w, h}` in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    fn centre(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

fn pressed(p: &PadSnapshot, i: usize) -> bool {
    p.buttons.get(i).is_some_and(|b| b.pressed)
}

fn axis(p: &PadSnapshot, i: usize) -> f64 {
    p.axes.get(i).copied().filter(|v| v.is_finite()).unwrap_or(0.0)
}

/// `padDirection`: the d-pad first, else the left stick (which keeps last frame's way while that axis still leans).
pub fn pad_direction(p: &PadSnapshot, prev: Option<Dir>, stick: bool) -> Option<Dir> {
    for (b, d) in [(pad::UP, Dir::Up), (pad::DOWN, Dir::Down), (pad::LEFT, Dir::Left), (pad::RIGHT, Dir::Right)] {
        if pressed(p, b) {
            return Some(d);
        }
    }
    if !stick {
        return None;
    }
    let (x, y) = (axis(p, 0), axis(p, 1));
    if x.abs().max(y.abs()) < STICK_DIRECTION {
        return None;
    }
    let still = |d: Dir| match d {
        Dir::Right => x >= STICK_DIRECTION,
        Dir::Left => x <= -STICK_DIRECTION,
        Dir::Down => y >= STICK_DIRECTION,
        Dir::Up => y <= -STICK_DIRECTION,
    };
    if let Some(d) = prev.filter(|d| still(*d)) {
        return Some(d);
    }
    Some(if x.abs() >= y.abs() {
        if x > 0.0 {
            Dir::Right
        } else {
            Dir::Left
        }
    } else if y > 0.0 {
        Dir::Down
    } else {
        Dir::Up
    })
}

/// `nextFocus`: the candidate ahead that way scoring least on along + 2 * across (index into `candidates`).
pub fn next_focus(from: Rect, candidates: &[Rect], dir: Dir) -> Option<usize> {
    let (fx, fy) = from.centre();
    let mut best = None;
    let mut best_score = f64::INFINITY;
    for (i, c) in candidates.iter().enumerate() {
        let (cx, cy) = c.centre();
        let (dx, dy) = (cx - fx, cy - fy);
        let (along, across) = match dir {
            Dir::Right => (dx, dy.abs()),
            Dir::Left => (-dx, dy.abs()),
            Dir::Down => (dy, dx.abs()),
            Dir::Up => (-dy, dx.abs()),
        };
        if along <= 1.0 {
            continue;
        }
        let score = along + 2.0 * across;
        if score < best_score {
            best_score = score;
            best = Some(i);
        }
    }
    best
}

/// `nearestTo`: the candidate whose centre is nearest the rect's.
pub fn nearest_to(rect: Rect, candidates: &[Rect]) -> Option<usize> {
    let (cx, cy) = rect.centre();
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for (i, c) in candidates.iter().enumerate() {
        let (x, y) = c.centre();
        let d = (x - cx).hypot(y - cy);
        if d < best_d {
            best_d = d;
            best = Some(i);
        }
    }
    best
}

/// The menu behind the loop. Controls are ids the menu chose (stable across a frame, gone after a redraw).
pub trait DoorUi {
    /// The controls a press could reach, in order, with their boxes.
    fn candidates(&self) -> Vec<(u64, Rect)>;
    /// The focused control, when it is a candidate.
    fn active(&self) -> Option<u64>;
    /// Still on the page.
    fn connected(&self, id: u64) -> bool;
    fn focus(&mut self, id: u64);
    fn press(&mut self, id: u64);
    fn back(&mut self);
    /// A list box or slider took the left or right step.
    fn step(&mut self, id: u64, dir: Dir) -> bool;
    /// The pad cursor is out: A presses what it stands on.
    fn cursor_out(&self) -> bool {
        false
    }
    fn press_at_cursor(&mut self) {}
}

/// The edges, the repeat clock and the control last focused, kept between frames.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DoorState {
    pub confirm: bool,
    pub back: bool,
    pub dir: Option<Dir>,
    pub held_at: f64,
    pub last_repeat: f64,
    pub last: Option<(u64, Option<Rect>)>,
    pub lost_at: Option<f64>,
}

/// `padDoorFrame`: one frame of the loop; `now` in ms.
pub fn pad_door_frame(p: &PadSnapshot, ui: &mut dyn DoorUi, st: &mut DoorState, now: f64, stick: bool) {
    let confirm = pressed(p, pad::A) || pressed(p, pad::START);
    let back = pressed(p, pad::B);
    let dir = pad_direction(p, st.dir, stick);
    let focus_on = |ui: &mut dyn DoorUi, st: &mut DoorState, c: Option<(u64, Rect)>| {
        if let Some((id, r)) = c {
            ui.focus(id);
            st.last = Some((id, Some(r)));
            st.lost_at = None;
        }
    };
    // the page put the focus somewhere after the last control left: that is the focus now
    if let Some((id, _)) = st.last {
        if !ui.connected(id) {
            if let Some(held) = ui.active() {
                let r = ui.candidates().into_iter().find(|c| c.0 == held).map(|c| c.1);
                st.last = Some((held, r));
                st.lost_at = None;
            }
        }
    }
    // a redraw took the focused control and nothing holds the focus: go back to what stands there now
    if let Some((id, Some(r))) = st.last {
        if !ui.connected(id) && ui.active().is_none() {
            let lost = *st.lost_at.get_or_insert(now);
            let all = ui.candidates();
            let rects: Vec<Rect> = all.iter().map(|c| c.1).collect();
            let same = nearest_to(r, &rects).map(|i| all[i]);
            let off = same.map_or(f64::INFINITY, |s| (s.1.x - r.x).hypot(s.1.y - r.y));
            if off <= REFOCUS_SLOP {
                focus_on(ui, st, same);
            } else if now - lost > REFOCUS_MS {
                st.last = None;
                st.lost_at = None;
            }
        }
    }
    if confirm && !st.confirm {
        if ui.cursor_out() {
            ui.press_at_cursor();
        } else if let Some(el) = ui.active() {
            ui.press(el);
        } else {
            let first = ui.candidates().first().copied();
            focus_on(ui, st, first);
        }
    }
    if back && !st.back {
        ui.back();
    }
    let mut fire = false;
    if dir.is_some() && dir != st.dir {
        fire = true;
        st.held_at = now;
        st.last_repeat = now;
    } else if dir.is_some() && now - st.held_at >= REPEAT_DELAY_MS && now - st.last_repeat >= REPEAT_MS {
        fire = true;
        st.last_repeat = now;
    }
    if let (true, Some(d)) = (fire, dir) {
        match ui.active() {
            None => {
                let first = ui.candidates().first().copied();
                focus_on(ui, st, first);
            }
            Some(el) => {
                if !(matches!(d, Dir::Left | Dir::Right) && ui.step(el, d)) {
                    let all = ui.candidates();
                    let next = match all.iter().find(|c| c.0 == el) {
                        Some(from) => {
                            let others: Vec<(u64, Rect)> = all.iter().copied().filter(|c| c.0 != el).collect();
                            let rects: Vec<Rect> = others.iter().map(|c| c.1).collect();
                            next_focus(from.1, &rects, d).map(|i| others[i])
                        }
                        None => all.first().copied(),
                    };
                    focus_on(ui, st, next);
                }
            }
        }
    }
    st.confirm = confirm;
    st.back = back;
    st.dir = dir;
}

/// The door's cursor: where it is, whether it is out, and the law's carried feel.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DoorCursor {
    pub pos: Option<(f64, f64)>,
    pub out: bool,
    pub feel: PadCursorState,
}

/// What the cursor frame reads: the law's assist switch and speed, the screen and a control near a point.
pub struct CursorEnv<'a> {
    /// The assisted law (`law.assist()`), else DFU's linear step.
    pub assist: bool,
    /// Pixels a second at a full lean, and the law's own (`law.SPEED`).
    pub speed: f64,
    pub law_speed: f64,
    pub bounds: (f64, f64),
    pub near: &'a dyn Fn(f64, f64) -> Option<[f64; 4]>,
}

/// `padDoorCursorFrame`: one frame of the door's cursor. Answers whether it moved.
pub fn pad_door_cursor_frame(p: &PadSnapshot, cur: &mut DoorCursor, dt: f64, env: &CursorEnv) -> bool {
    let h = axis(p, 0);
    let v = -axis(p, 1);
    let live = h.hypot(v) > DOOR_CURSOR_DEADZONE;
    if !cur.out && !live {
        return false;
    }
    if !cur.out {
        cur.out = true;
        cur.pos.get_or_insert((env.bounds.0 / 2.0, env.bounds.1 / 2.0));
    }
    let at = cur.pos.unwrap_or((env.bounds.0 / 2.0, env.bounds.1 / 2.0));
    let (dx, dy) = if env.assist {
        let target = (env.near)(at.0, at.1).and_then(|r| pull_target(r, at));
        step_pad_cursor(
            &mut cur.feel,
            h,
            v,
            dt,
            DOOR_CURSOR_DEADZONE,
            env.speed,
            target.is_some_and(|t| t.inside),
            target,
            at,
        )
    } else if live {
        linear_pad_cursor_step(h, v, dt, env.speed / env.law_speed)
    } else {
        return false;
    };
    if dx.abs() < 0.05 && dy.abs() < 0.05 {
        return false;
    }
    cur.pos = Some(((at.0 + dx).clamp(0.0, env.bounds.0 - 1.0), (at.1 + dy).clamp(0.0, env.bounds.1 - 1.0)));
    true
}

/// `law.pullTarget([near], x, y)`: `pullTargetAmong` at the law's pull radius.
fn pull_target(r: [f64; 4], at: (f64, f64)) -> Option<PullTarget> {
    pull_target_among(&[r], at.0, at.1, CURSOR_PULL_RADIUS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui_systems::gamepad::PadButton;

    fn pad(buttons: &[usize], axes: [f64; 2]) -> PadSnapshot {
        let mut b = vec![PadButton::default(); 17];
        for &i in buttons {
            b[i].pressed = true;
        }
        PadSnapshot {
            mapping: "standard".into(),
            connected: true,
            axes: axes.to_vec(),
            buttons: b,
            ..Default::default()
        }
    }

    #[test]
    fn stick_keeps_its_diagonal() {
        let p = pad(&[], [0.6, 0.7]);
        assert_eq!(pad_direction(&p, None, true), Some(Dir::Down));
        assert_eq!(pad_direction(&p, Some(Dir::Right), true), Some(Dir::Right));
        assert_eq!(pad_direction(&p, None, false), None);
        assert_eq!(pad_direction(&pad(&[pad::LEFT], [0.9, 0.0]), None, true), Some(Dir::Left));
    }

    #[test]
    fn next_focus_prefers_in_line() {
        let r = |x, y| Rect { x, y, w: 10.0, h: 10.0 };
        let from = r(0.0, 0.0);
        let c = [r(100.0, 0.0), r(40.0, 40.0), r(-50.0, 0.0)];
        assert_eq!(next_focus(from, &c, Dir::Right), Some(0));
        assert_eq!(next_focus(from, &c, Dir::Down), Some(1));
        assert_eq!(next_focus(from, &c, Dir::Up), None);
    }

    struct Menu {
        items: Vec<(u64, Rect)>,
        focused: Option<u64>,
        pressed: Vec<u64>,
    }
    impl DoorUi for Menu {
        fn candidates(&self) -> Vec<(u64, Rect)> {
            self.items.clone()
        }
        fn active(&self) -> Option<u64> {
            self.focused
        }
        fn connected(&self, id: u64) -> bool {
            self.items.iter().any(|c| c.0 == id)
        }
        fn focus(&mut self, id: u64) {
            self.focused = Some(id);
        }
        fn press(&mut self, id: u64) {
            self.pressed.push(id);
        }
        fn back(&mut self) {}
        fn step(&mut self, _: u64, _: Dir) -> bool {
            false
        }
    }

    #[test]
    fn first_press_focuses_then_walks_and_repeats() {
        let r = |y| Rect { x: 0.0, y, w: 100.0, h: 20.0 };
        let mut m = Menu { items: vec![(1, r(0.0)), (2, r(30.0)), (3, r(60.0))], focused: None, pressed: vec![] };
        let mut st = DoorState::default();
        pad_door_frame(&pad(&[pad::A], [0.0, 0.0]), &mut m, &mut st, 0.0, true);
        assert_eq!(m.focused, Some(1));
        pad_door_frame(&pad(&[], [0.0, 0.0]), &mut m, &mut st, 16.0, true);
        pad_door_frame(&pad(&[pad::DOWN], [0.0, 0.0]), &mut m, &mut st, 32.0, true);
        assert_eq!(m.focused, Some(2));
        pad_door_frame(&pad(&[pad::DOWN], [0.0, 0.0]), &mut m, &mut st, 300.0, true);
        assert_eq!(m.focused, Some(2), "no repeat before the delay");
        pad_door_frame(&pad(&[pad::DOWN], [0.0, 0.0]), &mut m, &mut st, 32.0 + REPEAT_DELAY_MS, true);
        assert_eq!(m.focused, Some(3));
        pad_door_frame(&pad(&[pad::A], [0.0, 0.0]), &mut m, &mut st, 500.0, true);
        assert_eq!(m.pressed, vec![3]);
        // a redraw: the same button stands where it stood, under a new id
        m.items = vec![(11, r(0.0)), (12, r(30.0)), (13, r(60.0))];
        m.focused = None;
        pad_door_frame(&pad(&[], [0.0, 0.0]), &mut m, &mut st, 520.0, true);
        assert_eq!(m.focused, Some(13));
    }
}
