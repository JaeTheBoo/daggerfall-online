// A page's own number on a held foe (game-server/src/ledFoes.js ledDeclared): the page names why it tells one that is
// no shaft or spell of its player's (net/gsWire.js GS_TOLD_WHY, gsToldWhy), and GS_DECLARED says what one that names
// no reason meets: `log`, it stands and is logged with its kind; `refuse`, it is refused, since the server rolls the
// seat's own shafts and spells itself. Its plumbing: the start's word, a worker's setup, and the beta stack's step.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readGsHit, GS_TOLD_WHY, gsToldWhy, gsToldWhyPart } from '../../src/net/gsWire.js';
import { ledDeclared, setDeclared, DECLARED_MODES } from '../../game-server/src/ledFoes.js';
import { declaredFromEnv } from '../../game-server/src/gameServer.js';

test('declared: the page names why it tells a number that is no shaft or spell of its player’s own, and the wire reads it', () => {
  const striker = { entity: {} };
  const cases = [
    ['spell', { fromPlayer: true, peer: false, round: false }, null, null],
    ['arrow', { fromPlayer: true, peer: false, round: false }, null, null],
    ['spell', { fromPlayer: true, peer: false, round: true }, null, 'round'],
    ['melee', { fromPlayer: true, peer: true, round: false }, null, 'mate'],
    ['melee', { fromPlayer: false, peer: false, round: false }, striker, 'foe'],
    ['melee', { fromPlayer: false, peer: false, round: false }, null, 'world'],
    ['melee', null, null, 'world'],
    ['melee', { fromPlayer: true, peer: false, round: false }, null, 'other'],
  ];
  for (const [kind, how, by, why] of cases) assert.equal(gsToldWhy(kind, how, by), why, `${kind} ${JSON.stringify(how)}`);
  assert.deepEqual(gsToldWhyPart('spell', { fromPlayer: true }), {}, 'the player’s own spell names none: the frame is as it was');
  assert.deepEqual(gsToldWhyPart('melee', null), { wy: GS_TOLD_WHY.indexOf('world') });
  for (const [k, name] of GS_TOLD_WHY.entries()) assert.equal(readGsHit({ t: 'hit', i: 2, xs: 1, kind: 'spell', dmg: 4, wy: k }).wy, name);
  assert.equal(readGsHit({ t: 'hit', i: 2, xs: 1, kind: 'spell', dmg: 4 }).wy, undefined);
  for (const wy of [GS_TOLD_WHY.length, -1, 0.5, 'fall']) assert.equal(readGsHit({ t: 'hit', i: 2, xs: 1, kind: 'spell', dmg: 4, wy }), null, String(wy));
});

/** A room of led foes as the declared number reads it: its log, its refusal and its landing. */
function roomOf() {
  const lines = [];
  const landed = [];
  return { lines, landed, key: 'world:12,27', log: (l) => lines.push(l), _refuse: (s) => ((s.refused = (s.refused ?? 0) + 1), null), _land: (f, _seat, d) => (landed.push(d), d) };
}
const tally = () => ({ bank: { n: 100, at: 0 }, landed: 0 });

test('declared: under log every number stands and is logged with its kind; under refuse the seat’s own shaft or spell is refused, and a number with a reason stands', (t) => {
  t.after(() => setDeclared('log'));
  const seat = { name: 'Mirelle' };
  const f = { i: 3, led: true };
  assert.deepEqual(DECLARED_MODES, ['log', 'refuse']);
  assert.equal(setDeclared(undefined), 'log', 'unset is log');
  let room = roomOf();
  let s = tally();
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 20 }, 1000), 20);
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 6, wy: 'world' }, 1001), 6);
  assert.deepEqual(room.lines, ['declared: Mirelle in world:12,27 told 20 on led foe 3 as its own spell: stands', 'declared: Mirelle in world:12,27 told 6 on led foe 3 as spell (world): stands']);
  assert.equal(s.declared, 26);
  assert.equal(setDeclared('refuse'), 'refuse');
  room = roomOf();
  s = tally();
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 20 }, 1000), null, 'its own spell');
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'arrow', dmg: 9 }, 1001), null, 'its own shaft');
  for (const wy of GS_TOLD_WHY) assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 2, wy }, 1002), 2, wy);
  assert.deepEqual([s.refused, s.declared, room.landed], [2, 2 * GS_TOLD_WHY.length, GS_TOLD_WHY.map(() => 2)]);
  assert.equal(room.lines[0], 'declared: Mirelle in world:12,27 told 20 on led foe 3 as its own spell: refused');
});

test('declared: only the seat’s own number ends its concealments, its shaft or spell or its own blow of another kind; a round, a mate’s, a foe’s and the world’s end nothing', () => {
  const seat = { name: 'Mirelle' };
  const f = { i: 3, led: true };
  const room = roomOf();
  let unveiled = 0;
  room.spells = { magic: { targetOf: () => (unveiled++, null) } };
  const s = tally();
  ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 5 }, 1000);
  ledDeclared(room, f, seat, s, { kind: 'melee', dmg: 5, wy: 'other' }, 1001);
  assert.equal(unveiled, 2, 'its own');
  for (const wy of ['round', 'mate', 'foe', 'world']) ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 5, wy }, 1002);
  assert.equal(unveiled, 2, 'no one else’s');
});

test('declared: GS_DECLARED is log or refuse, log when unset, and the beta stack writes it only when named', () => {
  assert.deepEqual([declaredFromEnv(undefined), declaredFromEnv(''), declaredFromEnv('log'), declaredFromEnv('refuse')], ['log', 'log', 'log', 'refuse']);
  assert.throws(() => declaredFromEnv('on'), /GS_DECLARED must be one of log, refuse/);
  const script = readFileSync(new URL('../../infra/beta/beta-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const lines = script.split('\n');
  assert.ok(lines.includes('GS_DECLARED=${GS_DECLARED:-}'), 'unset unless said');
  assert.ok(lines.includes("case \"$GS_DECLARED\" in '' | log | refuse) ;; *) echo \"GS_DECLARED is log or refuse, not $GS_DECLARED\"; exit 1 ;; esac"));
  assert.match(script, /\nif \[ -n "\$GS_DECLARED" \]; then\n {2}sudo -u dfo -H env GS_DECLARED="\$GS_DECLARED" bash -euo pipefail -c 'sed -i "\/\^GS_DECLARED=\/d" \/srv\/dfo\/beta\/secrets\/gs\.env; printf "GS_DECLARED=%s\\n" "\$GS_DECLARED" >> \/srv\/dfo\/beta\/secrets\/gs\.env'\nfi\n/);
  // the stack's own paths: the secrets the heredoc writes the game server's file into
  assert.ok(script.includes('BETA=/srv/dfo/beta'));
});
