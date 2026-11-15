// A held foe's spell on itself, a Heal among them (`fcast` with `me`, game-server/src/heldCasts.js): its leading page
// tells it, and the server lands it on its own copy from the spells that copy holds, spent off its magicka and paced
// as any of its casts. So the health a heal gives a held foe is the server's, which its page then takes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsFoeCast } from '../../src/net/gsWire.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { SeatTrail } from '../../game-server/src/seatLag.js';
import { stockSheet } from '../../game-server/src/character.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const SHAMAN = 21;
const HEAL = 64;
const FIRE_STORM = 25;
const HERE = [40000, 12, 90000];
const seatAt = (account) => {
  const shadow = new FieldBody({});
  shadow.push({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...HERE], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
  shadow.step(0);
  return { rid: `rid-${account}`, account, name: account, level: 7, sheet: stockSheet(), shadow, trail: new SeatTrail(), send: () => {}, sent: [] };
};

test('self heal: the wire names a spell its caster cast on itself, with no other foe and turned off nobody', () => {
  assert.deepEqual(readGsFoeCast({ t: 'fcast', i: 3, sp: HEAL, on: [], me: 1 }), { i: 3, sp: HEAL, on: [], me: true });
  assert.equal(readGsFoeCast({ t: 'fcast', i: 3, sp: HEAL, on: [] }).me, undefined);
  for (const bad of [{ me: 2 }, { me: 1, on: [4] }, { me: 1, rf: 1 }]) assert.equal(readGsFoeCast({ t: 'fcast', i: 3, sp: HEAL, on: [], ...bad }), null, JSON.stringify(bad));
});

test('self heal: a held foe’s Heal on itself lands on the server’s copy, from its own spells and magicka; another seat’s word, a spell at another and one it lacks land nothing', { skip }, async () => {
  const foes = new RoomFoes({ level: fieldLevel(files, 'world:12,27'), log: () => {} });
  await foes.stand(5);
  const seat = seatAt('acct-1');
  const shaman = await foes.askStand(seat, { n: 1, t: SHAMAN, p: [HERE[0] + 6, HERE[1], HERE[2]], y: null, gender: 'unspecified', passive: false, led: true }, 1000).stood;
  const heal = foes.spells.book.get(HEAL);
  assert.equal(heal.rangeType, 0, 'Heal is its caster’s alone');
  const lacked = !shaman.entity.spells.some((s) => s.index === HEAL);
  const cast = { i: shaman.i, sp: HEAL, on: [], me: true };
  if (lacked) assert.equal(foes.foeCast(seat, cast, 1100), null, 'a spell its copy does not hold');
  if (lacked) shaman.entity.spells.push(heal);
  shaman.entity.maxHealth = 500;
  shaman.entity.health = 100;
  shaman.entity.magicka = shaman.entity.maxMagicka = 10_000;
  assert.equal(foes.foeCast(seatAt('acct-2'), cast, 1200), null, 'only the page that leads it says it');
  assert.equal(foes.foeCast(seat, { ...cast, sp: FIRE_STORM }, 1300), null, 'a spell at others is no spell on itself');
  assert.equal(shaman.entity.health, 100);
  assert.equal(foes.foeCast(seat, cast, 1400), 1);
  assert.ok(shaman.entity.health > 100 && shaman.entity.health <= 500, `healed by the server’s roll: ${shaman.entity.health}`);
  assert.ok(shaman.entity.magicka < 10_000, 'spent off its copy');
});
