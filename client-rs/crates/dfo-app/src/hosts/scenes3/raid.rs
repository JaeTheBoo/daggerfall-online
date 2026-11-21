//! The raiding parties' reaches into the world (src/scenes/raidHost.js `createRaidHost`, which binds
//! systems/raidingParties.js to the world host): a raid on the town I stand in announced, its end said (withdrawn or
//! cleansed), the town's watch asked to defend it while the watch's own refusals allow, and my receipt for a town I
//! held sent to the account service. The lines and the refusals are dfo-events `raid::parties` and dfo-powers
//! `forms::scenes`.
//!
//! CLIENT-DECIDES in the JS: the raiders and defenders stood in this page's street pool, the raid's roll
//! (`Math.random`) and the spoils of a staff event. Here every one is the server's: the host asks.
//! Seam: the raid in the town (`FindCurrentRaid`) is the relay's word, handed in as a [`RaidWord`].

use dfo_events::raid::parties::{attack_line, cleansed_line, withdrawn_line};

use serde_json::Value;

use super::{ask, HostOut};

/// raidHost.js `defendersAllowed` on the save entity: no crime in hand and no beast (dfo-powers
/// `raid_defenders_allowed`). No entity (offline) reads as a fresh player: no crime, no curse.
pub fn defenders_allowed(entity: Option<&Value>) -> bool {
    use dfo_powers::forms::{Curse, FormsEntity, LycanthropyCurse};
    let Some(e) = entity else { return true };
    // JS truthiness: a crime's number (CRIMES, 0 none) or a flag
    let crime = match e.get("crimeCommitted") {
        None | Some(Value::Null | Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    };
    // lycanthropy.js liveLycanthropy: the racialOverride lycanthropy entry not ended
    let is_transformed = e["activeEffects"].as_array().into_iter().flatten().any(|a| {
        a["kind"] == "racialOverride"
            && a["racial"] == "lycanthropy"
            && !a["ended"].as_bool().unwrap_or(false)
            && a["isTransformed"].as_bool().unwrap_or(false)
    });
    let curse = is_transformed.then(|| Curse::Lycanthropy(LycanthropyCurse { is_transformed, ..Default::default() }));
    dfo_powers::forms::scenes::raid_defenders_allowed(&FormsEntity { curse, ..Default::default() }, crime)
}

/// The raid on the town I stand in, as the relay keeps it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaidWord {
    pub key: String,
    pub town: String,
    pub region: String,
    /// The raid's kind (raid_type_name's number).
    pub ty: f64,
    pub active: bool,
    pub cleansed: bool,
}

#[derive(Debug, Default)]
pub struct RaidHost {
    said: Option<(String, bool)>,
    asked: Option<String>,
}

impl RaidHost {
    /// The frame: `raid` the town's raid now; `defenders_allowed` the watch's refusals (dfo-powers
    /// `raid_defenders_allowed`).
    pub fn frame(&mut self, raid: Option<&RaidWord>, defenders_allowed: bool, out: &mut HostOut) {
        match raid {
            Some(r) if r.active => {
                if self.said.as_ref().is_none_or(|(k, _)| *k != r.key) {
                    out.says.push(attack_line(&r.town, &r.region, r.ty));
                    self.said = Some((r.key.clone(), false));
                }
                if defenders_allowed && self.asked.as_deref() != Some(&r.key) {
                    self.asked = Some(r.key.clone());
                    out.intents.push(ask("raid", "defend", vec![r.key.clone()]));
                }
            }
            Some(r) => self.ended(r, r.cleansed, out),
            None => self.asked = None,
        }
    }

    fn ended(&mut self, r: &RaidWord, cleansed: bool, out: &mut HostOut) {
        let Some((_, done)) = self.said.as_mut().filter(|(k, _)| *k == r.key) else { return };
        if *done {
            return;
        }
        *done = true;
        out.says.push(if cleansed {
            cleansed_line(&r.town, &r.region, r.ty)
        } else {
            withdrawn_line(&r.town, &r.region)
        });
    }

    /// `onRaidReceipt(r, c, held)`: my receipt for a town I fought for, to the account service.
    pub fn receipt(&mut self, receipt: &str, held: bool, out: &mut HostOut) {
        out.intents.push(ask("raid", "receipt", vec![receipt.to_owned(), u8::from(held).to_string()]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_watch_refuses_a_criminal_and_a_beast() {
        use serde_json::json;
        assert!(defenders_allowed(None));
        assert!(defenders_allowed(Some(&json!({ "crimeCommitted": 0 }))));
        assert!(!defenders_allowed(Some(&json!({ "crimeCommitted": 3 }))));
        let beast = |ended: bool| {
            json!({ "activeEffects": [{ "kind": "racialOverride", "racial": "lycanthropy", "isTransformed": true, "ended": ended }] })
        };
        assert!(!defenders_allowed(Some(&beast(false))));
        assert!(defenders_allowed(Some(&beast(true))));
    }

    #[test]
    fn a_raid_is_announced_once_defended_once_and_its_end_said_once() {
        let mut h = RaidHost::default();
        let mut out = HostOut::default();
        let mut r = RaidWord {
            key: "r1".into(),
            town: "Daggerfall".into(),
            region: "Daggerfall".into(),
            ty: 0.0,
            active: true,
            cleansed: false,
        };
        h.frame(Some(&r), true, &mut out);
        h.frame(Some(&r), true, &mut out);
        assert_eq!(out.says.len(), 1);
        assert_eq!(out.intents, vec![ask("raid", "defend", vec!["r1".into()])]);
        r.active = false;
        r.cleansed = true;
        h.frame(Some(&r), true, &mut out);
        h.frame(Some(&r), true, &mut out);
        assert_eq!(out.says.last(), Some(&cleansed_line("Daggerfall", "Daggerfall", 0.0)));
        assert_eq!(out.says.len(), 2);
    }
}
