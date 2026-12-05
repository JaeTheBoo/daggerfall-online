// @ts-check
// ═══════════════════════════════════════════════════════════════════
// THE OPEN ZONE'S MARKS ON A MAP (bible/11-Multiplayer/Wild-Zone.md): what the overlay breathes over the zone's places -
// MY REMAINS (net/wild/wildRemains.js), a ring and its name where my things lie, while they lie, pulsing as the gate's
// ring does; THE CROWS over a vault of the deep a body lies in, THE PADLOCK beside a hall or a vault my hour's lock still
// shuts (the held map and the sea's chart, ui/etherChartWindow.js), and the GREATER GIANTS of Cyrodiil's tiers.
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

// THE GREATER GIANTS on the maps (the held map, Cyrodiil's tiers): each giant a pixel SKULL where it walks - an outlined
// bone dome lit from the upper left, shaded down its right side, deep sockets with an ember in each, the nasal hollow and
// a row of teeth - with a soft drop shadow under it and no halo. A giant that stands in my own world now has its embers
// burning bright and breathing; a fallen one is crossed out where it lies. Paper pixels, whole ones (crisp at any zoom):
// one per sprite pixel on the world map, two once the map is close.
const SKULL = [
  '...OOOOO...',
  '.OOWWWBBOO.',
  'OWWWBBBBBSO',
  'OWWBBBBBBSO',
  'OBEEEBEEESO',
  'OBEREBERESO',
  '.OBBBEBBSO.',
  '..OSBBBSO..',
  '..OBOBOBO..',
  '...OOOOO...',
];
const SKULL_INK = { O: '#1b120b', W: '#fbf4e2', B: '#e3d6b6', S: '#a8946c', E: '#120c08' };
const SKULL_DEAD_INK = { O: '#2a2420', W: '#cfc8b8', B: '#aaa293', S: '#7c7466', E: '#1a1612' };
/** The cross over a fallen giant's skull - two crisp diagonals corner to corner, a deep red with a one-pixel
 *  dark rim, thin enough that the skull reads through it. */
function paintSkullCross(ctx, x0, y0, cols, rows, px) {
  const n = Math.max(cols, rows),
    ox = x0 - Math.round(((n - cols) * px) / 2),
    oy = y0 - Math.round(((n - rows) * px) / 2);
  const cells = (pass) => {
    for (let k = 0; k < n; k++) for (const c of [k, n - 1 - k]) pass(ox + c * px, oy + k * px);
  };
  ctx.fillStyle = 'rgba(27,8,5,0.9)';
  cells((x, y) => ctx.fillRect(x - 1, y - 1, px + 2, px + 2));
  ctx.fillStyle = '#c8301f';
  cells((x, y) => ctx.fillRect(x, y, px, px));
}
/** The giants `[{ g, x, y, here?, dead? }]` as skulls on the paper. */
export function paintWildGiants(ctx, view, giants, { paperW = Infinity, paperH = Infinity, t = 0 } = {}) {
  if (!giants?.length || !view) return;
  const px = view.scale >= 4 ? 2 : 1;
  const cols = SKULL[0].length,
    rows = SKULL.length,
    w = cols * px,
    h = rows * px;
  ctx.save();
  for (const gi of giants) {
    const [cx, cy] = paper(view, gi.x, gi.y);
    if (cx < -w * 2 || cy < -h * 2 || cx > paperW + w * 2 || cy > paperH + h * 2) continue;
    const x0 = Math.round(cx - w / 2),
      y0 = Math.round(cy - h / 2);
    // the drop shadow: the skull's own shape, a pixel down and right, faint
    ctx.fillStyle = 'rgba(20,12,6,0.28)';
    for (let r = 0; r < rows; r++)
      for (let c = 0; c < cols; c++)
        if (SKULL[r][c] !== '.') ctx.fillRect(x0 + (c + 1) * px, y0 + (r + 1) * px, px, px);
    const glow = gi.here ? 0.75 + 0.25 * Math.sin(t * 5 + gi.g) : 0;
    const ink = gi.dead ? SKULL_DEAD_INK : SKULL_INK;
    for (let r = 0; r < rows; r++) {
      const row = SKULL[r];
      for (let c = 0; c < row.length; c++) {
        const k = row[c];
        if (k === '.') continue;
        ctx.fillStyle =
          k === 'R'
            ? gi.dead
              ? '#1a1612'
              : gi.here
                ? `rgba(255,${Math.round(90 + 90 * glow)},40,1)`
                : '#b0281a'
            : ink[k];
        ctx.fillRect(x0 + c * px, y0 + r * px, px, px);
      }
    }
    if (gi.dead) paintSkullCross(ctx, x0, y0, cols, rows, px); // fallen: crossed out where it lies
  }
  ctx.restore();
}
