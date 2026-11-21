//! The troll's corpse (`src/systems/enemyExpansion/dexTroll.js`): the body that counts down and stands the troll
//! again, its trigger, its save record. The host's reach (where the body lies, the rise itself, the spell on the body)
//! stays the host's: the corpse answers what the host must do.
//!
//! CLIENT-DECIDES: on a page-hosted foe the troll's revive is this machine's countdown (src/systems/enemyExpansion/dexTroll.js:94) and a
//! spell's burn of the body is this machine's (src/systems/enemyExpansion/dexTroll.js:165); the game server would own both for its own foes.

use serde_json::{json, Value};

/// The prefab's billboard (`TROLL_CORPSE`): the body's picture, the ash's, the seconds before it rises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrollCorpseArt {
    /// The JS record's `archive`.
    pub archive: i64,
    /// The JS record's `record`.
    pub record: i64,
    /// The JS record's `respawnTime`.
    pub respawn_time: f64,
    /// The JS record's `ashArchive`.
    pub ash_archive: i64,
    /// The JS record's `ashRecord`.
    pub ash_record: i64,
    /// The ash's centre over the body's foot.
    pub ash_centre: f64,
}

/// `TROLL_CORPSE`, read off the prefab's JSON as the JS reads it.
pub fn troll_corpse() -> TrollCorpseArt {
    let text = super::install::table_text("Prefabs/1618_20.imported.json").unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let b = v["Components"]
        .as_array()
        .and_then(|c| c.iter().find(|c| c["$type"] == "DaggerfallBestiaryProject.BestiaryTrollCorpseBillboard"))
        .cloned()
        .unwrap_or(Value::Null);
    let i = |k: &str| b[k].as_i64().unwrap_or(0);
    TrollCorpseArt {
        archive: i("Archive"),
        record: i("Record"),
        respawn_time: b["RespawnTime"].as_f64().unwrap_or(0.0),
        ash_archive: i("AshArchive"),
        ash_record: i("AshRecord"),
        ash_centre: 0.1,
    }
}

/// `TROLL_TRIGGER_RADIUS`.
pub const TROLL_TRIGGER_RADIUS: f64 = 1.0;

/// src/systems/enemyExpansion/dexTroll.js `trollCorpseEntity`: the corpse's entity (health 1 of 1, the dead troll's career, level 0).
pub fn troll_corpse_entity(career: Option<&Value>) -> Value {
    let s = 50;
    json!({
        "isPlayer": false, "isClass": false, "level": 0, "maxHealth": 1, "health": 1,
        "career": career.cloned().unwrap_or(Value::Null), "activeEffects": [], "items": [],
        "stats": { "strength": s, "intelligence": s, "willpower": s, "agility": s, "endurance": s, "personality": s, "speed": s, "luck": s },
    })
}

/// The line said when the troll stands again.
pub fn troll_recovered_line(name: &str) -> String {
    format!("The {name} has recovered from its injuries.")
}

/// What a corpse's frame asks of the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrollAsk {
    Nothing,
    /// Stand a new troll where the body lies (`host.rise(f)`); answer with [`TrollCorpse::risen`].
    Rise,
}

/// One body's state (src/systems/enemyExpansion/dexTroll.js `makeTrollCorpse`).
#[derive(Clone, Debug, PartialEq)]
pub struct TrollCorpse {
    /// The JS record's `respawnBuffer`.
    pub respawn_buffer: f64,
    /// The JS record's `ended`.
    pub ended: bool,
    /// The JS record's `rising`.
    pub rising: bool,
}

impl TrollCorpse {
    /// A fresh body, its time the prefab's, or `pending`'s (a load's) where one was kept.
    pub fn new(respawn_time: f64, pending: Option<f64>) -> Self {
        TrollCorpse { respawn_buffer: pending.unwrap_or(respawn_time), ended: false, rising: false }
    }

    /// `frame(dt)`: the countdown where this machine runs the foe and the cheat is off.
    pub fn frame(&mut self, dt: f64, runs: bool, cheat: bool) -> TrollAsk {
        if self.ended || self.rising || !runs || cheat {
            return TrollAsk::Nothing;
        }
        self.respawn_buffer -= dt;
        if self.respawn_buffer > 0.0 {
            return TrollAsk::Nothing;
        }
        self.rising = true;
        TrollAsk::Rise
    }

    /// The host's rise answered: `true` the troll stood (the body ends; say the recovered line), `false` refused (the
    /// countdown starts again). Answers whether to say the line.
    pub fn risen(&mut self, stood: bool, respawn_time: f64) -> bool {
        self.rising = false;
        if self.ended {
            return false;
        }
        if !stood {
            self.respawn_buffer = respawn_time;
            return false;
        }
        self.ended = true;
        true
    }

    /// `sphere()`: the trigger about the body's centre (`pos` its foot, `h` its flat's height), or `None`.
    pub fn sphere(&self, pos: Option<[f64; 3]>, h: f64) -> Option<([f64; 3], f64)> {
        if self.ended || self.rising {
            return None;
        }
        let p = pos?;
        Some(([p[0], p[1] + h / 2.0, p[2]], TROLL_TRIGGER_RADIUS))
    }

    /// `gone(kind)`: the runner's record says the body is gone; answers whether to turn it to ash (kind 2).
    pub fn gone(&mut self, kind: i64) -> Option<bool> {
        if self.ended {
            return None;
        }
        self.ended = true;
        Some(kind == 2)
    }
}

/// The bodies a save keeps and the times a load handed back (src/systems/enemyExpansion/dexTroll.js `_down`, `_pending`); each body's time
/// is its own [`TrollCorpse`]'s, read through the callers' `time_of`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrollBook {
    /// The JS record's `down`.
    pub down: Vec<String>,
    /// The JS record's `pending`.
    pub pending: Vec<(String, f64)>,
}

impl TrollBook {
    /// A body laid down under `key`: its start time, a load's where one was kept (taken).
    pub fn lay(&mut self, key: &str, respawn_time: f64) -> TrollCorpse {
        if !self.down.iter().any(|k| k == key) {
            self.down.push(key.to_string());
        }
        let pending = self.pending.iter().position(|(k, _)| k == key).map(|i| self.pending.remove(i).1);
        TrollCorpse::new(respawn_time, pending)
    }

    /// A body ended (risen, burnt, let go).
    pub fn end(&mut self, key: &str) {
        self.down.retain(|k| k != key);
    }

    /// `trollSaveData()`: every body still down with its time left (`time_of(key)`, `None` for one no longer down).
    pub fn save_data(&mut self, time_of: &dyn Fn(&str) -> Option<f64>) -> Value {
        let mut out = Vec::new();
        self.down.retain(|k| match time_of(k) {
            Some(t) => {
                out.push(json!({ "key": k, "respawnBuffer": t }));
                true
            }
            None => false,
        });
        json!({ "activeCorpses": out })
    }

    /// `restoreTrollSaveData(rec)`: answers the (key, time) to set now on bodies down (`is_down(key)`); the rest wait
    /// in `pending` for their body.
    pub fn restore(&mut self, rec: &Value, is_down: &dyn Fn(&str) -> bool) -> Vec<(String, f64)> {
        self.pending.clear();
        let mut now = Vec::new();
        for c in rec.get("activeCorpses").and_then(Value::as_array).into_iter().flatten() {
            let (Some(key), Some(t)) =
                (c.get("key").and_then(Value::as_str), c.get("respawnBuffer").and_then(Value::as_f64))
            else {
                continue;
            };
            if !t.is_finite() || t <= 0.0 {
                continue;
            }
            if self.down.iter().any(|k| k == key) && is_down(key) {
                now.push((key.to_string(), t));
            } else {
                match self.pending.iter_mut().find(|(k, _)| k == key) {
                    Some(e) => e.1 = t,
                    None => self.pending.push((key.to_string(), t)),
                }
            }
        }
        now
    }
}
