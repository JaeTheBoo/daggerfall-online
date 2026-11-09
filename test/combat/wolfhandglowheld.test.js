// The Morrowind wolf's hands glow even when the person held a weapon before the turn. The wolf is built from the
// person's build options, the weapon kept in them for the way back, so the rig's "hand the mesh holds" key was the
// person's weapon's, never the empty hand, and the fists' glow gate (fpArm handGlowShown) hid the claws' glow.
import '../modsOff.js';
import test from 'node:test';
import assert from 'node:assert/strict';
import { countingRenderer, werewolfBodyDeps as wolfDeps } from '../fixtures/mw/bodyRig.mjs';
import { createFpArm } from '../../src/combat/fpArm.js';
import { glowSpec, ARMORY_LEVEL } from '../../src/systems/weaponGlow.js';

const EDGE = glowSpec('edge', ARMORY_LEVEL);

for (const weapon of [null, { templateIndex: 120, group: 'Weapons', material: 0 }]) {
  test(`the wolf's hands wear the glow, the person ${weapon ? 'holding a weapon' : 'bare-handed'} before the turn, drawn or put away`, async () => {
    const fx = wolfDeps();
    const arm = createFpArm();
    arm.attach(countingRenderer(), () => null);
    const first = await arm.build({ race: 'fprace', deps: fx.deps, weapon });
    assert.equal(first.ok, true, `${first.stage}: ${first.error}`);
    const wolf = await arm.setWerewolf(true);
    assert.equal(wolf.ok, true, `${wolf.stage}: ${wolf.error}`);
    arm.setHandGlow(EDGE);
    arm.setSheathed(false);
    assert.equal(arm.handGlow(), EDGE, 'drawn');
    arm.setSheathed(true);
    assert.equal(arm.handGlow(), EDGE, 'put away: the claws are still the hands in shot');
    const back = await arm.setWerewolf(false);
    assert.equal(back.ok, true);
    if (weapon) assert.equal(arm.handGlow(), null, 'the person with the weapon again: the fists wear none');
  });
}
