// Four arms as shields (160 px) along the top and as banners (60 px wide) below, on a black 2D canvas: plain,
// pale, chevron with its own charge colour, saltire.
import { drawShield, drawBanner } from '/src/ui/heraldryArt.js';

export const ARMS = [
  { field: 'azure', border: 'gold', device: 'wolf' },
  { field: 'crimson', border: 'argent', device: 'lion', division: 'pale', field2: 'gold' },
  { field: 'gold', border: 'crimson', device: 'stag', division: 'chevron', field2: 'azure', charge: 'argent' },
  { field: 'argent', border: 'azure', device: 'boar', division: 'saltire', field2: 'crimson' },
];

export async function mount() {
  const c = document.createElement('canvas');
  c.width = 960;
  c.height = 600;
  c.style.cssText = 'position:fixed;left:0;top:0;width:960px;height:600px';
  document.body.appendChild(c);
  const g = c.getContext('2d');
  g.fillStyle = '#000';
  g.fillRect(0, 0, 960, 600);
  ARMS.forEach((h, i) => {
    drawShield(g, h, 40 + i * 220, 40, 160);
    const b = document.createElement('canvas');
    b.width = 60;
    b.height = 180;
    drawBanner(b.getContext('2d'), h, 60);
    g.drawImage(b, 90 + i * 220, 300);
  });
}
