// @ts-check
// What the gem veins and the Amber Trees are called: "Plentiful Ruby Vein", "Sparse Amber Tree".
import { AMBER_TREE } from '../../net/gemNodes.js';
import { gemMaterial } from '../../net/gemVeins.js';
import { materialLabel } from './profItems.js';
import { t } from '../textManager.js';

/** @typedef {{ what: string, gem: string, quality: { id: string } }} GemNode a gem vein or an Amber Tree as a host stands it */

/** The word for how rich a vein or a tree is, by its quality. @type {Readonly<Record<string, () => string>>} */
const QUALITY_WORDS = Object.freeze({
  sparse: () => t('gather.gem.sparse', 'Sparse'),
  plentiful: () => t('gather.gem.plentiful', 'Plentiful'),
  bountiful: () => t('gather.gem.bountiful', 'Bountiful'),
});

/** A gem node's name. @param {GemNode} node */
export function gemNodeName({ what, gem, quality }) {
  const words = { quality: QUALITY_WORDS[quality.id](), gem: materialLabel(gemMaterial(gem, 'plain')) };
  return what === AMBER_TREE
    ? t('gather.gem.tree', '{quality} {gem} Tree', words)
    : t('gather.gem.vein', '{quality} {gem} Vein', words);
}
/** What E does at one. @param {GemNode} node */
export function gemNodeVerb(node) {
  return node.what === AMBER_TREE
    ? t('gather.gem.fell', 'Fell the {node}', { node: gemNodeName(node) })
    : t('gather.gem.mine', 'Mine the {node}', { node: gemNodeName(node) });
}
