// @ts-check
// ═══════════════════════════════════════════════════════════════════
// THE OPEN ZONE'S MARKS ON A MAP (bible/11-Multiplayer/Wild-Zone.md): what the overlay breathes over the zone's places -
// MY REMAINS (net/wild/wildRemains.js), a ring and its name where my things lie, while they lie, pulsing as the gate's
// ring does; THE CROWS over a vault of the deep a body lies in, and THE PADLOCK beside one my hour's lock still shuts
// (the held map and the sea's chart, ui/etherChartWindow.js).
//
// Pure canvas 2D over the view's own transform (ui/ink/inkMap.js toPaper); no game import.
// ═══════════════════════════════════════════════════════════════════

/** The line's inks: a dark halo, the warning's red, and its bright edge. */
export const WILD_LINE = Object.freeze({ halo: 'rgba(28,6,4,0.55)', red: '#b3261a', bright: 'rgba(235,72,52,0.95)' });
const paper = (view, x, y) => [(x - view.ox) * view.scale, (y - view.oy) * view.scale];

/** MY REMAINS on the overlay: a pulsing ring and its words at map point (x, y), and the minutes they have left. */
export function paintWildRemains(ctx, view, marks, { pulse = 0, label = 'Your remains' } = {}) {
  if (!marks?.length || !view) return;
  ctx.save();
  ctx.font = "600 11px 'Cormorant', Georgia, serif";
  ctx.textAlign = 'center';
  ctx.textBaseline = 'top';
  for (const m of marks) {
    const [x, y] = paper(view, m.x, m.y);
    const r = 7 + 2.5 * (0.5 + 0.5 * Math.sin(pulse * Math.PI * 2));
    ctx.lineWidth = 3;
    ctx.strokeStyle = WILD_LINE.halo;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.stroke();
    ctx.lineWidth = 1.6;
    ctx.strokeStyle = WILD_LINE.bright;
    ctx.beginPath();
    ctx.arc(x, y, r, 0, Math.PI * 2);
    ctx.stroke();
    // a small cross at its heart - where the body lay
    ctx.lineWidth = 2;
    ctx.strokeStyle = WILD_LINE.red;
    ctx.beginPath();
    ctx.moveTo(x - 3, y - 3);
    ctx.lineTo(x + 3, y + 3);
    ctx.moveTo(x + 3, y - 3);
    ctx.lineTo(x - 3, y + 3);
    ctx.stroke();
    const text = m.minutes != null ? `${label} (${m.minutes} min)` : label;
    ctx.lineWidth = 3;
    ctx.strokeStyle = 'rgba(244,234,210,0.85)';
    ctx.strokeText(text, x, y + r + 3);
    ctx.fillStyle = '#6b1d10';
    ctx.fillText(text, x, y + r + 3);
  }
  ctx.restore();
}

// THE CROWS (the owner: "use the first ones we had thats enough"): three small black birds circling a hall a body lies
// in, each three dark pixels - a body and two wings that beat up and down - on its own place round the circle.
/** A hall's flock: `halls` `[{ x, y, key }]` (the ones a body lies in), circling over each hall's mark. */
export function paintWildCrows(ctx, view, halls, { t = 0, paperW = Infinity, paperH = Infinity } = {}) {
  if (!halls?.length || !view) return;
  const px = Math.max(1, Math.min(3, Math.round(view.scale * 0.32)));
  const rr = 13 * px * 0.9 + 6;
  ctx.save();
  ctx.fillStyle = '#0c0c10';
  for (const h of halls) {
    const [cx, cy] = paper(view, h.x + 0.5, h.y + 0.5);
    if (cx < -rr * 2 || cy < -rr * 2 || cx > paperW + rr * 2 || cy > paperH + rr * 2) continue;
    for (let i = 0; i < 3; i++) {
      const a = t * 1.3 + i * 2.1;
      const bx = Math.round(cx + Math.cos(a) * rr),
        by = Math.round(cy + Math.sin(a) * rr * 0.6 - 4);
      const flap = Math.floor(t * 6 + i) % 2 === 0;
      ctx.fillRect(bx, by, 2 * px, px); // the body
      ctx.fillRect(bx - 2 * px, by + (flap ? -px : px), 2 * px, px); // the wings, up then down
      ctx.fillRect(bx + 2 * px, by + (flap ? -px : px), 2 * px, px);
    }
  }
  ctx.restore();
}

// HALL-LOCK MARK (2026-10-08, the owner: "It should also show locked dungeons for you with a tiny lock symbol next to it"):
// a tiny padlock at the upper right of each hall whose hour's lock holds for ME - its shackle an arch, its body a dark
// block with a light keyhole, a parchment halo round both so it reads over any ink. Paper pixels, the glyphs' own size.
export function paintWildLocks(ctx, view, halls, { paperW = Infinity, paperH = Infinity } = {}) {
  if (!halls?.length || !view) return;
  ctx.save();
  for (const h of halls) {
    const [cx, cy] = paper(view, h.x + 0.5, h.y + 0.5);
    const x = Math.round(cx + 6),
      y = Math.round(cy - 7); // the body's top-left; the glyph's reach is 5
    if (x < -12 || y < -12 || x > paperW + 12 || y > paperH + 12) continue;
    // the halo
    ctx.fillStyle = 'rgba(238,222,190,0.92)';
    ctx.fillRect(x - 1, y - 4, 8, 10);
    // the shackle
    ctx.strokeStyle = '#2a1a10';
    ctx.lineWidth = 1.2;
    ctx.beginPath();
    ctx.moveTo(x + 1.2, y + 0.5);
    ctx.lineTo(x + 1.2, y - 1);
    ctx.arc(x + 3, y - 1, 1.8, Math.PI, 0);
    ctx.lineTo(x + 4.8, y + 0.5);
    ctx.stroke();
    // the body and its keyhole
    ctx.fillStyle = '#7a1f14';
    ctx.fillRect(x, y, 6, 5);
    ctx.fillStyle = '#2a1a10';
    ctx.fillRect(x, y + 4, 6, 1);
    ctx.fillStyle = '#f1dfb8';
    ctx.fillRect(x + 2.5, y + 1.3, 1, 2);
  }
  ctx.restore();
}
