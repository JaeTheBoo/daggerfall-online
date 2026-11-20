//! Ports of `src/systems/bounty/`. `src/systems/bounty/bountyJournal.js` holds no rule left to port: its id test
//! (isBountyQuestId, BOUNTY_QUEST_PREFIX) is dfo-trades `bounty::reward`, and the rest hands the journal's abandon,
//! share and can-share asks to the bounty board the host registers (wiring).
