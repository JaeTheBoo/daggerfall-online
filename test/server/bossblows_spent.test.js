// A piece's wear a big boss's cast spends under BOSS_BLOWS=server reaching the character's home as it is spent
// (game-server/src/bossBlows.js, the `spent` own event, src/net/realm/pieceBook.js wearSpent): the bridge tells each
// fall of a wand's wear, the feed carries it, and the home holds the page's next save to it. An honest page that wore
// its wand as the server did saves the same wear once; a page that kept it whole is set back; a wand worn out in a
// fight is worn out at the home; a spend the feed told twice is the same word.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { createBossBlows } from '../../game-server/src/bossBlows.js';
import { createHomeFeed } from '../../game-server/src/homeFeed.js';
import { BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { ownEventValid, applyOwn, OWN_EVENT_KINDS } from '../../src/net/realm/ownedFields.js';
import { wearSpent, pieceBookOf } from '../../src/net/realm/pieceBook.js';
import { DURABILITY_LOSS_ON_USE } from '../../src/systems/enchantments.js';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { SPELL } from '../../tools/lib/playKinds.mjs';
import { standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const WARDEN = { k: 'b', b: 'ruhn' };
const WAND = '00000000000000a1';
const P = '0011223344556677';
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);

test('the law: a spent event names a piece by its id and only a fall of its wear; it moves no value of the copy (mutants: the kind; the fall)', () => {
  const ev = { ci: CI(1), k: 'spent', u: WAND, c: 15, w: 5 };
  assert.ok(OWN_EVENT_KINDS.includes('spent'));
  assert.equal(ownEventValid(ev), true);
  for (const bad of [{ u: 'x' }, { w: 15 }, { w: 20 }, { w: -1 }, { c: 1.5 }]) assert.equal(ownEventValid({ ...ev, ...bad }), false, JSON.stringify(bad));
  const own = { gold: { c: 0 }, items: {}, skills: { uses: [] }, seen: { kills: 0, deaths: 0 } };
  assert.deepEqual([applyOwn(own, ev), own.items], [[], {}], 'no group of the copy moves');
});

test('the piece book: the server\'s fall is told wear; a piece held more worn keeps its wear; a piece mended past the server\'s count keeps it; told twice, the same (mutants: more worn; mended; the entry)', () => {
  const was = { uid: WAND, currentCondition: 15, maxCondition: 100 };
  const told = (book) => pieceBookOf(book)?.wr ?? [];
  assert.deepEqual(told(wearSpent(null, was, { u: WAND, c: 15, w: 5 })), [[WAND, 5, 0]]);
  const twice = wearSpent(wearSpent(null, was, { u: WAND, c: 15, w: 5 }), was, { u: WAND, c: 15, w: 5 });
  assert.deepEqual(told(twice), [[WAND, 5, 0]], 'told twice: once');
  assert.deepEqual(told(wearSpent({ wr: [[WAND, 3, 4]] }, was, { u: WAND, c: 15, w: 5 })), [[WAND, 3, 4]], 'the page told it more worn: kept');
  assert.deepEqual(told(wearSpent({ wr: [[WAND, 60, 4]] }, was, { u: WAND, c: 15, w: 5 })), [[WAND, 60, 4]], 'mended since the server read it: kept');
  assert.deepEqual(told(wearSpent(null, null, { u: WAND, c: 15, w: 5 })), [], 'a piece the home does not hold');
});

test('the bridge: each cast from a wand tells its home the wear it spent, its record\'s wear and the wear left, down to none; a cast refused tells nothing (mutants: the use; the event)', { skip: NO_DATA }, async () => {
  const fighter = JSON.parse(await characterSave(ARENA2, { name: 'wand', kind: 'fighter', level: 10, kit: { wand: SPELL.wizardsFire } }));
  const place = fighter.items.findIndex((it) => it?.name === 'Wand');
  Object.assign(fighter.items[place], { currentCondition: 15, uid: WAND });
  const told = [];
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(7), onEvent: (ev) => told.push(ev) });
  await boss.answer({ f: 't', saves: [{ ci: CI(3), rev: REV(3), save: JSON.stringify(fighter), firm: null }], blows: [], hurts: [] });
  for (let i = 0; i < 5; i++) await boss.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: CI(3), r: BOSS_KINDS.Spell, t: WARDEN, at: 4_000_000 + i * 3000, it: { p: place, s: SPELL.wizardsFire } }], hurts: [] });
  const left = 15 - DURABILITY_LOSS_ON_USE;
  assert.deepEqual(told, [{ ci: CI(3), k: 'spent', u: WAND, c: 15, w: left }, { ci: CI(3), k: 'spent', u: WAND, c: 15, w: Math.max(0, left - DURABILITY_LOSS_ON_USE) }]);
  assert.ok(told.every(ownEventValid), 'each one the law takes');
  // a piece with no id tells nothing: the home could not name it
  delete fighter.items[place].uid;
  const quiet = [];
  const nameless = createBossBlows({ arena2: ARENA2, rolls: seeded(7), onEvent: (ev) => quiet.push(ev) });
  await nameless.answer({ f: 't', saves: [{ ci: CI(4), rev: REV(4), save: JSON.stringify(fighter), firm: null }], blows: [{ q: 0, s: 'a', ci: CI(4), r: BOSS_KINDS.Spell, t: WARDEN, at: 4_000_000, it: { p: place, s: SPELL.wizardsFire } }], hurts: [] });
  assert.deepEqual(quiet, []);
});

test('the feed carries a spent event whole to the homes (mutants: the wire)', async () => {
  const { privateKey } = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const bodies = [];
  const feed = createHomeFeed({
    url: 'https://relay',
    key: privateKey,
    audience: 'beta',
    fetch: async (_url, init) => {
      bodies.push(JSON.parse(new TextDecoder().decode(init.body)));
      return new Response(JSON.stringify({ ok: true, applied: 1 }));
    },
    log: () => {},
    waitMs: 5,
    reportMs: 0,
  });
  try {
    feed.push({ ci: CI(5), k: 'spent', u: WAND, c: 15, w: 5 });
    for (let i = 0; i < 200 && !bodies.length; i++) await new Promise((res) => setTimeout(res, 5));
    const sent = JSON.stringify(bodies[0]);
    assert.ok(sent.includes(`"u":"${WAND}","c":15,"w":5`), sent);
  } finally {
    await feed.close();
  }
});

/** A wand of wear 15 held by a home under `claims on`, and its first save as the home holds it. */
async function wandHome() {
  const wand = { group: 'Weapons', templateIndex: 120, material: 1, currentCondition: 15, maxCondition: 100, stackCount: 1, uid: WAND };
  const H = await standHome('on', { items: [wand] });
  const spent = (s, w) => H.home._events(P, [{ s, ci: H.a.character, k: 'spent', u: WAND, c: 15, w }]);
  const page = (c) => ({ ...H.kept(), items: H.kept().items.map((it) => (it.uid === WAND ? { ...it, currentCondition: c } : it)) });
  const wearOf = (save) => save.items.find((it) => it.uid === WAND)?.currentCondition;
  return { H, spent, page, wearOf };
}

test('at the home: an honest page that wore its wand as the server did saves that wear once; a page that kept it whole is set back; a wand worn out in a fight is worn out at the home; the feed told twice applies once (mutants: the home lays it; held to it)', async () => {
  const quiet = console.log;
  console.log = () => {};
  try {
    const honest = await wandHome();
    await honest.spent(1, 5);
    let after = await honest.H.checkpoint(honest.page(5));
    assert.equal(honest.wearOf(after), 5, 'the honest page\'s wear, once');
    assert.deepEqual(Object.keys(honest.H.home.held.flags ?? {}), [], 'and nothing flagged');
    // the next save: the wear stands, the server's word spent
    after = await honest.H.checkpoint(honest.page(5));
    assert.equal(honest.wearOf(after), 5, 'not taken twice');

    const cheat = await wandHome();
    await cheat.spent(1, 5);
    after = await cheat.H.checkpoint(cheat.page(15));
    assert.equal(cheat.wearOf(after), 5, 'a page that kept its wand whole is set back');
    assert.equal(cheat.H.home.held.flags?.['item-wear'], 1, 'and counted');

    const out = await wandHome();
    await out.spent(1, 5);
    await out.spent(2, 0);
    after = await out.H.checkpoint(out.page(15));
    assert.equal(out.wearOf(after), 0, 'worn out in the fight, worn out at the home');

    const twice = await wandHome();
    const first = await twice.spent(1, 5);
    const again = await twice.spent(1, 5);
    assert.deepEqual([first.applied, again.applied], [1, 0], 'the same sequence applied once');
    after = await twice.H.checkpoint(twice.page(5));
    assert.equal(twice.wearOf(after), 5, 'its wear spent once');
  } finally {
    console.log = quiet;
  }
});
