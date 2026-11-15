// A quest's foe a quest hands its player as a bodyguard (quest/actions.js ChangeFoeTeam: its team the players' ally's,
// its kind's own copy left): the page asks the server to hold it as an ally (scenes/gsAllies.js allyKind), whatever
// it stood as before, so its blows at a held foe are the server's rolls and no number of them is told. This drives the
// real street pool in a building's frame, with the socket's frames kept.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createGsLedHost, ledNumberOf, LED_REPORT_MS } from '../../src/scenes/gsLedHost.js';
import { readGsStand } from '../../src/net/gsWire.js';

function monsterBsa() {
  const cfg = new Uint8Array(74);
  const v = new DataView(cfg.buffer);
  cfg[10] = 0x08;
  v.setUint16(52, 4, true);
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, 50, true);
  const out = new Uint8Array(4 + cfg.length + 18);
  const w = new DataView(out.buffer);
  w.setInt16(0, 1, true);
  w.setUint16(2, 0x0100, true);
  out.set(cfg, 4);
  for (const [i, c] of [...'ENEMY000.CFG'].entries()) out[4 + cfg.length + i] = c.charCodeAt(0);
  w.setInt32(4 + cfg.length + 14, cfg.length, true);
  return out;
}
const bsa = monsterBsa();
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };
const pe = { level: 4, reflexes: 2, health: 50, maxHealth: 50, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [], stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50, willpower: 50, intelligence: 50, personality: 50 }, career: {}, isPlayer: true };
const pool = () =>
  createExteriorFoes({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
    collider: { raycast: () => Infinity, heightAt: () => 0, raycastHit: () => ({ dist: Infinity, normal: null }), sphereOverlaps: () => false, capsuleCast: () => ({ dist: Infinity, key: null }), sphereCast: () => ({ dist: Infinity, key: null }), move: (feet) => feet, groundNormal: () => [0, 1, 0] },
    fetchBytes: async (n) => (n === 'MONSTER.BSA' ? bsa : Promise.reject(new Error(`no ${n} here`))),
    getTexture: async () => stubTex,
    uploadRecordFrame: () => {},
    currentMinute: () => 523530,
    currentPixelKey: () => '3,12',
    playerEntity: pe,
    audio: null,
    onPlayerHurt: () => {},
    rolls: () => 0.5,
    rand: () => 0.9,
    say: () => {},
  });
const FAR_OFF = [150, 0, 250];
const senses = { candidates: () => [], playerEntity: pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };

test('turned allies: a quest’s foe handed to its player as a bodyguard, in the scaling it stood in, is let go as a foe and asked for again as a plain ally', async (t) => {
  const foes = pool();
  const sent = [];
  const clock = { now: 0 };
  const host = createGsLedHost({ mode: 'interior' }, { send: (f) => sent.push(f) > 0, selfId: () => 'mac-0001', frameOf: () => ({ at: [100, 0, 200], turn: null }), now: () => clock.now, log: () => {} });
  t.after(() => host.stop());
  const step = () => {
    foes.update(0.001, FAR_OFF, [FAR_OFF[0], FAR_OFF[1] + 1.6, FAR_OFF[2]], senses);
    return host.pump(clock.now);
  };
  const last = (kind) => sent.filter((f) => f.t === kind).at(-1);
  host.welcome(true, 'interior:m1.2');
  step();
  const guard = await foes.spawnFoe(0, [110, 0, 210], { feetGiven: true, questMarker: true });
  step();
  assert.deepEqual([last('stand').n, last('stand').al, last('stand').q], [ledNumberOf(guard), undefined, 1], 'first held as the quest’s foe');
  host.stood({ t: 'stood', n: ledNumberOf(guard), i: 3 });
  host.foes({ x: [{ i: 3, ld: 1, an: ledNumberOf(guard), ao: 'mac-0001', h: 60, k: 60, d: 0 }] });
  // the quest turns it: its team alone, and the scaling it stood in is kept on it
  guard.entity.team = 'PlayerAlly';
  guard.entity.progression = { tier: 5 };
  clock.now = LED_REPORT_MS;
  step();
  assert.deepEqual(last('gone'), { t: 'gone', i: 3 }, 'the foe’s copy let go');
  clock.now = LED_REPORT_MS * 2;
  step();
  const ask = last('stand');
  assert.deepEqual([ask.al, ask.q, ask.z, ask.wl], [1, 1, undefined, undefined], 'asked for as a quest’s ally, with no other mark');
  assert.ok(readGsStand(ask)?.ally, 'an ask the server reads');
});
