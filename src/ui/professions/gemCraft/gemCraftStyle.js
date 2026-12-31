// @ts-check
// The layout of a craft with gems: the sockets on their curve, the cards, the quality boxes, the goods, the gem windows and
// the grinding wheel, and the tiles every craft station picks its materials from. In the kit's own tones
// (ui/enhanced/enhancedFrame.js), appended to the professions' sheet (ui/enhanced/enhancedPlusStyle.js).
import { FRAME_TONES as T } from '../../enhanced/enhancedFrame.js';

const INK = '#d8cfae';
const INK_HI = '#efe0b8';
const INK_DIM = '#b9ab93';
const SHORT = '#f0907c';
const WELL = '#090b0f';
const RAISED = `${T.stoneLit} ${T.stoneDim} ${T.stoneDark} ${T.stoneMid}`;
const SUNK = `${T.stoneDark} ${T.stoneMid} ${T.stoneLit} ${T.stoneDim}`;
const BRASS = `${T.brassHi} ${T.brassLo} #5c3f1a ${T.brass}`;
const CHOSEN = '#2a2217';

/** A list of affixes, each with its chance, and what a reroll can give: the crafting screen's and the Reforge window's. */
export const AFFIX_LIST_CSS = `.gem-share { text-align: end; font-variant-numeric: tabular-nums; }
.gem-affixes { list-style: none; margin: 0; padding: 0; font-size: 13px; line-height: 1.2; }
.gem-affixes li { display: flex; justify-content: space-between; gap: 8px; padding: 4px 0; border-top: 1px solid ${T.stoneDark}; color: ${INK}; }
.gem-affixes .gem-share { flex: none; color: ${INK_DIM}; }
.reforge-card .reroll-odds, .reforge-card .reroll-none { flex: 1 0 100%; order: 2; }
.reroll-odds, .reroll-none { margin: 2px 0 6px; font-size: 13px; line-height: 1.25; color: ${INK_DIM}; }
.reroll-odds summary { cursor: pointer; padding: 4px 0; }
.reroll-odds summary:focus-visible { outline: 2px solid ${T.brassHi}; outline-offset: 2px; }
`;

/** A craft box answers to its own width, not the window's: the page stands in panes from a phone's to a wide screen's. */
export const GEM_CRAFT_CSS = `/* ── A CRAFT WITH GEMS ── */
.prof-craft { container: craft / inline-size; }
.gem-head { display: block; margin: 12px 0 6px; padding-top: 10px; border-top: 1px solid ${T.stoneDim}; font-weight: normal; font-size: 14px; color: ${INK_DIM}; }

/* the tiles a piece's material and a garment's dye are chosen from, and a pattern's picture on its card */
.prof-tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(92px, 1fr)); gap: 6px; }
.prof-tiles .prof-family { display: grid; justify-items: center; align-content: end; gap: 3px; min-height: 78px; padding: 6px 3px; text-align: center; line-height: 1.15; }
.prof-tiles .prof-family b { font-weight: normal; }
.prof-tiles .prof-family span { font-size: 11px; color: ${INK_DIM}; }
.prof-tiles .prof-family.prof-locked img { opacity: 0.45; }
.prof-tiles img, .prof-recipe .gem-piece-picture, .gem-pedestal img, .gem-socket-picture, .gem-tile-picture, .gem-trade-picture, .grind-stones img { image-rendering: pixelated; }
.prof-tiles .prof-matpic { margin: 0; }
.prof-recipe:has(> .gem-piece-picture) { justify-items: center; align-content: end; text-align: center; }
.prof-dyes { display: flex; flex-wrap: wrap; gap: 4px; margin: 4px 0; }
.prof-dyes .prof-family { display: inline-flex; align-items: center; gap: 6px; }
.prof-swatch { width: 14px; height: 14px; box-shadow: 0 0 0 1px ${T.outline}, inset 0 0 0 1px rgba(255,255,255,0.25); }

/* the sockets: the first at the top, the second to its left, the third to its right, the piece under them */
.gem-arc { position: relative; height: 330px; margin: 12px auto 0; width: 100%; max-width: 560px; text-shadow: none; }
.gem-arc.plain { height: auto; }
.gem-curve { position: absolute; left: 15%; right: 15%; top: 40px; height: 150px; box-sizing: border-box; border: 2px solid ${T.stoneDim}; border-bottom: 0; border-radius: 50% 50% 0 0 / 100% 100% 0 0; pointer-events: none; }
.gem-place { position: absolute; width: 124px; transform: translateX(-50%); display: grid; justify-items: center; gap: 4px; text-align: center; line-height: 1.15; }
.gem-place-1 { left: 50%; top: 4px; }
.gem-place-2 { left: 15%; top: 104px; }
.gem-place-3 { left: 85%; top: 104px; }
.gem-place > b { margin-top: 8px; font-weight: normal; font-size: 14px; color: ${INK_HI}; }
.gem-place > span { font-size: 13px; color: ${INK_DIM}; }
.gem-socket { width: 70px; height: 70px; padding: 0; display: grid; place-items: center; cursor: pointer; font: inherit; font-size: 28px; line-height: 1;
  color: ${T.stoneLit}; border: 3px solid; border-color: ${SUNK}; background: ${WELL};
  box-shadow: 0 0 0 2px ${T.outline}, 0 0 0 5px ${T.stoneLo}, 0 0 0 7px ${T.outline}; }
.gem-socket:hover:not(:disabled) { background: #161a22; color: ${INK_HI}; }
.gem-socket:focus-visible, .gem-tile:focus-visible, .gem-strength:focus-visible, .wild-offer:focus-visible { outline: 2px solid ${T.brassHi}; outline-offset: 2px; }
.gem-socket.filled { box-shadow: 0 0 0 2px ${T.outline}, 0 0 0 5px ${T.brass}, 0 0 0 7px ${T.outline}, 0 0 20px 4px var(--glow, transparent); }
.gem-socket.short { box-shadow: 0 0 0 2px ${T.outline}, 0 0 0 5px #7a3a2c, 0 0 0 7px ${T.outline}; }
.gem-socket.short .gem-socket-picture { opacity: 0.45; }
.gem-socket.short ~ span { color: ${SHORT}; }
.gem-socket:disabled { cursor: default; }
.gem-socket.closed { background: #14120e; border-color: #1c1a15; }
.gem-bars { width: 24px; height: 4px; background: ${T.stoneLo}; box-shadow: 0 9px 0 ${T.stoneLo}, 0 -9px 0 ${T.stoneLo}; }
.gem-piece { position: absolute; left: 50%; bottom: 0; transform: translateX(-50%); width: min(280px, 48%); display: grid; justify-items: center; gap: 2px; text-align: center; line-height: 1.2; }
.gem-arc.plain .gem-piece { position: static; transform: none; width: 100%; }
.gem-pedestal { min-height: 112px; display: grid; place-items: center; }
.gem-piece > b { font-weight: normal; font-size: 18px; color: ${INK_HI}; }
.gem-piece > span { font-size: 13px; color: ${INK_DIM}; }

/* what goes into the piece: its points, and a card for each gem */
.gem-points { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 10px; margin: 0 0 6px; }
.gem-points strong { font-weight: normal; font-size: 26px; line-height: 1; color: #ffdc82; }
.gem-points span { font-size: 13px; color: ${INK_DIM}; }
.gem-cards { display: grid; gap: 8px; grid-template-columns: repeat(auto-fit, minmax(min(100%, 230px), 1fr)); }
.gem-card { border: 2px solid ${T.stoneDim}; background: ${WELL}; padding: 8px; min-width: 0; }
.gem-card-head { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0 8px; font-size: 14px; }
.gem-card-head b { font-weight: normal; color: ${INK_HI}; }
.gem-card-head span { color: ${INK_DIM}; }
.gem-strengths { display: grid; margin: 6px 0; }
.gem-strength { --tone: #9c9686; display: grid; grid-template-columns: 56px minmax(0, 1fr) 40px; align-items: center; gap: 8px; min-height: 28px; padding: 0 6px;
  border: 0; background: none; font: inherit; font-size: 13px; text-align: start; color: var(--tone); cursor: pointer; }
.gem-strength:hover { background: #171b23; }
.gem-strength[aria-pressed="true"] { background: #231e15; box-shadow: inset 3px 0 0 var(--tone); }
.gem-tone-good { --tone: #c0a565; }
.gem-tone-strong { --tone: #dd9a3e; }
.gem-tone-prized { --tone: #ffdc82; }
.gem-tone-chaos { --tone: #c598f0; }
.gem-bar { display: block; height: 7px; background: #1b1e25; }
.gem-bar i { display: block; height: 100%; background: var(--tone); }
${AFFIX_LIST_CSS}
/* how good it comes out, and what it takes */
.quality-boxes { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 5px; }
.quality-box { display: grid; align-content: end; gap: 2px; padding: 5px 3px; border: 2px solid ${T.stoneDim}; background: ${WELL}; text-align: center; font-size: 12px; line-height: 1.2; color: ${INK_DIM}; }
.quality-box b { font-weight: normal; font-size: 17px; color: ${INK_HI}; }
.quality-box.none { opacity: 0.45; }
.prof-craft .quality-fact, .prof-craft .px-note { margin: 6px 0 0; font-size: 13px; line-height: 1.35; text-align: start; color: ${INK}; }
.prof-craft .quality-fact + .quality-fact { margin-top: 2px; }
.prof-goods { display: flex; flex-wrap: wrap; gap: 6px; }
.prof-goods .prof-input { gap: 6px; min-height: 32px; padding: 3px 8px; border: 2px solid ${T.stoneDim}; background: ${WELL}; }
.prof-goods .prof-input.prof-short { color: ${SHORT}; border-color: #7a3a2c; }
.prof-goods .prof-matpic { margin: 0; }
/* what refining takes and gives stand side by side where the box has the width */
.prof-refine { display: flex; flex-wrap: wrap; gap: 4px 24px; }
.prof-refine > .prof-refine-part { flex: 1 1 260px; min-width: 0; display: flex; flex-direction: column; gap: 4px; }
.prof-refine > .px-note { flex: 1 1 100%; }
.prof-acts { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin: 8px -8px -8px; padding: 10px 8px; }
.prof-craft > .prof-acts { position: sticky; bottom: 0; z-index: 1; background: #0d0f13; border-top: 2px solid ${T.stoneDim}; }

/* the windows of a socket's gem and of a Wild gem, and the Combine tab */
.made-box.gem-picker > .card { width: min(640px, calc(100vw - 24px)); }
.made-box.wild > .card { width: min(460px, calc(100vw - 32px)); }
.gem-grid { display: grid; grid-template-columns: minmax(0, 1.6fr) repeat(5, minmax(0, 1fr)); gap: 4px; align-items: stretch; font-size: 13px; color: ${INK_HI}; }
.gem-grade { align-self: end; text-align: center; font-size: 12px; color: ${INK_DIM}; }
.gem-kind { align-self: center; line-height: 1.15; }
.gem-kind small { display: block; font-size: 12px; color: ${INK_DIM}; }
.gem-tile { min-height: 48px; padding: 3px 0; display: grid; justify-items: center; align-content: center; gap: 3px; font: inherit; font-size: 12px; color: ${INK};
  border: 2px solid; border-color: ${RAISED}; background: ${T.groundButton}; cursor: pointer; }
.gem-tile:hover:not(:disabled) { background: ${T.groundButtonHi}; }
.gem-tile.on { border-color: ${BRASS}; background: ${CHOSEN}; }
.gem-tile:disabled { opacity: 0.35; cursor: default; }
.wild-offers { display: grid; gap: 8px; }
.wild-offer { min-height: 46px; }
.gem-trade { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 10px; margin: 12px 0 4px; font-size: 14px; color: ${INK_DIM}; }
.gem-trade b { font-weight: normal; color: ${INK_HI}; }

/* the Sockets tab: the pack's pieces, the one on the bench with its sockets, and what the last try came to */
.socket-pieces { max-height: 300px; overflow-y: auto; padding: 2px; }
.prof-tiles .prof-family img.gem-piece-picture { max-width: 100%; }
.socket-bench { display: grid; gap: 12px; margin: 10px 0; padding: 12px; border: 2px solid; border-color: ${SUNK}; background: ${WELL}; }
.socket-stand { display: grid; justify-items: center; align-content: center; gap: 4px; min-height: 120px; text-align: center; line-height: 1.2; }
.socket-stand img { image-rendering: pixelated; margin-bottom: 6px; }
.socket-stand b, .socket-rows b { font-weight: normal; color: ${INK_HI}; }
.socket-stand b { font-size: 18px; }
.socket-stand span, .socket-rows small { font-size: 13px; color: ${INK_DIM}; }
.socket-rows { list-style: none; margin: 0; padding: 0; display: grid; align-content: center; gap: 10px; }
.socket-rows li { display: grid; grid-template-columns: 44px minmax(0, 1fr); gap: 12px; align-items: center; line-height: 1.25; }
.socket-rows li.closed b { color: ${INK_DIM}; }
.socket-rows small { display: block; }
.socket-well { width: 38px; height: 38px; border: 3px solid; border-color: #5c3f1a ${T.brass} ${T.brass} #5c3f1a; border-radius: 50%; background: radial-gradient(circle at 50% 60%, #050608 0 45%, #1a1712 75%); box-shadow: 0 0 0 1px ${T.outline}; }
.socket-well.shut { opacity: 0.55; border-color: ${SUNK}; background: repeating-linear-gradient(0deg, #2a2620 0 5px, #14120e 5px 10px); }
.socket-told { margin: 8px 0; font-size: 15px; color: #ffdc82; }
.socket-told.bad { color: ${SHORT}; }
.socket-choices { display: grid; grid-template-columns: repeat(auto-fill, minmax(56px, 1fr)); gap: 4px; }
.socket-choices.named { grid-template-columns: repeat(3, minmax(0, 1fr)); }
.socket-choices.named b { font-weight: normal; line-height: 1.15; }
.prof-craft > .gem-head:first-child { margin-top: 0; padding-top: 0; border-top: 0; }

/* the wheel: the stone, the word on it, and the piece's gems under it */
.grind { display: grid; justify-items: center; gap: 8px; margin-top: 8px; text-align: center; }
.prof-craft .grind .prof-heatword { margin: 0; font-size: 14px; line-height: 1.3; }
.grind-stage { width: min(480px, 100%, max(44vh, 280px)); aspect-ratio: 6 / 5; background: ${WELL}; box-shadow: 0 0 0 1px ${T.outline}, inset 0 0 0 2px ${T.stoneLo}; cursor: pointer; }
.grind-stage, .grind-hold { touch-action: none; user-select: none; -webkit-user-select: none; -webkit-touch-callout: none; }
.grind-hold { min-width: 210px; min-height: 46px; }
.grind-hold.held { background-color: #4a3720; }
.grind-count { margin: 0; font-size: 14px; color: ${INK_HI}; }
.grind-said { margin: 0; min-height: 1.3em; font-size: 14px; }
.grind-said.clean { color: ${T.brassHi}; }
.grind-said.early, .grind-said.deep { color: ${SHORT}; }
.grind-stones { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px 24px; }
.grind-stone { display: grid; justify-items: center; gap: 6px; opacity: 0.45; }
.grind-stone.now { opacity: 0.85; }
.grind-stone.done { opacity: 1; }
.grind-stone:not(.done) img { filter: grayscale(0.7) brightness(0.6); }

/* the Unknown Gems tab: the types, what one can hold, and the trade of three gems for one; and a set gem's well */
.refine-types { grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); }
.refine-rarity { display: block; margin: 10px 0 4px; font-weight: normal; font-size: 13px; color: var(--ring); }
.refine-gems { display: grid; gap: 4px; grid-template-columns: repeat(auto-fill, minmax(min(100%, 210px), 1fr)); }
.refine-gem { display: grid; grid-template-columns: 40px minmax(0, 1fr) auto; gap: 3px 8px; align-items: center; align-content: start; min-height: 44px; padding: 4px 8px 4px 4px;
  border: 2px solid ${T.stoneDim}; background: ${WELL}; font: inherit; font-size: 13px; line-height: 1.2; text-align: start; color: ${INK}; cursor: pointer; }
.refine-gem:hover { background: #171b23; }
.refine-gem.on { border-color: ${T.brass}; background: #231e15; }
.refine-gem:focus-visible, .refine-well:focus-visible, .chip-stage:focus-visible { outline: 2px solid ${T.brassHi}; outline-offset: 2px; }
.refine-gem img, .gem-set-picture img, .refine-well img, .socket-well img { image-rendering: pixelated; justify-self: center; filter: drop-shadow(0 0 3px var(--ring)); }
.gem-set-picture { display: grid; place-items: center; }
.refine-name { grid-column: 2; min-width: 0; }
.refine-name b { display: block; font-weight: normal; font-size: 14px; color: ${INK_HI}; }
.refine-name small { font-size: 12px; color: ${INK_DIM}; }
.refine-does { grid-column: 1 / -1; padding: 2px 4px 4px; line-height: 1.35; }
.refine-trade { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin: 8px 0; }
.refine-well, .socket-well.set { display: grid; place-items: center; padding: 0; }
.refine-well { width: 46px; height: 46px; border: 3px solid; border-color: ${SUNK}; border-radius: 50%; background: ${WELL}; box-shadow: 0 0 0 1px ${T.outline}; }
.refine-well.set { border-color: var(--ring); cursor: pointer; }
.socket-well.set { border-color: var(--ring); }
.socket-rows .act { margin-top: 6px; }
.refine-offers { display: grid; grid-template-columns: repeat(auto-fill, minmax(88px, 1fr)); gap: 4px; }
.refine-offers small { font-size: 12px; line-height: 1.15; text-align: center; }
.gem-set-ask { display: grid; justify-items: center; gap: 6px; text-align: center; line-height: 1.35; }
.gem-set-ask b { font-weight: normal; font-size: 18px; color: ${INK_HI}; }
.gem-set-ask p { margin: 0; font-size: 14px; color: ${INK}; }

/* the stone being chipped, the blows left and the two tools */
.chip-bench { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; gap: 8px; width: 100%; }
.chip-stage { width: min(540px, max(100% - 140px, 240px), max(60vh, 240px)); aspect-ratio: 6 / 5; background: #0d0f14; box-shadow: 0 0 0 1px ${T.outline}, inset 0 0 0 2px ${T.stoneLo};
  cursor: crosshair; image-rendering: pixelated; touch-action: none; user-select: none; -webkit-user-select: none; -webkit-touch-callout: none; }
.chip-blows { width: min(540px, 100%); height: 10px; background: ${WELL}; box-shadow: 0 0 0 1px ${T.outline}, inset 0 0 0 1px ${T.stoneLo}; }
.chip-blows i { display: block; height: 100%; width: 100%; background: ${T.brass}; }
.chip-tools { flex: 1 1 130px; display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
.chip-tools .act { min-width: 130px; }
.chip-tools .act small { display: block; font-size: 12px; color: ${INK_DIM}; }
.chip-tools .act[aria-pressed="true"] { border-color: ${BRASS}; background-color: ${CHOSEN}; }

@container craft (max-width: 400px) {
  .chip-stage { width: 100%; }
  .gem-arc { height: 372px; }
  .gem-arc.plain { height: auto; }
  .gem-place { width: 100px; }
  .gem-place-2 { left: 17%; top: 124px; }
  .gem-place-3 { left: 83%; top: 124px; }
  .gem-piece { width: 56%; }
  .socket-choices:not(.named) { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  .quality-boxes { grid-template-columns: minmax(0, 1fr); gap: 3px; }
  .quality-box { display: flex; flex-direction: row-reverse; justify-content: space-between; align-items: baseline; padding: 3px 9px; font-size: 13px; }
}
@container craft (min-width: 520px) { .socket-bench { grid-template-columns: 230px minmax(0, 1fr); } }
@media (max-width: 480px) {
  .gem-grid { gap: 3px; }
  .gem-grade { justify-self: center; writing-mode: vertical-rl; rotate: 180deg; text-align: start; }
}
@media (pointer: coarse) { .gem-strength { min-height: 40px; } .prof-acts .act { min-height: 44px; } }
`;
