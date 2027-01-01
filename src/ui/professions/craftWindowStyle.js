// @ts-check
// The layout of the Professions page's tiles (ui/professions/professionsPage.js) and of a craft's window
// (ui/professions/craftWindow.js). Both wear the pause window's own parts, so the kit and its themes paint them.
// Appended to the Plus sheet (ui/enhanced/enhancedPlusStyle.js).
import { GOODS_MADE_CSS } from './goodsMade.js';

/** The tiles, and the chosen one's page under them, the part that scrolls; the craft window, its stations' page the part that
 *  scrolls. The tiles and at least `--prof-pane-least` of the page stand: a screen too short for both scrolls them whole. */
export const CRAFT_WINDOW_CSS = `/* THE PROFESSIONS' TILES */
.px-body:has(.prof-page) { container-type: size; }
.px-qdetail.px-sys:has(> .prof-page) { display: flex; flex-direction: column; height: 100cqh; padding-bottom: 4px; }
.prof-page { --prof-pane-least: 180px; flex: 1 1 auto; display: grid; grid-template-rows: auto minmax(var(--prof-pane-least), 1fr); gap: 8px; }
@media (max-width: 480px) { .px-qdetail.px-sys:has(> .prof-page) { flex: none; } }
.prof-list { min-width: 0; }
.prof-page > .prof-pane { contain: size; overflow-y: auto; overscroll-behavior: contain; padding: 8px 10px 10px; border: 1px solid rgba(192,138,62,0.3); background: rgba(10,8,6,0.35); }
.prof-list > .px-divider:first-child, .prof-pane > .px-divider:first-child { margin-top: 0; }
.prof-list > .px-divider { margin: 8px 0 5px; }
.prof-pane .px-divword { letter-spacing: 0.12em; text-indent: 0; text-align: center; }
.prof-track-top b { white-space: nowrap; }
.prof-page .prof-tiles { grid-template-columns: repeat(auto-fill, minmax(78px, 1fr)); gap: 4px 3px; }
.prof-tile { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px; min-width: 0; min-height: 60px; padding: 4px 0 3px;
  font: inherit; font-size: 11px; letter-spacing: 0; line-height: 1.2; text-align: center; color: #d8cfae; background: rgba(10,8,6,0.55);
  border: 1px solid rgba(192,138,62,0.3); cursor: pointer; }
.prof-tile[data-dficon]::before { width: 26px; height: 26px; margin: 0; }
.prof-tile:hover, .prof-tile:focus-visible { border-color: rgba(243,207,134,0.75); outline: none; }
.prof-tile.on { color: #f3cf86; border-color: var(--brass, #c08a3e); background: rgba(192,138,62,0.18); }
.prof-tile-name { white-space: nowrap; }
.prof-tile-rank { font-size: 11px; letter-spacing: 0.06em; font-variant-numeric: tabular-nums; opacity: 0.85; }
.prof-hint { margin: 6px 0 0; font-size: 11px; line-height: 1.3; text-align: center; color: #b9ab93; }
.prof-open { margin: 0 0 6px; }
.prof-pane > .prof-specs { grid-template-columns: repeat(auto-fit, minmax(118px, 1fr)); }
/* A CRAFT'S WINDOW */
.craft-win { z-index: 39; display: flex; align-items: center; justify-content: center; }
.px-win.px-craftwin { width: min(1000px, 96vw); height: min(760px, 88vh); height: min(760px, 88dvh); box-sizing: border-box; background: #0a0c11; }
.px-craftwin > .px-body { display: flex; flex-direction: column; min-height: 0; padding: 14px 18px 12px; overflow: hidden; outline: none; }
.craft-head { flex: none; display: flex; align-items: flex-start; gap: 12px; }
.craft-head > .prof-track { flex: 1 1 auto; min-width: 0; margin: 0 0 6px; }
.px-winclose.craft-close { flex: none; min-width: 48px; padding: 4px 12px 8px; font-size: 26px; line-height: 1; letter-spacing: 0; text-indent: 0; }
.craft-tabs { flex: none; margin: 0 0 4px; }
.craft-tabs button[data-dficon]::before { width: 18px; height: 18px; margin: 0 8px 0 0; vertical-align: -3px; }
.craft-tabs .away { opacity: 0.6; }
.craft-tabs .away.on { opacity: 1; }
.px-craftwin .craft-body { flex: 1 1 auto; min-height: 0; padding: 4px 8px 12px 4px; overflow-y: auto; overscroll-behavior: contain; }
.craft-body > .prof-craft > .prof-acts { bottom: -12px; }
.craft-body > .prof-doors { margin: 4px 0 8px; }
.craft-body > .prof-doors .act { min-height: 34px; padding: 4px 14px; font-size: 13px; }
@media (pointer: coarse) { .craft-body > .prof-doors .act { min-height: 44px; } }
@media (max-width: 720px) {
  .px-win.px-craftwin { width: 100vw; height: 100vh; height: 100dvh; border-width: 0; }
  .px-craftwin > .px-body { padding: 8px 10px 6px; }
}
${GOODS_MADE_CSS}`;
