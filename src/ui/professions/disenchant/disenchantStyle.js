// @ts-check
// The layout of the Enchanting Station's list (ui/professions/disenchant/disenchantBench.js). Its cards are the pack
// picker's tiles, grown to hold a piece's stats. Appended to the Plus sheet (ui/enhanced/enhancedPlusStyle.js).
import { FRAME_TONES as T } from '../../enhanced/enhancedFrame.js';

/** The cards scroll in a box of their own, so the button under them and the Reforge stay a short way down the page. */
export const DISENCHANT_CSS = `/* THE ENCHANTING STATION'S LIST */
.dis-bench { gap: 8px; margin: 8px 0; }
.dis-bench .dis-grid { grid-template-columns: repeat(auto-fill, minmax(min(100%, 270px), 1fr)); gap: 6px; max-height: clamp(200px, 38vh, 420px); padding: 2px; overscroll-behavior: contain; }
.dis-card { align-items: flex-start; gap: 10px; padding: 8px 10px 8px 8px; line-height: 1.3; }
.dis-card.on { padding-right: 22px; }
.dis-card .packpick-words { flex: 1 1 auto; gap: 3px; }
.dis-card .packpick-name { font-size: 14px; }
.dis-stats { font-size: 12px; color: #d9cfbd; }
.dis-magic { font-size: 12px; color: #a9c8ea; }
.dis-gives { font-size: 12px; color: #f3cf86; }
.dis-grid.busy .dis-card { cursor: default; }
.dis-card.gone { opacity: 0.3; }
.dis-choose { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; }
.dis-choose .act { min-height: 32px; padding: 4px 12px; font-size: 12px; }
.dis-spares { flex: 1 1 260px; font-size: 12px; line-height: 1.3; color: #b9ab93; }
/* what is chosen and the button stand at the foot of the window however far the page is scrolled */
.dis-foot { position: sticky; bottom: -12px; z-index: 1; display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 8px 16px; padding: 8px 0 12px; background: #0a0c11; border-top: 2px solid ${T.stoneDim}; }
.dis-said { display: grid; gap: 2px; }
.px-qdetail.prof-detail .dis-said .px-note { margin: 0; font-size: 13px; line-height: 1.3; text-align: start; }
.px-qdetail.prof-detail .dis-said .dis-total { font-size: 15px; color: #efe0b8; }
.px-qdetail.prof-detail .dis-said .prof-short { color: #f0907c; }
.dis-progress { width: 100%; height: 8px; accent-color: ${T.brass}; }
.dis-acts .act[hidden] { display: none; }
@media (pointer: coarse) { .dis-choose .act, .dis-acts .act { min-height: 44px; } }
@media (max-width: 640px) {
  .dis-bench .dis-grid { grid-template-columns: minmax(0, 1fr); max-height: 52vh; }
  .dis-foot { grid-template-columns: minmax(0, 1fr); }
  .dis-acts .act { width: 100%; }
}
@media (max-height: 560px) { .dis-foot { position: static; } }
`;
