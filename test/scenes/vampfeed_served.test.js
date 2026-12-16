// @ts-check
// A vampire feeds on every blow that connects (vampirism.js onVampireHit), and an unfed one cannot rest. Outside a
// dungeon a foe or a watchman the game server holds is struck unrolled on the page; that blow must feed the vampire
// as the page's own roll does.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { ledRig, summonWatch, weaponOver, me, eye, ME, ROOM } from './ledPoolRig.mjs';
import { createVampirismCurse, racialRestBlock, NOT_SATED_TEXT_ID } from '../../src/systems/vampirism.js';
import { VAMPIRE_CLANS } from '../../src/systems/infection.js';
import { setWorldMinutes, MINUTES_PER_DAY } from '../../src/systems/worldTick.js';

/** Three days past the curse's last feed: long enough that the vampire is refused rest. */
const THIRSTY_AT = 3 * MINUTES_PER_DAY;
/** The server's number for the held foe or watchman in these tests. */
const HELD_NUMBER = 4;

afterEach(() => setWorldMinutes(0));

/** The rig's player made a vampire who last fed at minute 0, with the clock now at THIRSTY_AT. */
function thirstyVampire(player) {
  const curse = createVampirismCurse(player, VAMPIRE_CLANS.Lyrezi, { now: 0 });
  setWorldMinutes(THIRSTY_AT);
  assert.deepEqual(racialRestBlock(player, THIRSTY_AT), { textId: NOT_SATED_TEXT_ID }, 'thirsty before the blow');
  return curse;
}

test('a vampire\'s melee blow on a foe the game server holds feeds them, so they may rest again', async (t) => {
  const rig = ledRig(t);
  const curse = thirstyVampire(rig.pe);
  const foe = await rig.heldFoe({ i: HELD_NUMBER });
  assert.equal(rig.host.door.held(foe), true);
  rig.swing(foe, 5);
  assert.equal(curse.lastTimeFed, THIRSTY_AT, 'fed at the blow');
  assert.equal(racialRestBlock(rig.pe, THIRSTY_AT), null, 'may rest');
});

test('a held foe\'s blow that the server rolled at zero still feeds: any blow that connects is a feed', async (t) => {
  const rig = ledRig(t);
  const curse = thirstyVampire(rig.pe);
  const foe = await rig.heldFoe({ i: HELD_NUMBER });
  rig.swing(foe, 0);
  assert.equal(curse.lastTimeFed, THIRSTY_AT);
});

test('a vampire\'s melee blow on a watchman the game server holds feeds them too', async (t) => {
  const rig = ledRig(t, { watch: true });
  const curse = thirstyVampire(rig.pe);
  rig.host.welcome(true, ROOM);
  rig.step();
  await summonWatch(rig.pool, [me[0], 0, me[2] + 1], me);
  const watchman = rig.pool.guards[0];
  const stand = rig.last('stand');
  rig.host.stood({ t: 'stood', n: stand.n, i: HELD_NUMBER });
  rig.host.foes({ x: [{ i: HELD_NUMBER, ld: 1, an: stand.n, ao: ME, h: 40, k: 40, d: 0 }] });
  assert.equal(rig.host.door.held(watchman), true);
  rig.pool.resolvePlayerHit(weaponOver([watchman], 5), eye, [0, 0, 1], me, () => true, () => {});
  assert.equal(rig.last('hit').i, HELD_NUMBER, 'the blow went up unrolled');
  assert.equal(curse.lastTimeFed, THIRSTY_AT, 'fed at the blow');
  assert.equal(racialRestBlock(rig.pe, THIRSTY_AT), null, 'may rest');
});
