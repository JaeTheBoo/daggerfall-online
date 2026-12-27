// A rig for pins of the held foes' page half (scenes/gsLedHost.js): the real encounter pool on a crafted
// MONSTER.BSA, in a building's frame or a cell's, the real led host over it, and the socket's frames kept.
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createCityGuards } from '../../src/scenes/cityGuards.js';
import { createGsLedHost, ledNumberOf } from '../../src/scenes/gsLedHost.js';
import { _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { audio } from '../../src/systems/audio.js';
import { setPlayerAttackHook } from '../../src/combat/formulas.js';
import { registerPlayerKillListener } from '../../src/systems/playerKills.js';

function craftCfg({ hpPerLevel = 4, speed = 90, str = 40, agi = 85, luck = 55, atkFlags = 0x08 } = {}) {
  const b = new Uint8Array(74);
  const v = new DataView(b.buffer);
  b[10] = atkFlags;
  v.setUint16(52, hpPerLevel, true);
  const attrs = [str, 50, 50, agi, 50, 50, speed, luck];
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, attrs[i], true);
  return b;
}
function craftMonsterBsa(records) {
  const NAME_FIELD = 14;
  const ENTRY = 18;
  const dataLen = records.reduce((a, [, b]) => a + b.length, 0);
  const out = new Uint8Array(4 + dataLen + ENTRY * records.length);
  const v = new DataView(out.buffer);
  v.setInt16(0, records.length, true);
  v.setUint16(2, 0x0100, true);
  let pos = 4;
  for (const [, bytes] of records) {
    out.set(bytes, pos);
    pos += bytes.length;
  }
  for (const [name, bytes] of records) {
    for (let i = 0; i < name.length; i++) out[pos + i] = name.charCodeAt(i);
    v.setInt32(pos + NAME_FIELD, bytes.length, true);
    pos += ENTRY;
  }
  return out;
}
const bsa = craftMonsterBsa([['ENEMY000.CFG', craftCfg()]]);
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };

export const playerEntity = () => ({
  level: 1, reflexes: 2, health: 50, maxHealth: 50, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [],
  stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50, willpower: 50, intelligence: 50, personality: 50 }, career: {}, isPlayer: true,
});
const poolRig = (extra = {}) => ({
  renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
  collider: {
    raycast: () => Infinity, heightAt: () => 0, raycastHit: () => ({ dist: Infinity, normal: null }), sphereOverlaps: () => false,
    capsuleCast: () => ({ dist: Infinity, key: null }), sphereCast: () => ({ dist: Infinity, key: null }), move: (feet) => feet, groundNormal: () => [0, 1, 0],
  },
  fetchBytes: async (n) => {
    if (n === 'MONSTER.BSA') return bsa;
    throw new Error(`no ${n} in this pin`);
  },
  getTexture: async () => stubTex,
  uploadRecordFrame: () => {},
  currentMinute: () => 0,
  currentPixelKey: () => '3,12',
  audio: null,
  onPlayerHurt: () => {},
  rolls: () => 0.01,
  rand: () => 0.01,
  ...extra,
});
const senses = (pe) => ({ candidates: () => [], playerEntity: pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true });

function stubClassCfg() {
  const b = new Uint8Array(80);
  const v = new DataView(b.buffer);
  v.setUint16(52, 10, true);
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, 50, true);
  return b;
}
const watchBytes = async (n) => {
  if (n === 'CLASS18.CFG') return stubClassCfg();
  if (n === 'MONSTER.BSA') return bsa;
  throw new Error(`no ${n} in this pin`);
};
/** A watchman of `guards`, converted from a guard who stood at `at`, the player at `feet`. */
export const summonWatch = (guards, at, feet) => guards.spawnCityGuards(true, { playerFeet: feet, playerFwd: [0, 0, 1], pool: [{ pos: at, fwdYaw: 0, guard: true, disable: () => {} }] });

/** A weapon whose swing reaches `reach`, rolling `rolled` on each foe it is left to roll. */
export function weaponOver(reach, rolled = 5) {
  return {
    strikingWeapon: { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' },
    machine: { state: 2 },
    onAttackResult: () => {},
    resolveHit(live, _player, _canSee, _rolls, _back, _say, _poison, { served } = {}) {
      return reach.filter((f) => live.includes(f)).map((foe) => (served?.(foe) ? { foe, damage: 0, served: true } : { foe, damage: rolled }));
    },
  };
}

/** The building's origin on the page: the room's frame is the page's less this. */
export const AT = [100, 0, 200];
export const ME = 'mac-0001';
export const MATE = 'bob-0002';
export const ROOM = 'interior:m1.2';
export const me = [111, 0, 210];
export const eye = [111, 1.6, 210];

/**
 * The pool, the led host over it and what they said. `self` is the relay id the page answers to (null for a page
 * the server names nobody), `room` the room the welcome is for, `host` further options of the led host.
 */
export function ledRig(t, { self = ME, room = ROOM, pool: poolOpts = {}, host: hostOpts = {}, watch = false } = {}) {
  const sent = [];
  const hits = [];
  const kills = [];
  const said = [];
  const hurts = [];
  const pe = playerEntity();
  const terms = poolRig({ playerEntity: pe, onPlayerHurt: (n) => hurts.push(n), ...poolOpts });
  // the watch's pool is the same door in the upper half of the ask numbers: its watchmen come at a criminal
  if (watch) pe.crimeCommitted = 4;
  const pool = watch ? createCityGuards({ ...terms, fetchBytes: watchBytes, currentMinute: () => 523530, rolls: () => 0.5, rand: () => 0.9, say: () => {} }) : createExteriorFoes(terms);
  pool.setNet?.({
    room: () => room, selfId: () => self, peers: () => [{ id: MATE, feet: [111, 0, 210], height: 1.8 }], now: () => 0, staleMs: 0,
    onPeerHit: (h, fate) => { hits.push(h); fate?.sent?.(); return true; },
    toWire: (feet) => [feet[0], feet[1], feet[2]], toScene: (p) => [p[0], p[1], p[2]],
  });
  const modes = { mode: room.startsWith('interior:') ? 'interior' : room.startsWith('dungeon:') ? 'dungeon' : 'exterior' };
  const clock = { now: 0 };
  const frameOf = () => (modes.mode === 'exterior' ? { to: (p) => [p[0], p[1], p[2]], turn: null } : { at: AT, turn: null });
  const host = createGsLedHost(modes, { send: (f) => sent.push(f) > 0, selfId: () => self, frameOf, now: () => clock.now, log: () => {}, entity: pe, ...hostOpts });
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  const numbers = [];
  setPlayerAttackHook((r) => numbers.push([r.hit, r.damage]));
  registerPlayerKillListener('led-rig', (_e, info) => kills.push(info.kind));
  t.after(() => {
    Object.assign(audio, was);
    setPlayerAttackHook(null);
    registerPlayerKillListener('led-rig', null);
    host.stop();
  });
  _resetServedSwings();
  /** The pool steps a frame, so the host knows it is the one standing foes here, and the host's frame follows. */
  const step = (nowMs = clock.now, at = me) => {
    clock.now = nowMs;
    pool.update(0.001, at, [at[0], at[1] + 1.6, at[2]], senses(pe));
    return host.pump(nowMs);
  };
  const last = (kind) => sent.filter((f) => f.t === kind).at(-1);
  /** A foe of mine of kind `type`, stood and held by the server as number `i`, at `health`. `before(f)` runs after its ask and
   *  before the answer: the foe is marked there as its ask names it. */
  const heldFoe = async ({ i = 1, health = 30, before = null, type = 0 } = {}) => {
    host.welcome(true, room);
    step();
    const f = await pool.spawnFoe(type, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
    before?.(f);
    host.stood({ t: 'stood', n: last('stand').n, i });
    host.foes({ x: [{ i, ld: 1, an: ledNumberOf(f), ao: self ?? '', h: health, k: health, d: 0 }] });
    return f;
  };
  /** My swing at `f`, and the server's verdict on it of `d`. */
  const swing = (f, d) => {
    pool.resolvePlayerHit(weaponOver([f], 5), eye, [1, 0, 0], me, () => true, () => {});
    return host.blow({ t: 'blow', i: f._gs, xs: 1, d, q: last('hit').q });
  };
  return { sent, hits, kills, said, hurts, pe, pool, modes, host, clock, numbers, step, last, heldFoe, swing };
}

/** Another player's pool, with no led host of its own: it stands a foe and says its stream, for a puppet here. */
export function ownerPool(id = MATE, room = ROOM) {
  const pool = createExteriorFoes(poolRig({ playerEntity: playerEntity() }));
  pool.setNet({
    room: () => room, selfId: () => id, peers: () => [], now: () => 0, staleMs: 0, onPeerHit: () => true,
    toWire: (feet) => [feet[0], feet[1], feet[2]], toScene: (p) => [p[0], p[1], p[2]],
  });
  return pool;
}
export const settle = () => new Promise((r) => setTimeout(r, 0));
