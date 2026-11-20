// The Enhanced skins' kit, run through the JS that owns it: src/ui/enhanced/enhancedFrame.js's tones, Plus themes and
// frame picture (frameSvg, read back pixel by pixel), and src/systems/uiSkin.js's skin answers. The crate
// dfo-ui-enhanced's tests/kit.rs matches these. Colours and geometry only; no game text.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

export default async function () {
  const f = await import('../../../src/ui/enhanced/enhancedFrame.js');
  const skin = await import('../../../src/systems/uiSkin.js');
  const n = f.BAND * 2 + 1;
  const grid = Array(n * n).fill(null);
  for (const m of f.frameSvg().matchAll(/<rect x='(\d+)' y='(\d+)' width='1' height='1' fill='([^']+)'\/>/g)) {
    grid[Number(m[2]) * n + Number(m[1])] = m[3];
  }
  const cases = [
    ['?skin=classic', 'classic'],
    ['?skin=enhanced', 'enhanced'],
    ['?skin=modern', null],
    ['', null],
  ];
  return {
    tones: f.FRAME_TONES,
    themes: Object.entries(f.PLUS_THEMES).map(([id, t]) => ({ id, ...t, marble: !!t.marble })),
    defaultTheme: f.DEFAULT_PLUS_THEME,
    band: f.BAND,
    edge: f.EDGE,
    outset: f.OUTSET,
    toastFadeMs: f.TOAST_FADE_MS,
    frame: grid,
    skins: skin.SKINS,
    skinNames: skin.SKIN_NAMES,
    defaultSkin: skin.DEFAULT_SKIN,
    overrides: cases.map(([q, want]) => [q, skin.skinOverride(q), want]),
  };
}
