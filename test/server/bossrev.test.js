// A character's home tells the boss rooms that read its record each new revision (server/src/bossRev.js), and the
// room's door reads the record again only then (server/src/bossDoor.js). Here a real home, a room's door over it and
// the game server's bridge stand in one process: a piece sold stops landing with the next blow after the home's
// change; a piece drawn since the save lands after one read; stale swings at one revision read the home once; a star
// taken or given back, which no save carries, counts in the fight.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossAnswer, BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { createBossBlows } from '../../game-server/src/bossBlows.js';
import { createBossDoor, BOSS_REC_FRESH_MS } from '../../server/src/bossDoor.js';
import { bossRecordOf, bossRevInternal, bossRevOf, bossRoomRead, bossRevTell, bossRevsOf, bossSeatOf, BOSS_ROOMS_MOST, BOSS_REVS_MOST, BOSS_REV_PATH } from '../../server/src/bossRev.js';
import { askHome } from '../../server/src/characterHome.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { FIRM_RESPEC_GOLD } from '../../src/net/firmament/firmamentLaw.js';
import { GS_REC_REV_RE } from '../../src/net/realm/charHome.js';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { skyWith } from '../../tools/lib/playSky.mjs';
import { skew, standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const WARDEN = { k: 'b', b: 'ruhn' };
const ROOM = 'gate:1.0';
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const settle = () => new Promise((r) => setTimeout(r, 30));
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;

/** A court (courtOf) of a fighter whose save holds `pack`. */
const court = async (pack) => courtOf(JSON.parse(await characterSave(ARENA2, { name: 'Drew', kit: { pack } })));
/**
 * A home holding the character of `save`, the gate court's room that seats it, the room's door over the real home and
 * the game server's bridge. Counts the door's reads of the home. The door's clock is `clock.ms`.
 */
async function courtOf(save) {
  const H = await standHome(null, save, { name: 'Drew' });
  const ci = H.a.character;
  const room = { _reals: () => [[{}, { ci, key: ROOM, ly: 0 }]] };
  const told = [];
  H.env.ROOMS = {
    idFromName: (name) => name,
    // the home's other asks of rooms (the hub's, a chat's) are none of this court's
    get: (name) => ({ fetch: (req) => (new URL(req.url).pathname === BOSS_REV_PATH ? (told.push(name), bossRevInternal(room, req)) : new Response('{}', { status: 404 })) }),
  };
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(9) });
  const post = async (_env, body) => readBossAnswer(JSON.parse(JSON.stringify(await boss.answer(readBossAsk(JSON.parse(body))))));
  const seen = { reads: 0 };
  const home = (env, id, ask) => (seen.reads++, askHome(H.env, id, ask));
  const clock = { ms: 1_000_000 };
  const door = createBossDoor({ env: {}, room, f: ROOM, post, home, now: () => clock.ms, log: () => {} });
  const s = H.home.held.player;
  const blow = (at, extra = {}) => door.blow({ s, ci, r: BOSS_KINDS.Melee, t: WARDEN, at, ...extra });
  /** The page saves its kit as `items` (a checkpoint), and the home's tell reaches the room. */
  const saved = async (items) => {
    await H.checkpoint({ ...H.kept(), items });
    await settle();
  };
  return { H, ci, room, told, door, seen, clock, blow, saved };
}

const quiet = async (fn) => {
  const keep = console.log;
  console.log = () => {};
  try {
    return await fn();
  } finally {
    console.log = keep;
  }
};

test('a piece sold: its home tells the court its new revision, and the next blow with it lands nothing, on one read (mutants: the home tells none; the door reads on no tell; the room keeps none)', { skip: NO_DATA }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 10);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  await quiet(async () => {
    const dagger = createWeapon(WEAPONS.Dagger, 3, () => 0.5);
    const c = await court([dagger]);
    const hw = [dagger.templateIndex, dagger.material];
    assert.ok((await c.blow(10_000, { hw })) > 0, 'the dagger the record holds lands');
    assert.ok((await c.blow(11_000, { hw })) > 0, 'and again');
    assert.equal(c.seen.reads, 1, 'one read while nothing moved');
    // sold: the page's save holds no dagger, a second later on the door's clock
    c.clock.ms += 1000;
    await c.saved(c.H.kept().items.filter((it) => it.templateIndex !== dagger.templateIndex));
    assert.deepEqual(c.told, [ROOM], 'the home told the court that read it, once');
    assert.equal(bossRevsOf(c.room).get(c.ci), c.H.home.rev.rev, 'the court keeps the revision told');
    assert.equal(await c.blow(12_000, { hw }), 0, 'the sold dagger lands nothing with the next blow');
    assert.equal(c.seen.reads, 2, 'on one read');
    assert.equal(await c.blow(13_000, { hw }), 0, 'nor after');
    assert.equal(c.seen.reads, 2, 'and no more reads');
    // a save that moves nothing the game server reads tells nothing again
    await c.saved(c.H.kept().items);
    assert.deepEqual(c.told, [ROOM], 'no new revision, no tell');
  });
});

test('a piece drawn since the save: a blow before the save lands nothing and reads nothing more; once the home tells the save, the next lands after one read (mutants: the door reads on no tell)', { skip: NO_DATA }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 10);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  await quiet(async () => {
    const dagger = createWeapon(WEAPONS.Dagger, 3, () => 0.5);
    const c = await court([]);
    const hw = [dagger.templateIndex, dagger.material];
    assert.ok((await c.blow(10_000)) > 0, 'the bare hand lands');
    assert.equal(await c.blow(11_000, { hw }), 0, 'a dagger no record holds lands nothing');
    assert.equal(c.seen.reads, 1, 'and its stale mark reads nothing: the home told no change');
    await c.saved([...c.H.kept().items, dagger]);
    assert.ok((await c.blow(12_000, { hw })) > 0, 'the dagger saved since lands');
    assert.equal(c.seen.reads, 2, 'after one read');
  });
});

test('stale swings at one revision read the home once; past the safety net\'s time, once more (mutants: the stale blow reads each time; the net never reads)', { skip: NO_DATA }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 10);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  await quiet(async () => {
    const c = await court([]);
    const hw = [WEAPONS.Claymore, 6];
    let landed = 0;
    for (let i = 0; i < 40; i++) {
      landed += await c.blow(10_000 + i * 500, { hw });
      c.clock.ms += 500;
    }
    assert.deepEqual([landed, c.seen.reads], [0, 1], '40 stale swings over 20 s: nothing landed, one read');
    c.clock.ms += BOSS_REC_FRESH_MS;
    await c.blow(40_000, { hw });
    await c.blow(40_500, { hw });
    assert.equal(c.seen.reads, 2, 'a tell lost is caught once by the safety net, not once a blow');
  });
});

test('a star taken in the fight and a respec: the home reads its sky again for the court, tells it a new revision under the same save, and the next blow is rolled under that sky', async (t) => {
  /** The sky each blow is rolled under. @type {(string | null)[]} */
  const under = [];
  registerFormulaOverride('calculateAttackDamage', (attacker) => (under.push(attacker.skyFirm ?? null), 10));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  await quiet(async () => {
    const c = await courtOf({ ...snapshotPlayer(playerEntity), goldPieces: FIRM_RESPEC_GOLD + 500 });
    const { S, a, home, ws } = c.H;
    S.env.FIRMAMENT_OPEN = 'on';
    await c.blow(10_000);
    await settle();
    const save = home.held.save;

    const firm = skyWith([['weaponDmg', 1]]);
    S.env.DB._raw.prepare('INSERT INTO firmament (player, char_id, tree, updated_at) VALUES (?, ?, ?, 1)').run(a.id, a.character, firm);
    await c.blow(13_000);
    assert.deepEqual([under, c.seen.reads, c.told], [[null, null], 1, []], 'the star taken: nothing told yet, and no read');
    // the safety net's read, a minute after the home last asked for the sky
    skew.ms += 61_000;
    c.clock.ms += BOSS_REC_FRESH_MS;
    await c.blow(16_000);
    await settle();
    assert.equal(home.held.firm, firm, 'that read has the home read its sky again');
    assert.deepEqual([home.held.save, c.told], [save, [ROOM]], 'which moved no save, and is told');
    await c.blow(19_000);
    assert.deepEqual([under.at(-1), c.seen.reads], [firm, 3], 'the next blow is rolled under the star');
    await c.blow(22_000);
    assert.deepEqual([under.at(-1), c.seen.reads], [firm, 3], 'and those after, on no more reads');

    await c.H.send({ t: 'lend', n: 1 });
    const { lease, seq } = ws.last('lent');
    const respec = await S.call('/v1/firmament/respec', { character: a.character, rid: 'firm-000001', realm: { id: a.character, lease, seq } }, a.secret);
    assert.equal(respec.status, 200, JSON.stringify(respec.body));
    await c.H.send({ t: 'acted', n: 1, seq: respec.body.realm.seq });
    await settle();
    await c.blow(25_000);
    assert.equal(under.at(-1), null, 'the stars given back count no more with the next blow');
  });
});

test('the revision a court keeps covers the save and the sky: either moved is a new one, handed with its save; the same two hand none', async () => {
  const SAVE_REV = 'a'.repeat(32);
  const [plain, starred, other] = await Promise.all([null, 'sky-1', 'sky-2'].map((firm) => bossRevOf(SAVE_REV, firm)));
  assert.equal(plain, SAVE_REV, 'no sky: the save\'s own');
  assert.equal(new Set([plain, starred, other, await bossRevOf('b'.repeat(32), 'sky-1')]).size, 4);
  assert.match(starred, GS_REC_REV_RE, 'a revision the bridge reads');
  const answer = { held: true, seq: 4, rev: SAVE_REV, save: '{}', firm: 'sky-1' };
  assert.deepEqual(await bossRecordOf(answer, SAVE_REV), { ...answer, rev: starred }, 'the save the court holds, under another sky');
  assert.deepEqual(await bossRecordOf(answer, starred), { held: true, seq: 4, rev: starred, firm: 'sky-1' }, 'both held: no save is sent');
  assert.deepEqual(await bossRecordOf({ held: false }, starred), { held: false });
});

test('the room\'s keeping and the home\'s: each bounded, a revision told only where it moved, a malformed tell refused', async () => {
  const room = {};
  const tell = (body) => bossRevInternal(room, new Request(`https://relay.internal${BOSS_REV_PATH}`, { method: 'POST', body: JSON.stringify(body) }));
  assert.equal((await tell({ ci: CI(1), rev: 'a1' })).status, 200);
  assert.equal(bossRevsOf(room).get(CI(1)), 'a1');
  for (const bad of [{ ci: 'nobody', rev: 'a1' }, { ci: CI(1), rev: '' }, { ci: CI(1), rev: 'x'.repeat(65) }, { ci: CI(1) }]) assert.equal((await tell(bad)).status, 400, JSON.stringify(bad));
  for (let i = 2; i < BOSS_REVS_MOST + 10; i++) await tell({ ci: CI(i), rev: 'r' });
  assert.equal(bossRevsOf(room).size, BOSS_REVS_MOST, 'a room keeps its most');
  assert.equal(bossRevsOf(room).has(CI(1)), false, 'the oldest let go');

  /** @type {Map<string, any>} */
  const rooms = new Map();
  bossRoomRead(rooms, ['gate:1.0', 0], { held: false });
  bossRoomRead(rooms, ['bad key', 0], { held: true, rev: 'a' });
  bossRoomRead(rooms, null, { held: true, rev: 'a' });
  assert.equal(rooms.size, 0, 'no record, a bad key or no room: nothing kept');
  for (let i = 0; i < BOSS_ROOMS_MOST + 2; i++) bossRoomRead(rooms, [`eg:${i}`, i % 2 ? 3 : 0], { held: true, rev: 'a' });
  assert.equal(rooms.size, BOSS_ROOMS_MOST);
  assert.ok(rooms.has(`eg:${BOSS_ROOMS_MOST + 1}#3`), 'a layer is named with its room');
  const sent = [];
  const send = async (_env, wr, ly, body) => sent.push([wr, ly, body.rev]);
  bossRevTell({}, rooms, CI(1), 'a', send);
  bossRevTell({}, rooms, CI(1), 'b', send);
  bossRevTell({}, rooms, CI(1), 'b', send);
  await settle();
  assert.deepEqual(sent.map((x) => x[2]), Array(BOSS_ROOMS_MOST).fill('b'), 'each room told the new revision once, none the one it read');
  assert.deepEqual(bossSeatOf({ _reals: () => [[{}, { ci: CI(1), key: 'eg:3', ly: '2' }]] }, CI(1)), ['eg:3', 2]);
  assert.equal(bossSeatOf({ _reals: () => [[{}, { ci: CI(2), key: 'eg:3' }]] }, CI(1)), null, 'no socket of it');
});
