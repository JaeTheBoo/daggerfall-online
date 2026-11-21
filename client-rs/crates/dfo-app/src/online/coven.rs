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
    asked: u32,
    offer: Option<u32>,
    said: Option<u32>,
}

impl super::OnlineWorld {
    /// The coven's Quest press and its boxes' answers taken; every other intent passed on.
    pub fn coven_quest(&mut self, intents: Vec<Intent>, quest: &mut QuestHost) -> Vec<Intent> {
        let mut out = Vec::new();
        let level = self.world.player().map_or(1, |p| p.level);
        for i in intents {
            match &i {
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

/// offerBoxes' fail: TEXT.RSC's "you're too late" record.
fn fail_rows() -> Vec<String> {
    let Some(a) = dfo_assets::arena2_path() else { return Vec::new() };
    let Ok(bytes) = dfo_scene::build::read_arena2(&a, "TEXT.RSC") else { return Vec::new() };
    let Ok(r) = dfo_assets::text_rsc::TextRsc::load(&bytes, true) else { return Vec::new() };
    r.plain_text(FAIL_TEXT_ID as u32)
        .unwrap_or_default()
        .iter()
        .flat_map(|l| l.split('\n').map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).collect::<Vec<_>>())
        .collect()
}
