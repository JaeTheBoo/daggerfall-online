// @ts-check
// The forged tools' frames on the screen (combat/toolForge.js names them): each read back to the palette as a weapon's
// forged frame is (forgeFrames.js snapForgeFrame), its iron dyed as an Iron weapon's, and drawn at the screen's bottom
// right at the frame's own size, as Daggerfall draws a weapon's frame. A tool's frames load once, all together; until
// they are in, `draw` says so and the caller draws what it drew before.
import { APP_ROOT } from '../systems/appRoot.js';
import { decodePng } from '../systems/textureReplacement.js';
import { getInt } from '../systems/settings/settings.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';
import { NATIVE_W, NATIVE_H } from '../ui/native/nativePanel.js';
import { weaponOffsetHeight } from '../ui/hud/hudLarge.js';
import { snapForgeFrame } from './forgeFrames.js';
import { frameToColor32 } from './fpsWeapon.js';
import { TOOL_FORGE, toolFrameFile, TOOL_FORGE_DIR, FLOAT } from './toolForge.js';
import { viewPoint, tipOnCanvas, lineCells, lineSag } from './fishLine.js';

/** The swings Daggerfall draws one way only: never mirrored for a left hand (fpsWeapon.js FLIP_STATES' others). */
const ONE_WAY = Object.freeze(['StrikeDownLeft', 'StrikeDownRight', 'StrikeLeft', 'StrikeRight']);

/**
 * @param {{ renderer: any, palette: () => any, fetch?: (url: string) => Promise<any>, decode?: (bytes: Uint8Array) => Promise<any> | any,
 *   root?: string }} o
 */
export function createToolHands({ renderer, palette, fetch = (u) => globalThis.fetch(u), decode = decodePng, root = undefined }) {
  /** tool -> its frames by state (null while loading, false if they would not load) */
  const arts = new Map();
  const url = (path) => new URL(path, root ?? APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

  /** A few texels of one picture, uploaded once: the line's texel and the float (red cap, white body, dark foot). */
  const painted = new Map();
  function texture(key, rows) {
    if (!painted.has(key)) {
      const colours = { R: [168, 32, 22], W: [222, 220, 206], D: [44, 34, 24], L: [34, 30, 24], S: [176, 196, 206] };
      const colors = new Uint32Array(rows.length * rows[0].length);
      const u8 = new Uint8Array(colors.buffer);
      rows.join('').split('').forEach((c, i) => u8.set([...colours[c], 255], i * 4));
      painted.set(key, renderer.uploadTexture('img', key, { width: rows[0].length, height: rows.length, colors }));
    }
    return painted.get(key);
  }

  async function picture(path) {
    const res = await fetch(url(path));
    if (!res?.ok) throw new Error(`${path}: ${res?.status}`);
    return decode(new Uint8Array(await res.arrayBuffer()));
  }

  function load(tool, pal) {
    arts.set(tool, null);
    const dye = weaponDyeColor(WEAPON_MATERIALS.Iron);   // a tool's iron is plain iron
    const states = Object.entries(TOOL_FORGE[tool]);
    const tips = tool === 'rod'   // where the line ties to the rod, a frame (fptools.py `tip`)
      ? fetch(url(`${TOOL_FORGE_DIR}rod/tips.json`)).then((r) => (r?.ok ? r.json() : null)).catch(() => null)
      : Promise.resolve(null);
    Promise.all([...states.map(([state, n]) => Promise.all(Array.from({ length: n }, (_, k) => picture(toolFrameFile(tool, state, k))))), tips])
      .then((all) => {
        const pics = all.slice(0, states.length);
        const art = { tips: all[states.length] ?? null };
        states.forEach(([state], i) => {
          const frames = pics[i].map((pic, k) => renderer.uploadTexture('img', `tool:${tool}:${state}:${k}`,
            frameToColor32(snapForgeFrame(pic, pal), pal, dye)));
          art[state] = { width: pics[i][0].width, height: pics[i][0].height, frames };
        });
        arts.set(tool, art);
      })
      .catch((e) => {
        arts.set(tool, false);
        console.warn('[toolHands] frames would not load', tool, e?.message ?? e);
      });
  }

  /** The art of a tool, starting its load on the first ask: null until it is in. */
  function artOf(tool) {
    if (!Object.hasOwn(TOOL_FORGE, tool)) return null;
    const pal = palette();
    if (!pal) return null;
    if (!arts.has(tool)) load(tool, pal);
    return arts.get(tool) || null;
  }

  /** The line from the rod's tip `a` to its float - dangling under the tip, or where the act has it in the world, seen
   *  through `view` ({ cam, fov, viewport, aspect }) - and the float, the water hiding its `sunk` share. */
  function drawLine(canvas, line, a, view, tint) {
    const sx = canvas.width / NATIVE_W, sy = canvas.height / NATIVE_H;
    let b, size;
    if (line.hang) {
      b = { x: a.x, y: a.y + FLOAT.hang * sy };
      size = 5 * sy;
    } else {
      const p = view ? viewPoint(line.at, view.cam, canvas, view) : null;
      if (!p) return;
      size = Math.max(3 * sy, Math.min(14 * sy, FLOAT.height * p.perMetre));
      b = { x: p.x, y: p.y - (line.sunk >= 1 ? 0 : size * (1 - 0.6 * line.sunk)) };   // the line ties to the float's top
    }
    const cell = texture('tool:line', ['L']);
    for (const [x, y] of lineCells(a, b, lineSag(line) * sy, sx, sy)) renderer.drawScreenQuad(cell, { x, y, w: sx, h: sy }, undefined, tint ?? undefined);
    if (!line.hang && line.sunk > 0) {   // the ripple the float, or the taut line, rings on the water
      const rw = Math.max(3 * sx, Math.round((size * 1.6) / sx) * sx), wy = line.sunk >= 1 ? b.y : b.y + size * (1 - 0.6 * line.sunk);
      renderer.drawScreenQuad(texture('tool:ripple', ['S']), { x: Math.round((b.x - rw / 2) / sx) * sx, y: Math.round(wy / sy) * sy, w: rw, h: sy }, undefined, tint ?? undefined);
    }
    if (line.sunk >= 1) return;   // drawn under on the haul: the line runs into the water
    const shown = 1 - 0.6 * line.sunk, fw = Math.max(sx, Math.round((size * 0.6) / sx) * sx);
    renderer.drawScreenQuad(texture('tool:float', ['RRR', 'RRR', 'WWW', 'WWW', 'DDD']),
      { x: b.x - fw / 2, y: b.y, w: fw, h: size * shown }, { u0: 0, v0: 0, u1: 1, v1: shown }, tint ?? undefined);
  }

  return {
    /**
     * Draw `hand` ({ tool, state, frame }) over the scene. False while its frames are not in, or it names none.
     * @param {any} canvas @param {{ tool?: string, state?: string, frame?: number, line?: any } | null} hand
     * A rod's hand carries its `line` (combat/toolForge.js `floatOf`): drawn with it, the float seen through `view`.
     * @param {{ tint?: any, flipHorizontal?: boolean, offsetHeight?: number, view?: any }} [o]
     */
    draw(canvas, hand, { tint = null, flipHorizontal = getInt('Controls', 'Handedness', 0, 3) === 1, offsetHeight = weaponOffsetHeight(), view = null } = {}) {
      const art = hand?.tool ? artOf(hand.tool) : null;
      const rec = art?.[hand?.state ?? 'Idle'];
      if (!rec) return false;
      const tex = rec.frames[Math.max(0, Math.min(rec.frames.length - 1, hand.frame ?? 0))];
      const w = (rec.width * canvas.width) / NATIVE_W, h = (rec.height * canvas.height) / NATIVE_H;
      const flip = flipHorizontal && !ONE_WAY.includes(hand.state ?? 'Idle');
      renderer.drawScreenQuad(tex, { x: flip ? 0 : canvas.width - w, y: canvas.height - h - offsetHeight, w, h },
        flip ? { u0: 1, v0: 0, u1: 0, v1: 1 } : undefined, tint ?? undefined);
      const tip = hand.line ? art.tips?.[hand.state ?? 'Idle']?.[hand.frame ?? 0] : null;
      if (tip) drawLine(canvas, hand.line, tipOnCanvas(tip, canvas, { flip, offsetHeight }), view, tint);
      return true;
    },
  };
}
