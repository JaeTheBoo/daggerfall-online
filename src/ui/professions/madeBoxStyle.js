// @ts-check
// The finished-pieces window's layout (ui/professions/madeBox.js). It wears the Info box's frame and each card the hover
// card's face, so the kit and its themes paint both. Appended to the Plus sheet (ui/enhanced/enhancedPlusStyle.js).

/** Three cards across and then down. The title, the notes and the buttons stay in view while the cards scroll. */
export const MADE_BOX_CSS = `/* THE FINISHED-PIECES WINDOW */
.made-box { background: rgba(0,0,0,0.75); }   /* darker than the Info box's: it covers a page full of words, and the kit's panels let light through */
.made-box > .card { width: min(400px, calc(100vw - 32px)); max-height: calc(100vh - 32px); max-height: calc(100dvh - 32px); box-sizing: border-box; }
.made-box.two > .card { width: min(700px, calc(100vw - 32px)); }
.made-box.three > .card { width: min(1020px, calc(100vw - 32px)); }
.made-title { margin: 0; font: inherit; font-size: 20px; letter-spacing: 0.04em; text-align: center; color: #efe8d6; text-shadow: 1px 1px 0 #050608, 2px 2px 0 rgba(0,0,0,0.45); }
.made-scroll { flex: 0 1 auto; min-height: 0; overflow-y: auto; overscroll-behavior: contain; outline: none; }
.made-cards { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; grid-template-columns: minmax(0, 1fr); }
.made-cards > .made-card { position: static; z-index: auto; width: auto; max-height: none; overflow: visible; pointer-events: auto; animation: made-rise 180ms backwards; }
.made-cards > .made-card > .card { height: 100%; box-sizing: border-box; }
.made-note { margin: 0; font-size: 14px; line-height: 1.35; text-align: center; color: #d8cfae; }
.made-box > .card > .acts { justify-content: center; flex: none; }
.made-box > .card > .acts .act { min-width: 120px; text-align: center; }
@media (min-width: 700px) {
  .made-box.two .made-cards { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  .made-box.three .made-cards { grid-template-columns: repeat(3, minmax(0, 1fr)); }
}
@media (max-height: 480px) { .made-box > .card { padding: 10px 14px; gap: 6px; } .made-title { font-size: 17px; } }
@keyframes made-rise { from { opacity: 0; transform: translateY(8px); } }
@media (prefers-reduced-motion: reduce) { .made-cards > .made-card { animation: none; } }
`;
