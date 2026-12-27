// The status widget's parts as the HUD draws them (ui/enhanced/enhancedHud.js drawStatus), read off its node in a fake
// document: the Buffs box and the tiles beside it are its first list, the debuffs and needs its second.

/**
 * @param {any} stat the widget's node, `.hud-stat`
 * @returns {{ box: any, helps: any, harms: any, beside: any[], harmCells: any[], cells: any[] }} `box` the Buffs box's
 *   node or null, `helps` and `harms` the two lists' nodes, `beside` and `harmCells` their tiles, `cells` both together
 */
export function statusCells(stat) {
  const [helps, harms] = stat.children;
  const beside = helps.children.at(-1).children;
  return {
    box: helps.children.length > 1 ? helps.children[0] : null,
    helps,
    harms,
    beside,
    harmCells: harms.children,
    cells: [...beside, ...harms.children],
  };
}
