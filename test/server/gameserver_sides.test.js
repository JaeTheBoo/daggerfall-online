// A foe a spawner or a quest set on a side that is not its kind's own (a treasure's undead guards, a quest's turned
// foe): its page names the side in its ask (`sd`, an index among the teams) and the server's copy stands on it, its
// team alone, as the page's own SetEnemyTeam sets it. A side changes whom a held foe fights, never what it is worth;
// the players' ally's side is an ally's ask alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsStand, GS_STAND_SIDES, GS_STAND_SIDE_ALLY } from '../../src/net/gsWire.js';
import { MOBILE_TEAMS } from '../../src/characters/enemy/enemyTargets.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { standMark } from '../../src/net/standGrant.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const ORC = 7;
const UNDEAD = MOBILE_TEAMS.indexOf('Undead');
const seatAt = (pos) => ({ rid: 'rid-a', account: 'acct-a', name: 'a', level: 10, sheet: null, shadow: { anchored: true, motor: { pos: [...pos] } }, send: () => {}, sent: [] });

test('sides: the wire names a side by its index among the teams, never the players\' ally\'s, and never on an ally', () => {
  assert.equal(GS_STAND_SIDES, MOBILE_TEAMS.length);
  assert.equal(MOBILE_TEAMS[GS_STAND_SIDE_ALLY], 'PlayerAlly');
  const base = { t: 'stand', n: 1, m: ORC, p: [1, 2, 3], ld: 1 };
  assert.equal(readGsStand({ ...base, sd: UNDEAD }).side, UNDEAD);
  assert.equal(standMark(readGsStand({ ...base, sd: UNDEAD })), null, 'no grant: a side is worth nothing');
  for (const bad of [{ sd: GS_STAND_SIDE_ALLY }, { sd: GS_STAND_SIDES }, { sd: -1 }, { sd: 1.5 }, { al: 1, sd: UNDEAD }]) assert.equal(readGsStand({ ...base, ...bad }), null, JSON.stringify(bad));
});

test('sides: the server\'s copy of a foe stood on a side stands on it, its kind\'s own copy kept', { skip: !files }, async () => {
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m131233'), log: () => {} });
  await foes.stand(5);
  const spot = [...foes.foes[0].ai.feet];
  const guard = await foes.askStand(seatAt(spot), readGsStand({ t: 'stand', n: 4, m: ORC, p: spot, ld: 1, sd: UNDEAD }), 1000).stood;
  assert.equal(guard.entity.team, 'Undead');
  assert.equal(guard.entity.mobileTeam ?? ENEMY_BASICS[ORC].team, ENEMY_BASICS[ORC].team, 'its kind\'s own copy kept');
  const plain = await foes.askStand(seatAt(spot), readGsStand({ t: 'stand', n: 5, m: ORC, p: spot, ld: 1 }), 1000).stood;
  assert.equal(plain.entity.team, ENEMY_BASICS[ORC].team);
});

test('sides: a dungeon\'s stand at a level its page named takes no scaling, and its side alone stands it on that side', { skip: !files }, async () => {
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m131233'), log: () => {} });
  await foes.stand(5);
  const spot = [...foes.foes[0].ai.feet];
  const guard = await foes.askStand(seatAt(spot), readGsStand({ t: 'stand', n: 4, m: ORC, p: spot, ld: 1, lv: 9, sd: UNDEAD }), 1000).stood;
  assert.equal(guard?.entity.team, 'Undead');
  assert.equal(guard.rec.street?.dungeon, null, 'no scaling for a named level');
  assert.equal(guard.rec.street?.side, UNDEAD, 'the side is carried as the build it was asked with');
});
