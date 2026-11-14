// AUDIT PISTOLET D11 (bible/01-Overview/audits/Audit-Pistolet.md): THE PISTOLET ON THE REAL RIG - createWeaponRig in Node
// (pistolRigHarness.js), every quad it hands the renderer and every sound: its own art, each hand of a pair its own item's,
// drawn in the striking hand's order at the art's own pose; the resting pistol never flashes; each hand's reload clacks; a
// shot kicks its own hand, a single gun at its own kick; the muzzle light from the side the gun is drawn on, at the gun's
// own reach; the pair slides away on a sheath; the Morrowind arm takes the firing hand's kick. Twelve mutants of the rig's
// Pistolet paths survived every suite before.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { pistolRig } from './pistolRigHarness.js';
import { createPistolet } from '../../../src/systems/pistolet.js';
import { mintGilded, SOVEREIGN_PISTOLET_ERA } from '../../../src/systems/gilded.js';
import { thunderlockMuzzleLight } from '../../../src/systems/thunderlock.js';
import { PISTOLET_FEEL, PISTOLET_FORGE_POSE, GUN_FEEL, createRecoil, armGunPose } from '../../../src/combat/gun/gunFeel.js';
import { fpArm } from '../../../src/combat/fpArm.js';
import { applyRarity, addProcLine } from '../../../src/systems/loot/lootRarity.js';
import { weaponElement } from '../../../src/systems/weaponGlow.js';
import { PISTOL_BLEED, bledFrames } from '../../../src/combat/gun/pistoletArt.js';
import { PISTOL_STRIP, FORGE_PISTOL_STRIP } from '../../../src/combat/gun/pistolStrip.js';
import { readFileSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { eotbBody } from '../../../src/player/eyeOfTheBeholder/eotbBody.js';
import { handsBusy } from '../../../src/systems/horse/rideHands.js';

const idleOf = (q) => q.filter((x) => /:0$/.test(String(x.tex)));
const firingOf = (q) => q.find((x) => !/:0$/.test(String(x.tex)));

test('the Pistolet draws ITS OWN strip, at its art\'s own pose (mutants: the rifle\'s sheet; the pose ignored)', async () => {
  const { frame, uploads, canvas } = await pistolRig({ right: createPistolet() });
  assert.ok(uploads.some((n) => /^pistolet:\d$/.test(n)) && !uploads.some((n) => /thunderlock/.test(n)), `its six frames (${uploads.slice(0, 3)})`);
  const q = await frame();
  assert.equal(q.length, 1);
  // the forge's strip with its art on: the union box at its own scale, on a 320-wide screen - the frames with their
  // forearms carried past the cut (pistolStrip.js bleedArm), no wider than its cell and PISTOL_BLEED.right more
  const { union } = bledFrames(readPng(readFileSync(`public/art/${FORGE_PISTOL_STRIP.file}`)), { geometry: FORGE_PISTOL_STRIP });
  assert.ok(union.w > FORGE_PISTOL_STRIP.cellW && union.w <= FORGE_PISTOL_STRIP.cellW + PISTOL_BLEED.right, `the union ${union.w} wide`);
  assert.ok(Math.abs(q[0].rect.w - union.w * PISTOLET_FORGE_POSE.scale * canvas.width / 320) < 1.5, `drawn ${q[0].rect.w.toFixed(1)} wide`);
});

test('with the forge\'s art off the Pistolet is the owner\'s strip, at the owner\'s size: the strip\'s 88 and PISTOL_BLEED.right, times 1.05 (mutants: the forge\'s strip drawn; its pose kept)', async () => {
  setPref('forgeArt', false);
  try {
    const { frame, canvas } = await pistolRig({ right: createPistolet() });
    const q = await frame();
    assert.equal(q.length, 1);
    assert.deepEqual([PISTOL_STRIP.cellW, PISTOLET_FEEL.scale], [88, 1.05]);
    assert.ok(Math.abs(q[0].rect.w - (88 + PISTOL_BLEED.right) * PISTOLET_FEEL.scale * canvas.width / 320) < 1.5, `drawn ${q[0].rect.w.toFixed(1)} wide`);
  } finally {
    setPref('forgeArt', true);
  }
});

test('a pair: each hand its own item\'s art, the left in the mirror, the striking hand over the other; the resting one never flashes (mutants: one art; a fixed order; the resting pistol flashing)', async () => {
  const gold = mintGilded(SOVEREIGN_PISTOLET_ERA);   // PIN MOVED (GUNS-UNFOUND): the gold Pistolet a save holds - the Sovereign's pistolet era; the record is the Saber again
  const { r, frame } = await pistolRig({ right: gold, left: createPistolet() });
  let q = await frame();
  assert.equal(q.length, 2);
  const right = q.find((x) => /gilded/.test(x.tex)), left = q.find((x) => !/gilded/.test(x.tex));
  assert.ok(right && left, `each hand its own picture (${q.map((x) => x.tex)})`);
  assert.ok(left.uv && !right.uv, 'the left drawn in the mirror');
  const restTint = left.tint;
  assert.ok(Array.isArray(restTint), 'the room\'s light on the pistols - a flash has a tint to lift');
  r.clickAttack();
  let checked = 0, flashed = false;
  for (let i = 0; i < 30 && r.playerWeapon.machine.state !== 'Idle'; i++) {
    q = await frame();
    assert.ok(/gilded/.test(q.at(-1).tex), 'the firing right drawn last');
    const resting = q.find((x) => !/gilded/.test(x.tex));
    assert.equal(resting.tex, 'pistolet:0', 'the resting left on its idle');
    assert.deepEqual(resting.tint, restTint, 'and unlit by the other\'s flash');
    if (q.at(-1).tint.some((v, k) => Math.abs(v - restTint[k]) > 0.05)) flashed = true;
    checked++;
  }
  assert.ok(checked > 3);
  assert.ok(flashed, 'while the firing pistol is lit by its own flash');
  while (!r.playerWeapon.handLoaded('L') || r.playerWeapon.machine.state !== 'Idle') await frame();
  r.clickAttack();
  q = await frame();
  assert.equal(r.playerWeapon.strike.hand, 'L');
  assert.ok(!/gilded/.test(q.at(-1).tex), 'the firing left drawn last');
});

test('each hand\'s reload clacks; a shot kicks its OWN hand - the Morrowind arm takes the firing hand\'s kick (mutants: the pair silent; the right always kicked; the arm off the lead)', async () => {
  const poses = [];
  const was = fpArm.setGunFeel;
  fpArm.setGunFeel = (p) => { poses.push(p); return was?.call(fpArm, p); };
  try {
    const { r, frame, audio } = await pistolRig({ right: createPistolet(), left: createPistolet() });
    r.clickAttack();
    while (r.playerWeapon.machine.state !== 'Idle') await frame();
    for (let i = 0; i < 40; i++) await frame();   // the right's spring settles
    poses.length = 0;
    r.clickAttack();
    assert.equal(r.playerWeapon.strike.hand, 'L');
    for (let i = 0; i < 12; i++) await frame();
    const neutral = JSON.stringify(armGunPose(0, null));
    assert.ok(poses.some((p) => JSON.stringify(p) !== neutral), 'the arm kicked by the left\'s shot');
    while (!(r.playerWeapon.handLoaded('R') && r.playerWeapon.handLoaded('L'))) await frame();
    for (let i = 0; i < 5; i++) await frame();
    const opens = audio.played.filter((k) => k === 'pistolet:open').length, closes = audio.played.filter((k) => k === 'pistolet:close').length;
    assert.ok(opens >= 2 && closes >= 2, `each hand's two clacks (${opens} open, ${closes} close)`);
  } finally {
    fpArm.setGunFeel = was;
  }
});

test('a single Pistolet kicks at ITS kick - the feel\'s, never the spring\'s default (the Thunderlock\'s 5) (mutant: the kick ignored)', async () => {
  // a SOURCE pin: the drawn rect carries the kick among the widget's own offsets, so a pixel measure cannot tell 3 from 5
  // cleanly - the punch's line can
  const { readFileSync } = await import('node:fs');
  // PIN MOVED (PISTOL-PORT): a Pistolet's shot is punched by its lane at the feel's kick (the page's `shot`); the rig's own
  // spring line is the Thunderlock's alone now
  const rig = readFileSync('src/combat/weapon/weaponRig.js', 'utf8');
  assert.match(readFileSync('src/combat/gun/pistolLane.js', 'utf8'), /pistolHandFired\(hands, h, feel\.kick\);/);
  assert.match(rig, /_tlRecoil\.kick = feel\.kick; _tlRecoil\.back = feel\.back; _tlRecoil\.punch\(\);/);
  assert.notEqual(PISTOLET_FEEL.kick, GUN_FEEL.kick, 'the two guns kick apart - the line is what tells them');
  assert.equal(createRecoil().kick, GUN_FEEL.kick, 'the spring\'s default is the rifle\'s');
});

for (const leftHanded of [false, true]) {
  test(`A9: ${leftHanded ? 'LEFT' : 'right'}-handed, each shot's light is thrown from the side its gun is drawn on, at the Pistolet's reach (mutants: the light always right; the rifle's reach)`, async () => {
    for (const pair of [true, false]) {
      const { r, frame, entity } = await pistolRig({ right: createPistolet(), left: pair ? createPistolet() : null, leftHanded });
      for (let n = 0; n < (pair ? 2 : 1); n++) {
        while (!r.playerWeapon.handLoaded(r.playerWeapon.leadHand === 'R' && n ? 'L' : r.playerWeapon.leadHand) || r.playerWeapon.machine.state !== 'Idle') await frame();
        r.clickAttack();
        let seen = null;
        for (let i = 0; i < 40 && !seen; i++) {
          const q = await frame();
          if ((entity._thunderlockFlash ?? 0) > 0.9) {
            const firing = firingOf(q) ?? q.at(-1);
            seen = { drawnLeft: firing.rect.x + firing.rect.w / 2 < 160, lightLeft: thunderlockMuzzleLight(entity, [0, 0, 0], 0).x < 0 };
          }
        }
        assert.ok(seen, 'the shot flashed');
        assert.equal(seen.lightLeft, seen.drawnLeft, `${pair ? 'a pair' : 'one gun'}, shot ${n + 1}: the light on the drawn side`);
        assert.equal(entity._thunderlockFlashRange, PISTOLET_FEEL.flashRange, 'at the Pistolet\'s own reach');
        while (r.playerWeapon.machine.state !== 'Idle') await frame();
      }
    }
  });
}

/** A Rare Pistolet whose proc line is `element` (the roll a minted Rare takes - lootRarity.js rollProcLine), identified. */
function elementalPistolet(element) {
  for (let seed = 1; seed < 5000; seed++) {
    let s = seed; const rolls = () => ((s = (s * 16807) % 2147483647) / 2147483647);
    const it = applyRarity(createPistolet(), 'rare', rolls);
    const line = addProcLine(it, rolls);
    if (line?.id !== 'elemental' || line.param !== element) continue;
    it.isIdentified = true;
    if (weaponElement(it, { ladder: true })?.element === element) return it;
  }
  throw new Error(`no ${element} Pistolet`);
}

test('PISTOLET-NAMES (the owner: "These new weapons get the element effects ... etc"): each pistol wears ITS OWN element\'s outline (WEAPON-GLOW1) - one fire gun burns; a pair of fire and frost each its own, a plain one none (mutant: WR-pair-wears-the-held-glow)', async () => {
  const fire = elementalPistolet('fire'), frost = elementalPistolet('frost');
  let { frame, glows } = await pistolRig({ right: fire });
  await frame();
  assert.deepEqual(glows.map((g) => g.look), ['fire'], 'one fire Pistolet');
  ({ frame, glows } = await pistolRig({ right: fire, left: frost }));
  await frame();
  assert.deepEqual(glows.map((g) => g.look).sort(), ['fire', 'frost'], 'a pair: each its own');
  ({ frame, glows } = await pistolRig({ right: fire, left: createPistolet() }));
  await frame();
  assert.deepEqual(glows.map((g) => g.look), ['fire'], 'and a plain left none');
});

test('sheathed, the pair slides away rather than vanishing (mutant: the pair popped off)', async () => {
  const { r, frame } = await pistolRig({ right: createPistolet(), left: createPistolet() });
  r.toggleSheath();
  const after = await frame();
  assert.equal(idleOf(after).length, 2, 'both still drawn the frame after the sheath - sliding');
  let n = 0;
  while ((await frame()).length && n < 120) n++;
  assert.ok(n > 3 && n < 120, `and gone after the slide (${n} frames)`);
});

test('the body\'s state carries the hand H leads with, the health, a gun\'s reload share while it runs and a pair\'s last hand (mutants: a field dropped; the share never set)', async () => {
  let state = null;
  const was = eotbBody.attach;
  eotbBody.attach = function (renderer, playerState) { state = playerState; return was.call(this, renderer, playerState); };
  try {
    const { r, frame, entity } = await pistolRig({ right: createPistolet(), left: createPistolet() });
    entity.health = 42;
    const s = state();
    assert.equal(s.leadHand, r.playerWeapon.leadHand);
    assert.equal(s.health, 42);
    assert.equal(s.gunReload, null, 'loaded: no reload');
    assert.equal(s.pairLast, null, 'no blow yet');
    r.clickAttack();
    const struck = r.playerWeapon.strike.hand;
    let share = null;
    for (let i = 0; i < 240 && share == null; i++) { await frame(); share = state().gunReload; }
    assert.ok(share >= 0 && share < 1, `the reload's share as it begins (${share})`);
    for (let i = 0; i < 20; i++) await frame();
    assert.ok(state().gunReload > share && state().gunReload <= 1, `and as it runs (${state().gunReload})`);
    assert.ok(struck === 'R' || struck === 'L');
    assert.equal(state().pairLast, struck, 'the hand that struck, kept between blows');
  } finally {
    eotbBody.attach = was;
  }
});

test('a run carries the Pistolet, the forge\'s art on: it dips under the view and comes up in the carry; off, no carry and no dip (mutants: the dip dropped; the carry with the art off)', async () => {
  const rise = async () => {
    const { frame, walk } = await pistolRig({ right: createPistolet() });
    const rest = (await frame())[0];
    walk.on = true;
    walk.running = true;
    const shots = [];
    for (let i = 0; i < 30; i++) shots.push((await frame())[0]);
    return { rest, shots };
  };
  const on = await rise();
  const deepest = Math.max(...on.shots.slice(0, 12).map((q) => q.rect.y));
  assert.ok(deepest > on.rest.rect.y + 30, `dipped at the swap (${on.rest.rect.y.toFixed(1)} to ${deepest.toFixed(1)})`);
  assert.match(String(on.shots.at(-1).tex), /sprint/, 'and carried');
  setPref('forgeArt', false);
  try {
    const off = await rise();
    assert.ok(off.shots.every((q) => !/sprint/.test(String(q.tex))), 'no carry');
    assert.ok(Math.max(...off.shots.map((q) => q.rect.y)) < off.rest.rect.y + 30, 'no dip');
  } finally {
    setPref('forgeArt', true);
  }
});

test('a gathering act\'s tool in the hand takes both hands from a mount\'s reins, as the weapon\'s arm does: no rein drawn under it (mutants: the act\'s tool left out of the arm)', async () => {
  let tool = null;
  const { r, frame } = await pistolRig({ actTool: () => tool });
  r.toggleSheath();
  for (let i = 0; i < 60; i++) await frame();
  assert.deepEqual(handsBusy(), { right: false, left: false }, 'sheathed, empty-handed: both reins held');
  tool = { tool: 'basket', state: 'Idle', frame: 0 };
  await frame();
  assert.deepEqual(handsBusy(), { right: true, left: true }, 'the tool up: neither');
});
