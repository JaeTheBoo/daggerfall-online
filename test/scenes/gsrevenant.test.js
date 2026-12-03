// A revenant of the page's own pool that the game server holds (scenes/gsLedHost.js, game-server/src/ledRevenant.js).
// The page asks with the terms its record stood it on, and the server holds its health and rolls its blows. It does
// not die on the server: the server says it is down, and the page plays what comes next exactly as it does offline,
// then says a last stand or a kneel, or takes the foe away. These pins run the real street pool and the real
// revenant records in a building's frame, with the socket's frames kept.
import '../modsOff.js';
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';

const _store = new Map();
globalThis.localStorage = {
  getItem: (k) => (_store.has(k) ? _store.get(k) : null), setItem: (k, v) => { _store.set(k, String(v)); },
  removeItem: (k) => { _store.delete(k); }, clear: () => _store.clear(), key: (i) => [..._store.keys()][i] ?? null, get length() { return _store.size; },
};

const N = await import('../../src/systems/revenant/revenant.js');
const F = await import('../../src/systems/revenant/revenantFeud.js');
const SH = await import('../../src/systems/revenant/revenantSheet.js');
const RC = await import('../../src/systems/revenant/revenantCompanions.js');
const CS = await import('../../src/systems/companionSlots.js');
const { setPref, _resetForTests } = await import('../../src/systems/uiPrefs.js');
const { setPlayerDoor } = await import('../../src/systems/playerDoor.js');
const { setRevenantPresenter } = await import('../../src/systems/revenant/revenantVoice.js');
const { createExteriorFoes } = await import('../../src/scenes/exteriorFoes.js');
const { createGsLedHost, ledKind, ledEligible, ledMarks, LED_REPORT_MS } = await import('../../src/scenes/gsLedHost.js');
const { _resetServedSwings } = await import('../../src/scenes/gsBlowHost.js');
const { setTacticsClock, resetTactics } = await import('../../src/ai/tactics.js');
const { resetBlows } = await import('../../src/ai/foeBlows.js');
const { Collider } = await import('../../src/player/collider.js');
const { setWorldMinutes } = await import('../../src/systems/worldTick.js');
const { championIndex } = await import('../../src/systems/champions.js');
const { readGsStand, readGsFate, readGsNamed } = await import('../../src/net/gsWire.js');
const { audio } = await import('../../src/systems/audio.js');

const me = (id = 'char-gsrev') => ({ isPlayer: true, name: 'Ayla Stormwind', characterId: id, level: 10, reflexes: 2, health: 80, maxHealth: 80, stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 }, skills: new Array(40).fill(40), skillUses: new Array(40).fill(0), items: [], activeEffects: [], career: {} });
let T = 0;
setTacticsClock(() => T);

beforeEach(() => {
  _resetForTests(); setPref('lootRarity', true); setPref('enhancedAI', false);
  N._resetRevenantForTests(); RC._resetRetinueForTests(); CS._resetCompanionSlotsForTests(); _store.clear();
  CS.registerCompanionCount('revenant', () => RC.revenantsWithYou().length);
  setPlayerDoor(null); setWorldMinutes(1440 + 120); T = 0; resetTactics(); resetBlows();
  setRevenantPresenter(() => true);
});

const careers = (() => {
  const b = new Uint8Array(74); const v = new DataView(b.buffer);
  b[10] = 0x08; v.setUint16(52, 4, true);
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, 50, true);
  const NAME_FIELD = 14, ENTRY = 18, out = new Uint8Array(4 + b.length + ENTRY), dv = new DataView(out.buffer);
  dv.setInt16(0, 1, true); dv.setUint16(2, 0x0100, true); out.set(b, 4);
  const name = 'ENEMY002.CFG';
  for (let i = 0; i < name.length; i++) out[4 + b.length + i] = name.charCodeAt(i);
  dv.setInt32(4 + b.length + NAME_FIELD, b.length, true);
  return out;
})();
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 20, getFrameCount: () => 5 };
/** The real street pool on an empty floor, as a building's own, with the host's fates and a pile door that keeps its piles. */
function rig(p, piles = []) {
  const renderer = {
    createBillboardBatch: (archive, record, size) => ({ archive, record, size, conceal: undefined, dissolve: undefined, origin: null }),
    destroyBillboardBatch: () => {}, destroyBatch: () => {}, textures: new Map(), uploadTexture: () => ({}), uploadEmissionTexture: () => ({}),
  };
  return createExteriorFoes({
    renderer, collider: new Collider(() => 0),
    fetchBytes: async (n) => { if (n === 'MONSTER.BSA') return careers; throw new Error(`no ${n} here`); },
    getTexture: async () => stubTex, uploadRecordFrame: () => {},
    currentMinute: () => 1000, currentPixelKey: () => '3,12', inLocation: () => true,
    playerEntity: p, audio: null, onPlayerHurt: () => {}, rolls: () => 0.5, rand: () => 0.9, say: () => {},
    fates: true, dropLoot: (items) => piles.push(items), shake: () => {},
  });
}
const AT = [100, 0, 200];
const HERE = [110, 0, 210];
const ME = 'mac-0001';
const ROOM = 'interior:m1.2';
/** A building the server holds foes in, over `pool`: a socket that keeps its frames (`drop` names a kind that does
 *  not go), and the led host. */
function served(pool, t) {
  const S = { sent: [], drop: null, now: 0 };
  S.host = createGsLedHost({ mode: 'interior' }, { send: (f) => (f.t === S.drop ? false : S.sent.push(f) > 0), selfId: () => ME, frameOf: () => ({ at: AT, turn: null }), now: () => S.now, log: () => {} });
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  t.after(() => { Object.assign(audio, was); S.host.stop(); });
  _resetServedSwings();
  S.step = () => { T += 0.016; pool.update(0.016, [110, 0, 213], [110, 1.6, 213]); S.now += LED_REPORT_MS; return S.host.pump(S.now); };
  S.of = (kind) => S.sent.filter((f) => f.t === kind);
  S.last = (kind) => S.of(kind).at(-1);
  S.host.welcome(true, ROOM);
  S.step();
  return S;
}
/** A record of the player's own at `rank`, as a foe that got away makes one. */
function revenantOf(p, rank, more = {}) {
  for (const x of N.livingRevenants().slice(0, Math.max(0, N.livingRevenants().length - N.REVENANT_MAX + 1))) N.revenantSlain(p, { revenant: { id: x.id } });
  const r = N.revenantDeed(p, { mobileType: 2, level: 6, champion: 'mighty', unquiet: true, health: 5, maxHealth: 50, team: 'Monster' }, 'fled', { mobileType: 2, rolls: () => 0 });
  return Object.assign(r, { rank, ...more });
}
/** A revenant stood in the pool and held by the server as encounter `i`, on the health the server names. */
async function held(S, pool, p, rank, i, more = {}) {
  const r = revenantOf(p, rank, more);
  const f = await pool.spawnFoe(2, HERE, { feetGiven: true, level: 6, revenant: r, band: false });
  const stand = S.last('stand');
  S.host.stood({ t: 'stood', n: stand.n, i });
  S.host.foes({ x: [{ i, ld: 1, an: stand.n, ao: ME, h: 500, k: 500, d: 0, sn: 0 }] });
  return { r, f, stand };
}
const noFate = (f) => [f.roaring ?? null, f.yielded ?? null, f.leaving ?? null, f.dead];

test('gs revenant page: a revenant stood from its record is the server’s to hold, asked with the terms it stood on, as are one that took the name as it stood and a dungeon’s; a sworn one and a leader stay the page’s own', async (t) => {
  const p = me();
  const pool = rig(p);
  const S = served(pool, t);
  const { r, f, stand } = await held(S, pool, p, 3, 4, { wrath: 2, wounds: ['bled'], learned: ['mailed'] });
  assert.deepEqual([ledKind(f), ledEligible(f), S.host.door.held(f)], [true, true, true]);
  assert.deepEqual(stand.rv, { id: r.id, rk: 3, wr: 2, wd: SH.woundMask(['bled']), ad: F.adaptMask(['mailed']), wq: F.weakIndex(r.weak) });
  assert.deepEqual([stand.cp, stand.m, stand.ld, ledMarks(f)], [championIndex('mighty'), 2, 1, { cp: championIndex('mighty') }], 'beside its trait’s mark; the terms are no mark');
  assert.deepEqual(readGsStand(stand).revenant, { id: r.id, rank: 3, wrath: 2, wounds: SH.woundMask(['bled']), lessons: F.adaptMask(['mailed']), weak: F.weakIndex(r.weak), dread: false }, 'and the wire reads them');
  assert.deepEqual([r.wrath, f.entity.health, f.entity.maxHealth], [0, 500, 500], 'the health and its most are the server’s');
  // what it learns as it stands, and a rank a deed raises, start no new ask: the server's copy stays
  f.entity.revenant = { ...f.entity.revenant, rank: 4, learned: ['mailed', 'braced'] };
  S.step();
  assert.deepEqual([S.of('gone').length, S.of('stand').length, S.host.door.held(f)], [0, 1, true]);
  // a body that took the name as it stood and a dungeon's stand are held; a sworn one, and a leader or a mini boss
  // with a name, which no ask names together, are not
  const body = { seq: 9, mobileType: 2, ai: {}, puppet: null, dead: false, companion: null };
  assert.equal(ledKind({ ...body, entity: { revenant: { id: 'k', rank: 1 } } }), true, 'a killer that took the name as it stood');
  assert.deepEqual([ledKind({ ...body, entity: f.entity, src: { mobileType: 2, level: 16 } }), ledMarks({ ...body, entity: f.entity, src: { mobileType: 2, level: 16 } })], [true, { cp: championIndex('mighty') }], 'a dungeon’s, at its rank’s level, which its terms name');
  assert.deepEqual(ledMarks({ ...body, entity: { revenant: { id: 'k', rank: 1 } }, src: { level: 9 } }), { lv: 9 }, 'one named at a level of its page’s is asked for at it');
  assert.equal(ledKind({ ...body, entity: f.entity, companion: 1 }), false, 'a sworn one at my side');
  assert.equal(ledKind({ ...body, entity: { eliteFoe: true, raidLeader: {}, revenant: { id: 'k', rank: 1 } } }), false, 'a leader');
  assert.equal(ledKind({ ...body, entity: { eliteFoe: true, staffBoss: {}, revenant: { id: 'k', rank: 1 } } }), false, 'a mini boss');
  assert.deepEqual([ledKind({ ...body, entity: f.entity }), ledEligible({ ...body, entity: f.entity, puppet: 'bob-0002' })], [true, false]);
  // a plain held foe takes the server's blow whole, and dies of it here as ever
  const rat = await pool.spawnFoe(2, [111, 0, 210], { feetGiven: true, level: 6, champion: null, eliteFoe: false });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 7 });
  S.host.foes({ x: [{ i: 7, ld: 1, an: S.last('stand').n, ao: ME, h: 30, k: 30, d: 0 }] });
  // a swing's verdict names its number: one that names none answers a number the page told, and lands nothing
  S.host.blow({ t: 'blow', i: 7, xs: 1, d: 99999, q: 11 });
  assert.equal(rat.dead, true);
  // a held elite that takes the name as it stands keeps the server's copy, which is told the name once
  const elite = await pool.spawnFoe(2, [112, 0, 210], { feetGiven: true, level: 6, eliteFoe: true });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 8 });
  elite.entity.revenant = { id: 'took-the-name', rank: 1 };
  S.step();
  S.step();
  assert.deepEqual([S.of('gone').filter((g) => g.i === 8).length, S.host.door.held(elite), S.of('stand').length], [0, true, 3]);
  assert.deepEqual(S.of('named'), [{ t: 'named', i: 8, rv: { id: 'took-the-name', rk: 1, nm: 1 } }]);
  // a name it no longer wears, or another's, is no foe the copy was told of: the copy is let go
  elite.entity.revenant = { id: 'another', rank: 1 };
  S.step();
  assert.deepEqual([S.last('gone'), S.host.door.held(elite)], [{ t: 'gone', i: 8 }, false]);
});

test('gs revenant page: my held foe that takes a revenant’s name as it stands tells the server once, keeps its health, and the server’s word of its fall plays the kneel and the spare; a word that did not go is said again', async (t) => {
  const p = me();
  const pool = rig(p);
  const S = served(pool, t);
  const f = await pool.spawnFoe(2, HERE, { feetGiven: true, level: 6, eliteFoe: true });
  const n = S.last('stand').n;
  assert.equal(S.last('stand').rv, undefined, 'a plain elite as it is asked for');
  S.host.stood({ t: 'stood', n, i: 4 });
  S.host.foes({ x: [{ i: 4, ld: 1, an: n, ao: ME, h: 500, k: 500, d: 0 }] });
  // it kills me: a born revenant, its name on the body that did it, which stays as it was built
  f.entity.unquiet = true;
  const r = N.revenantDeed(p, f.entity, 'slew', { mobileType: 2, rolls: () => 0 });
  assert.ok(r && SH.namedRevenant(f.entity) && !SH.stoodRevenant(f.entity), 'named as it stood');
  S.drop = 'named';
  S.step();
  assert.deepEqual([S.of('named').length, S.host.door.held(f)], [0, true]);
  S.drop = null;
  S.step();
  S.step();
  const word = { t: 'named', i: 4, rv: { id: r.id, rk: 1, ...(F.adaptMask(r.learned) ? { ad: F.adaptMask(r.learned) } : {}), ...(F.weakIndex(r.weak) >= 0 ? { wq: F.weakIndex(r.weak) } : {}), nm: 1 } };
  assert.deepEqual([S.of('named'), S.of('gone').length, S.of('stand').length], [[word], 0, 1], 'said once, and the copy stays');
  assert.deepEqual(readGsNamed(word), { i: 4, revenant: { id: r.id, rank: 1, wrath: 0, wounds: 0, lessons: word.rv.ad ?? 0, weak: word.rv.wq ?? -1, dread: false, named: true } });
  // the server's blow leaves it its last health: its fall is the server's word
  S.host.blow({ t: 'blow', i: 4, xs: 1, d: 99999, q: 21 });
  assert.deepEqual([f.entity.health, f.dead, f.yielded ?? null], [1, false, null]);
  S.host.foes({ x: [{ i: 4, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual([!!f.yielded, f.dead, S.of('fate')], [true, false, [{ t: 'fate', i: 4, k: 2 }]]);
  // spared: it steps into its portal, and the server is told it is gone, with no body
  assert.equal(pool.chooseFate(f, 'spare'), true);
  f.sparing.at -= 5000;
  S.step();
  S.step();
  assert.deepEqual([S.last('gone'), S.of('claim').length, S.host.door.held(f)], [{ t: 'gone', i: 4 }, 0, false]);
  assert.equal(N.revenantById(r.id).sworn, true);
});

test('gs revenant page: the server’s blow leaves it its last health, and the server’s word that it is down plays its last stand once, said to the server with its rank; the next fall is its will’s, and it is gone with no claim', async (t) => {
  const p = me();
  const pool = rig(p);
  const S = served(pool, t);
  const { r, f } = await held(S, pool, p, 3, 4);
  // the verdict of a blow that fells it: its health is held at its last, and nothing is played yet
  assert.equal(S.host.blow({ t: 'blow', i: 4, xs: 1, d: 99999, q: 12 }), true);
  assert.deepEqual([f.entity.health, ...noFate(f), S.of('fate').length], [1, null, null, null, false, 0]);
  assert.equal(S.host.blow({ t: 'blow', i: 4, xs: 1, d: 7, q: 13 }), true);
  assert.equal(f.entity.health, 1, 'nor does a later blow take it');
  // the server's word: it rises, roaring, on its rank's share of the server's health, in phase two
  const scale = f.entity.damageScale;
  S.host.foes({ x: [{ i: 4, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual([f.entity.health, !!f.roaring, f.dead, !!f.entity.revenant.p2], [Math.round(500 * 0.3), true, false, true]);
  assert.ok(Math.abs(f.entity.damageScale - scale * F.PHASE_TWO.BLOWS) < 1e-9);
  assert.deepEqual(S.of('fate'), [{ t: 'fate', i: 4, k: 1, rk: 3 }]);
  assert.deepEqual(readGsFate(S.last('fate')), { i: 4, k: 1, rank: 3 });
  assert.equal(N.revenantById(r.id).history.at(-1).deed, 'laststand');
  // the same word again, before the server has risen: nothing more is played or said, and no health is taken
  S.host.foes({ x: [{ i: 4, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual([f.entity.health, S.of('fate').length, f._stands], [150, 1, 1]);
  // risen on the server: its health follows the server's again, never raised
  S.host.foes({ x: [{ i: 4, h: 150, d: 0, sn: 1 }] });
  S.host.foes({ x: [{ i: 4, h: 120, d: 0, sn: 1 }] });
  S.host.foes({ x: [{ i: 4, h: 140, d: 0, sn: 1 }] });
  assert.equal(f.entity.health, 120);
  // the roar spent, it falls again: once a stand, so its will is asked, and unbroken it tears away
  f.roaring.until -= 5000;
  S.step();
  S.host.blow({ t: 'blow', i: 4, xs: 1, d: 500, q: 14 });
  assert.deepEqual([f.entity.health, f.leaving ?? null], [1, null]);
  S.host.foes({ x: [{ i: 4, h: 0, d: 0, dn: 1, sn: 1 }] });
  assert.deepEqual([!!f.leaving, f.yielded ?? null, S.of('fate').length], [true, null, 1], 'no word but the stand’s: a tearing away ends with the foe gone');
  f.leaving.at -= 1000;
  S.step();
  S.step();
  assert.deepEqual([f.dead, f.escaped, S.last('gone'), S.of('claim').length, S.host.door.held(f)], [true, true, { t: 'gone', i: 4 }, 0, false]);
  assert.equal(N.revenantById(r.id).history.at(-1).deed, 'fled');
});

test('gs revenant page: one with no stand and no will kneels on the server’s word and says so; killed, its pile is the page’s as it was and the server is told it is gone; my own whole kill passes the stand', async (t) => {
  const p = me();
  const piles = [];
  const pool = rig(p, piles);
  const S = served(pool, t);
  const { r, f } = await held(S, pool, p, 1, 5);
  S.host.foes({ x: [{ i: 5, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual([!!f.yielded, f.entity.health, f.dead, S.of('fate')], [true, 1, false, [{ t: 'fate', i: 5, k: 2 }]]);
  S.host.foes({ x: [{ i: 5, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.equal(S.of('fate').length, 1, 'said once');
  assert.equal(pool.chooseFate(f, 'kill'), true);
  f.executing.at -= 5000;
  S.step();
  S.step();
  S.step();
  assert.deepEqual([f.dead, f.executed, piles.length, S.last('gone'), S.of('claim').length], [true, true, 1, { t: 'gone', i: 5 }, 0]);
  assert.equal(N.revenantById(r.id).fate, 'executed');
  // rank 3: any other fall is a last stand, and my own whole kill passes it and kneels the foe
  const { f: g } = await held(S, pool, p, 3, 6);
  S.host.foes({ x: [{ i: 6, h: 0, d: 0, dn: 2, sn: 0 }] });
  assert.deepEqual([!!g.yielded, g.roaring ?? null, g._stands ?? 0, S.last('fate')], [true, null, 0, { t: 'fate', i: 6, k: 2 }]);
});

test('gs revenant page: a word that did not go is said again, a copy the server’s verdict took down waits for the server’s word of the fall, and a new hold forgets the old falls', async (t) => {
  const p = me();
  const pool = rig(p);
  const S = served(pool, t);
  const { f } = await held(S, pool, p, 3, 4);
  // the socket drops the word: the next record says it again, and the foe stands once
  S.drop = 'fate';
  S.host.foes({ x: [{ i: 4, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual([f._stands, S.of('fate').length, f.entity.health], [1, 0, 150]);
  S.drop = null;
  S.host.foes({ x: [{ i: 4, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual([f._stands, S.of('fate'), f.entity.health], [1, [{ t: 'fate', i: 4, k: 1, rk: 3 }], 150]);
  // its page's own shaft lands nothing on its copy and tells nothing: the server flies it, and a verdict that
  // takes the last of it holds the copy for the record's word of the fall, which raises it once
  const { f: g } = await held(S, pool, p, 4, 7);
  const sent = S.sent.length;
  pool.damageFoe(g, 99999, [110, 0, 213], null, { kind: 'arrow' });
  assert.deepEqual([g._stands ?? 0, g.entity.health, S.sent.length], [0, 500, sent]);
  S.host.blow({ t: 'blow', i: 7, xs: 1, d: 99999, sh: 1 });
  assert.deepEqual([g._stands ?? 0, !!g.roaring, g.entity.health, S.of('fate').length], [0, false, 1, 1], 'no stand of its page’s own');
  S.host.foes({ x: [{ i: 7, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.deepEqual([g._stands, g.entity.health, g.leaving ?? null, S.last('fate')], [1, 175, null, { t: 'fate', i: 7, k: 1, rk: 4 }]);
  // a record of a foe this page does not hold as its own revenant is no fall
  S.host.foes({ x: [{ i: 99, h: 0, d: 0, dn: 1, sn: 0 }] });
  assert.equal(S.of('fate').length, 2);
  // let go, the falls it answered are forgotten: the next hold's copy starts its own count
  assert.equal(g._gsDown, 0);
  S.host.stop();
  assert.deepEqual([g._gsDown, f._gsDown], [null, null]);
});
