//! The coven's Quest button (covenWindow.js onQuest): the witch's faction and standing read here, the offer drawn
//! on the client's quest machine (hosts/quest/coven.rs), its boxes the world's prompt.

use dfo_intent::{Intent, Prompt, WorldSource};

use crate::hosts::quest::coven::{CovenBox, FAIL_TEXT_ID};
use crate::hosts::quest::QuestHost;

/// The prompt ids the coven's boxes ask under, clear of the server's and the counter's.
const COVEN_IDS: u32 = 0x4100_0000;

/// Which coven box stands, by its prompt id.
#[derive(Default)]
pub struct CovenBoxes {
    /// The foes a failed coven summoning stands: their mobile type and how many (taken by the client's combat).
    foes: Option<(u16, usize)>,
    asked: u32,
    offer: Option<u32>,
    said: Option<u32>,
}

impl super::OnlineWorld {
    /// The coven's Quest press and its boxes' answers taken; every other intent passed on.
    pub fn coven_quest(&mut self, intents: Vec<Intent>, quest: &mut QuestHost) -> Vec<Intent> {
        let mut out = Vec::new();
        let level = self.world.player().map_or(1, |p| p.level);
        if let Some(t) = self.driver.summoned.take() {
            self.summon_outcome(t, quest, level);
        }
        for i in intents {
            match &i {
                // summonOnline: the quests the page can make go with the ask, offered on this machine first
                Intent::Answer { id, yes: true } if self.counter.summon_pending().is_some_and(|p| p.0 == *id) => {
                    use dfo_sysa::daedra_summoning as ds;
                    let (_, t, d) = self.counter.summon_pending().unwrap_or_default();
                    let mut makes = |q: &str| quest.offer_named(q, t as i32, level, false).is_some();
                    let sheo = d != ds::SHEOGORATH_INDEX && makes(ds::DAEDRA[ds::SHEOGORATH_INDEX].quest);
                    let named = makes(ds::DAEDRA[d].quest);
                    self.counter.summon_q = Some(i64::from(named) | if sheo { 2 } else { 0 });
                    out.push(i);
                }
                Intent::Ui(u) if u.screen == "coven" && u.verb == "quest" => {
                    let save = self.driver.entity.as_ref();
                    let Some((t, rep)) = self.counter.coven_faction(save) else { continue };
                    // GetQuest: the witch's faction homes the offer, its regard feeds the pool's filter
                    match quest.offer_coven(t as i32, rep as i32, level) {
                        Some(CovenBox::Offer(rows)) => self.coven_box(rows, true),
                        Some(CovenBox::Said(rows)) if !rows.is_empty() => self.coven_box(rows, false),
                        Some(CovenBox::Fail) => self.coven_box(fail_rows(), false),
                        _ => {}
                    }
                }
                Intent::Answer { id, yes } if self.coven.offer == Some(*id) => {
                    self.coven.offer = None;
                    let rows = quest.answer_coven(*yes, level);
                    self.close_coven_box();
                    if !rows.is_empty() {
                        self.coven_box(rows, false);
                    }
                }
                Intent::Answer { id, .. } if self.coven.said == Some(*id) => self.close_coven_box(),
                _ => out.push(i),
            }
        }
        out
    }

    /// summonAsk.js summonOnline `said` and worldModes.js outcome: the realm's kind and prince (the reward book's
    /// `a.s`), shown as the failure's or the greeting's record, or the prince's quest offered.
    // shortcut: a coven's failure spawns no daedric foes here, and the offer shows as boxes, not over the prince's film.
    fn summon_outcome(&mut self, t: i64, quest: &mut QuestHost, level: i32) {
        use dfo_sysa::daedra_summoning as ds;
        let Some(save) = self.driver.entity.as_ref() else { return };
        let book = dfo_rulesc::net::realm::reward_book::reward_book_of(save.get("rewardBook"));
        let at = |k: usize| book["a"]["s"][k].as_f64().map(|v| v as usize);
        let (Some(kind), Some(who)) = (at(0), at(1)) else { return };
        let Some(daedra) = ds::DAEDRA.get(who) else { return };
        let said = |id: f64, fallback: String| {
            let rows: Vec<String> = text_rows(id as u32).into_iter().map(|l| l.replace("%dae", daedra.name)).collect();
            if rows.is_empty() {
                vec![fallback]
            } else {
                rows
            }
        };
        match dfo_rulesd::systems::service_acts::SUMMON_ANSWERS.get(kind).copied() {
            Some("failed") => {
                // DaggerfallQuestPopupWindow.cs:257: a coven's failure spawns one to three of one daedric kind
                // (daedraSummonedWindow.js COVEN_FAIL_FOE_COUNT), at 4..64 from the player
                let roll = |n: usize| ((crate::online::driver::rand01() * n as f64) as usize).min(n - 1);
                let kind = ds::DAEDRIC_FOES[roll(ds::DAEDRIC_FOES.len())];
                let count = COVEN_FAIL_FOE_COUNT.0 + roll(COVEN_FAIL_FOE_COUNT.1 + 1 - COVEN_FAIL_FOE_COUNT.0);
                self.coven.foes = Some((dfo_realm::dex::enums::mobile_type(kind) as u16, count));
                self.coven_box(said(ds::SUMMON_TEXT_FAILED, "The daedra does not answer.".into()), false);
            }
            Some("greeting") => {
                let rows = said(ds::SUMMON_TEXT_BEFORE, format!("{} has met you before.", daedra.name));
                self.coven_box(rows, false);
            }
            Some("quest") => match quest.offer_named(daedra.quest, t as i32, level, true) {
                Some(CovenBox::Offer(rows)) => self.coven_box(rows, true),
                Some(CovenBox::Said(rows)) if !rows.is_empty() => self.coven_box(rows, false),
                _ => {}
            },
            _ => {}
        }
    }

    /// The foes a failed summoning owes the scene, once.
    pub fn take_summon_foes(&mut self) -> Option<(u16, usize)> {
        self.coven.foes.take()
    }

    fn coven_box(&mut self, rows: Vec<String>, yes_no: bool) {
        self.coven.asked += 1;
        let id = COVEN_IDS + self.coven.asked;
        (self.coven.offer, self.coven.said) = if yes_no { (Some(id), None) } else { (None, Some(id)) };
        if let Some(p) = self.world.player_mut() {
            p.door = None;
            p.prompt = Some(Prompt { id, rows, yes_no, pick: Vec::new(), field: None });
        }
    }

    fn close_coven_box(&mut self) {
        self.coven.said = None;
        if let Some(p) = self.world.player_mut() {
            p.prompt = None;
        }
    }
}

/// daedraSummonedWindow.js COVEN_FAIL_FOE_COUNT: the least and the most.
const COVEN_FAIL_FOE_COUNT: (usize, usize) = (1, 3);
/// worldModes.js spawnDaedricPunishment's ring for a coven's failure.
pub const COVEN_FAIL_RING: (f64, f64) = (4.0, 64.0);
/// hostEnchant.js LOOSE_FOE_PLACE_ATTEMPTS.
const LOOSE_FOE_PLACE_ATTEMPTS: usize = 12;

/// hostEnchant.js standLooseFoe's spot for each of `count` foes: placeFoeFreely's ring (dfo-rulesd scene_mount) over
/// `col`, from the player's centre (its feet, yaw and field of view in degrees), each spot held against the ones already taken and `foes`. A foe with no spot after
/// its attempts does not stand.
// shortcut: a flying kind is not lifted 1.5 (none of the daedric five flies).
pub fn loose_spots(
    col: &dfo_motor::collider::Collider,
    (feet, yaw, fov_degrees): ([f64; 3], f64, f64),
    count: usize,
    ring: (f64, f64),
    foes: &[[f64; 3]],
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<[f64; 3]> {
    use dfo_rulesd::systems::quest::scene_mount::{place_foe_freely, RingEnv, RingHit};
    let mut taken: Vec<[f64; 3]> = foes.to_vec();
    let mut out = Vec::new();
    for _ in 0..count {
        let mut spot = None;
        for _ in 0..LOOSE_FOE_PLACE_ATTEMPTS {
            let mut raycast = |o: [f64; 3], d: [f64; 3], reach: f64| {
                let (hit, normal) = col.raycast_normal(o, d, reach, false);
                (hit.dist < reach).then(|| RingHit {
                    point: [o[0] + d[0] * hit.dist, o[1] + d[1] * hit.dist, o[2] + d[2] * hit.dist],
                    normal: normal.unwrap_or([-d[0], -d[1], -d[2]]),
                    distance: hit.dist,
                })
            };
            let held = taken.clone();
            let mut overlap = |p: [f64; 3], r: f64| {
                held.iter().any(|f| (f[0] - p[0]).hypot(f[2] - p[2]) < r * 2.0 && (f[1] - p[1]).abs() < 2.0)
            };
            let mut env = RingEnv {
                player: [feet[0], feet[1] + 0.9, feet[2]],
                yaw,
                fov_degrees,
                rolls: &mut *rolls,
                raycast: &mut raycast,
                overlap: &mut overlap,
            };
            spot = place_foe_freely(&mut env, ring.0, ring.1, true);
            if spot.is_some() {
                break;
            }
        }
        if let Some(s) = spot {
            taken.push(s);
            out.push(s);
        }
    }
    out
}

/// offerBoxes' fail: TEXT.RSC's "you're too late" record.
fn fail_rows() -> Vec<String> {
    text_rows(FAIL_TEXT_ID as u32)
}

/// A TEXT.RSC record's lines.
fn text_rows(id: u32) -> Vec<String> {
    let Some(a) = dfo_assets::arena2_path() else { return Vec::new() };
    let Ok(bytes) = dfo_scene::build::read_arena2(&a, "TEXT.RSC") else { return Vec::new() };
    let Ok(r) = dfo_assets::text_rsc::TextRsc::load(&bytes, true) else { return Vec::new() };
    r.plain_text(id)
        .unwrap_or_default()
        .iter()
        .flat_map(|l| l.split('\n').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect::<Vec<_>>())
        .collect()
}

#[cfg(test)]
mod tests {
    struct Flat;
    impl dfo_motor::terrain::HeightSource for Flat {
        fn height_at(&self, _x: f64, _z: f64) -> f64 {
            0.0
        }
    }

    #[test]
    fn a_failed_summonings_foes_stand_in_the_ring_apart() {
        let mut col = dfo_motor::collider::Collider::with_ground(Box::new(Flat));
        // a room's floor, 200 across
        let quad = [-100.0, 0.0, -100.0, 100.0, 0.0, -100.0, 100.0, 0.0, 100.0, -100.0, 0.0, 100.0];
        let id = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        col.add_mesh("floor", &quad, &[0, 2, 1, 0, 3, 2], &id, None);
        let mut dice = crate::hosts::gs::own_foes::xorshift(7);
        let spots = super::loose_spots(&col, ([0.0; 3], 0.0, 60.0), 3, super::COVEN_FAIL_RING, &[], &mut dice);
        assert_eq!(spots.len(), 3);
        for s in &spots {
            let d = s[0].hypot(s[2]);
            assert!((4.0..=64.0).contains(&d), "{s:?}");
        }
        assert!((spots[0][0] - spots[1][0]).hypot(spots[0][2] - spots[1][2]) > 1.0);
    }
}
