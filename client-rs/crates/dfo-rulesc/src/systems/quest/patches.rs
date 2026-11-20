//! src/systems/quest/questPatches.js: the vendored DFU quests' text patches (the Brisien opener, the Duel's town, M0B11Y18's
//! start, the possessed child's sham trail entry), each found its count of times or the read fails.
//!
//! Full paths of the JS this module ports: `src/systems/quest/questPatches.js`.

use dfo_quest::questlines::sheets::{apply_text_patches, TextPatch};

/// SHAM-TRAIL's journal message.
pub const SHAM_TRAIL_MESSAGE: u32 = 1027;
/// SHAM-TRAIL's step.
pub const SHAM_TRAIL_STEP: u32 = 4;
/// The entry's English words (`quest.possessedChild.shamTrail`).
pub const SHAM_TRAIL_EN: &str = "No daedra came out of _child_ when I brought the _item_. _child_ just thanked me and ran off with it. Something is not right here. _guardian_ was staying at _tavern_, and someone there may know more.";
/// A journal message's source width.
pub const ENTRY_WIDTH: usize = 34;

/// `entryLines(text, width)`: words greedily to `width` (UTF-16 units), each line led by one space; a longer word on
/// a line of its own, never an empty line.
pub fn entry_lines(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let len = |s: &str| s.encode_utf16().count();
    for word in text.split(crate::js::is_js_space).filter(|w| !w.is_empty()) {
        if !line.is_empty() && len(&line) + 1 + len(word) > width {
            lines.push(format!(" {line}"));
            line = word.to_string();
        } else if line.is_empty() {
            line = word.to_string();
        } else {
            line = format!("{line} {word}");
        }
    }
    if !line.is_empty() {
        lines.push(format!(" {line}"));
    }
    lines
}

fn p(old: &str, new: &str) -> TextPatch {
    TextPatch { old: old.into(), new: new.into(), count: 1 }
}

/// `QUEST_PATCHES[name]()`: a quest's patches, the sham trail's entry in `sham_trail` (the player's language's words,
/// else [`SHAM_TRAIL_EN`]).
pub fn quest_patches(name: &str, sham_trail: &str) -> Option<Vec<TextPatch>> {
    Some(match name {
        "_BRISIEN" => vec![
            p("\tpc at PiratesHold set _exitstarter_ \n\tsay 1025 \n", "\tpc at PiratesHold set _exitstarter_ \n"),
            p(
                " most appreciative.\n    Before landing in Daggerfall, a sudden storm\n capsized the ship. I barely made it into this cave.\n",
                " most appreciative.\n",
            ),
            p(
                "     I heard about your accident at sea, and feared the\n worst. Now that I've heard you're alive and well, I\n would like the opportunity to meet with you and discuss\n our beloved Emperor's mission in the Iliac Bay.\n",
                "     Word has reached me that you are in the Iliac Bay\n at last, and alive and well. I would like the\n opportunity to meet with you and discuss our beloved\n Emperor's mission here.\n",
            ),
        ],
        "A0C00Y10" => vec![p(" _inn_ in ___giver_ in six hours.", " _inn_ in ___inn_ in six hours.")],
        "M0B11Y18" => vec![
            p("pc at _L.00_ set _S.12_", "pc at _L.00_ set _atL00_"),
            p("_S.12_ task:\n\tclear _conhouse_ \n", "_atL00_ task:\n\tstart task _S.12_ \n\n_S.12_ task:\n\tclear _conhouse_ \n"),
        ],
        "C0B00Y02" => {
            let mut entry = vec![format!("Message:  {SHAM_TRAIL_MESSAGE}"), "%qdt:".into()];
            entry.extend(entry_lines(sham_trail, ENTRY_WIDTH));
            let entry = entry.join("\n");
            vec![
                p(
                    " _qgiver_ will want the _item_ back.\n\n\n-- Symbols used in the QRC file:",
                    &format!(" _qgiver_ will want the _item_ back.\n\n{entry}\n\n\n-- Symbols used in the QRC file:"),
                ),
                p(
                    "\tplace npc _hooker_ at _tavern_ \n\tclear _talkguardian_\n",
                    &format!(
                        "\tplace npc _hooker_ at _tavern_ \n\tclear _talkguardian_\n\tlog {SHAM_TRAIL_MESSAGE} step {SHAM_TRAIL_STEP}\n"
                    ),
                ),
            ]
        }
        _ => return None,
    })
}

/// `applyQuestPatches(questName, text)`: the text with its patches applied, unchanged with none; the error names a
/// patch that no longer finds its text.
pub fn apply_quest_patches(name: &str, text: &str, sham_trail: &str) -> Result<String, String> {
    match quest_patches(name, sham_trail) {
        Some(ps) => apply_text_patches("QUEST-PATCH", name, &ps, text),
        None => Ok(text.to_string()),
    }
}
