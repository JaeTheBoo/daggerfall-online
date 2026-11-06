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
import { TOOL_FORGE, toolFrameFile } from './toolForge.js';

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

  async function picture(path) {
    const res = await fetch(url(path));
    if (!res?.ok) throw new Error(`${path}: ${res?.status}`);
    return decode(new Uint8Array(await res.arrayBuffer()));
  }

  function load(tool, pal) {
    arts.set(tool, null);
    const dye = weaponDyeColor(WEAPON_MATERIALS.Iron);   // a tool's iron is plain iron
    const states = Object.entries(TOOL_FORGE[tool]);
    Promise.all(states.map(([state, n]) => Promise.all(Array.from({ length: n }, (_, k) => picture(toolFrameFile(tool, state, k))))))
      .then((pics) => {
        const art = {};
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

  return {
    /**
     * Draw `hand` ({ tool, state, frame }) over the scene. False while its frames are not in, or it names none.
     * @param {any} canvas @param {{ tool?: string, state?: string, frame?: number } | null} hand
     * @param {{ tint?: any, flipHorizontal?: boolean, offsetHeight?: number }} [o]
     */
    draw(canvas, hand, { tint = null, flipHorizontal = getInt('Controls', 'Handedness', 0, 3) === 1, offsetHeight = weaponOffsetHeight() } = {}) {
      const art = hand?.tool ? artOf(hand.tool) : null;
      const rec = art?.[hand?.state ?? 'Idle'];
      if (!rec) return false;
      const tex = rec.frames[Math.max(0, Math.min(rec.frames.length - 1, hand.frame ?? 0))];
      const w = (rec.width * canvas.width) / NATIVE_W, h = (rec.height * canvas.height) / NATIVE_H;
      const flip = flipHorizontal && !ONE_WAY.includes(hand.state ?? 'Idle');
      renderer.drawScreenQuad(tex, { x: flip ? 0 : canvas.width - w, y: canvas.height - h - offsetHeight, w, h },
        flip ? { u0: 1, v0: 0, u1: 0, v1: 1 } : undefined, tint ?? undefined);
      return true;
    },
  };
}
