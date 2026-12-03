// The client's half of a streamed foe's spell. While the game server runs the room, a cast its stream names is drawn
// here and lands nothing: the server's `harm` lands it once. A client host's cast at this player is the spell itself.
// The dungeon's block for a puppet's cast is mounted from its source on a stub scope.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as acorn from 'acorn';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { gsRollsFoe } from '../../src/scenes/foeShaft.js';
import { castOneShot } from '../../src/scenes/gsMagicHost.js';
import { PLAYER_TARGET } from '../../src/characters/enemy/enemyTargets.js';

const D = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');

/** The dungeon's block that reads a puppet's streamed cast (`p.cast`). */
function castBlock() {
  let hit = null;
  (function walk(n) {
    if (!n || typeof n.type !== 'string' || hit) return;
    if (n.type === 'IfStatement' && D.slice(n.test.start, n.test.end) === 'p.cast != null') return void (hit = n);
    for (const v of Object.values(n)) if (Array.isArray(v)) v.forEach(walk); else if (v && typeof v.type === 'string') walk(v);
  })(acorn.parse(D, { ecmaVersion: 'latest', sourceType: 'module' }));
  assert.ok(hit, 'the dungeon reads a puppet\'s cast');
  return D.slice(hit.start, hit.end);
}
const SCOPE = ['p', 'f', '_foesFrom', 'isRoomFoe', 'gsRollsFoe', 'entityIsParalyzed', 'enemySpellIndices', 'spellsByIndex', 'castEnemySpell', 'castOneShot', 'magic', 'foeDeps', 'peerCandidate', 'lastPlayerFeet', 'lastPlayerHeight'];
const run = new Function(...SCOPE, castBlock());
const BOLT = { index: 7, element: 0, rangeType: 2 };
const PEER = { isPeer: true, id: 'peer0001', feet: [3, 0, 4], height: 1.8 };

/**
 * A missile cast the stream from `from` names for a puppet that hunts this player (or a peer, when not `mine`): the
 * spells this client cast and the missiles it drew. A foe not `shared` is one the room does not share.
 */
function streamedCast(from, { mine = true, shared = true } = {}) {
  const cast = [];
  const drawn = [];
  const f = { _ownFrom: null, _pupMine: mine, _pupTarget: mine ? 'self0001' : PEER.id, entity: { level: 5 }, ai: { feet: [0, 0, 4], height: 2 } };
  const p = { cast: BOLT.index };
  const magic = { spellVisual: (o) => drawn.push(o) };
  run(p, f, from, () => shared, gsRollsFoe, () => false, () => [BOLT.index], new Map([[BOLT.index, BOLT]]), (foe, spell, free) => cast.push([spell, free]), castOneShot, magic, { PLAYER_TARGET }, () => PEER, [0, 0, 0], 1.8);
  assert.equal(p.cast, null, 'the cast is read once');
  return { cast, drawn, f };
}

test('client: a server foe\'s cast at this player is drawn and lands nothing here; at a peer it is drawn at the peer', () => {
  const atMe = streamedCast(GS_FOE_OWNER);
  assert.deepEqual(atMe.cast, [], 'no spell of its own here: the server\'s harm lands it');
  assert.equal(atMe.drawn.length, 1, 'its missile drawn');
  assert.deepEqual([atMe.drawn[0].element, atMe.drawn[0].rangeType, atMe.drawn[0].casterFoe], [0, 2, atMe.f]);
  assert.equal(atMe.f._castPending, true, 'and its one-shot plays');
  const atPeer = streamedCast(GS_FOE_OWNER, { mine: false });
  assert.deepEqual(atPeer.cast, []);
  assert.equal(atPeer.drawn.length, 1, 'a cast at a peer is drawn too');
  assert.ok(atPeer.drawn[0].dir[0] > 0.9, 'toward the peer');
});

test('client: a client host\'s cast at this player, or one at a foe the room does not share, is the spell here', () => {
  for (const [from, shared] of [['host0001', true], [GS_FOE_OWNER, false]]) {
    const { cast, drawn } = streamedCast(from, { shared });
    assert.deepEqual(cast, [[BOLT, true]], `${from}: its spell, free`);
    assert.equal(drawn.length, 0, `${from}: nothing drawn beside it`);
  }
  const { cast, drawn } = streamedCast('host0001', { mine: false });
  assert.deepEqual([cast.length, drawn.length], [0, 0], 'a client host\'s cast at a peer is its one-shot alone');
});
