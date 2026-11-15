// The dressing part of the dungeon engine: plans the dungeon's dressing (world/dungeon/dungeonDressing.js) the first
// frame its row is on, and draws it while the row is on - one billboard batch per record, minted as the layout's own
// flats are, with no body and no cover. The plan reads the dungeon's own mesh and its doors' and movers' boxes as the
// build stood them, so it is the same plan whenever it is made. The Delve stands its encounters after the engine is
// built, so the plan drops any dressing inside one of its sites before a batch is minted.
import { isEnhanced } from '../../systems/uiSkin.js';
import { getPref } from '../../systems/uiPrefs.js';
import { armFlatAnim } from '../../render/flatAnimation.js';
import { billboardSize } from '../../world/rmbFlats.js';
import { fireLayoutInputs } from '../../world/dungeon/dungeonFires.js';
import { dressPalette, dressingPlan, colliderDressProbe } from '../../world/dungeon/dungeonDressing.js';

export const DRESS_PREF = 'dungeonDressing';
/** Dressing keeps this far (m) outside an encounter site's own disc. */
const SITE_MARGIN_M = 1;

/** The plan less every dressing inside a site's disc and margin (`sites` the Delve's: x, y, z and r). */
export function clearOfSites(plan, sites) {
  return plan.filter(({ at }) =>
    (sites ?? []).every((site) => Math.hypot(at[0] - site.x, at[2] - site.z) >= site.r + SITE_MARGIN_M || Math.abs(at[1] - site.y) > 3),
  );
}

/** The engine part, or null where nothing can be drawn. */
export function dressingPart(engine) {
  const { api, deps, blocks, hearths, fires } = engine.ctx;
  const renderer = deps?.renderer;
  if (!api?.collider || !deps?.getTexture || !renderer?.createBillboardBatch || !Array.isArray(api.billboardBatches)) return null;
  const probe = colliderDressProbe(api.collider);   // the pieces' boxes read now, as the build stands them
  const on = () => isEnhanced() && getPref(DRESS_PREF) !== false;   // a look, this screen's own
  const batches = [];
  let shown = false,
    dead = false,
    palette = null,
    plan = null,
    minted = null;
  /** The plan, made once, the first time it is wanted. */
  const planned = () => {
    if (plan) return plan;
    palette = dressPalette(blocks, probe.gap);
    const { doors, existing } = fireLayoutInputs(blocks, hearths);
    plan = dressingPlan({ plan: engine.plan, blocks, palette, probe, doors, fires: [...existing, ...(fires ?? [])] });
    return plan;
  };
  const show = (want) => {
    for (const b of batches) {
      const k = api.billboardBatches.indexOf(b);
      if (want && k < 0) api.billboardBatches.push(b);
      if (!want && k >= 0) api.billboardBatches.splice(k, 1);
    }
    shown = want;
  };
  /** One batch for each record the plan stands, once the Delve's sites are known. */
  function mint() {
    const groups = new Map();
    for (const dressing of clearOfSites(planned(), engine.ctx.delveSites?.())) {
      const key = `${dressing.archive}_${dressing.record}`;
      if (!groups.has(key)) groups.set(key, { archive: dressing.archive, record: dressing.record, feet: [] });
      groups.get(key).feet.push(dressing.at);
    }
    return Promise.all(
      [...groups.values()].map(async ({ archive, record, feet }) => {
        const tex = await deps.getTexture(archive);
        if (dead || !tex || record >= tex.recordCount) return;
        deps.uploadRecord?.(archive, record);
        const batch = renderer.createBillboardBatch(archive, record, billboardSize(tex, record), feet.map((foot) => [foot[0], foot[1], foot[2]]));
        armFlatAnim(batch, tex, archive, record, api.flatAnims, deps.uploadRecordFrame);
        batches.push(batch);
        if (shown) api.billboardBatches.push(batch);
      }),
    ).catch(() => {});
  }
  return {
    name: 'dressing',
    frame() {
      if (!on() && !shown) return;
      minted ??= mint();
      if (on() !== shown) show(!shown);
    },
    /** For a test: the plan, and when every batch is minted. */
    state: () => ({ plan, palette, shown, batches, minted }),
    destroy() {
      dead = true;
      show(false);
      for (const b of batches) {
        api.flatAnims?.remove?.(b);
        renderer.destroyBillboardBatch?.(b);
      }
      batches.length = 0;
    },
  };
}
