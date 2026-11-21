// The guild head's crest at 152 px: no arms, then the first two arms of marks-heraldry, on black.
import { guildCrestSvg } from '/src/ui/guild/guildWindowLook.js';
import { ARMS } from './marks-heraldry.js';

export async function mount() {
  const imgs = [null, ARMS[0], ARMS[1]].map((h, i) => {
    const img = new Image();
    img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(guildCrestSvg(h, 152))}`;
    img.style.cssText = `position:fixed;left:${120 + i * 260}px;top:224px`;
    document.body.appendChild(img);
    return img;
  });
  await Promise.all(imgs.map((i) => i.decode()));
}
