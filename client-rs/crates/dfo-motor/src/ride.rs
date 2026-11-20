//! Riding: the transport mode and its laws (src/systems/transport.js), a tamed dragon's flight
//! (src/systems/dragon/dragonFlight.js, src/player/dragonRide.js, dragonJourney.js's governor), and the numbers the
//! mount rig and the dragon's saddle compute (src/player/mountRig.js, dragonSaddle.js). The motor's own ride paths
//! (the speed, the height, the mounted jump, the flight's levitation) read these from `PlayerMotor::ride`.

use crate::jsmath::{atan2, cos, max, min, sin};
use crate::motor::{CLASSIC_TO_UNITY_RATIO, DF_WALK_BASE};

/// TransportManager.TransportModes, with the port's Dragon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TransportMode {
    #[default]
    Foot,
    Horse,
    Cart,
    Ship,
    Dragon,
}

/// The ride's classic base speed (PlayerSpeedChanger dfRideBase).
pub const DF_RIDE_BASE: f64 = 375.0;
/// The cart's (dfCartBase).
pub const DF_CART_BASE: f64 = 250.0;
/// A mounted jump's flat multiplier (AcrobatMotor.HandleJumpInput).
pub const HORSE_JUMP_MULTIPLIER: f64 = 1.75;
/// The rider's eye over the feet: 0.09 under the ride capsule's top.
pub const RIDE_EYE_HEIGHT: f64 = 2.51;

/// transport.js isRiding.
pub fn is_riding(m: TransportMode) -> bool {
    matches!(
        m,
        TransportMode::Horse | TransportMode::Cart | TransportMode::Dragon
    )
}

/// transport.js isHorseRide: the horse or the cart.
pub fn is_horse_ride(m: TransportMode) -> bool {
    matches!(m, TransportMode::Horse | TransportMode::Cart)
}

/// transport.js rideBaseFor.
pub fn ride_base_for(m: TransportMode) -> f64 {
    if m == TransportMode::Cart {
        DF_CART_BASE
    } else {
        DF_RIDE_BASE
    }
}

/// transport.js toggleMount: mounted dismounts; on foot the horse, then the cart, then the dragon.
pub fn toggle_mount(
    m: TransportMode,
    has_horse: bool,
    has_cart: bool,
    has_dragon: bool,
) -> TransportMode {
    if is_riding(m) {
        TransportMode::Foot
    } else if has_horse {
        TransportMode::Horse
    } else if has_cart {
        TransportMode::Cart
    } else if has_dragon {
        TransportMode::Dragon
    } else {
        m
    }
}

/// motor.js rideSpeed: GetBaseSpeed's riding arm, undragged.
pub fn ride_speed(live: f64, ride_base: f64) -> f64 {
    (live + ride_base) / CLASSIC_TO_UNITY_RATIO
}

/// motor.js runSpeed's riding arm: the ride speed times the run multiplier.
pub fn ride_run_speed(live: f64, running: f64, ride_base: f64) -> f64 {
    ((live + ride_base) / CLASSIC_TO_UNITY_RATIO) * (1.35 + running / 200.0)
}

/// A mod's word on a gallop (transport.js setCanRunOverride): Some(answer), or None for DFU's.
pub type CanRunFn = Box<dyn Fn(TransportMode) -> Option<bool>>;
/// Horse care's word on a gallop after the mod's (setGallopGate): Some(answer), or None for no word.
pub type GallopFn = Box<dyn Fn(TransportMode, Option<bool>) -> Option<bool>>;
/// Horse care's walk (setRideWalk): true where the ride walks; `run_asked` is the run mode.
pub type WalkFn = Box<dyn Fn(TransportMode, bool) -> bool>;

/// The hosts' words on the ride's pace; none set is DFU's ride.
#[derive(Default)]
pub struct RideGates {
    pub can_run: Option<CanRunFn>,
    pub gallop: Option<GallopFn>,
    pub walk: Option<WalkFn>,
}

impl RideGates {
    /// transport.js canRunUnlessRiding.
    pub fn can_run_unless_riding(&self, m: TransportMode) -> bool {
        let mods = self.can_run.as_ref().and_then(|f| f(m));
        self.gallop
            .as_ref()
            .and_then(|f| f(m, mods))
            .or(mods)
            .unwrap_or(!is_riding(m))
    }

    /// transport.js rideWalks.
    pub fn ride_walks(&self, m: TransportMode, run_asked: bool) -> bool {
        is_riding(m) && self.walk.as_ref().is_some_and(|f| f(m, run_asked))
    }
}

/// The motor's ride state: the mode the host set, its pace, the dragon's flight where one is registered.
#[derive(Default)]
pub struct Ride {
    /// PlayerMotor.transportMode (set it through `PlayerMotor::set_transport_mode`).
    pub mode: TransportMode,
    /// PlayerMotor.rideSpeedScale: the horse's own pace (non-finite or not positive rides at 1).
    pub speed_scale: f64,
    /// PlayerMotor.rideWalking: the last step's ride took the walk.
    pub walking: bool,
    pub gates: RideGates,
    /// dragonRide.js, registered on the motor (`registerRideStep` and its fly hooks); None is none registered.
    pub dragon: Option<DragonRide>,
    /// PlayerMotor.carriedYaw: the turns the world gave the body.
    pub carried_yaw: f64,
}

impl Ride {
    /// A ride on foot at pace 1, nothing registered.
    pub fn new() -> Self {
        Ride {
            speed_scale: 1.0,
            ..Default::default()
        }
    }

    /// motor.js _rideScale.
    pub fn scale(&self) -> f64 {
        let k = self.speed_scale;
        if k.is_finite() && k > 0.0 {
            k
        } else {
            1.0
        }
    }

    /// motor.js _rideBaseNow: the walk's base where horse care walks the ride, else the mode's.
    pub fn base_now(&self, run_mode: bool) -> f64 {
        if self.gates.ride_walks(self.mode, run_mode) {
            DF_WALK_BASE
        } else {
            ride_base_for(self.mode)
        }
    }

    /// motor.js flySpeedMult: the dragon's pace multiple (1 with none registered).
    pub fn fly_mult(&self) -> f64 {
        let mut k = 1.0;
        if let Some(d) = &self.dragon {
            let v = d.flight.fly_mult();
            if v.is_finite() && v > 0.0 {
                k *= v;
            }
        }
        k
    }

    /// motor.js flySink.
    pub fn fly_sink(&self) -> f64 {
        let mut k = 0.0;
        if let Some(d) = &self.dragon {
            let v = d.sink();
            if v.is_finite() && v > 0.0 {
                k += v;
            }
        }
        k
    }

    /// motor.js flyHold: the cruise's climb or dive in -1..1, or None.
    pub fn fly_hold(&self) -> Option<f64> {
        let v = self.dragon.as_ref()?.hold()?;
        if !v.is_finite() {
            return None;
        }
        Some(max(-1.0, min(1.0, v)))
    }
}

/// Jump held this long, mounted, takes the dragon up, s.
pub const TAKEOFF_HOLD_S: f64 = 0.4;
/// Its pace aloft, m/s.
pub const DRAGON_FLY_SPEED: f64 = 25.0;
/// The motor's levitating pace the flight is a multiple of.
pub const LEVITATE_PACE: f64 = crate::client::LEVITATE_MOVE_SPEED;
/// Aloft at least this long before the ground lands it, s.
pub const DRAGON_LAND_AFTER_S: f64 = 0.6;
/// A winded dragon's sink aloft, of its pace.
pub const DRAGON_GLIDE_SINK: f64 = 0.35;
/// Airborne this long on the dragon, not flying, it takes to the air, s.
pub const DRAGON_CATCH_S: f64 = 1.2;
/// A rider off the dragon in the air sinks at this many of the levitating pace.
pub const DRAGON_SET_DOWN_SINK: f64 = 2.0;
/// The cruise's height over what is under the rider, m.
pub const DRAGON_CRUISE_M: f64 = 60.0;
/// The governor's band, m.
pub const DRAGON_CRUISE_BAND_M: f64 = 15.0;

/// dragonJourney.js cruiseHold: the climb (1) or dive (-1) that holds the cruise height.
pub fn cruise_hold(height_over: f64) -> f64 {
    if !height_over.is_finite() {
        return 0.0;
    }
    max(
        -1.0,
        min(1.0, (DRAGON_CRUISE_M - height_over) / DRAGON_CRUISE_BAND_M),
    )
}

/// What the flight says happened in a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    TookOff,
    Landed,
}

/// dragonFlight.js createDragonFlight: one rider's flight.
#[derive(Clone, Debug, Default)]
pub struct DragonFlight {
    aloft: bool,
    held: f64,
    air: f64,
    winded: bool,
}

/// One flight step's word.
#[derive(Clone, Copy, Debug)]
pub struct FlightStep {
    pub mounted: bool,
    /// None where the host does not say (outdoors); Some(false) indoors lands it.
    pub outdoors: Option<bool>,
    pub jump: bool,
    pub grounded: bool,
    pub winded: bool,
}

impl DragonFlight {
    /// On the ground, nothing held.
    pub fn new() -> Self {
        Self::default()
    }

    /// Down: answers whether it was aloft.
    pub fn land(&mut self) -> bool {
        let was = self.aloft;
        self.aloft = false;
        self.held = 0.0;
        self.air = 0.0;
        was
    }

    /// One step of the motor.
    pub fn step(&mut self, dt: f64, s: FlightStep) -> Option<Heard> {
        self.winded = s.winded;
        if !s.mounted || s.outdoors == Some(false) {
            return if self.land() {
                Some(Heard::Landed)
            } else {
                None
            };
        }
        if self.aloft {
            self.air += dt;
            return if s.grounded && self.air >= DRAGON_LAND_AFTER_S {
                self.land();
                Some(Heard::Landed)
            } else {
                None
            };
        }
        self.held = if s.jump { self.held + dt } else { 0.0 };
        if self.held < TAKEOFF_HOLD_S || self.winded {
            return None;
        }
        self.aloft = true;
        self.held = 0.0;
        self.air = 0.0;
        Some(Heard::TookOff)
    }

    /// Into the air whatever the jump and the breath: false if already aloft.
    pub fn lift(&mut self) -> bool {
        if self.aloft {
            return false;
        }
        self.aloft = true;
        self.held = 0.0;
        self.air = 0.0;
        true
    }

    pub fn aloft(&self) -> bool {
        self.aloft
    }

    /// The levitating pace's multiple while aloft.
    pub fn fly_mult(&self) -> f64 {
        if self.aloft {
            DRAGON_FLY_SPEED / LEVITATE_PACE
        } else {
            1.0
        }
    }

    /// The sink aloft: none unless winded.
    pub fn sink(&self) -> f64 {
        if self.aloft && self.winded {
            DRAGON_GLIDE_SINK
        } else {
            0.0
        }
    }
}

/// dragonRide.js's journey state: cruising while a journey flies it, coming down after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Cruise {
    #[default]
    Off,
    Cruise,
    Down,
}

/// dragonRide.js: a tamed dragon's flight on the motor.
#[derive(Clone, Debug)]
pub struct DragonRide {
    pub flight: DragonFlight,
    falling: f64,
    settling: bool,
    mounted: bool,
    mode: Option<TransportMode>,
    cruise: Cruise,
    over: f64,
    /// Horse care's word on the dragon's breath (setDragonWindedSource), read at each step and hold.
    pub winded: bool,
    /// What the flight said since the host last took it ('took-off', 'landed'), in order.
    pub heard: Vec<Heard>,
}

impl Default for DragonRide {
    fn default() -> Self {
        DragonRide {
            flight: DragonFlight::new(),
            falling: 0.0,
            settling: false,
            mounted: false,
            mode: None,
            cruise: Cruise::Off,
            over: f64::INFINITY,
            winded: false,
            heard: Vec::new(),
        }
    }
}

impl DragonRide {
    /// On the ground, nothing heard (dragonRide.js _resetDragonFlight).
    pub fn new() -> Self {
        Self::default()
    }

    /// dragonRideStep: one motor update's ride step, before the motor moves. `feet_y` is the motor's feet height and
    /// `water` its water surface: the JS reads `Number(waterSurfaceY)`, so no water reads as a sea at 0.
    pub fn step(
        &mut self,
        dt: f64,
        mode: TransportMode,
        grounded: bool,
        feet_y: f64,
        water: Option<f64>,
        jump: bool,
    ) {
        let mounted = mode == TransportMode::Dragon;
        self.mode = Some(mode);
        self.mounted = mounted;
        self.over = height_over(feet_y, water);
        let winded = self.winded;
        if self.cruise == Cruise::Cruise
            && mounted
            && !winded
            && !self.flight.aloft()
            && self.flight.lift()
        {
            self.heard.push(Heard::TookOff);
        }
        let was_aloft = self.flight.aloft();
        let what = self.flight.step(
            dt,
            FlightStep {
                mounted,
                outdoors: None,
                jump,
                grounded,
                winded,
            },
        );
        if self.cruise == Cruise::Down && !self.flight.aloft() {
            self.cruise = Cruise::Off;
        }
        if what == Some(Heard::Landed) && was_aloft && !mounted && !grounded {
            self.settling = true;
        }
        if self.settling && (grounded || mounted) {
            self.settling = false;
        }
        self.falling = if mounted && !grounded && !self.flight.aloft() {
            self.falling + dt
        } else {
            0.0
        };
        if self.falling >= DRAGON_CATCH_S && self.flight.lift() {
            self.falling = 0.0;
            self.heard.push(Heard::TookOff);
        }
        if let Some(w) = what {
            self.heard.push(w);
        }
    }

    /// The fly sink registered for the dragon: the set-down's, else the flight's.
    pub fn sink(&self) -> f64 {
        if self.settling {
            DRAGON_SET_DOWN_SINK
        } else {
            self.flight.sink()
        }
    }

    /// The fly hold registered for the dragon: the cruise's governor, the dive after it, else None.
    pub fn hold(&self) -> Option<f64> {
        if !self.flight.aloft() || !self.mounted || self.winded {
            return None;
        }
        match self.cruise {
            Cruise::Cruise => Some(cruise_hold(self.over)),
            Cruise::Down => Some(-1.0),
            Cruise::Off => None,
        }
    }

    /// setDragonCruise: the Overworld's word each frame.
    pub fn set_cruise(&mut self, on: bool) {
        if on {
            if self.mounted {
                self.cruise = Cruise::Cruise;
            }
        } else if self.cruise == Cruise::Cruise {
            self.cruise = Cruise::Down;
        }
    }

    /// dragonAloft: in the air on the dragon, or being set down off it (the hosts' levitation term).
    pub fn aloft(&self) -> bool {
        self.flight.aloft() || self.settling
    }

    /// dragonMounted: the last step's word.
    pub fn mounted(&self) -> bool {
        self.mounted
    }

    /// rideModeNow.
    pub fn mode_now(&self) -> Option<TransportMode> {
        self.mode
    }

    /// dragonCruising.
    pub fn cruising(&self) -> bool {
        self.cruise == Cruise::Cruise
    }

    /// The last step's height over the ground or the sea.
    pub fn over(&self) -> f64 {
        self.over
    }
}

/// dragonRide.js heightOver: no ground height (the collider's floor is -Infinity), so the sea's.
fn height_over(feet_y: f64, water: Option<f64>) -> f64 {
    let sea = water.unwrap_or(0.0);
    let under = max(
        f64::NEG_INFINITY,
        if sea.is_finite() {
            sea
        } else {
            f64::NEG_INFINITY
        },
    );
    if under.is_finite() {
        feet_y - under
    } else {
        f64::INFINITY
    }
}

/// mountRig.js setMode's numbers: the mode the motor is set to (a Dragon not held is Foot), or None where a ride
/// is barred (`barred`: the PvP rules' refusal stands now).
pub fn mount_mode(mode: TransportMode, has_dragon: bool, barred: bool) -> Option<TransportMode> {
    let mode = if mode == TransportMode::Dragon && !has_dragon {
        TransportMode::Foot
    } else {
        mode
    };
    if is_riding(mode) && barred {
        None
    } else {
        Some(mode)
    }
}

/// EnhancedRiding's terrain ring (rrRealism.js RR_RIDING.samples).
pub const TERRAIN_SAMPLES: usize = 16;
/// `PitchMaxLimit = terrainAngle + 18`.
pub const PITCH_MAX_OFFSET: f64 = 18.0;
/// LookPitchRatio.
pub const LOOK_PITCH_RATIO: f64 = 2.6;

/// mountRig.js's terrain ring and the angle OnGUI averages from it.
#[derive(Clone, Debug)]
pub struct TerrainRing {
    pub angles: [f64; TERRAIN_SAMPLES],
    pub idx: usize,
    pub angle: f64,
}

impl Default for TerrainRing {
    fn default() -> Self {
        TerrainRing {
            angles: [0.0; TERRAIN_SAMPLES],
            idx: 0,
            angle: 0.0,
        }
    }
}

impl TerrainRing {
    /// Where the ground ahead is asked: one unit along the look's yaw.
    pub fn ahead(x: f64, z: f64, yaw: f64) -> (f64, f64) {
        (x + sin(yaw), z + cos(yaw))
    }

    /// The frame's sample (mountRig.js frame): the ground here against one unit ahead, kept where both are finite.
    pub fn sample(&mut self, here: f64, ahead: f64) {
        if here.is_finite() && ahead.is_finite() {
            self.angles[self.idx] = atan2(here - ahead, 1.0) * 100.0;
            self.idx += 1;
            if self.idx >= TERRAIN_SAMPLES {
                self.idx = 0;
            }
        }
    }

    /// rrTerrainFollow: the ring's average over `samples + soften`, or 0 when not following; kept as the angle.
    pub fn follow(&mut self, soften: f64, following: bool) -> f64 {
        self.angle = if !following {
            0.0
        } else {
            let mut sum = 0.0;
            for a in self.angles {
                sum += a;
            }
            sum / (TERRAIN_SAMPLES as f64 + soften)
        };
        self.angle
    }

    /// The look's pitch floor while riding a horse with enhanced riding on and the game not paused, else None.
    pub fn pitch_floor(&self, enhanced: bool, horse_ride: bool, paused: bool) -> Option<f64> {
        if enhanced && horse_ride && !paused {
            Some(self.angle + PITCH_MAX_OFFSET)
        } else {
            None
        }
    }
}

/// lookFilter.js PITCH_FLOOR: the look's own floor, radians.
pub const PITCH_FLOOR: f64 = (75.0 * std::f64::consts::PI) / 180.0;

/// lookFilter.js pitchFloor: the floor a provider's limit (degrees, down-positive) sets, in radians, clamped to
/// PITCH_FLOOR; None or a non-finite limit is PITCH_FLOOR.
pub fn look_pitch_floor(limit_deg: Option<f64>) -> f64 {
    match limit_deg {
        Some(d) if d.is_finite() => {
            min((max(d, -90.0) * std::f64::consts::PI) / 180.0, PITCH_FLOOR)
        }
        _ => PITCH_FLOOR,
    }
}

/// mountRig.js liftForLook's yAdj: `pitch` the look's (radians, up positive).
pub fn riding_y_adj(pitch: f64, terrain_angle: f64) -> f64 {
    let pitch_deg = -((pitch * 180.0) / std::f64::consts::PI);
    (pitch_deg - terrain_angle - 10.0) * LOOK_PITCH_RATIO
}

/// dragonSaddle.js draw's rectangle: the picture as wide as the screen along its bottom, over the HUD's band.
/// Answers [x, y, w, h].
pub fn saddle_rect(ui_w: f64, ui_h: f64, pic_w: f64, pic_h: f64, hud_offset: f64) -> [f64; 4] {
    let w = ui_w;
    let h = (pic_h * w) / pic_w;
    [0.0, ui_h - h - hud_offset, w, h]
}
