// @ts-check
// A minstrel sells its songs: spoken to, it offers the sheet of a song it plays that the player neither knows nor
// carries yet, the first of its own order (seeded by its name), before the conversation. Every song is in its book, the
// province's own and anywhere's alike, so a minstrel is how a bard far from a song's home finds it.
// Asked through the living world's talk door (scenes/caravanHost.js offers), with its window and its voice.
import { t } from '../../systems/textManager.js';
import { playerDoor } from '../../systems/playerDoor.js';
import { totalGoldAmount, deductGold } from '../../systems/court.js';
import { addItem } from '../../systems/inventory.js';
import { firstNameOf } from '../../systems/livingWorld/lines.js';
import { SONGS, STARTER_SONG } from '../../systems/instruments/songScores.js';
import { knowsSong } from '../../systems/instruments/songbook.js';
import { mintSongSheet, sheetSongOf, SONG_SHEET_PRICE } from '../../systems/instruments/songSheets.js';
import { nameHash } from '../../systems/instruments/musicianIds.js';

export const MINSTREL_TEXT = Object.freeze({
  ask: (/** @type {string} */ name, /** @type {string} */ song) =>
    t('minstrel.ask', '{name} smiles. "I can teach you {song}. The sheet is yours for {price} gold."', { name, song, price: SONG_SHEET_PRICE }),
  buy: (/** @type {string} */ song) => t('minstrel.buy', 'B - buy {song}', { song }),
  talk: () => t('minstrel.talk', 'A - talk'),
  bye: () => t('minstrel.bye', 'Esc - goodbye'),
  bought: (/** @type {string} */ song) => t('minstrel.bought', 'You bought the sheet for {song}. Use it to learn the song.', { song }),
  noCoin: () => t('minstrel.noCoin', 'You do not have enough gold.'),
});

/** The songs a minstrel offers, in its own order: every song but the starter, seeded by its name. Pure. */
export function minstrelBook(/** @type {{ id: string }} */ res) {
  return SONGS.filter((song) => song.key !== STARTER_SONG)
    .map((song) => ({ song, rank: nameHash(`${res.id}:${song.key}`) }))
    .sort((a, b) => a.rank - b.rank)
    .map((x) => x.song);
}

/**
 * The minstrel's offer, if `person` is one with a song the player does not know: its window opened, answering true.
 * @param {any} person @param {() => void} talk
 * @param {{ choose: (lines: string[], options: any[]) => void, say: (s: string) => void, player?: () => any }} deps
 */
export function minstrelOffers(person, talk, { choose, say, player = () => playerDoor()?.player?.() }) {
  const res = person?.living?.res;
  if (res?.job !== 'minstrel' || typeof choose !== 'function') return false;
  const carried = new Set((player()?.items ?? []).map(sheetSongOf).filter(Boolean));   // a sheet bought and not yet read
  const song = minstrelBook(res).find((one) => !knowsSong(one.key) && !carried.has(one.key));
  if (!song) return false;
  const buy = () => {
    const me = player();
    if (!me) return;
    if (totalGoldAmount(me) < SONG_SHEET_PRICE) {
      say(MINSTREL_TEXT.noCoin());
      return;
    }
    const sheet = mintSongSheet(song.key);
    if (!sheet) return;
    deductGold(me, SONG_SHEET_PRICE);   // the purse was enough: nothing is left owed
    addItem((me.items ??= []), sheet);
    say(MINSTREL_TEXT.bought(song.title));
  };
  choose([MINSTREL_TEXT.ask(firstNameOf(res.name ?? ''), song.title)], [
    { code: 'KeyB', label: MINSTREL_TEXT.buy(song.title), action: buy },
    { code: 'KeyA', label: MINSTREL_TEXT.talk(), action: () => talk() },
    { code: 'Escape', label: MINSTREL_TEXT.bye(), action: () => {} },
  ]);
  return true;
}
