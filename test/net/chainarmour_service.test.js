// Mail and Brigandine as the account service makes them: the two leathers at the loom, a piece of each kind at its metal,
// its goods spent and the record it signs minted by the game, a Master's work, the Essence a piece comes apart to, and the
// switch `chainArmour` at on, at dev and off. Driven through the real Worker over node:sqlite (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { T0 } from '../accountDb.mjs';
import { drawing, freshRid, standJeweler } from '../jewelStand.mjs';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { itemLongName } from '../../src/systems/item/itemInfo.js';
import { mintPiece } from '../../src/systems/smithItems.js';
import { installRoleplayRealismItems } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { essenceOf, piecePoints } from '../../src/net/alchemyLaw.js';
import { MASTER_CATALYSTS } from '../../src/net/masterLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { DRAGONSCALE_LEATHER, HARDENED_LEATHER, REINFORCED_LEATHER, xpForRank } from '../../src/net/professionLaw.js';
import { madeOfClaims, verifyProductRecord } from '../../src/net/productRecord.js';
import { MASTERWORK, recipeById, RECIPES, isChainArmour } from '../../src/net/recipeLaw.js';

installRoleplayRealismItems({ fetchBytes: async () => new Uint8Array(0) });

let clockS = T0;
const realNow = Date.now;
Date.now = () => clockS * 1000;
test.after(() => {
  Date.now = realNow;
});
test.beforeEach(() => {
  clockS = T0;
});

const CLOSED = { error: 'prof-chain-closed' };
/** The quality dice at the middle: Standard at an even margin. */
const MIDDLE = 0x80808080;

/** A service and a crafter at `rank` in Smithing and Outfitting, with the switch at `state`. */
async function standCrafter({ state = 'on', rank = 95, ...env } = {}) {
  const service = await standJeweler({ now: () => clockS, ...env });
  service.setPart('chainArmour', state);
  const mac = await service.seated('Mac');
  for (const profession of ['smithing', 'outfitting']) service.setXp(mac, xpForRank(rank), { profession });
  const work = (recipe, count = 1) =>
    service.call('/v1/prof/smelt', { character: mac.character, recipe, count, rid: freshRid() }, mac.secret);
  return { service, mac, work };
}

/** The piece a craft's answer mints, its record verified. */
async function mintedOf(service, body) {
  const [{ provenance, record }] = body.pieces;
  const { ok, claims } = await verifyProductRecord(record, service.identityPublic, {
    subtle: globalThis.crypto.subtle,
  });
  assert.equal(ok, true);
  return { claims, provenance, piece: mintPiece({ ...madeOfClaims(claims), marked: false }, provenance) };
}

test('the loom sews Hardened Leather with Spider Silk as Reinforced, and faces three of those with one scale as Dragonscale: no experience for either', async () => {
  const { service, mac, work } = await standCrafter();
  service.give(mac, HARDENED_LEATHER.key, 'own', 6);
  service.give(mac, 'hide:spider', 'own', 3);
  service.give(mac, 'hide:dragonling', 'own', 1);
  const outfitting = service.xpOf(mac, 'outfitting');
  const reinforced = await work('sew:reinforced', 3);
  assert.equal(reinforced.status, 200, JSON.stringify(reinforced.body));
  assert.deepEqual(service.stores(mac, REINFORCED_LEATHER.key), [['own', 3]]);
  assert.deepEqual([service.stores(mac, HARDENED_LEATHER.key), service.stores(mac, 'hide:spider')], [[], []]);
  const dragonscale = await work('sew:dragonscale');
  assert.equal(dragonscale.status, 200, JSON.stringify(dragonscale.body));
  assert.deepEqual(service.stores(mac, DRAGONSCALE_LEATHER.key), [['own', 3]], 'three for one scale');
  assert.deepEqual([service.stores(mac, REINFORCED_LEATHER.key), service.stores(mac, 'hide:dragonling')], [[], []]);
  assert.equal(service.xpOf(mac, 'outfitting'), outfitting);
  assert.equal((await work('sew:dragonscale')).body.error, 'stores-short');
});

test('a piece of mail at the anvil and of Brigandine at the loom: the metal and the leather spent, the craft paid on its own track, and the piece its record mints is lawful and says what it is made as', async () => {
  for (const [recipe, profession, name] of [
    ['mail-coif:moonstone', 'smithing', 'Mail Coif'],
    ['mail-gloves:daedric', 'smithing', 'Mail Gloves'],
    ['brigandine-jerkin:daedric', 'outfitting', 'Brigandine Jerkin'],
    ['brigandine-boots:iron', 'outfitting', 'Brigandine Boots'],
  ]) {
    const { service, mac } = await standCrafter();
    service.stock(mac, recipe);
    const before = service.xpOf(mac, profession);
    const made = await drawing([MIDDLE], () => service.craft(mac, recipe));
    assert.equal(made.status, 200, `${recipe} ${JSON.stringify(made.body)}`);
    for (const { key } of recipeById(recipe).inputs)
      assert.deepEqual(service.stores(mac, key), [], `${recipe}: ${key}`);
    assert.ok(service.xpOf(mac, profession) > before, recipe);
    const { piece } = await mintedOf(service, made.body);
    assert.ok(itemLongName(piece).includes(name), itemLongName(piece));
    assert.deepEqual(itemFindings(piece), [], recipe);
  }
});

test("a rank that does not work the metal is refused, for Brigandine on its own craft's track", async () => {
  const { service, mac } = await standCrafter();
  service.setXp(mac, xpForRank(20), { profession: 'outfitting' });
  service.stock(mac, 'brigandine-jerkin:daedric');
  assert.equal((await service.craft(mac, 'brigandine-jerkin:daedric')).body.error, 'prof-rank');
  service.stock(mac, 'mail-hauberk:daedric');
  assert.equal((await service.craft(mac, 'mail-hauberk:daedric')).status, 200, "the smith's rank stands");
});

test('the switch: at off nothing of mail, Brigandine or their leathers is made and nothing is spent, plate and leather still are; at dev a developer alone makes them', async () => {
  for (const [state, env, open] of [
    ['off', {}, false],
    ['off', { DEVELOPER_HANDLES: 'mac' }, false],
    ['dev', {}, false],
    ['dev', { DEVELOPER_HANDLES: 'mac' }, true],
  ]) {
    const { service, mac, work } = await standCrafter({ state, ...env });
    service.give(mac, HARDENED_LEATHER.key, 'own', 2);
    service.give(mac, 'hide:spider', 'own', 1);
    const leather = await work('sew:reinforced');
    assert.deepEqual([leather.status, open ? null : leather.body], [open ? 200 : 403, open ? null : CLOSED], state);
    for (const recipe of ['mail-hauberk:steel', 'brigandine-jerkin:steel']) {
      service.stock(mac, recipe);
      const made = await service.craft(mac, recipe);
      assert.deepEqual([made.status, open ? null : made.body], [open ? 200 : 403, open ? null : CLOSED], recipe);
      if (!open)
        for (const { key, n } of recipeById(recipe).inputs) assert.ok(service.stores(mac, key)[0][1] >= n, key);
    }
    for (const recipe of ['cuirass:steel', 'leather-cuirass:cured']) {
      service.stock(mac, recipe);
      assert.equal((await service.craft(mac, recipe)).status, 200, recipe);
    }
    const tables = await service.call('/v1/prof/tables', { character: mac.character }, mac.secret);
    assert.equal(tables.body.gems.chain, open, 'the page is told');
  }
});

test("a Master's mail: refused while the switch is off, and made with its mark before the word it is made as", async () => {
  clockS = utcDay(T0) * 86_400 + 12 * 3600;
  const recipe = 'mail-hauberk:daedric';
  const gems = ['gem:perfect-ruby', 'gem:perfect-malachite', 'gem:perfect-emerald'];
  const lines = ['resist:fire', 'stat:endurance', 'resist:poison'];
  const asked = async (state) => {
    const { service, mac } = await standCrafter({ state, rank: 100 });
    service.stock(mac, recipe);
    for (const key of gems) service.give(mac, key, 'own', 1);
    for (const { key, n } of MASTER_CATALYSTS) service.give(mac, key, 'own', n);
    const body = { character: mac.character, rid: freshRid(), recipe, gems, lines, name: 'Mac' };
    return { service, mac, made: await service.call('/v1/prof/master', body, mac.secret) };
  };
  const shut = await asked('off');
  assert.deepEqual([shut.made.status, shut.made.body], [403, CLOSED]);
  assert.deepEqual(shut.service.stores(shut.mac, gems[0]), [['own', 1]], 'nothing spent');
  const { service, made } = await asked('on');
  assert.equal(made.status, 200, JSON.stringify(made.body));
  const { piece } = await mintedOf(service, made.body);
  assert.deepEqual([piece.quality, piece.name], [MASTERWORK, 'Mail Hauberk']);
  assert.match(itemLongName(piece), /^Mac's .*Mail Hauberk/);
});

test("every piece of the two sets comes apart to the Essence of its form's points, as DFU's plate does", () => {
  const steel = RECIPES.filter((recipe) => isChainArmour(recipe) && recipe.id.endsWith(':steel'));
  assert.equal(steel.length, 14);
  for (const recipe of steel) assert.ok(piecePoints(recipe) > 0, recipe.id);
  const essence = (kind) =>
    steel.filter((recipe) => recipe.kind === kind).reduce((sum, recipe) => sum + essenceOf(piecePoints(recipe)), 0);
  assert.deepEqual([essence('mail'), essence('brigandine')], [15, 14]);
});
