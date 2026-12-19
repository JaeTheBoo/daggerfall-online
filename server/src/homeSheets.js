// @ts-check
// The sheet music a kill drops (src/systems/musicBox.js), rolled by the character's home. The game server tells the
// home each foe its character struck down; for each the home rolls the game's own chance on its own dice, picks a tune
// the save neither plays nor holds a sheet of, mints the sheet under an id of its own and lays it in the save's pack. The
// sheet is told as a numbered change that adds it, and its word goes to the page to say. The page rolls none of its
// own where a home holds the rules, so no sheet is a piece of no source.
import {
  MUSIC_BOX_VENDOR,
  MUSIC_SHEET_CHANCE,
  readMusicBox,
  sheetFindOf,
  sheetTunesIn,
  mintSheet,
} from '../../src/systems/musicBox.js';
import { possessedItemLists } from '../../src/systems/item/possessedItems.js';
import { mintItemId } from '../../src/systems/item/itemIds.js';
import { lawfulItem } from '../../src/systems/item/itemLaw.js';
import { HOME_FLUSH_SOON_MS } from '../../src/net/realm/charHome.js';
import { SERVED_MARK } from './homeServedPieces.js';

/** The most sheets one batch of kills lays: a change carries no more pieces. */
export const SHEETS_A_BATCH = 8;
/** The home's own dice, in [0, 1). */
const homeDice = () => crypto.getRandomValues(new Uint32Array(1))[0] / 2 ** 32;

/**
 * The sheets `kills` kills drop, put in save `save`'s pack (parsed, in place): one roll a kill, the tune one the box
 * the save holds does not play and no list the save holds has a sheet of. Answers the sheets as the save now holds them.
 * @param {any} save @param {number} kills @param {() => number} [rolls]
 */
export function sheetsLaid(save, kills, rolls = homeDice) {
  /** @type {any[]} */
  const m = [];
  const learnedTunes = readMusicBox(save?.modData?.[MUSIC_BOX_VENDOR]).tunes;
  const heldSheetTunes = sheetTunesIn(possessedItemLists(save));
  for (let n = 0; n < kills && m.length < SHEETS_A_BATCH; n++) {
    if (rolls() >= MUSIC_SHEET_CHANCE) continue;
    const tune = sheetFindOf(learnedTunes, heldSheetTunes, rolls);
    // every tune is learned or held: no kill of the batch drops a sheet
    if (!tune) break;
    const it = mintSheet(tune);
    if (!it || !lawfulItem(it)) continue;
    heldSheetTunes.add(tune);
    it.uid = mintItemId();
    (Array.isArray(save.items) ? save.items : (save.items = [])).push(it);
    m.push(JSON.parse(JSON.stringify(it)));
  }
  return m;
}

/**
 * The sheets the `kills` kills of a batch drop for character `h` of home `home`, where the home holds the rules
 * (`mode` not `off`): laid in the save, told as one numbered change, and each one's word sent to the page.
 * @param {any} home @param {any} h @param {number} kills @param {string} mode @param {() => number} [rolls]
 */
export async function sheetsServed(home, h, kills, mode, rolls = homeDice) {
  const o = h?.owned;
  if (mode === 'off' || !(kills > 0) || !o || h.dead || typeof h.save !== 'string') return;
  /** @type {any} */
  let save = null;
  try {
    save = JSON.parse(h.save);
  } catch {
    return;
  }
  if (!save || typeof save !== 'object' || Array.isArray(save)) return;
  const m = sheetsLaid(save, kills, rolls);
  if (!m.length) return;
  h.save = JSON.stringify(save);
  const due = Date.now() + HOME_FLUSH_SOON_MS;
  h.due = h.dirty && h.due != null ? Math.min(h.due, due) : due;
  h.dirty = true;
  const told = home._change(o, { m, [SERVED_MARK]: 1 });
  console.log(`made: ${h.id} ${mode} sheet music laid ${m.map((it) => it.uid).join(' ')}`);
  await home._keepLight();
  home._tell({ t: 'own', ...told });
  for (const it of m) home._tell({ t: 'served', w: 'sheet', u: it.uid });
}
