// @ts-check
// The Gathering window's layout (ui/gathering/gatheringWindow.js) and its button on the pack's figure. The window wears
// the finished-pieces window's frame, so the kit and its themes paint it. Part of the Plus sheet.

/** Five cards across, two on a narrow screen. */
export const GATHERING_CSS = `/* THE GATHERING WINDOW */
.made-box.gathering > .card { width: min(1040px, calc(100vw - 32px)); }
.gather-body { display: flex; flex-direction: column; gap: 10px; }
.gather-said { margin: 0; text-align: center; font-size: 14px; color: #f3cf86; }
.gather-slots { display: grid; gap: 10px; grid-template-columns: repeat(2, minmax(0, 1fr)); }
@media (min-width: 760px) { .gather-slots { grid-template-columns: repeat(5, minmax(0, 1fr)); } }
.gather-slot { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 8px; text-align: center; min-width: 0;
  background: rgba(0,0,0,0.28); border: 1px solid rgba(163,152,128,0.28); }
.gather-slot-name { margin: 0; font: inherit; font-size: 13px; letter-spacing: 0.12em; text-transform: uppercase; color: #c9b88f; }
.gather-well { width: 88px; height: 84px; display: flex; align-items: center; justify-content: center; cursor: pointer; padding: 0;
  background: rgba(0,0,0,0.45); border: 2px solid; border-color: var(--rar-hi, #6d6252) var(--rar-lo, #231e18) var(--rar-lo, #231e18) var(--rar-hi, #6d6252); }
.gather-well:hover, .gather-well:focus-visible { outline: 2px solid #f3cf86; outline-offset: 1px; }
.gather-picture { display: inline-flex; align-items: center; justify-content: center; }
.gather-slot.empty .gather-picture { filter: brightness(0.35) saturate(0.4); }
.gather-tool { font-size: 15px; line-height: 1.2; color: var(--rar, #d8cfae); overflow-wrap: anywhere; }
.gather-note { margin: 0; font-size: 13px; line-height: 1.3; color: #b9ab93; }
.gather-meter { display: block; width: 100%; height: 5px; background: rgba(0,0,0,0.6); border: 1px solid #3a332a; }
.gather-meter i { display: block; height: 100%; background: #7fae5c; }
.gather-lines { list-style: none; margin: 0; padding: 0; font-size: 13px; line-height: 1.35; color: #d8cfae; }
.gather-slot > .act { margin-top: auto; min-height: 32px; }
.gather-row { display: flex; align-items: center; gap: 12px; width: 100%; padding: 8px; font: inherit; text-align: left; cursor: pointer; color: #d8cfae;
  background: rgba(0,0,0,0.28); border: 1px solid rgba(163,152,128,0.28); }
.gather-row:hover, .gather-row:focus-visible, .gather-row[aria-pressed='true'] { outline: none; border-color: var(--rar, #f3cf86); }
.gather-row > .gather-picture { flex: 0 0 44px; }
.gather-row-words { flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.gather-row-words small { font-size: 13px; color: #b9ab93; }
.gather-row-mark { font-size: 12px; letter-spacing: 0.08em; text-transform: uppercase; color: #f3cf86; }
.gather-acts { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; }
@media (pointer: coarse) { .gather-slot > .act, .gather-acts .act { min-height: 44px; } }
`;
