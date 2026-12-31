// CRAFT-WRITS (2026-10-22) - THE LAW OF THE GUILDS' ASKS OF A CRAFTER (src/net/craftWritLaw.js): what a writ may ask and
// who asks it, the day's three drawn within a character's ranks, the pay its goods' cost earns, the goods a pack gives
// (the mixed bottles with the writ's effect, fewer effects first; a crafted piece by its provenance) and the card's words.
// bible/06-Systems/Professions-Arc.md section 49.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  CRAFT_WRITS_PER_DAY, CRAFT_WRIT_SLOTS, CRAFT_PAY_PCT, CRAFT_PAY_FLOOR, CRAFT_WRIT_PAY_MAX, NOVICE_YIELD, CRAFT_KINDS, CRAFT_GUILDS, WRIT_EFFECTS, WRIT_KITS,
  craftProductOf, craftWritBaseQty, craftWorth, craftWritXp, craftWritRenown, craftWritOf, craftWritId, CRAFT_WRIT_ID_RE, craftWritChoices, craftWritsFor,
  pieceAnswers, writEffectOf, craftGoodsPick, craftGoodsHeld, takeCraftGoods, craftCountText, craftGuildName, craftNeedText, craftMadeText, craftPayText,
  craftHeldText, craftShortText, craftFilledText, CRAFT_WRIT_QTY_MAX, CRAFT_WRIT_SEED_RE,
} from '../../src/net/craftWritLaw.js';
import { MIX_EFFECTS, MIX_INGREDIENTS } from '../../src/net/mixTables.js';
import { mixKeysOf, mixPotion, mixToolsOf, mixDoublePct } from '../../src/net/mixLaw.js';
import { COUNTER_ONLY, FOUND_KEYS } from '../../src/net/professionLaw.js';
import { MARKS_FAUCETS, MARKS_KINDS } from '../../src/net/marksLaw.js';
import { renownRate } from '../../src/net/renown.js';
import { writXp } from '../../src/net/professionLaw.js';
import { DIVINES, GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { GROUP_TEMPLATE_INDICES } from '../../src/systems/item/itemTemplatesData.js';

const BOTTLE = GROUP_TEMPLATE_INDICES.UselessItems1[1];
const STATION = mixToolsOf([], true);
/** A mixed potion's record from the first two keyed ingredients that share exactly `effects`, by the strongest mixer. */
const recordOf = (...effects) => {
  const keyed = MIX_INGREDIENTS.filter((i) => mixKeysOf(i.template).length > 0);
  for (const a of keyed)
    for (const b of keyed) {
      const shared = a.effects.filter((e) => b.effects.includes(e));
      if (a.template >= b.template || shared.length !== effects.length || !effects.every((e) => shared.includes(e))) continue;
      const p = mixPotion({ templates: [a.template, b.template], tools: STATION, rank: 100, intelligence: 100, luck: 100 });
      if (!('error' in p)) return p.record;
    }
  throw new Error(`no pair shares ${effects}`);
};

test('CRAFT-WRITS law: the numbers - three a day an account (the faucet\'s own cap), three drawn an account a day, half again its gathered goods\' cost, 20 a tier at least, 200 at most; a Novice\'s try one potion (no Brewer below 50), a dish one, a kit one; Alchemy makes potions, Provisioning dishes, Smithing kits, Jewelcrafting accessories; a `craft-writ` line a mint (mutants: the share; the floor; the cap; the yield - the day\'s counts held by this deepEqual alone, AUDIT CRAFT-WRITS T5)', () => {
  assert.deepEqual([CRAFT_WRITS_PER_DAY, MARKS_FAUCETS.craftWrit, CRAFT_WRIT_SLOTS, CRAFT_PAY_PCT, CRAFT_PAY_FLOOR, CRAFT_WRIT_PAY_MAX], [3, { perDay: 3 }, 3, 150, 20, 200]);
  assert.deepEqual({ ...NOVICE_YIELD }, { potion: 1, dish: 1, kit: 1, jewel: 1 });
  assert.equal(mixDoublePct(null, false), 0, 'a Novice\'s try comes out once: no Brewer\'s second potion');
  assert.deepEqual({ ...CRAFT_KINDS }, { potion: 'alchemy', dish: 'provisioning', kit: 'smithing', jewel: 'jewelcrafting' });
  assert.equal(MARKS_KINDS['craft-writ'], 'mint');
  assert.equal(craftWritXp(156), writXp(156), 'twice the pay, the Court writ\'s own law');
  assert.equal(craftWritRenown(156), renownRate(312));
});

test('CRAFT-WRITS law: the potions a writ asks - by effect, each helpful potion effect two gathered ingredients share (a key no counter sells), at the cheaper pair\'s cost and the higher of its tiers; never a harmful one, one no potion carries, or a retired brew\'s recipe; every kit of a metal something yields - never the Daedric, AUDIT CRAFT-WRITS E4 (mutants: the harmful let in; the counter\'s goods counted as gathered; one ingredient enough; the unyielded let in)', () => {
  const helpful = MIX_EFFECTS.filter((e) => e.potion && !e.harmful).map((e) => e.id);
  assert.equal(WRIT_EFFECTS.length, 55);
  assert.ok(WRIT_EFFECTS.every((e) => helpful.includes(e.id)), 'helpful potion effects alone');
  assert.deepEqual(helpful.filter((id) => !WRIT_EFFECTS.some((e) => e.id === id)), [], 'the land\'s herbs make every helpful effect');
  for (const e of WRIT_EFFECTS) {
    const gathered = MIX_INGREDIENTS.filter((i) => i.effects.includes(e.id) && mixKeysOf(i.template).some((k) => !COUNTER_ONLY.includes(k) && !FOUND_KEYS.includes(k)));
    assert.ok(gathered.length >= 2, `${e.id}: two gathered ingredients`);
  }
  assert.deepEqual(['restoreHealth', 'resistPoison', 'levitate', 'frostShield'].map((id) => { const p = /** @type {any} */ (craftProductOf(`mix:${id}`)); return [p.kind, p.tier, p.rank, p.cost, p.bought]; }),
    [['potion', 1, 0, 2, 0], ['potion', 1, 0, 2, 0], ['potion', 2, 10, 3, 0], ['potion', 2, 10, 3, 0]]);
  assert.deepEqual(['reflect', 'fortifyMaximumMagicka'].map((id) => { const p = /** @type {any} */ (craftProductOf(`mix:${id}`)); return [p.tier, p.cost]; }), [[5, 10], [5, 45]], 'a herb and Platinum; two herbs, one Fabled');
  assert.equal(writEffectOf('mix:curePoison'), 'curePoison');
  assert.equal(writEffectOf('dish:stew'), null);
  assert.deepEqual(WRIT_KITS.map((r) => r.id), ['kit:iron', 'kit:steel', 'kit:silver', 'kit:moonstone', 'kit:dwarven', 'kit:mithril', 'kit:adamantium', 'kit:ebony', 'kit:orichalcum']);
  for (const bad of [null, 'mix:', 'mix:nothing', 'mix:damageHealth', 'mix:vampirism', 'potion:healing', 'potion:restoreHealth', 'dish:bread', 'kit:wood', 'kit:daedric', 'longsword:steel', 42]) assert.equal(craftProductOf(bad), null, String(bad));
});

test('CRAFT-WRITS law: who asks - the Mages Guild most potions, the Temple of Stendarr the five remedies, the Fighters Guild strength and wind, the stew, the supper and the kits, the Temple of Mara the tart and the feast; named as a hall writ names them (mutants: a guild moved)', () => {
  const by = (keys) => keys.map((k) => craftGuildName(/** @type {any} */ (craftProductOf(k)).faction));
  assert.deepEqual(by(['mix:restoreHealth', 'mix:cureCommonDisease', 'mix:curePoison', 'mix:resistCommonDisease', 'mix:resistPoison']), Array(5).fill('Temple of Stendarr'));
  assert.deepEqual(by(['mix:fortifyStrength', 'mix:restoreStrength', 'mix:restoreFatigue', 'mix:fortifyFatigue', 'dish:stew', 'dish:supper', 'kit:steel']), Array(7).fill('Fighters Guild'));
  assert.deepEqual(by(['dish:tart', 'dish:feast']), ['Temple of Mara', 'Temple of Mara']);
  assert.deepEqual(by(['mix:restoreMagicka', 'mix:resistFire', 'mix:levitate', 'mix:freeAction']), Array(4).fill('Mages Guild'));
  assert.ok(Object.keys(CRAFT_GUILDS.potion).every((id) => WRIT_EFFECTS.some((e) => e.id === id)), 'every guild\'s potion one a writ may ask');
  assert.deepEqual([CRAFT_GUILDS.potionDefault, CRAFT_GUILDS.kit, CRAFT_GUILDS.dish.feast, CRAFT_GUILDS.potion.restoreHealth], [GUILD_FACTION_IDS.MagesGuild, GUILD_FACTION_IDS.FightersGuild, DIVINES.Mara, DIVINES.Stendarr]);
});

test('CRAFT-WRITS law: THE PAY TABLE - every product\'s writ, its count fitted under 200 (potions 4/3/2 by tier, dishes 3 and the feast 1, kits 3/2/1), its pay its goods\' cost over a Novice\'s yield - the gathered half again, the counter\'s at cost (AUDIT CRAFT-WRITS E2) - never under 20 a tier, the floor most writs pay: Restore Health four for 20, Restore Magicka four for 40, Fortify Maximum Magicka two for 135, a feast for 120, three stews for 20 (mutants: the share; the counter at cost; the yield; the floor; the cap; the counts; the count\'s bound)', () => {
  const table = (keys) => keys.map((k) => { const w = /** @type {any} */ (craftWritOf(k)); return [k, w.tier, w.qty, w.pay]; });
  assert.deepEqual(table(['mix:restoreHealth', 'mix:resistPoison', 'mix:curePoison', 'mix:levitate', 'mix:fortifyLuck', 'mix:restoreMagicka', 'mix:frostShield']), [
    ['mix:restoreHealth', 1, 4, 20], ['mix:resistPoison', 1, 4, 20], ['mix:curePoison', 1, 4, 20], ['mix:levitate', 2, 4, 40],
    ['mix:fortifyLuck', 1, 4, 20], ['mix:restoreMagicka', 2, 4, 40], ['mix:frostShield', 2, 4, 40],
  ]);
  assert.deepEqual(table(['mix:shadow', 'mix:reflect', 'mix:fortifyMaximumMagicka']), [['mix:shadow', 3, 3, 60], ['mix:reflect', 5, 2, 100], ['mix:fortifyMaximumMagicka', 5, 2, 135]]);
  assert.deepEqual(table(['dish:stew', 'dish:supper', 'dish:tart', 'dish:feast']), [['dish:stew', 1, 3, 20], ['dish:supper', 1, 3, 20], ['dish:tart', 2, 3, 40], ['dish:feast', 6, 1, 120]]);
  assert.deepEqual(table(WRIT_KITS.map((r) => r.id)), [
    ['kit:iron', 1, 3, 20], ['kit:steel', 2, 3, 40], ['kit:silver', 3, 3, 60], ['kit:moonstone', 4, 2, 80], ['kit:dwarven', 4, 2, 80],
    ['kit:mithril', 5, 2, 100], ['kit:adamantium', 6, 1, 120], ['kit:ebony', 6, 1, 120], ['kit:orichalcum', 6, 1, 120],
  ]);
  // the worth: one make's inputs at their Marks values over a Novice's yield - a make of 52, 48 of it the Apothecaries'
  // goods at cost and 4 gathered half again: (48 + 6) x 4
  const made = { kind: /** @type {const} */ ('potion'), tier: 2, cost: 52, bought: 48 };
  assert.equal(craftWorth(made, 4), 216);
  assert.equal(craftWorth({ ...made, bought: 0 }, 4), 312, 'every input half again: the E2 audit\'s silver in, more silver out');
  assert.equal(craftWorth(/** @type {any} */ (craftProductOf('mix:fortifyMaximumMagicka')), 2), 135, 'Fortify Maximum Magicka\'s pair (cost 45) twice, half again');
  assert.deepEqual([craftProductOf('dish:stew')?.bought, craftProductOf('kit:iron')?.bought], [0, 0], 'a dish\'s food and a kit\'s metal and leather are gathered');
  assert.equal(craftWorth(/** @type {any} */ (craftProductOf('dish:stew')), 3), 20, 'three stews (cost 4) floor at a tier\'s 20');
  // the count fitted under the cap before the pay is cut: Fortify Maximum Magicka asked eight is fitted to two (135); a
  // count past the table's CHECK is bounded (E6)
  assert.deepEqual([craftWritOf('mix:fortifyMaximumMagicka', 8)?.qty, craftWritOf('mix:fortifyMaximumMagicka', 8)?.pay], [2, 135]);
  assert.deepEqual([CRAFT_WRIT_QTY_MAX, craftWritOf('dish:stew', 500)?.qty, craftWritOf('mix:restoreHealth', 21)?.qty], [20, 20, 20]);
  for (const k of [...WRIT_EFFECTS.map((e) => `mix:${e.id}`), 'dish:feast', 'kit:orichalcum']) {
    const w = /** @type {any} */ (craftWritOf(k, 20));
    assert.ok(w.pay <= CRAFT_WRIT_PAY_MAX && w.pay >= CRAFT_PAY_FLOOR * w.tier && w.qty <= CRAFT_WRIT_QTY_MAX, k);
    assert.deepEqual([w.xp, w.renown], [2 * w.pay, renownRate(2 * w.pay)], k);
  }
  assert.deepEqual([craftWritBaseQty({ kind: 'potion', tier: 2 }), craftWritBaseQty({ kind: 'potion', tier: 3 }), craftWritBaseQty({ kind: 'potion', tier: 5 }), craftWritBaseQty({ kind: 'dish', tier: 6 }), craftWritBaseQty({ kind: 'kit', tier: 4 }), craftWritBaseQty({ kind: 'kit', tier: 6 })], [4, 3, 2, 1, 2, 1]);
});

test('CRAFT-WRITS law: THE DAY\'S THREE - an ACCOUNT\'s (AUDIT CRAFT-WRITS E1: its own dice, never a character\'s): a potion of Alchemy\'s and a dish of Provisioning\'s, and a kit of Smithing\'s where it has smithed (else a second potion, another than the first), within its ranks and no more than two tiers below its best; the same account, day and ranks always the same three; none for a seed that is no account id (mutants: the reach; the two tiers; the second potion\'s difference; the dice\'s salt; the dice\'s seed)', () => {
  const C = 'AbCdEfGhIjKlMnOpQrStUv-_';
  assert.deepEqual(craftWritChoices('potion', 0), [
    'mix:restoreHealth', 'mix:restoreFatigue', 'mix:restoreStrength', 'mix:restoreAgility', 'mix:restoreSpeed', 'mix:restoreEndurance',
    'mix:restorePersonality', 'mix:restoreLuck', 'mix:fortifyStrength', 'mix:fortifyWillpower', 'mix:fortifyAgility', 'mix:fortifyPersonality',
    'mix:fortifyLuck', 'mix:fortifyFatigue', 'mix:fortifyMagicka', 'mix:cureCommonDisease', 'mix:curePoison', 'mix:cureParalyzation',
    'mix:resistFire', 'mix:resistFrost', 'mix:resistPoison', 'mix:resistShock', 'mix:resistCommonDisease', 'mix:waterWalking',
    'mix:chameleon', 'mix:light', 'mix:fireShield', 'mix:lightningShield', 'mix:detectAnimal', 'mix:detectEnchantment', 'mix:detectKey',
  ]);
  assert.deepEqual(craftWritChoices('dish', 0), ['dish:stew', 'dish:supper']);
  assert.deepEqual(craftWritChoices('dish', 100), ['dish:feast'], 'a Master is asked a Master\'s work');
  assert.deepEqual(craftWritChoices('potion', 100).map((k) => craftProductOf(k)?.tier).sort(), [3, 3, 3, 3, 3, 5, 5]);
  assert.deepEqual(craftWritChoices('kit', 10), ['kit:iron', 'kit:steel']);
  for (let day = 20_000; day < 20_060; day++) {
    const ws = craftWritsFor(day, C, { provisioning: 30, alchemy: 30 });
    assert.deepEqual(ws.map((w) => w.slot), [0, 1, 2]);
    assert.deepEqual(ws.map((w) => w.kind), ['potion', 'dish', 'potion']);
    assert.notEqual(ws[0].product, ws[2].product, `${day}: two potions, two products`);
    for (const w of ws) assert.ok((craftProductOf(w.product)?.rank ?? 99) <= 30, `${day}: ${w.product} within reach`);
    const smith = craftWritsFor(day, C, { provisioning: 30, alchemy: 30, smithing: 40, smithed: true });
    assert.equal(smith[2].kind, 'kit');
    assert.ok(craftWritChoices('kit', 40).includes(smith[2].product));
    assert.deepEqual(craftWritsFor(day, C, { provisioning: 30, alchemy: 30 }), ws, 'the same three');
  }
  const days = new Set(Array.from({ length: 40 }, (_, i) => craftWritsFor(20_000 + i, C, { provisioning: 30, alchemy: 30 })[0].product));
  assert.ok(days.size >= 4, 'the days differ');
  const D = 'BbCdEfGhIjKlMnOpQrStUv-_';
  const differ = Array.from({ length: 40 }, (_, i) => 20_000 + i).filter((d) => craftWritsFor(d, C, { provisioning: 30, alchemy: 30 })[0].product !== craftWritsFor(d, D, { provisioning: 30, alchemy: 30 })[0].product);
  assert.ok(differ.length >= 10, `each account its own dice (${differ.length} of 40 days differ)`);
  // one day's three, as the dice fall - the salt and the slots' rolls their own
  assert.deepEqual(craftWritsFor(20_383, C, { provisioning: 30, alchemy: 30 }).map((w) => w.product), ['mix:restoreWillpower', 'dish:supper', 'mix:fortifyWillpower']);
  assert.deepEqual(craftWritsFor(20_383, C, { provisioning: 100, alchemy: 100, smithing: 70, smithed: true }).map((w) => w.product), ['mix:fortifyMaximumMagicka', 'dish:feast', 'kit:dwarven']);
  // each kind reads its own track: a potion Alchemy's rank, a dish Provisioning's
  const split = craftWritsFor(20_383, C, { provisioning: 100, alchemy: 0 });
  assert.deepEqual([craftProductOf(split[0].product)?.rank, split[1].product], [0, 'dish:feast'], 'a Master cook, a Novice mixer');
  for (const bad of ['char-mac', '', null, 'r123', 'a'.repeat(65), 'AbCdEfGhIjKlMnOp QrSt']) assert.deepEqual(craftWritsFor(20_000, bad, {}), []);
  assert.ok(CRAFT_WRIT_SEED_RE.test(C));
  assert.deepEqual(craftWritsFor(20_383, C, null), craftWritsFor(20_383, C, {}), 'E6: no ranks read as none');
  const R = 'r0123456789abcdef0123';
  assert.equal(craftWritId(20_383, R, 2), `k:20383:${R}:2`);
  assert.ok(CRAFT_WRIT_ID_RE.test(craftWritId(20_383, R, 2)) && !CRAFT_WRIT_ID_RE.test(`k:20383:${R}:3`) && !CRAFT_WRIT_ID_RE.test('c:1:17:0'));
});

test('CRAFT-WRITS law: THE GOODS - a potion writ\'s mixed bottles with its effect, those of fewer effects first, a stack giving part of itself, never a worn, locked, quest or bound one, nor a classic bottle or a sheet; a dish\'s or kit\'s pieces by provenance, exactly its count, each once, of an answering recipe; the take moves nothing where the pack is short (mutants: fewer effects first; the effect unread; the tradeable law; the count)', () => {
  const both = recordOf('restoreFatigue', 'restoreHealth'), heal = recordOf('restoreHealth'), cure = recordOf('curePoison');
  const bottle = (mix, n, extra = {}) => ({ group: 'UselessItems1', templateIndex: BOTTLE, mix, stackCount: n, ...extra });
  const save = { items: [bottle(both, 3), { name: 'Torch', templateIndex: 1 }, bottle(heal, 1, { equipSlot: 4 }), bottle(heal, 2), bottle(cure, 5)], lightSourceIndex: 1, goldPieces: 7 };
  assert.equal(craftGoodsHeld(save.items, { product: 'mix:restoreHealth' }), 5, 'the worn bottle and another effect\'s are none');
  assert.equal(craftGoodsHeld(save.items, { product: 'mix:restoreFatigue' }), 3);
  // a classic bottle, a sheet and a bottle of another shape are no mixed potion; C3: a locked bottle stays in the pack
  const classic = { group: 'UselessItems1', templateIndex: BOTTLE, potionRecipeKey: 1, stackCount: 4 };
  const sheet = { group: 'MiscItems', templateIndex: 99, mix: heal };
  assert.equal(craftGoodsHeld([classic, sheet, { ...sheet, group: 'UselessItems1' }, bottle(heal, 4, { locked: true }), bottle({ e: [] }, 2)], { product: 'mix:restoreHealth' }), 0);
  assert.equal(craftGoodsPick([bottle(heal, 4, { locked: true }), sheet], { product: 'mix:restoreHealth', qty: 1 }), null);
  assert.deepEqual(craftGoodsPick(save.items, { product: 'mix:restoreHealth', qty: 4 }), [{ at: 3, n: 2 }, { at: 0, n: 2 }]);
  assert.equal(craftGoodsPick(save.items, { product: 'mix:restoreHealth', qty: 6 }), null);
  const before = JSON.stringify(save);
  assert.equal(takeCraftGoods(save, { product: 'mix:restoreHealth', qty: 6 }, null), null);
  assert.equal(JSON.stringify(save), before, 'short: nothing moved');
  const moved = takeCraftGoods(save, { product: 'mix:restoreHealth', qty: 4 }, null);
  assert.deepEqual(moved?.map((r) => [r.stackCount, r.mix.e.length]), [[2, 1], [2, 2]]);
  const named = (r) => r.name ?? r.mix.e.map(([id]) => id).join('+');
  assert.deepEqual([save.items.map((r) => [named(r), r.stackCount ?? 1]), save.lightSourceIndex, save.goldPieces], [[[named(save.items[0]), 1], ['Torch', 1], ['restoreHealth', 1], ['curePoison', 5]], 1, 7]);
  assert.ok(named(save.items[0]).includes('restoreFatigue'));
  // pieces
  const dish = (pv, recipe = 'stew:north') => ({ templateIndex: 685, provenance: pv, recipe });
  const P = ['0123456789abcdef', '1123456789abcdef', '2123456789abcdef'];
  const pack = [dish(P[0]), dish(P[1], 'stew:south'), dish(P[2], 'supper:north'), { ...dish('3123456789abcdef'), questItem: true }];
  assert.deepEqual([craftGoodsHeld([{ ...dish(P[0]), locked: true }], { product: 'dish:stew' }), craftGoodsPick([{ ...dish(P[0]), locked: true }, dish(P[1])], { product: 'dish:stew', qty: 2 }, [P[0], P[1]])], [0, null], 'C3: a locked serving stays');
  assert.ok(pieceAnswers('dish:stew', 'stew:south') && !pieceAnswers('dish:stew', 'supper:north') && pieceAnswers('kit:steel', 'kit:steel') && !pieceAnswers('kit:steel', 'kit:iron') && !pieceAnswers('mix:restoreHealth', 'stew:north'));
  assert.equal(craftGoodsHeld(pack, { product: 'dish:stew' }), 2, 'the supper is no stew; the quest\'s stays');
  assert.deepEqual(craftGoodsPick(pack, { product: 'dish:stew', qty: 2 }, [P[0], P[1]]), [{ at: 0, n: 1 }, { at: 1, n: 1 }]);
  for (const pieces of [[P[0]], [P[0], P[0]], [P[0], P[2]], [P[0], '3123456789abcdef'], [P[0], 'nothex'], null]) assert.equal(craftGoodsPick(pack, { product: 'dish:stew', qty: 2 }, pieces), null, JSON.stringify(pieces));
  const s2 = { items: pack.slice() };
  assert.deepEqual(takeCraftGoods(s2, { product: 'dish:stew', qty: 2 }, [P[1], P[0]])?.map((r) => r.provenance), [P[1], P[0]]);
  assert.deepEqual(s2.items.map((r) => r.provenance), [P[2], '3123456789abcdef']);
});

test('CRAFT-WRITS law: the card\'s words - the ask, what fills it, the pay, what is held, why Deliver waits, and the thanks (mutants: each)', () => {
  const w = { product: 'mix:restoreMagicka', qty: 4, faction: GUILD_FACTION_IDS.MagesGuild, pay: 156, xp: 312, renown: 234, track: 'provisioning', kind: 'potion' };
  assert.equal(craftNeedText(w), 'The Mages Guild asks you for 4 Potions of Restore Magicka');
  assert.deepEqual([craftCountText('mix:curePoison', 1), craftCountText('dish:stew', 3), craftCountText('dish:feast', 1), craftCountText('kit:steel', 2), craftCountText('kit:steel', 1)],
    ['a Potion of Cure Poison', '3 servings of Hunter\'s Stew', 'a Feast of the Hearth', '2 Steel Repair Kits', 'one Steel Repair Kit']);
  assert.equal(craftCountText('kit:ebony', 1), 'one Ebony Repair Kit', 'AUDIT CRAFT-WRITS C5: never "a Ebony"');
  assert.deepEqual(['mix:restoreHealth', 'dish:stew', 'kit:iron'].map(craftMadeText), [
    'Of your own mixing - the bottles leave your pack.', 'Of your own cooking, never sold - the servings leave your pack.', 'Of your own make, never sold - the kits leave your pack.']);
  assert.equal(craftPayText(w), 'Pays 156 silver, 312 Provisioning experience, 234 Renown and standing with the Mages Guild');
  assert.equal(craftPayText({ ...w, track: 'smithing', faction: GUILD_FACTION_IDS.FightersGuild }), 'Pays 156 silver, 312 Smithing experience, 234 Renown and standing with the Fighters Guild');
  assert.equal(craftHeldText(w, { pack: 5, made: 3 }), '3 mixed by you, 5 in your pack');
  assert.equal(craftHeldText({ kind: 'dish' }, { pack: 3, made: 2 }), '2 of your own in your pack');
  assert.equal(craftShortText(w, { pack: 5, made: 3 }), 'Mix 1 more yourself at an alchemy station - found or bought bottles do not count');
  assert.equal(craftShortText(w, { pack: 1, made: 4 }), 'Carry 3 more of these bottles in your pack');
  assert.equal(craftShortText({ kind: 'kit', qty: 3 }, { pack: 3, made: 1 }), 'Make 2 more yourself - pieces you bought or sold do not count');
  assert.equal(craftFilledText(w, { pay: 156, xp: 300, renown: { credited: 234 } }), 'The Mages Guild thanks you: 156 silver, 300 Provisioning experience and 234 Renown.');
  assert.equal(craftFilledText(w, undefined), 'Delivered to the Mages Guild.', 'a landed act, its answer lost');
});
