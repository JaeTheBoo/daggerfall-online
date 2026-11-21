//! The mentor's host (src/scenes/mentorHost.js): the party mates near enough to mentor or be mentored (online, their
//! level known, within `MENTOR_NEAR_METRES` outdoors), and the chat's notice when mentoring begins or ends. Who mentors
//! and at what scale is the mentor law's (src/systems/mentorMode.js): the world's word, said here.

use dfo_sysa::mentor_text::{mentor_ended_text, mentor_status_text, pupil_status_text};
use serde_json::Value;

use super::feed::{Mate, Near, WindowRows};
use super::{WinFrame, WinOut};

/// A mate mentors from within this, metres (outdoors; indoors every mate in the room counts).
pub const MENTOR_NEAR_METRES: f64 = 150.0;

pub const SCREEN: &str = "mentor";

pub const UNPORTED: &[(&str, &str)] = &[(
    "mentor",
    "src/systems/mentorMode.js:createMentorPresence, mentorProfile (the profile itself: the world's word; refreshMentor's transition and refreshPupil are here)",
)];

/// The mentor law's word this frame (`refreshMentor`, `refreshPupil`) and the character as it now stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MentorWord {
    pub mentor: Option<bool>,
    pub pupil: bool,
    pub entity: Value,
}

/// `nearPartners(mates)`: (account, level) of each online mate with a level, near.
pub fn near_partners(mates: &[Mate], near: &[Near], mine: Option<[f64; 3]>) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    for n in near {
        let Some(m) = mates.iter().find(|m| m.acct == n.acct) else { continue };
        let Some(level) = m.level.filter(|_| m.online) else { continue };
        if let (Some(a), Some(b)) = (mine, n.feet) {
            if (b[0] - a[0]).hypot(b[2] - a[2]) > MENTOR_NEAR_METRES {
                continue;
            }
        }
        out.push((n.acct.clone(), level));
    }
    out
}

/// mentorMode.js MENTOR_MIN_GAP, MENTOR_MIN_RATIO.
pub const MENTOR_MIN_GAP: f64 = 5.0;
pub const MENTOR_MIN_RATIO: f64 = 1.5;

/// mentorMode.js:mentorEngages: a partner `real_level` far enough above `reference` to mentor.
pub fn mentor_engages(real_level: f64, reference: f64) -> bool {
    real_level >= 1.0
        && reference >= 1.0
        && real_level - reference.round() >= MENTOR_MIN_GAP
        && real_level >= reference * MENTOR_MIN_RATIO
}

/// mentorMode.js:pupilMentorLevel: the highest partner level that mentors `my_level`.
pub fn pupil_mentor_level(my_level: f64, partners: &[f64]) -> Option<f64> {
    partners
        .iter()
        .copied()
        .filter(|&l| mentor_engages(l, my_level))
        .fold(None, |b, l| Some(b.map_or(l, |b: f64| b.max(l))))
}

/// The change a refresh reports ('on', 'off', 'moved').
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    On,
    Off,
    Moved,
}

/// mentorMode.js:refreshMentor's transition: `was` and `next` the profile's (level, worldLevel) before and now
/// (the profile itself is the world's mentorProfile).
pub fn refresh_mentor(was: Option<(f64, f64)>, next: Option<(f64, f64)>) -> Option<Turn> {
    match (was, next) {
        (None, Some(_)) => Some(Turn::On),
        (Some(_), None) => Some(Turn::Off),
        (Some(a), Some(b)) if a != b => Some(Turn::Moved),
        _ => None,
    }
}

/// mentorMode.js:refreshPupil: `was` the pupil's mentor level; answers the new one and the change.
pub fn refresh_pupil(was: Option<f64>, my_level: f64, partners: &[f64]) -> (Option<f64>, Option<Turn>) {
    let lv = pupil_mentor_level(my_level, partners);
    let turn = match (was, lv) {
        (None, Some(_)) => Some(Turn::On),
        (Some(_), None) => Some(Turn::Off),
        _ => None,
    };
    (lv, turn)
}

#[derive(Default)]
pub struct MentorHost {
    /// This frame's near partners, for the world's mentor law.
    pub partners: Vec<(String, i64)>,
}

impl MentorHost {
    pub fn frame(&mut self, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        let mates = rows.party().unwrap_or_default();
        let outdoors = matches!(f.view.place, Some(dfo_intent::Place::Exterior { .. }));
        let mine = outdoors.then(|| f.view.pose.eye.map(f64::from));
        self.partners = near_partners(&mates, &rows.near(), mine);
        WinOut::default()
    }

    /// The law's word, said in chat.
    pub fn said(w: &MentorWord) -> Vec<String> {
        let mut out = Vec::new();
        match w.mentor {
            Some(true) => out.push(mentor_status_text(Some(&w.entity))),
            Some(false) => out.push(mentor_ended_text()),
            None => {}
        }
        if w.pupil {
            out.extend(pupil_status_text(Some(&w.entity)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_or_offline_mate_is_no_partner() {
        let mate = |a: &str, online| Mate { acct: a.into(), online, level: Some(10) };
        let mates = [mate("a", true), mate("b", false), mate("c", true)];
        let near = [
            Near { acct: "a".into(), feet: Some([10.0, 0.0, 0.0]) },
            Near { acct: "b".into(), feet: Some([0.0; 3]) },
            Near { acct: "c".into(), feet: Some([500.0, 0.0, 0.0]) },
        ];
        assert_eq!(near_partners(&mates, &near, Some([0.0; 3])), vec![("a".to_string(), 10)]);
        assert_eq!(near_partners(&mates, &near, None).len(), 2, "indoors the distance is not read");
        assert_eq!(refresh_pupil(None, 3.0, &[10.0, 20.0]), (Some(20.0), Some(Turn::On)));
        assert_eq!(refresh_pupil(Some(20.0), 3.0, &[6.0]), (None, Some(Turn::Off)));
        assert_eq!(refresh_mentor(Some((5.0, 3.0)), Some((6.0, 3.0))), Some(Turn::Moved));
        assert_eq!(
            MentorHost::said(&MentorWord { mentor: Some(false), ..Default::default() }),
            vec![mentor_ended_text()]
        );
    }
}
