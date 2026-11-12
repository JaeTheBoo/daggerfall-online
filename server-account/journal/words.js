// @ts-check
// The book's words for every refusal the journal's door and the sea can answer (server-account/src/journalDoor.js,
// seaJournal.js): one place, so a word the service learns to say without a sentence here turns a test red
// (test/server/journal_activity.test.js) rather than reaching a player as a code. Pure.

/** The sea's refusals, as the captain's log would put them. */
export const SEA_WORDS = Object.freeze({
  peace: 'Veilhaven’s peace holds here: no fight in sight of her.',
  'too-far': 'Out of hail. Close to within a league first.',
  asleep: 'That captain lies at anchor and is not at the helm.',
  busy: 'That ship is already fighting.',
  gone: 'She is gone from these waters.',
  'too-hurt': 'Your ship is too hurt to fight. Mend her first.',
  'no-isle': 'No isle lies in reach to land on.',
  'no-way': 'No way leads there.',
  'done-today': 'You have done that here today.',
  'yard-busy': 'The yard is busy. Come back in a little while.',
  'no-stores': 'There are no Carpenter’s Stores left aboard.',
  whole: 'She is whole already.',
  'in-battle': 'Not while the guns are run out.',
  'no-character': 'Your account has no online character yet.',
  'not-linked': 'Link your DFO Online account first.',
  'at-sea': 'You are at sea already.',
  'no-ship': 'That ship is not in your fleet, or cannot fight.',
  'not-at-sea': 'Set sail first.',
  'no-battle': 'The guns are quiet: there is no fight.',
  'not-ashore': 'You are not ashore.',
  'not-there': 'Walk to it first.',
  mercy: 'She is too broken to fight. Let her limp home.',
});

/** The door's refusals, as the book says them. */
export const DOOR_WORDS = Object.freeze({
  who: 'Discord did not say who you are. Close the journal and open it again.',
  ticket: 'Your sign-in has lapsed. Close the journal and open it again.',
  none: 'Discord did not say who you are. Close the journal and open it again.',
  'proxy-bad': 'Discord’s word could not be read. Close the journal and open it again.',
  'proxy-expired': 'Discord’s word has lapsed. Close the journal and open it again.',
  'oauth-off': 'Signing in through Discord is not set up yet.',
  'oauth-refused': 'Discord did not let the journal sign you in. Try again.',
  rate: 'Slow down a little: the ink needs a moment to dry.',
  body: 'The journal sent something the service could not read.',
  method: 'The journal asked the wrong way. Reload it.',
  'not-found': 'That page is not in this journal.',
  'not-journal': 'That page is not in this journal.',
  offline: 'The courier could not reach the service. Try again in a moment.',
});

/** A refusal's words: the sea's, the door's, or a plain fallback. @param {unknown} word */
export const wordsFor = (word) =>
  /** @type {Record<string, string>} */ (SEA_WORDS)[String(word)] ?? /** @type {Record<string, string>} */ (DOOR_WORDS)[String(word)] ?? 'That could not be done.';
