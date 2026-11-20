//! src/world/deepWater/deepWaterRuntime.js: the deep water's load-grace clock. After a load or a teleport the heavy work
//! (the sea floor's spawns, the terrain's edits) waits 1.5 s; a location still loading holds it too, unless it has been
//! stuck for 12 s. The JS keeps this as module state with subscriber lists; here it is one value the host owns, and
//! the calls that fire the JS's transient reset answer `true` so the host runs its own resets.
//! The spawners' object list (src/world/deepWater/deepWaterTransients.js) is dfo-terrain's.

/// Seconds heavy work waits after a load lands or a teleport.
pub const LOAD_GRACE_SECONDS: f64 = 1.5;
/// A location load older than this is dropped as stuck.
pub const LOCATION_LOAD_STUCK_SECONDS: f64 = 12.0;

/// The clock's state, as it boots.
#[derive(Clone, Debug, PartialEq)]
pub struct DeepWaterRuntime {
    resume_at: f64,
    load_in_progress: bool,
    location_loads: u32,
    last_location_load_at: f64,
    refresh_pending: bool,
    terrain_updating: bool,
}

impl Default for DeepWaterRuntime {
    fn default() -> Self {
        Self {
            resume_at: 0.0,
            load_in_progress: false,
            location_loads: 0,
            last_location_load_at: 0.0,
            refresh_pending: false,
            terrain_updating: false,
        }
    }
}

impl DeepWaterRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    fn reset_transition(&mut self, at: f64, pending: bool) -> bool {
        self.location_loads = 0;
        self.resume_at = at;
        self.refresh_pending = pending;
        true
    }

    /// A load starts: no work at all until it lands. Fires the transient reset (answers `true`).
    pub fn load_started(&mut self) -> bool {
        self.load_in_progress = true;
        self.reset_transition(f64::INFINITY, false)
    }

    /// The load lands: 1.5 s more, then the player's area is refreshed.
    pub fn load_finished(&mut self, real_seconds: f64) {
        self.load_in_progress = false;
        self.resume_at = real_seconds + LOAD_GRACE_SECONDS;
        self.refresh_pending = true;
    }

    /// A teleport: the grace and a refresh after it. Fires the transient reset (answers `true`).
    pub fn teleported(&mut self, real_seconds: f64) -> bool {
        self.reset_transition(real_seconds + LOAD_GRACE_SECONDS, true)
    }

    pub fn location_load_began(&mut self, real_seconds: f64) {
        self.location_loads += 1;
        self.last_location_load_at = real_seconds;
    }

    pub fn location_load_ended(&mut self) {
        self.location_loads = self.location_loads.saturating_sub(1);
    }

    pub fn terrain_update_began(&mut self) {
        self.terrain_updating = true;
    }

    pub fn terrain_update_ended(&mut self) {
        self.terrain_updating = false;
    }

    /// Light work runs while the game plays and no load is in progress.
    pub fn can_run_light_runtime_work(&self, playing: bool) -> bool {
        playing && !self.load_in_progress
    }

    /// Heavy work also waits for the grace's clock.
    pub fn can_run_heavy_runtime_work(&self, real_seconds: f64, playing: bool) -> bool {
        self.can_run_light_runtime_work(playing) && real_seconds >= self.resume_at
    }

    fn any_location_loading(&mut self, real_seconds: f64) -> bool {
        if self.location_loads == 0 {
            return false;
        }
        if real_seconds - self.last_location_load_at > LOCATION_LOAD_STUCK_SECONDS {
            self.location_loads = 0;
            return false;
        }
        true
    }

    /// Heavy work paused, or a location still loading (a stuck one is dropped here).
    pub fn load_grace_active(&mut self, real_seconds: f64, playing: bool) -> bool {
        if !self.can_run_heavy_runtime_work(real_seconds, playing) {
            return true;
        }
        self.any_location_loading(real_seconds)
    }

    /// No grace and no terrain pass running.
    pub fn can_mutate_terrain_data(&mut self, real_seconds: f64, playing: bool) -> bool {
        !self.load_grace_active(real_seconds, playing) && !self.terrain_updating
    }

    /// Runs the pending refresh once terrain may be touched: answers `true` when the host should refresh now.
    pub fn pump(&mut self, real_seconds: f64, playing: bool) -> bool {
        if !self.refresh_pending || !self.can_mutate_terrain_data(real_seconds, playing) {
            return false;
        }
        self.refresh_pending = false;
        true
    }

    pub fn post_transition_refresh_pending(&self) -> bool {
        self.refresh_pending
    }
}
