// The page's wear host (src/scenes/gsWearHost.js): the worn set told its game server at a welcome and as it changes,
// a refused one laid back as the server holds it with one line, and another player's look worn as the server holds it;
// and the shadow host's wiring of it, over a fake socket.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsWearHost, dressedLook, wearRefusedLine, WEAR_LOOK_MS } from '../../src/scenes/gsWearHost.js';
import { equipItem, equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { GS_WEAR_WHY } from '../../src/net/gsWear.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { CAPE_SLOTS } from '../../src/systems/capeShown.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const S = EQUIP_SLOTS;
const blade = (t, uid) => Object.assign(createWeapon(t, 1, () => 0.5), uid ? { uid } : {});
const A = '00000000000000a1';
const B = '00000000000000b2';

function hosted() {
  const sword = blade(WEAPONS.Longsword, A);
  const axe = blade(WEAPONS.War_Axe, B);
  const entity = { items: [sword, axe], career: null };
  equipItem(entity, sword, S.RightHand);
  const sent = [];
  const said = [];
  const peers = new Map();
  let now = 0;
  const host = createGsWearHost({ send: (f) => (sent.push(f), true), entity, session: () => ({ peers }), now: () => now, say: (s) => said.push(s) });
  return { host, entity, sword, axe, sent, said, peers, tick: (ms = 16) => ((now += ms), host.pump()) };
}

test('wear host: the set is told at the welcome and at each change, once, and nothing before the welcome', () => {
  const { host, entity, sword, axe, sent, tick } = hosted();
  tick();
  assert.equal(sent.length, 0, 'no server yet');
  host.welcome();
  tick();
  assert.deepEqual(sent, [{ t: 'wear', q: 1, worn: [[A, S.RightHand]] }]);
  tick(WEAR_LOOK_MS);
  assert.equal(sent.length, 1, 'the same set is not told again');
  equipItem(entity, axe, S.RightHand);
  tick();
  assert.deepEqual(sent.at(-1), { t: 'wear', q: 2, worn: [[B, S.RightHand]] });
  // a piece the home has not named yet is told by its slot, and by its id once named; the axe takes both hands
  const fresh = blade(WEAPONS.Dagger);
  entity.items.push(fresh);
  equipItem(entity, sword, S.RightHand);
  equipItem(entity, fresh, S.LeftHand);
  tick();
  assert.deepEqual(sent.at(-1), { t: 'wear', q: 3, worn: [[A, S.RightHand]], x: [S.LeftHand] });
  fresh.uid = '00000000000000c3';
  tick();
  assert.equal(sent.length, 3, 'a name given is no equip change');
  tick(WEAR_LOOK_MS);
  assert.deepEqual(sent.at(-1), { t: 'wear', q: 4, worn: [[A, S.RightHand], ['00000000000000c3', S.LeftHand]] });
  host.welcome();
  tick();
  assert.equal(sent.at(-1).q, 5, 'a new welcome is told the set afresh');
});

test('wear host: a refusal of the latest set lays the server’s set back and says why; an older one is let be', () => {
  const { host, entity, sword, axe, sent, said, tick } = hosted();
  host.welcome();
  tick();
  equipItem(entity, axe, S.RightHand);
  tick();
  host.worn({ t: 'worn', q: 1, ok: 0, why: 0, worn: [[A, S.RightHand]] });
  assert.equal(equipTableOf(entity)[S.RightHand], axe, 'an answer to a set told before is let be');
  host.worn({ t: 'worn', q: 2, ok: 0, why: GS_WEAR_WHY.indexOf('unheld'), worn: [[A, S.RightHand]] });
  assert.equal(equipTableOf(entity)[S.RightHand], sword, 'the server’s blade back in the hand');
  assert.equal(axe.equipSlot ?? null, null);
  assert.deepEqual(said, [wearRefusedLine('unheld')]);
  assert.match(said[0], /not in your pack/);
  tick(WEAR_LOOK_MS);
  assert.equal(sent.length, 2, 'the set laid back is the server’s: nothing more is told');
  host.worn({ t: 'worn', q: 2, ok: 1 });
  assert.equal(said.length, 1);
});

test('wear host: another player is drawn wearing what the server holds, again after the relay replaces the look, and let go when told', () => {
  const { host, peers, tick } = hosted();
  host.welcome();
  const look = { race: 'Breton', gender: 'male', faceIndex: 0, items: [{ group: 'Weapons', templateIndex: WEAPONS.Dagger, material: 1, equipSlot: S.RightHand }] };
  peers.set('play0002', { id: 'play0002', look });
  const row = { group: 'Weapons', templateIndex: WEAPONS.War_Axe, material: 9, equipSlot: S.RightHand };
  host.kit({ t: 'kit', k: [['play0002', [row]]] });
  tick();
  const p = peers.get('play0002');
  assert.deepEqual(p.look.items, [row]);
  assert.equal(p.look.race, 'Breton');
  const drawn = p.look;
  tick();
  assert.equal(p.look, drawn, 'one look while nothing changes');
  p.look = { ...look };
  tick();
  assert.deepEqual(p.look.items, [row], 'a look the relay sent again is worn as the server holds it');
  host.kit({ t: 'kit', k: [['play0002', null]] });
  p.look = look;
  tick();
  assert.equal(p.look, look, 'let go: the relay’s look stands');
});

test('wear host: a peer’s look keeps the glow its page gave the same piece, and a cape it hides stays hidden', () => {
  const look = { race: 'Nord', hc: 1, items: [{ group: 'Weapons', templateIndex: WEAPONS.War_Axe, material: 9, equipSlot: S.RightHand, glow: 'fire2' }] };
  const rows = [
    { group: 'Weapons', templateIndex: WEAPONS.War_Axe, material: 9, equipSlot: S.RightHand },
    { group: 'MensClothing', templateIndex: 150, material: 0, equipSlot: CAPE_SLOTS[0] },
  ];
  assert.deepEqual(dressedLook(look, rows).items, [{ ...rows[0], glow: 'fire2' }]);
  assert.deepEqual(dressedLook({ ...look, hc: undefined }, [{ ...rows[0], material: 4 }, rows[1]]).items, [{ ...rows[0], material: 4 }, rows[1]], 'another piece keeps no glow');
});

const floor = () => colliderOfPlace({ v: 1, room: 'dungeon:m4242', buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
class FakeSocket {
  static last = null;
  constructor() {
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) {
    this.sent.push(JSON.parse(s));
  }
  close() {}
}

test('wear host: the shadow host tells the set after its welcome, dresses a peer by `kit`, and lays a refused set back by `worn`', async () => {
  const motor = new PlayerMotor(floor(), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const sword = blade(WEAPONS.Longsword, A);
  const axe = blade(WEAPONS.War_Axe, B);
  const entity = { items: [sword, axe], career: null, health: 50, maxHealth: 50 };
  equipItem(entity, sword, S.RightHand);
  const modes = { mode: 'dungeon', dungeonCtx: { foes: [], actions: { collectSaveData: () => [] } }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  let clock = 0;
  const peers = new Map([['play0002', { id: 'play0002', look: { race: 'Nord', items: [] } }]]);
  const session = { room: 'dungeon:m4242', mintToken: async () => 'tok', peers };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log() {}, entity });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  const hear = (frame) => sock.onmessage({ data: JSON.stringify(frame) });
  const tick = () => {
    clock += 100;
    motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  };
  const wears = () => sock.sent.filter((f) => f.t === 'wear');
  tick();
  assert.equal(wears().length, 0, 'nothing before the welcome');
  hear({ t: 'welcome', stats: { speed: 50, running: 30, swimming: 30 }, foes: true });
  tick();
  assert.deepEqual(wears(), [{ t: 'wear', q: 1, worn: [[A, S.RightHand]] }]);
  const row = { group: 'Weapons', templateIndex: WEAPONS.War_Axe, material: 9, equipSlot: S.RightHand };
  hear({ t: 'kit', k: [['play0002', [row]]] });
  tick();
  assert.deepEqual(peers.get('play0002').look.items, [row], 'the peer wears what the server holds');
  equipItem(entity, axe, S.RightHand);
  tick();
  assert.deepEqual(wears().at(-1), { t: 'wear', q: 2, worn: [[B, S.RightHand]] });
  hear({ t: 'worn', q: 2, ok: 0, why: GS_WEAR_WHY.indexOf('hands'), worn: [[A, S.RightHand]] });
  assert.equal(equipTableOf(entity)[S.RightHand], sword, 'the refused set laid back');
});
