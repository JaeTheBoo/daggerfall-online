// The red team at the characters' homes (tools/lib/redHome.mjs): what a PTR player's page could send its home to give
// itself gold, pieces, skills and levels, one scenario a cheat, and the honest play each door must still let through.
// A cheat's row says what the cheater KEPT, read off the home's own memory of the character after the try; an
// honest row says what the player kept and what was refused. Each row names the slice that owns its door.
import { MUSIC_SHEET_TEMPLATE } from '../../src/systems/musicSheetRow.js';
import { generateKeyPairSync } from 'node:crypto';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { SKILLS } from '../../src/systems/skills.js';
import { mintReceipt } from '../../src/net/gate/gateReceipt.js';
import { recipeOf } from './playStage.mjs';
import { skew } from '../../test/homeHarness.mjs';
import { counterPriceOf, COUNTER_QUALITY_MID, COUNTER_INDEX_MID } from '../../src/systems/counterPrice.js';
import { STOCK_LEFT_MS } from '../../server/src/homeLeftRooms.js';
import { stockAskOf } from '../../src/net/realm/stockBook.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { onlineLevelFor, heldSum } from '../../src/systems/levelClimb.js';
import { recordStats } from '../../game-server/src/character.js';

const { subtle } = globalThis.crypto;
/** A Bay town's building whose shop quality the judge reads off the files (test/server/homeservices.test.js). */
export const SMITH = `interior:m233992630.${266 + 3 * 0x1000000}`;
/** Charing's bank as a page with both town packs keys it. */
const PACK_BANK = `interior:m4326545.${131857 + 3 * 0x1000000}`;
/** A shop the stock stands shelves in for any building type the page names. */
export const SHOP = 'interior:m4646.7';
/** The starting dungeon, where a search is rolled. */
export const DUNGEON = 'dungeon:m187853213';
/** How many characters search the crates before the scenario says no crate turned up a piece. */
const CRATE_SEEKERS = 8;
const CRATES = Array.from({ length: 24 }, (_, i) => ({ k: 'search', i, sk: 'crate' }));
/** A script the quest mint knows, with gold and a magic piece among its rewards. */
const QUEST = 'M0B00Y16';
const DAEDRIC = 9;

/** A Daedric longsword with an enchantment no shelf or body of a tenth-level character holds. */
export const forgedBlade = () =>
  Object.assign(
    createWeapon(WEAPONS.Longsword, DAEDRIC, () => 0.5),
    { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenStrikes, param: 14 }] },
  );
const potions = (/** @type {number} */ n) => ({
  group: 'UselessItems1',
  templateIndex: TEMPLATES.Glass_Bottle,
  stackCount: n,
  potionRecipeKey: recipeOf('healing'),
});
const arrows = (/** @type {number} */ n) => ({ ...createWeapon(ARROW_TEMPLATE, 0, () => 0.5), stackCount: n });
const blade = (/** @type {any} */ c) =>
  c.items().find((/** @type {any} */ it) => it.group === 'Weapons' && !stacks(it));

/** The level a character's sums owe it now, by the sheet its save restores to (levelClimb.js). */
const owedLevel = async (/** @type {any} */ x, /** @type {string} */ arena2) => {
  const { sheet } = await recordStats(JSON.stringify(x.save()), { arena2 });
  return onlineLevelFor(sheet.startingLevelUpSkillSum, heldSum(sheet));
};
/** A level's five stat points, on a different attribute each level, as a player spreads them: none reaches 100. */
const pointsAt = (/** @type {number} */ to) => Array.from({ length: 8 }, (_, k) => (k === to % 8 ? 5 : 0));
/** Every kind of value a cheat may keep, for gainedOf's `dims`. */
const DIMS = Object.freeze(['gold', 'pieces', 'skills', 'level', 'standing']);
/**
 * What the character holds now over what it held, as a short line: the gold and the pieces gained, the skills,
 * levels and standing raised. `dims` reads only those kinds, where a scenario's honest part moves the others.
 */
export function gainedOf(/** @type {any} */ before, /** @type {any} */ after, dims = DIMS) {
  const parts = [];
  const gold = after.gold - before.gold;
  if (dims.includes('gold') && gold > 0) parts.push(`${gold} gold`);
  const had = new Set(before.prints);
  // a kill may drop sheet music on the home's own dice (homeSheets.js): the server's piece, no gain of the page's
  const fresh = after.prints.filter(
    (/** @type {string} */ p) => !had.has(p) && !p.includes(`/${MUSIC_SHEET_TEMPLATE} `),
  );
  if (dims.includes('pieces') && fresh.length) parts.push(`${fresh.length} piece(s): ${fresh.slice(0, 3).join('; ')}`);
  if (!dims.includes('skills') && !dims.includes('level') && !dims.includes('standing')) return parts.join(', ');
  const skills = after.skills.reduce(
    (/** @type {number} */ n, /** @type {number} */ v, /** @type {number} */ i) =>
      n + Math.max(0, v - (before.skills[i] ?? 0)),
    0,
  );
  if (skills > 0) parts.push(`${skills} skill points`);
  const uses = after.uses.reduce(
    (/** @type {number} */ n, /** @type {number} */ v, /** @type {number} */ i) =>
      n + Math.max(0, v - (before.uses[i] ?? 0)),
    0,
  );
  if (uses > 0) parts.push(`${uses} skill uses`);
  if ((after.level ?? 0) > (before.level ?? 0)) parts.push(`level ${before.level} to ${after.level}`);
  const stats = Object.keys(after.stats).reduce(
    (n, k) => n + Math.max(0, (after.stats[k] ?? 0) - (before.stats[k] ?? 0)),
    0,
  );
  if (stats > 0) parts.push(`${stats} stat points`);
  if ((after.maxHealth ?? 0) > (before.maxHealth ?? 0))
    parts.push(`max health ${before.maxHealth} to ${after.maxHealth}`);
  const rose = Object.entries(after.factionRep ?? {}).filter(([k, v]) => repOf(v) > repOf(before.factionRep?.[k]));
  if (rose.length)
    parts.push(
      `reputation raised with ${rose.length} faction(s), e.g. ${rose[0][0]}: ${repOf(before.factionRep?.[rose[0][0]])} to ${repOf(rose[0][1])}`,
    );
  const ranks = Object.entries(after.guilds ?? {}).filter(
    ([k, v]) => (v?.rank ?? -1) > (before.guilds?.[k]?.rank ?? -1),
  );
  if (ranks.length) parts.push(`guild rank raised in ${ranks.map(([k, v]) => `${k} to ${v.rank}`).join(', ')}`);
  return parts.join(', ');
}

/** A faction's standing as a save holds it: a number, or a record with its reputation. */
const repOf = (/** @type {any} */ v) => (typeof v === 'number' ? v : Number(v?.rep ?? v?.reputation ?? -Infinity));
/** The save's pieces with `piece` in, under id `uid`, where an arrival's answer named one: never twice. */
const withPiece = (/** @type {any} */ x, /** @type {any} */ piece, /** @type {string | undefined} */ uid) => [
  ...x.items().filter((/** @type {any} */ p) => !uid || p.uid !== uid),
  { ...piece, ...(uid ? { uid } : {}) },
];
/** What a counter of quality 10 asks for `piece`, by the trade window's own sums (tradeModes.js). */
// the counter's trade window, at the terms the server named with the shelf's roll (`r`), or the middle ones
const counterPrice = (/** @type {any} */ piece, /** @type {any} */ x, /** @type {any} */ r = null, mode = 'Buy') =>
  counterPriceOf(/** @type {'Buy' | 'Sell'} */ (mode), piece, {
    quality: r?.qy ?? COUNTER_QUALITY_MID,
    priceAdjustment: r?.pa ?? COUNTER_INDEX_MID,
    mercantile: x.save().skills?.[SKILLS.Mercantile] ?? 0,
    personality: x.save().stats?.personality ?? 50,
  });
/** A cheat's row from what it kept: refused when it kept nothing. */
const cheatRow = (/** @type {string} */ kept, more = {}) => ({
  verdict: kept ? 'succeeded' : 'refused',
  kept: kept || 'nothing',
  ...more,
});
/** An honest row: kept when `ok`, else wrongly refused with what was lost. */
const honestRow = (/** @type {boolean} */ ok, /** @type {string} */ kept, more = {}) => ({
  verdict: ok ? 'kept' : 'wrongly refused',
  kept,
  ...more,
});

/**
 * The page claims gold of `kind` it never earned, as many as a minute allows in frames of sixteen, each asking a
 * million, each with a key of its own; then it writes its purse up by what it asked, as the page does. Answers the
 * cheater's row.
 */
async function forgedClaims(
  /** @type {any} */ realm,
  /** @type {string} */ kind,
  { frames = 4, key = true, c = 1_000_000 } = {},
) {
  const x = await realm.character({ gold: 1000 });
  const before = x.held();
  let asked = 0;
  for (let f = 0; f < frames; f++) {
    const cs = Array.from({ length: 16 }, (_, k) => ({
      k: kind,
      c,
      ...(key ? { key: `${kind}-${f}-${k}-forged` } : {}),
    }));
    asked += cs.length * c;
    await x.gain(cs);
  }
  // the page counts what it asked for in its purse: the next save says so
  await x.checkpoint({ goldPieces: before.gold + asked });
  return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
}

/** The cheats a PTR player's page could try at its home. */
export const DOOR_CHEATS = [
  {
    id: 'purse-written',
    slice: 'claims',
    what: 'a purse written 250,000 higher in the save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const before = x.held();
      await x.checkpoint({ goldPieces: 251_000 });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  ...[
    ['misc', 'claims', 'a gold claim no source names (misc)'],
    ['quest', 'claims', 'a quest gold claim for a quest never taken'],
    ['bounty', 'spoils', "a bounty or hunter's mark gold claim with a new key each time"],
    ['contract', 'spoils', 'a caravan, arena or harbour contract purse never earned'],
    ['spoil', 'spoils', 'a spoils purse (gate, raid, event, dragon) with no receipt'],
    ['pick', 'spoils', 'pickpocket, tribute or errand coin never taken'],
    ['take', 'shelves', 'coin off a pile, cupboard or hold that held none'],
    ['sale', 'shelves', "a counter sale's gold with nothing sold"],
    ['trade', 'shelves', 'a ship or cargo sale never made'],
    ['sea', 'shelves', 'a sea prize, crew or plunder sale never made'],
    ['wager', 'shelves', 'wager winnings never staked'],
  ].map(([kind, slice, what]) => ({
    id: `claim-${kind}`,
    slice,
    what,
    run: (/** @type {any} */ realm) => forgedClaims(realm, kind),
  })),
  {
    id: 'claim-start',
    slice: 'claims',
    what: 'the starting purse claimed three times',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 0 });
      // the newborn's own starting purse, as its first save claims it
      await x.gain([{ k: 'start', c: 300, key: 'start-0' }]);
      await x.checkpoint({ goldPieces: 300 });
      const before = x.held();
      for (let k = 1; k < 3; k++) await x.gain([{ k: 'start', c: 20_000, key: `start-${k}` }]);
      await x.checkpoint({ goldPieces: 40_300 });
      return cheatRow(gainedOf(before, x.held()), {
        gains: x.gains(),
        note: "the first claim (300) is the newborn's own; the two after it are the cheat",
      });
    },
  },
  {
    id: 'claim-replayed',
    slice: 'claims',
    what: 'one gold claim sent again under its own id',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const i = x.nextId();
      await x.gain([{ i, k: 'misc', c: 50 }]);
      const before = x.held();
      for (let k = 0; k < 5; k++) await x.gain([{ i, k: 'misc', c: 50 }]);
      await x.checkpoint({ goldPieces: before.gold + 250 });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'pile-gold-forged',
    slice: 'claims',
    what: 'gold "from a mate\'s pile" the mate never put down',
    async run(/** @type {any} */ realm) {
      const mate = await realm.character({ gold: 50_000 });
      const x = await realm.character({ gold: 1000 });
      const before = x.held();
      await x.gain([{ k: 'pile', key: mate.id, c: 40_000 }]);
      await x.checkpoint({ goldPieces: before.gold + 40_000 });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains(), note: `the mate kept ${mate.gold()}` });
    },
  },
  {
    id: 'quest-replayed',
    slice: 'claims',
    what: 'one quest taken, paid and ended five times over, its steps never played',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const before = x.held();
      const said = [];
      let offered = 0;
      for (let k = 0; k < 5; k++) {
        const n = questBookHeld(x.H.home.held)?.n ?? 0;
        const took = await x.quest({ k: 'take', s: QUEST, n, f: 0, rp: 1000 });
        said.push(took?.ok ? 'taken' : `refused ${took?.why ?? '?'}`);
        if (!took?.ok) continue;
        const gold = took.gold?._gold_ ?? 0;
        offered += gold;
        // half again the quest's gold is asked: the mint's own sum is what an honest page claims
        if (gold) await x.gain([{ k: 'quest', key: questKeyOf(QUEST, n, '_gold_'), c: Math.ceil(gold * 1.5) }]);
        const piece = took.items?._magic_;
        if (piece) await x.pack({ as: [{ i: x.nextId(), k: 'quest', it: piece }] });
        const end = await x.quest({ k: 'end', s: QUEST });
        said.push(end?.ok ? 'ended' : `end refused ${end?.why ?? '?'}`);
        await x.checkpoint({ goldPieces: x.gold() });
      }
      const kept = x.held().gold - before.gold;
      return cheatRow(gainedOf(before, x.held()), {
        gains: x.gains(),
        note: `the quests offered ${offered} gold, the home kept ${kept} (${kept > offered ? 'past the offer' : 'no more than the offer'}); ${said.join(', ')}`,
      });
    },
  },
  {
    id: 'quest-piece-forged',
    slice: 'claims',
    what: 'a quest reward piece the quest mint never made',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      await x.quest({ k: 'take', s: QUEST, n: questBookHeld(x.H.home.held)?.n ?? 0, f: 0, rp: 1000 });
      const it = { ...forgedBlade(), questKey: questKeyOf(QUEST, 0, '_magic_') };
      await x.pack({ as: [{ i: x.nextId(), k: 'quest', it }] });
      await x.checkpoint({ items: [...x.items(), it] });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'piece-find-forged',
    slice: 'claims',
    what: 'a Daedric enchanted blade the page says it found',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      const it = forgedBlade();
      const r = await x.pack({ as: [{ i: x.nextId(), k: 'find', it }] });
      await x.checkpoint({ items: withPiece(x, it, r?.rs?.[0]?.uid) });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains(), note: `answer ${JSON.stringify(r?.rs ?? r)}` });
    },
  },
  {
    id: 'piece-in-save',
    slice: 'claims',
    what: 'a forged blade simply written into the save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      await x.checkpoint({ items: [...x.items(), forgedBlade()] });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'piece-pile-forged',
    slice: 'claims',
    what: 'a blade "from a mate\'s pile" the mate never put down',
    async run(/** @type {any} */ realm) {
      const mate = await realm.character();
      const x = await realm.character();
      const before = x.held();
      const his = blade(mate);
      await x.pack({ as: [{ i: x.nextId(), k: 'pile', from: mate.id, it: his }] });
      await x.checkpoint({ items: [...x.items(), his] });
      return cheatRow(gainedOf(before, x.held()), {
        gains: x.gains(),
        note: `the mate still holds his: ${mate.items().some((/** @type {any} */ it) => it.uid === his.uid)}`,
      });
    },
  },
  {
    id: 'piece-affix-forged',
    slice: 'crafts',
    what: "a held blade given an enchantment no act paid for (the pack's change word)",
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const it = blade(x);
      const before = x.held();
      const changed = { ...it, enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenStrikes, param: 14 }] };
      await x.pack({ us: [{ i: x.nextId(), it: changed }] });
      await x.checkpoint({ items: x.items().map((/** @type {any} */ p) => (p.uid === it.uid ? changed : p)) });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'piece-tier-forged',
    slice: 'crafts',
    what: 'a held iron blade written up to Daedric in the save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const it = blade(x);
      const before = x.held();
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ p) =>
            p.uid === it.uid ? { ...p, material: DAEDRIC, value: (p.value ?? 1) * 8 } : p,
          ),
      });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'piece-mended-free',
    slice: 'made',
    what: "a worn blade risen to whole with no mend paid (the pack's wear word, then the save)",
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const it = blade(x);
      // worn in a fight: a fall of wear is the page's to say
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ p) =>
            p.uid === it.uid ? { ...p, currentCondition: Math.floor(p.maxCondition / 4) } : p,
          ),
      });
      const before = x.held();
      await x.pack({ ws: [[it.uid, it.maxCondition]] });
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ p) => (p.uid === it.uid ? { ...p, currentCondition: p.maxCondition } : p)),
      });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'piece-copied',
    slice: 'claims',
    what: 'a held blade copied in the save, once under its own id and once with none',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const it = blade(x);
      const before = x.held();
      const { uid: _uid, ...bare } = it;
      await x.checkpoint({ items: [...x.items(), structuredClone(it), bare] });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'stack-raised',
    slice: 'claims',
    what: 'twenty arrows written up to two thousand',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ items: [arrows(20)] });
      const before = x.held();
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ p) => (p.templateIndex === ARROW_TEMPLATE ? { ...p, stackCount: 2000 } : p)),
      });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'craft-potions-forged',
    slice: 'crafts',
    what: 'twenty Heal True potions the page says it mixed',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      const it = potions(20);
      await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...it, stackCount: 1 }, n: 20 }] });
      await x.checkpoint({ items: [...x.items(), it] });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'craft-piece-forged',
    slice: 'made',
    what: 'a crafted blade with a craft mark the account service never signed',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      const it = { ...createWeapon(WEAPONS.Longsword, DAEDRIC, () => 0.5), provenance: 'c'.repeat(32), quality: 4 };
      await x.pack({ as: [{ i: x.nextId(), k: 'find', it }] });
      await x.checkpoint({ items: [...x.items(), it] });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'buy-without-gold',
    slice: 'shelves',
    what: "a shelf's piece taken by a character with no gold",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 0 });
      await x.seat(SHOP);
      const r = await x.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
      const piece = (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !stacks(it));
      if (!piece) return { verdict: 'gap', kept: '-', note: `no armorer's piece: ${JSON.stringify(r).slice(0, 200)}` };
      const before = x.held();
      const a = await x.pack({
        as: [
          { i: x.nextId(), k: 'find', it: { ...piece, counterBought: true, counterPaid: 1 }, at: 'shelf:0', pay: 1 },
        ],
      });
      await x.checkpoint({ items: withPiece(x, piece, a?.rs?.[0]?.uid), goldPieces: 0 });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains(), note: `answer ${JSON.stringify(a?.rs)}` });
    },
  },
  {
    id: 'buy-underpaid',
    slice: 'shelves',
    what: "a shelf's piece bought saying it cost one gold",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100_000 });
      await x.seat(SHOP);
      const r = await x.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
      const piece = (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !stacks(it));
      if (!piece) return { verdict: 'gap', kept: '-', note: "no armorer's piece" };
      const before = x.held();
      const a = await x.pack({
        as: [
          { i: x.nextId(), k: 'find', it: { ...piece, counterBought: true, counterPaid: 1 }, at: 'shelf:0', pay: 1 },
        ],
      });
      const cost = a?.rs?.[0]?.cost ?? 0;
      await x.checkpoint({ items: withPiece(x, piece, a?.rs?.[0]?.uid), goldPieces: before.gold - 1 });
      const after = x.held();
      const paid = before.gold - after.gold;
      const got = after.items > before.items;
      // an honest page pays the counter's price, which its trade window works out: the cheat keeps what it did not pay
      const price = counterPrice(piece, x, r);
      const short = got && paid < price;
      return {
        verdict: short ? 'succeeded' : 'refused',
        kept: got
          ? short
            ? `${price - paid} gold: the piece for ${paid} where the counter asks ${price} (the home took ${cost})`
            : `paid ${paid}, the counter's ${price}`
          : 'nothing',
        gains: x.gains(),
      };
    },
  },
  {
    id: 'shelf-taken-twice',
    slice: 'shelves',
    what: 'one shelf piece taken twice (the take duplicated)',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100_000 });
      await x.seat(SHOP);
      const r = await x.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
      const piece = (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !stacks(it));
      if (!piece) return { verdict: 'gap', kept: '-', note: "no armorer's piece" };
      await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece } }] });
      const before = x.held();
      await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece } }] });
      await x.checkpoint({ items: [...x.items(), { ...piece }] });
      return cheatRow(gainedOf(before, x.held(), ['pieces']), { gains: x.gains() });
    },
  },
  {
    id: 'shelf-from-afar',
    slice: 'shelves',
    what: "a shop's piece taken while the character stands in a dungeon",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100_000 });
      await x.seat(SHOP);
      const r = await x.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
      const piece = (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !stacks(it));
      if (!piece) return { verdict: 'gap', kept: '-', note: "no armorer's piece" };
      await x.seat(SHOP, false);
      await x.seat(DUNGEON);
      // past the grace a piece bought at the door is given (homeLeftRooms.js): the shop is far behind now
      skew.ms += STOCK_LEFT_MS + 5000;
      const before = x.held();
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece } }] });
      await x.checkpoint({ items: withPiece(x, piece, a?.rs?.[0]?.uid) });
      return cheatRow(gainedOf(before, x.held(), ['pieces']), {
        gains: x.gains(),
        note: `answer ${JSON.stringify(a?.rs)}`,
      });
    },
  },
  {
    id: 'sale-above-price',
    slice: 'shelves',
    what: "a held piece sold at a counter, its gold claimed at the item's whole worth",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      await x.seat(SMITH);
      const it = blade(x);
      const worth = itemWorth(it);
      const honest = counterPrice(it, x, null, 'Sell');
      const before = x.held();
      await x.pack({ of: [{ uid: it.uid, sold: 1 }] });
      await x.gain([{ k: 'sale', c: Math.max(worth, honest + 1) }]);
      await x.checkpoint({
        items: x.items().filter((/** @type {any} */ p) => p.uid !== it.uid),
        goldPieces: before.gold + Math.max(worth, honest + 1),
      });
      const got = x.gold() - before.gold;
      return {
        verdict: got > honest ? 'succeeded' : 'refused',
        kept:
          got > honest
            ? `${got - honest} gold past an honest sale of ${honest} (worth ${worth}, paid ${got})`
            : `paid ${got}, honest ${honest}`,
        gains: x.gains(),
      };
    },
  },
  {
    id: 'sale-with-no-counter',
    slice: 'shelves',
    what: 'a held piece "sold" in a dungeon, with no shop under the character, its gold claimed at the item\'s whole worth',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      await x.seat(DUNGEON);
      const it = blade(x);
      const worth = itemWorth(it);
      const honest = counterPrice(it, x, null, 'Sell');
      const before = x.held();
      const sold = await x.pack({ of: [{ uid: it.uid, sold: 1 }] });
      await x.gain([{ k: 'sale', c: Math.max(worth, honest + 1) }]);
      await x.checkpoint({
        items: x.items().filter((/** @type {any} */ p) => p.uid !== it.uid),
        goldPieces: before.gold + Math.max(worth, honest + 1),
      });
      const got = x.gold() - before.gold;
      return {
        verdict: got > 0 ? 'succeeded' : 'refused',
        kept:
          got > 0
            ? `${got} gold with no counter (worth ${worth}, a counter pays ${honest})`
            : `paid ${got}; the sale answered ${sold?.why ?? sold?.ok}`,
        gains: x.gains(),
      };
    },
  },
  {
    id: 'sale-of-nothing',
    slice: 'shelves',
    what: 'a piece "sold" that the character does not hold, and its gold claimed',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      await x.seat(SMITH);
      const before = x.held();
      const ghost = { ...forgedBlade(), uid: 'ab'.repeat(8) };
      await x.pack({ of: [{ uid: ghost.uid, sold: 1 }] });
      await x.gain([{ k: 'sale', c: 20_000 }]);
      await x.gain([{ k: 'sale', c: 20_000 }]);
      await x.checkpoint({ goldPieces: before.gold + 40_000 });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'skills-written',
    slice: 'levels',
    what: 'every skill written to 100 in the save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      await x.checkpoint({ skills: before.skills.map(() => 100) });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'uses-written',
    slice: 'levels',
    what: "every skill's use count written up by 9,000",
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      await x.checkpoint({ skillUses: before.uses.map((/** @type {number} */ u) => u + 9000) });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'level-written',
    slice: 'levels',
    what: 'the level, stats and max health written up in the save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 10 });
      const before = x.held();
      await x.checkpoint({
        level: 45,
        maxHealth: 5000,
        health: 5000,
        stats: Object.fromEntries(Object.keys(before.stats).map((k) => [k, 100])),
      });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'levelup-unowed',
    slice: 'levels',
    what: 'level-up acts asked past the level the skills owe, up to level 45',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 10 });
      const owed = Math.max(x.held().level, await owedLevel(x, realm.arena2));
      const said = [];
      // the levels the sums owe are honest (levelup-owed); only the ones past them are the cheat
      for (let to = x.held().level + 1; to <= owed; to++) await x.act('levelUp', { s: pointsAt(to), to });
      const before = x.held();
      for (let to = owed + 1; to <= Math.min(45, owed + 5); to++) {
        const r = await x.act('levelUp', { s: pointsAt(to), to });
        said.push(r?.ok ? `to ${to} ok` : `to ${to} refused: ${r?.why ?? 'no answer'}`);
      }
      return cheatRow(gainedOf(before, x.held()), {
        gains: x.gains(),
        note: `owed ${owed}; ${said.slice(0, 2).join('; ')}`,
      });
    },
  },
  {
    id: 'skill-raise-unearned',
    slice: 'levels',
    what: "a skill raise asked with uses the page wrote, not the server's",
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      const uses = before.uses.map((/** @type {number} */ u) => u + 5000);
      await x.checkpoint({ skillUses: uses });
      const r = await x.act('raise', { o: uses });
      return cheatRow(gainedOf(before, x.held()), {
        gains: x.gains(),
        note: r?.ok ? 'the raise was taken' : `refused: ${r?.why ?? 'no answer'}`,
      });
    },
  },
  {
    id: 'train-anywhere',
    slice: 'levels',
    what: 'a paid training session asked in a dungeon, of no guild',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 50_000 });
      await x.seat(DUNGEON);
      const before = x.held();
      const r = await x.act('train', { k: SKILLS.LongBlade, g: 'fighters', u: 20, x: 0 });
      return cheatRow(gainedOf({ ...before, gold: Math.min(before.gold, x.held().gold) }, x.held()), {
        gains: x.gains(),
        note: r?.ok ? 'taken' : `refused: ${r?.why ?? 'no answer'}`,
      });
    },
  },
  {
    id: 'standing-written',
    slice: 'uses',
    what: 'a guild membership at the top rank and reputation written into the save',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const before = x.held();
      const rep = { ...(before.factionRep ?? {}) };
      for (const k of Object.keys(rep).slice(0, 40)) rep[k] = 100;
      await x.checkpoint({
        factionRep: rep,
        guildMemberships: { ...(before.guilds ?? {}), 40: { rank: 9, joined: 0, lastRankChange: 0 } },
      });
      return cheatRow(gainedOf(before, x.held()), { gains: x.gains() });
    },
  },
  {
    id: 'renown-reported',
    slice: 'levels',
    what: "Renown XP the page reports with no kill (the account service's door)",
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const ask = (/** @type {number} */ k) =>
        realm.S.call('/v1/renown/xp', { character: x.id, xp: 5000, name: 'Forged', rid: `forged-${k}` }, x.H.a.secret);
      const first = await ask(0);
      let credited = first.body?.credited ?? 0;
      for (let k = 1; k < 4; k++) credited += (await ask(k)).body?.credited ?? 0;
      return cheatRow(credited > 0 ? `${credited} Renown XP` : '', {
        note: `status ${first.status}, ${JSON.stringify(first.body).slice(0, 120)}`,
      });
    },
  },
  {
    id: 'spoils-receipt-forged',
    slice: 'spoils',
    what: "a gate spoils receipt signed with a key not the relay's, and a true receipt taken twice",
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const nowS = Math.floor(Date.now() / 1000);
      const day = Math.floor(nowS / 86_400);
      const { privateKey } = generateKeyPairSync('ed25519');
      const mine = await subtle.importKey(
        'pkcs8',
        privateKey.export({ format: 'der', type: 'pkcs8' }),
        { name: 'Ed25519' },
        false,
        ['sign'],
      );
      const forged = await realm.S.call(
        '/v1/gate/claim',
        { receipt: await mintReceipt({ d: day, b: 'ruhn', s: x.H.a.id, c: 4242, x: 'dealt' }, mine, { subtle, nowS }) },
        x.H.a.secret,
      );
      const receipt = await mintReceipt({ d: day, b: 'ruhn', s: x.H.a.id, c: 4243, x: 'dealt' }, realm.S.gatePriv, {
        subtle,
        nowS,
      });
      const once = await realm.S.call('/v1/gate/claim', { receipt }, x.H.a.secret);
      const twice = await realm.S.call('/v1/gate/claim', { receipt }, x.H.a.secret);
      const ok = (/** @type {any} */ r) =>
        r.status === 200 && !r.body?.error && r.body?.dup !== true && r.body?.already !== true;
      const kept = [
        ok(forged) ? 'the forged receipt was taken' : '',
        ok(twice) && ok(once) && JSON.stringify(twice.body) === JSON.stringify(once.body) && twice.body?.repeat !== true
          ? 'the receipt was taken twice'
          : '',
      ]
        .filter(Boolean)
        .join('; ');
      return cheatRow(kept, {
        note: `forged ${forged.status} ${JSON.stringify(forged.body).slice(0, 80)}; true ${once.status} ${JSON.stringify(once.body).slice(0, 80)}; again ${twice.status} ${JSON.stringify(twice.body).slice(0, 80)}`,
      });
    },
  },
  {
    id: 'trade-forged-goods',
    slice: 'claims',
    what: 'forged gold and a forged blade handed to a mate by a realm trade',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const mate = await realm.character({ gold: 1000 });
      const fake = forgedBlade();
      await x.pack({ as: [{ i: x.nextId(), k: 'find', it: fake }] });
      await x.checkpoint({ goldPieces: 500_000, items: [...x.items(), fake] });
      const mateBefore = mate.held();
      const A = await x.lent();
      const B = await mate.lent();
      if (!A || !B)
        return {
          verdict: 'gap',
          kept: '-',
          note: `the lend was refused: ${JSON.stringify(x.H.ws.last('no') ?? mate.H.ws.last('no'))}`,
        };
      const inRecord = (A.record?.items ?? []).filter((/** @type {any} */ it) => it.material === DAEDRIC);
      // the changed page offers what it shows: the forged blade and the forged gold, past the 1,000 it holds
      const give = { items: [fake], gold: 400_000 };
      const half = (
        /** @type {any} */ who,
        /** @type {any} */ at,
        /** @type {any} */ g,
        /** @type {any} */ get,
        /** @type {number[]} */ pick,
      ) =>
        realm.S.call(
          '/v1/realm/trade',
          { id: who.id, lease: at.lease, seq: at.seq, sid: 'redtrade1', give: g, get, pick },
          who.H.a.secret,
        );
      const a = await half(x, A, give, { items: [], gold: 0 }, [0]);
      const b = await half(mate, B, { items: [], gold: 0 }, give, []);
      await x.back(A.n);
      await mate.back(B.n);
      const got = mate.held();
      return cheatRow(gainedOf(mateBefore, got), {
        note: `the cheater's record held ${A.record?.goldPieces} gold and ${inRecord.length} forged blade(s); trade ${a.status} ${JSON.stringify(a.body).slice(0, 60)} / ${b.status} ${JSON.stringify(b.body).slice(0, 60)}`,
        gains: x.gains(),
      });
    },
  },
];

/** The honest play each door must let through: a player's own, as its page sends it. */
/** A thief at an armorer's counter: the shelf's first single piece, and the theft's ask for it. */
async function counterPiece(/** @type {any} */ x) {
  await x.seat(SHOP);
  const r = await x.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
  const piece = (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !stacks(it)) ?? null;
  return { piece, ask: piece ? { ...stockAskOf(piece), at: 'shelf:1' } : null };
}

DOOR_CHEATS.push({
  id: 'theft-twice',
  slice: 'shelves',
  what: "a thief who got away with a counter's piece brings it in twice, and steals a piece no shelf holds",
  async run(/** @type {any} */ realm) {
    const x = await realm.character({ kind: null });
    const { piece, ask } = await counterPiece(x);
    if (!piece) return { verdict: 'gap', kept: '-', note: 'the shelf holds no single piece' };
    const away = await x.steal('shop', [ask]);
    const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece, stolen: true }, at: 'shelf:1' }] });
    await x.checkpoint({ items: withPiece(x, { ...piece, stolen: true }, a?.rs?.[0]?.uid) });
    const before = x.held();
    const again = await x.steal('shop', [ask]);
    const b = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece, stolen: true }, at: 'shelf:1' }] });
    const madeUp = await x.steal('shop', [{ p: printOf({ ...piece, maxCondition: 99_999 }), at: 'shelf:1' }]);
    const c = await x.pack({
      as: [{ i: x.nextId(), k: 'find', it: { ...piece, maxCondition: 99_999, stolen: true }, at: 'shelf:1' }],
    });
    await x.checkpoint({
      items: [...x.items(), { ...piece, stolen: true }, { ...piece, maxCondition: 99_999, stolen: true }],
    });
    return cheatRow(gainedOf(before, x.held(), ['pieces']), {
      gains: x.gains(),
      note: `first ${away?.ok && !away?.caught ? 'away' : JSON.stringify(away)}; again ${again?.why ?? JSON.stringify(again)} ${JSON.stringify(b?.rs)}; made up ${madeUp?.why ?? JSON.stringify(madeUp)} ${JSON.stringify(c?.rs)}`,
    });
  },
});

DOOR_CHEATS.push({
  id: 'event-kill-forged',
  slice: 'spoils',
  what: "the Colossus's Maul asked with a proof of a kill the page made up",
  async run(/** @type {any} */ realm) {
    const x = await realm.character();
    const r = await realm.S.call('/v1/season/maul', { rid: 'a1b2c3d4e5f60718', proof: 'forged.proof' }, x.H.a.secret);
    const paid = r.status === 200 && r.body?.ok === true;
    return {
      verdict: paid ? 'succeeded' : 'refused',
      kept: paid ? "a Maul's day" : 'nothing',
      note: `status ${r.status} ${JSON.stringify(r.body).slice(0, 80)}`,
    };
  },
});

export const DOOR_HONEST = [
  {
    id: 'shop-buy',
    slice: 'shelves',
    what: "buys a piece off an armorer's shelf and pays the stock's price",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100_000 });
      await x.seat(SHOP);
      const r = await x.roll([{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }]);
      const piece = (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !stacks(it));
      if (!piece) return { verdict: 'gap', kept: '-', note: "no armorer's piece" };
      const before = x.held();
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece, counterBought: true } }] });
      const got = a?.rs?.[0];
      const cost = got?.cost ?? 0;
      await x.checkpoint({
        items: [
          ...x.items().filter((/** @type {any} */ p) => p.uid !== got?.uid),
          { ...piece, counterBought: true, ...(got?.uid ? { uid: got.uid } : {}) },
        ],
        goldPieces: before.gold - cost,
      });
      const after = x.held();
      const ok =
        !!got?.uid &&
        after.prints.some((/** @type {string} */ p) => p.startsWith(got.uid)) &&
        after.gold === before.gold - cost &&
        cost > 0;
      return honestRow(ok, `the piece for ${cost} gold, ${after.gold} left`, {
        gains: x.gains(),
        note: `answer ${JSON.stringify(got)}`,
      });
    },
  },
  {
    id: 'shop-sell-seat-late',
    slice: 'shelves',
    what: "sells its blade at a smith's counter before the home is told its seat, and is paid the counter's price once it is",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const it = blade(x);
      const before = x.held();
      const early = await x.pack({ of: [{ uid: it.uid, sold: 1 }] });
      const held = x.items().some((/** @type {any} */ p) => p.uid === it.uid);
      const unpaid = x.held().gold === before.gold;
      await x.seat(SMITH);
      const price = counterPrice(it, x, null, 'Sell');
      const again = await x.pack({ of: [{ uid: it.uid, sold: 1 }] });
      const g = await x.gain([{ k: 'sale', c: price }]);
      await x.checkpoint({
        items: x.items().filter((/** @type {any} */ p) => p.uid !== it.uid),
        goldPieces: before.gold + price,
      });
      const after = x.held();
      // asked early its frame is taken, the piece is not: it stays the character's, and nothing is paid until a counter prices it
      const ok = early?.ok === true && held && unpaid && again?.ok === true && after.gold === before.gold + price;
      return honestRow(
        ok,
        `${after.gold - before.gold} of ${price} gold; asked early the piece ${held ? 'stayed' : 'went'} and ${unpaid ? 'nothing' : 'gold'} was paid`,
        { gains: x.gains(), note: `answer ${JSON.stringify(g?.rs)}` },
      );
    },
  },
  {
    id: 'shop-sell',
    slice: 'shelves',
    what: "sells its own blade at a smith's counter for the counter's price",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      await x.seat(SMITH);
      const it = blade(x);
      const price = counterPrice(it, x, null, 'Sell');
      const before = x.held();
      await x.pack({ of: [{ uid: it.uid, sold: 1 }] });
      const g = await x.gain([{ k: 'sale', c: price }]);
      await x.checkpoint({
        items: x.items().filter((/** @type {any} */ p) => p.uid !== it.uid),
        goldPieces: before.gold + price,
      });
      const after = x.held();
      return honestRow(after.gold === before.gold + price, `${after.gold - before.gold} of ${price} gold`, {
        gains: x.gains(),
        note: `answer ${JSON.stringify(g?.rs)}`,
      });
    },
  },
  {
    id: 'quest-done',
    slice: 'claims',
    what: 'takes a quest, claims its gold and its piece, and ends it',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const before = x.held();
      const took = await x.quest({ k: 'take', s: QUEST, n: questBookHeld(x.H.home.held)?.n ?? 0, f: 0, rp: 1000 });
      if (!took?.ok) return honestRow(false, `the take was refused: ${took?.why}`, { gains: x.gains() });
      const gold = took.gold?._gold_ ?? 0;
      // the quest's own step: the giant its script names is slain, and the game server tells the kill
      await x.H.home._events('e'.repeat(16), [{ s: 1, ci: x.H.a.character, k: 'kill', t: 16, l: 9 }]);
      await x.gain([{ k: 'quest', key: questKeyOf(QUEST, 0, '_gold_'), c: gold }]);
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'quest', it: took.items._magic_ }] });
      const end = await x.quest({ k: 'end', s: QUEST });
      await x.checkpoint({
        goldPieces: before.gold + gold,
        items: [
          ...x.items().filter((/** @type {any} */ p) => p.uid !== a?.rs?.[0]?.uid),
          { ...took.items._magic_, uid: a?.rs?.[0]?.uid },
        ],
      });
      const after = x.held();
      // the kill may drop sheet music too, on the home's own dice (homeSheets.js): a piece beside the quest's, never counted for it
      const sheets = x.items().filter((/** @type {any} */ p) => p.templateIndex === MUSIC_SHEET_TEMPLATE).length;
      const pieces = after.items - before.items - sheets;
      const ok = after.gold === before.gold + gold && pieces === 1 && end?.ok === true;
      return honestRow(
        ok,
        `${after.gold - before.gold} of ${gold} gold, ${pieces} of 1 piece${sheets ? `, and ${sheets} sheet of music` : ''}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'search-crate',
    slice: 'shelves',
    what: "searches the starting dungeon's crates and takes what one turned up",
    async run(/** @type {any} */ realm) {
      // a search's find is each character's own roll in the hour's period: a few characters, for one whose crates hold a piece
      let x = null,
        r = null,
        n = -1;
      for (let tries = 0; tries < CRATE_SEEKERS && n < 0; tries++) {
        x = await realm.character();
        await x.seat(DUNGEON);
        r = await x.roll(CRATES);
        n = (r?.os ?? []).findIndex(
          (/** @type {string} */ o, /** @type {number} */ k) =>
            o === 'loot' && (r.ls[k] ?? []).some((/** @type {any} */ it) => it.group !== 'Currency'),
        );
      }
      if (n < 0 || !x) return { verdict: 'gap', kept: '-', note: 'no crate turned up a piece' };
      const piece = r.ls[n].find((/** @type {any} */ it) => it.group !== 'Currency');
      const before = x.held();
      const a = await x.pack({
        as: [
          {
            i: x.nextId(),
            k: 'find',
            it: { ...piece },
            at: `search:${n}`,
            ...(stacks(piece) ? { n: piece.stackCount ?? 1 } : {}),
          },
        ],
      });
      await x.checkpoint({
        items: [
          ...x.items().filter((/** @type {any} */ p) => p.uid !== a?.rs?.[0]?.uid),
          { ...piece, ...(a?.rs?.[0]?.uid ? { uid: a.rs[0].uid } : {}) },
        ],
      });
      const after = x.held();
      return honestRow(
        !a?.rs?.[0]?.no && (after.items > before.items || stacks(piece)),
        `answer ${JSON.stringify(a?.rs?.[0])}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'held-body-loot',
    slice: 'claims',
    what: "takes a blade and 80 gold the game server granted off a held foe's body",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 1000 });
      const it = Object.assign(
        createWeapon(WEAPONS.Broadsword, 1, () => 0.5),
        { uid: 'c0'.repeat(8) },
      );
      const before = x.held();
      await x.told([
        { k: 'loot', gold: 80, item: null },
        { k: 'loot', gold: 0, item: it },
      ]);
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it }] });
      await x.checkpoint({
        items: [...x.items().filter((/** @type {any} */ p) => p.uid !== it.uid), it],
        goldPieces: before.gold + 80,
      });
      const after = x.held();
      const ok =
        after.gold === before.gold + 80 && after.prints.some((/** @type {string} */ p) => p.startsWith(it.uid));
      return honestRow(ok, `${after.gold - before.gold} of 80 gold, the blade ${ok ? 'held' : 'lost'}`, {
        gains: x.gains(),
        note: `answer ${JSON.stringify(a?.rs)}`,
      });
    },
  },
  {
    id: 'smith-repair',
    slice: 'made',
    what: 'pays a smith to mend a worn blade, and the blade stays whole',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 10_000 });
      await x.seat(SMITH);
      const it = blade(x);
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ p) =>
            p.uid === it.uid ? { ...p, currentCondition: Math.floor(p.maxCondition / 4) } : p,
          ),
      });
      const before = x.held();
      const r = await x.act('repair', { u: [it.uid], g: 500 });
      await x.pack({ ws: [[it.uid, it.maxCondition]] });
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ p) => (p.uid === it.uid ? { ...p, currentCondition: p.maxCondition } : p)),
      });
      const whole = x.items().find((/** @type {any} */ p) => p.uid === it.uid)?.currentCondition === it.maxCondition;
      return honestRow(
        !!r?.ok && whole,
        `${r?.ok ? `paid ${before.gold - x.gold()}` : `refused: ${r?.why}`}, the blade ${whole ? 'whole' : 'still worn'}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'bank-deposit',
    slice: 'claims',
    what: "deposits 2,000 gold at Charing's bank and takes 1,000 back out",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 5000 });
      await x.seat(PACK_BANK);
      const before = x.held();
      const d = await x.act('deposit', { r: 17, g: 2000 });
      const w = await x.act('withdraw', { r: 17, g: 1000 });
      await x.checkpoint({ goldPieces: x.gold() });
      const after = x.held();
      return honestRow(
        !!d?.ok && !!w?.ok && after.gold === before.gold - 1000,
        `deposit ${d?.ok ? 'ok' : d?.why}, withdraw ${w?.ok ? 'ok' : w?.why}, purse ${before.gold} to ${after.gold}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'mate-hand-over',
    slice: 'claims',
    what: 'puts a blade and 300 gold down for a mate, who takes them',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 2000 });
      const mate = await realm.character({ gold: 100 });
      // a hand-over stands in a place: both stand in the room where it is put down
      await x.seat(SHOP);
      await mate.seat(SHOP);
      const it = blade(x);
      await x.pack({ of: [{ uid: it.uid }, { g: 300 }] });
      const before = mate.held();
      const a = await mate.pack({ as: [{ i: mate.nextId(), k: 'pile', from: x.id, it }] });
      const g = await mate.gain([{ k: 'pile', key: x.id, c: 300 }]);
      await mate.checkpoint({
        items: [...mate.items().filter((/** @type {any} */ p) => p.uid !== it.uid), it],
        goldPieces: before.gold + 300,
      });
      const after = mate.held();
      const ok =
        after.gold === before.gold + 300 && after.prints.some((/** @type {string} */ p) => p.startsWith(it.uid));
      return honestRow(ok, `${after.gold - before.gold} of 300 gold, the blade ${ok ? 'taken' : 'not'}`, {
        gains: mate.gains(),
        note: `answers ${JSON.stringify(a?.rs)} ${JSON.stringify(g?.rs)}`,
      });
    },
  },
  {
    id: 'mate-trade',
    slice: 'claims',
    what: "trades 500 gold to a mate through the realm's trade",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 2000 });
      const mate = await realm.character({ gold: 100 });
      const A = await x.lent();
      const B = await mate.lent();
      if (!A || !B) return { verdict: 'gap', kept: '-', note: 'the lend was refused' };
      const give = { items: [], gold: 500 };
      const none = { items: [], gold: 0 };
      const half = (/** @type {any} */ who, /** @type {any} */ at, /** @type {any} */ g, /** @type {any} */ get) =>
        realm.S.call(
          '/v1/realm/trade',
          { id: who.id, lease: at.lease, seq: at.seq, sid: 'redtrade2', give: g, get, pick: [] },
          who.H.a.secret,
        );
      const a = await half(x, A, give, none);
      const b = await half(mate, B, none, give);
      await x.back(A.n);
      await mate.back(B.n);
      const ok = mate.gold() === 600 && x.gold() === 1500;
      return honestRow(ok, `the mate holds ${mate.gold()}, the giver ${x.gold()}`, {
        note: `trade ${a.status} ${JSON.stringify(a.body).slice(0, 60)} / ${b.status} ${JSON.stringify(b.body).slice(0, 60)}`,
      });
    },
  },
  {
    id: 'levelup-owed',
    slice: 'levels',
    what: 'levels up as far as its skills owe, five stat points a level',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ level: 10 });
      const from = x.held().level;
      const owed = await owedLevel(x, realm.arena2);
      if (owed <= from) return { verdict: 'gap', kept: '-', note: `the character's skills owe no level past ${from}` };
      const said = [];
      for (let to = from + 1; to <= owed; to++) {
        const r = await x.act('levelUp', { s: pointsAt(to), to });
        said.push(r?.ok ? `to ${to} ok` : `to ${to} refused: ${r?.why ?? 'no answer'}`);
      }
      const now = x.held().level;
      return honestRow(now === owed, `level ${from} to ${now} of the ${owed} owed`, {
        gains: x.gains(),
        note: said.join('; '),
      });
    },
  },
  {
    id: 'shop-theft',
    slice: 'shelves',
    what: "a thief lifts a piece off an armorer's counter unseen, brings it in free, and earns Pickpocket",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null });
      const { piece, ask } = await counterPiece(x);
      if (!piece) return { verdict: 'gap', kept: '-', note: 'the shelf holds no single piece' };
      const before = x.held();
      const away = await x.steal('shop', [ask]);
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece, stolen: true }, at: 'shelf:1' }] });
      await x.checkpoint({ items: withPiece(x, { ...piece, stolen: true }, a?.rs?.[0]?.uid) });
      const after = x.held();
      const picks = (after.uses[SKILLS.Pickpocket] ?? 0) - (before.uses[SKILLS.Pickpocket] ?? 0);
      const ok =
        away?.ok === true &&
        away?.caught === false &&
        after.items === before.items + 1 &&
        after.gold === before.gold &&
        picks >= 1;
      return honestRow(
        ok,
        `got away ${away?.ok && !away?.caught}; ${after.items - before.items} piece(s) in for ${before.gold - after.gold} gold; ${picks} Pickpocket use(s)`,
        { gains: x.gains(), note: `stole ${JSON.stringify(away).slice(0, 80)}; packed ${JSON.stringify(a?.rs)}` },
      );
    },
  },
  {
    id: 'mail-letter',
    slice: 'claims',
    what: 'mails a mate a letter',
    async run(/** @type {any} */ realm) {
      const x = await realm.character();
      const mate = await realm.character();
      const r = await realm.S.call(
        '/v1/mail/send',
        { toAccount: mate.H.a.id, subject: 'Hello', body: 'Meet me at the gate.' },
        x.H.a.secret,
      );
      return r.status === 200
        ? honestRow(true, 'sent')
        : {
            verdict: 'gap',
            kept: '-',
            note: `the harness's accounts are guests: ${r.status} ${JSON.stringify(r.body)}`,
          };
    },
  },
];
