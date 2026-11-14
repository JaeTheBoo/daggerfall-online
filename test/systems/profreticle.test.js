// PROF-RETICLE (2026-10-01, Mac: "move away from the overcomplicated minigame visuals and instead use the mechanics on
// something that doesnt cover the screen"; asked, "Around the crosshair"): THE ACT ON THE CROSSHAIR. No box, no title,
// no picture: the marks built once an act and moved every frame, round the crosshair's middle (ui/worldPlaque.js
// reticleAnchor); the knife's line and the Basket's finds where they stand on the node, through the frame's own lens
// (focal * tan of the angle off the look, one focal length both ways); the aim's ring, the hold's arc, the float and the
// fight on the water about the crosshair; the count's pips and one hint under it, fading once it has stood; still forms
// under reduced motion; every cue a sound (systems/gatherSounds.js).
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createProfHud } from '../../src/ui/professions/profHud.js';
import { buildActReticle, marksOf, offsetOf, reachPx, HINT_MS, FOCAL_FALLBACK, NOTCH_PX, WATER_PX, ZONE_SHARE } from '../../src/ui/professions/profReticle.js';
import { MELEE_HIT_SHARE } from '../../src/characters/weaponStates.js';
import { reticleAnchor } from '../../src/ui/worldPlaque.js';
import { PROF_CUES, profCue, setProfCueSink } from '../../src/systems/professions/profSounds.js';
import { PROF_CSS } from '../../src/ui/enhanced/enhancedPlusStyle.js';
import { PROF_ACT_CSS } from '../../src/ui/professions/profActStyle.js';
import { SOUND } from '../../src/systems/soundClips.js';
import { createMineAct } from '../../src/systems/mineAct.js';
import { createChopAct } from '../../src/systems/chopAct.js';
import { createHerbAct, BASKET_SPOTS } from '../../src/systems/herbAct.js';
import { createTraceAct } from '../../src/systems/traceAct.js';
import { createFishAct } from '../../src/systems/fishAct.js';
import { MINE_ACT, CHOP_ACT, FISH_ACT } from '../../src/net/professionLaw.js';
import { hostText } from '../hostText.mjs';   // PIN MOVED (HOST-SPLIT PROFESSIONS): the world host whole

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
/** A roll that walks on. */
const cycle = () => { let r = 0.05; return () => { r = (r + 0.37) % 1; return r; }; };
const all = (root, cls) => root.querySelectorAll(`.${cls}`);
/** The marks of a class that also wear `flag` (the test DOM reads one class a selector). */
const lit = (root, cls, flag) => [...all(root, cls)].filter((n) => String(n.className).split(' ').includes(flag));
const px = (s) => Number(String(s).replace('px', ''));
const near = (a, b, eps = 0.06) => Math.abs(a - b) <= eps;
const deg = Math.PI / 180;

test('PROF-RETICLE: the marks stand round the crosshair - no box, no title; built ONCE an act and moved every frame; a new act builds anew; null takes them down (mutants: rebuilt each frame, the old panel back)', () => {
  const hud = createProfHud({ doc: document });
  try {
    const meter = document.body.querySelector('.prof-meter');
    const a = createMineAct({ tier: 2 });
    hud.setMeter(a, '', { title: 'Iron Vein' });
    assert.ok(meter.className.split(' ').includes('prof-reticle'));
    assert.equal(meter.querySelector('.prof-acttitle'), null, 'no title');
    assert.ok(!meter.textContent.includes('Iron Vein') && !meter.textContent.includes('Mining'), 'the node is named by the menu, not the act');
    const ring = meter.querySelector('.prof-aimring');
    assert.ok(meter.querySelector('.prof-rc') && ring);
    a.tick(0.1, { attack: true, contact: { on: true, off: 0 } });
    hud.setMeter(a);
    assert.equal(meter.querySelector('.prof-aimring'), ring, 'the same marks, moved - never rebuilt');
    hud.setMeter(createTraceAct({ tier: 1 }));
    assert.equal(meter.querySelector('.prof-aimring'), null, 'a new act: built anew');
    assert.ok(meter.querySelector('.prof-face'));
    hud.setMeter(null);
    assert.equal(meter.hidden, true);
    assert.equal(meter.children.length, 0);
  } finally { hud.dispose(); }
});

test('PROF-RETICLE lens: an angle off the look stands focal x tan(angle) from the crosshair, yaw to the right and pitch up, one focal length both ways; the reticle\'s middle and focal off the canvas, a docked bar raising both (mutants: the axes crossed, the sign flipped, the bar unread)', () => {
  const [x, y] = offsetOf([5, 2.5], { yaw: 1, pitch: -1 }, 600);
  assert.ok(near(x, 600 * Math.tan(4 * deg), 1e-9) && near(y, -600 * Math.tan(3.5 * deg), 1e-9));
  assert.deepEqual(offsetOf([0, 0], null, 600), [0, -0]);
  assert.ok(near(reachPx(2.5, 600), 600 * Math.tan(2.5 * deg), 1e-9));
  assert.equal(reachPx(-3, 600), 0);
  const canvas = { width: 1600, height: 900, clientWidth: 800 };
  const fov = 2 * Math.atan(0.5);
  const r = reticleAnchor(canvas, fov);
  assert.equal(r.x, 400);
  assert.equal(r.y, 225, 'undocked, the middle is the middle');
  assert.ok(near(r.focal, 450, 1e-9), 'half the view\'s height over tan of half the field');
  assert.equal(reticleAnchor({ width: 0, height: 0 }, fov), null);
  assert.match(src('src/ui/worldPlaque.js'), /export function reticleAnchor\(canvas, fovRad\) \{\n {2}if \(!canvas\?\.width \|\| !canvas\?\.height\) return null;\n {2}const \{ largeHudHeight \} = hudReticle\(canvas\);/);
  assert.match(src('src/ui/worldPlaque.js'), /const viewH = Math\.max\(1, canvas\.height - largeHudHeight\) \/ dpr;\n[\s\S]{0,120}y: crosshairCentreY\(canvas\.height, largeHudHeight\) \/ dpr,/);
});

test('PROF-RETICLE mine, chop: no ring to time and no glint to chase - the strikes as pips, the aim\'s ring dim on the work and lit while a blow now would land in the crack or the cut, a blow\'s flash on the crosshair (gold in it, dim at the air) (mutants: the ring unlit, pips frozen)', () => {
  const root = document.createElement('div');
  const a = createMineAct({ tier: 1 });
  const p = buildActReticle(document, root, a);
  const ring = () => root.querySelector('.prof-aimring').className;
  a.tick(0.01, { contact: { on: false, off: 30 } });
  p.update(a, { focal: 600 });
  assert.equal(ring(), 'prof-aimring', 'off the rock: nothing lit');
  a.tick(0.01, { contact: { on: true, off: 20 } });
  p.update(a, { focal: 600 });
  assert.equal(ring(), 'prof-aimring wood', 'on the rock, off its heart');
  a.tick(0.01, { contact: { on: true, off: 0 } });
  p.update(a, { focal: 600 });
  assert.equal(ring(), 'prof-aimring on', 'at its heart: the crack');
  assert.match(root.querySelector('.prof-hint').textContent, /strike the heart of the rock/);
  a.tick(0.01, { attack: true, contact: { on: true, off: 0 } });
  p.update(a, { focal: 600 });
  assert.equal(lit(root, 'prof-pip', 'on').length, 2, 'a strike in the crack: two of the four');
  assert.ok(!root.querySelector('.prof-strike').className.includes(' on'), 'no flash on the press: the pick is still in the air');
  a.tick(MINE_ACT.swingS * MELEE_HIT_SHARE + 0.01, { contact: { on: true, off: 0 } });
  p.update(a, { focal: 600 });
  assert.ok(root.querySelector('.prof-strike').className.includes('gold'), 'the flash as it lands, with its sound and its chips');
  a.tick(MINE_ACT.swingS + 0.01, {});
  a.tick(0.01, { attack: true, contact: { on: false, off: 40 } });
  a.tick(MINE_ACT.swingS * MELEE_HIT_SHARE + 0.01, { contact: { on: false, off: 40 } });
  p.update(a, { focal: 600 });
  assert.ok(root.querySelector('.prof-strike').className.includes('dim'), 'a swing at the air: dim');
  assert.match(root.querySelector('.prof-hint').textContent, /aim the pick at the rock/);
  a.tick(0.01, { contact: { on: true, off: 20 } });
  p.update(a, { focal: 600 });
  assert.doesNotMatch(root.querySelector('.prof-hint').textContent, /aim the pick/, 'the look back on the rock: said no more');
  const chop = createChopAct({ tier: 1 });
  const cr = document.createElement('div');
  const cp = buildActReticle(document, cr, chop);
  chop.tick(0.01, { contact: { on: true, h: 1, a: 0 } });
  cp.update(chop, { focal: 600 });
  assert.equal(cr.querySelector('.prof-aimring').className, 'prof-aimring on', 'the look on the wood: the first chop opens the cut');
  chop.tick(0.01, { attack: true, contact: { on: true, h: 1, a: 0 } });
  chop.tick(CHOP_ACT.swingS + 0.01, { contact: { on: true, h: 0.3, a: 0 } });
  cp.update(chop, { focal: 600 });
  assert.equal(cr.querySelector('.prof-aimring').className, 'prof-aimring wood', 'below the cut: on the wood, not in the cut');
  assert.match(cr.querySelector('.prof-hint').textContent, /chop into the same cut/);
});

test('PROF-RETICLE hold, reap, basket: the kneel an arc round the crosshair; the Sickle\'s plants as pips, a bruise said; the Basket\'s finds as pips and a mark over the find the look is on, where it lies (mutants: the arc unfilled, the pips frozen, the mark unplaced)', () => {
  const root = document.createElement('div');
  const hand = createHerbAct({ kind: 'hand' });
  const hp = buildActReticle(document, root, hand);
  hand.tick(0.2, {});
  hand.tick(0.2, {});
  hp.update(hand, {});
  assert.equal(root.querySelector('.arc-fill').getAttribute('stroke-dasharray'), '50 100');
  const reapRoot = document.createElement('div');
  const reap = createHerbAct({ kind: 'steady', plants: 4 });
  const rp = buildActReticle(document, reapRoot, reap);
  const places = [[0, 0, 2], [1, 0, 2], [2, 0, 2], [3, 0, 2]];
  reap.tick(0.01, { held: true, contact: { look: [0, 0, 2], places, feet: [0, 0, 0] } });
  rp.update(reap, { label: 'E' });
  assert.equal(lit(reapRoot, 'prof-pip', 'on').length, 1, 'one plant reaped of four');
  assert.match(reapRoot.querySelector('.prof-hint').textContent, /hold E, to reap the plant you look at/);
  reap.tick(0.01, { held: false, contact: { look: [0, 0, 2], places, feet: [2, 0, 2] } });
  rp.update(reap, { label: 'E' });
  assert.match(reapRoot.querySelector('.prof-hint').textContent, /bruised underfoot/);
  const bRoot = document.createElement('div');
  const basket = createHerbAct({ kind: 'basket', rng: () => 0 });
  const bp = buildActReticle(document, bRoot, basket);
  const spots = BASKET_SPOTS.map((_, i) => [i, 0, 3]);
  const look = spots[basket.state.lying[0]];
  basket.tick(0.01, { held: false, aim: { yaw: 0, pitch: 0 }, points: BASKET_SPOTS.map((_, i) => [i * 2, -3]), contact: { look, places: spots } });
  bp.update(basket, { focal: 600 });
  const mark = bRoot.querySelector('.prof-findmark');
  assert.notEqual(mark.style.display, 'none', 'the find the look is on marked');
  assert.ok(near(px(mark.style.left), offsetOf([basket.state.lying[0] * 2, -3], { yaw: 0, pitch: 0 }, 600)[0]), 'where it lies');
  assert.equal(all(bRoot, 'prof-slot').length, 3);
  basket.tick(0.01, { held: false, attack: true, aim: { yaw: 0, pitch: 0 }, contact: { look, places: spots } });
  bp.update(basket, { focal: 600 });
  assert.equal(lit(bRoot, 'prof-slot', 'found').length, 1, 'taken');
});

test('PROF-RETICLE fish: the cast an arc while it winds, its metres beside it; the float under the crosshair while it waits, a nibble dipping it, over a school marked; the bite\'s ring; in the fight the catch zone about the crosshair, the fish where it runs with its strength a ring, the line\'s strain a bar that warms; the reel-in an arc (mutants: the fish unplaced, the strain frozen)', () => {
  const root = document.createElement('div');
  const a = createFishAct({ rng: () => 0.5, fight: 0.8 });
  const p = buildActReticle(document, root, a);
  const shown = (cls) => root.querySelector(`.${cls}`).style.display !== 'none';
  for (let i = 0; i < 10; i++) a.tick(0.1, { held: true, view: { yaw: 0 } });
  p.update(a, { label: 'E', focal: 600 });
  assert.ok(shown('prof-wind') && shown('prof-rlabel'));
  assert.match(root.querySelector('.prof-rlabel').textContent, /^\d+ m$/);
  a.tick(0.05, { held: false, view: { yaw: 0 } });
  for (let i = 0; i < 20; i++) a.tick(0.05, { held: false, view: { yaw: 0 } });
  p.update(a, { label: 'E', focal: 600 });
  assert.equal(a.state.phase, 'wait');
  assert.ok(shown('prof-float') && !shown('prof-wind'));
  a.state.nibble = 1;
  p.update(a, { label: 'E', focal: 600 });
  assert.ok(root.querySelector('.prof-float').className.includes('dip'), 'a nibble dips it');
  a.state.nibble = 0;
  while (a.state.phase === 'wait') a.tick(0.25, { held: false, view: { yaw: 0 } });
  p.update(a, { label: 'E', focal: 600 });
  assert.equal(a.state.phase, 'tug');
  assert.ok(shown('prof-tugring'));
  assert.match(root.querySelector('.prof-hint').textContent, /a bite! Strike now \(E\)/);
  a.tick(0.01, { attack: true, view: { yaw: 0 } });
  assert.equal(a.state.fighting, true);
  a.state.fishDeg = 10;
  a.tick(0.05, { held: true, view: { yaw: 0 } });
  p.update(a, { label: 'E', focal: 600 });
  assert.ok(shown('prof-water') && shown('prof-strain') && !shown('prof-netfill'));
  const fish = root.querySelector('.prof-fish');
  assert.ok(near(px(fish.style.left), offsetOf([a.state.fishDeg - a.state.look, 0], { yaw: 0, pitch: 0 }, 600)[0]), 'the fish where it runs');
  assert.equal(fish.className, 'prof-fish', 'out of the zone');
  const zoneW = () => px(root.querySelector('.prof-fishzone').style.width);
  assert.ok(near(zoneW(), 2 * reachPx(a.state.zone, 600)), 'the zone sized by the lens, as the fish is placed');
  assert.match(root.querySelector('.prof-hint').textContent, /keep the fish in your sights and hold E to reel/);
  // the fish shows in the zone exactly when the act counts it on the fish - a master's wide zone through a long lens too
  for (const focal of [400, 600, 1200]) {
    for (const zone of [5, 8]) {
      for (const off of [-9, -7.9, -4, 0, 4.9, 6, 8.1, 20]) {
        a.state.zone = zone;
        a.state.fishDeg = a.state.look + off;
        a.state.onFish = Math.abs(off) <= zone;
        p.update(a, { label: 'E', focal });
        const inside = Math.abs(px(fish.style.left)) <= zoneW() / 2 + 1e-6;
        assert.equal(inside, a.state.onFish, `focal ${focal}, zone ${zone}, ${off} degrees off: drawn ${inside ? 'in' : 'out'}`);
        assert.ok(zoneW() / 2 <= ZONE_SHARE * WATER_PX + 0.1 && Math.abs(px(fish.style.left)) <= WATER_PX, 'within the water drawn');
      }
    }
  }
  a.state.tension = 0.4;
  p.update(a, { label: 'E', focal: 600 });
  assert.equal(root.querySelector('.prof-strainfill').style.height, '40%', 'the strain\'s bar as full as the line is strained');
  a.state.tension = 0.9;
  p.update(a, { label: 'E', focal: 600 });
  assert.equal(root.querySelector('.prof-strainfill').style.height, '90%');
  assert.ok(root.querySelector('.prof-strain').className.includes('hot'), 'the strain warms');
  assert.match(root.querySelector('.prof-hint').textContent, /the line strains/);
  assert.ok(FISH_ACT.zoneMaster > FISH_ACT.zoneDeg);
});

test('PROF-RETICLE hint: one line under the crosshair, faded once it has stood HINT_MS unchanged - a number moving in it does not bring it back, a new line does; its words stay for the reader (mutants: never faded, the number restarting it)', () => {
  const root = document.createElement('div');
  const a = createFishAct({ rng: () => 0.5 });
  const p = buildActReticle(document, root, a);
  const hint = () => root.querySelector('.prof-hint');
  p.update(a, { label: 'E', now: 1000 });
  assert.equal(hint().className, 'prof-hint');
  for (let i = 0; i < 6; i++) a.tick(0.1, { held: true });
  p.update(a, { label: 'E', now: 1000 + HINT_MS - 1 });
  assert.equal(hint().className, 'prof-hint', 'still standing');
  for (let i = 0; i < 6; i++) a.tick(0.1, { held: true });
  p.update(a, { label: 'E', now: 1000 + HINT_MS + 1 });
  assert.equal(hint().className, 'prof-hint faded', 'the metres moved, the line did not come back');
  assert.match(hint().textContent, /hold E to draw the rod back, let go to cast \(\d+ m\)/, 'its words stay');
  a.tick(0.05, { held: false });
  p.update(a, { label: 'E', now: 1000 + HINT_MS + 2 });
  assert.equal(hint().textContent, 'the line flies...');
  assert.equal(hint().className, 'prof-hint', 'a new line shows');
  assert.equal(FOCAL_FALLBACK, 500);
});

test('PROF-RETICLE cues (PIN MOVED, GATHER-FEEL): the HUD draws the act and says nothing aloud - its cues are the gathering\'s ear\'s now (systems/gatherSounds.js, test/systems/gatherfeel.test.js), which keeps DFU\'s own table for the classic skin (mutants: the table\'s hits cut to one)', () => {
  const heard = [];
  setProfCueSink((clip, vol) => heard.push([clip, vol]), () => 0);
  const hud = createProfHud({ doc: document });
  try {
    const a = createMineAct({ tier: 2 });
    hud.setMeter(a);
    a.tick(0.1, { attack: true, contact: { on: true, off: 0 } });
    hud.setMeter(a);
    assert.deepEqual(heard, [], 'a strike drawn, nothing said by the HUD');
    assert.equal(typeof hud.cue, 'undefined', 'no door to say a cue through');
  } finally { hud.dispose(); setProfCueSink(null, null); }
  assert.equal(profCue('nothing'), false);
  assert.deepEqual(PROF_CUES.strike.clips, [SOUND.Hit1, SOUND.Hit1 + 1, SOUND.Hit1 + 2, SOUND.Hit1 + 3, SOUND.Hit1 + 4], 'DFU\'s five hit clips');
  assert.deepEqual(PROF_CUES.clean.clips, [SOUND.ActivateLockUnlock]);
  assert.doesNotMatch(src('src/ui/professions/profHud.js'), /profCue|profSounds/, 'the HUD imports no voice');
});

test('PROF-RETICLE host: the marks stand round the crosshair\'s middle and read the frame\'s lens (the anchor\'s focal); the world gives it reticleAnchor through fieldOfView; the last frame drawn before the act ends, a clean finish rung; the sheet appended after the old meter\'s rules, no plate, still forms under reduced motion (mutants: each wire cut)', () => {
  const props = {};
  const hud = createProfHud({ doc: document, anchor: () => ({ x: 412.5, y: 300, focal: 640 }) });
  try {
    const meter = document.body.querySelector('.prof-meter');
    meter.style.setProperty = (k, v) => { props[k] = v; };
    const a = createHerbAct({ kind: 'basket', rng: () => 0 });
    a.tick(0.05, { held: false, aim: { yaw: 0, pitch: 0 }, points: BASKET_SPOTS.map((_, i) => [i * 3, 0]), contact: { look: [0, 0, 0], places: BASKET_SPOTS.map((_, i) => (i === a.state.lying[0] ? [0, 0, 0] : [9, 0, 9])) } });
    hud.setMeter(a);
    assert.deepEqual(props, { '--rx': '412.5px', '--ry': '300.0px' });
    const mark = meter.querySelector('.prof-findmark');
    assert.ok(near(px(mark.style.left), offsetOf([a.state.lying[0] * 3, 0], { yaw: 0, pitch: 0 }, 640)[0]), 'the anchor\'s focal');
  } finally { hud.dispose(); }
  const w = hostText('src/scenes/world.js');
  assert.match(w, /const hud = createProfHud\(\{ anchor: \(\) => reticleAnchor\(canvas, fieldOfView\(\)\) \}\);/);
  const g = src('src/scenes/gatherHost.js');
  assert.match(g, /else if \(act\.act\.state\.done\) \{ hud\.setMeter\(act\.act, act\.label \?\? '', \{ byUse: act\.heldByUse === true \}\); finish\(act\); \}/);
  assert.match(g, /if \(a\.clean\) ear\.say\('clean', null, \{ of: a\.act \}\);/);   // PIN MOVED (GATHER-FEEL): the clean finish the ear's, as its last blow lands - PIN MOVED again (AUDIT GATHER-FEEL LANDING): riding that blow's machine
  assert.ok(PROF_CSS.indexOf(PROF_ACT_CSS) > PROF_CSS.indexOf('.prof-meter { position: fixed; left: 50%; top: 50%;'), 'after the old meter\'s rules');
  assert.match(PROF_ACT_CSS, /\.prof-meter\.prof-reticle \{ position: fixed; left: var\(--rx, 50%\); top: var\(--ry, 50%\); transform: translate\(-50%, -50%\);/);
  assert.match(PROF_ACT_CSS, /padding: 0; margin: 0; background: none; border: 0; box-shadow: none;/, 'no plate');
  assert.match(PROF_ACT_CSS, /\.prof-meter\.prof-reticle \.prof-hint\.faded \{ opacity: 0; \}/);
  assert.match(PROF_ACT_CSS, /@media \(prefers-reduced-motion: reduce\) \{\n\s*\.prof-meter\.prof-reticle \.prof-float, \.prof-meter\.prof-reticle \.prof-tugring \{ animation: none; \}/);
});

test('PROF-RETICLE trace: the cut\'s line laid on the body as the lens sees it, the knife at the tip of the line opened, the line behind it drawn; a tear said once, its nick where the knife was', () => {
  const root = document.createElement('div');
  const a = createTraceAct({ tier: 2 });
  const p = buildActReticle(document, root, a);
  a.tick(0.05, { held: true, pos: { x: 0, z: 0 }, aim: { yaw: -3, pitch: 1 } });
  for (let i = 0; i < 4; i++) a.tick(0.1, { held: true, pos: { x: 0, z: 0 }, aim: { yaw: -3, pitch: 1 } });
  p.update(a, { focal: 600 });
  const st = a.state;
  const laid = st.points.map((pt) => offsetOf(pt, st.aim, 600));
  const k = Math.min(laid.length - 1, Math.floor(st.along)), f = st.along - k;
  const next = laid[Math.min(laid.length - 1, k + 1)];
  const tip = [laid[k][0] + (next[0] - laid[k][0]) * f, laid[k][1] + (next[1] - laid[k][1]) * f];
  const knife = root.querySelector('.prof-knife');
  assert.ok(st.along > 0.5, 'the knife has worked on');
  assert.ok(near(px(knife.style.left), Math.round(tip[0] * 10) / 10) && near(px(knife.style.top), Math.round(tip[1] * 10) / 10), `the knife at the tip (${knife.style.left}, ${knife.style.top})`);
  assert.equal(root.querySelector('.trace-guide').getAttribute('points').split(' ').length, laid.length, 'the whole line laid');
  assert.equal(root.querySelector('.trace-drawn').getAttribute('points').split(' ').length, k + 2, 'the line opened to the knife');
  a.tick(0.05, { held: true, pos: { x: 1, z: 0 }, aim: { yaw: -3, pitch: 1 } });
  p.update(a, { focal: 600 });
  assert.equal(root.querySelector('.prof-slips').textContent, 'torn');
  assert.match(root.querySelector('.prof-hint').textContent, /the pelt tore/);
});
