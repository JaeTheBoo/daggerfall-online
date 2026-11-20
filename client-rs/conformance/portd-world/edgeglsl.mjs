// src/render/groundEdgeGlsl.js and src/render/waterBedGlsl.js against dfo_terrain::edge_wgsl: the law's tables and dials
// the GLSL is built from (the WGSL must carry the same), and the GLSL itself.
import { write } from './_util.mjs';

const GE = await import('../../../src/world/terrain/groundEdge.js');
const { CLIP_SENTINEL } = await import('../../../src/world/terrain/terrainSurface.js');
const { PUDDLE_RECORDS } = await import('../../../src/world/puddleMask.js');
const B = await import('../../../src/render/waterBedGlsl.js');
const G = await import('../../../src/render/groundEdgeGlsl.js');
write('edgeglsl', {
  kinds: [...GE.packGroundKinds()],
  soft: GE.GROUND_EDGE.soft,
  wander: GE.GROUND_EDGE.wander.map((o) => [o.cells, o.amp]),
  salt: GE.GROUND_EDGE.salt,
  coastLine: GE.COAST_CUT.line,
  coastWander: GE.COAST_CUT_WANDER,
  clip: CLIP_SENTINEL,
  puddles: [...PUDDLE_RECORDS],
  silt: [...B.BED_SILT],
  bedRecord: B.BED_RECORD,
  wetMud: [B.WET_MUD, B.WET_MUD_SHARE],
  groundGlsl: G.groundEdgeGlsl('elDecode'),
  bedGlsl: B.WATER_BED_GLSL,
  bedMix: B.waterBedMix(),
});
