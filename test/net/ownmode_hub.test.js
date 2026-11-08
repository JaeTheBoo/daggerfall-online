// The homes' modes as a relay setting, through real rooms: a developer says `ownMode` at the hub, the hub takes only
// modes the homes read in full (src/net/realm/ownedFields.js ownModeRefusal), and answers them to every room that asks.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { RELAY_INTERNAL_CFG, parseRelayCfgCommand } from '../../src/net/relayCfg.js';
import { ownModesOf } from '../../src/net/realm/ownedFields.js';

const quiet = async (fn) => {
  const w = console.warn,
    l = console.log;
  console.warn = () => {};
  console.log = () => {};
  try {
    return await fn();
  } finally {
    console.warn = w;
    console.log = l;
  }
};

test('own mode: a developer sets it at the hub, the hub refuses a mode no home reads, and answers what it took', async () => {
  assert.deepEqual(parseRelayCfgCommand('ownmode gold:measure'), { cmd: 'relay', k: 'ownMode', v: 'gold:measure' });
  const realNow = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  try {
    await quiet(async () => {
      const W = fakeRooms({ now: () => clock });
      const H = W.room('chat:world');
      const ws = H.connect();
      clock += 300;
      await H.hello(ws, 'dev-0001', null, { glyphs: ['dev'] });
      const say = async (k, v) => {
        clock += 5000;
        await H.raw(ws, JSON.stringify({ t: 'cfg', k, v }));
        return ws.sent.filter((f) => f.t === 'cfg').at(-1);
      };
      assert.match((await say('ownMode', 'enforce')).error, /^ownMode is page or measure/);
      assert.match((await say('ownMode', 'coins:measure')).error, /^ownMode is page or measure/);
      const v = 'gold:measure,items:measure';
      assert.deepEqual(await say('ownMode', v), { t: 'cfg', k: 'ownMode', v });
      const cfg = await (await H.room.fetch(new Request(`https://relay.internal${RELAY_INTERNAL_CFG}`))).json();
      assert.equal(cfg.ownMode, v);
      assert.deepEqual(ownModesOf(cfg.ownMode), {
        gold: 'measure',
        items: 'measure',
        skills: 'page',
        level: 'page',
        spells: 'page',
        standing: 'page',
      });
    });
  } finally {
    Date.now = realNow;
  }
});
