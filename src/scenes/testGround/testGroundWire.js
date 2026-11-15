// @ts-check
// The location host's one line for the test ground: it hands its own handles over as they are, and this module makes
// the ground's doors of them (testGroundHost.js mountTestGround), so the host gains the wiring and not the feature.
import { mountTestGround } from './testGroundHost.js';
import { playerEntity } from '../../characters/playerEntity.js';
import { GROUND_OFFSET } from '../../world/rmbLayout.js';
import { RMB_SIDE } from '../../world/locationLayout.js';

/**
 * The test ground for `params` in the location host (scenes/exterior.js bootExterior), or a ground that does nothing.
 * Each handle is the host's own: the renderer, the collider, the data pipeline (its texture doors), the player's motor,
 * the location's layout, the camera and its look filter, the weapon rig, the mount rig and the foes.
 * @param {URLSearchParams} params @param {any} renderer @param {any} collider @param {any} pipeline @param {any} player
 * @param {any} loc @param {any} cam @param {any} lookFilter @param {any} weaponRig @param {any} mountRig @param {any} foes
 */
export function wireTestGround(params, renderer, collider, pipeline, player, loc, cam, lookFilter, weaponRig, mountRig, foes) {
  return mountTestGround(params, {
    renderer,
    collider,
    getTexture: pipeline.getTexture,
    uploadRecord: pipeline.uploadRecord,
    uploadRecordFrame: pipeline.uploadRecordFrame,
    player,
    entity: playerEntity,
    ground: GROUND_OFFSET * 0.025,
    extent: { min: [0, 0, 0], max: [loc.width * RMB_SIDE, 0, loc.height * RMB_SIDE] },
    look: (yaw) => {
      cam.yaw = yaw;
      cam.pitch = 0;
      lookFilter.settle();
    },
    rig: () => weaponRig,
    setMount: (mode) => mountRig.setMode(mode),
    spawnFoe: (type, feet, opts) => foes.spawnFoe(type, feet, opts),
  });
}
