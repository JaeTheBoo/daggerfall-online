// The Screenshots pane (ui/shotsPane.js) in a 720px column (the menu pane body's width), drawn alone over a memory gallery of three pictures painted here: two on the
// loading screens' turn, the oldest taken out. The same tiles are built in dfo-ui-panes' `panes` example.
import { drawShotsPane } from '/src/ui/shotsPane.js';
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';
import { setGalleryBackend, memoryGalleryBackend } from '/src/systems/shotGallery.js';

/** A 320x180 picture: a sky over a ground, each shot its own colours. */
export const PICTURES = [
  { place: 'Daggerfall', at: Date.UTC(2026, 9, 14, 12), sky: '#3a6ea5', ground: '#4f7a3a', loading: true },
  { place: 'Wayrest', at: Date.UTC(2026, 9, 12, 12), sky: '#c77d3a', ground: '#6b5a3a', loading: true },
  { place: '', at: Date.UTC(2026, 9, 3, 12), sky: '#202840', ground: '#30303a', loading: false },
];

async function picture(p) {
  const c = document.createElement('canvas');
  c.width = 320;
  c.height = 180;
  const g = c.getContext('2d');
  g.fillStyle = p.sky;
  g.fillRect(0, 0, 320, 120);
  g.fillStyle = p.ground;
  g.fillRect(0, 120, 320, 60);
  return new Promise((res) => c.toBlob(res, 'image/png'));
}

export async function mount() {
  injectEnhancedStyle(document); // the Plus kit the game lays at boot
  const b = memoryGalleryBackend();
  for (const p of PICTURES) {
    const blob = await picture(p);
    await b.put({ at: p.at, place: p.place, w: 320, h: 180, loading: p.loading, blob, thumb: blob });
  }
  setGalleryBackend(b);
  const host = document.createElement('div');
  host.style.cssText = 'position:absolute;left:30px;top:24px;width:720px';
  document.body.append(host);
  drawShotsPane(host);
  await new Promise((r) => setTimeout(r, 300));
  await document.fonts?.ready;
}
