//! The town talk engine (src/scenes/townTalk.js `createTownTalk`): the rules a person's topic pick reads, without the
//! window. The window, the keys, the portrait and the pickpocket stay on the page's hosts.
//!
//! Reused, not ported here: talkTopics.js (`toneTaste`, `whereIsAnswer`, `buildingHint`, `reactionTier012`,
//! `TOPIC_CATEGORIES`) from `dfo_society::talk`, and topicTree.js's found and opened groups from
//! `dfo_rulesd::systems::topic_tree`.

pub mod building_names;
pub mod legacy;
pub mod pipeline;
pub mod quest_topics;
pub mod tone;
pub mod topics;
pub mod where_is;

pub use legacy::{answer_pick, legacy_ctx, Pick, Reply};
pub use tone::{TownTalk, TONE_NAMES};
pub use topics::{directory_by_category, Building, Category};
pub use where_is::{answer_text, question_text, TalkText};
