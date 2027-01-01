// @ts-check
// A gathering tool's part in a harvest. The service counts the tool's affixes from the word its character's home signed
// (src/net/realm/toolWord.js), never from the page. A node that Rare spawns made richer takes the affixes of a tool with as
// much Rare spawns alone, so changing tools between the two gains nothing. And a tree or a patch that Regrowth grew back is
// harvested once more, under a row of its own.
import { spawnVoucherFresh } from '../../src/net/realm/spawnLaw.js';
import { toolWordTrue } from '../../src/net/realm/toolWord.js';
import { FIND_WITHOUT_ODDS, NO_GIFTS, giftShare, slotOfNode, spawnShareFor } from '../../src/net/toolGifts.js';
import { rarerHerb } from '../../src/net/nodeLaw.js';
import { herbKey, topTierOf } from '../../src/net/professionLaw.js';

/** @typedef {import('../../src/net/toolGifts.js').ToolGifts} ToolGifts */

/** What marks the row of a node's second harvest: no node's own key ends in it. */
const AGAIN_MARK = '+';
/** The kinds of node that can grow back: a tree and a herb patch, but no Amber Tree. */
const REGROWS = Object.freeze(['tree', 'herb']);

/**
 * What the page's word says of the tool in use, or that it says nothing. A word that does not hold is logged, and the
 * harvest goes on without the tool. @param {any} env @param {{ id: string }} player @param {string} character
 * @param {string} kind the node's @param {unknown} word @param {number} at the harvest's second @returns {Promise<ToolGifts>}
 */
export async function toolSaid(env, player, character, kind, word, at) {
  if (word === undefined || word === null) return NO_GIFTS;
  const told = await toolWordTrue(env?.VAULT_KEY, player.id, character, word);
  const fault = !told
    ? 'unsigned'
    : told.slot !== slotOfNode(kind)
      ? 'another tool'
      : spawnVoucherFresh(told.t, at)
        ? null
        : 'stale';
  if (!fault) return /** @type {{ gifts: ToolGifts }} */ (told).gifts;
  console.log(`tools: ${player.id} word refused (${fault}) for a ${kind}`);
  return NO_GIFTS;
}

/** What a tool gives a node of `kind` whose roll had `shares` of Rare spawns: nothing where the roll had more than the
 *  tool has. @param {ToolGifts} gifts @param {readonly number[] | undefined} shares @param {string} kind */
export const giftsAtNode = (gifts, shares, kind) =>
  spawnShareFor(shares, kind) > giftShare(gifts, 'toolSpawns') ? NO_GIFTS : gifts;

/** Whether Rare Finds gives a find that has no odds of its own. A die is drawn only for a tool that has it.
 *  @param {ToolGifts} gifts @param {() => number} dice */
export const extraFind = (gifts, dice) => {
  const share = giftShare(gifts, 'toolFinds');
  return share > 0 && dice() < share * FIND_WITHOUT_ODDS;
};

/** The second, rarer herb Rare Finds gives beside a patch's, as a material's key, or null.
 *  @param {ToolGifts} gifts @param {{ day: number, climate: number, region: number, confirmed: boolean, tables: any, tier: number }} patch
 *  @param {number} rank @param {() => number} dice */
export function secondHerb(gifts, patch, rank, dice) {
  if (!extraFind(gifts, dice)) return null;
  const herb = rarerHerb({ ...patch, topTier: topTierOf(rank) }, dice());
  return herb && herbKey(herb.herb, patch.region);
}

/** Whether a node of `kind` can grow back after its first harvest. @param {string} kind */
export const growsBack = (kind) => REGROWS.includes(kind);
/** The key a node's harvest is kept by: its second has one of its own. @param {string} node @param {boolean} again */
export const harvestRowKey = (node, again) => (again ? `${node}${AGAIN_MARK}` : node);
/** The node a harvest's row is of. @param {string} rowKey */
export const nodeOfRow = (rowKey) => (rowKey.endsWith(AGAIN_MARK) ? rowKey.slice(0, -AGAIN_MARK.length) : rowKey);

/**
 * Reads whether a character's first harvest of a node left it grown back: one row if so. The harvest asked for is then
 * its second. @param {any} db @param {{ player: string, character: string, day: number, node: string, kind: string }} harvest
 */
export const regrownStatement = (db, { player, character, day, node, kind }) =>
  db
    .prepare(
      'SELECT 1 FROM node_harvests WHERE day = ?1 AND node = ?2 AND kind = ?3 AND player = ?4 AND char_id = ?5 AND regrown = 1',
    )
    .bind(day, node, kind, player, character);

/**
 * The nodes a day's harvests took, as a page reads them. One that grew back is left out until its second harvest.
 * @param {readonly { node: string, kind: string, regrown: number }[]} rows @returns {string[]}
 */
export function takenNodes(rows) {
  const nodeWord = (/** @type {{ node: string, kind: string }} */ row) => `${nodeOfRow(row.node)}|${row.kind}`;
  const isSecond = (/** @type {{ node: string }} */ row) => row.node.endsWith(AGAIN_MARK);
  const done = new Set(rows.filter(isSecond).map(nodeWord));
  return rows.filter((row) => !isSecond(row) && (Number(row.regrown) !== 1 || done.has(nodeWord(row)))).map(nodeWord);
}
