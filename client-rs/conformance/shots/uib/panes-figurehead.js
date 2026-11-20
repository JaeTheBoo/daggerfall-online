// The figurehead panel's picture (ui/figureheadPanel.js carvingSvg): the dragon and the crowned maiden as built (gilt),
// 240px wide, side by side on black. The panel's buttons are the Fleet page kit's rows in Rust, not shot here.
import { carvingSvg } from '/src/ui/figureheadPanel.js';

export async function mount() {
  document.body.style.background = '#000';
  document.body.style.margin = '0';
  for (const [n, left] of [[1, 40], [6, 400]]) {
    const d = document.createElement('div');
    d.style.cssText = `position:absolute;left:${left}px;top:40px;line-height:0`;
    d.innerHTML = carvingSvg(n, 0, { width: 240 });
    document.body.append(d);
  }
}
