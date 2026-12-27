// @ts-check
// The outline round a combat number: copies of its letters behind them, set in rings. The browser's own text stroke
// would be one property, but it draws the corners of small letters as long spikes and has no way to round them.

/** How far apart two rings, and two copies on a ring, may be: closer than the thinnest stroke of a letter is wide. */
const RING_GAP = 2;
/** The copies on the first ring, and how many more each ring has than the one inside it. */
const RING_COPIES = 8;

/** What stands in for the copies when there are none: a tag in a number would else take the number's. */
const NO_OUTLINE = '0 0 0 transparent,';

/**
 * The copies, as the first part of a `text-shadow` list: each ends in a comma, for the shadows that follow.
 * @param {number} pixels the thickness before the HUD's scale, 0 for none @param {string} color
 */
export function outlineShadows(pixels, color) {
  if (!pixels) return NO_OUTLINE;
  const rings = Math.ceil(pixels / RING_GAP);
  const shadows = [];
  for (let ring = 1; ring <= rings; ring++) {
    const copies = RING_COPIES * ring;
    for (let copy = 0; copy < copies; copy++) {
      const angle = (2 * Math.PI * copy) / copies;
      const [x, y] = [Math.cos(angle), Math.sin(angle)].map((way) => ((way * pixels * ring) / rings).toFixed(2));
      shadows.push(`calc(${x}px * var(--hud-scale, 1)) calc(${y}px * var(--hud-scale, 1)) 0 ${color},`);
    }
  }
  return shadows.join(' ');
}
