//! src/net/realm: the realm's books, owners and laws.

// src/net/realm/guildReps.js, src/net/realm/standingReps.js
pub mod guild_reps;
// src/net/realm/killRenown.js
pub mod kill_renown;
// src/net/realm/rewardBook.js
pub mod reward_book;
// src/net/realm/siteTerms.js
pub mod site_terms;
// src/net/realm/stockBook.js (the ask's half)
pub mod stock_ask;
// src/net/realm/saveOwners.js
pub mod save_owners;
// src/net/realm/theftLaw.js
pub mod theft_law;
// src/net/realm/heldGroups.js, with src/net/realm/ownedFields.js's OWN_HELD_GROUPS
pub mod held_groups;
// src/net/realm/handPlace.js
pub mod hand_place;
// src/net/realm/ownRead.js (the take the page reads)
pub mod own_read;
// src/net/realm/pocketLaw.js
pub mod pocket_law;
// src/net/realm/questKeptPieces.js (piecesLaidIn, the one the page reads)
pub mod quest_kept_pieces;

/// `MEND_ON_MAX` (src/net/realm/mendLaw.js): the most pieces one used piece is told to have mended (a Varla Stone mends every
/// enchanted piece worn).
pub const MEND_ON_MAX: usize = 16;
// src/net/realm/giftBook.js (what the page reads)
pub mod gift_book;
// src/net/realm/madeBook.js
pub mod made_book;
// src/net/realm/servedPieceLaw.js
pub mod served_piece_law;
// src/net/realm/spoilBookShape.js and src/net/realm/spoilKills.js
pub mod spoil_book;
// src/net/realm/practicePace.js (the page's half)
pub mod practice_pace;
// src/net/realm/pieceBookShape.js
pub mod piece_book_shape;
// src/net/realm/realmSaveCodec.js (the part with no stream)
pub mod save_codec;
// src/net/realm/leapLaw.js (the page's half)
pub mod leap_law;
// src/net/realm/ownSeats.js (the page's half)
pub mod own_seats;
// src/net/realm/proofBook.js (the page's half)
pub mod proof_book;
// src/net/realm/lawBook.js (the page's half)
pub mod law_book;
// src/net/realm/craftBook.js (the page's half)
pub mod craft_book;
// src/net/realm/charHome.js (the page's half)
pub mod char_home;
pub mod home_change;
pub mod owned_fields;
