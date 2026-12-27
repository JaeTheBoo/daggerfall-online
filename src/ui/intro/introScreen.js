// @ts-check
// The front door: the title screen with the main menu standing on it, and the main theme from the first moment the
// browser allows. The title is the continent from high over Tamriel, the map's names over it and the game's mark, still
// for the whole visit and let go when a game is chosen. The front door owns the theme's session; the title screen owns
// its canvas, listeners and frames.
import { MainTheme } from '../../systems/introTheme.js';
import { withIntroSong } from '../../systems/song/playerMusicRows.js';   // the player's own song in the theme's place
import { brandMark } from '../brandMark.js';
import { createIntroLandscape } from './introLandscape.js';
import { INTRO_MAP_LABELS, pictureToMetres } from './introTamriel.js';
import { holdTitle } from './titleHeld.js';   // tells the menu it stands on the title
import { PIXELIFY_FIVE_FACE, PIXEL_FONT_CSS } from '../pixelifyFive.js';
import { injectEnhancedFonts } from '../enhanced/enhancedStyle.js';
import { t } from '../../systems/textManager.js';

/** How long the menu takes to come up over the title (milliseconds). */
export const DOORS_FADE_MS = 650;
/** How long a decoding logo may take before the title draws the name in words instead (milliseconds). */
const LOGO_DECODE_TIMEOUT_MS = 10000;

// The title stands under the menu (#enhanced-menu is at 12). The menu's doors start at --intro-doors-top
// (ui/uiCalmStyle.js reads it): the mark's centre plus half its height, .17 of its width, the logo file's half rounded up.
const STYLE = `${PIXELIFY_FIVE_FACE}
#intro{position:fixed;inset:0;z-index:11;overflow:hidden;background:#06090b;color:#e5d5ab;
 ${PIXEL_FONT_CSS}isolation:isolate;pointer-events:none}
#intro *{box-sizing:border-box} #intro [hidden]{display:none!important}
.intro-scene{position:absolute;inset:0;overflow:hidden;background:radial-gradient(ellipse at 65% 42%,#6d6250 0,#233541 36%,#080e17 76%)}
.intro-landscape,.intro-map{position:absolute;inset:0;opacity:0;transition:opacity .8s ease-out}
.intro-landscape{display:block;width:100%;height:100%}
.intro-shown{opacity:1}
.intro-shade,.intro-vignette{position:absolute;inset:0}
.intro-shade{background:#030609;opacity:.62}
.intro-vignette{background:radial-gradient(ellipse at 50% 48%,transparent 28%,rgba(1,3,5,.35) 70%,rgba(1,3,5,.88) 100%)}
.intro-letterbox{position:absolute;inset:0;border-top:5.5dvh solid #040608;border-bottom:5.5dvh solid #040608}
.intro-title{position:absolute;left:50%;top:var(--intro-title-y);width:var(--intro-title-w);transform:translate(-50%,-50%)}
.intro-title .brand-logo{display:block;width:100%;height:auto;transform:translateX(-0.9%)}
.intro-title-fallback{font-size:clamp(28px,7vw,100px);text-align:center;margin:0;letter-spacing:.05em}
.intro-label{position:absolute;left:0;top:0;white-space:nowrap;transform-origin:0 0;text-transform:uppercase;color:#f1e2b8;text-shadow:0 1px 6px #000,0 0 2px #000;will-change:transform}
.intro-label span{display:block;transform:translate(-50%,-50%)}
.intro-label[data-kind=province]{font-size:clamp(11px,1.3vw,18px);letter-spacing:.3em}
.intro-label[data-kind=sea]{font-size:clamp(9px,.9vw,13px);letter-spacing:.24em;color:#b4cad2;opacity:.8}
.intro-label[data-kind=capital]{font-size:clamp(9px,.95vw,13px);letter-spacing:.18em;color:#ffd98a}
.intro-label[data-kind=capital] span:before{content:'◆';display:block;font-size:9px;margin-bottom:3px;color:#ffcf6a}
:root{--intro-title-y:41dvh;--intro-title-w:min(58.3vw,843px,100.9dvh);--intro-doors-top:calc(var(--intro-title-y) + var(--intro-title-w) * .17)}
@media(max-height:620px){:root{--intro-title-y:37dvh;--intro-title-w:min(47.3vw,662px,81.9dvh)}}
@media(max-width:600px){:root{--intro-title-y:33dvh;--intro-title-w:90vw}.intro-label[data-kind=sea]{display:none}.intro-letterbox{border-width:4dvh 0}}
@media(max-height:450px){:root{--intro-title-y:32dvh;--intro-title-w:min(37.8vw,441px)}}
@media(prefers-reduced-motion:reduce){.intro-landscape,.intro-map{transition:none}}
`;

/**
 * @param {Document} doc
 * @param {string} tag
 * @param {string | null} [className]
 * @param {string} [text]
 */
const make = (doc, tag, className = null, text = '') => {
  const node = doc.createElement(tag);
  if (className) node.className = className;
  if (text) node.textContent = text;
  return node;
};

/**
 * Whether the picture decoded in time; one that did not is hidden.
 * @param {HTMLImageElement} image
 */
async function decodedImage(image) {
  let timer;
  try {
    await Promise.race([image.decode(), new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('Image timed out')), LOGO_DECODE_TIMEOUT_MS); })]);
    return image.naturalWidth > 0;
  } catch {
    image.hidden = true;
    return false;
  } finally { clearTimeout(timer); }
}

/**
 * Mount the title screen, tell the page the title is held, and open the menu on it: inert while it fades in, then its
 * first door focused. Answers the one call that lets the title go, or null when the menu could not be opened on it.
 * @param {{ onReveal: () => void, doc?: Document, makeLandscape?: typeof createIntroLandscape }} options `onReveal`
 *   opens the menu; `makeLandscape` is the tests' stand-in for the WebGL landscape
 * @returns {(() => void) | null}
 */
export function runTitleScreen({ onReveal, doc = document, makeLandscape = createIntroLandscape }) {
  const win = doc.defaultView;
  const reduced = win.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
  const host = make(doc, 'section'); host.id = 'intro';
  host.setAttribute('aria-label', t('menu.intro.aria', 'Daggerfall Online introduction'));
  host.setAttribute('aria-hidden', 'true');   // a picture under the menu: its words are the menu's
  const style = make(doc, 'style'); style.textContent = STYLE; host.append(style);
  injectEnhancedFonts(doc);   // the map's words are the skin's face: ask for it now, not when the menu mounts
  const scene = make(doc, 'div', 'intro-scene');
  const canvas = /** @type {HTMLCanvasElement} */ (make(doc, 'canvas', 'intro-landscape'));
  const map = make(doc, 'div', 'intro-map');
  const labels = INTRO_MAP_LABELS.map((entry) => {
    const node = make(doc, 'div', 'intro-label'); node.dataset.kind = entry.kind;
    node.append(make(doc, 'span', null, entry.name)); map.append(node);
    return { node, at: pictureToMetres(entry.at[0], entry.at[1]) };
  });
  const title = make(doc, 'div', 'intro-title');
  const logo = brandMark(doc); title.append(logo);
  void decodedImage(logo).then((ok) => { if (!ok) title.append(make(doc, 'h1', 'intro-title-fallback', 'Daggerfall Online')); });
  scene.append(canvas, map, make(doc, 'div', 'intro-shade'), make(doc, 'div', 'intro-vignette'), make(doc, 'div', 'intro-letterbox'), title);
  host.append(scene); doc.body.append(host);

  let landscape = null, over = false, frameId = null, fadeTimer = null, menuHost = null;

  /** Draw the map and set its names where they fall; a draw that throws keeps the picture it has and draws no more. */
  function draw() {
    frameId = null;
    if (!landscape) return;
    try {
      const width = Math.max(1, host.clientWidth), height = Math.max(1, host.clientHeight);
      landscape.render(width, height, reduced);
      for (const label of labels) {
        const [x, y, front] = landscape.project([label.at[0], 0, label.at[1]]);
        label.node.hidden = !front;
        if (front) label.node.style.transform = `translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`;
      }
    } catch (error) {
      console.warn('[title] the map stopped drawing:', error.message);
      win.removeEventListener('resize', requestDraw);
      landscape?.dispose(); landscape = null;
    }
  }
  function requestDraw() { if (!over && frameId === null) frameId = win.requestAnimationFrame(draw); }
  function onContextLost(event) {
    event.preventDefault();
    landscape?.dispose(); landscape = null;
    canvas.classList.remove('intro-shown'); map.classList.remove('intro-shown');
  }

  /** The release: the picture, its listeners and the page's mark, once. */
  const release = () => {
    if (over) return;
    over = true;
    win.cancelAnimationFrame(frameId); frameId = null;
    win.clearTimeout(fadeTimer);
    win.removeEventListener('resize', requestDraw);
    canvas.removeEventListener('webglcontextlost', onContextLost);
    landscape?.dispose(); landscape = null;
    holdTitle(false, doc);
    host.remove();
    if (menuHost) menuHost.inert = false;
  };

  holdTitle(true, doc);
  try { onReveal(); menuHost = doc.getElementById('enhanced-menu'); }
  catch (error) { console.warn('[title] the menu did not open on the title:', error.message); release(); return null; }
  if (menuHost) {
    menuHost.inert = true;
    if (!reduced) menuHost.animate?.([{ opacity: 0 }, { opacity: 1 }], { duration: DOORS_FADE_MS, easing: 'ease-out' });
    fadeTimer = win.setTimeout(() => {
      fadeTimer = null;
      menuHost.inert = false;
      menuHost.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
    }, reduced ? 0 : DOORS_FADE_MS);
  }
  win.addEventListener('resize', requestDraw);
  canvas.addEventListener('webglcontextlost', onContextLost);
  // the menu paints first: the map's programs and its build start two frames later, and it fades in once built
  win.requestAnimationFrame(() => win.requestAnimationFrame(() => {
    if (over) return;
    landscape = makeLandscape(canvas);
    landscape?.mapReady.then((ready) => {
      if (!ready || over) return;
      canvas.classList.add('intro-shown'); map.classList.add('intro-shown');
      requestDraw();
    });
  }));
  return release;
}

/**
 * The front door: the title with the menu on it and the main theme, asked for at once and at each press until the
 * browser lets it play. Answers the menu's choice once both are let go; `title` and `music` off open the menu silent.
 * @template Choice
 * @param {() => Promise<Choice>} openMenu mounts the menu and answers its choice
 * @param {{ title?: boolean, music?: boolean, doc?: Document, theme?: MainTheme }} [options] `theme` is the tests'
 * @returns {Promise<Choice>}
 */
export async function runTitleFrontDoor(openMenu, {
  title = true,
  music = true,
  doc = document,
  theme = new MainTheme({ fetcher: withIntroSong((url, init) => fetch(url, init)) }),
} = {}) {
  let menu = null, release = null;
  const reveal = () => { menu ??= openMenu(); };
  const play = () => {
    void Promise.all([theme.unlock(), theme.prepare()]).then(([running, loaded]) => {
      if (running && loaded) theme.start();
    });
  };
  const onPress = () => { if (theme.context?.state !== 'running') play(); };
  const onVisibility = () => {
    if (doc.hidden) void theme.pause().catch(() => {});
    else if (theme.source) void theme.unlock();
  };
  if (music) {
    doc.addEventListener('pointerdown', onPress);
    doc.addEventListener('keydown', onPress);
    doc.addEventListener('visibilitychange', onVisibility);
    play();
  }
  try {
    // a title that cannot be built leaves the menu on its own sky
    if (title) {
      try { release = runTitleScreen({ onReveal: reveal, doc }); }
      catch (error) { console.warn('[title] opening the menu without the title:', error.message); }
    }
    reveal();
    return await menu;
  } finally {
    release?.();   // the title goes with the menu, before the scene asks for the GPU
    doc.removeEventListener('pointerdown', onPress);
    doc.removeEventListener('keydown', onPress);
    doc.removeEventListener('visibilitychange', onVisibility);
    await theme.dispose();
  }
}
