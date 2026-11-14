// What the server lands of a held foe's spell its leading page tells (`fcast`, game-server/src/heldCasts.js), and of a
// rider's charge into a held foe (`charge`, game-server/src/seatCharge.js): each from what the server holds itself.
// The spell is its own copy's, spent off its magicka, paced, landed on each held foe in its sphere; the charge is the
// seat's own sheet's roll, once a foe, where the seat's trail went faster than its feet and passed the foe.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsAllyBlow, readGsFoeCast, readGsCharge, GS_FOE_CAST_ON_MAX } from '../../src/net/gsWire.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { SeatTrail } from '../../game-server/src/seatLag.js';
import { stockSheet } from '../../game-server/src/character.js';
import { CAST_BANK } from '../../game-server/src/spells.js';
import { CHARGE_SLACK_M, CHARGE_PACE_SLACK } from '../../game-server/src/seatCharge.js';
import { RR_TRAMPLE_REACH } from '../../src/systems/roleplayRealism/rrRidingHost.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { EXPLOSION_RADIUS } from '../../src/systems/spellcast.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const ORC = 7;
const SHAMAN = 21;
const FIRE_STORM = 25;
const HERE = [40000, 12, 90000];

const seatAt = (pos, account) => {
  const shadow = new FieldBody({});
  shadow.push({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
  shadow.step(0);
  const sent = [];
  return { rid: `rid-${account}`, account, name: account, level: 7, sheet: stockSheet(), shadow, trail: new SeatTrail(), send: (f) => sent.push(f), sent };
};
const ask = (n, t, x, more = {}) => ({ n, t, p: [HERE[0] + x, HERE[1], HERE[2]], y: null, gender: 'unspecified', passive: false, led: true, ...more });
async function room() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  return foes;
}
const tough = (f, hp = 5000) => {
  f.entity.maxHealth = f.entity.health = hp;
  return f;
};

test('gs wire: a companion’s blow names a shaft or a spell, never both; a foe’s cast names the held foes it met, or that it turned back; a charge names its foe', () => {
  const ally = { t: 'ally', i: 3, xs: 1, n: 1, m: 144, f: [1, 2, 3] };
  assert.equal(readGsAllyBlow({ ...ally, sh: 1 }).sh, true);
  assert.equal(readGsAllyBlow({ ...ally, sp: FIRE_STORM }).sp, FIRE_STORM);
  for (const bad of [{ sh: 1, sp: 1 }, { sh: 0 }, { sp: -1 }, { sp: 1.5 }]) assert.equal(readGsAllyBlow({ ...ally, ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [4, 5] }), { i: 3, sp: FIRE_STORM, on: [4, 5] });
  assert.equal(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [], rf: 1 }).rf, true);
  const many = Array.from({ length: GS_FOE_CAST_ON_MAX + 1 }, (_, k) => k + 10);
  for (const bad of [{ on: [3] }, { on: [4, 4] }, { on: [4], rf: 1 }, { on: many }, { on: [0] }, { sp: -1 }, { i: 0 }, { on: 'x' }, { rf: 2, on: [] }])
    assert.equal(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [4], ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsCharge({ t: 'charge', i: 9 }), { i: 9 });
  for (const bad of [{ i: 0 }, { i: -1 }, { i: 1.5 }, {}]) assert.equal(readGsCharge({ t: 'charge', ...bad }), null, JSON.stringify(bad));
});

test('gs foe cast: a held ally shaman’s Fire Storm lands from the server’s copy on each held foe in its sphere, its asker’s blow; a far one, another seat’s word, a spell it lacks, an empty pool or a cast too quick land nothing', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  const other = seatAt(HERE, 'acct-2');
  const shaman = (await foes.askStand(seat, ask(1, SHAMAN, 1, { ally: true }), 1000).stood);
  const near = tough(await foes.askStand(seat, ask(2, ORC, 3), 1000).stood);
  const far = tough(await foes.askStand(seat, ask(3, ORC, 3 + EXPLOSION_RADIUS + 8), 1000).stood);
  assert.ok(shaman.entity.spells?.some((s) => s.index === FIRE_STORM), 'the server’s copy casts Fire Storm');
  const lacks = [14, 20, 29, 0, 1, 2, 3].find((sp) => !shaman.entity.spells.some((s) => s.index === sp));
  shaman.entity.magicka = shaman.entity.maxMagicka = 10_000;
  const cast = { i: shaman.i, sp: FIRE_STORM, on: [near.i, far.i] };
  assert.equal(foes.foeCast(other, cast, 1100), null, 'only the page that leads the caster says what it cast');
  assert.equal(foes.foeCast(seat, { ...cast, sp: lacks }, 1100), null, 'a spell its copy does not cast');
  // a cast may be saved against: a storm a few seconds apart comes through
  let at = 1100;
  for (let k = 0; k < 12 && near.entity.health === 5000; k++, at += 3000) assert.equal(foes.foeCast(seat, cast, at), 1, 'one held foe in its sphere');
  assert.ok(near.entity.health < 5000, 'the near orc took the storm');
  assert.equal(far.entity.health, 5000, 'the far one is outside it');
  assert.ok(shaman.entity.magicka < 10_000, 'spent off the server’s copy');
  // it is paced as a seat's casts are
  let landed = 0;
  for (let k = 0; k < CAST_BANK + 2; k++) if (foes.foeCast(seat, cast, at + 60_000) != null) landed++;
  assert.ok(landed < CAST_BANK + 2, `a bank of casts, not a flood (${landed})`);
  shaman.entity.magicka = 0;
  assert.equal(foes.foeCast(seat, cast, at + 120_000), null, 'no magicka, no cast');
  // the storm that fells a foe on the other side is its asker's kill
  shaman.entity.magicka = 10_000;
  near.entity.health = 1;
  for (let k = 0; k < 12 && !near.dead; k++) foes.foeCast(seat, cast, at + 180_000 + k * 3000);
  assert.deepEqual([near.dead, near.killedBy], [true, seat]);
  assert.ok(foes.seats.get(other).refused >= 1, 'a word refused is counted on its seat');
});

test('gs foe cast: a spell turned back lands on its caster only where the server sees a ward on the seat', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  const shaman = tough(await foes.askStand(seat, ask(1, SHAMAN, 6), 1000).stood);
  shaman.entity.magicka = 10_000;
  assert.equal(foes.foeCast(seat, { i: shaman.i, sp: FIRE_STORM, on: [], rf: true }, 1100), null, 'no Spell Reflection the server sees');
  assert.equal(shaman.entity.health, 5000);
});

test('gs charge: a rider’s charge is the seat’s sheet’s roll, once a foe, where its trail outran its feet and passed the foe; on foot or far off it is refused', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  seat.shadow.anchored = true;
  const orc = tough(await foes.askStand(seat, ask(1, ORC, 1), 1000).stood);
  const off = tough(await foes.askStand(seat, ask(2, ORC, 40), 1000).stood);
  const foot = paceOfSheet(seat.sheet).foot;
  const run = (pace, from = 2000) => {
    for (let k = 0; k <= 8; k++) seat.trail.note(from + k * 100, [HERE[0] - 4 + (pace * k) / 10, HERE[1], HERE[2]]);
    seat.shadow.motor.pos = [HERE[0] - 4 + (pace * 8) / 10, HERE[1], HERE[2]];
  };
  run(foot * 0.9);
  assert.equal(foes.charge(seat, { i: orc.i }, 2800), null, 'no faster than its feet: no mount explains it');
  assert.equal(orc.entity.health, 5000);
  run(foot * CHARGE_PACE_SLACK * 1.4, 4000);
  assert.equal(foes.charge(seat, { i: off.i }, 4800), null, `nowhere near (${RR_TRAMPLE_REACH + CHARGE_SLACK_M} m)`);
  const dealt = foes.charge(seat, { i: orc.i }, 4800);
  assert.ok(orc.entity.health < 5000, `the charge landed (${dealt})`);
  assert.equal(orc.charged, true);
  const after = orc.entity.health;
  assert.equal(foes.charge(seat, { i: orc.i }, 4850), null, 'once a foe');
  assert.equal(orc.entity.health, after);
  assert.equal(foes.seats.get(seat).refused, 3);
});
