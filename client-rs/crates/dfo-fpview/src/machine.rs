//! The swing machine's frame clock, ported from src/characters/weaponStates.js (DFU's WeaponManager and
//! FPSWeapon.AnimateWeapon): which state and frame the first-person weapon shows, tick by tick, and when a strike's
//! frames say its hit frame comes. The machine here only paces the picture. The hit frame is a cue for the picture
//! and its sound; whether a blow lands, and for how much, is the server's rule.
use dfo_render::fp_weapon::WeaponState;

/// FormulaHelper's classicFrameUpdate.
pub const CLASSIC_FRAME_UPDATE: f64 = 980.0;
/// GameManager.classicUpdateInterval: the bow's tick and the idle bow's settle.
pub const CLASSIC_UPDATE_INTERVAL: f64 = 0.0625;
/// DFU's frame at Speed 50: the swing law's middle.
pub const SWING_BASE_FRAME: f64 = (3.0 * (115.0 - 50.0)) / CLASSIC_FRAME_UPDATE;
pub const SWING_TEMPO_AT_0: f64 = 1.4;
pub const SWING_TEMPO_AT_100: f64 = 0.6;
pub const SWING_HEFT_FREE_KG: f64 = 2.5;
pub const SWING_HEFT_PER_KG: f64 = 0.045;
pub const SWING_HEFT_MAX: f64 = 0.35;
pub const SWING_TWO_HANDED: f64 = 1.06;
pub const SWING_FRAME_MIN: f64 = 0.09;
pub const SWING_FRAME_MAX: f64 = 0.4;
/// The most every pace modifier together quickens a swing, in percent.
pub const SWING_PACE_MOST: f64 = 50.0;
pub const MAX_GESTURE_SECONDS: f64 = 1.0;
pub const MAX_BOW_HELD_DRAWN_SECONDS: f64 = 10.0;
pub const ATTACK_THRESHOLD: f64 = 0.05;
/// WeaponManager's equip delays in milliseconds, by weapon slot.
pub const EQUIP_DELAY_TIMES: [u32; 18] =
    [500, 700, 1200, 900, 900, 1800, 1600, 1700, 1700, 3000, 3400, 2000, 2200, 2000, 2200, 2000, 4000, 5000];
pub const HIT_FRAME_MELEE: i32 = 2;
pub const HIT_FRAME_BOW: i32 = 5;
pub const BOW_SOUND_FRAME: i32 = 4;
/// The fully drawn bow: the draw holds here, and an idle drawn bow rests here.
pub const BOW_DRAWN_HOLD_FRAME: i32 = 3;
/// The unarmed strike to the left plays its own eight ticks, up and back down.
pub const LEFT_UNARMED_ANIMS: [i32; 8] = [0, 1, 2, 3, 4, 2, 1, 0];
/// MouseDirections a click attack rolls among.
pub const CLICK_ATTACK_DIRECTIONS: [&str; 6] = ["UpRight", "Left", "Right", "DownLeft", "Down", "DownRight"];

/// A frame count per state, in WeaponState order. None is a state the table does not name: it plays five frames.
pub type FrameTable = [Option<i32>; 7];
pub const MELEE_NUM_FRAMES: FrameTable = [Some(1), Some(5), Some(5), Some(5), Some(5), Some(5), Some(5)];
pub const BOW_NUM_FRAMES: FrameTable = [Some(1), Some(7), None, None, None, None, Some(4)];
/// The Thunderlock's strip: seven frames on every strike direction.
pub const THUNDERLOCK_NUM_FRAMES: FrameTable = [Some(1), Some(7), Some(7), Some(7), Some(7), Some(7), Some(7)];
/// The quickest melee swing: five frames at the shortest frame.
pub const SWING_FLOOR_S: f64 = 5.0 * SWING_FRAME_MIN;
/// The share of a melee strike its hit frame comes at.
pub const MELEE_HIT_SHARE: f64 = HIT_FRAME_MELEE as f64 / 5.0;

/// A state's name as the JS spells it.
pub fn state_name(s: WeaponState) -> &'static str {
    use WeaponState::*;
    match s {
        Idle => "Idle",
        StrikeDown => "StrikeDown",
        StrikeDownLeft => "StrikeDownLeft",
        StrikeLeft => "StrikeLeft",
        StrikeRight => "StrikeRight",
        StrikeDownRight => "StrikeDownRight",
        StrikeUp => "StrikeUp",
    }
}

/// The state a name spells, or None.
pub fn state_named(name: &str) -> Option<WeaponState> {
    use WeaponState::*;
    [Idle, StrikeDown, StrikeDownLeft, StrikeLeft, StrikeRight, StrikeDownRight, StrikeUp]
        .into_iter()
        .find(|s| state_name(*s) == name)
}

/// The weapon in the hand as the swing law reads it (src/combat/swingLaw.js's reader answer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wield {
    pub weight: f64,
    pub strength: f64,
    pub two_handed: bool,
    pub short_blade: bool,
}

/// A wielder the port knows (the JS's `ctx.entity`): the player's own machine. Its swing runs on the port's swing
/// law instead of DFU's line. `pace_pct` is the sum of the positive pace modifiers (mastery, martial powers), as the
/// client was told it; `override_tick` a mod's GetMeleeWeaponAnimTime answer in seconds a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwingCtx {
    pub weapon_type: i32,
    pub wield: Option<Wield>,
    pub pace_pct: f64,
    pub override_tick: Option<f64>,
}

/// The tempo at a Speed: 1 at 50, a straight line to 1.4 at 0 and 0.6 at 100.
pub fn swing_tempo(speed: f64) -> f64 {
    let s = (if speed.is_finite() { speed } else { 50.0 }).clamp(0.0, 100.0);
    1.0 + ((50.0 - s) / 100.0) * (SWING_TEMPO_AT_0 - SWING_TEMPO_AT_100)
}

/// The heft: a weapon's weight as the arm feels it against Strength.
pub fn swing_heft(weight_kg: f64, strength: f64) -> f64 {
    let w = (if weight_kg.is_finite() { weight_kg } else { 0.0 }).max(0.0);
    let st = (if strength.is_finite() { strength } else { 50.0 }).clamp(0.0, 100.0);
    let load = (w * (150.0 - st)) / 100.0;
    1.0 + SWING_HEFT_MAX.min(((load - SWING_HEFT_FREE_KG) * SWING_HEFT_PER_KG).max(0.0))
}

/// SWING_HANDLING's row for a WeaponTypes id: 1 for anything it does not name.
fn handling_row(weapon_type: i32) -> f64 {
    match weapon_type {
        0 | 1 => 1.0,
        2 | 3 => 0.97,
        4 | 5 | 15 | 16 => 0.9,
        6 | 7 => 1.03,
        8 | 9 | 12 | 13 => 1.05,
        10 | 11 => 1.06,
        _ => 1.0,
    }
}

/// The handling: each weapon's own tempo; a short blade handles as a dagger, two hands cost SWING_TWO_HANDED.
pub fn swing_handling(weapon_type: i32, two_handed: bool, short_blade: bool) -> f64 {
    let row = if short_blade { handling_row(4) } else { handling_row(weapon_type) };
    row * if two_handed { SWING_TWO_HANDED } else { 1.0 }
}

/// Seconds a frame of a melee swing at a Speed, with the weapon's heft and handling.
pub fn swing_frame_seconds(speed: f64, heft: f64, handling: f64) -> f64 {
    SWING_FRAME_MIN.max(SWING_FRAME_MAX.min(SWING_BASE_FRAME * swing_tempo(speed) * heft * handling))
}

fn paced(t: f64, ctx: &SwingCtx) -> f64 {
    if !(t > 0.0) {
        return t;
    }
    let pct = SWING_PACE_MOST.min(ctx.pace_pct.max(0.0));
    if pct > 0.0 {
        SWING_FRAME_MIN.max(t / (1.0 + pct / 100.0))
    } else {
        t
    }
}

fn law_frame(speed: f64, ctx: &SwingCtx, short_blade_counts: bool) -> f64 {
    let heft = ctx.wield.map_or(1.0, |w| swing_heft(w.weight, w.strength));
    let two = ctx.wield.is_some_and(|w| w.two_handed);
    let short = short_blade_counts && ctx.wield.is_some_and(|w| w.short_blade);
    paced(swing_frame_seconds(speed, heft, swing_handling(ctx.weapon_type, two, short)), ctx)
}

/// getMeleeWeaponAnimTime: seconds a frame. A known wielder swings on the port's law, anyone else on DFU's line.
/// A mod's override rides only on a known wielder's `SwingCtx`; the JS also asks it without one.
pub fn melee_anim_time(live_speed: f64, ctx: Option<&SwingCtx>) -> f64 {
    match ctx {
        Some(c) => match c.override_tick {
            Some(o) => paced(o, c),
            None => law_frame(live_speed, c, true),
        },
        None => (3.0 * (115.0 - live_speed)) / CLASSIC_FRAME_UPDATE,
    }
}

/// DFU's bow cooldown in seconds.
pub fn bow_cooldown_time(live_speed: f64) -> f64 {
    (10.0 * (100.0 - live_speed) + 800.0) / CLASSIC_FRAME_UPDATE
}

/// A known wielder's bow reloads on the swing law: what is left of a five-frame swing once the draw and the loose
/// have played. Anyone else pays DFU's cooldown.
pub fn bow_reload_seconds(live_speed: f64, ctx: Option<&SwingCtx>) -> f64 {
    let Some(c) = ctx else { return bow_cooldown_time(live_speed) };
    let frame = law_frame(live_speed, c, false);
    let draw_and_loose = (BOW_NUM_FRAMES[6].unwrap_or(5) + HIT_FRAME_BOW) as f64 * CLASSIC_UPDATE_INTERVAL;
    (5.0 * frame - draw_and_loose).max(0.0)
}

/// TrackMouseAttack's 15-degree sections: the six directions a drag swings.
pub fn gesture_direction(angle_deg: f64) -> &'static str {
    let mut a = angle_deg % 360.0;
    if a < 0.0 {
        a += 360.0;
    }
    let s = (a / 15.0).ceil();
    if s <= 1.0 || s == 24.0 {
        "Right"
    } else if s <= 11.0 {
        "Up"
    } else if s <= 13.0 {
        "Left"
    } else if s <= 17.0 {
        "DownLeft"
    } else if s <= 19.0 {
        "Down"
    } else {
        "DownRight"
    }
}

/// OnAttackDirection's interrupt rule: a strike in progress is not replaced, except a drawn bow's release.
pub fn can_change_state(is_bow: bool, current: WeaponState, next: WeaponState) -> bool {
    current == WeaponState::Idle || (is_bow && current == WeaponState::StrikeUp && next == WeaponState::StrikeDown)
}

/// What a step's ticks reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The strike reached its hit frame: a cue for the picture and its sound, not a hit.
    HitFrame,
    /// The strike ended and the machine is idle.
    Done,
    /// The bow's string sound frame.
    BowSound,
    /// A draw held too long was let down without a shot.
    Undraw,
}

/// The weapon machine (createWeaponMachine). `is_unarmed` is the screen weapon being bare hands or claws; the
/// caller sets it again whenever that changes. `ranged`, `frames`, `tick`, `cooldown` and `hit_frame` are the port's
/// own fields for its guns: None is the classic answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Machine {
    pub is_bow: bool,
    pub is_unarmed: bool,
    pub ranged: bool,
    pub frames: Option<FrameTable>,
    pub tick: Option<f64>,
    pub cooldown: Option<f64>,
    pub hit_frame: Option<i32>,
    pub state: WeaponState,
    pub frame: i32,
    pub ticks: i32,
    pub acc: f64,
    pub cooldown_until: f64,
    pub now: f64,
    pub bow_idle_drawn: bool,
    pub anim_index: usize,
    pub damage_done: bool,
    /// Ticks held on the strike's last frame (an off-hand blow's burden).
    pub hold: i32,
}

/// When a blow just begun reaches its hit frame and when it ends, in seconds from its first frame; `step` is one
/// tick as the frame rate plays it. `draw` marks a bow's draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Schedule {
    pub seconds: f64,
    pub hit_at: f64,
    pub step: f64,
    pub draw: bool,
}

/// A tick as a stepping caller plays it: whole frames of `dt`, or the tick itself without one.
fn step_of(tick: f64, dt: f64) -> f64 {
    if dt > 0.0 {
        dt * (tick / dt - 1e-9).ceil().max(1.0)
    } else {
        tick
    }
}

impl Machine {
    pub fn new(is_bow: bool, is_unarmed: bool) -> Self {
        Machine {
            is_bow,
            is_unarmed,
            ranged: is_bow,
            frames: None,
            tick: None,
            cooldown: None,
            hit_frame: None,
            state: WeaponState::Idle,
            frame: 0,
            ticks: 0,
            acc: 0.0,
            cooldown_until: 0.0,
            now: 0.0,
            bow_idle_drawn: false,
            anim_index: 0,
            damage_done: false,
            hold: 0,
        }
    }

    fn frames_in(&self, table: FrameTable, s: WeaponState) -> i32 {
        self.frames.unwrap_or(table)[s as usize].unwrap_or(5)
    }

    fn rest_frame(&self) -> i32 {
        if self.is_bow && self.bow_idle_drawn {
            BOW_DRAWN_HOLD_FRAME
        } else {
            0
        }
    }

    /// machineAttack: begin a strike. False while cooling down or mid-strike.
    pub fn attack(&mut self, s: WeaponState) -> bool {
        if self.now < self.cooldown_until || !can_change_state(self.is_bow, self.state, s) {
            return false;
        }
        self.state = s;
        // A bow keeps its frame unless it goes idle.
        if !self.is_bow || s == WeaponState::Idle {
            self.frame = 0;
            self.ticks = 0;
        }
        self.acc = 0.0;
        self.anim_index = 0;
        self.damage_done = false;
        self.hold = 0;
        true
    }

    /// machineGunBusy: a gun mid-shot or reloading.
    pub fn gun_busy(&self) -> bool {
        self.ranged && !self.is_bow && (self.state != WeaponState::Idle || self.now < self.cooldown_until)
    }

    /// machineCut: a technique cuts the swing in flight and waives the cooldown. Answers the machine as it was, or
    /// None when there was nothing to cut (a gun's shot and reload stand).
    pub fn cut(&mut self) -> Option<Machine> {
        if self.state == WeaponState::Idle && !(self.now < self.cooldown_until) {
            return None;
        }
        if self.ranged && !self.is_bow {
            return None;
        }
        let was = self.clone();
        self.state = WeaponState::Idle;
        self.frame = self.rest_frame();
        self.ticks = 0;
        self.acc = 0.0;
        self.hold = 0;
        self.anim_index = 0;
        self.damage_done = false;
        self.cooldown_until = self.now;
        Some(was)
    }

    /// machineCancelBowDraw: let a draw down without a shot; it costs the shot's cooldown.
    pub fn cancel_bow_draw(&mut self, live_speed: f64) -> bool {
        if !(self.is_bow && self.state == WeaponState::StrikeUp) {
            return false;
        }
        self.state = WeaponState::Idle;
        self.frame = 0;
        self.ticks = 0;
        self.acc = 0.0;
        self.cooldown_until = self.now + self.cooldown.unwrap_or_else(|| bow_cooldown_time(live_speed));
        true
    }

    /// strikeTicks: the ticks a melee strike takes from the frame it stands on to its end.
    pub fn strike_ticks(&self) -> i32 {
        if self.is_unarmed && self.state == WeaponState::StrikeLeft {
            return LEFT_UNARMED_ANIMS.len() as i32;
        }
        (self.frames_in(MELEE_NUM_FRAMES, self.state) - self.frame.max(0)).max(0)
    }

    /// blowSchedule: a melee strike's clock, said ahead. None for Idle and for ranged machines.
    pub fn blow_schedule(&self, live_speed: f64, ctx: Option<&SwingCtx>, dt: f64) -> Option<Schedule> {
        if self.state == WeaponState::Idle || self.ranged {
            return None;
        }
        let tick = self.tick.unwrap_or_else(|| melee_anim_time(live_speed, ctx));
        if !(tick > 0.0) || !tick.is_finite() {
            return None;
        }
        let step = step_of(tick, dt);
        if self.is_unarmed && self.state == WeaponState::StrikeLeft {
            let hit = LEFT_UNARMED_ANIMS.iter().position(|&f| f == HIT_FRAME_MELEE).unwrap_or(0);
            return Some(Schedule {
                seconds: LEFT_UNARMED_ANIMS.len() as f64 * step,
                hit_at: (hit + 1) as f64 * step,
                step,
                draw: false,
            });
        }
        let at = self.frame.max(0);
        Some(Schedule {
            seconds: (self.strike_ticks() + self.hold.max(0)) as f64 * step,
            hit_at: (self.hit_frame.unwrap_or(HIT_FRAME_MELEE) - at).max(0) as f64 * step,
            step,
            draw: false,
        })
    }

    /// shotSchedule: a bow's draw or release, timed as a blow is. None once loosed, or for anything but a bow.
    pub fn shot_schedule(&self, dt: f64) -> Option<Schedule> {
        if !self.is_bow || !matches!(self.state, WeaponState::StrikeDown | WeaponState::StrikeUp) {
            return None;
        }
        let tick = self.tick.unwrap_or(CLASSIC_UPDATE_INTERVAL);
        if !(tick > 0.0) || !tick.is_finite() {
            return None;
        }
        let at = self.frame.max(0);
        let draw_up = self.state == WeaponState::StrikeUp;
        if draw_up && at >= BOW_DRAWN_HOLD_FRAME {
            return None;
        }
        let hit_frame = self.hit_frame.unwrap_or(HIT_FRAME_BOW);
        if at >= hit_frame {
            return None;
        }
        let frames = self.frames.unwrap_or(BOW_NUM_FRAMES)[1].unwrap_or(7);
        let step = step_of(tick, dt);
        if draw_up {
            let t = (BOW_DRAWN_HOLD_FRAME - at) as f64 * step;
            return Some(Schedule { seconds: t, hit_at: t, step, draw: true });
        }
        Some(Schedule {
            seconds: (frames - at) as f64 * step,
            hit_at: (hit_frame - at) as f64 * step,
            step,
            draw: false,
        })
    }

    /// machineStep: advance by `dt` seconds. A tick steps once per call and drops its remainder (a coroutine resumes
    /// once a frame), except a gun's own clock, which keeps it.
    pub fn step(&mut self, dt: f64, live_speed: f64, ctx: Option<&SwingCtx>) -> Vec<Event> {
        self.now += dt;
        let mut events = Vec::new();
        if self.state == WeaponState::Idle {
            // An idle bow settles to its rest frame on the classic tick, but not while it cools down.
            let rest = self.rest_frame();
            if self.is_bow && self.frame != rest && self.now >= self.cooldown_until {
                self.acc += dt;
                if self.acc >= CLASSIC_UPDATE_INTERVAL {
                    self.acc = 0.0;
                    self.frame = rest;
                }
            }
            return events;
        }
        let frames = self.frames_in(if self.is_bow { BOW_NUM_FRAMES } else { MELEE_NUM_FRAMES }, self.state);
        let tick = self.tick.unwrap_or_else(|| {
            if self.is_bow {
                CLASSIC_UPDATE_INTERVAL
            } else {
                melee_anim_time(live_speed, ctx)
            }
        });
        self.acc += dt;
        while self.acc >= tick {
            self.acc = if self.tick.is_none() { 0.0 } else { self.acc - tick };
            if self.is_unarmed && self.state == WeaponState::StrikeLeft {
                self.frame = LEFT_UNARMED_ANIMS[self.anim_index];
                self.anim_index += 1;
                // The second visit to frame 2 is no second hit frame.
                if self.frame == HIT_FRAME_MELEE && !self.damage_done {
                    events.push(Event::HitFrame);
                    self.damage_done = true;
                }
                if self.anim_index >= LEFT_UNARMED_ANIMS.len() {
                    self.state = WeaponState::Idle;
                    self.frame = 0;
                    self.ticks = 0;
                    self.anim_index = 0;
                    self.damage_done = false;
                    events.push(Event::Done);
                    break;
                }
            } else if self.is_bow && self.state == WeaponState::StrikeUp {
                if self.frame < frames - 1 {
                    self.frame += 1;
                }
                self.ticks += 1;
                if self.ticks as f64 * tick > MAX_BOW_HELD_DRAWN_SECONDS {
                    self.cancel_bow_draw(live_speed);
                    events.push(Event::Undraw);
                    break;
                }
            } else {
                if self.hold > 0 && self.frame >= frames - 1 {
                    self.hold -= 1;
                    continue;
                }
                self.frame += 1;
                if self.is_bow && self.frame == BOW_SOUND_FRAME {
                    events.push(Event::BowSound);
                }
                let hit = self.hit_frame.unwrap_or(if self.is_bow { HIT_FRAME_BOW } else { HIT_FRAME_MELEE });
                if self.frame == hit {
                    events.push(Event::HitFrame);
                }
                if self.frame >= frames {
                    self.state = WeaponState::Idle;
                    self.frame = 0;
                    self.ticks = 0;
                    events.push(Event::Done);
                    if self.ranged {
                        self.cooldown_until = self.now + self.cooldown.unwrap_or_else(|| bow_cooldown_time(live_speed));
                    }
                    break;
                }
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dfu_swing_at_speed_50_takes_five_ticks_and_hits_on_the_second() {
        let mut m = Machine::new(false, false);
        assert!(m.attack(WeaponState::StrikeDown));
        let tick = melee_anim_time(50.0, None);
        let mut seen = Vec::new();
        for _ in 0..5 {
            seen.extend(m.step(tick, 50.0, None));
        }
        assert_eq!(seen, vec![Event::HitFrame, Event::Done]);
        assert_eq!(m.state, WeaponState::Idle);
    }

    #[test]
    fn the_unarmed_left_strike_runs_its_eight_ticks_with_one_hit_frame() {
        let mut m = Machine::new(false, true);
        m.attack(WeaponState::StrikeLeft);
        let mut frames = Vec::new();
        let mut hits = 0;
        for _ in 0..8 {
            hits += m.step(1.0, 50.0, None).iter().filter(|e| **e == Event::HitFrame).count();
            frames.push(m.frame);
        }
        assert_eq!(frames, vec![0, 1, 2, 3, 4, 2, 1, 0]);
        assert_eq!(hits, 1);
        assert_eq!(m.state, WeaponState::Idle);
    }
}
