// The heraldry pictures on one 960x600 2D canvas: shields (drawShield), banners (drawBanner), flags (drawFlag), the
// armlet's crest (paintCrest), the swatches (heraldrySwatchSrc) and the shop's wares (guildWareSvg) as pictures.
// Twin: client-rs/crates/dfo-ui-cards/examples/heraldry.rs (same places, same arms).
import { drawShield, drawBanner } from '/src/ui/heraldryArt.js';
import { drawFlag } from '/src/ui/flagArt.js';
import { paintCrest, CREST_PX } from '/src/ui/guild/guildCrestArt.js';
import { heraldrySwatchSrc } from '/src/ui/heraldrySwatch.js';
import { guildWareSvg } from '/src/ui/guild/guildWareArt.js';

const WOLF = { field: 'azure', border: 'gold', device: 'wolf' };
const OWL = { field: 'crimson', border: 'gold', device: 'owl', division: 'quarterly', field2: 'argent', charge: 'sable' };
const EAGLE = { field: 'vert', border: 'argent', device: 'eagle', division: 'chevron', field2: 'sable' };
const TAIL = { shape: 'swallowtail', field: 'teal', division: 'bend', field2: 'gold', border: 'argent', device: 'anchor', charge: 'sable' };
const PENNANT = { shape: 'pennant', field: 'crimson', border: 'gold', device: 'tower' };
const WARES = ['insigniaarmlet', 'guildcrest', 'guildsails', 'banker', 'standard', 'crestplaque', 'throne', 'wartable', 'weaponrack', 'brazier'];

const picture = (src) =>
  new Promise((ok, fail) => {
    const img = new Image();
    img.onload = () => ok(img);
    img.onerror = fail;
    img.src = src;
  });
const svgSrc = (svg) => `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;

/** Draws `paint(ctx)` on its own `w` by `h` canvas and sets it at (x, y), as the game's textures are drawn. */
function onCanvas(ctx, x, y, w, h, paint) {
  const c = document.createElement('canvas');
  c.width = w;
  c.height = h;
  paint(c.getContext('2d'));
  ctx.drawImage(c, x, y);
}

export async function mount() {
  const canvas = document.createElement('canvas');
  canvas.style.cssText = 'position:fixed;left:0;top:0;width:960px;height:600px';
  canvas.width = 960;
  canvas.height = 600;
  document.body.appendChild(canvas);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#202020';
  ctx.fillRect(0, 0, 960, 600);
  drawShield(ctx, WOLF, 20, 20, 100);
  drawShield(ctx, OWL, 140, 20, 100);
  drawShield(ctx, EAGLE, 20, 380, 200);
  onCanvas(ctx, 320, 20, 60, 180, (c) => drawBanner(c, WOLF, 60));
  onCanvas(ctx, 400, 20, 60, 180, (c) => drawBanner(c, null, 60));
  onCanvas(ctx, 480, 20, 150, 100, (c) => drawFlag(c, TAIL, 150));
  onCanvas(ctx, 650, 20, 150, 100, (c) => drawFlag(c, PENNANT, 150));
  onCanvas(ctx, 240, 380, 300, 200, (c) => drawFlag(c, TAIL, 300));
  onCanvas(ctx, 20, 220, CREST_PX, CREST_PX, (c) => paintCrest(c, { heraldry: WOLF }));
  onCanvas(ctx, 160, 220, CREST_PX, CREST_PX, (c) => paintCrest(c, null));
  ctx.drawImage(await picture(heraldrySwatchSrc(WOLF)), 260, 20);
  ctx.drawImage(await picture(heraldrySwatchSrc(OWL)), 280, 20);
  for (const [i, k] of WARES.entries()) {
    ctx.drawImage(await picture(svgSrc(guildWareSvg(k, OWL, 56))), 300 + i * 64, 220);
    ctx.drawImage(await picture(svgSrc(guildWareSvg(k, null, 56))), 300 + i * 64, 300);
  }
}
