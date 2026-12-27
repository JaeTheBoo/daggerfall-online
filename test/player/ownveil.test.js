// MY OWN BODY WHILE I AM CONCEALED (src/systems/ownVeil.js), AND MY PARTY'S (combatVisuals.js peerDraw). I see myself
// see-through, my party sees me in the same look, and nobody else's view changes. A see-through body writes no depth,
// so every host draws it after its opaque world: the first half of the view tests holds that order.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { SEE_THROUGH, seeThroughLook } from '../../src/systems/concealDraw.js';
import { CONCEAL_MODE, peerDraw } from '../../src/systems/combatVisuals.js';
import { bindOwnConcealment, ownHandsAlpha, ownVeil } from '../../src/systems/ownVeil.js';
import { setGhost, ghostSelfVeil } from '../../src/systems/toybox/toyboxGhost.js';
import { mwViewDrawBody, mwViewDrawVeiledBody, setEotbBodyReady, setEotbDrawBody } from '../../src/player/mwView.js';
import { mwCamera } from '../../src/player/mwCamera.js';
import { fpArm } from '../../src/combat/fpArm.js';
import { createAuraHost } from '../../src/scenes/auraHost.js';
import { SESSION_KEY } from '../../src/net/accountClient.js';
import { Renderer } from '../../src/render/renderer.js';
import { glowSpec } from '../../src/systems/weaponGlow.js';
import { hostText } from '../hostText.mjs';
import { recordingGl } from '../wispShade.mjs';

const OPEN = Object.freeze({ invisible: false, blending: false, shade: false });
const INVISIBLE = Object.freeze({ ...OPEN, invisible: true });
const FRAME = Object.freeze({ proj: null, view: null, eye: [0, 1.7, -3], feet: [0, 0, 0], yaw: 0 });

afterEach(() => {
  bindOwnConcealment(null);
  setGhost(false);
  setEotbBodyReady(null);
  setEotbDrawBody(null);
  mwCamera.restore({ firstPerson: true, baseDistance: mwCamera.baseDistance() });
  mwViewDrawVeiledBody();
});

test('the see-through look: each concealment its own, the strongest first, and none in the open', () => {
  assert.equal(seeThroughLook(null), null);
  assert.equal(seeThroughLook(OPEN), null);
  assert.equal(seeThroughLook({ ...OPEN, blending: true }), SEE_THROUGH.blending);
  assert.equal(seeThroughLook({ ...OPEN, blending: true, shade: true }), SEE_THROUGH.shade);
  assert.equal(seeThroughLook({ invisible: true, blending: true, shade: true }), SEE_THROUGH.invisible);
  assert.equal(SEE_THROUGH.invisible.mode, CONCEAL_MODE.reveal, 'the plain opacity: no shimmer over my own body');
  for (const look of Object.values(SEE_THROUGH)) assert.ok(look.alpha > 0 && look.alpha < 1, 'neither solid nor gone');
});

test('my own veil follows my concealment every frame, falls back to the ghost\'s, and fades my hands by the same alpha', () => {
  assert.deepEqual([ownVeil(), ownHandsAlpha()], [null, 1], 'nothing bound: solid');
  let concealment = /** @type {any} */ (OPEN);
  bindOwnConcealment(() => concealment);
  assert.deepEqual([ownVeil(), ownHandsAlpha()], [null, 1]);
  concealment = INVISIBLE;
  assert.deepEqual([ownVeil(), ownHandsAlpha()], [SEE_THROUGH.invisible, SEE_THROUGH.invisible.alpha]);
  setGhost(true);
  assert.equal(ownVeil(), SEE_THROUGH.invisible, 'my concealment before the ghost');
  concealment = OPEN;
  assert.equal(ownVeil(), ghostSelfVeil(), 'the ghost alone');
  setGhost(false);
  assert.equal(ownVeil(), null, 'and solid again when it ends');
});

test('the sprite body: a solid one is drawn where the host draws the bodies, a see-through one is held for the late draw, once', () => {
  const drawn = /** @type {any[]} */ ([]);
  setEotbBodyReady(() => true);
  setEotbDrawBody((/** @type {any} */ canvas, /** @type {any} */ frame) => { drawn.push([canvas, frame.feet]); return true; });
  let concealment = /** @type {any} */ (OPEN);
  bindOwnConcealment(() => concealment);
  assert.equal(mwViewDrawBody('canvas', FRAME), true);
  assert.equal(drawn.length, 1, 'solid: at once');
  assert.equal(mwViewDrawVeiledBody(), false);
  assert.equal(drawn.length, 1, 'and not a second time');
  concealment = INVISIBLE;
  assert.equal(mwViewDrawBody('canvas', FRAME), false);
  assert.equal(drawn.length, 1, 'see-through: held');
  assert.equal(mwViewDrawVeiledBody(), true);
  assert.deepEqual(drawn[1], ['canvas', FRAME.feet], 'drawn late, from the same frame');
  assert.equal(mwViewDrawVeiledBody(), false);
  assert.equal(drawn.length, 2, 'once a frame');
  mwViewDrawBody('canvas', FRAME);
  concealment = OPEN;
  mwViewDrawBody('canvas', FRAME);
  assert.equal(drawn.length, 3);
  assert.equal(mwViewDrawVeiledBody(), false, 'a held frame does not outlive the next one');
});

test('the Morrowind body: held the same way, and handed my veil', () => {
  const looks = /** @type {any[]} */ ([]);
  const realDraw = fpArm.drawThird, realCan = fpArm.canThirdPerson;
  fpArm.canThirdPerson = () => true;
  fpArm.drawThird = (/** @type {any} */ _canvas, /** @type {any} */ options) => { looks.push(options.conceal); return true; };
  try {
    mwCamera.restore({ firstPerson: false, baseDistance: mwCamera.baseDistance() });
    assert.equal(mwViewDrawBody(null, FRAME), true);
    bindOwnConcealment(() => INVISIBLE);
    assert.equal(mwViewDrawBody(null, FRAME), false);
    assert.deepEqual(looks, [null], 'solid drawn at once, see-through held');
    assert.equal(mwViewDrawVeiledBody(), true);
    assert.deepEqual(looks, [null, SEE_THROUGH.invisible]);
  } finally {
    fpArm.drawThird = realDraw;
    fpArm.canThirdPerson = realCan;
  }
});

test('every host draws the held body after its opaque world: the street and its modes, a lone town, a lone dungeon, and under an open window', () => {
  const world = hostText('src/scenes/world.js'), modes = hostText('src/scenes/worldModes.js');
  const town = hostText('src/scenes/exterior.js'), dungeon = hostText('src/scenes/dungeon.js');
  assert.match(world, /const drawVeiledPeerBodies = \(\) => \{ peerBodies\?\.drawVeiled\(\); mwViewDrawVeiledBody\(\);/, 'with the concealed peers');
  assert.match(modes, /lateWorldDraw: \(\) => \{ host\.drawVeiledPeerBodies\?\.\(\);/, 'the world\'s dungeon');
  assert.match(modes, /if \(windowHoldsDungeon\(dungeonCtx\.uiOverlayActive, aliveUnder\(\)\)\) \{ mwViewDrawVeiledBody\(\);/, 'and under a window, which skips the foes\' late slot');
  assert.match(dungeon, /lateWorldDraw: \(\) => mwViewDrawVeiledBody\(\),/);
  assert.match(dungeon, /if \(ctx\.uiOverlayActive\) \{[\s\S]{0,400}?mwViewDrawVeiledBody\(\);/);
  const lateDraw = town.indexOf('    mwViewDrawVeiledBody();');
  assert.ok(lateDraw > town.indexOf('mwViewDrawBody(canvas'), 'the town: after the bodies');
  assert.ok(lateDraw > town.lastIndexOf('windfall.draw(proj, view') && lateDraw < town.indexOf('    magic.drawFx?.();'), 'after the leaves, before the lights of the spells');
});

test('a party member is drawn in the look they have on their own screen, on both skins; a stranger as before', () => {
  for (const enhanced of [true, false]) {
    assert.deepEqual(peerDraw(1, enhanced, 1, 'p', true), { kind: 'conceal', visual: SEE_THROUGH.invisible });
    assert.deepEqual(peerDraw(2, enhanced, 1, 'p', true), { kind: 'conceal', visual: SEE_THROUGH.blending });
    assert.deepEqual(peerDraw(4, enhanced, 1, 'p', true), { kind: 'conceal', visual: SEE_THROUGH.shade });
    assert.equal(peerDraw(0, enhanced, 1, 'p', true).kind, 'plain', 'in the open: plain');
    assert.equal(peerDraw(7, enhanced, 1, 'p', true).kind, 'hidden', 'a staff member inside an event\'s boss: nowhere, party or not');
  }
  assert.equal(peerDraw(1, false, 1, 'p').kind, 'hidden', 'a stranger on the classic skin');
  const stranger = /** @type {any} */ (peerDraw(1, true, 1, 'p'));
  assert.deepEqual([stranger.kind, stranger.visual.mode], ['conceal', CONCEAL_MODE.blend], 'a stranger on the enhanced one: the faint shimmer');
  assert.ok(stranger.visual.alpha < SEE_THROUGH.invisible.alpha, 'fainter than my party sees');
});

test('the street asks whether a concealed peer is in my party, and hands the answer to both looks', () => {
  assert.match(hostText('src/scenes/world.js'), /const cv = d\.shown\?\.cv \| 0, mate = cv !== 0 && isPartyMate\(d\.id\);[^\n]*\n\s*const look = pvpFlag\.look\(d\.id, cv, peerDraw\(cv, veilOn, _veilT, d\.id, mate\), mate\);/);
});

test('my own aura and armory pieces are not worn while I am concealed, as a concealed peer\'s are not', () => {
  const was = globalThis.localStorage, kept = new Map([[SESSION_KEY, JSON.stringify({ id: 'u1', name: 'Me', kind: 'linked', sessionId: 's1', secret: 'x', glyphs: [], aura: 'eternal', armory: 'b0a00' })]]);
  globalThis.localStorage = /** @type {any} */ ({ getItem: (/** @type {string} */ key) => kept.get(key) ?? null, setItem: (/** @type {string} */ key, /** @type {string} */ value) => kept.set(key, value), removeItem: (/** @type {string} */ key) => kept.delete(key) });
  try {
    const online = { rehello: () => true, auraOf: () => null, armoryOf: () => null };
    const host = createAuraHost(/** @type {any} */ ({
      renderer: { gl: null }, online: () => online, travelActive: () => false, quiet: () => false, camYaw: () => 0,
      player: () => ({ feetAt: () => [1, 0, 2], bodyYawFor: () => 0, height: 1.8, riding: false }),
      spawned: () => true, beast: () => false, veiled: () => false, toScene: (/** @type {any} */ shown) => shown.at,
      sprites: () => [], bodies: () => null,
    }));
    const wornNow = () => { host.frame([]); return [host.counts().auras, host.armoryWearersNow().length]; };
    assert.deepEqual(wornNow(), [1, 1]);
    bindOwnConcealment(() => INVISIBLE);
    assert.deepEqual(wornNow(), [0, 0], 'concealed: neither');
    bindOwnConcealment(null);
    assert.deepEqual(wornNow(), [1, 1], 'and both back after');
  } finally {
    if (was === undefined) delete globalThis.localStorage; else globalThis.localStorage = was;
  }
});

test('the renderer\'s screen fade: every screen quad blended at it, the weapon\'s glow not drawn, and nothing left behind at 1', () => {
  const { gl, calls } = recordingGl();
  const renderer = /** @type {any} */ (new Renderer(/** @type {any} */ ({ getContext: () => gl, clientWidth: 320, clientHeight: 200, width: 320, height: 200 })));
  const rect = { x: 0, y: 0, w: 10, h: 10 };
  const glow = glowSpec('shock', 3);
  /** What one draw asked of the GPU: its colour's alpha, whether it blended, and how many quads it drew.
   *  @param {() => void} draw */
  const asked = (draw) => {
    renderer._sq = {};   // the uniform shadow emptied, so the draw uploads all it says
    calls.length = 0;
    draw();
    const colour = calls.find((call) => call[0] === 'uniform4f' && call[1] === 'uColor');
    return { alpha: colour?.[5], blended: calls.some((call) => call[0] === 'enable' && call[1] === 'BLEND'), quads: calls.filter((call) => /^draw(Elements|Arrays)$/.test(call[0])).length };
  };
  const sprite = () => renderer.drawScreenQuad({ id: 'sprite' }, rect);
  const lit = () => renderer.drawScreenQuad({ id: 'sprite' }, rect, undefined, [0.5, 0.5, 0.5]);
  assert.deepEqual(asked(sprite), { alpha: 1, blended: false, quads: 1 }, 'solid, as it was');
  const glowing = () => renderer.drawScreenQuadGlow({ id: 'sprite' }, rect, undefined, glow);
  assert.ok(asked(glowing).quads > 0, 'a solid weapon glows');
  renderer.setScreenAlpha(0.4);
  assert.deepEqual(asked(sprite), { alpha: 0.4, blended: true, quads: 1 });
  assert.deepEqual(asked(lit), { alpha: 0.4, blended: true, quads: 1 }, 'a lit sprite names no alpha of its own');
  assert.equal(asked(glowing).quads, 0, 'no glow round a faded weapon');
  assert.equal(asked(() => renderer.drawScreenOverlayQuad({ id: 'arms' }, 1, 1)).blended, true, 'the Morrowind arms');
  renderer.setScreenAlpha(1);
  assert.deepEqual(asked(sprite), { alpha: 1, blended: false, quads: 1 }, 'set back: solid');
  assert.equal(asked(() => renderer.drawScreenOverlayQuad({ id: 'arms' }, 1, 1)).blended, false);
  for (const wrong of [NaN, -1, 2, undefined]) { renderer.setScreenAlpha(wrong); assert.equal(asked(sprite).alpha, 1, `${wrong}: solid`); }
});

test('a shade\'s body is drawn black by the Morrowind body\'s quad, as the billboard shader draws a sprite\'s', () => {
  const source = readFileSync(new URL('../../src/render/renderer.js', import.meta.url), 'utf8');
  assert.equal(source.split('if (uConceal.x == 4.0) rgb = vec3(0.0);').length - 1, 1);
});
