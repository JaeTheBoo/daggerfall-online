//! Warm Ashes - Ships: src/systems/warmAshesShips.js. The mod's encounters on ships and ocean fast travel.
//!
//! The JS keeps the mod's state in module globals (its save record's two fields and the boarding coroutine's clock)
//! and reaches the world host through a seam object. Here the state is `WarmAshes` and the seams are the
//! `WarmAshesHost` trait: every method but `random` defaults to what the JS does with the seam absent.

use dfo_economy::bank::SHIP_LARGE;

/// `WARM_ASHES_VENDOR`.
pub const WARM_ASHES_VENDOR: &str = "warm-ashes-ships";
/// `WA_QUEST_LIST`.
pub const WA_QUEST_LIST: &str = "WA_Ships";
/// `WA_RAID_QUEST`: the one quest the code starts.
pub const WA_RAID_QUEST: &str = "WAQ_SHIP_SMALLRAID";
/// `WA_RAID_QUESTS`: the raids a running quest makes, as the quest machine names them.
pub const WA_RAID_QUESTS: [&str; 2] = [WA_RAID_QUEST, "WAQ_SHIP_PIRATEATTACK"];
/// `WA_SHIP_BLOCKS`: the two blocks the variants are set on (with AnyLocationKey).
pub const WA_SHIP_BLOCKS: [&str; 2] = ["SHIPAA00.RMB", "SHIPAA01.RMB"];
pub const WA_VARIANT_RAID: &str = "_smallraid";
pub const WA_VARIANT_BASE: &str = "_base";
/// `WA_PEACEFUL_PERCENT`: this share of sea crossings pass in peace.
pub const WA_PEACEFUL_PERCENT: f64 = 75.0;
/// `WA_BOARD_DELAY_S`: the coroutine's WaitForSeconds.
pub const WA_BOARD_DELAY_S: f64 = 0.05;
/// `WA_SEA_REGION`: PlayerGPS's region for any ocean pixel.
pub const WA_SEA_REGION: f64 = 31.0;

/// The sea fight's word on a "Leave Ship" (`leaveShipGate`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveGate {
    Naval,
    Wait,
    Proceed,
}

/// The world host's seams (the JS host object's members).
pub trait WarmAshesHost {
    /// UnityEngine.Random's uniform draw in [0, 1).
    fn random(&mut self) -> f64;
    fn owns_ship(&mut self) -> bool {
        false
    }
    fn assign_ship(&mut self, _ship_type: f64) {}
    fn reset_ship(&mut self) {}
    /// QuestListsManager.GetQuest then QuestMachine.StartQuest: answers whether the quest was found and started.
    fn start_quest(&mut self, _name: &str, _faction: f64) -> bool {
        false
    }
    fn set_transport_mode_ship(&mut self) {}
    fn current_region_index(&mut self) -> Option<f64> {
        None
    }
    /// WorldDataVariants.SetBlockVariant with AnyLocationKey.
    fn set_block_variant(&mut self, _block: &str, _variant: &str) {}
    fn leave_ship_gate(&mut self) -> LeaveGate {
        LeaveGate::Proceed
    }
    fn raid_ashore(&mut self) {}
    /// A raid quest running, whoever started it.
    fn raid_running(&mut self) -> bool {
        false
    }
}

/// What `on_pre_fast_travel` and `raid_at_sea` did (the JS answers these words).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelOutcome {
    NoWater,
    Peace,
    Busy,
    Lent,
    Raid,
    RaidLent,
    Base,
}

impl TravelOutcome {
    /// The JS's word.
    pub fn word(self) -> &'static str {
        match self {
            Self::NoWater => "no-water",
            Self::Peace => "peace",
            Self::Busy => "busy",
            Self::Lent => "lent",
            Self::Raid => "raid",
            Self::RaidLent => "raid-lent",
            Self::Base => "base",
        }
    }
}

/// What a "Leave Ship" update asks of its quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveShipEnd {
    /// Not yet: the action stays.
    Wait,
    /// `setComplete()`.
    Complete,
    /// `questBreak = true; endQuest(); setComplete()`: the raid ended ashore.
    EndQuest,
}

/// The mod's save record (`WarmAshesShipsSaveData`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WarmAshesSave {
    pub temp_ship: bool,
    pub has_traveled_by_ship: bool,
}

/// The mod's state: the save record's fields and the boarding coroutine's seconds left.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WarmAshes {
    pub has_traveled_by_ship: bool,
    pub temp_ship: bool,
    pub board_in: Option<f64>,
}

/// UnityEngine.Random.Range(int, int): min inclusive, max exclusive.
fn range_int(min: f64, max: f64, r: f64) -> f64 {
    if max <= min {
        min
    } else {
        min + (r * (max - min)).floor()
    }
}

impl WarmAshes {
    /// `getSaveData`.
    pub fn save_data(&self) -> WarmAshesSave {
        WarmAshesSave { temp_ship: self.temp_ship, has_traveled_by_ship: self.has_traveled_by_ship }
    }

    /// `restoreSaveData`: both fields, as saved (`None` is no record).
    pub fn restore_save_data(&mut self, data: Option<WarmAshesSave>) {
        let d = data.unwrap_or_default();
        self.temp_ship = d.temp_ship;
        self.has_traveled_by_ship = d.has_traveled_by_ship;
    }

    /// `boardPending`.
    pub fn board_pending(&self) -> bool {
        self.board_in.is_some()
    }

    /// `resetShipVariants`: both blocks back to `_base`.
    pub fn reset_ship_variants(host: &mut dyn WarmAshesHost) {
        for b in WA_SHIP_BLOCKS {
            host.set_block_variant(b, WA_VARIANT_BASE);
        }
    }

    /// `onPreFastTravel`: a journey that crosses `ocean_pixels` of sea, by ship or not.
    pub fn on_pre_fast_travel(
        &mut self,
        host: &mut dyn WarmAshesHost,
        ocean_pixels: f64,
        travel_ship: bool,
    ) -> TravelOutcome {
        if ocean_pixels.is_nan() || ocean_pixels <= 0.0 {
            return TravelOutcome::NoWater;
        }
        if range_int(0.0, 100.0, host.random()) < WA_PEACEFUL_PERCENT || self.temp_ship {
            return TravelOutcome::Peace;
        }
        if travel_ship {
            return if self.raid_refusal(host) == Some(TravelOutcome::Busy) {
                TravelOutcome::Busy
            } else {
                self.arm_raid(host)
            };
        }
        Self::reset_ship_variants(host);
        TravelOutcome::Base
    }

    fn arm_raid(&mut self, host: &mut dyn WarmAshesHost) -> TravelOutcome {
        let owns = host.owns_ship();
        self.has_traveled_by_ship = true;
        if !owns {
            self.temp_ship = true;
            host.assign_ship(SHIP_LARGE);
        }
        for b in WA_SHIP_BLOCKS {
            host.set_block_variant(b, WA_VARIANT_RAID);
        }
        if owns {
            TravelOutcome::Raid
        } else {
            TravelOutcome::RaidLent
        }
    }

    /// `raidAtSea`: a raider alongside on the Overworld arms the ambush and starts the boarding.
    pub fn raid_at_sea(&mut self, host: &mut dyn WarmAshesHost) -> TravelOutcome {
        if let Some(r) = self.raid_refusal(host) {
            return r;
        }
        let armed = self.arm_raid(host);
        self.on_post_fast_travel();
        armed
    }

    /// `raidRefusal`: Busy (an ambush armed or boarding, or a raid quest running), Lent (a lent ship out), or None.
    pub fn raid_refusal(&self, host: &mut dyn WarmAshesHost) -> Option<TravelOutcome> {
        if self.has_traveled_by_ship || self.board_in.is_some() || host.raid_running() {
            Some(TravelOutcome::Busy)
        } else if self.temp_ship {
            Some(TravelOutcome::Lent)
        } else {
            None
        }
    }

    /// `raidUnderWay`.
    pub fn raid_under_way(&self, host: &mut dyn WarmAshesHost) -> bool {
        self.raid_refusal(host).is_some()
    }

    /// `onPostFastTravel` (CheckforEncounters): an armed ambush starts the coroutine.
    pub fn on_post_fast_travel(&mut self) {
        if self.has_traveled_by_ship {
            self.board_in = Some(WA_BOARD_DELAY_S);
        }
    }

    /// `frame(dt)`: the coroutine's clock. Answers whether the player was put on the ship this frame.
    pub fn frame(&mut self, host: &mut dyn WarmAshesHost, dt: f64) -> bool {
        let Some(left) = self.board_in else { return false };
        let left = left - dt;
        self.board_in = Some(left);
        if left > 0.0 {
            return false;
        }
        self.board_in = None;
        if self.has_traveled_by_ship {
            if host.start_quest(WA_RAID_QUEST, 0.0) {
                host.set_transport_mode_ship();
            }
            self.has_traveled_by_ship = false;
            if self.temp_ship {
                host.reset_ship();
            }
        }
        self.has_traveled_by_ship = false;
        true
    }

    /// `LeaveShip.update`: the quest's "Leave Ship".
    pub fn leave_ship(&mut self, host: &mut dyn WarmAshesHost) -> LeaveShipEnd {
        match host.leave_ship_gate() {
            LeaveGate::Wait => return LeaveShipEnd::Wait,
            LeaveGate::Naval => return LeaveShipEnd::Complete,
            LeaveGate::Proceed => {}
        }
        Self::reset_ship_variants(host);
        if host.current_region_index() == Some(WA_SEA_REGION) {
            if !host.owns_ship() {
                host.assign_ship(SHIP_LARGE);
                host.set_transport_mode_ship();
                self.temp_ship = false;
                host.reset_ship();
            } else {
                host.set_transport_mode_ship();
            }
            LeaveShipEnd::Complete
        } else {
            host.raid_ashore();
            LeaveShipEnd::EndQuest
        }
    }
}

/// `LeaveShip`'s pattern: the literal, unanchored.
pub fn leave_ship_matches(source: &str) -> bool {
    source.contains("Leave Ship")
}
