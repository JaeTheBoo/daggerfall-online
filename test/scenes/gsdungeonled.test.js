// The loose stands of a dungeon that the game server holds (scenes/gsDungeonLed.js). A dungeon the server runs has
// its layout's foes and its rest's encounters run by the server. A foe the page stands loose past them (a quest's, a
// searched crate's ambush, a bounty's pack) stayed wholly the page's: its health, every blow and its body's loot.
// These pins run the real held-foe host and the real blow host over a dungeon of plain data.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createDungeonLed, dungeonLedNumber, looseStand } from '../../src/scenes/gsDungeonLed.js';
import { createGsLedHost, LED_REPORT_MS } from '../../src/scenes/gsLedHost.js';
import { servedSwings, _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { gsRollsFoe, gsLandsShaft } from '../../src/scenes/foeShaft.js';
import { serverHoldsFoesIn, setStoodRoom, ledHeld } from '../../src/systems/ledDoor.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { GS_FOE_OWNER, GS_TOLD_WHY, readGsAllyBlow, readGsStand } from '../../src/net/gsWire.js';
import { toldPower } from '../../src/scenes/gsToldHost.js';
import { audio } from '../../src/systems/audio.js';
import { setPlayerAttackHook } from '../../src/combat/formulas.js';

const ROOM = 'dungeon:m131233';
const ME = 'mac-0001';
const BOB = 'bob-0002';
const FEET = [4, 0, 9];
const DAGGER = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };

const foe = (over = {}) => ({ mobileType: 0, gender: 'male', dead: false, corpse: false, src: {}, entity: { health: 20, maxHealth: 20, items: [] }, ai: { feet: [5, 0, 9], yaw: 0, isHostile: true }, ...over });
/** A weapon whose swing reaches `reach`: a foe the server rolls is reached at no damage, any other is rolled here. */
const weaponOver = (reach) => ({
  strikingWeapon: { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' },
  machine: { state: 2 },
  onAttackResult: () => {},
  resolveHit: (live, _p, _c, _r, _b, _s, _poison, { served } = {}) => reach.map((f) => (served?.(f) ? { foe: f, damage: 0, served: true } : { foe: f, damage: 5 })),
});

/** A dungeon's page with the game server's socket: its foes, its two doors as spies, the held-foe host and the
 *  module that wires them. The damage door takes health as the dungeon's does, and tells the module as it does. */
function dungeon(t, foes, { mode = 'dungeon', roomFoes = [] } = {}) {
  const sent = [];
  const lane = { key: ROOM, bases: new Map(), bonus: new Map(), uids: new Map(), whys: new Map(), refusedText: () => null };
  const clock = { now: 0 };
  const modes = { mode };
  const host = createGsLedHost(modes, { send: (f) => sent.push(f) > 0, selfId: () => ME, frameOf: () => ({ at: [0, 0, 0] }), now: () => clock.now, log: () => {}, lootLane: () => lane, entity: { items: [] } });
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  setPlayerAttackHook(() => {});
  _resetServedSwings();
  t.after(() => {
    Object.assign(audio, was);
    setPlayerAttackHook(null);
    host.stop();
  });
  let seq = 0;
  const hits = [];
  const blows = [];
  const led = createDungeonLed(
    foes,
    (f) => (f._ownSeq ??= ++seq),
    (f, d, feet, dir, how = {}) => {
      hits.push([foes.indexOf(f), d, how, led.flown(f, how.fromPlayer !== false, how.kind ?? 'melee')]);
      led.told(f, d, how.kind ?? 'melee');
      f.entity.health -= d;
      if (f.entity.health <= 0) f.dead = f.corpse = true;
    },
    (f, feet, how) => blows.push([foes.indexOf(f), feet, how]),
    (f) => roomFoes.includes(f),
  );
  const step = () => {
    led.step(FEET);
    clock.now += LED_REPORT_MS;
    return host.pump(clock.now);
  };
  const last = (kind) => sent.filter((f) => f.t === kind).at(-1) ?? null;
  return { sent, lane, clock, modes, host, led, hits, blows, step, last };
}

test('gs dungeon led: the server is asked to hold the dungeon’s loose stands, its quest’s foes and its own ally by their number on its own lane, and none of the layout’s, a party member’s, a bout’s fighter or an elite stood at a level the page named', (t) => {
  const layout = foe({ _loose: undefined });
  const loose = foe({ _loose: true });
  const quests = foe({ _loose: false, questBehaviour: { questUID: 7 } });
  const levelled = foe({ _loose: true, src: { level: 9 } });
  const crowned = foe({ _loose: true, src: { level: 9 }, entity: { health: 20, maxHealth: 20, items: [], eliteFoe: true } });
  const ally = foe({ _loose: true, entity: { health: 20, maxHealth: 20, items: [], team: 'PlayerAlly' } });
  const bout = foe({ _bout: true, entity: { health: 20, maxHealth: 20, items: [], bout: {} } });
  const theirs = foe({ _ownFrom: BOB, _ownI: 3, _pupLoose: true });
  const D = dungeon(t, [layout, loose, quests, levelled, crowned, ally, bout, theirs]);
  assert.deepEqual([looseStand(layout), looseStand(loose), looseStand(quests), looseStand(theirs), looseStand(bout)], [false, true, true, false, false]);
  assert.equal(looseStand(foe({ _loose: true, _ownFrom: BOB })), false, 'a party member’s stand is its owner’s, whatever mark it carries here');
  assert.equal(serverHoldsFoesIn(ROOM), false, 'before the welcome the dungeon is the page’s');
  D.host.welcome(true, ROOM);
  assert.deepEqual([serverHoldsFoesIn(ROOM), serverHoldsFoesIn('dungeon:m7')], [true, true], 'the welcome says the server runs this dungeon’s foes');
  D.step();
  const stands = D.sent.filter((f) => f.t === 'stand');
  assert.deepEqual(stands, [
    { t: 'stand', n: dungeonLedNumber(1), m: 0, p: [5, 0, 9], y: 0, g: 0, ld: 1 },
    { t: 'stand', n: dungeonLedNumber(2), m: 0, p: [5, 0, 9], y: 0, g: 0, ld: 1, q: 1 },
    { t: 'stand', n: dungeonLedNumber(3), m: 0, p: [5, 0, 9], y: 0, g: 0, ld: 1, lv: 9 },
    { t: 'stand', n: dungeonLedNumber(4), m: 0, p: [5, 0, 9], y: 0, g: 0, ld: 1, al: 1 },
  ]);
  assert.deepEqual([loose._ownSeq, quests._ownSeq, levelled._ownSeq, crowned._ownSeq ?? null, ally._ownSeq], [1, 2, 3, null, 4], 'numbered on the dungeon’s own lane as they are asked for');
  // the answer: held by the server's number, and never named as a room's encounter
  assert.equal(D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 }), true);
  assert.deepEqual([D.led.held(loose), ledHeld(loose), loose._gs, loose._encId ?? null, D.led.held(quests), D.led.held(layout)], [true, true, 5, null, false, false]);
  // out of the dungeon the host's door is shut to its pool: nothing of it is asked, told or held
  D.modes.mode = 'interior';
  D.led.step(FEET);
  assert.deepEqual([D.led.held(loose), D.led.swing(loose), D.led.flown(loose, true, 'spell')], [false, false, false]);
  D.modes.mode = 'dungeon';
  D.led.step(FEET);
  assert.equal(D.led.held(loose), true);
  D.host.stop();
  D.led.step(FEET);
  assert.deepEqual([serverHoldsFoesIn(ROOM), D.led.held(loose), loose._gs ?? null], [false, false, null], 'with no server every foe is the page’s own again');
  // a building's welcome is no word about a dungeon, and a dungeon the server does not run is the page's
  D.host.welcome(true, 'interior:m1.2');
  assert.equal(serverHoldsFoesIn(ROOM), false);
  D.host.welcome(false, ROOM);
  assert.equal(serverHoldsFoesIn(ROOM), false);
});

test('gs dungeon led: a revenant the dungeon stood at its rank’s level is asked for by its terms and no level, and its fall is the server’s word through the dungeon’s own door; a levelled stand that takes the name is told it once held', (t) => {
  const revStood = { id: 'rv-hold', rank: 2, wrath: 0, wounds: [], learned: [], weak: null, dread: false };
  const stood = foe({ _loose: true, src: { level: 16 }, entity: { health: 20, maxHealth: 20, items: [], revenant: { id: 'rv-hold', rank: 2, learned: [], weak: null }, revStood } });
  const killer = foe({ _loose: true, src: { level: 9 } });
  const named = foe({ _loose: true, src: { level: 7 }, entity: { health: 20, maxHealth: 20, items: [], revenant: { id: 'rv-low', rank: 1, learned: [], weak: null } } });
  const D = dungeon(t, [stood, killer, named]);
  D.host.welcome(true, ROOM);
  D.step();
  const stands = D.sent.filter((f) => f.t === 'stand');
  assert.deepEqual(stands, [
    { t: 'stand', n: dungeonLedNumber(1), m: 0, p: [5, 0, 9], y: 0, g: 0, ld: 1, rv: { id: 'rv-hold', rk: 2 } },
    { t: 'stand', n: dungeonLedNumber(2), m: 0, p: [5, 0, 9], y: 0, g: 0, ld: 1, lv: 9 },
    { t: 'stand', n: dungeonLedNumber(3), m: 0, p: [5, 0, 9], y: 0, g: 0, ld: 1, lv: 7 },
  ]);
  assert.ok(stands.every((f) => readGsStand(f)), 'the wire reads each: a name taken at a level of the page’s is told once held');
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  D.host.stood({ t: 'stood', n: dungeonLedNumber(2), i: 6 });
  D.host.foes({ x: [{ i: 5, ld: 1, an: dungeonLedNumber(1), ao: ME, h: 30, k: 30, d: 0, sn: 0 }, { i: 6, ld: 1, an: dungeonLedNumber(2), ao: ME, h: 30, k: 30, d: 0 }] });
  // the server's verdict leaves it its last health, and the server's word that it is down lands it through the door
  D.host.blow({ t: 'blow', i: 5, xs: 1, d: 99999, q: 3 });
  assert.deepEqual([stood.entity.health, stood.dead], [1, false]);
  D.host.foes({ x: [{ i: 5, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual(D.hits.at(-1), [0, 1, { fromPlayer: false, bypassShield: true, whole: false }, false]);
  // the levelled stand takes a name as it stands: asked for at its level, it is told the name now it is held
  killer.entity.revenant = { id: 'rv-new', rank: 1, learned: [], weak: null };
  D.step();
  D.step();
  assert.deepEqual(D.sent.filter((f) => f.t === 'named'), [{ t: 'named', i: 6, rv: { id: 'rv-new', rk: 1, nm: 1 } }]);
  assert.equal(D.sent.some((f) => f.t === 'gone' && f.i === 6), false);
});

test('gs dungeon led: the health of a held stand is the server’s - taken whole as it is first held, never raised after, its death the server’s word - and a party member’s is its owner’s stream’s', (t) => {
  const loose = foe({ _loose: true });
  const theirs = foe({ _ownFrom: BOB, _ownI: 3 });
  const D = dungeon(t, [loose, theirs]);
  D.host.welcome(true, ROOM);
  D.step();
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  D.host.foes({ x: [{ i: 5, ld: 1, an: dungeonLedNumber(1), ao: ME, h: 12, k: 30, d: 0 }, { i: 8, ld: 1, an: dungeonLedNumber(3), ao: BOB, h: 2, k: 9, d: 0 }] });
  assert.deepEqual([loose.entity.health, loose.entity.maxHealth], [12, 30], 'the server’s sheet, whatever the page built');
  assert.deepEqual([D.led.held(theirs), theirs._gsOwn, theirs.entity.health, theirs.entity.maxHealth], [true, false, 20, 20], 'my puppet of a party member’s is held, and its health is no word of the server’s');
  D.host.foes({ x: [{ i: 5, h: 18 }] });
  assert.equal(loose.entity.health, 12, 'never raised');
  D.host.foes({ x: [{ i: 5, h: 9 }] });
  assert.equal(loose.entity.health, 9);
  // the frame the dungeon reads names no held foe: it would stand a puppet for each
  const frame = { k: ROOM, f: [{ i: 0 }], x: [{ i: 5, h: 9 }, { i: 6, t: 0, h: 4 }, { i: 8, h: 2 }] };
  assert.deepEqual(D.host.rest(frame), { k: ROOM, f: [{ i: 0 }], x: [{ i: 6, t: 0, h: 4 }] });
  const none = { k: ROOM, x: [{ i: 6, h: 4 }] };
  assert.equal(D.host.rest(none), none, 'a frame with none is handed on as it is');
  // a report later both are still held: the puppet stands in the dungeon's list, so it is not taken for gone
  D.step();
  assert.deepEqual([D.led.held(loose), D.led.held(theirs), D.sent.some((f) => f.t === 'gone')], [true, true, false]);
  // the server calls its death: it lands whole through the dungeon's own door, as no blow of the player's
  D.host.foes({ x: [{ i: 5, h: 0, d: 1 }] });
  assert.deepEqual([loose.dead, loose.entity.health <= 0, D.hits.at(-1)], [true, true, [0, 1, { bypassShield: true, fromPlayer: false, peer: false }, false]]);
  assert.equal(D.sent.some((f) => f.t === 'hit'), false, 'and the server is told nothing of its own word');
  // a new room's numbers are its own: the last room's held foes are forgotten with it
  D.host.welcome(true, ROOM);
  assert.equal(D.host.rest(frame), frame);
});

test('gs dungeon led: a swing that reaches a held stand rolls nothing and goes up for the server to roll; its verdict lands whole on my own foe; a shaft or a spell lands nothing here; any other damage is told', (t) => {
  const layout = foe({ _loose: undefined });
  const loose = foe({ _loose: true });
  const unheld = foe({ _loose: true });
  const theirs = foe({ _ownFrom: BOB, _ownI: 3 });
  const foes = [layout, loose, unheld, theirs];
  const D = dungeon(t, foes);
  D.host.welcome(true, ROOM);
  D.step();
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  D.host.foes({ x: [{ i: 8, ld: 1, an: dungeonLedNumber(3), ao: BOB, h: 2, d: 0 }] });
  // the swing: the room's own foe by the dungeon's rule, the held ones by the door's, the rest rolled here
  const isRoomFoe = (f) => f === layout;
  const reached = [...servedSwings(weaponOver(foes), [foes, null, null, Math.random, null, null, null], GS_FOE_OWNER, isRoomFoe, foes, [0, 0, 1], null, () => {}, 0)];
  assert.deepEqual(reached.map((r) => [foes.indexOf(r.foe), r.damage, r.served === true]), [[0, 0, true], [1, 0, true], [2, 5, false], [3, 0, true]]);
  const ups = D.sent.filter((f) => f.t === 'hit');
  assert.deepEqual(ups.map((h) => [h.i, h.xs, h.kind, h.dmg, Number.isInteger(h.q)]), [[5, 1, 'melee', 0, true], [8, 1, 'melee', 0, true]], 'each held foe’s blow went up by the door, numbered for its verdict');
  // the verdict: played, and landed on my own foe as the server's whole number
  assert.equal(D.host.blow({ t: 'blow', i: 5, xs: 1, d: 6, q: ups[0].q }), true);
  assert.deepEqual([D.hits.at(-1), loose.entity.health, D.sent.filter((f) => f.t === 'hit').length], [[1, 6, { bypassShield: true }, false], 14, 2]);
  assert.equal(D.host.blow({ t: 'blow', i: 8, xs: 1, d: 6, q: ups[1].q }), true);
  assert.equal(theirs.entity.health, 20, 'a party member’s foe takes its health from its owner’s stream');
  // a shaft, a spell: the server's to land on my own held foe, and only there
  assert.deepEqual([D.led.flown(loose, true, 'arrow'), D.led.flown(loose, true, 'spell'), D.led.flown(loose, true, 'melee'), D.led.flown(loose, false, 'spell')], [true, true, false, false]);
  assert.deepEqual([D.led.flown(unheld, true, 'spell'), D.led.flown(theirs, true, 'spell'), D.led.flown(layout, true, 'arrow')], [false, false, false]);
  assert.deepEqual([gsLandsShaft(loose, null, isRoomFoe), gsLandsShaft(theirs, null, isRoomFoe), gsLandsShaft(unheld, GS_FOE_OWNER, isRoomFoe), gsLandsShaft(layout, GS_FOE_OWNER, isRoomFoe)], [true, true, false, true]);
  assert.equal(gsRollsFoe(loose, GS_FOE_OWNER, isRoomFoe), false, 'the server runs no brain of a held stand: its own shafts and spells are its page’s');
  // any other damage the page resolved is told, at what the health took, and the page lands none of it; nothing for
  // a foe not held or not mine, which the page lands itself
  assert.equal(D.led.told(loose, 4.4, 'melee'), true);
  assert.deepEqual(D.last('hit'), { t: 'hit', i: 5, xs: 1, kind: 'spell', dmg: 4, wy: GS_TOLD_WHY.indexOf('world') }, 'no shaft or spell of mine: named so');
  const n = D.sent.length;
  assert.deepEqual([D.led.told(loose, 0, 'melee'), D.led.told(unheld, 7, 'melee'), D.led.told(theirs, 7, 'melee')], [false, false, false]);
  assert.equal(D.sent.length, n);
  // a mate's blow relayed here is the mate's own seat's to send, and the player's own spell the server's to roll
  assert.deepEqual([D.led.told(loose, 7, 'melee', null, { fromPlayer: true, peer: true }), D.led.told(loose, 7, 'spell', null, { fromPlayer: true })], [true, true]);
  assert.equal(D.sent.length, n);
  // what the copy keeps at the dungeon's damage door: none on my held stand, whatever the blow; all elsewhere
  assert.deepEqual([D.led.kept(loose, 7, 'spell'), D.led.kept(loose, 7, 'melee', null, false), D.led.kept(unheld, 7, 'melee', null, false), D.led.kept(theirs, 7, 'spell')], [0, 0, 7, 7]);
  assert.deepEqual(D.sent.slice(n), [{ t: 'hit', i: 5, xs: 1, kind: 'spell', dmg: 7, wy: GS_TOLD_WHY.indexOf('world') }], 'the spell is the server’s own; the world’s goes up');
  // a power's own blow of mine is no shaft or cast the server flies: it goes up as mine, and lands none here
  const m = D.sent.length;
  toldPower(loose);
  assert.equal(D.led.kept(loose, 5, 'spell'), 0);
  assert.deepEqual(D.sent.slice(m), [{ t: 'hit', i: 5, xs: 1, kind: 'spell', dmg: 5, wy: GS_TOLD_WHY.indexOf('other') }]);
});

test('gs dungeon led: a held stand’s blow at the player is asked of the server and lands as the server rolled it, a party member’s too', (t) => {
  const loose = foe({ _loose: true });
  const unheld = foe({ _loose: true });
  const theirs = foe({ _ownFrom: BOB, _ownI: 3 });
  const D = dungeon(t, [loose, unheld, theirs]);
  D.host.welcome(true, ROOM);
  D.step();
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  D.host.foes({ x: [{ i: 8, ld: 1, an: dungeonLedNumber(3), ao: BOB, h: 2, d: 0 }] });
  assert.deepEqual([D.led.swing(loose), D.last('swing'), D.led.swing(theirs), D.last('swing'), D.led.swing(unheld)], [true, { t: 'swing', i: 5 }, true, { t: 'swing', i: 8 }, false]);
  assert.equal(D.host.harm({ t: 'harm', i: 5, xs: 1, dmg: 7 }), true);
  const [at, feet, how] = D.blows.at(-1);
  assert.deepEqual([at, feet, how.vsPlayer, how.served.dmg], [0, FEET, true, 7], 'through the dungeon’s own door, as a blow the server rolled');
  assert.equal(D.host.harm({ t: 'harm', i: 44, xs: 1, dmg: 7 }), false, 'a foe this page does not hold');
});

test('gs dungeon led: a held stand’s body takes the server’s list and its window the door’s hooks; one of a held kind that fell unheld keeps its quest’s pieces and nothing the page rolled, for a realm character in a dungeon the server runs', (t) => {
  t.after(() => {
    setActHome(null);
    setStoodRoom(null);
  });
  const letter = { name: 'Letter', questKey: 'q|1|_letter_' };
  const rolled = { name: 'Page roll', group: 'Weapons', templateIndex: 113 };
  const loose = foe({ _loose: true, entity: { health: 20, maxHealth: 20, items: [{ ...rolled }] } });
  const unheld = foe({ _loose: true, dead: true, corpse: true, entity: { health: 0, maxHealth: 20, items: [{ ...rolled }, { ...letter }] } });
  const levelled = foe({ _loose: true, dead: true, corpse: true, src: { level: 9 }, entity: { health: 0, maxHealth: 20, eliteFoe: true, items: [{ ...rolled }] } });
  const layout = foe({ _loose: undefined, dead: true, corpse: true, entity: { health: 0, maxHealth: 20, items: [{ ...rolled }] } });
  const D = dungeon(t, [loose, unheld, levelled, layout]);
  D.host.welcome(true, ROOM);
  setStoodRoom(ROOM);
  D.step();
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  // the held one dies by the server's word: its page's roll is gone at once, and the list comes
  D.host.foes({ x: [{ i: 5, ld: 1, an: dungeonLedNumber(1), ao: ME, h: 0, d: 1 }] });
  D.led.fell(loose);
  assert.deepEqual([loose.entity.items.length, loose.corpseDisabled, D.led.windowOf(loose, { a: 1 }) != null], [0, true, true], 'shut and empty until the list comes');
  D.lane.bases.set('enc:5', { g: 1, h: '0a0a0a0a', items: [DAGGER], full: [null] });
  D.host.loot({ l: [{ k: 'enc:5', g: 1, lv: 1, tm: 5, s: [], si: [] }] });
  D.step();
  assert.deepEqual([loose.entity.items.map((it) => it.name), loose.corpseDisabled], [['Dagger'], false]);
  const hooks = D.led.windowOf(loose, { textureArchive: 96 });
  assert.deepEqual([hooks.textureArchive, typeof hooks.opened, typeof hooks.closed], [96, 'function', 'function']);
  assert.equal(D.led.windowOf(unheld, { textureArchive: 96 }), null, 'a body of the page’s own keeps its own hooks');
  // unheld: a character the page keeps itself keeps its page's body; a realm character keeps the quest's piece alone
  D.led.fell(unheld);
  assert.equal(unheld.entity.items.length, 2);
  setActHome({ act: async () => ({}) }, {});
  D.led.fell(unheld);
  assert.deepEqual(unheld.entity.items.map((it) => it.name), ['Letter']);
  // a kind the server does not hold, and a foe that is no loose stand, keep what they carry
  D.led.fell(levelled);
  D.led.fell(layout);
  assert.deepEqual([levelled.entity.items.length, layout.entity.items.length], [1, 1]);
});

test('gs dungeon led: a held stand’s body is told to the server where the dungeon laid its corpse, once, so a take beside it is judged from there', (t) => {
  t.after(() => setStoodRoom(null));
  const loose = foe({ _loose: true });
  const D = dungeon(t, [loose]);
  D.host.welcome(true, ROOM);
  setStoodRoom(ROOM);
  D.step();
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  D.host.foes({ x: [{ i: 5, ld: 1, an: dungeonLedNumber(1), ao: ME, h: 0, d: 1 }] });
  D.led.fell(loose);
  D.lane.bases.set('enc:5', { g: 1, h: '0a0a0a0a', items: [DAGGER], full: [null] });
  D.host.loot({ l: [{ k: 'enc:5', g: 1, lv: 1, tm: 5, s: [], si: [] }] });
  const rowsFor = () => D.sent.filter((frame) => frame.t === 'led').flatMap((frame) => frame.f.filter((row) => row[0] === 5));
  D.step();
  assert.deepEqual(rowsFor(), [], 'no row before the corpse lies');
  // where the dungeon's own mint lays a body: on the foe, the floor under where it fell, not on a marker
  loose.corpsePos = [7, 0, 11];
  D.step();
  D.step();
  assert.deepEqual(rowsFor().map((row) => row.slice(1, 4)), [[7, 0, 11]], 'the corpse’s ground, told once');
});

test('gs dungeon led: a dungeon’s own ally is held, and its blow at a foe is the server’s: a held stand by `at`, a foe of the server’s own by `fo`, as a hit names it; the server’s word of a blow between the two plays here', (t) => {
  const layout = foe({ _loose: undefined });
  const enc = foe({ _loose: undefined, _encId: 41 });
  const sur = foe({ _loose: undefined, _surI: 900 });
  const ally = foe({ _loose: true, entity: { health: 20, maxHealth: 20, items: [], team: 'PlayerAlly' } });
  const stand = foe({ _loose: true });
  const D = dungeon(t, [layout, enc, sur, ally, stand], { roomFoes: [layout, enc, sur] });
  D.host.welcome(true, ROOM);
  D.step();
  assert.deepEqual(D.sent.filter((f) => f.t === 'stand').map((f) => [f.n, f.al ?? null]), [[dungeonLedNumber(1), 1], [dungeonLedNumber(2), null]], 'the ally is asked for as one');
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  D.host.stood({ t: 'stood', n: dungeonLedNumber(2), i: 6 });
  D.led.step(FEET);
  assert.deepEqual([D.led.held(ally), D.led.held(stand), D.led.held(layout)], [true, true, false]);
  assert.deepEqual([D.led.pool.serverFoe(layout), D.led.pool.serverFoe(enc), D.led.pool.serverFoe(sur), D.led.pool.serverFoe(stand)], [{ i: 0, xs: false }, { i: 41, xs: true }, { i: 900, xs: false }, null]);
  assert.deepEqual([D.led.pool.serverFoeAt(0, false), D.led.pool.serverFoeAt(41, true), D.led.pool.serverFoeAt(900, false), D.led.pool.serverFoeAt(3, false), D.led.pool.serverFoeAt(0, true), D.led.pool.serverFoeAt(1, false)], [layout, enc, sur, null, null, null]);
  D.sent.length = 0;
  assert.deepEqual([D.led.maul(ally, stand), D.led.maul(ally, layout), D.led.maul(ally, enc), D.led.maul(ally, sur, { weapon: null, dir: [1, 0, 0] })], [true, true, true, true]);
  // a foe of its own side, a target that is no foe of the room's, and a dead one: the page's own roll
  enc.dead = true;
  assert.deepEqual([D.led.maul(stand, layout), D.led.maul(ally, foe({ _loose: undefined })), D.led.maul(ally, enc)], [false, false, false]);
  enc.dead = false;
  assert.deepEqual(D.sent.filter((f) => f.t === 'swing'), [
    { t: 'swing', i: 5, at: 6 },
    { t: 'swing', i: 5, fo: 0 },
    { t: 'swing', i: 5, fo: 41, xs: 1 },
    { t: 'swing', i: 5, fo: 900, sh: 1 },
  ]);
  // the verdicts: the server's own foe takes its health from the stream, my ally the server's number
  const health = layout.entity.health;
  assert.equal(D.host.maul({ t: 'maul', i: 5, fo: 0, d: 4 }), true);
  assert.equal(layout.entity.health, health);
  assert.equal(D.host.maul({ t: 'maul', fo: 41, xs: 1, at: 5, d: 3 }), true, 'a foe of the server’s own struck my ally');
  assert.deepEqual([ally.entity.health, D.hits.at(-1).slice(0, 2)], [17, [3, 3]], 'landed through its pool’s door');
  assert.deepEqual([D.host.maul({ t: 'maul', fo: 7, at: 5, d: 3 }), D.host.maul({ t: 'maul', fo: 41, xs: 1, at: 6, d: 3 }), ally.entity.health], [false, true, 17], 'no foe under that number; another held foe struck');
  assert.equal(D.sent.filter((f) => f.t === 'told').length, 0, 'nothing of it is told');
  // with no server every blow is the page's again
  D.host.stop();
  D.led.step(FEET);
  assert.deepEqual([D.led.maul(ally, layout), D.led.pool.serverFoe(layout)], [false, null]);
});

test('gs dungeon led: my companion’s bolt or touch at a layout foe, an encounter, a surplus foe or a held stand goes up as its `ally` cast, whichever companion it is, and the page lands none of it', (t) => {
  const layout = foe({ _loose: undefined });
  const enc = foe({ _loose: undefined, _encId: 41 });
  const sur = foe({ _loose: undefined, _surI: 900 });
  const stand = foe({ _loose: true });
  const companion = (over = {}) => ({ entity: { level: 5 }, foe: foe({ _loose: true, companion: '1:Ann', mobileType: 27, ai: { feet: [6, 0, 9.004] }, ...over }) });
  const hand = companion();
  const sworn = companion({ companion: 'rv:hexer', revenantCompanion: 'hexer' });
  const D = dungeon(t, [layout, enc, sur, stand, hand.foe, sworn.foe], { roomFoes: [layout, enc, sur] });
  const LIGHTNING = { index: 31, rangeType: 2, effects: [] };
  const SILENCE = { index: 23, rangeType: 1, effects: [] };
  assert.equal(D.led.spell(hand, layout, LIGHTNING, 5), false, 'with no server the page lands it');
  D.host.welcome(true, ROOM);
  D.step();
  D.host.stood({ t: 'stood', n: dungeonLedNumber(1), i: 5 });
  D.led.step(FEET);
  D.sent.length = 0;
  assert.equal(hand.foe._ownSeq, undefined, 'a companion alone in the dungeon has no number yet');
  for (const [caster, target, spell] of [
    [hand, layout, LIGHTNING],
    [hand, enc, SILENCE],
    [hand, sur, LIGHTNING],
    [hand, stand, SILENCE],
    [sworn, layout, LIGHTNING],
  ])
    assert.equal(D.led.spell(caster, target, spell, 5), true);
  const from = { m: 27, f: [6, 0, 9] };
  assert.deepEqual(D.sent, [
    { t: 'ally', i: 0, n: 2, ...from, sp: 31 },
    { t: 'ally', i: 41, xs: 1, n: 2, ...from, sp: 23 },
    { t: 'ally', i: 900, n: 2, ...from, sp: 31 },
    { t: 'ally', i: 5, xs: 1, n: 2, ...from, sp: 23 },
    { t: 'ally', i: 0, n: 3, ...from, rv: 'hexer', sp: 31 },
  ]);
  for (const frame of D.sent) assert.ok(readGsAllyBlow(frame), JSON.stringify(frame));
  assert.deepEqual([D.hits, layout.entity.health, stand.entity.health], [[], 20, 20], 'no damage of the page’s own');
  // the foes a companion does not cast at, and a caster that is none: the page's own as before
  const quests = { entity: { level: 5 }, foe: stand };
  assert.deepEqual([D.led.spell(quests, layout, LIGHTNING, 5), D.led.spell(null, layout, LIGHTNING, 5), D.led.spell(hand, foe(), LIGHTNING, 5)], [false, false, false]);
  D.host.stop();
  D.led.step(FEET);
  assert.equal(D.led.spell(hand, layout, LIGHTNING, 5), false);
  assert.equal(D.sent.filter((f) => f.t === 'ally').length, 5);
});

test('gs dungeon led: a blast of my companion’s asks the server of each foe it met, the layout’s too, through the one door the cast engine asks', async (t) => {
  const { servedFoeCasts } = await import('../../src/systems/servedCasts.js');
  const layout = foe({ _loose: undefined });
  const enc = foe({ _loose: undefined, _encId: 41 });
  const daedra = foe({ _loose: true, companion: '1:Bo', mobileType: 26 });
  const D = dungeon(t, [layout, enc, daedra], { roomFoes: [layout, enc] });
  D.host.welcome(true, ROOM);
  D.step();
  D.sent.length = 0;
  const FIREBALL = { index: 14, rangeType: 4 };
  assert.deepEqual([layout, enc].map((target) => servedFoeCasts().spell(daedra, target, FIREBALL)), [true, true]);
  assert.deepEqual(D.sent.map((f) => [f.i, f.xs ?? 0, f.sp]), [[0, 0, 14], [41, 1, 14]]);
});

test('gs dungeon led by source: the dungeon wires each of its own doors to the module, and the shadow host gives both hosts a frame', () => {
  const D = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  const S = readFileSync(new URL('../../src/scenes/gsShadowHost.js', import.meta.url), 'utf8');
  for (const line of [
    'const _dled = createDungeonLed(foes, (f) => (f._ownSeq ??= ++_ownSeq), damageFoe, resolveFoeMelee, isRoomFoe, hitEffects);',
    // a held foe's blow or shaft at a foe is asked of the server before the page rolls one
    'if (!vsPlayer && (_dled?.maul(f, f.ai.target) || resolveFoeMeleeVsFoe(f))) return;',
    'if (m.shooterFoe && foeDeps && !_dled?.maul(m.shooterFoe, af, m)) {',
    '_dled.step(lastPlayerFeet);',
    // a foe's bolt or touch that meets another foe asks the same door its blasts do, before the page lands it
    'else if (!_dled?.spell(fCaster, af, m.spell, m.casterLevel ?? effectiveLevel(playerEntity))) applySpell(m.spell, m.casterLevel ?? effectiveLevel(playerEntity), af.entity, foeSinks(af, false), Math.random, fCaster);',
    '(gsLandsShaft(f, _foesFrom, isRoomFoe) ? servedShaftHit : playerArrowHitFoe)(m, f, {',
    'damage = _dled?.kept(foe, damage, kind, striker, fromPlayer, peer, round) ?? damage;',
    'damageFoe(toldFall(f), dmg, null, null, { fromPlayer: false });',
    'if (!f.dead) damageFoe(toldQuestKill(f), f.entity.health, null, null, { fromPlayer: false, bypassShield: true });',
    'if (!served && _dled?.swing(f)) return;',
    '_dled?.fell(foe);',
    // a foe's shaft into a foe comes to the damage door as a shaft, so a companion's goes up as its shaft
    "rec.hurtFromFoe = (dmg, dir, striker = null, kind = 'melee') => damageFoe(rec, dmg, null, dir ?? null, { fromPlayer: false, striker, kind });",
    "dealDamage: (tt, d) => tt.hurtFromFoe?.(d, m.dir, m.shooterFoe ?? null, 'arrow'),",
    'lootHooks = _dled?.windowOf(f, lootHooks) ?? lootHooks;',
  ]) {
    assert.equal(D.split(line).length - 1, 1, `the dungeon has, once: ${line}`);
  }
  // the order at the damage door: a held stand's copy keeps none of a blow before the shield and the landing
  const kept = D.indexOf('damage = _dled?.kept(');
  const shield = D.indexOf('const healthDamage = bypassShield ? damage : damageShieldPool(foe.entity, damage);');
  const lands = D.indexOf('foe.entity.health -= !bypassShield && !_whole && _sharedFoe(foe)');
  assert.ok(kept > 0 && kept < shield && shield < lands, 'and a held stand’s copy takes none of what is told');
  // a foe's blow: after the server's own gate, before the page rolls anything
  const fn = D.slice(D.indexOf('function resolveFoeMelee('), D.indexOf('function resolveFoeMelee(') + 1500);
  assert.ok(fn.indexOf('if (!served && _dled?.swing(f)) return;') > fn.indexOf('_foesFrom === GS_FOE_OWNER) return;'));
  assert.ok(fn.indexOf('if (!served && _dled?.swing(f)) return;') < fn.indexOf('chooseEnemyWeapon'));
  // the death: after the death's subscribers, so nothing they lay on the body is read as the server's
  assert.ok(D.indexOf('_dled?.fell(foe);') > D.indexOf('else egFindKill(foe.entity, foe._killedBy ?? null)'));
  assert.match(S, /led\.foes\(frame\.data\);\n\s+foes\.apply\(led\.rest\(frame\.data\)\);/);
  assert.match(S, /else if \(frame\.t === 'blow'\) led\.blow\(frame\) \|\| foes\.blow\(frame\);/);
});
