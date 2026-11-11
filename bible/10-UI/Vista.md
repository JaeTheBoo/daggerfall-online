# The vista

The vista is the living backdrop behind the enhanced front door's sections, the character wizard, the Ascension, the
loading screen and the website. It is a night over a bay of Tamriel, drawn as pixel art by one shader from nothing but
seeded noise. It holds two moons, Masser and Secunda, with their roads on the water. A castle on a rock shows lit
windows, a gate between torches, chimney smoke and a ruby banner. A lighthouse turns its beam, a ship crosses the bay,
and the Milky Way, shooting stars, bats, fog, pines, grass and fireflies move through it.

## How it works

**The picture** (`src/ui/vista/vistaShader.js`) is one full-screen pass. It draws at art resolution, tests every shape
at the pixel's centre, and snaps each colour to `VISTA_PALETTE` through the skin's 4x4 Bayer threshold in Oklab, so
gradients step and edges stay hard. Each layer moves by whole pixels: the stars twinkle in four steps, the water and
flames move at 8 frames a second, and clouds and fog drift. The bay mirrors each thing about its own waterline, so lit
windows break into streaks on the swell.

**The grid and the layout** (`src/ui/vista/vistaLayout.js`). `vistaGrid` makes the art about `VISTA_ROWS` (300) pixels
tall, each art pixel a whole number of device pixels. `vistaLayout` places the landmarks by fractions of the screen's
half-width, so a phone held upright keeps the castle, the moons and the lighthouse on screen. Nearer things stand lower
on the water.

**The clock** (`vistaClock`) reads the wall clock, so everyone sees the same sky at the same moment. The shader's own
time wraps hourly to keep its float precise, and nothing jumps at the wrap. Every oscillator turns a whole number of
times an hour and every scroll crosses a whole number of noise tiles (the shader's `turns` and `slide`), and every
event's slot divides the hour. Each drift is wrapped to the noise tile in JavaScript; the noise's octave matrix is
whole numbers, so a wrap leaves no seam. The ship crosses every `SHIP_PERIOD` (15 minutes).

**Where it draws** (`src/ui/vista/vista.js` `createVista`). Where the browser can hand a canvas to a worker, the vista
draws in its own thread (`src/ui/vista/vistaWorker.js`), so a load that holds the page's thread cannot stall it. Without
that it draws on the page's thread; without WebGL2 the pixel ground (`src/ui/pixelGround.js`) stands in. Both threads
run one loop (`src/ui/vista/vistaLoop.js`): at most `VISTA_FPS` (30) frames a second, nothing while paused, hidden
or put away by a theme, and nothing while the context is lost; back, the next frame is drawn. A mouse's aim pans the
layers apart by depth; touch does not. Reduced motion draws one frame per size and rests.

**Its owners.** The front door (`src/ui/enhanced/enhancedMenu.js` `backdrop`) and the wizard
(`src/ui/enhanced/enhancedChargen.js`) each keep one vista per mount, move it into every rebuilt tree and dispose of it
at unmount, so a press never costs a new worker. The Ascension (`src/ui/enhanced/enhancedLevelUp.js`) owns one per
window. The loading screen (`src/ui/loadingScreen.js`) keeps one for the session, moved from screen to screen, so a
load never starts a worker or a context. It never draws on the page's thread (`pageThread: false`): without a worker
its pixel ground stands in, drawn once per window size. It wakes only when no screenshot covers the screen, and rests
while the screen steps aside. The element keeps `.px-ground`, so each theme's rule for the backdrop still reaches it.

**The website** (`index.html`, `src/ui/vista/siteVista.js`) runs one module, the vista's. The night drawn in CSS
(`scripts/landingHtml.mjs` `groundCss`) stays beneath it: it is what a reader without script or WebGL2 sees, and its
stars step aside once the vista's first frame is up. A hush keeps the door's words clear of the sky, and a veil dims
the sky as the reader goes down into the windows (`siteVeil`).

## Rules

- The website, the menu and the loading screen stand on a detailed, animated backdrop (the owner).
- The vista is the project's own art. It reads no game data and names no game file, so it may stand on the website.
  Its module and worker reach no game module beyond the pixel ground and the shared compile seam
  (`src/render/glProgram.js`).
- `?vista=worker|main|ground|off` forces where it draws. On the dev server alone, `?vistaat=<seconds>` freezes it at one
  instant for a probe. The website's handle on it (`__vista`) stands behind `?shot`, the gate of every probe surface.
- The film's held title stays the front door's home (TITLE-DOOR, `10-UI/UI-Arc.md`); the vista stands behind the home
  only when no title is held.

## Daggerfall Unity

DFU has no animated backdrop: its title screen is the game's own art, and its loads fade through `FadeBehaviour`. The
vista is DFO's own.

## Code and tests

- `src/ui/vista/vistaShader.js` - the picture and its palette
- `src/ui/vista/vistaLayout.js` - the grid, the landmarks, the clock and the noise tile
- `src/ui/vista/vistaGl.js` - the renderer: one context, one program, one texture
- `src/ui/vista/vistaLoop.js`, `src/ui/vista/vistaWorker.js` - the frame loop and its thread
- `src/ui/vista/vista.js` - the element, its fallbacks, sizing, aim and visibility
- `src/ui/vista/siteVista.js` - the website's mount and veil
- `test/ui/vista.test.js` - the grid, layout, clock, palette, uniforms, loop and fallbacks (`tools/mutants/vista.json`)
- `test/ui/enhanced/landing.test.js` - the website's one script and the vista's reach
- `tools/vistaProbe.mjs` - the vista in a real browser at several sizes, modes and moments, and its worker drawing
  on while the page's thread is held

## Open

- The vista draws Tamriel's night only; it has no dawn, day or weather of its own.
