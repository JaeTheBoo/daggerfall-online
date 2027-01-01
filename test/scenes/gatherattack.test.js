// Gathering with enemies near. A profession's act starts whoever stands by, and an enemy's attack on the player ends it,
// harm or none: nothing is asked of the service, no tool wears, the node stays and the act can be started again. The
// host is driven through the shared rig. A shaft is flown here, and a host that cannot be stood in a test is read. The
// blows are told in gsled.test.js and gsserved_blow.test.js, the spells in gsfoecasts.test.js.
import '../modsOff.js';
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ACT_ATTACKED_LINE, ACT_STOPPED_LINE } from '../../src/scenes/gatherHost.js';
import { registerEnemyAttackListener, tellEnemyAttack } from '../../src/combat/enemyAttackNotice.js';
import { ArrowFlight } from '../../src/combat/arrowFlight.js';
import { setForagingHost } from '../../src/systems/foraging/foragingInstall.js';
import { rig, arrive, strikeOut, tick, OUTDOORS, PX } from '../gatherRig.mjs';
import { hearEnemyAttacks } from '../enemyAttacks.mjs';
import { codeOnly } from '../codeOnly.mjs';
import { hostText } from '../hostText.mjs';

const FRAME_S = 0.016;

/** The rig with an enemy near the player, standing at the first vein. */
async function atVein() {
  const gathering = await rig();
  setForagingHost({ world: () => ({ ...OUTDOORS, enemiesNear: true }) });
  const vein = gathering.host.nodesOf(PX, 150).find((node) => node.what === 'vein');
  await arrive(gathering, vein);
  return { ...gathering, vein };
}
const conditions = (entity) => entity.items.map((item) => item.currentCondition);

test('an act starts with enemies near; an attack that does no harm ends it: the line said, nothing asked, no tool worn, the node there to start again', async () => {
  const gathering = await atVein();
  const { host, said, gate, entity, input, vein } = gathering;
  try {
    const before = conditions(entity);
    assert.equal(host.press(), true);
    assert.equal(host.acting(), true, `enemies near refuse no act: ${said.join(' | ')}`);
    input.v = { held: false, attack: true, choice: false };
    host.tick(FRAME_S);
    input.v = { held: false, attack: false, choice: false };
    assert.equal(host.acting(), true, 'a strike into the act');
    said.length = 0;
    tellEnemyAttack();
    host.tick(FRAME_S);
    assert.equal(host.acting(), false);
    assert.deepEqual(said, [ACT_ATTACKED_LINE()], 'said once, and why');
    assert.notEqual(ACT_ATTACKED_LINE(), ACT_STOPPED_LINE);
    for (let i = 0; i < 4; i++) await tick();
    assert.equal(gate.answers.length, 0, 'no harvest asked');
    assert.deepEqual(conditions(entity), before, 'no tool worn');
    assert.ok(host.nodesOf(PX, 150).some((node) => node.key === vein.key), 'the vein stands');
    strikeOut(gathering, vein);
    for (let i = 0; i < 4; i++) await tick();
    assert.equal(gate.answers.length, 1, 'started again and played out, it is asked');
  } finally {
    host.dispose();
  }
});

test('an attack with no act playing ends none: not the act started after it, nor the harvest of one already played out', async () => {
  const gathering = await atVein();
  const { host, said, gate, vein } = gathering;
  try {
    tellEnemyAttack();
    assert.equal(host.press(), true);
    host.tick(FRAME_S);
    assert.equal(host.acting(), true, 'the attack came before the act');
    host.cancel();
    strikeOut(gathering, vein);
    tellEnemyAttack();
    host.tick(FRAME_S);
    for (let i = 0; i < 4; i++) await tick();
    assert.equal(gate.answers.length, 1, 'the act was over: its harvest is asked');
    assert.ok(!said.includes(ACT_ATTACKED_LINE()), said.join(' | '));
  } finally {
    host.dispose();
  }
});

test('the notice: each listener hears every attack by its name, and none once it has let go', () => {
  const heard = [];
  registerEnemyAttackListener('first', () => heard.push('replaced'));
  registerEnemyAttackListener('first', () => heard.push('first'));
  registerEnemyAttackListener('second', () => heard.push('second'));
  tellEnemyAttack();
  registerEnemyAttackListener('first', null);
  tellEnemyAttack();
  registerEnemyAttackListener('second', null);
  tellEnemyAttack();
  assert.deepEqual(heard, ['first', 'second', 'second']);
});

test('a shaft: one aimed at the player that reaches them is an attack, before its roll; one loosed at another foe is not', (t) => {
  const attacks = hearEnemyAttacks(t);
  const shoot = (aimFoe) => {
    const flight = new ArrowFlight({ getGpuMesh: () => null, collider: { raycast: () => Infinity, heightAt: () => 0 } });
    const archer = { ai: { feet: [0, 0, 0] }, entity: {} };
    flight.fire([0, 1.1, 0.5], [0, 0, 1], { enemy: true, shooterFoe: archer, aimFoe });
    let landed = 0;
    for (let i = 0; i < 120 && !flight.arrows[0].dead; i++) flight.update(1 / 60, { playerFeet: [0, 0, 6], playerHeight: 1.8, onPlayerHit: () => landed++ });
    return landed;
  };
  assert.deepEqual([shoot(null), attacks.count], [1, 1]);
  assert.deepEqual([shoot({ entity: {} }), attacks.count], [0, 1]);
});

test('the hosts: another player\'s blow in a duel and in the open zone, one evaded too, the sea serpent\'s venom, the dragon\'s blow and a watchman\'s own are told', () => {
  const bodyOf = (text) => (from, to) => codeOnly(text.slice(text.indexOf(from), text.indexOf(to, text.indexOf(from)))).replace(/\s+/g, ' ');
  const body = bodyOf(hostText('src/scenes/world.js'));
  assert.match(body('const duelHpIn = ', 'const duelEnded = '), /if \(g\.to === \(online\?\.id \?\? ''\)\) tellEnemyAttack\(\);/);
  assert.match(body('const wildHpIn = ', 'noteWildBlow();'), /if \(g\.to === me && g\.by !== me\) tellEnemyAttack\(\);.*g\.ev/, 'before an evaded blow is passed over');
  assert.match(body('hurt: (n) => {\n      if (!(playerEntity.health > 0) || !(n > 0)) return;', 'surfacePlayer();'), /tellEnemyAttack\(\); hurtPlayer\(playerEntity, n, \{ cause: 'seaSerpent' \}\);/);
  assert.match(bodyOf(hostText('src/scenes/dragonHost.js'))('function landOnMe(B) {', 'const raw = '), /tellEnemyAttack\(\);/);
  assert.match(bodyOf(hostText('src/scenes/cityGuards.js'))('if (_foeTarget || _led?.swing(g)) continue;', 'blowConnects('), /^if \(_foeTarget \|\| _led\?\.swing\(g\)\) continue; tellEnemyAttack\(\);/, 'before its reach is asked');
});
