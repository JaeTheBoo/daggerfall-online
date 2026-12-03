// A room at an inn, played through: a realm character says hello in the inn's room of the real relay, its real home
// hears the seat, and the room it asks for is judged by the real judge and paid for. Before it sits there the home
// refuses the act as asked away from its place (`seat`), which the page says as "You must be there to do that."
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { fakeRoom } from '../fakeRoom.mjs';
import { standHome } from '../homeHarness.mjs';

const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
// the judge with the game's files, as the game server stands it: it reads the inn off the seat the home names
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
/** The real judge behind a home's environment, as the relay reaches the game server's. */
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
const hex = (n) => n.toString(16).padStart(16, '0');

test('an inn played through: the home refuses a room until the relay seats the character in the inn, then rents it and takes the gold', { skip }, async () => {
  // a save the judge reads: a whole character, with gold for the room
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 5000, items: [] });
  const H = await standHome('log', snapshotPlayer(sheet));
  withJudge(H.env);
  // the inn as the owner's page keyed it: a town's building in the packs' layout
  const m = 233992630;
  const b = 266;
  const key = `interior:m${m}.${b + 3 * 0x1000000}`;
  const rent = async (n) => {
    await H.send({ t: 'do', n, k: 'rentRoom', a: { m, b, d: 1, q: 10, k: 0, i: hex(n) } });
    await settle();
    return H.ws.all('did').find((f) => f.n === n);
  };
  // on the road: a cell's seat is all the home holds, as a page that walked up to the town
  const town = fakeRoom(`town:m${m}`, { vars: { CHAR_HOME: 'on', VAULT_KEY: H.env.VAULT_KEY, CHARACTERS: H.env.CHARACTERS } });
  const outside = town.connect();
  await town.hello(outside, 'peer-0001', null, { lv: 10, tokenSub: H.a.id, rc: 1, ci: H.a.character });
  await settle();
  assert.deepEqual(H.home.held.owned.rooms, [`town:m${m}`], 'the home hears the town');
  const away = await rent(1);
  assert.deepEqual([away.ok, away.why], [false, 'seat'], 'no room is rented from the street');
  const gold = H.kept().goldPieces;
  // through the inn's door: the relay's room for the building takes the page in, then hears its hello
  const inn = fakeRoom(key, { vars: { CHAR_HOME: 'on', VAULT_KEY: H.env.VAULT_KEY, CHARACTERS: H.env.CHARACTERS } });
  const inside = inn.connect();
  await inn.hello(inside, 'peer-0001', null, { lv: 10, tokenSub: H.a.id, rc: 1, ci: H.a.character });
  await town.drop(outside);
  await settle();
  assert.deepEqual(H.home.held.owned.rooms, [key], 'the home holds the inn, and the town no more');
  const did = await rent(2);
  assert.equal(did.ok, true, JSON.stringify(did));
  const after = H.kept();
  assert.ok(after.goldPieces < gold, `the room is paid for: ${gold} to ${after.goldPieces}`);
  assert.equal((after.rentedRooms ?? []).length, 1, 'and the character holds it');
  // out of the door again: the home lets the inn go, and a room is refused once more
  await inn.drop(inside);
  await settle();
  assert.deepEqual(H.home.held.owned.rooms, []);
});
