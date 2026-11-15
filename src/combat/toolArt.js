// @ts-check
// The forged tools' frames on the screen (combat/toolForge.js names them): each read back to the palette as a weapon's
// forged frame is (forgeFrames.js snapForgeFrame), its iron dyed as an Iron weapon's, and drawn at its own size where
// the forge's table stands its canvas on the 320 x 200 screen (`<tool>/frames.json`). A hand with a mark in the world
// is moved onto it (combat/toolAim.js): the axe's edge on the trunk, the sickle's hook on the stem, the free hand's palm
// on the find. A tool's frames load once, all together; until they are in, `draw` says so and the caller draws what it
// drew before. A tool rendered in the armour sets is held in the gauntlets worn, in that set's frames; the bare hands with none.
// They are drawn only with the forge's art on, and never over a stand-in weapon the player's or a mod's (forgesTool).
import { APP_ROOT } from '../systems/appRoot.js';
import { decodePng } from '../systems/textureReplacement.js';
import { getInt } from '../systems/settings/settings.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';
import { NATIVE_W, NATIVE_H } from '../ui/native/nativePanel.js';
import { weaponOffsetHeight } from '../ui/hud/hudLarge.js';
import { snapForgeFrame } from './forgeFrames.js';
import { fistRecordLook } from './fistArmour.js';
import { frameToColor32, weaponTypeForItem, WEAPON_FILE, STATE_INDEX } from './fpsWeapon.js';
import { ownWeaponArt } from './ownWeaponArt.js';
import { forgeArtOn } from '../systems/studioArt/studioArt.js';
import { TOOL_FORGE, ARMOURED_TOOLS, toolFrameFile, toolTableFile, toolScale, toolAnchorX, FLOAT } from './toolForge.js';
import { viewPoint, tipOnCanvas, lineCells, lineSag } from './fishLine.js';
import { onto, strikeOnto, markOnScreen, TOOL_REACH } from './toolAim.js';

/** The swings Daggerfall draws one way only: never mirrored for a left hand (fpsWeapon.js FLIP_STATES' others). */
const ONE_WAY = Object.freeze(['StrikeDownLeft', 'StrikeDownRight', 'StrikeLeft', 'StrikeRight']);

/**
 * A tool's hand as the weapon Daggerfall drew it as (its `templateIndex`): the act's own state where that weapon has one
 * (the Wood-Axe's and the Pick-Axe's swings), else the weapon's rest (the Sickle and the Knife held still). Null for a
 * tool Daggerfall never drew (the Basket, the Rod, the Spade): no weapon stands in for it.
 * @param {any} hand
 */
export function standInHand(hand) {
  if (hand?.templateIndex == null) return null;
  const state = hand.state ?? 'Idle';
  return Object.hasOwn(STATE_INDEX, state) ? { ...hand, state, frame: hand.frame ?? 0 } : { ...hand, state: 'Idle', frame: 0 };
}

/**
 * Whether a tool's hand wears the forge's frames: only with its art on (`forge`), and never where the weapon Daggerfall
 * drew it as has frames of the player's own or of a mod they attached (ownWeaponArt).
 * @param {any} hand @param {{ forge?: boolean, own?: (file: string | undefined, item: any) => boolean }} [doors]
 */
export function forgesTool(hand, { forge = forgeArtOn(), own = ownWeaponArt } = {}) {
  if (!forge || !hand) return false;
  return hand.templateIndex == null || !own(WEAPON_FILE[weaponTypeForItem(hand)], hand);
}

/**
 * `forge` whether the forge's art is on, read as the hands are made: off, they draw nothing.
 * @param {{ renderer: any, palette: () => any, fetch?: (url: string) => Promise<any>, decode?: (bytes: Uint8Array) => Promise<any> | any,
 *   root?: string, forge?: boolean, own?: (file: string | undefined, item: any) => boolean }} o
 */
export function createToolHands({ renderer, palette, fetch = (address) => globalThis.fetch(address), decode = decodePng, root = undefined,
  forge = forgeArtOn(), own = ownWeaponArt }) {
  /** tool and its set -> its frames by state (null while loading, false if they would not load) */
  const arts = new Map();
  const url = (path) => new URL(path, root ?? APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

  /** A few texels of one picture, uploaded once: the line's texel and the float (red cap, white body, dark foot). */
  const painted = new Map();
  function texture(key, rows) {
    if (!painted.has(key)) {
      const colours = { R: [168, 32, 22], W: [222, 220, 206], D: [44, 34, 24], L: [34, 30, 24], S: [176, 196, 206] };
      const colors = new Uint32Array(rows.length * rows[0].length);
      const bytes = new Uint8Array(colors.buffer);
      rows.join('').split('').forEach((glyph, i) => bytes.set([...colours[glyph], 255], i * 4));
      painted.set(key, renderer.uploadTexture('img', key, { width: rows[0].length, height: rows.length, colors }));
    }
    return painted.get(key);
  }

  async function picture(path) {
    const res = await fetch(url(path));
    if (!res?.ok) throw new Error(`${path}: ${res?.status}`);
    return decode(new Uint8Array(await res.arrayBuffer()));
  }

  function load(key, tool, pal, look) {
    arts.set(key, null);
    const set = look?.set ?? null;
    const dye = set ? look.dye : weaponDyeColor(WEAPON_MATERIALS.Iron);   // a tool's iron is plain iron; a set's metal is its gauntlets'
    const states = Object.entries(TOOL_FORGE[tool]);
    // where each state's canvas stands, and each frame's working point (fptools.py `point`): the rod's tip too
    const table = fetch(url(toolTableFile(tool))).then((response) => {
      if (!response?.ok) throw new Error(`${toolTableFile(tool)}: ${response?.status}`);
      return response.json();
    });
    Promise.all([...states.map(([state, n]) => Promise.all(Array.from({ length: n }, (_, k) => picture(toolFrameFile(tool, state, k, set))))), table])
      .then((all) => {
        const pics = all.slice(0, states.length), meta = all[states.length] ?? {};
        const art = {};
        states.forEach(([state], i) => {
          const frames = pics[i].map((pic, k) => renderer.uploadTexture('img', `tool:${key}:${state}:${k}`,
            frameToColor32(snapForgeFrame(pic, pal), pal, dye)));
          const width = pics[i][0].width, height = pics[i][0].height;
          const rect = meta[state]?.rect ?? [NATIVE_W - width, NATIVE_H - height, width, height];
          art[state] = { width, height, frames, rect, points: meta[state]?.points ?? null };
        });
        arts.set(key, art);
      })
      .catch((e) => {
        arts.set(key, false);
        console.warn('[toolHands] frames would not load', key, e?.message ?? e);
      });
  }

  /** The art of a tool, in the set `armour`'s gauntlets give it (fistArmour.js fistArmourOf), starting its load on the
   *  first ask: the bare hands' while a set's is not in, null until those are. */
  function artOf(tool, armour = null) {
    if (!Object.hasOwn(TOOL_FORGE, tool)) return null;
    const pal = palette();
    if (!pal) return null;
    const look = armour && ARMOURED_TOOLS.includes(tool) ? fistRecordLook(armour, 0) : null;
    const key = look ? `${tool}:${look.set}:${look.dye ?? '-'}` : tool;
    if (!arts.has(key)) load(key, tool, pal, look);
    return arts.get(key) || (look ? artOf(tool) : null);
  }

  /** The line from the rod's tip `a` to its float - dangling under the tip, or where the act has it in the world, seen
   *  through `view` ({ cam, fov, viewport, aspect }) - and the float, the water hiding its `sunk` share. */
  function drawLine(canvas, line, a, view, tint) {
    const scaleX = canvas.width / NATIVE_W, scaleY = canvas.height / NATIVE_H;
    let b, size;
    if (line.hang) {
      b = { x: a.x, y: a.y + FLOAT.hang * scaleY };
      size = 5 * scaleY;
    } else {
      const point = view ? viewPoint(line.at, view.cam, canvas, view) : null;
      if (!point) return;
      size = Math.max(3 * scaleY, Math.min(14 * scaleY, FLOAT.height * point.perMetre));
      b = { x: point.x, y: point.y - (line.sunk >= 1 ? 0 : size * (1 - 0.6 * line.sunk)) };   // the line ties to the float's top
    }
    const cell = texture('tool:line', ['L']);
    for (const [x, y] of lineCells(a, b, lineSag(line) * scaleY, scaleX, scaleY)) renderer.drawScreenQuad(cell, { x, y, w: scaleX, h: scaleY }, undefined, tint ?? undefined);
    if (!line.hang && line.sunk > 0) {   // the ripple the float, or the taut line, rings on the water
      const ringWidth = Math.max(3 * scaleX, Math.round((size * 1.6) / scaleX) * scaleX), waterY = line.sunk >= 1 ? b.y : b.y + size * (1 - 0.6 * line.sunk);
      renderer.drawScreenQuad(texture('tool:ripple', ['S']), { x: Math.round((b.x - ringWidth / 2) / scaleX) * scaleX, y: Math.round(waterY / scaleY) * scaleY, w: ringWidth, h: scaleY }, undefined, tint ?? undefined);
    }
    if (line.splash) {   // the fish breaking the water as it runs or comes in: white thrown up about the line's end
      const drop = texture('tool:splash', ['W']);
      const beat = (globalThis.performance?.now?.() ?? Date.now()) / 90;
      for (let i = 0; i < 6; i++) {
        const k = (Math.sin(beat + i * 2.3) + 1) / 2;
        renderer.drawScreenQuad(drop, { x: Math.round((b.x + (i - 2.5) * size * 0.35) / scaleX) * scaleX, y: Math.round((b.y - k * size * 0.9) / scaleY) * scaleY, w: scaleX, h: scaleY }, undefined, tint ?? undefined);
      }
    }
    if (line.sunk >= 1) return;   // drawn under on the haul: the line runs into the water
    const shown = 1 - 0.6 * line.sunk, floatWidth = Math.max(scaleX, Math.round((size * 0.6) / scaleX) * scaleX);
    renderer.drawScreenQuad(texture('tool:float', ['RRR', 'RRR', 'WWW', 'WWW', 'DDD']),
      { x: b.x - floatWidth / 2, y: b.y, w: floatWidth, h: size * shown }, { u0: 0, v0: 0, u1: 1, v1: shown }, tint ?? undefined);
  }

  /**
   * Where a hand's frame stands on the canvas: its texture, its quad, whether it is mirrored, and its working point
   * where it lands (texels of the 320 x 200 screen, before mirroring). Moved onto its mark: a strike's (`swing` > 0, 1 as
   * it begins) picks its frame by it as well; a free hand going `home` is moved onto `home`, the held tool's point; one
   * `sink`ing (0 to 1) drops out of sight. Null while its frames are not in.
   */
  function place(canvas, hand, { flipAll, offsetHeight, view, home = null, armour = null }) {
    const art = hand?.tool ? artOf(hand.tool, armour) : null;
    const rec = art?.[hand?.state ?? 'Idle'];
    if (!rec) return null;
    const flip = flipAll && !ONE_WAY.includes(hand.state ?? 'Idle');
    const scaleX = canvas.width / NATIVE_W, scaleY = canvas.height / NATIVE_H;
    const n = rec.frames.length;
    let frame = Math.max(0, Math.min(n - 1, hand.frame ?? 0)), shift = { x: 0, y: 0 };
    const mark = hand.home ? home : markOnScreen(hand.target, view, canvas, { offsetHeight, flip });
    if (rec.points && mark) {
      if (hand.swing > 0) {
        const struck = strikeOnto(rec.points, mark, 1 - hand.swing);
        frame = Math.max(0, Math.min(n - 1, struck.frame));
        shift = struck.shift;
      } else shift = onto(rec.points[hand.onto ?? frame] ?? rec.points[frame], mark);   // `onto`: one frame seated on it, the rest moving from there
    }
    if (hand.sink > 0) shift = { x: shift.x, y: shift.y + Math.min(1, hand.sink) * TOOL_REACH };
    const [rectX, rectY, rectW, rectH] = rec.rect;
    // the canvas scaled about the tool's one anchor on the screen's bottom, so a smaller tool still rises from it
    // and an arm that left the screen at a side still does
    const size = toolScale(hand.tool);
    const footX = toolAnchorX(hand.tool) + shift.x, footY = NATIVE_H + shift.y;
    const left = footX + (rectX + shift.x - footX) * size, top = footY + (rectY + shift.y - footY) * size;
    const w = rectW * size * scaleX, height = rectH * size * scaleY;
    const point = rec.points?.[frame];
    return {
      tex: rec.frames[frame],
      quad: { x: flip ? canvas.width - (left + rectW * size) * scaleX : left * scaleX, y: top * scaleY - offsetHeight, w, h: height },
      flip,
      point: point ? { x: footX + (point[0] + shift.x - footX) * size, y: footY + (point[1] + shift.y - footY) * size } : null,
    };
  }

  return {
    /** Whether `hand` wears the forge's frames here (forgesTool), else the weapon that stands in for it or nothing. */
    forges: (hand) => forgesTool(hand, { forge, own }),
    /**
     * Draw `hand` ({ tool, state, frame }) over the scene, false while its frames are not in or it wears none (`forges`).
     * A rod's `line` is drawn with it; a `target` moves it onto its mark, seen through `view`; a `free` hand is over it.
     * `armour` (fistArmour.js fistArmourOf) dresses an armoured tool's hands in the gauntlets worn.
     * @param {any} canvas
     * @param {{ tool?: string, state?: string, frame?: number, line?: any, swing?: number, target?: any, free?: any } | null} hand
     * @param {{ tint?: any, flipHorizontal?: boolean, offsetHeight?: number, view?: any, armour?: any }} [o]
     */
    draw(canvas, hand, { tint = null, flipHorizontal = getInt('Controls', 'Handedness', 0, 3) === 1, offsetHeight = weaponOffsetHeight(), view = null, armour = null } = {}) {
      if (!forgesTool(hand, { forge, own })) return false;
      const held = place(canvas, hand, { flipAll: flipHorizontal, offsetHeight, view, armour });
      if (!held) return false;
      renderer.drawScreenQuad(held.tex, held.quad, held.flip ? { u0: 1, v0: 0, u1: 0, v1: 1 } : undefined, tint ?? undefined);
      const free = hand?.free ? place(canvas, hand.free, { flipAll: flipHorizontal, offsetHeight, view, home: held.point, armour }) : null;
      if (free) renderer.drawScreenQuad(free.tex, free.quad, free.flip ? { u0: 1, v0: 0, u1: 0, v1: 1 } : undefined, tint ?? undefined);
      if (hand?.line && held.point) drawLine(canvas, hand.line, tipOnCanvas([held.point.x, held.point.y], canvas, { flip: held.flip, offsetHeight }), view, tint);
      return true;
    },
  };
}
