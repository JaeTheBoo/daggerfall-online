// GS_STAND_FAR (game-server/src/ledFoes.js): a foe a page asks for past LED_STAND_M of its asker's body is refused by
// default, as it was, and stays the page's own, so its fight and its gold have no proof. Under `log` it is stood, so
// the fight and its spoils are the server's, and the log says how far off its spot was. This file runs under `log`;
// test/server/gameserver_field.test.js holds the default.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';

// the law is read once, as the server's modules load: it is set before any of them is imported
process.env.GS_STAND_FAR = 'log';
const { STAND_FAR, STAND_FAR_LAWS, standFarFromEnv, ledStandRefusal, ledStandOff, LED_STAND_M } = await import('../../game-server/src/ledFoes.js');
const { RoomFoes } = await import('../../game-server/src/foes.js');
const { FieldBody } = await import('../../game-server/src/fieldBody.js');
const { loadGameFiles, fieldLevel } = await import('../../game-server/src/levels.js');

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const HERE = [40000, 12, 90000];
const batch = (pos) => ({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
const seatAt = (pos) => {
  const sent = [];
  const shadow = new FieldBody({});
  shadow.push(batch(pos));
  shadow.step(0);
  return { rid: 'rid-a', account: 'acct-a', name: 'Ann', level: 7, sheet: null, shadow, send: (f) => sent.push(f), sent };
};
const ask = (n, p) => ({ n, t: 0, p: [...p], y: null, gender: 'unspecified', passive: false });

test('stand far: the law is refuse unless named, and log lets a spot past the reach stand', () => {
  assert.deepEqual([STAND_FAR, [...STAND_FAR_LAWS]], ['log', ['refuse', 'log']]);
  assert.deepEqual([standFarFromEnv(undefined), standFarFromEnv(''), standFarFromEnv('refuse'), standFarFromEnv('log')], ['refuse', 'refuse', 'refuse', 'log']);
  assert.throws(() => standFarFromEnv('on'), /GS_STAND_FAR must be one of refuse, log/);
  const body = [0, 10, 0];
  const far = { p: [LED_STAND_M + 60, 14, 0] };
  const near = { p: [LED_STAND_M - 60, 14, 0] };
  assert.deepEqual(ledStandOff(body, far), { off: LED_STAND_M + 60, up: 4, far: true });
  assert.equal(ledStandOff(body, near).far, false);
  assert.deepEqual([ledStandRefusal(body, far, 'refuse'), ledStandRefusal(body, far, 'log'), ledStandRefusal(body, near, 'refuse')], ['too far from the asker', null, null]);
  // the stack script takes the name, refuses any other word, and writes it for the game server only when named
  const script = readFileSync(new URL('../../infra/realm/realm-stack.sh', import.meta.url), 'utf8');
  assert.ok(script.split('\n').includes('GS_STAND_FAR=${GS_STAND_FAR:-}'), 'unset unless the caller says');
  assert.ok(script.includes("case \"$GS_STAND_FAR\" in '' | refuse | log) ;; *) echo \"GS_STAND_FAR is refuse or log, not $GS_STAND_FAR\"; exit 1 ;; esac"));
  const write = script.split('\n').filter((l) => l.includes('GS_STAND_FAR') && l.includes('gs.env'));
  assert.equal(write.length, 1);
  assert.ok(script.includes(`if [ -n "$GS_STAND_FAR" ]; then\n${write[0]}\nfi`), 'only when named');
});

test('stand far: under log a foe asked for past the reach is stood and held, and the log says how far off it was', { skip }, async () => {
  const lines = [];
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: (l) => lines.push(l) });
  await foes.stand(5);
  const seat = seatAt(HERE);
  const spot = [HERE[0] + LED_STAND_M + 150, HERE[1] + 3, HERE[2]];
  const answer = foes.askStand(seat, ask(1, spot), 1000);
  assert.equal(answer.refused ?? null, null, 'not refused');
  const foe = await answer.stood;
  assert.ok(foe && foe.led && foe.i === 1, 'the server holds it');
  assert.deepEqual([...foe.ai.feet], spot, 'where its page put it');
  assert.deepEqual(seat.sent, [{ t: 'stood', n: 1, i: 1 }]);
  assert.deepEqual(lines.filter((l) => l.startsWith('stand: ')), [`stand: Ann in ${CELL} asked for a 0, ${LED_STAND_M + 150} m off and 3 m up: stood past the ${LED_STAND_M} m of its asker's reach, 1 so far`]);
  // a second one inside the gap is counted and not said again; a near one says nothing
  await foes.askStand(seat, ask(2, [spot[0] + 5, spot[1], spot[2]]), 1100).stood;
  await foes.askStand(seat, ask(3, [HERE[0] + 2, HERE[1], HERE[2]]), 1200).stood;
  assert.equal(lines.filter((l) => l.startsWith('stand: ')).length, 1);
  assert.deepEqual(seat.sent.map((f) => [f.t, f.n, !!f.i]), [['stood', 1, true], ['stood', 2, true], ['stood', 3, true]], 'each is held');
});
