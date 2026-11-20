//! Ports of `src/systems/questlines/`. The rest of the folder's leftovers: `src/systems/questlines/qlActs.js`'s acts
//! are dfo-quest `questlines::acts` (ACT_IDS is its keys; setActSink and hearActs are the host's listeners);
//! `src/systems/questlines/qlEliteFoe.js`'s test is dfo-quest `questlines::acts::elite_foe_slain_in` (hearEliteFoesIn
//! registers a kill listener); `src/systems/questlines/qlFamilies.js`'s LIST_GROUP_FAMILY and UNLISTED_FAMILY are
//! read only by the authoring tools (tools/qlCheck.mjs, tools/qlSheetDraft.mjs), so no client reads them.

pub mod ql_law;
