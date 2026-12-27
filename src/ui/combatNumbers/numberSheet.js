// @ts-check
// The combat numbers' style: the layer over the world, the numbers on it, and the settings panel that changes them.
// What tells one kind from another (its size, weight and colors) is not here: numberStyles.js writes it on each number.
import { PIXEL_STACK } from '../pixelifyFive.js';

/** The numbers, on the game's own layer and on the preview's. The layer takes no pointer and stands under the windows,
 *  so a number never blocks a click or floats over the pack. Every number rises at one steady speed: that is what keeps
 *  two that started apart from ever meeting. */
export const COMBAT_NUMBERS_CSS = `
#enhanced-hitnums { position: fixed; inset: 0; pointer-events: none; z-index: 1; overflow: hidden; }
.hitnum, .hitnum-tag { font-family: ${PIXEL_STACK}; -webkit-font-smoothing: none; font-style: normal; white-space: nowrap;
  font-size: calc(var(--num-size) * var(--hud-scale, 1) * 1px); font-weight: var(--num-weight); color: var(--num-color);
  text-shadow: 2px 2px 0 var(--num-edge), 0 0 8px var(--num-glow); }
.hitnum { position: absolute; left: calc(50% + var(--dx, 0px)); top: var(--top); translate: -50% 0; letter-spacing: 0.04em;
  line-height: 1.2; text-align: center; will-change: transform, opacity;
  animation: hitnum-rise var(--rise-ms) linear forwards, hitnum-fade var(--rise-ms) forwards; }
.hitnum-crit, .hitnum-backstab { animation-name: hitnum-rise, hitnum-pop; }
.hitnum-word, .hitnum-perfect, .hitnum-dodge, .hitnum-graze { letter-spacing: 0.2em; text-transform: uppercase; }
.hitnum-tag { display: block; letter-spacing: 0.22em; text-transform: uppercase; margin-top: -2px; }
.hitnum-still { animation-name: hitnum-still; animation-duration: var(--rise-ms); }
@keyframes hitnum-rise { to { transform: translateY(calc(-1 * var(--rise-px))); } }
@keyframes hitnum-fade {
  0% { opacity: 0; scale: 0.9; }
  12% { opacity: 1; scale: 1; }
  70% { opacity: 1; }
  100% { opacity: 0; }
}
@keyframes hitnum-pop {
  0% { opacity: 0; scale: 0.6; }
  14% { opacity: 1; scale: 1.18; }
  30% { scale: 1; }
  72% { opacity: 1; }
  100% { opacity: 0; }
}
@keyframes hitnum-still { 0%, 80% { opacity: 1; } 100% { opacity: 0; } }
`;

/** The settings panel under the Combat numbers row: the preview, the kinds, and the picked kind's look. */
export const COMBAT_NUMBER_SETTINGS_CSS = `
.numset { padding: 14px 18px 18px; border-bottom: 1px solid #20262e; }
.numset-stage { position: relative; height: 260px; overflow: hidden; border: 2px solid rgba(125,116,96,0.55);
  background: linear-gradient(#50708f 0%, #93a7ad 42%, #59603f 43%, #2b2f1d 78%, #14160e 100%); }
.numset-stage::before { content: ''; position: absolute; left: 50%; top: 50%; width: 5px; height: 5px; translate: -50% -50%;
  background: rgba(230,220,184,0.7); box-shadow: 0 0 0 1px rgba(0,0,0,0.6); }
.numset-kinds, .numset-fonts { display: grid; grid-template-columns: repeat(auto-fill, minmax(158px, 1fr)); gap: 6px; }
.numset-kinds { margin: 12px 0; }
.numset-kind, .numset-font { padding: 8px 6px; font: inherit; color: #d8cfae; cursor: pointer; overflow: hidden;
  background: rgba(12,14,18,0.6); border: 2px solid rgba(125,116,96,0.45); }
.numset-kind { display: flex; flex-direction: column; align-items: center; justify-content: flex-end; gap: 4px; min-height: 74px; }
.numset-kind[aria-pressed="true"], .numset-font[aria-pressed="true"] { border-color: #c08a3e; }
.numset-kind:hover, .numset-kind:focus-visible, .numset-font:hover, .numset-font:focus-visible { border-color: #c08a3e; outline: none; }
.numset-fontrow { flex-wrap: wrap; }
.numset-fonts { flex: 1 1 100%; }
/* letters of one height, whatever the font: some draw theirs at half the size of others */
.numset-font { min-height: 44px; font-size: 17px; font-size-adjust: 0.5; line-height: 1.2; letter-spacing: 0; text-align: center;
  overflow-wrap: anywhere; }
.numset-font[aria-pressed="true"] { color: rgb(243,239,44); }
.numset-kind-name { font-size: 12px; }
.numset-kind-name:only-child { margin: auto; }
.numset-kind .hitnum { position: static; translate: none; animation: none; margin: auto; max-width: 100%; overflow: hidden;
  font-size: min(calc(var(--num-size) * 1px), 34px); }
.numset-kind.off .hitnum { opacity: 0.3; text-decoration: line-through; }
.numset .row { padding-left: 0; padding-right: 0; }
.numset .acts { margin-top: 12px; }
/* with the height for it, the preview stays in view, under the settings' toolbar, while the controls below it are used */
@media (min-width: 701px) and (min-height: 700px) {
  .numset-stage { position: sticky; top: var(--opt-tools-h, 0px); z-index: 2; }
}
@media (max-width: 700px) {
  .numset { padding: 12px; }
  .numset-kinds, .numset-fonts { grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); }
}
`;
