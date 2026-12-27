// A page's own number on a held foe (game-server/src/ledFoes.js ledDeclared): the page names why it tells one that is
// no shaft or spell of its player's (net/gsWire.js GS_TOLD_WHY, gsToldWhy), and GS_DECLARED says what a told number
// meets: `log`, it stands and is logged with its kind; `refuse`, it stands only where the server backs it with what it
// holds itself (game-server/src/ledTold.js). Its plumbing: the start's word, a worker's setup, and the beta stack's step.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readGsHit, GS_TOLD_WHY, gsToldWhy, gsToldWhyPart } from '../../src/net/gsWire.js';
import { ledDeclared, setDeclared, DECLARED_MODES } from '../../game-server/src/ledFoes.js';
import { declaredFromEnv } from '../../game-server/src/gameServer.js';
import { noteLedHeight, ledDropSeen, fallDamage, FALL_SEEN_MS } from '../../game-server/src/ledTold.js';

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
  return { lines, landed, key: 'world:12,27', log: (l) => lines.push(l), _refuse: (_seat, s) => ((s.refused = (s.refused ?? 0) + 1), null), _land: (f, _seat, d) => (landed.push(d), d) };
}
const tally = () => ({ bank: { n: 100, at: 0 }, landed: 0 });

test('declared: under log every number stands and is logged with its kind; under refuse a number stands only where the server backs it, whatever reason it names', (t) => {
  t.after(() => setDeclared('log'));
  const seat = { name: 'Mirelle', account: 'acct-1' };
  const f = { i: 3, led: true, ai: { feet: [0, 0, 0] }, entity: { health: 40 } };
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
  for (const wy of GS_TOLD_WHY) assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 2, wy }, 1002), null, wy);
  assert.deepEqual([s.refused, s.declared, room.landed], [2 + GS_TOLD_WHY.length, undefined, []]);
  assert.equal(room.lines[0], 'declared: Mirelle in world:12,27 told 20 on led foe 3 as its own spell: refused');
  assert.equal(room.lines[2], 'declared: Mirelle in world:12,27 told 2 on led foe 3 as spell (round): refused');
});

test('declared: under refuse a fall stands as the drop the server saw, never more than told, and spends it; a quest’s kill stands on its own asker’s quest foe', (t) => {
  t.after(() => setDeclared('log'));
  setDeclared('refuse');
  const seat = { name: 'Mirelle', account: 'acct-1' };
  const f = { i: 3, led: true, ai: { feet: [0, 12, 0] }, entity: { health: 40 } };
  const room = roomOf();
  const s = tally();
  noteLedHeight(f, 1000);
  f.ai.feet[1] = 2;
  noteLedHeight(f, 1500);
  assert.equal(ledDropSeen(f, 1500), 10);
  assert.equal(fallDamage(10), 25);
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 30, wy: 'world', fl: 1 }, 1600), 25, 'the fall the server saw');
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 30, wy: 'world', fl: 1 }, 1700), null, 'the drop is spent');
  f.ai.feet[1] = 12;
  noteLedHeight(f, 2000);
  f.ai.feet[1] = 2;
  noteLedHeight(f, 2400);
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 6, wy: 'world', fl: 1 }, 2500), 6, 'a smaller fall told is taken at its word');
  f.ai.feet[1] = 12;
  noteLedHeight(f, 3000);
  f.ai.feet[1] = 2;
  noteLedHeight(f, 3100);
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 25, wy: 'world', fl: 1 }, 3100 + FALL_SEEN_MS + 1), null, 'a drop past the window is not seen');
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 25, wy: 'foe', fl: 1 }, 3200), null, 'a fall is the world’s');
  f.asker = 'acct-1';
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 40, wy: 'world', qk: 1 }, 3300), null, 'its own foe, but no quest’s');
  Object.assign(f, { quest: true, asker: 'acct-2' });
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 40, wy: 'world', qk: 1 }, 3400), null, 'another account’s quest');
  f.asker = 'acct-1';
  assert.equal(ledDeclared(room, f, seat, s, { kind: 'spell', dmg: 1, wy: 'world', qk: 1 }, 3500), 40, 'its own quest’s kill takes the whole health');
  assert.deepEqual(room.landed, [25, 6, 40]);
  assert.ok(room.lines.includes('declared: Mirelle in world:12,27 told 30 on led foe 3 as spell (world): stands as the fall it saw, 25'));
  assert.ok(room.lines.includes('declared: Mirelle in world:12,27 told 1 on led foe 3 as spell (world): stands as its quest’s kill'));
  for (const bad of [{ fl: 2 }, { qk: 0 }, { fl: true }]) assert.equal(readGsHit({ t: 'hit', i: 2, xs: 1, kind: 'spell', dmg: 4, wy: 3, ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsHit({ t: 'hit', i: 2, xs: 1, kind: 'spell', dmg: 4, wy: 3, fl: 1 }).fl, 1);
  assert.deepEqual(readGsHit({ t: 'hit', i: 2, xs: 1, kind: 'spell', dmg: 4, wy: 3, qk: 1 }).qk, 1);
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
  const script = readFileSync(new URL('../../infra/realm/realm-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const lines = script.split('\n');
  assert.ok(lines.includes('GS_DECLARED=${GS_DECLARED:-}'), 'unset unless said');
  assert.ok(lines.includes("case \"$GS_DECLARED\" in '' | log | refuse) ;; *) echo \"GS_DECLARED is log or refuse, not $GS_DECLARED\"; exit 1 ;; esac"));
  assert.match(script, /\nif \[ -n "\$GS_DECLARED" \]; then\n {2}sudo -u dfo -H env F="\$REALM_DIR\/secrets\/gs\.env" GS_DECLARED="\$GS_DECLARED" bash -euo pipefail -c 'sed -i "\/\^GS_DECLARED=\/d" "\$F"; printf "GS_DECLARED=%s\\n" "\$GS_DECLARED" >> "\$F"'\nfi\n/);
  // the stack's own paths: the realm's secrets, where the heredoc writes the game server's file
  assert.ok(script.includes('. "$APP/infra/realm/realm.sh"') && script.includes('mkdir -p "$REALM_DIR/state" "$REALM_DIR/secrets" "$REALM_DIR/run"'));
});
