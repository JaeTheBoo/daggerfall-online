// The play tour, a bow come by in the field and shot at once: a fighter that never held a bow takes one and a quiver
// off a body the server granted, and its home puts them in its record at once (server/src/homeArrivals.js). The
// home's answer to the game server's next word asks the seat to read again, and the shots after are rolled on that
// bow. Then a bow bought at a weaponsmith's is the record's before the next room's seat reads it. A real home, a real
// stock and a real game server in this process; the stage hands the seat the home's record in place of the relay.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_EAST, CELL_EDGE_X, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, NAMES } from '../../tools/lib/playTour.mjs';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { standHome } from '../homeHarness.mjs';

const RAT = 0;
const P = 'aabbccddeeff0011';
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const isBow = (/** @type {any} */ it) => it?.group === 'Weapons' && (it.templateIndex === WEAPONS.Short_Bow || it.templateIndex === WEAPONS.Long_Bow);
const NO_BOW = /refused for no bow/;

/** The bot's own home, on the bot's own save, over the real stock; the seat's read of it as the relay would hand it. */
async function homeOf(/** @type {any} */ stage, /** @type {any} */ bot) {
  const H = await standHome('on', { ...JSON.parse(stage.saveOf(bot.ci)), goldPieces: 100_000 });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  H.env.GS_JUDGE_KEY = 'k'.repeat(32);
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  const player = H.home.held.player;
  let q = 0;
  /** The seat reads the home's record, as its welcome does: the stage holds it as the save the seat reads. */
  const read = async () => {
    const seat = stage.seat(bot);
    const r = await H.home._record(player, null, { n: seat.nonce, at: Date.now() });
    stage.setSave(bot.ci, r.save);
  };
  /** A pack frame as the bot's page asks it. */
  const pack = async (/** @type {any} */ frame) => {
    await H.send({ t: 'pack', q: ++q, ...frame });
    return H.ws.last('packed');
  };
  return { H, player, read, pack, next: () => ++q };
}

/** The bot looses `n` shafts at the held foe `key`, a shot's pace apart. Answers the shafts' records. */
async function shoots(/** @type {any} */ stage, /** @type {any} */ bot, /** @type {string} */ key, n) {
  const did = {};
  const from = bot.shots.size;
  bot.brain = PLAYS.ranger(() => key, did, { keep: 9 });
  await stage.until(() => (did.shot ?? 0) >= n, 400);
  bot.brain = null;
  await stage.tick(60);
  return [...bot.shots.values()].slice(from);
}

test('play tour: a bow and a quiver taken off a body are shot at once, on the server\'s roll, once the home has them', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const { H, read, pack } = await homeOf(stage, bot);
  await read();
  const here = bot.at();
  const rat = await heldFoe(stage, bot, { m: RAT, at: [here[0] - 14, here[1], here[2]], leads: 'stay' });
  const theirs = stage.serverFoe(CELL, rat.key);
  theirs.entity.maxHealth = theirs.entity.health = 5000;
  // the server grants the body's bow and quiver: its feed tells the home, and the page takes them in
  const bow = Object.assign(createWeapon(WEAPONS.Long_Bow, 2, () => 0.5), { uid: 'b0'.repeat(8) });
  const quiver = Object.assign(createWeapon(WEAPONS.Arrow, 0, () => 0.5), { stackCount: 30 });
  await H.home._events(P, [{ s: 1, ci: H.a.character, k: 'loot', gold: 0, item: bow }, { s: 2, ci: H.a.character, k: 'loot', gold: 0, item: quiver }]);
  bot.entity.items.push(structuredClone(bow), structuredClone(quiver));
  // the shot its page looses before the seat has read again is the old record's: no bow
  const early = await shoots(stage, bot, rat.key, 1);
  assert.ok(stage.linesOf(bot).some((l) => NO_BOW.test(l)), `before the read, no bow\n${story(stage, bot)}`);
  // that shaft is answered by nobody, as the server refused it: the audit at the end reads the ones after
  for (const [n, s] of bot.shots) if (early.includes(s)) bot.shots.delete(n);
  const rs = (await pack({ as: [{ i: U(1), k: 'find', it: bow }, { i: U(2), k: 'find', it: { ...quiver, stackCount: 1 }, n: 30 }] })).rs;
  assert.deepEqual(rs.map((r) => r.no), [undefined, undefined], JSON.stringify(rs));
  // the game server's next word to the home is answered with the ask to read again, which reaches the seat
  const rr = (await H.home._events(P, [])).rr;
  assert.equal(rr, stage.seat(bot).nonce);
  stage.setSave(bot.ci, (await H.home._record(H.home.held.player, null)).save);
  stage.gs.reread(bot.ci, rr);
  assert.ok(await stage.until(() => (stage.seat(bot).sheet?.items ?? []).some((it) => isBow(it) && it.uid === bow.uid), 50), 'the seat read the bow');
  const lines = stage.linesOf(bot).length;
  const late = await shoots(stage, bot, rat.key, 3);
  t.diagnostic(`before the read: ${early.length} shaft, ${early.filter((s) => s.verdict).length} rolled; after: ${late.length} shafts, ${late.filter((s) => s.verdict).length} rolled`);
  assert.ok(late.length >= 3 && late.every((s) => s.sent && s.verdict), `every shaft after the read was rolled\n${story(stage, bot)}`);
  assert.ok(!stage.linesOf(bot).slice(lines).some((l) => NO_BOW.test(l)), 'and none refused for want of a bow');
  honest(t, stage, { allow: [NO_BOW, /for no bow/] });
});

test('play tour: a bow bought at a weaponsmith\'s is in the record the next room\'s seat reads, and shoots there', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: [CELL_EDGE_X - 6, 0, CELL_HOME[2]] });
  const { H, read, pack } = await homeOf(stage, bot);
  await read();
  // a weaponsmith's shelf the home stocks today with a bow on it, and a General Store's arrows
  let bought = null;
  for (let n = 1; n <= 80 && !bought; n++) {
    const seat = `interior:m4646.${n}`;
    await H.home._seat(seat, true);
    await H.send({ t: 'roll', q: 9000 + n, s: [0, 1, 2].map((i) => ({ k: 'shelf', i, bt: BUILDING_TYPES.WeaponSmith })) });
    for (const [i, list] of (H.ws.last('rolled').ls ?? []).entries()) {
      const bow = list.find(isBow);
      if (bow && !bought) bought = { i, bow };
    }
    if (!bought) await H.home._seat(seat, false);
  }
  assert.ok(bought, 'a weaponsmith sells a bow today');
  const r = (await pack({ as: [{ i: U(1), k: 'find', it: { ...bought.bow, counterBought: true, counterPaid: 50 }, at: `shelf:${bought.i}`, pay: 50 }] })).rs[0];
  assert.ok(r.uid && r.cost > 0, JSON.stringify(r));
  await H.home._seat('interior:m4747.1', true);
  await H.send({ t: 'roll', q: 9999, s: [{ k: 'shelf', i: 0, bt: BUILDING_TYPES.GeneralStore }] });
  const arrows = H.ws.last('rolled').ls[0].find((/** @type {any} */ it) => it?.templateIndex === WEAPONS.Arrow);
  assert.ok(arrows, "a General Store's counter sells arrows");
  assert.equal((await pack({ as: [{ i: U(2), k: 'find', it: { ...arrows, stackCount: 1 }, n: 30, at: 'shelf:0', pay: 30 }] })).rs[0].most, 30);
  bot.entity.items.push({ ...bought.bow, uid: r.uid }, { ...arrows, stackCount: 30 });
  // the next room's seat reads the record the home holds now: the bow is in it, though no checkpoint came
  await read();
  await stage.move(bot, CELL_EAST);
  assert.ok((stage.seat(bot).sheet?.items ?? []).some((it) => isBow(it) && it.uid === r.uid), 'the seat over the edge holds the bow bought');
  const here = bot.at();
  const rat = await heldFoe(stage, bot, { m: RAT, at: [here[0] + 14, here[1], here[2]], leads: 'stay' });
  const theirs = stage.serverFoe(CELL_EAST, rat.key);
  theirs.entity.maxHealth = theirs.entity.health = 5000;
  const shafts = await shoots(stage, bot, rat.key, 3);
  assert.ok(shafts.length >= 3 && shafts.every((s) => s.sent && s.verdict), `every shaft was rolled\n${story(stage, bot)}`);
  assert.ok(!stage.linesOf(bot).some((l) => NO_BOW.test(l)), 'none refused for want of a bow');
  honest(t, stage);
});
