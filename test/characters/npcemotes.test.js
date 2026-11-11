// A STANDING PERSON'S GESTURES: who they are read off their mark and their clothes; a greeting as the player comes near,
// once a while; their work's gestures now and then while the player is about; carried on their actor's pose, so their
// body plays them; and a figure set down by a player left as it stands.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ROLE_EMOTES, NPC_EMOTE, emoteRoleOf, stepNpcEmotes } from '../../src/characters/npcEmotes.js';
import { EMOTES, emoteOfCode } from '../../src/characters/bodyMotion/emotes.js';
import { personLook, personActor } from '../../src/characters/peopleBodies.js';
import { npcShown } from '../../src/characters/npcBodies.js';
import { markKindOf } from '../../src/scenes/npcMarksHost.js';
import { RACES } from '../../src/systems/races.js';
import { GENDERS } from '../../src/characters/nameHelper.js';
import { SOCIAL_GROUPS, GUILD_GROUPS, FACTION_TYPES } from '../../src/formats/factionFile.js';

test('EMOTES who a person is: the quest\'s first, then their room - a tavern\'s keeper, a bank\'s, a smithy\'s, a shop\'s - then their clothes\' role; no role, no gestures (mutants: the quest read last; the tavern a shop; a figure given gestures)', () => {
  assert.equal(emoteRoleOf({ _mwRole: 'merchant', _mwMark: 'quest', _mwMarkService: 'tavern' }), 'quest');
  assert.equal(emoteRoleOf({ _mwRole: 'merchant', _mwMarkService: 'tavern' }), 'innkeeper');
  assert.equal(emoteRoleOf({ _mwRole: 'merchant', _mwMarkService: 'banking' }), 'banker');
  assert.equal(emoteRoleOf({ _mwRole: 'merchant', _mwMarkService: 'repair' }), 'smith');
  assert.equal(emoteRoleOf({ _mwRole: 'merchant', _mwMarkService: 'sell' }), 'shopkeeper');
  assert.equal(emoteRoleOf({ _mwRole: 'merchant' }), 'shopkeeper', 'a merchant with the marks unread');
  for (const r of ['priest', 'mage', 'knight', 'fighter', 'noble', 'rogue', 'scholar', 'commoner']) assert.equal(emoteRoleOf({ _mwRole: r }), r);
  assert.equal(emoteRoleOf({ _mwRole: 'stranger' }), 'commoner');
  assert.equal(emoteRoleOf({}), null);
  assert.equal(emoteRoleOf(null), null);
});

test('EMOTES every role greets and works with gestures the body has, none of them a hold - a person never kneels for good (mutants: a role\'s gesture missing from the table)', () => {
  for (const [role, t] of Object.entries(ROLE_EMOTES)) {
    assert.ok(t.greet.length && t.idle.length, role);
    for (const n of [...t.greet, ...t.idle]) {
      assert.ok(Object.hasOwn(EMOTES, n), `${role}: ${n}`);
      assert.equal(EMOTES[n].hold, false, `${role}: ${n} ends by itself`);
    }
  }
  assert.ok(ROLE_EMOTES.innkeeper.idle.includes('wipe') && ROLE_EMOTES.shopkeeper.greet.includes('present') && ROLE_EMOTES.knight.greet.includes('salute') && ROLE_EMOTES.priest.greet.includes('bless') && ROLE_EMOTES.quest.greet.includes('beckon'));
});

/** A person stepped through `script(t)` -> the player's distance, at 30 Hz: every gesture begun, with its time. */
function watch(pn, script, seconds, hz = 30) {
  const a = {};
  const out = [];
  for (let i = 0; i < seconds * hz; i++) {
    const t = i / hz;
    const g = stepNpcEmotes(pn, a, script(t), 1 / hz);
    if (g) out.push([t, g]);
  }
  return { out, a };
}

test('EMOTES the greeting: once as the player comes within reach, not again for stepping back and forth, again once they have gone and a while has passed (mutants: a greeting every approach; never one; the step out unread)', () => {
  const pn = { _mwRole: 'knight', nameSeed: 11 };
  const greets = ROLE_EMOTES.knight.greet;
  // far, then walked up to at 2 s, then back and forth across the edge
  const near = (t) => (t < 2 ? 20 : t < 10 ? 3 : t < 12 ? 7 : 3);
  const { out } = watch(pn, near, 14);
  const g = out.filter(([, n]) => greets.includes(n));
  assert.equal(g.length, 1, JSON.stringify(out));
  assert.ok(g[0][0] >= 2 && g[0][0] < 2.1, 'as they come within reach');
  const back = NPC_EMOTE.greetEvery + 2;
  const later = watch(pn, (t) => (t < back ? 20 : 3), back + 8).out;
  const again = later.filter(([t, n]) => t >= back && greets.includes(n));
  assert.equal(again.length, 1, 'gone a while, greeted again');
  assert.ok(again[0][0] < back + Math.max(...Object.values(EMOTES).map((e) => (e.hold ? 0 : e.length))), 'as soon as a gesture under way is done');
});

test('EMOTES the work: now and then while the player is about, each in turn after the last has ended, never while they are past the bodies\' range, never while a talk window holds the street (mutants: the range unread; no gap between them; the frozen frame stepping)', () => {
  const pn = { _mwRole: 'merchant', _mwMarkService: 'tavern', nameSeed: 3 };
  const { out, a } = watch(pn, () => 15, 120);
  assert.ok(out.length >= 3 && out.length <= 9, `now and then (${out.length} in two minutes)`);
  for (const [, n] of out) assert.ok(ROLE_EMOTES.innkeeper.idle.includes(n), n);
  for (let i = 1; i < out.length; i++) assert.ok(out[i][0] - out[i - 1][0] >= EMOTES[out[i - 1][1]].length + NPC_EMOTE.idleGap[0] - 0.05, 'one at a time, with a gap');
  assert.ok(a.emotes === out.length && a.emote >= 0, 'the actor counts them');
  assert.equal(watch({ _mwRole: 'merchant', nameSeed: 3 }, () => NPC_EMOTE.idleRange + 1, 120).out.length, 0, 'nobody near: nothing');
  const frozen = { _mwRole: 'commoner', nameSeed: 5 };
  const fa = {};
  for (let i = 0; i < 3000; i++) stepNpcEmotes(frozen, fa, 2, 0);
  assert.equal(fa.emotes, 0, 'a frozen street does nothing');
  const twin = watch({ _mwRole: 'merchant', _mwMarkService: 'tavern', nameSeed: 3 }, () => 15, 120).out;
  assert.deepEqual(twin, out, 'the same person the same way each time they are met');
  assert.notDeepEqual(watch({ _mwRole: 'merchant', _mwMarkService: 'tavern', nameSeed: 4 }, () => 15, 120).out, out, 'and their neighbour their own way');
});

test('EMOTES on the body: a standing person dressed by their role carries a greeting on their pose as the player walks up, the code and the count npcShown hands the body; a figure set down by a player stands still (mutants: the role never kept; the fields dropped from the pose)', () => {
  const pn = { factionID: 0 };
  const look = personLook(pn, { race: RACES.Breton, gender: GENDERS.Male, nameSeed: 21, hash: 9, factionID: 0, billboardArchiveIndex: 182, billboardRecordIndex: 1 },
    { type: FACTION_TYPES.Generic, sgroup: SOCIAL_GROUPS.Merchants, ggroup: GUILD_GROUPS.None });
  assert.ok(look, 'a body');
  assert.equal(pn._mwRole, 'merchant');
  const feet = [0, 0, 0];
  let shown = null;
  for (let i = 0; i < 90; i++) {
    const eye = [0, 1.6, 12 - i * 0.15];
    shown = npcShown(personActor(pn, look, feet, eye, 1 / 30));
    if (shown.ec) break;
  }
  assert.ok(shown.ec >= 1, 'a gesture begun');
  assert.ok(ROLE_EMOTES.shopkeeper.greet.includes(emoteOfCode(shown.em)), `a shopkeeper's greeting (${emoteOfCode(shown.em)})`);
  const fig = {};
  for (let i = 0; i < 300; i++) shown = npcShown(personActor(fig, look, feet, [0, 1.6, 2], 1 / 30));
  assert.deepEqual([shown.em, shown.ec], [0, 0], 'no role, no gestures');
  assert.deepEqual([npcShown({ feet: [0, 0, 0], yaw: 0 }).em, npcShown({ feet: [0, 0, 0], yaw: 0 }).ec], [0, 0], 'a foe carries none');
});

test('EMOTES the mark is kept on the person whatever it is, so their gestures follow it with the marks drawn or not (mutants: the mark left unkept)', () => {
  const quest = { behaviour: { targetQuest: { getResource: () => ({}) }, targetSymbol: 'x' } };
  assert.equal(markKindOf(quest, { dict: new Map() }), 'quest');
  assert.equal(quest._mwMark, 'quest');
  const nobody = { behaviour: null };
  assert.equal(markKindOf(nobody, { dict: new Map() }), null);
  assert.equal(nobody._mwMark, null);
  assert.equal(markKindOf(Object.freeze({ behaviour: null }), { dict: new Map() }), null, 'a frozen record is read, not written');
});
