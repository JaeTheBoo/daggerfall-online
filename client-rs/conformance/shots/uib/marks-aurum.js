// The Aurum's pictures at 160 px: the balance's coin, then a pack of 500, 1000, 2000 and 5000, on black.
import { aurumArtNode } from '/src/ui/aurumArt.js';

export async function mount() {
  [0, 500, 1000, 2000, 5000].forEach((n, i) => {
    const svg = aurumArtNode(document, n, 160);
    svg.style.cssText = `position:fixed;left:${20 + i * 186}px;top:220px`;
    document.body.appendChild(svg);
  });
}
