// @ts-check
// What a hideout's chest and a fallen resident's remains hold where the character's home has the game server roll them
// (game-server/src/siteRolls.js) on the seed the home drew: the page's own laws (scenes/hideouts.js bandChest,
// scenes/livingWorld/remainsGoods.js livingRemainsLay) on the terms the page names (net/realm/siteTerms.js), at the
// home's level. Each answers a spoils list (net/realm/spoilBook.js): coin as gold, every other piece as an item.
import { lwRng } from './seed.js';
import { purseOf } from './caravanDoor.js';
import { ROB_GOLD, TAKE_GOODS, TAKE_GOODS_MAX, TAKE_PURSE_SHARE } from './outlaws.js';
import { stockShopShelf } from '../shopStock.js';
import { BUILDING_TYPES } from '../../world/buildingNames.js';
import { isBagItem } from '../../net/bagLaw.js';
import { isSurvivalItem } from '../survival/items.js';
import { ENEMY_BASICS } from '../../characters/enemy/enemyBasics.js';
import { generateItems, enemyLootTableKey, createRandomWeapon, createRandomArmor } from '../loot/loot.js';
import { setItemFields, mintCondition, isAmmunition } from '../item/itemTemplates.js';
import { isGoldPieces } from '../inventory.js';
import { mintKeepsake } from './keepsake.js';

/** A piece a chest may hold, as scenes/hideouts.js chestPiece: none of a general store's fixed pieces. @param {any} it */
const chestPiece = (it) => !!it && it.group !== 'Transportation' && !isBagItem(it) && !isSurvivalItem(it);
/** A piece as a list's thing: coin as gold. @param {any} it */
const thingOf = (it) => (isGoldPieces(it) ? { kind: 'gold', gold: it.stackCount ?? 1 } : { kind: 'item', item: it });

/**
 * A chest's take: TAKE_GOODS of a general store's back shelf a robbed party, drawn on `seed`, and each party's share of
 * its purse (a counter's TAKE_PURSE_SHARE of it, else ROB_GOLD). @param {number} seed @param {[number, number][]} rb
 */
export function chestList(seed, rb) {
  const goods = Math.min(TAKE_GOODS_MAX, TAKE_GOODS * rb.length);
  const gold = rb.reduce((a, [q, kept]) => a + (kept ? Math.round(purseOf(q) * TAKE_PURSE_SHARE) : ROB_GOLD), 0);
  const shelf = goods ? stockShopShelf({ buildingType: BUILDING_TYPES.GeneralStore, quality: 10 }, {}, { rolls: lwRng(seed, 0x63687374), shelfIndex: 1 }) : [];
  const pool = shelf.filter(chestPiece);
  const draw = lwRng(seed, 0x676f6f64);
  const out = [];
  while (out.length < goods && pool.length) out.push(thingOf(pool.splice(Math.floor(draw() * pool.length), 1)[0]));
  if (gold > 0) out.push({ kind: 'gold', gold });
  return out;
}

/**
 * A fallen resident's remains: its class's loot table at `level`, a weapon, a piece of armour, its purse and its
 * keepsake; null for a class with no loot. @param {number} seed @param {any} t its terms @param {number} level
 */
export function remainsList(seed, t, level) {
  const basics = /** @type {any} */ (ENEMY_BASICS)[t.c];
  if (!basics) return null;
  const rolls = lwRng(seed, 0x676f6f64);
  const items = generateItems(enemyLootTableKey(t.c, basics.lootTableKey ?? '-'), { level, gender: t.x === 1 ? 'female' : 'male' }, rolls);
  for (const raw of [createRandomWeapon(level, rolls), createRandomArmor(level, rolls)]) if (raw && !isAmmunition(raw)) items.push(mintCondition(setItemFields(raw)));
  const keepsake = mintKeepsake({ id: t.i, name: t.n, town: t.w, home: t.h ?? null });
  return [...items.map(thingOf), { kind: 'gold', gold: 5 + Math.floor(rolls() * 20 * level) }, { kind: 'item', item: keepsake }];
}
