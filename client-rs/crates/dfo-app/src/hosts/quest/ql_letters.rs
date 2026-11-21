//! The notice board's questline letters (src/scenes/quest/questlineOffers.js board): each line on offer at the board,
//! its first step parsed (runner.offerQuest), and the letter that quest opens with (firstLetterTokens) in the board's
//! words (letterText), with the line's giver. A take starts the very quest its card was read from.

use std::collections::HashMap;

use dfo_intent::Player;
use dfo_quest::resource::ResourceKind;
use dfo_quest::{Formatting, Quest};

use super::world::{ClientWorld, QuestActs};

/// One board card: `{ id, title, giver, text }`.
#[derive(Debug, Clone, PartialEq)]
pub struct LetterCard {
    pub id: String,
    pub title: String,
    pub giver: String,
    pub text: String,
}

/// qlLines.js `giver()` of the board's lines (ql.line.<id>.giver).
pub fn giver_of(id: &str) -> &'static str {
    match id {
        "introCrafts" => "a court crafter",
        "introGear" => "an armorer",
        "introSea" => "a harbormaster",
        "introRoad" => "a stable master",
        "introTables" => "a tavern regular",
        "introArena" => "the Arena\u{2019}s Herald",
        "introBay" => "a captain of the watch",
        "introFirmament" => "an astrologer",
        _ => "",
    }
}

/// `letterText(rows)`: each paragraph's hard-wrapped rows joined, the paragraphs a blank line apart.
pub fn letter_text(rows: &[String]) -> String {
    let joined = rows.iter().map(|r| r.trim()).collect::<Vec<_>>().join("\n");
    let mut paras = Vec::new();
    for p in joined.split("\n\n") {
        let p = p.split('\n').filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
        if !p.is_empty() {
            paras.push(p);
        }
    }
    paras.join("\n\n")
}

/// `firstLetterTokens(quest)` expanded and read as rows (questBridge.js tokensToRows): the first `letter` Item with a
/// used message. shortcut: the message's first variant, not `quest.rolls`' draw; upgrade when the dice are public.
fn first_letter_rows(q: &mut Quest, world: &mut ClientWorld) -> Option<Vec<String>> {
    let id = q.resources.iter().find_map(|r| match &r.kind {
        ResourceKind::Item(i) if i.item_name == "letter" && r.used_message_id > 0 => Some(r.used_message_id),
        _ => None,
    })?;
    let mut tokens = q.message(id)?.variants.first()?.clone();
    dfo_quest::macros::expand_quest_message(q, &mut tokens, false, world).ok()?;
    let mut rows = vec![String::new()];
    for t in tokens {
        match t.formatting {
            Formatting::Text => rows.last_mut()?.push_str(&t.text),
            _ => rows.push(String::new()),
        }
    }
    Some(rows)
}

impl super::QuestHost {
    /// questlineOffers.js board(): the board's cards, each line's first step parsed once and kept until taken.
    pub fn board_cards(&mut self, player: Option<&Player>) -> Vec<LetterCard> {
        let ids: Vec<_> = self.board_lines(player);
        let now = self.now;
        let Some(m) = self.machine.as_mut() else { return Vec::new() };
        let mut acts = QuestActs::default();
        let mut world = ClientWorld { now, player, acts: &mut acts, places: None };
        let keep = &mut self.letters;
        keep.retain(|id, _| ids.iter().any(|(i, _)| i == id));
        let mut out = Vec::new();
        for (id, title) in ids {
            if !keep.contains_key(&id) {
                // runner.offerQuest: the first step's script, parsed without starting it
                let first =
                    dfo_quest::questlines::lines::line_by_id(&id).and_then(|l| l.steps.first()).map(|s| s.quest);
                let Some(src) = first.and_then(|f| dfo_quest::World::quest_source(&mut world, f)) else { continue };
                let seed = id.bytes().fold(now as u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
                let dice = Box::new(super::Roll(seed));
                let Ok(mut q) = m.parse(&src, 0, &mut world, dice) else { continue };
                let Some(rows) = first_letter_rows(&mut q, &mut world) else { continue };
                keep.insert(id.clone(), (q, letter_text(&rows)));
            }
            if let Some((_, text)) = keep.get(&id) {
                out.push(LetterCard { giver: giver_of(&id).into(), id, title, text: text.clone() });
            }
        }
        out
    }

    /// The quest a card was read from, handed to the take (questlineOffers.js take(id, o.quest)).
    pub fn take_letter(&mut self, id: &str) -> Option<Quest> {
        self.letters.remove(id).map(|(q, _)| q)
    }
}

/// The parsed offers kept between frames, by line id.
pub type Letters = HashMap<String, (Quest, String)>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_joins_its_rows_by_paragraph() {
        let rows: Vec<String> =
            ["Dear friend,", "", "Come to", "the docks. ", "", "", "A friend"].map(String::from).into();
        assert_eq!(letter_text(&rows), "Dear friend,\n\nCome to the docks.\n\nA friend");
        assert_eq!(giver_of("introSea"), "a harbormaster");
    }
}
