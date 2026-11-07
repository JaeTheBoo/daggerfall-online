// @ts-check
// Song sheets: the music box's Sheet music item (musicSheetRow.js), its `message` past the box's tunes naming a song
// (SONG_SHEET_BASE + its index). Read, a sheet adds its song to the songbook and is spent; a known one is kept to sell.
// A foe of my killing blow may drop one, and a minstrel sells them. A sheet found is a song of the province it is found
// in, or a song of anywhere; one not yet known most of the time while any is left.
import { t } from '../textManager.js';
import { setItemFields, mintCondition } from '../item/itemTemplates.js';
import { MUSIC_SHEET_TEMPLATE, MUSIC_SHEET_GROUP } from '../musicSheetRow.js';
import { registerPlayerKillListener } from '../playerKills.js';
import { playerDoor } from '../playerDoor.js';
import { addItem } from '../inventory.js';
import { provinceKeyAt } from '../../world/tamriel/tamrielLand.js';
import { bayToPicture } from '../../world/tamriel/tamrielFrame.js';
import { SONGS, STARTER_SONG, songOf, songIndexOf } from './songScores.js';
import { knowsSong, learnSong } from './songbook.js';

/** A sheet's `message` at and past this names a song; below it, a music box tune (musicBox.js MUSIC_TUNES). */
export const SONG_SHEET_BASE = 1000;
/** A kill's chance to drop a song sheet, and the share that is a song not yet known while any is left. */
export const SONG_SHEET_CHANCE = 1 / 40;
export const SONG_SHEET_NEW_SHARE = 0.75;
/** A sheet's price at a minstrel. */
export const SONG_SHEET_PRICE = 60;

/** The song a sheet teaches, or null. */
export function sheetSongOf(/** @type {any} */ item) {
  if (item?.templateIndex !== MUSIC_SHEET_TEMPLATE || !Number.isSafeInteger(item.message)) return null;
  return songOf(item.message - SONG_SHEET_BASE)?.key ?? null;
}

/** A sheet of the song `key`, or null. */
export function mintSongSheet(/** @type {string} */ key) {
  const i = songIndexOf(key);
  if (i < 0) return null;
  return mintCondition(
    setItemFields({
      group: MUSIC_SHEET_GROUP, templateIndex: MUSIC_SHEET_TEMPLATE, material: 0, flags: 0, variant: 0,
      message: SONG_SHEET_BASE + i, stackCount: 1,
      name: t('song.sheet.item', 'Song sheet: {song}', { song: SONGS[i].title }),
    }),
  );
}

/** The songs a sheet found in province `province` may be: that province's and anywhere's, never the starter. */
export function sheetPool(/** @type {string | null} */ province) {
  const here = SONGS.filter((song) => song.key !== STARTER_SONG && (song.home == null || song.home === province));
  return here.length ? here : SONGS.filter((song) => song.key !== STARTER_SONG);
}

/** Which song a found sheet is: one not yet known SONG_SHEET_NEW_SHARE of the time while any is left, else any. */
export function songSheetFind(/** @type {string | null} */ province, /** @type {() => number} */ rolls = Math.random) {
  const pool = sheetPool(province);
  const fresh = pool.filter((song) => !knowsSong(song.key));
  const from = fresh.length && rolls() < SONG_SHEET_NEW_SHARE ? fresh : pool;
  return from[Math.min(from.length - 1, Math.floor(rolls() * from.length))].key;
}

export const SONG_SHEET_TEXT = Object.freeze({
  found: (/** @type {string} */ song) => t('song.sheet.found', 'You found a song sheet: {song}.', { song }),
  learned: (/** @type {string} */ song, /** @type {string} */ key) =>
    t('song.sheet.learned', 'You learned {song}. Raise an instrument and press {key} to open your songbook.', { song, key }),
  known: (/** @type {string} */ song) => t('song.sheet.known', 'You already know {song}. You can sell this sheet.', { song }),
});

const today = () => Math.floor(Date.now() / 86_400_000);
let _bookKey = () => '9';
/** The word for the songbook's key, as the HUD names it (ui/songKeysWord.js sets it). */
export const setSongbookKeyWord = (/** @type {() => string} */ fn) => {
  if (typeof fn === 'function') _bookKey = fn;
};

/** A sheet read: its song learned and the sheet spent, or, known already, nothing spent. Null for no song sheet. */
export function readSongSheet(/** @type {any} */ item, /** @type {any[]} */ list) {
  const key = sheetSongOf(item);
  if (!key) return null;
  const title = songOf(key)?.title ?? key;
  if (!learnSong(key, today())) return { kind: 'text', text: SONG_SHEET_TEXT.known(title) };
  const i = Array.isArray(list) ? list.indexOf(item) : -1;
  if (i >= 0) list.splice(i, 1);
  return { kind: 'text', text: SONG_SHEET_TEXT.learned(title, _bookKey()) };
}

/** The province key a world map pixel stands in (the Bay's own included), or null at sea. */
export const provinceOfPixel = (/** @type {number} */ px, /** @type {number} */ py) =>
  provinceKeyAt(...bayToPicture(px + 0.5, py + 0.5));

let _province = /** @type {string | null} */ (null);
/** The province the player stands in, off the scene's door: its map pixel where it has one, else the last one known. */
export function sheetProvince(door = playerDoor()) {
  try {
    const at = door?.lairHere?.();
    if (at && Number.isFinite(at.px) && Number.isFinite(at.py)) _province = provinceOfPixel(at.px, at.py);
  } catch {
    /* a lost place keeps the last one known */
  }
  return _province;
}

/** A foe of my killing blow: a song sheet into my pack, SONG_SHEET_CHANCE of the time, once a body. */
const _rolled = new WeakSet();
export function songSheetForKill(/** @type {any} */ entity, door = playerDoor(), /** @type {() => number} */ rolls = Math.random) {
  if (!entity || typeof entity !== 'object' || _rolled.has(entity)) return null;
  _rolled.add(entity);
  const me = door?.player?.();
  if (!me || rolls() >= SONG_SHEET_CHANCE) return null;
  const sheet = mintSongSheet(songSheetFind(sheetProvince(door), rolls));
  if (!sheet) return null;
  addItem((me.items ??= []), sheet);
  door?.say?.(SONG_SHEET_TEXT.found(songOf(/** @type {string} */ (sheetSongOf(sheet)))?.title ?? ''));
  return sheet;
}
registerPlayerKillListener('songSheets', (/** @type {any} */ entity) => {
  songSheetForKill(entity);
});
