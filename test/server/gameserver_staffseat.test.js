// A staff seat under room workers (game-server/src/pool.js joinOf): the main thread reads the token and hands a
// worker what the seat is; the token's glyphs must be among it, or no seat a worker holds is ever staff: its staff
// word (a heal, a god mode) is refused and its teleport is a placement with no cause.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { createRoomPool, JOIN } from '../../game-server/src/pool.js';
import { isStaff } from '../../src/net/staffCommands.js';
import { PlaceCauses } from '../../game-server/src/placeCause.js';

const WHO = { s: 'acct-staff', n: 'Aedra', rc: 1, ci: `r${'d'.repeat(20)}`, lv: 3, cl: 2 };
const turn = () => new Promise((r) => setTimeout(r, 20));

/** A pool of two stand-in workers that keep what they are posted, `[kind, id, payload]` each. */
function standIns(t) {
  const workers = [];
  const pool = createRoomPool({
    count: 2,
    log: () => {},
    reportMs: 1e9,
    onEvent: () => {},
    start: () => {
      const w = Object.assign(new EventEmitter(), { got: [], postMessage: (q) => { for (let i = 0; i < q.length; i += 3) w.got.push(q.slice(i, i + 3)); }, terminate: async () => {} });
      workers.push(w);
      return w;
    },
  });
  t.after(() => pool.close());
  const join = (who) => pool.join({ ws: { close() {} }, room: 'world:12,13', who, hello: { tok: 't' } });
  const joined = () => workers.flatMap((w) => w.got).filter(([kind]) => kind === JOIN).map(([, , payload]) => payload.who);
  return { join, joined };
}

test('staff seat: a worker is handed the token\'s glyphs, so a staff member is staff on whichever thread holds the room', async (t) => {
  const { join, joined } = standIns(t);
  join({ ...WHO, g: ['sprout', 'dev'] });
  join({ ...WHO, s: 'acct-plain', ci: `r${'e'.repeat(20)}`, g: ['sprout'] });
  join({ ...WHO, s: 'acct-bare', ci: `r${'f'.repeat(20)}` });
  await turn();
  const whos = joined();
  assert.equal(whos.length, 3);
  const by = (s) => whos.find((w) => w.s === s);
  assert.deepEqual(by('acct-staff').g, ['sprout', 'dev']);
  assert.equal(isStaff(by('acct-staff').g), true, 'the worker reads the seat as staff');
  assert.equal(isStaff(by('acct-plain').g), false);
  assert.equal(Object.hasOwn(by('acct-bare'), 'g'), false, 'a token with no glyphs hands none on');
  assert.equal(isStaff(by('acct-bare').g), false);
  // what a seat is otherwise goes as it did
  assert.deepEqual([by('acct-staff').n, by('acct-staff').rc, by('acct-staff').ci, by('acct-staff').lv, by('acct-staff').cl], [WHO.n, 1, WHO.ci, 3, 2]);
});

test('staff seat: a staff member\'s long placement has a cause, and nobody else\'s has for the saying', () => {
  const far = [300, 0, 300];
  assert.equal(new PlaceCauses({ staff: isStaff(['dev']) }).of(far, 0, 1000), 'staff');
  assert.equal(new PlaceCauses({ staff: isStaff(['sprout']) }).of(far, 0, 1000), null);
  assert.equal(new PlaceCauses({ staff: isStaff(undefined) }).of(far, 0, 1000), null);
});
