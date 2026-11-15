// A foe that is no elite but carries boss traits (a hold's captain where no elite stands, a mini boss whose stand drew
// them): its page names the traits in its ask (`bt` without `z`), and the server builds it wearing them
// (restEncounters.js, dungeon/foeMarks.js wearStreetMarks), at an elite's most. Traits harden a foe and pay nothing,
// so they need no grant.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsStand } from '../../src/net/gsWire.js';
import { standMark } from '../../src/net/standGrant.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const RAT = 0;
const seatAt = (pos) => ({ rid: 'rid-a', account: 'acct-a', name: 'a', sheet: null, shadow: { anchored: true, motor: { pos: [...pos] } }, send: () => {}, sent: [] });
async function room() {
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m131233'), log: () => {} });
  await foes.stand(5);
  return foes;
}

test('plain traits: a foe that is no elite stands on the server with the traits its page named, at an elite\'s most, and needs no grant', { skip: !files }, async () => {
  const foes = await room();
  const spot = [...foes.foes[0].ai.feet];
  const ask = readGsStand({ t: 'stand', n: 4, m: RAT, p: spot, bt: 5 });
  assert.equal(standMark(ask), null, 'no mark a grant gives');
  const foe = await foes.askStand(seatAt(spot), ask, 1000).stood;
  assert.ok(foe, 'stood');
  assert.deepEqual(foe.entity.bossTraits, ['warded'], 'the first of the two it named: an elite carries one');
  assert.notEqual(foe.entity.eliteFoe, true, 'and no elite for it');
  const bare = await foes.askStand(seatAt(spot), readGsStand({ t: 'stand', n: 5, m: RAT, p: spot }), 1000).stood;
  assert.equal(bare.entity.bossTraits, undefined, 'a plain ask: none');
});

test('plain traits: a mini boss stands with the traits its elite stand drew, over its own health', { skip: !files }, async () => {
  const foes = await room();
  const spot = [...foes.foes[0].ai.feet];
  const foe = await foes.askStand(seatAt(spot), readGsStand({ t: 'stand', n: 4, m: RAT, p: spot, sb: 1, hp: 900, bt: 2 }), 1000).stood;
  assert.ok(foe?.entity.staffBoss, 'a mini boss');
  assert.deepEqual(foe.entity.bossTraits, ['flameproof']);
  assert.ok(foe.entity.maxHealth >= 900);
});
