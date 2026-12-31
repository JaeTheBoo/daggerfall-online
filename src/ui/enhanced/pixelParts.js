// @ts-check
// The small parts that the enhanced windows are drawn with, in one home: a bar, and a heading between two gems. Their
// look is the kit's own sheet (ui/enhanced/enhancedStyle.js).
import { element } from '../domElement.js';

/** A bar filled to `now` of `max`. @param {number} now @param {number} max @param {string} [tone] a class of its fill */
export function pxMeter(now, max, tone = '') {
  const bar = element('div', 'px-meter');
  const fill = element('div', `px-fill${tone ? ` ${tone}` : ''}`);
  fill.style.width = `${max > 0 ? Math.max(0, Math.min(100, (now / max) * 100)) : 0}%`;
  bar.append(fill);
  return bar;
}

/** A heading between two gems. @param {string} words */
export function pxDivider(words) {
  const heading = element('div', 'px-divider');
  heading.append(element('span', 'px-gem'), element('span', 'px-divword', words), element('span', 'px-gem'));
  return heading;
}
