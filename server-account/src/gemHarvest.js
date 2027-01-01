// @ts-check
// A gem vein's or an Amber Tree's harvest (src/net/gemNodes.js, src/net/gemVeins.js): what the node is by the law, the
// goods the service's dice give of it, and the Unknown Gem it may hold, each a row of its own (gem_records). The
// decision, the counts and the experience are every harvest's (professions.js harvestNode). The part has two switches
// (src/net/jewelParts.js): `gemVeins` for the veins and the trees, `unknownGems` for what they hide.
import { AMBER_TREE, DEEP_GEM_VEIN, GEM_VEIN, amberTree, dungeonGemVein, gemVein } from '../../src/net/gemNodes.js';
import { gemFinds, gemXpTier, gemsInVein, unknownGemFind } from '../../src/net/gemVeins.js';
import { TREE_YIELD, treeYield, wholeYield } from '../../src/net/nodeLaw.js';
import { NO_GIFTS, favouredGem, giftShare } from '../../src/net/toolGifts.js';
import { ENEMY_GEM_SHARE_PART, specialGemPart } from '../../src/net/jewelParts.js';
import { SPECIAL_GEMS } from '../../src/net/specialGemLaw.js';
import { jewelParts } from './jewelParts.js';
import { isDeveloper } from './titles.js';

/** @typedef {import('../../src/net/toolGifts.js').ToolGifts} ToolGifts */

/** How long a process keeps the switches it read, in seconds. */
export const GEM_SWITCHES_KEEP_S = 30;
/** @typedef {{ gemCrafting: string, gemVeins: string, unknownGems: string, sockets: string, chainArmour: string, spellCost: string, newAffixes: string, toolAffixes: string, harderEnemies: string, imprintGems: string, enemyGems: number, specialGems: Record<string, string> }} GemSwitches `specialGems` each gem's own, by its id */
/** @type {WeakMap<object, { at: number, switches: GemSwitches }>} each database's kept read, by its binding */
const kept = new WeakMap();

/** The switches as they stand, read at most once in GEM_SWITCHES_KEEP_S, from the primary: a request's own session is
 *  a new object each time. @param {{ db: any, primary?: any, nowS: number }} ctx @returns {Promise<GemSwitches>} */
export async function gemSwitches({ db, primary = db, nowS }) {
  const held = kept.get(primary);
  if (held && nowS >= held.at && nowS - held.at < GEM_SWITCHES_KEEP_S) return held.switches;
  const parts = await jewelParts(primary);
  const switches = {
    gemCrafting: String(parts.gemCrafting.value),
    gemVeins: String(parts.gemVeins.value),
    unknownGems: String(parts.unknownGems.value),
    sockets: String(parts.sockets.value),
    chainArmour: String(parts.chainArmour.value),
    spellCost: String(parts.spellCost.value),
    newAffixes: String(parts.newAffixes.value),
    toolAffixes: String(parts.toolAffixes.value),
    harderEnemies: String(parts.harderEnemies.value),
    imprintGems: String(parts.imprintGems.value),
    enemyGems: Number(parts[ENEMY_GEM_SHARE_PART].value),
    specialGems: Object.fromEntries(SPECIAL_GEMS.map(({ id }) => [id, String(parts[specialGemPart(id)].value)])),
  };
  kept.set(primary, { at: nowS, switches });
  return switches;
}

/** Whether a switch lets `player` in: everyone at `on`, developers alone at `dev`. @param {string} state
 *  @param {any} player @param {any} env */
const openTo = (state, player, env) => state === 'on' || (state === 'dev' && isDeveloper(player, env));

/** The special gems whose effect a door keeps out. @param {GemSwitches} switches @param {(state: string) => boolean} isOpen */
export const closedSpecialGems = ({ specialGems }, isOpen) =>
  Object.keys(specialGems).filter((id) => !isOpen(specialGems[id]));

/** What the switches say to one player's page: whether gems go in a craft, gem veins stand for them, sockets can be
 *  tried for, the stations make mail and Brigandine, worn armour adds spell cost, new gear rolls the newer affixes and
 *  tools their own, new enemies are built harder, imprint gems can be made and set, Unknown Gems are found and refined,
 *  which special gems do nothing, and the enemies' share of gems.
 *  @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export async function gemWordOf(ctx, player, env) {
  const switches = await gemSwitches(ctx);
  return {
    crafting: openTo(switches.gemCrafting, player, env),
    veins: openTo(switches.gemVeins, player, env),
    sockets: openTo(switches.sockets, player, env),
    chain: openTo(switches.chainArmour, player, env),
    spellCost: openTo(switches.spellCost, player, env),
    newAffixes: openTo(switches.newAffixes, player, env),
    toolAffixes: openTo(switches.toolAffixes, player, env),
    harderEnemies: openTo(switches.harderEnemies, player, env),
    imprintGems: openTo(switches.imprintGems, player, env),
    unknownGems: openTo(switches.unknownGems, player, env),
    closedGems: closedSpecialGems(switches, (state) => openTo(state, player, env)),
    enemyShare: switches.enemyGems,
  };
}

/** Whether `player` may set gems at a craft and combine them. @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export const gemCraftingOpen = async (ctx, player, env) => openTo((await gemSwitches(ctx)).gemCrafting, player, env);

/** Whether what `player` makes and rerolls may take the newer affixes. @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export const newAffixesOpenTo = async (ctx, player, env) => openTo((await gemSwitches(ctx)).newAffixes, player, env);

/** Whether `player` may make gathering tools with affixes. @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export const toolAffixesOpenTo = async (ctx, player, env) => openTo((await gemSwitches(ctx)).toolAffixes, player, env);

/** Whether `player` may try for a socket, and make or use a Socket Kit. @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export const socketsOpen = async (ctx, player, env) => openTo((await gemSwitches(ctx)).sockets, player, env);

/** Whether `player` may refine Unknown Gems and trade special gems in. @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export const unknownGemsOpen = async (ctx, player, env) => openTo((await gemSwitches(ctx)).unknownGems, player, env);

/** Whether `player` may make the mail set, Brigandine and their leathers. @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export const chainArmourOpen = async (ctx, player, env) => openTo((await gemSwitches(ctx)).chainArmour, player, env);

/** What a gem harvest needs beside its ground: whether gem veins, and the Unknown Gems in them, are open to `player`.
 *  @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env */
export async function gemHarvestReads(ctx, player, env) {
  const switches = await gemSwitches(ctx);
  return { open: openTo(switches.gemVeins, player, env), unknowns: openTo(switches.unknownGems, player, env) };
}

/**
 * The gem node `n` names, by the law, or null where none stands there.
 * @param {{ kind: string, x?: number, y?: number, dungeon?: number, day: number, slot: number }} n a parsed node id
 * @param {{ seed: number, climate: number, region: number, confirmed: boolean, jungle: boolean, prospector: boolean, tables: any, rareShare?: number }} ground
 *   `prospector` whether the miner is a Gem Prospector, who finds twice as many veins, `rareShare` what Rare spawns gave the node's roll
 */
export function gemNodeOf(n, ground) {
  if (n.kind === DEEP_GEM_VEIN)
    return dungeonGemVein({
      dungeon: Number(n.dungeon),
      day: n.day,
      slot: n.slot,
      confirmed: ground.confirmed,
      prospector: ground.prospector,
      tables: ground.tables,
    });
  const place = { x: Number(n.x), y: Number(n.y), day: n.day, slot: n.slot, ...ground };
  return n.kind === GEM_VEIN ? gemVein(place) : amberTree(place);
}

/**
 * The goods of a gem node, in the shape a harvest's row keeps them: a vein's gem is what was mined, an Amber Tree's
 * Amber stands beside its logs, and the low gems come last. Its quality's tier sets the rank it asks, and its experience
 * is the gatherer's own best tier's. `tool` is what the equipped tool gives, a Wood-Axe's Rare Finds for the Amber's
 * grade, and `bestGemShare` what a Gem Surveyor's perk adds to a vein's. `dice()` is the service's, a unit a call.
 * @param {{ kind: string }} n @param {NonNullable<ReturnType<typeof gemNodeOf>>} found
 * @param {{ rank: number, march: boolean, tideMult: number, tool?: ToolGifts, bestGemShare?: number }} worker @param {() => number} dice
 */
export function gemHarvestGoods(n, found, { rank, march, tideMult, tool = NO_GIFTS, bestGemShare = 0 }, dice) {
  const moreShare = giftShare(tool, 'gemYield');
  const more = moreShare > 0 ? wholeYield(gemsInVein(found.gem, found.quality) * moreShare, dice()) : 0;
  const qualityShare = n.kind === AMBER_TREE ? giftShare(tool, 'toolFinds') : giftShare(tool, 'gemQuality') + bestGemShare;
  const finds = gemFinds({ kind: found.gem, vein: found.quality, rank, more, qualityShare }, dice);
  const goods = {
    tier: found.quality.actTier,
    xpTier: gemXpTier(rank),
    extra: finds.extra,
    extraQty: finds.extraQty || 1,
  };
  if (n.kind !== AMBER_TREE) return { ...goods, material: finds.gem, qty: 1, gem: null };
  const [least, most] = TREE_YIELD;
  const logs = least + Math.floor(dice() * (most - least + 1));
  return {
    ...goods,
    material: /** @type {{ material: string }} */ (/** @type {any} */ (found)).material,
    qty: treeYield({ roll: logs, march, tideMult, yieldShare: giftShare(tool, 'toolYield') }, dice()),
    gem: finds.gem,
  };
}

/**
 * The Unknown Gem a harvest of `found` gives, `{ type, id }`, or null: only while its switch is open, and only to a page
 * that carries its goods, for it is an item of the pack and never a count of the Stores. A Pick-Axe's Unknown Gem Find
 * raises the chance, as a Wood-Axe's Rare Finds does at an Amber Tree, and its one favoured type comes more often.
 * @param {NonNullable<ReturnType<typeof gemNodeOf>>} found
 * @param {{ unknowns: boolean }} reads @param {{ carry: boolean, tool?: ToolGifts }} page
 * @param {() => number} dice @param {() => string} mintRecordId
 */
export function unknownGemOf(found, { unknowns }, { carry, tool = NO_GIFTS }, dice, mintRecordId) {
  if (!unknowns || !carry) return null;
  // a tool has one of the two: Unknown Gem Find is a Pick-Axe's own, and it has no Rare Finds
  const findShare = giftShare(tool, 'unknownGemFind') + giftShare(tool, 'toolFinds');
  const type = unknownGemFind({ vein: found.quality, findShare, favoured: favouredGem(tool) }, dice);
  return type === null ? null : { type, id: mintRecordId() };
}

/** The record of the Unknown Gem a harvest found, written only where the harvest's own row stands.
 *  @param {any} db @param {{ player: string, rid: string, nonce: string, nowS: number }} harvest */
export const unknownGemRecordStep = (db, { player, rid, nonce, nowS }) =>
  db
    .prepare(
      `INSERT OR IGNORE INTO gem_records (id, kind, type, source, player, char_id, found_at)
      SELECT unknown_id, 'unknown', unknown_type, node, player, char_id, ?4
      FROM node_harvests WHERE player = ?1 AND rid = ?2 AND n = ?3 AND unknown_id IS NOT NULL`,
    )
    .bind(player, rid, nonce, nowS);
