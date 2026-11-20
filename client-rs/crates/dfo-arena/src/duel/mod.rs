//! Duels and the arena's network side, ported from `src/net/duel/`, `src/net/arena/` and the rules of
//! `src/ui/duelPrompt.js`.
//!
//! - [`session`]: the duel's state machine (src/net/duel/duelSession.js) - the handshake, the ring, the blows sent, the end.
//! - [`record`]: the duelling record's words and the Inspect card's kept reads (src/net/duel/duelRecord.js).
//! - [`receipt`]: a duel's signed result as the client reads it (src/net/duel/duelReceipt.js).
//! - [`prompt`]: the challenge strip's rules (src/ui/duelPrompt.js).
//! - [`arena_law`]: the arena's rooms, season, queue, ladder, referee caps and words (src/net/arena/arenaLaw.js).
//! - [`arena_exhibition`]: the hour's exhibition (src/net/arena/arenaExhibition.js).
//! - [`arena_receipt`]: a bout's receipt as the client reads it (src/net/arena/arenaReceipt.js).
//! - [`arena_claims`]: the receipts this device carries to the account service (src/net/arena/arenaClaims.js).
//! - [`arena_link`]: the hall and the bout mirror (src/net/arena/arenaLink.js).
//! - [`arena_brain`]: a bout's seed (src/net/arena/arenaBrain.js; the brain itself is the relay's).
//!
//! CLIENT-DECIDES: a duel blow's damage is the striker's own roll (`session::DuelManager::blow`), and the ring's centre
//! is the challenger's measure (`on_frame`'s `yes`); the relay clips the first and checks the second. The servers'
//! referee (src/net/duel/duelRef.js), the rating's arithmetic and receipt minting are not here.
pub mod arena_brain;
pub mod arena_claims;
pub mod arena_exhibition;
pub mod arena_law;
pub mod arena_link;
pub mod arena_receipt;
mod js;
pub mod prompt;
pub mod receipt;
pub mod record;
pub mod session;
