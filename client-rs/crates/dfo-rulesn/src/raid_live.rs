//! The raid foes this session stood (`src/systems/raidingParties.js` `_live`): each foe with its raid's key, its kind,
//! and its boss, leader, routed and counted flags; the foes of mine taken over from a fallen runner (raidFrame's
//! adoption, with tookStaffBoss), the deaths' tally of the list (tallyDeaths' `counted`), the sweep's keep
//! (CheckRaidActors), a jump's pool cleared (raidPoolCleared), and the mini boss of the event I steer
//! (staffPilotBoss).
//!
//! A foe is the host's: the list holds its id, and the host answers whether it is dead and left a body. What a
//! counted death does to its raid (the kill on the meter, the boss down, the leader fallen, the cleanse) is the raid
//! book's, from `tally`'s answer; tookStaffBoss's mark on the staff event (`bossUp`) is the host's, from `adopt`'s.
//! routRaid (an ended raid's raiders routed) is reached only through the whole raid machine's ends: the host sets
//! `routed` itself.

/// `ACTOR_SWEEP_S`: the sweep's beat.
pub const ACTOR_SWEEP_S: f64 = 3.0;

/// One foe of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveFoe {
    pub foe: u64,
    /// Its raid's key (a foe taken over may carry none).
    pub key: Option<String>,
    /// 'raider' (a boss and a leader fight as raiders), 'defender', 'bearer' or 'refugee'.
    pub kind: String,
    pub boss: bool,
    pub leader: bool,
    pub routed: bool,
    pub counted: bool,
    /// A refugee home safe.
    pub done: bool,
}

/// What the host says of a foe now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FoeNow {
    pub dead: bool,
    /// It left a body (killed, not removed).
    pub corpse: bool,
}

/// A foe of mine the host hands over (`ownRaidFoes`): its raid's key and its marks.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnFoe {
    pub foe: u64,
    pub key: Option<String>,
    /// `entity.staffBoss`: the event's mini boss.
    pub staff_boss: bool,
    /// `entity.raidLeader`.
    pub raid_leader: bool,
}

/// A death the tally counted this frame, for the raid book.
#[derive(Clone, Debug, PartialEq)]
pub struct Counted {
    pub foe: u64,
    pub key: Option<String>,
    pub kind: String,
    pub boss: bool,
    pub leader: bool,
    pub corpse: bool,
}

/// The list and its sweep's clock.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaidLive {
    pub live: Vec<LiveFoe>,
    pub sweep_in: f64,
}

impl RaidLive {
    fn has(&self, foe: u64) -> bool {
        self.live.iter().any(|e| e.foe == foe)
    }

    /// A spawn landed (spawn's push): a boss, a leader and a raider fight as raiders. A foe already held is not held
    /// twice; answers whether it was added.
    pub fn stood(&mut self, foe: u64, key: &str, kind: &str, boss: bool) -> bool {
        if self.has(foe) {
            return false;
        }
        let fights = boss || kind == "leader" || kind == "raider";
        self.live.push(LiveFoe {
            foe,
            key: Some(key.into()),
            kind: if fights { "raider".into() } else { kind.into() },
            boss,
            leader: kind == "leader",
            routed: false,
            counted: false,
            done: false,
        });
        true
    }

    /// raidFrame's adoption: each foe of mine not yet held, held as a raider. Answers the keys of the staff mini
    /// bosses taken (tookStaffBoss: the host marks that event's boss up).
    pub fn adopt(&mut self, own: &[OwnFoe]) -> Vec<Option<String>> {
        let mut took = Vec::new();
        for f in own {
            if self.has(f.foe) {
                continue;
            }
            if f.staff_boss {
                took.push(f.key.clone());
            }
            self.live.push(LiveFoe {
                foe: f.foe,
                key: f.key.clone(),
                kind: "raider".into(),
                boss: f.staff_boss,
                leader: f.raid_leader,
                routed: false,
                counted: false,
                done: false,
            });
        }
        took
    }

    /// tallyDeaths' list half: a Standard-Bearer killed counts once, each raider's death counts once. Answers the
    /// deaths counted now, in the list's order.
    /// CLIENT-DECIDES: src/systems/raidingParties.js:843
    pub fn tally(&mut self, mut now: impl FnMut(u64) -> FoeNow) -> Vec<Counted> {
        let mut out = Vec::new();
        for e in &mut self.live {
            let s = now(e.foe);
            let bearer = e.kind == "bearer" && s.dead && s.corpse && !e.counted;
            if bearer || (e.kind == "raider" && s.dead && !e.counted) {
                e.counted = true;
                out.push(Counted {
                    foe: e.foe,
                    key: e.key.clone(),
                    kind: e.kind.clone(),
                    boss: e.boss,
                    leader: e.leader,
                    corpse: s.corpse,
                });
            }
        }
        out
    }

    /// `sweep` (CheckRaidActors): a routed raider or refugee out of sight is removed (`remove`, after which the host
    /// reads it dead); then the dead are let go, a raider's death not yet tallied and a refugee not yet home kept.
    pub fn sweep(
        &mut self,
        mut now: impl FnMut(u64) -> FoeNow,
        mut out_of_sight: impl FnMut(u64) -> bool,
        mut remove: impl FnMut(u64),
    ) {
        for e in &self.live {
            if (e.kind == "raider" || e.kind == "refugee") && e.routed && !now(e.foe).dead && out_of_sight(e.foe) {
                remove(e.foe);
            }
        }
        self.live
            .retain(|e| !now(e.foe).dead || (e.kind == "raider" && !e.counted) || (e.kind == "refugee" && !e.done));
    }

    /// raidFrame's turn of the list, `dt` seconds on: the foes of mine adopted, the deaths tallied, and the sweep on
    /// its beat. Answers adopt's and tally's answers.
    pub fn frame(
        &mut self,
        dt: f64,
        own: &[OwnFoe],
        mut now: impl FnMut(u64) -> FoeNow,
        out_of_sight: impl FnMut(u64) -> bool,
        remove: impl FnMut(u64),
    ) -> (Vec<Option<String>>, Vec<Counted>) {
        self.sweep_in -= dt;
        let took = self.adopt(own);
        let counted = self.tally(&mut now);
        if self.sweep_in <= 0.0 {
            self.sweep_in = ACTOR_SWEEP_S;
            self.sweep(&mut now, out_of_sight, remove);
        }
        (took, counted)
    }

    /// `raidPoolCleared`: a jump emptied the foe pool - only a raider's death not yet tallied is kept.
    pub fn pool_cleared(&mut self, now: impl Fn(u64) -> FoeNow) {
        self.live.retain(|e| e.kind == "raider" && now(e.foe).dead && !e.counted);
    }

    /// `staffPilotBoss()`: the mini boss of the event I steer (`pilot_key`, staffBossPilot.js pilotKey) that I stand
    /// now, or None.
    pub fn staff_pilot_boss(&self, pilot_key: Option<&str>, now: impl Fn(u64) -> FoeNow) -> Option<u64> {
        let key = pilot_key.filter(|k| !k.is_empty())?;
        self.live.iter().find(|e| e.key.as_deref() == Some(key) && e.boss && !now(e.foe).dead).map(|e| e.foe)
    }
}
