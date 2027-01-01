// MASTER-ART (2026-10-27; bible/06-Systems/Professions-Arc.md section 57) - A MASTER'S WORK THROUGH THE REAL WORKER. The
// player's feedback ("Add more horizontal progression please!") and the decision: a Master in a craft makes a Rare
// piece of its kinds, its three affixes chosen, their values the service's roll in the Rare range, for its recipe's
// goods and catalysts from three pursuits, one a character a UTC day. Built from the producers: the Worker over
// node:sqlite (test/accountDb.mjs), the client's own door and book, the mint, the item law and the judge.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { webcrypto } from 'node:crypto';

import { standService, sessionStorageOf, T0 } from '../accountDb.mjs';
import { accountProf, SESSION_KEY, accountRefusalText } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { xpForRank, HEARTWOOD, PEARL, ARCANE_ESSENCE } from '../../src/net/professionLaw.js';
import { recipeById, MASTERWORK } from '../../src/net/recipeLaw.js';
import { MASTER_CATALYSTS, MASTER_ESSENCE, rollMasterLines, masterSignature, masterKeysOf } from '../../src/net/masterLaw.js';
import { affixRangeAt, gemLinesOf } from '../../src/net/gemCraftLaw.js';
import { verifyProductRecord, readProductRecord, mintProductRecord, gemCraftOf, MINT_V_MASTER, MINT_V_GEMCRAFT, MINT_VERSION } from '../../src/net/productRecord.js';
import { mintPieces, asMinted } from '../../src/systems/smithItems.js';
import { AFFIX_RANGES } from '../../src/systems/loot/lootRarity.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { judgeSave, judgeProducts } from '../../server-account/src/judge.js';
import { masterSpends } from '../../server-account/src/masterWork.js';
import { signingKey } from '../../server-account/src/signing.js';
import { craftXpText } from '../../src/ui/craftXpWords.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { BAG_TEMPLATE } from '../../src/net/bagLaw.js';
import { heldOf, roomFor, mintCarried, takeCarried, giveCarried, bagTakesOf } from '../../src/systems/materialsBag.js';
import { setItemFields } from '../../src/systems/item/itemTemplates.js';

const { subtle } = webcrypto;
const noWait = () => Promise.resolve();
const memStorage = () => { const m = new Map(); return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) }; };
const NOON = utcDay(T0) * 86_400 + 12 * 3600;
const SWORD = 'longsword:daedric';
/** The three Perfect gems of the sword, and the affix chosen from each. */
const GEMS = ['gem:perfect-ruby', 'gem:perfect-malachite', 'gem:perfect-sapphire'];
const LINES = ['damage', 'stat:strength', 'elemental:frost'];
const RING = 'ring:platinum:set';
const RING_GEMS = ['gem:perfect-sapphire', 'gem:perfect-diamond', 'gem:perfect-jade'];
const RING_LINES = ['stat:intelligence', 'resist:magic', 'focus'];
const CATS = Object.fromEntries(MASTER_CATALYSTS.map((c) => [c.key, c.n]));

/** A service, Mac in it with tracks at ranks and the Stores given, and Mac's book on the service's clock; `open` more
 *  switches (the board, for the market). */
async function stand({ tracks = { smithing: 100 }, stores = {}, now = NOON, open = {} } = {}) {
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', ...open });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac');
  for (const [p, rank] of Object.entries(tracks)) raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, p, xpForRank(rank));
  const give = (key, qty, origin = 'own') => raw.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)
    ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty`).run(mac.id, mac.character, key, origin, qty);
  for (const [k, n] of Object.entries(stores)) give(k, n);
  const door = accountProf({ fetch: s.fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({ door, storage: memStorage(), character: () => mac.character, now: () => now * 1000, sleep: noWait });
  assert.equal((await book.refresh()).ok, true);
  const held = (key, origin = null) => Number(raw.prepare(`SELECT COALESCE(SUM(qty), 0) AS n FROM prof_stores WHERE player = ? AND material = ?${origin ? ' AND origin = ?' : ''}`).get(mac.id, key, ...(origin ? [origin] : [])).n);
  const ask = (body) => s.call('/v1/prof/master', { character: mac.character, ...body }, mac.secret);
  return { s, raw, mac, door, book, give, held, ask };
}
/** A recipe's goods and its three gems. */
const goodsOf = (id, gems) => Object.fromEntries([...recipeById(id).inputs.map((i) => [i.key, i.n]), ...gems.map((gem) => [gem, 1])]);
const swordGoods = () => goodsOf(SWORD, GEMS);

test('MASTER-ART DONE WHEN: a Smith at Master makes a Daedric Longsword her own way - the three affixes she chose at the values the service rolled in the Rare range, a Rare Masterwork with her mark, the record signed and naming each affix with its gem; the goods and the three catalysts spent; the piece is what its record mints, lawful to the item law and to the judge; the craft\'s word says it (mutants: the record without its affixes; the catalysts unspent)', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const m = await stand({ stores: { ...swordGoods(), ...CATS } });
  const minted = [];
  const r = await m.book.craft(SWORD, { clean: false, name: 'Mac', gems: GEMS, master: LINES }, (data) => minted.push(...mintPieces(data)));
  assert.equal(r.ok, true, JSON.stringify(r));
  const d = r.data;
  assert.deepEqual([d.master, d.quality, d.xp, d.first, d.chosen], [true, MASTERWORK, 0, false, LINES]);
  assert.deepEqual(d.lines, rollMasterLines(recipeById(SWORD), GEMS, LINES, d.seed), 'the lines at the values its seed rolls');
  for (const a of d.lines) assert.ok(a.value >= AFFIX_RANGES[a.id].rare[0] && a.value <= AFFIX_RANGES[a.id].rare[1], 'in the Rare range');
  // the record: signed, Masterwork, a craft with gems' version and its affixes
  const v = await verifyProductRecord(d.pieces[0].record, m.s.identityPublic, { subtle });
  assert.equal(v.ok, true, JSON.stringify(v));
  assert.deepEqual([v.claims.q, v.claims.v, v.claims.g, v.claims.l, v.claims.m, v.claims.a], [MASTERWORK, MINT_V_GEMCRAFT, gemLinesOf(d.lines), undefined, 'Mac', 1], 'the values signed');
  // what it spent: the recipe's goods and the catalysts, each to nought
  for (const k of [...Object.keys(swordGoods()), ...Object.keys(CATS)]) assert.equal(m.held(k), 0, k);
  const row = m.raw.prepare('SELECT * FROM prof_masters WHERE player = ?').get(m.mac.id);
  assert.deepEqual([row.recipe, row.day, JSON.parse(row.lines), row.provenance], [SWORD, utcDay(NOON), gemLinesOf(d.lines), d.pieces[0].provenance]);
  const prod = m.raw.prepare('SELECT * FROM products WHERE provenance = ?').get(row.provenance);
  assert.deepEqual([prod.quality, prod.marked, prod.owner, prod.recipe, prod.bought_with], [MASTERWORK, 1, m.mac.id, SWORD, null]);
  // the piece the client minted: Rare, its affixes, its maker's mark, no enchantment
  assert.equal(minted.length, 1);
  const sword = minted[0];
  assert.deepEqual([sword.rarity, sword.affixes, sword.legendary, sword.enchantments ?? [], sword.quality, sword.maker], ['rare', d.lines, undefined, [], MASTERWORK, 'Mac']);
  assert.equal(asMinted(sword), true, 'the market takes it as minted');
  assert.deepEqual(itemFindings(sword), [], 'the item law holds it lawful');
  const judged = judgeSave({ level: 10, goldPieces: 0, items: [sword] });
  assert.deepEqual(judged.findings, []);
  assert.equal((await judgeProducts(m.s.env.DB, judged.provenances)).findings.length, 0, 'and its record agrees, gem for gem and strength for strength');
  // a piece whose affix has another strength than its record's is no Master's work of it
  const other = sword.affixes[1].strength === 'strong' ? 'good' : 'strong';
  const forged = { ...sword, affixes: sword.affixes.map((a, i) => (i === 1 ? { ...a, strength: other, value: affixRangeAt(a, other)[1] } : a)) };
  assert.deepEqual(itemFindings(forged), [], 'in the range, the law alone cannot tell');
  const fj = judgeSave({ level: 10, goldPieces: 0, items: [forged] });
  assert.deepEqual((await judgeProducts(m.s.env.DB, fj.provenances)).findings.map((f) => f.code), ['provenance'], 'the judge holds it to its record');
  // the state and the craft's word
  assert.equal(m.book.state.master.made, true);
  assert.equal(m.book.state.master.last.recipe, SWORD);
  assert.equal(craftXpText(recipeById(SWORD), d, 'Smithing'), '(a Master\'s work)');
  assert.equal((await m.book.refresh({ force: true })).ok, true);
  assert.deepEqual(m.book.state.master.made, true, 'and the service\'s state says it');
});

test('MASTER-ART THE SERVICE REFUSES what it was not asked for or cannot see: a craft below Master, a piece no tier takes, lines the piece may not carry, two effects, a dye on a sword; a second work the same day on another request (the next day\'s is made); a request asked again is answered, never made twice; a claim of the seated character alone (mutants: the rank read below 100; the day\'s bound dropped; the day\'s status; the route unseated)', async (t) => {
  let now = NOON;
  t.mock.method(Date, 'now', () => now * 1000);
  const m = await stand({ tracks: { smithing: 99 }, stores: { ...swordGoods(), ...CATS } });
  const ask = (rid, body = {}) => m.ask({ rid, recipe: SWORD, gems: GEMS, lines: LINES, name: 'Mac', ...body });
  assert.equal((await ask('mastr-000001')).body.error, 'prof-rank', 'Smithing 99 is no Master');
  m.raw.prepare('UPDATE prof_tracks SET xp = ? WHERE player = ?').run(xpForRank(100), m.mac.id);
  assert.equal((await ask('mastr-000002', { recipe: 'nothing:here' })).body.error, 'bad-recipe');
  assert.equal((await ask('mastr-000003', { recipe: 'kit:iron' })).body.error, 'prof-master', 'a Repair Kit wears no tier');
  assert.equal((await ask('mastr-000004', { lines: ['damage', 'armor', 'elemental:frost'] })).body.error, 'prof-master-lines', 'a sword carries no armour line');
  assert.equal((await ask('mastr-000005', { gems: ['gem:perfect-jade', 'gem:perfect-malachite', 'gem:perfect-sapphire'], lines: ['castSpeed', 'stat:strength', 'potency'] })).body.error, 'prof-master-lines', 'one spell affix at most');
  assert.equal((await ask('mastr-000006', { lines: ['stat:strength', 'stat:strength', 'elemental:frost'] })).body.error, 'prof-master-lines', 'an affix chosen twice');
  assert.equal((await ask('mastr-000013', { gems: ['gem:flawless-ruby', GEMS[1], GEMS[2]] })).body.error, 'prof-master-gems', 'a Flawless Ruby is no Perfect one');
  assert.equal((await ask('mastr-000014', { recipe: 'longsword:iron' })).body.error, 'prof-master', 'iron holds one gem');
  assert.equal((await ask('mastr-000007', { lines: ['damage', 'stat:strength'] })).body.error, 'prof-master-lines', 'three lines');
  assert.equal((await ask('mastr-000008', { dye: 2 })).body.error, 'prof-dye');
  const one = await ask('mastr-000009');
  assert.equal(one.body.ok, true, JSON.stringify(one.body));
  const again = await ask('mastr-000009');
  assert.deepEqual([again.body.repeat, again.body.pieces], [true, one.body.pieces], 'the same work, answered');
  for (const [k, n] of Object.entries(swordGoods())) m.give(k, n);
  for (const [k, n] of Object.entries(CATS)) m.give(k, n);
  const day = await ask('mastr-000010');
  assert.deepEqual([day.status, day.body.error], [409, 'prof-master-day'], 'one a character a day');
  assert.equal(m.raw.prepare('SELECT COUNT(*) AS n FROM prof_masters').get().n, 1);
  assert.equal(m.held(PEARL.key), CATS[PEARL.key], 'nothing spent by the refusal');
  now = NOON + 86_400;
  const next = await ask('mastr-000011');
  assert.equal(next.body.ok, true, 'the next day\'s');
  assert.equal(accountRefusalText('prof-master-day').includes('midnight UTC'), true);
  // a progression claim: asked of an account with no seated realm character, refused before the route reads a word
  const bare = await m.s.registered('bare');
  const unseated = await m.s.call('/v1/prof/master', { character: 'char-bare', rid: 'mastr-000012', recipe: SWORD, gems: GEMS, lines: LINES }, bare.secret);
  assert.deepEqual([unseated.status, unseated.body.error], [403, 'progress-seat']);
});

test("a Master's work is refused while gems are closed to crafting, and nothing of it is spent", async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const m = await stand({ stores: { ...swordGoods(), ...CATS } });
  m.raw.prepare('INSERT INTO realm_config (key, value, at, by) VALUES (?, ?, ?, ?)').run('jewel:gemCrafting', '"off"', NOON, 'Mac');
  const shut = await m.ask({ rid: 'mastr-000020', recipe: SWORD, gems: GEMS, lines: LINES, name: 'Mac' });
  assert.deepEqual([shut.status, shut.body.error], [403, 'prof-gems-closed']);
  assert.equal(m.raw.prepare('SELECT COUNT(*) AS n FROM prof_masters').get().n, 0);
  for (const [key, count] of Object.entries({ ...swordGoods(), ...CATS })) assert.equal(m.held(key), count, `${key} is still held`);
});

test('MASTER-ART THE CATALYSTS: each is spent as the goods are, any origin - own, bought, loose (looted or traded) or bought with gold - loose first, then gold\'s, then bought, own last; an accessory\'s gems spent beside them; and the piece is never walled, whatever it was made of, so it sells for gold or silver (mutants: a catalyst spent over the writ\'s origins; the shared key read once; own spent first; a Master\'s work walled to gold; one walled to silver)', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const sword = (who, rid) => who.ask({ rid, recipe: SWORD, gems: GEMS, lines: LINES, name: 'Mac' });
  const wall = (who, body) => who.raw.prepare('SELECT bought_with, loose FROM products WHERE provenance = ?').get(body.pieces[0].provenance);
  // Heartwood traded and bought with gold, Essence bought with gold, Pearls bought with silver: every one a catalyst
  const m = await stand({ stores: swordGoods() });
  m.give(HEARTWOOD.key, 1, 'loose');
  m.give(HEARTWOOD.key, 1, 'gold');
  m.give(ARCANE_ESSENCE.key, MASTER_ESSENCE, 'gold');
  m.give(PEARL.key, 3, 'bought');
  const any = await sword(m, 'mastr-000101');
  assert.equal(any.body.ok, true, JSON.stringify(any.body));
  assert.deepEqual([m.held(HEARTWOOD.key), m.held(ARCANE_ESSENCE.key), m.held(PEARL.key)], [0, 0, 0], 'every one spent');
  const unwalled = { bought_with: null, loose: 0 };
  assert.deepEqual({ ...wall(m, any.body) }, unwalled, 'gold\'s and loose catalysts wall no Master\'s work to gold, nor bought ones to silver');
  // short of them all it says so; the second Heartwood, traded, makes it
  const few = await stand({ stores: { ...swordGoods(), [PEARL.key]: 3, [ARCANE_ESSENCE.key]: MASTER_ESSENCE } });
  few.give(HEARTWOOD.key, 1, 'gold');
  const short = await sword(few, 'mastr-000102');
  assert.deepEqual([short.body.error, short.status], ['stores-short', 409], 'one Heartwood of the two');
  few.give(HEARTWOOD.key, 1, 'loose');
  const two = await sword(few, 'mastr-000103');
  assert.equal(two.body.ok, true, JSON.stringify(two.body));
  assert.deepEqual({ ...wall(few, two.body) }, unwalled);
  // one Essence short is short, and spends nothing; the last one, traded, makes it
  const poor = await stand({ stores: { ...swordGoods(), ...CATS, [ARCANE_ESSENCE.key]: MASTER_ESSENCE - 1 } });
  const lacks = await sword(poor, 'mastr-000108');
  assert.deepEqual([lacks.body.error, poor.held(ARCANE_ESSENCE.key)], ['stores-short', MASTER_ESSENCE - 1]);
  poor.give(ARCANE_ESSENCE.key, 1, 'loose');
  assert.equal((await sword(poor, 'mastr-000109')).body.ok, true);
  assert.equal(poor.held(ARCANE_ESSENCE.key), 0, 'all of the price is spent');
  // loose Pearls (looted or traded) make the work, and the piece is never walled
  const catalysts = { ...swordGoods(), [HEARTWOOD.key]: 2, [ARCANE_ESSENCE.key]: MASTER_ESSENCE };
  const lo = await stand({ stores: catalysts, open: { BOARD_OPEN: 'on' } });
  lo.give(PEARL.key, 3, 'loose');
  const byLoose = await sword(lo, 'mastr-000104');
  assert.equal(byLoose.body.ok, true, JSON.stringify(byLoose.body));
  assert.equal(lo.held(PEARL.key), 0);
  assert.deepEqual({ ...wall(lo, byLoose.body) }, unwalled, 'loose Pearls wall no Master\'s work to gold');
  // so the market's wall lets it through for silver and for gold (market.js pieceListRefusal, asked before the realm
  // record, which this test never fills: past the wall a listing stops there), where a walled piece is refused
  const looseMade = byLoose.body.pieces[0].provenance;
  const list = (rid, currency) => lo.s.call('/v1/market/list', { character: lo.mac.character, rid, region: 17, kind: 'piece', provenance: looseMade, wear: 1000, price: 50, hubs: { 17: [207, 212] }, currency }, lo.mac.secret);
  assert.equal((await list('mlist-000001', 'marks')).body.error, 'market-piece-gone', 'past the wall for silver');
  assert.equal((await list('mlist-000002', 'gold')).body.error, 'market-piece-gone', 'and for gold');
  lo.raw.prepare("UPDATE products SET bought_with = 'gold' WHERE provenance = ?").run(looseMade);
  assert.equal((await list('mlist-000003', 'marks')).body.error, 'market-gold-goods', 'as a piece walled to gold is not');
  // and ones bought with gold make it too, unwalled as well
  const au = await stand({ stores: catalysts });
  au.give(PEARL.key, 3, 'gold');
  const byGold = await sword(au, 'mastr-000105');
  assert.equal(byGold.body.ok, true, JSON.stringify(byGold.body));
  assert.deepEqual({ ...wall(au, byGold.body) }, unwalled, 'gold Pearls wall no Master\'s work to gold');
  // a mix: loose first, then gold's, then bought, own last
  const mix = await stand({ stores: catalysts });
  for (const [origin, n] of [['own', 2], ['bought', 1], ['loose', 1], ['gold', 1]]) mix.give(PEARL.key, n, origin);
  const byMix = await sword(mix, 'mastr-000106');
  assert.equal(byMix.body.ok, true, JSON.stringify(byMix.body));
  assert.deepEqual(['loose', 'gold', 'bought', 'own'].map((o) => mix.held(PEARL.key, o)), [0, 0, 0, 2], 'the own two kept');
  assert.deepEqual({ ...wall(mix, byMix.body) }, unwalled);
  // and own Pearls alone
  const own = await stand({ stores: { ...catalysts, [PEARL.key]: 3 } });
  const byOwn = await sword(own, 'mastr-000107');
  assert.equal(byOwn.body.ok, true, JSON.stringify(byOwn.body));
  assert.deepEqual({ ...wall(own, byOwn.body) }, unwalled);
  // an accessory: a Platinum Ring's metal, its three gems and the catalysts, a good of any origin
  assert.deepEqual(masterSpends(recipeById(RING), RING_GEMS).map((spend) => [spend.key, spend.in, spend.cat]), [
    ['metal:platinum', 1, 0], ...RING_GEMS.map((gem) => [gem, 1, 0]), [HEARTWOOD.key, 0, 2], [PEARL.key, 0, 3], [ARCANE_ESSENCE.key, 0, MASTER_ESSENCE],
  ]);
  const jeweler = await stand({ tracks: { jewelcrafting: 100 }, stores: { ...goodsOf(RING, RING_GEMS), ...CATS } });
  jeweler.raw.prepare("UPDATE prof_stores SET origin = 'loose' WHERE material = ?").run(RING_GEMS[0]);
  const ring = await jeweler.ask({ rid: 'mastr-000110', recipe: RING, gems: RING_GEMS, lines: RING_LINES, name: 'Mac' });
  assert.equal(ring.body.ok, true, JSON.stringify(ring.body));
  assert.deepEqual([ring.body.gems, RING_GEMS.map((gem) => jeweler.held(gem))], [RING_GEMS, [0, 0, 0]], 'the gems are spent');
  assert.deepEqual({ ...wall(jeweler, ring.body) }, unwalled, 'a loose gem walls no Master\'s work, as it would a craft\'s');
  assert.deepEqual(masterKeysOf(gemCraftOf(ring.body.pieces[0].record).affixes), RING_LINES);
  assert.deepEqual(ring.body.lines.map((affix) => `gem:perfect-${affix.gemTable}`), RING_GEMS, 'each of its own gem');
});

/** An older record's `l` as the piece carries its lines, spelled out here (the law's own reader is what these pins hold). */
const asAffixes = (l) => l.map(([id, value, ...p]) => (p.length ? { id, param: p[0], value } : { id, value }));

test('a work made while a Master\'s work was a Legendary stays one: its record and its row keep the three lines they signed, a request asked again answers them, the mint lays them and the judge holds the piece to them; a work made now keeps its own the same way (mutants: the row keeping the keys; the older row unread; the values read at today\'s range)', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const m = await stand({ stores: { ...swordGoods(), ...CATS } });
  const asking = { rid: 'mastr-000201', recipe: SWORD, gems: GEMS, lines: LINES, name: 'Mac' };
  const one = await m.ask(asking);
  assert.equal(one.body.ok, true, JSON.stringify(one.body));
  const prov = one.body.pieces[0].provenance;
  const c = readProductRecord(one.body.pieces[0].record);
  assert.deepEqual(gemCraftOf(one.body.pieces[0].record).affixes, one.body.lines, 'the record signs the values the answer names');
  const same = await m.ask(asking);
  assert.deepEqual([same.body.repeat, same.body.lines, same.body.chosen], [true, one.body.lines, LINES], 'and the row keeps them');
  // the same work as the service made it before: a Legendary's three lines, signed as it signed them, the row beside it
  const then = [['damage', 31], ['stat', 12, 'strength'], ['elemental', 8, 'frost']];
  const rec = await mintProductRecord({ p: c.p, s: c.s, h: c.h, r: c.r, q: c.q, m: c.m, c: c.c, a: c.a === 1, v: MINT_V_MASTER, l: then }, await signingKey(m.s.env, subtle), { subtle, nowS: NOON });
  m.raw.prepare('UPDATE products SET record = ? WHERE provenance = ?').run(rec, prov);
  m.raw.prepare('UPDATE prof_masters SET lines = ? WHERE provenance = ?').run(JSON.stringify(then), prov);
  const again = await m.ask(asking);
  assert.deepEqual([again.body.repeat, again.body.lines, again.body.chosen], [true, asAffixes(then), LINES], 'the row\'s values, never a roll');
  const [piece] = mintPieces(again.body);
  assert.deepEqual([piece.rarity, piece.affixes], ['legendary', asAffixes(then)], 'the mint lays what was signed');
  assert.deepEqual(itemFindings(piece), []);
  const findings = async (item) => (await judgeProducts(m.s.env.DB, judgeSave({ level: 10, goldPieces: 0, items: [item] }).provenances)).findings.map((f) => f.code);
  assert.deepEqual(await findings(piece), [], 'the judge holds it to its record');
  const higher = { ...piece, affixes: piece.affixes.map((a, i) => (i === 0 ? { ...a, value: AFFIX_RANGES.damage.legendary[1] } : a)) };
  assert.deepEqual(itemFindings(higher), [], 'in the range, the law alone cannot tell');
  assert.deepEqual(await findings(higher), ['provenance'], 'a higher value is not what was signed');
  const nowRolled = mintPieces(one.body)[0];
  assert.deepEqual(await findings(nowRolled), ['provenance'], 'nor is a Rare one');
  const imprinted = { ...piece, imprint: 'nightwhisper' };
  assert.deepEqual([itemFindings(imprinted), await findings(imprinted)], [[], []], 'an imprint gem set in it is no fault');
});

test('AUDIT HORIZONTAL B2 A PLAIN CRAFT IS NO MASTER\'S WORK: a Smith at 90\'s Masterwork Iron Dagger, edited to a Legendary of three lines at their bands\' tops, passes the item law - the judge alone finds it, its record naming no lines (mutant: a record of no lines let through)', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const m = await stand({ tracks: {} });
  // a Weaponsmith's clean heat at 90: two steps over a roll of Exceptional or better - a Masterwork every time
  m.raw.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, updated_at) VALUES (?, ?, 'smithing', ?, 'weaponsmith', 1)").run(m.mac.id, m.mac.character, xpForRank(90));
  const R = 'dagger:iron';
  for (const i of recipeById(R).inputs) m.give(i.key, i.n);
  const made = await m.s.call('/v1/prof/craft', { character: m.mac.character, rid: 'craft-plain01', recipe: R, clean: true, mint: MINT_VERSION, name: 'Mac' }, m.mac.secret);
  assert.deepEqual([made.body.ok, made.body.quality], [true, MASTERWORK], JSON.stringify(made.body));
  const claims = readProductRecord(made.body.pieces[0].record);
  assert.equal(claims.l, undefined, 'a plain craft\'s record names no lines');
  // a dagger of the crafts before gems: its record holds no gem either, so nothing but the lines can tell
  const older = { ...claims, g: undefined, x: undefined, z: undefined, v: MINT_V_MASTER, a: claims.a === 1 };
  const record = await mintProductRecord(older, await signingKey(m.s.env, subtle), { subtle, nowS: NOON });
  m.raw.prepare('UPDATE products SET record = ? WHERE provenance = ?').run(record, claims.p);
  const [plain] = mintPieces({ ...made.body, pieces: [{ ...made.body.pieces[0], record }] });
  assert.deepEqual((await judgeProducts(m.s.env.DB, judgeSave({ level: 10, goldPieces: 0, items: [plain] }).provenances)).findings, [], 'the dagger as made is lawful');
  const forged = { ...plain, rarity: 'legendary', affixes: [{ id: 'damage', value: 40 }, { id: 'stat', param: 'strength', value: 15 }, { id: 'elemental', param: 'frost', value: 10 }], enchantments: [], name: 'Dagger' };
  for (const k of ['reforged', 'reforges', 'honed', 'imprint', 'chaos']) delete forged[k];
  assert.deepEqual(itemFindings(forged), [], 'a Masterwork, three lines in the band: the item law cannot tell');
  const j = judgeSave({ level: 10, goldPieces: 0, items: [forged] });
  assert.equal(j.provenances[0].l, masterSignature(forged.affixes));
  assert.deepEqual((await judgeProducts(m.s.env.DB, j.provenances)).findings.map((f) => f.code), ['provenance'], 'its record names no Master\'s lines');
});

test('AUDIT HORIZONTAL B3 THE DECISION HOLDS THE RECIPE\'S GOODS AND ASKS THE RECIPE\'S OWN CRAFT: the catalysts alone make nothing (stores-short, nothing spent); a Smith at Master is no Outfitter - a leather cuirass asks Outfitting at Master, and an Outfitter at Master makes it (mutants: the goods unheld; the rank read off Smithing)', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const bare = await stand({ stores: { ...CATS } });
  const short = await bare.ask({ rid: 'mastr-000301', recipe: SWORD, gems: GEMS, lines: LINES, name: 'Mac' });
  assert.deepEqual([short.status, short.body.error], [409, 'stores-short'], 'no ingots, no sword');
  for (const [k, n] of Object.entries(CATS)) assert.equal(bare.held(k), n, `${k} unspent`);
  assert.equal(bare.raw.prepare('SELECT COUNT(*) AS n FROM prof_masters').get().n, 0);
  const LEATHER = 'leather-cuirass:hardened', gems = ['gem:perfect-diamond', 'gem:perfect-turquoise', 'gem:perfect-ruby'];
  const goods = goodsOf(LEATHER, gems);
  const smith = await stand({ stores: { ...goods, ...CATS } });
  const lines = ['armor', 'stat:agility', 'thorns'];
  assert.equal((await smith.ask({ rid: 'mastr-000302', recipe: LEATHER, gems, lines, name: 'Mac' })).body.error, 'prof-rank', 'Smithing 100 makes no leather');
  for (const [k, n] of Object.entries({ ...goods, ...CATS })) assert.equal(smith.held(k), n, `${k} unspent`);
  smith.raw.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, 'outfitting', ?, 1)").run(smith.mac.id, smith.mac.character, xpForRank(100));
  const made = await smith.ask({ rid: 'mastr-000303', recipe: LEATHER, gems, lines, name: 'Mac' });
  assert.equal(made.body.ok, true, JSON.stringify(made.body));
  assert.equal(made.body.track.profession, 'outfitting', 'the work answers its own craft\'s track');
});

test('AUDIT HORIZONTAL B5 A KEPT WORK ANSWERED PAST MIDNIGHT IS THE DAY BEFORE\'S: pressed at 23:59:50 and its answer lost, the book asks again after midnight - that answer leaves today\'s unmade, its card kept, and today\'s is made (mutant: any answer marks today made)', async (t) => {
  let now = utcDay(NOON) * 86_400 + 86_390;
  t.mock.method(Date, 'now', () => now * 1000);
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac');
  raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, 'smithing', xpForRank(100));
  for (const [k, n] of Object.entries({ ...swordGoods(), ...CATS })) raw.prepare('INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)').run(mac.id, mac.character, k, 'own', n * 2);
  let lose = false;
  const fetch = async (...a) => { const r = await s.fetch(...a); if (lose && String(a[0]).includes('/v1/prof/master')) throw new TypeError('Failed to fetch'); return r; };
  const door = accountProf({ fetch, storage: sessionStorageOf(SESSION_KEY, mac), waitMs: 0 });
  const book = createProfBook({ door, storage: memStorage(), character: () => mac.character, now: () => now * 1000, sleep: noWait });
  assert.equal((await book.refresh()).ok, true);
  lose = true;
  const kept = await book.craft(SWORD, { clean: false, name: 'Mac', gems: GEMS, master: LINES }, () => {});
  assert.deepEqual([kept.ok, kept.kept], [false, true], 'made, its answer lost: kept');
  lose = false;
  now += 20;
  assert.equal((await book.refresh({ force: true })).ok, true);
  assert.equal(book.state.master.made, false, 'a new day');
  const out = await book.settle(() => {}, (data) => mintPieces(data));
  assert.deepEqual(out.map((x) => [x.ok, x.data?.repeat, x.data?.day]), [[true, true, utcDay(now) - 1]], 'the day before\'s work, answered');
  assert.equal(book.state.master.made, false, 'today\'s still to make');
  assert.equal(book.state.master.last?.recipe, SWORD, 'its card kept');
  const today = await book.craft(SWORD, { clean: false, name: 'Mac', gems: GEMS, master: LINES }, () => {});
  assert.equal(today.ok, true, JSON.stringify(today));
  assert.equal(book.state.master.made, true, 'today\'s made');
});

test('the book puts a Master\'s gems and Pearls in as the service holds them: a carrying book asks where any origin makes up the count; three Pearls counted and one gem short is short before any ask', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  /** Mac at Jewelcrafting 100, the Stores given, and the real book carrying for a bag in an empty pack (scenes/world.js carryHands' shape). */
  const carrying = async (extra) => {
    const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
    const raw = s.env.DB._raw;
    const mac = await s.seated('Mac');
    raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, 'jewelcrafting', xpForRank(100));
    for (const [k, n, o = 'own'] of [['metal:platinum', 1], [HEARTWOOD.key, 2], [ARCANE_ESSENCE.key, MASTER_ESSENCE], [RING_GEMS[0], 1], [RING_GEMS[1], 1], ...extra]) raw.prepare('INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)').run(mac.id, mac.character, k, o, n);
    const e = { stats: { strength: 50 }, items: [setItemFields({ group: 'UselessItems2', templateIndex: BAG_TEMPLATE })], bagItems: [], goldPieces: 0 };
    const hands = {
      held: (k) => heldOf(e, k, { counter: false }), heldAll: (k) => heldOf(e, k), room: (k) => roomFor(e, k), mint: (k, n) => mintCarried(e, k, n),
      take: (k, n, id, order, counter = false) => takeCarried(e, k, n, id, order, { counter }), give: (k, n) => giveCarried(e, k, n),
      stamped: (id) => Object.hasOwn(bagTakesOf(e), id), unstamp: (id) => { delete e.bagTakes?.[id]; },
      stamps: () => Object.entries(bagTakesOf(e)).map(([id, x]) => ({ id, ...x })),
    };
    const book = createProfBook({ door: accountProf({ fetch: s.fetch, storage: sessionStorageOf(SESSION_KEY, mac) }), storage: memStorage(), character: () => mac.character, now: () => NOON * 1000, sleep: noWait, carry: hands });
    assert.equal((await book.refresh()).ok, true);
    assert.equal(book.carrying(), true);
    const pearlsLeft = () => Number(raw.prepare('SELECT COALESCE(SUM(qty), 0) AS n FROM prof_stores WHERE player = ? AND material = ?').get(mac.id, PEARL.key).n);
    return { raw, book, pearlsLeft };
  };
  const make = (who) => who.book.craft(RING, { clean: false, name: 'Mac', gems: RING_GEMS, master: RING_LINES }, () => {});
  const loose = await carrying([[PEARL.key, 2], [PEARL.key, 1, 'loose'], [RING_GEMS[2], 1, 'loose']]);
  const made = await make(loose);
  assert.equal(made.ok, true, JSON.stringify(made));
  assert.equal(loose.pearlsLeft(), 0, 'the loose one and the two counted');
  const noJade = await carrying([[PEARL.key, 3]]);
  const short = await make(noJade);
  assert.deepEqual([short.ok, short.error, short.material], [false, 'materials-short', RING_GEMS[2]], 'short before any ask');
  assert.equal(noJade.raw.prepare('SELECT COUNT(*) AS n FROM prof_masters').get().n, 0);
  assert.equal(noJade.pearlsLeft(), 3);
  const gilt = await carrying([[PEARL.key, 3, 'gold'], [RING_GEMS[2], 1, 'gold']]);
  const byGilt = await make(gilt);
  assert.equal(byGilt.ok, true, JSON.stringify(byGilt));
  assert.equal(gilt.pearlsLeft(), 0, 'Pearls bought with gold count where they stand');
});
