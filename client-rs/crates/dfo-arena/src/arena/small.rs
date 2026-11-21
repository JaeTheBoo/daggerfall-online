//! The arena's small laws: the grounds the Curse of Daggerfall keeps off (`src/systems/arena/arenaGround.js`), the
//! sand's kit law (`src/systems/arena/arenaKit.js`), the quiver that comes back full (`src/systems/arena/arenaQuiver.js`), the music's law (`src/systems/arena/arenaScore.js`)
//! and which sound each crowd cue plays (`src/systems/arena/arenaSound.js`).
//!
//! Full paths of the JS this module ports: `src/systems/arena/arenaKit.js`.

use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};

// ── THE GROUNDS (src/systems/arena/arenaGround.js) ────────────────────────────────────────────────────────────────────────────────
/// `ARENA_GROUND_QUESTS`: the Curse of Daggerfall.
pub const ARENA_GROUND_QUESTS: [&str; 1] = ["S0000977"];
/// `ARENA_GROUND_M`: the grounds' reach from the sand.
pub const ARENA_GROUND_M: f64 = 150.0;
/// `keptOffArenaGround({ questName, feet, centre, inArenaLevel })`: whether a wave of the quest is kept off.
pub fn kept_off_arena_ground(
    quest_name: Option<&str>,
    feet: Option<[f64; 3]>,
    centre: Option<[f64; 3]>,
    in_arena_level: bool,
) -> bool {
    // shortcut: private copy of src/systems/quest/machine.js:questNameIn (owned by module rules-quest), dedupe at merge.
    let Some(q) = quest_name else { return false };
    if !ARENA_GROUND_QUESTS.iter().any(|x| x.to_lowercase() == q.to_lowercase()) {
        return false;
    }
    if in_arena_level {
        return true;
    }
    match (feet, centre) {
        (Some(f), Some(c)) => jsmath::hypot2(f[0] - c[0], f[2] - c[2]) < ARENA_GROUND_M,
        _ => false,
    }
}

// ── THE KIT LAW (src/systems/arena/arenaKit.js) ───────────────────────────────────────────────────────────────────────────────────
/// `SAND_BARRED_EFFECTS`: Invisibility, Levitate, Chameleon, Shadow, Pacify, Charm, Teleport.
pub const SAND_BARRED_EFFECTS: [i64; 7] = [13, 14, 23, 24, 33, 34, 43];
/// `SAND_BARRED_KINDS`: the live effects those leave on the player.
pub const SAND_BARRED_KINDS: [&str; 7] =
    ["invisNormal", "invisTrue", "levitate", "chameleonNormal", "chameleonTrue", "shadeNormal", "shadeTrue"];
/// `SAND_CEILING_M`.
pub const SAND_CEILING_M: f64 = 4.0;
/// `sandPotionRefusal()`: the refusal of a potion now (`on_sand` the JS's `onTheSand()`), or `None`.
pub fn sand_potion_refusal(on_sand: bool) -> Option<&'static str> {
    on_sand.then_some(super::text::refuse::POTION)
}
/// `sandSpellRefusal(sp)`: the refusal of a spell whose effects carry these types, or `None`.
pub fn sand_spell_refusal(on_sand: bool, effect_types: &[i64]) -> Option<&'static str> {
    (on_sand && effect_types.iter().any(|t| SAND_BARRED_EFFECTS.contains(t))).then_some(super::text::refuse::MAGIC)
}

// ── THE QUIVER (src/systems/arena/arenaQuiver.js) ─────────────────────────────────────────────────────────────────────────────────
/// `ARROW_TEMPLATE` (Weapons.Arrow).
pub const ARROW_TEMPLATE: i64 = 131;
/// `PELLET_TEMPLATE` (the Dwemer Pellet).
pub const PELLET_TEMPLATE: i64 = 561;
/// `QUIVER_TEMPLATES`.
pub const QUIVER_TEMPLATES: [i64; 2] = [ARROW_TEMPLATE, PELLET_TEMPLATE];
/// A pack's item as the quiver counts it.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuiverItem {
    /// Its template.
    pub template_index: i64,
    /// Its stack (1 when none).
    pub stack_count: Option<f64>,
    /// Non-zero for a conjured item.
    #[serde(default)]
    pub time_for_item_to_disappear: f64,
    /// A quest's item.
    #[serde(default)]
    pub quest_item: bool,
}
fn counted(it: &QuiverItem, template: i64) -> bool {
    it.template_index == template && it.time_for_item_to_disappear == 0.0 && !it.quest_item
}
fn stack(it: &QuiverItem) -> f64 {
    jsmath::max(0.0, it.stack_count.unwrap_or(1.0))
}
/// One row of the quiver as the bout begins: a kind, its count and the index of its first stack (the copy to mint
/// from).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct QuiverMark {
    /// The template.
    pub template: i64,
    /// How many.
    pub count: f64,
    /// The first stack's index in the pack.
    pub proto: usize,
}
/// `markQuiver(items)`: the quiver as the bout begins.
pub fn mark_quiver(items: &[QuiverItem]) -> Vec<QuiverMark> {
    let mut mark = Vec::new();
    for t in QUIVER_TEMPLATES {
        let mut count = 0.0;
        let mut proto = None;
        for (i, it) in items.iter().enumerate() {
            if counted(it, t) {
                count += stack(it);
                proto.get_or_insert(i);
            }
        }
        if count > 0.0 {
            mark.push(QuiverMark { template: t, count, proto: proto.unwrap_or(0) });
        }
    }
    mark
}
/// `refundQuiver`'s reckoning: for each row of `mark`, how many to hand back into `items` - the fewer of what is
/// missing and what the shot tally counted loosed (`loosed(template)`). Adding them is inventory's `addItem`'s.
pub fn quiver_owed(items: &[QuiverItem], mark: &[QuiverMark], loosed: &dyn Fn(i64) -> f64) -> Vec<(i64, f64)> {
    let mut out = Vec::new();
    for m in mark {
        let now: f64 = items.iter().filter(|it| counted(it, m.template)).map(stack).sum();
        let owed = jsmath::min(m.count - now, loosed(m.template));
        if owed > 0.0 {
            out.push((m.template, owed));
        }
    }
    out
}

// ── THE MUSIC (src/systems/arena/arenaScore.js) ───────────────────────────────────────────────────────────────────────────────────
/// `ARENA_SONGS.march`.
pub const SONG_MARCH: &str = "ARENAMAR.HMI";
/// `ARENA_SONGS.win`.
pub const SONG_WIN: &str = "ARENAWIN.HMI";
/// `ARENA_SCORE_SILENCE`.
pub const ARENA_SCORE_SILENCE: &str = "silence";
/// `ARENA_STING_MS`.
pub const ARENA_STING_MS: f64 = 9000.0;
/// `arenaScoreFor(phase, verdictAt, now)`: a song's name, silence, or `None` (no bout: the director stands).
pub fn arena_score_for(phase: Option<&str>, verdict_at: f64, now: f64) -> Option<&'static str> {
    match phase {
        None | Some("") | Some("done") => None,
        Some("call" | "walk" | "count" | "fight") => Some(SONG_MARCH),
        _ if verdict_at.is_finite() && now - verdict_at < ARENA_STING_MS => Some(SONG_WIN),
        _ => Some(ARENA_SCORE_SILENCE),
    }
}

// ── THE CROWD HEARD (src/systems/arena/arenaSound.js, the rule part) ──────────────────────────────────────────────────────────────
/// `ARENA_CLIPS`: Daggerfall's own clips the crowd plays.
#[allow(missing_docs)]
pub mod clips {
    pub const MALE_GASP: i64 = 386;
    pub const FEMALE_GASP: i64 = 387;
    pub const GROAN: i64 = 458;
    pub const DRUMS: i64 = 28;
    pub const DRUMS_CALL: i64 = 374;
    pub const BELL: i64 = 107;
    pub const FANFARE: i64 = 32;
    pub const TITLE: i64 = 33;
}
/// `PEOPLE_RECORDS`: the voices the made sounds are built of.
pub const PEOPLE_RECORDS: [i64; 10] = [441, 442, 443, 444, 445, 446, 447, 448, 449, 450];
/// `ARENA_CUE_TRIM`.
pub const ARENA_CUE_TRIM: f64 = 0.8;
/// `BED_FADE_S`.
pub const BED_FADE_S: f64 = 0.4;
/// `BED_GAIN`.
pub const BED_GAIN: f64 = 0.55;
/// `bedGain(mood, near)`: the bed's gain.
pub fn bed_gain(mood: f64, near: f64) -> f64 {
    jsmath::max(0.0, jsmath::min(1.0, near)) * BED_GAIN * (0.55 + 0.45 * jsmath::min(1.0, mood.abs() * 1.4))
}
/// What a cue plays: a made sound by its engine key, or one of Daggerfall's clips.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum Sound {
    /// A made sound (`arena:cheer`, ...).
    Made(&'static str),
    /// A DAGGER.SND record.
    Clip(i64),
}
/// One sound to play: what, how loud, and its pitch (1 for a clip).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Play {
    /// The sound.
    pub sound: Sound,
    /// Its volume.
    pub vol: f64,
    /// Its pitch.
    pub pitch: f64,
}
/// `createArenaSound(audio).cue(list, near)`'s rule: what each cue plays. `gasp_flip` the driver's flip (male, then
/// female); `rng` Math.random for a made sound's pitch. The playing is dfo-audio's.
pub fn cue_plays(
    list: &[super::crowd::Cue],
    near: f64,
    gasp_flip: &mut bool,
    rng: &mut dyn FnMut() -> f64,
) -> Vec<Play> {
    let mut out = Vec::new();
    if near.is_nan() || near <= 0.0 {
        return out;
    }
    for c in list {
        let vol = jsmath::max(0.0, jsmath::min(1.0, c.v * near)) * ARENA_CUE_TRIM;
        let clip = |n: i64| Some(Play { sound: Sound::Clip(n), vol, pitch: 1.0 });
        let p = match c.s.as_str() {
            "cheer" | "roar" | "boo" | "applause" => {
                let key = match c.s.as_str() {
                    "cheer" => "arena:cheer",
                    "roar" => "arena:roar",
                    "boo" => "arena:boo",
                    _ => "arena:applause",
                };
                Some(Play { sound: Sound::Made(key), vol, pitch: 0.94 + rng() * 0.12 })
            }
            "gasp" => {
                *gasp_flip = !*gasp_flip;
                clip(if *gasp_flip { clips::MALE_GASP } else { clips::FEMALE_GASP })
            }
            "groan" => clip(clips::GROAN),
            "drums" => clip(clips::DRUMS),
            "drumsCall" => clip(clips::DRUMS_CALL),
            "bell" => clip(clips::BELL),
            "fanfare" => clip(clips::FANFARE),
            "title" => clip(clips::TITLE),
            _ => None,
        };
        out.extend(p);
    }
    out
}
