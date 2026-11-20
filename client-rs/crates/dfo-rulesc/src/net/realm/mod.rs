//! src/net/realm: the realm's books, owners and laws.

// guildReps.js, standingReps.js
pub mod guild_reps;
// killRenown.js
pub mod kill_renown;
// rewardBook.js
pub mod reward_book;
// siteTerms.js
pub mod site_terms;
// stockBook.js (the ask's half)
pub mod stock_ask;
// saveOwners.js
pub mod save_owners;
// theftLaw.js
pub mod theft_law;
// heldGroups.js, with ownedFields.js's OWN_HELD_GROUPS
pub mod held_groups;
// handPlace.js
pub mod hand_place;
// ownRead.js (the take the page reads)
pub mod own_read;
// pocketLaw.js
pub mod pocket_law;
// questKeptPieces.js (piecesLaidIn, the one the page reads)
pub mod quest_kept_pieces;

/// `MEND_ON_MAX` (mendLaw.js): the most pieces one used piece is told to have mended (a Varla Stone mends every
/// enchanted piece worn).
pub const MEND_ON_MAX: usize = 16;
// giftBook.js (what the page reads)
pub mod gift_book;
// madeBook.js
pub mod made_book;
// servedPieceLaw.js
pub mod served_piece_law;
// spoilBookShape.js and spoilKills.js
pub mod spoil_book;
// practicePace.js (the page's half)
pub mod practice_pace;
// pieceBookShape.js
pub mod piece_book_shape;
// realmSaveCodec.js (the part with no stream)
pub mod save_codec;
// leapLaw.js (the page's half)
pub mod leap_law;
// ownSeats.js (the page's half)
pub mod own_seats;
// proofBook.js (the page's half)
pub mod proof_book;
// lawBook.js (the page's half)
pub mod law_book;
// craftBook.js (the page's half)
pub mod craft_book;
// charHome.js (the page's half)
pub mod char_home;
pub mod home_change;
pub mod owned_fields;
