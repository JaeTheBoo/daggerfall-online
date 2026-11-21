//! The town's rumour on the notice board (src/systems/rumorMill.js `getNewsOrRumorsForBulletinBoard`, DFU's
//! TalkManager.GetNewsOrRumorsForBulletinBoard): the first valid sign rumour's first variant, macro-expanded.
//!
//! The mill is the rumour list rumorMill.js keeps: `addNonQuestRumor` (a random TEXT.RSC variant frozen at add time,
//! `getFlagsForNewRumor`'s sign types), `refreshRumorMill`'s cull and `getValidRumors(true)`'s board filter. It is fed
//! by dfo-realm's region power walk (regionPower.js), as the JS feeds it.
//!
//! shortcut: the walk is regionPower.js bootstrapRegionPower over FACTION.TXT, run once a relay day with that day's
//! generator (worldTick.js dayRng, DAY_SALT.powers); it does not replay the character's own 7- and 38-day walks
//! (worldTick.js) or quests' power changes. Upgrade when the client keeps the character's factionRep and tick.

use dfo_assets::faction::FactionFile;
use dfo_assets::text_rsc::{rsc, TextRsc, Token, TOKEN_TEXT};
use dfo_realm::region::conditions::{create_region_conditions, REGION_COUNT};
use dfo_realm::region::power::{bootstrap_region_power, dice100, Walk};
use dfo_realm::region::relations::{Faction as PowerFaction, FactionDict as PowerDict};
use dfo_sheet::dfrandom::DfRandom;
use dfo_society::talk_text::{expand_talk_macros, TextToken};
use dfo_sysa::js::SeededRng;

/// rumorMill.js ALLOWED_BULLETIN_TEXT_IDS.
pub const ALLOWED_BULLETIN_TEXT_IDS: [i64; 7] = [1475, 1476, 1477, 1478, 1479, 1482, 1483];
/// rumorMill.js NON_QUEST_RUMOR_TTL_MINUTES.
pub const NON_QUEST_RUMOR_TTL_MINUTES: f64 = 43140.0;
/// worldTick.js SHARED_DAY_SEED and DAY_SALT.powers.
const SHARED_DAY_SEED: u32 = 0x4441_5953;
const SALT_POWERS: u32 = 2;

/// One CommonRumor entry (rumorMill.js `addNonQuestRumor`'s record).
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub tokens: Vec<Token>,
    pub time_limit: f64,
    pub faction1: i64,
    pub faction2: i64,
    pub region: i64,
    pub flags: i64,
    pub kind: i64,
    pub text_id: i64,
}

/// rumorMill.js `getFlagsForNewRumor`: the seven sign types answer 1, the rest 8 (spoken).
pub fn flags_for_new_rumor(kind: i64) -> i64 {
    if matches!(kind, 10 | 18 | 7 | 4 | 28 | 27 | 26) {
        1
    } else {
        8
    }
}

/// The rumour list (rumorMill.js `listRumorMill`, its CommonRumor half: quest rumours never post on a board).
#[derive(Debug, Default, Clone)]
pub struct Mill {
    pub entries: Vec<Entry>,
}

impl Mill {
    /// `addNonQuestRumor(faction1, faction2, regionID, type, textId)`, its variant already drawn.
    pub fn add_non_quest_rumor(&mut self, r: [i64; 5], tokens: Vec<Token>, now: f64) {
        let [faction1, faction2, region, kind, text_id] = r;
        self.entries.push(Entry {
            tokens,
            time_limit: now + NON_QUEST_RUMOR_TTL_MINUTES,
            faction1,
            faction2,
            region,
            flags: flags_for_new_rumor(kind),
            kind,
            text_id,
        });
    }

    /// `refreshRumorMill`: every entry past its time limit goes.
    pub fn refresh(&mut self, now: f64) {
        self.entries.retain(|e| e.time_limit >= now);
    }

    /// `getValidRumors(true)`'s CommonRumor arm: an allowed id, the region, a sign, and a flagged faction's 75% hush.
    pub fn valid_for_board(
        &self,
        region: i64,
        faction_flags: &dyn Fn(i64) -> Option<i64>,
        roll: &mut dyn FnMut() -> f64,
    ) -> Vec<&Entry> {
        let mut out = Vec::new();
        for e in &self.entries {
            if !ALLOWED_BULLETIN_TEXT_IDS.contains(&e.text_id) {
                continue;
            }
            if e.region != -1 && e.region != region {
                continue;
            }
            if e.flags & 1 != 1 {
                continue;
            }
            if e.faction1 != 0 || e.faction2 != 0 || e.kind != 100 {
                let hushed = |id: i64| id != 0 && faction_flags(id).is_some_and(|f| f & 1 == 1);
                if (hushed(e.faction1) || hushed(e.faction2)) && dice100(75.0, roll()) {
                    continue;
                }
            }
            out.push(e);
        }
        out
    }
}

/// The rows a token list draws: a row closes at each line break (MultiFormatTextLabel's NewLine and justify tokens).
pub fn token_rows(tokens: &[Token]) -> Vec<String> {
    let mut rows = Vec::new();
    let mut cur = String::new();
    for t in tokens {
        if t.formatting == TOKEN_TEXT {
            cur.push_str(&t.text);
        } else if [rsc::NEW_LINE, rsc::JUSTIFY_CENTER, rsc::JUSTIFY_LEFT].contains(&(t.formatting as u8)) {
            rows.push(std::mem::take(&mut cur));
        }
    }
    rows.push(cur);
    while rows.last().is_some_and(|r| r.trim().is_empty()) {
        rows.pop();
    }
    rows
}

/// FACTION.TXT's names and records, and TEXT.RSC, the walk and the board read.
pub struct TownRumours {
    file: FactionFile,
    text: TextRsc<'static>,
    day: Option<i64>,
    mill: Mill,
}

impl TownRumours {
    pub fn load(arena2: &std::path::Path) -> Result<TownRumours, String> {
        let read = |n: &str| dfo_scene::build::read_arena2(arena2, n);
        let file = FactionFile::load(&read("FACTION.TXT")?).map_err(|e| e.0)?;
        // TEXT.RSC is read once and kept for the program's life (TextRsc borrows it)
        let bytes: &'static [u8] = Box::leak(read("TEXT.RSC")?.into_boxed_slice());
        let text = TextRsc::load(bytes, true).map_err(|e| e.0)?;
        Ok(TownRumours { file, text, day: None, mill: Mill::default() })
    }

    fn power_dict(&self) -> PowerDict {
        let list = self
            .file
            .factions
            .iter()
            .map(|a| PowerFaction {
                id: a.id,
                power: a.power as f64,
                region: a.region,
                faction_type: a.kind,
                parent: a.parent,
                ruler_power_bonus: a.ruler_power_bonus as f64,
                ruler_name_seed: a.ruler_name_seed as f64,
                flags: a.flags,
                ally1: a.ally1,
                ally2: a.ally2,
                ally3: a.ally3,
                enemy1: a.enemy1,
                enemy2: a.enemy2,
                enemy3: a.enemy3,
                children: a.children.clone(),
                rest: Default::default(),
            })
            .collect();
        PowerDict::from_list(list)
    }

    /// The day's walk (worldTick.js dayRng): the mill rebuilt once each relay day `day`.
    pub fn step(&mut self, day: i64) {
        if self.day == Some(day) {
            return;
        }
        self.day = Some(day);
        let seed = ((day as u32).wrapping_mul(7919)) ^ SHARED_DAY_SEED ^ SALT_POWERS.wrapping_mul(0x9E37_79B1);
        let mut rng = SeededRng::new(seed);
        let mut rolls = || rng.next_f64();
        let mut dfr = DfRandom::default();
        let mut heard = Vec::new();
        let mut regions = create_region_conditions(REGION_COUNT);
        let mut d = self.power_dict();
        let mut w = Walk { rolls: &mut rolls, dfrandom: &mut dfr, rumors: Some(&mut heard), refreshes: 0 };
        bootstrap_region_power(&mut d, &mut w, Some(&mut regions));
        let mut pick = SeededRng::new(seed ^ 0x5255_4d52);
        self.mill = Mill::default();
        for r in heard {
            // TextProvider.GetRandomTokens: one random variant, frozen at add time
            let n = self.text.variant_count(r[4] as u32);
            let v = (pick.next_f64() * n as f64) as usize;
            let tokens = self.text.variant_tokens(r[4] as u32, v);
            self.mill.add_non_quest_rumor(r, tokens, 0.0);
        }
        self.mill.refresh(0.0);
    }

    /// `getNewsOrRumorsForBulletinBoard` at the board in `region`: the first valid rumour, expanded, as rows.
    pub fn board(&self, region: i64) -> Vec<String> {
        let flags = |id: i64| self.file.faction(id).map(|f| f.flags);
        let mut rng = SeededRng::new(self.day.unwrap_or(0) as u32 ^ region as u32);
        let mut roll = || rng.next_f64();
        let Some(e) = self.mill.valid_for_board(region, &flags, &mut roll).into_iter().next() else {
            return Vec::new();
        };
        token_rows(&self.expand(e))
    }

    /// rumorMill.js `_expandCommon`: the macros over the entry's factions and region (`_resolveRegionID`).
    fn expand(&self, e: &Entry) -> Vec<Token> {
        let fac = |id: i64| self.file.faction(id);
        let region = if e.region != -1 {
            e.region
        } else {
            [e.faction1, e.faction2].iter().filter_map(|&id| fac(id)).map(|f| f.region).find(|&r| r != -1).unwrap_or(-1)
        };
        let region_name = usize::try_from(region)
            .ok()
            .and_then(|r| dfo_assets::maps::REGION_NAMES.get(r))
            .map_or(String::new(), |s| s.to_string());
        let name = |id: i64| fac(id).map(|f| f.name.clone());
        // shortcut: a ruler (%fl1, %ol1, %nrn) is named "the ruler of <faction or region>" (nameHelper.js's name banks are not in this client)
        let ruler = |id: i64| name(id).map(|n| format!("the ruler of {n}"));
        let mut toks: Vec<TextToken> =
            e.tokens.iter().map(|t| TextToken { text: (t.formatting == TOKEN_TEXT).then(|| t.text.clone()) }).collect();
        expand_talk_macros(&mut toks, |sym| {
            let v = match sym {
                "%fx1" | "%fl1" | "%ol1" | "%lt1" => Some(e.faction1),
                "%fx2" | "%fl2" => Some(e.faction2),
                _ => None,
            };
            let key: &str = match sym {
                "%fx1" | "%fx2" => "name",
                "%fl1" | "%fl2" | "%ol1" | "%lt1" => "ruler",
                "%reg" => "reg",
                "%nrn" => "nrn",
                _ => "",
            };
            match (key, v) {
                ("name", Some(id)) => Some(name(id).unwrap_or_default()),
                ("ruler", Some(id)) => Some(ruler(id).unwrap_or_default()),
                ("reg", _) => Some(region_name.clone()),
                ("nrn", _) => Some(format!("the ruler of {region_name}")),
                _ => None,
            }
        });
        e.tokens
            .iter()
            .zip(toks)
            .map(|(t, x)| Token { text: x.text.unwrap_or_else(|| t.text.clone()), ..t.clone() })
            .collect()
    }
}

// pkg-winrows-talkquest
impl TownRumours {
    /// rumorMill.js `getValidRumors()` (spoken, not the board's) with each entry `_expandCommon`'d and joined as
    /// `tokensToString(tokens, false)`: the town talk's "Any news?" pool, each CommonRumor weighing 1
    /// (`weightedRandomRumor`).
    pub fn talk(&self, region: i64) -> Vec<(String, u32)> {
        let flags = |id: i64| self.file.faction(id).map(|f| f.flags);
        let mut rng = SeededRng::new((self.day.unwrap_or(0) as u32 ^ region as u32).wrapping_add(0x7461_6c6b));
        let mut out = Vec::new();
        for e in &self.mill.entries {
            if e.region != -1 && e.region != region {
                continue;
            }
            // sign rumors never speak
            if e.flags & 1 == 1 {
                continue;
            }
            if e.faction1 != 0 || e.faction2 != 0 || e.kind != 100 {
                let hushed = |id: i64| id != 0 && flags(id).is_some_and(|f| f & 1 == 1);
                if (hushed(e.faction1) || hushed(e.faction2)) && dice100(75.0, rng.next_f64()) {
                    continue;
                }
            }
            let text = token_rows(&self.expand(e)).join(" ");
            if !text.trim().is_empty() {
                out.push((text, 1));
            }
        }
        out
    }
}
// pkg-winrows-talkquest end

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &str) -> Token {
        Token { formatting: TOKEN_TEXT, text: s.into(), x: 0, y: 0 }
    }

    #[test]
    fn the_board_takes_a_sign_rumour_of_its_region_alone() {
        let mut m = Mill::default();
        m.add_non_quest_rumor([0, 0, -1, 100, 1450], vec![text("spoken")], 0.0);
        m.add_non_quest_rumor([0, 0, 5, 7, 1477], vec![text("elsewhere")], 0.0);
        m.add_non_quest_rumor([0, 0, 17, 7, 1477], vec![text("here")], 0.0);
        let mut roll = || 0.0;
        let v = m.valid_for_board(17, &|_| None, &mut roll);
        assert_eq!(v.len(), 1);
        assert_eq!(token_rows(&v[0].tokens), ["here"]);
        m.refresh(NON_QUEST_RUMOR_TTL_MINUTES + 1.0);
        assert!(m.entries.is_empty(), "the refresh cull");
    }

    #[test]
    fn a_day_walk_posts_rumours_on_some_board() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let mut t = TownRumours::load(&a).expect("FACTION.TXT and TEXT.RSC");
        t.step(20_000);
        let any = (0..REGION_COUNT as i64).any(|r| !t.board(r).is_empty());
        assert!(any, "a sign rumour stands somewhere");
        // %ptm is answered by no macro handler in the JS or DFU either, so only the mill's own macros are checked
        let ours = ["%fx1[", "%fx2[", "%fl1[", "%fl2[", "%ol1[", "%reg[", "%nrn["];
        assert!((0..REGION_COUNT as i64).all(|r| t.board(r).iter().all(|l| ours.iter().all(|m| !l.contains(m)))));
    }
}
