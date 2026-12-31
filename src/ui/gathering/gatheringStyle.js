// @ts-check
// The enhanced pack's row of tool slots (ui/gathering/gatheringShelf.js) and the list of tools for one of them
// (ui/gathering/gatheringWindow.js), which wears the finished-pieces window's frame, so the kit and its themes paint it.
// Part of the Plus sheet, after the accessory shelf's own rules.

/** The row is the accessory shelf's, one socket a group at the accessories' own size. On a wide screen the column has one
 *  height: the figure keeps its five rows whole, and the lines of sets and trade-offs scroll in what is left. */
export const GATHERING_CSS = `/* THE TOOL SLOTS */
.pack-shell .toolshelf { margin-top: 0; }
.pack-shell .toolshelf .wornsock { max-height: 40px; }
.pack-shell .toolshelf .shelfpair { max-width: 84px; }
.pack-shell .toolshelf .wornempty { cursor: pointer; }
.pack-shell .toolshelf .wornempty:hover, .pack-shell .toolshelf .wornempty:focus-visible { border-color: #c9b88f; outline: none; }
.pack-shell .toolshelf .wornempty .gather-picture { filter: brightness(0.4) saturate(0.4); }
.pack-shell .toolshelf .wornempty img { max-width: 100%; max-height: 100%; }
@media (min-width: 1000px) {
  .pack-shell .charcol .wornmap.plus5 { grid-template-rows: repeat(5, minmax(44px, 1fr)); }
  .pack-shell .charcol .equipped { min-height: 270px; }
  .pack-shell .charcol > .setstrip { flex: 0 1 auto; min-height: 54px; }
}
@media (max-width: 640px) { .pack-shell .toolshelf .shelfgrp { flex: 1 1 0; } .pack-shell .toolshelf .shelfpair { max-width: 54px; } }
.gather-picture { display: inline-flex; align-items: center; justify-content: center; }
/* THE LIST OF A SLOT'S TOOLS */
.made-box.gathering > .card { width: min(560px, calc(100vw - 32px)); }
.gather-body { display: flex; flex-direction: column; gap: 10px; }
.gather-said { margin: 0; text-align: center; font-size: 14px; color: #f3cf86; }
.gather-slot-name { margin: 0; font: inherit; font-size: 13px; letter-spacing: 0.12em; text-transform: uppercase; color: #c9b88f; }
.gather-tool { font-size: 15px; line-height: 1.2; color: var(--rar, #d8cfae); overflow-wrap: anywhere; }
.gather-note { margin: 0; font-size: 13px; line-height: 1.3; color: #b9ab93; }
.gather-row { display: flex; align-items: center; gap: 12px; width: 100%; padding: 8px; font: inherit; text-align: left; cursor: pointer; color: #d8cfae;
  background: rgba(0,0,0,0.28); border: 1px solid rgba(163,152,128,0.28); }
.gather-row:hover, .gather-row:focus-visible { outline: none; border-color: var(--rar, #f3cf86); }
.gather-row > .gather-picture { flex: 0 0 44px; }
.gather-row-words { flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.gather-row-words small { font-size: 13px; color: #b9ab93; }
`;
