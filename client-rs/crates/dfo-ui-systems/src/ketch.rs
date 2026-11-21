//! The Sky-Ketch's HUD (`src/ui/ketch`): the tracker plate (`src/ui/ketch/ketchHud.js ketchHudModel`), the Tonal Warden's bar
//! (`wardenBarModel`, the gate bar's shape) and the map ring (`src/ui/ketch/ketchMapMark.js`).
//!
//! The ship's state is the ketch link's: the caller hands it with the counts already read off the ship
//! ([`KetchView`]: constructs standing, cells set, resonators true) and the names `src/systems/ketch/ketchWords.js` gives the stage, the
//! phase and each blow. The voyage clock's words (`ketchWhen`) come in ready too. This module picks the lines.

use dfo_ui::native::native_metrics;
use dfo_ui::page::Tone;
use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::card::{draw_card, CardLine};
use crate::superdungeon::{
    countdown_text, css, fell_alpha, windup_share, BossBar, Callout, FELL_FADE_MS, FELL_HOLD_MS,
};

/// The ring's ink and fill (the aether's blue-white), its legend and its reach about the station's pixel.
pub const KT_RING_CSS: &str = "#7cc4ff";
pub const KT_FILL_RGBA: [f64; 4] = [124.0 / 255.0, 196.0 / 255.0, 1.0, 0.18];
pub const KT_LEGEND_TEXT: &str = "The Sky-Ketch";
pub const KT_RING_R: f64 = 1.6;

/// `KT_WATCH_WAVES`, `KT_CREW_MAX` (`src/net/ketch/ketchLaw.js`) and `KW_PHASE_AT` (`src/net/ketch/ketchWarden.js`).
pub const KT_WATCH_WAVES: u32 = 5;
pub const KT_CREW_MAX: u32 = 8;
pub const KW_PHASE_AT: [f64; 2] = [0.65, 0.35];
/// The tracker's clock burns red under this, and pulses under this (ms).
pub const KT_HUD_LOW_MS: f64 = 5.0 * 60_000.0;
pub const KT_HUD_PULSE_MS: f64 = 60_000.0;
/// The end's countdown on the bar this close to it, pulsing in its last minute.
pub const KT_ENDS_WARN_MS: f64 = 5.0 * 60_000.0;
pub const KT_ENDS_NEAR_MS: f64 = 60_000.0;

/// `KT_HUD_TEXT` and `KT_BAR_TEXT`.
pub mod kt_text {
    use super::{KT_CREW_MAX, KT_WATCH_WAVES};
    pub const KICKER: &str = "The Sky-Ketch Mzunthar";
    pub const WAITING: &str = "Step into the waist to sound the Watch.";
    pub fn wave(w: u32) -> String {
        format!("Break the Watch - wave {w} of {KT_WATCH_WAVES}")
    }
    pub fn standing(n: u32) -> String {
        if n == 1 {
            "1 construct stands".into()
        } else {
            format!("{n} constructs stand")
        }
    }
    pub const GALLERY: &str = "Cross the Gallery of Hammers and defeat the Hammer Wardens.";
    pub fn wardens(n: u32) -> String {
        if n == 1 {
            "1 Hammer Warden stands".into()
        } else {
            format!("{n} Hammer Wardens stand")
        }
    }
    pub const ASLEEP: &str = "They wake when you pass the last hammers.";
    pub const ENGINE: &str = "Carry aether cells from the cradles to the engine's sockets.";
    pub fn cells(k: u32, n: u32) -> String {
        format!("Cells set: {k} of {n}")
    }
    pub fn cradles(c: u32, lo: u32) -> String {
        if lo > 0 {
            format!("Cradles charged: {c} of 6 - {lo} lying loose")
        } else {
            format!("Cradles charged: {c} of 6")
        }
    }
    pub const SAILWALK: &str = "Ride the mast-lift to the main top and cross the Sailwalk to the bridge.";
    pub const LINE_UP: &str = "The bosun's line runs from the main top to the bridge.";
    pub const BRIDGE: &str = "Step onto the bridge to face the Tonal Warden.";
    pub const STEERSMAN: &str = "Defeat the Tonal Warden.";
    pub const DISCORD: &str = "Carry cells from the bridge's cradles to the false resonators.";
    pub fn resonators(n: u32) -> String {
        format!("Resonators true: {n} of 4")
    }
    pub const LAST_NOTE: &str = "Break the tuning-forks before the Keel-Song lands.";
    pub fn forks(n: u32) -> String {
        if n == 1 {
            "1 fork stands".into()
        } else {
            format!("{n} forks stand")
        }
    }
    pub const VAULT: &str = "The Warden is down. The Ketchmaster's cabin is open.";
    pub const VAULT_SUB: &str = "Your share is in the chest. The stern lift takes you down.";
    pub const CARRY: &str = "Carrying an aether cell. Draw your weapon to drop it.";
    pub fn crew(n: u32) -> String {
        format!("Crew: {n} of {KT_CREW_MAX}")
    }
    pub fn anchor(w: &str) -> String {
        format!("Weighs anchor in {w}")
    }
    pub fn last(w: &str) -> String {
        format!("Leaves in {w}")
    }
    pub fn stirs(s: i64) -> String {
        format!("It turns from the helm - {s}s")
    }
    pub fn song(left: u32, n: u32, s: i64) -> String {
        format!("The Keel-Song - {left} of {n} forks - {s}s")
    }
    pub fn stunned(s: i64) -> String {
        format!("Reeling - {s}s")
    }
    pub const WARDED: &str = "Out of tune";
    pub fn ends_in(left: &str) -> String {
        format!("The Ketch turns west in {left}")
    }
    pub fn fighters(n: u32) -> String {
        format!("{n} on the bridge")
    }
    pub const FELLED: &str = "Felled";
}

/// `KT_BAR_CSS`, by blow key.
pub fn kt_bar_css(key: &str) -> [f64; 4] {
    css(match key {
        "keel" => "#ffd27a",
        "lash" => "#ff8a4c",
        "ring" => "#f3cf86",
        "discord" => "#ff6a3a",
        "song" => "#9ce8ff",
        "west" => "#ff5a4a",
        "stun" => "#9cc8ff",
        "ward" => "#f0c060",
        _ => "#e8c060",
    })
}

/// The ship's stage (`KT_STAGE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KtStage {
    #[default]
    Watch,
    Gallery,
    Engine,
    Sailwalk,
    Bridge,
    Vault,
}

/// The Warden's fight on the bridge, as the tracker reads it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WardenTrack {
    pub lost: bool,
    pub ph: u32,
    pub ward: bool,
    pub resonators_true: u32,
    /// The tuning-forks standing, when the Keel-Song's forks are up.
    pub forks: Option<u32>,
}

/// The ship `V` read by the link: the counts the tracker needs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KetchView {
    pub stage: KtStage,
    pub stage_name: String,
    /// `ketchPhaseName(ws.ph)` of the Warden's phase.
    pub phase_name: String,
    pub wave: u32,
    /// Spheres, sentries and captains standing in the Watch.
    pub standing: u32,
    pub wardens: u32,
    pub wardens_awake: bool,
    /// `(set, needed)` cells, and the cradles charged and cells lying loose.
    pub cells: Option<(u32, u32)>,
    pub cradles: u32,
    pub loose: u32,
    /// The bosun's line is up.
    pub line_up: bool,
    pub warden: Option<WardenTrack>,
    pub crew: u32,
    pub docked: bool,
    /// ms to the departure (docked) or the voyage's end.
    pub left_ms: f64,
    /// `ketchWhen(...)`'s words for that time.
    pub when: String,
}

/// `ketchHudModel`'s answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KetchHud {
    pub kicker: String,
    pub title: String,
    pub line: String,
    pub sub: String,
    pub tally: String,
    pub carry: String,
    pub crew: String,
    pub clock: String,
    pub low: bool,
    pub pulse: bool,
}

/// `ketchHudModel(V, now, { carrying })`.
pub fn ketch_hud_model(v: &KetchView, carrying: bool) -> KetchHud {
    let (mut sub, mut tally) = (String::new(), String::new());
    let line: String = match v.stage {
        KtStage::Watch if v.wave == 0 => kt_text::WAITING.into(),
        KtStage::Watch => {
            if v.standing > 0 {
                sub = kt_text::standing(v.standing);
            }
            kt_text::wave(v.wave)
        }
        KtStage::Gallery => {
            if v.wardens > 0 {
                sub = kt_text::wardens(v.wardens);
                if !v.wardens_awake {
                    tally = kt_text::ASLEEP.into();
                }
            }
            kt_text::GALLERY.into()
        }
        KtStage::Engine => {
            if let Some((k, n)) = v.cells {
                sub = kt_text::cells(k, n);
                tally = kt_text::cradles(v.cradles, v.loose);
            }
            kt_text::ENGINE.into()
        }
        KtStage::Sailwalk => kt_text::SAILWALK.into(),
        KtStage::Bridge => {
            let up = if v.line_up { kt_text::LINE_UP.to_string() } else { String::new() };
            match v.warden.as_ref().filter(|w| !w.lost) {
                None => {
                    sub = up;
                    kt_text::BRIDGE.into()
                }
                Some(w) if w.ph == 2 && w.ward => {
                    sub = kt_text::resonators(w.resonators_true);
                    kt_text::DISCORD.into()
                }
                Some(WardenTrack { ph: 3, forks: Some(f), .. }) => {
                    sub = kt_text::forks(*f);
                    kt_text::LAST_NOTE.into()
                }
                Some(w) => {
                    sub = up;
                    if w.ph == 1 || v.phase_name.is_empty() {
                        kt_text::STEERSMAN.into()
                    } else {
                        v.phase_name.clone()
                    }
                }
            }
        }
        KtStage::Vault => {
            sub = kt_text::VAULT_SUB.into();
            kt_text::VAULT.into()
        }
    };
    KetchHud {
        kicker: kt_text::KICKER.into(),
        title: v.stage_name.clone(),
        line,
        sub,
        tally,
        carry: if carrying { kt_text::CARRY.into() } else { String::new() },
        crew: kt_text::crew(v.crew),
        clock: if v.docked { kt_text::anchor(&v.when) } else { kt_text::last(&v.when) },
        low: !v.docked || v.left_ms <= KT_HUD_LOW_MS,
        pulse: !v.docked && v.left_ms <= KT_HUD_PULSE_MS,
    }
}

/// The tracker plate at the top right; empty parts drop out. Answers its box.
pub fn draw_ketch_hud(out: &mut Quads, h: &KetchHud, width: f64, height: f64, font: &Font) -> [f64; 4] {
    let m = native_metrics(width, height);
    let mut lines = vec![CardLine::new(&h.kicker, Tone::Note), CardLine::new(&h.title, Tone::Title)];
    for (s, tone) in [(&h.line, Tone::Plain), (&h.sub, Tone::Plain), (&h.tally, Tone::Note), (&h.carry, Tone::Good)] {
        if !s.is_empty() {
            lines.push(CardLine::new(s, tone));
        }
    }
    lines.push(CardLine::new(&h.crew, Tone::Note));
    lines.push(CardLine::new(&h.clock, if h.low { Tone::Bad } else { Tone::Plain }));
    // Below the boss bar's lines, which reach about y 60 when the Warden's bar stands.
    draw_card(out, m, font, 196.0, 64.0, 122.0, &crate::superdungeon::wrap_card(font, lines, 122.0))
}

/// A Warden's blow: its key and name (`ketchBlowName`), when it lands, its wind-up, whether it is done, and whether it
/// strikes the whole bridge (`B.sh === 'all'`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KtBlow {
    pub key: String,
    pub name: String,
    pub at: f64,
    pub windup: f64,
    pub done: bool,
    pub all: bool,
}

/// The Warden's fight `ws` with its rules resolved by the link.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WardenFight {
    pub fi: u32,
    pub lost: bool,
    pub fell_at: Option<f64>,
    pub h: f64,
    pub m: f64,
    pub op: f64,
    pub ou: f64,
    pub su: f64,
    pub ph: u32,
    pub ward: bool,
    pub resonators_true: u32,
    /// The forks: `(standing, of, the Keel-Song lands at)`.
    pub forks: Option<(u32, u32, f64)>,
    /// `KW_FORKS_CLOSE_MS`: the forks stop counting this long before the Song.
    pub forks_close_ms: f64,
    pub blows: Vec<KtBlow>,
    pub ends: f64,
    pub ended: bool,
    pub n: u32,
    pub phase_name: String,
    /// `ketchKindName('tonal')`.
    pub name: String,
}

fn secs(ms: f64) -> i64 {
    (ms / 1000.0).ceil() as i64
}

/// `wardenBarModel(ws, now, endAt)`.
pub fn warden_bar_model(ws: &WardenFight, now: f64, end_at: f64) -> Option<BossBar> {
    if ws.fi == 0 || ws.lost {
        return None;
    }
    let fell = ws.fell_at.is_some();
    let frac = if fell {
        0.0
    } else if ws.m > 0.0 {
        (ws.h / ws.m).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let asleep = now < ws.op;
    let stunned = !fell && now < ws.su;
    let warded = !fell && (asleep || ws.ward || now < ws.ou);
    let mut callout = None;
    if !fell {
        let blow = ws.blows.iter().filter(|b| !b.done).min_by(|a, b| a.at.total_cmp(&b.at));
        let call =
            |b: &KtBlow, t: f64| Callout { text: b.name.clone(), color: kt_bar_css(&b.key), t: Some(t), dagon: b.all };
        callout = if asleep {
            Some(Callout { text: kt_text::stirs(secs(ws.op - now)), color: kt_bar_css("ward"), t: None, dagon: false })
        } else if let (Some(b), Some((left, n, _))) = (blow.filter(|b| b.key == "song" && now < b.at), ws.forks) {
            Some(Callout {
                text: kt_text::song(left, n, secs(b.at - now)),
                color: kt_bar_css("song"),
                t: Some(windup_share(b.at, b.windup, now)),
                dagon: true,
            })
        } else if let Some(b) = blow.filter(|b| now < b.at) {
            Some(call(b, windup_share(b.at, b.windup, now)))
        } else if stunned {
            Some(Callout {
                text: kt_text::stunned(secs(ws.su - now)),
                color: kt_bar_css("stun"),
                t: None,
                dagon: false,
            })
        } else {
            blow.map(|b| call(b, 1.0))
        };
    }
    let to_fight = if ws.ends.is_finite() && ws.ends > 0.0 { ws.ends - now } else { f64::INFINITY };
    let to_gone = if end_at.is_finite() { end_at - now } else { f64::INFINITY };
    let to_end = to_fight.min(to_gone);
    let fork_live = !fell && ws.forks.is_some_and(|(_, _, at)| now < at - ws.forks_close_ms);
    Some(BossBar {
        ring: kt_bar_css("ring0"),
        name: ws.name.clone(),
        title: ws.phase_name.clone(),
        frac,
        marks: KW_PHASE_AT.to_vec(),
        spent: (0..KW_PHASE_AT.len()).map(|i| ws.ph as usize > i + 1).collect(),
        warded,
        warded_text: ws.ward.then(|| kt_text::WARDED.into()),
        fallen: fell,
        fallen_text: kt_text::FELLED.into(),
        callout,
        wrath: if fell || to_end > KT_ENDS_WARN_MS {
            None
        } else if to_gone < to_fight {
            Some(kt_text::last(&countdown_text(to_gone.max(0.0))))
        } else {
            Some(kt_text::ends_in(&countdown_text(to_fight.max(0.0))))
        },
        wrath_near: !fell && (ws.ended || to_end <= KT_ENDS_NEAR_MS),
        fighters: ws.n,
        fighters_line: kt_text::fighters(ws.n),
        host: if fell {
            None
        } else if ws.ph == 2 && ws.ward {
            Some(kt_text::resonators(ws.resonators_true))
        } else if fork_live {
            ws.forks.map(|(left, _, _)| kt_text::forks(left))
        } else {
            None
        },
        host_near: fork_live,
        reckon_in: None,
        alpha: fell_alpha(ws.fell_at, now, FELL_HOLD_MS, FELL_FADE_MS),
        low: !fell && frac > 0.0 && frac < crate::superdungeon::LOW_HEALTH,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tracker_picks_its_lines() {
        let mut v = KetchView {
            stage: KtStage::Engine,
            cells: Some((2, 4)),
            cradles: 3,
            loose: 1,
            crew: 5,
            when: "3:00".into(),
            docked: true,
            left_ms: 600_000.0,
            ..Default::default()
        };
        let h = ketch_hud_model(&v, true);
        assert_eq!(
            (h.sub.as_str(), h.tally.as_str()),
            ("Cells set: 2 of 4", "Cradles charged: 3 of 6 - 1 lying loose")
        );
        assert_eq!((h.crew.as_str(), h.clock.as_str(), h.low), ("Crew: 5 of 8", "Weighs anchor in 3:00", false));
        assert!(!h.carry.is_empty());
        v.stage = KtStage::Bridge;
        v.warden = Some(WardenTrack { ph: 3, forks: Some(1), ..Default::default() });
        assert_eq!(ketch_hud_model(&v, false).sub, "1 fork stands");
        v.warden = Some(WardenTrack { ph: 2, ..Default::default() });
        v.phase_name = "The Discord".into();
        v.line_up = true;
        let h = ketch_hud_model(&v, false);
        assert_eq!((h.line.as_str(), h.sub.as_str()), ("The Discord", kt_text::LINE_UP));
    }

    #[test]
    fn the_wardens_bar() {
        let now = 50_000.0;
        let ws = WardenFight {
            fi: 1,
            h: 50.0,
            m: 100.0,
            ph: 3,
            forks: Some((2, 4, now + 9000.0)),
            forks_close_ms: 2000.0,
            blows: vec![KtBlow {
                key: "song".into(),
                name: "Keel-Song".into(),
                at: now + 9000.0,
                windup: 18_000.0,
                ..Default::default()
            }],
            ends: now + 200_000.0,
            n: 2,
            ..Default::default()
        };
        let b = warden_bar_model(&ws, now, f64::INFINITY).unwrap();
        let c = b.callout.unwrap();
        assert_eq!((c.text.as_str(), c.t, c.dagon), ("The Keel-Song - 2 of 4 forks - 9s", Some(0.5), true));
        assert_eq!(b.host.as_deref(), Some("2 forks stand"));
        assert_eq!(b.wrath.as_deref(), Some("The Ketch turns west in 3:20"));
        assert_eq!(warden_bar_model(&ws, now, now + 30_000.0).unwrap().wrath.as_deref(), Some("Leaves in 0:30"));
    }
}
