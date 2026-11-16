"""The were-creatures' sprint on all fours, baked from CoinCoin's "Animated Wolf" (OpenGameArt, CC BY 4.0) onto the
forge's were skeleton (weremodel.py), as each frame's joint turns, into `specs/were-clips.json`'s `sprint`.

    python -I tools/sprite-forge/beasts/weresprint.py --fbx <loup.fbx> --clips tools/sprite-forge/beasts/specs/were-clips.json

The wolf's bones point nowhere useful, so its limbs are read from where its joints stand: each forge limb joint takes
the way from the wolf's joint to the next (`LIMBS`), its forelegs onto the arms and its hind legs onto the legs. The
trunk is the wolf's own turn from its rest, laid level from the upright body (`LEVEL`); the neck bends half as far,
so the head looks ahead. A frame's lift is how far the wolf's lowest paw stands off the ground, at the body's size."""
import argparse
import json
import math
import os
import sys

sys.path[:0] = [os.path.dirname(os.path.abspath(__file__))]

import bpy  # noqa: E402
from mathutils import Matrix  # noqa: E402

import wereclips  # noqa: E402

SOURCE = {'title': 'Animated Wolf', 'author': 'CoinCoin', 'licence': 'CC BY 4.0',
          'url': 'https://opengameart.org/content/animated-wolf'}
RUN = 'Armature|run|Baked frames'
FRAMES = 6
LEVEL = Matrix.Rotation(math.radians(90.0), 3, 'X')   # the upright trunk laid along the wolf's: up becomes ahead
NECK = Matrix.Rotation(math.radians(45.0), 3, 'X')
TRUNK = {'pelvis': 'bassin', 'spine': 'spine2', 'chest': 'thorax'}
# each forge limb joint and the wolf's joints its way runs between
LIMBS = {}
for s in 'LR':
    LIMBS.update({f'shoulder_{s}': (f'epaule_{s}', f'coude_{s}'), f'elbow_{s}': (f'coude_{s}', f'poignet_{s}'),
                  f'wrist_{s}': (f'poignet_{s}', f'doigt_{s}'), f'hip_{s}': (f'hanche_{s}', f'genou_{s}'),
                  f'knee_{s}': (f'genou_{s}', f'cheville_{s}'), f'ankle_{s}': (f'cheville_{s}', f'orteil_{s}')})
PAWS = [f'{p}_{s}' for p in ('doigt', 'orteil') for s in 'LR']


def at(arm, name):
    return arm.matrix_world @ arm.pose.bones[name].head


def turn(arm, name):
    """The wolf bone's turn from its rest, in the world (its scale left out)."""
    pb = arm.pose.bones[name]
    pose = (arm.matrix_world @ pb.matrix).to_3x3().normalized()
    rest = (arm.matrix_world @ pb.bone.matrix_local).to_3x3().normalized()
    return pose @ rest.inverted()


def frame_turns(arm, ours):
    world = {j: turn(arm, b) @ LEVEL for j, b in TRUNK.items()}
    world['neck'] = turn(arm, 'cou') @ NECK
    world['head'] = turn(arm, 'tete')
    world['jaw'] = turn(arm, 'machoire')
    for j in wereclips.ORDER:
        if j in LIMBS:
            base = world[wereclips.PARENT[j]]
            a, b = LIMBS[j]
            want = (at(arm, b) - at(arm, a)).normalized()
            world[j] = (base @ ours[j]).rotation_difference(want).to_matrix() @ base
    out = {}
    for j in wereclips.ORDER:
        p = wereclips.PARENT[j]
        local = world[j] if p is None else world[p].inverted() @ world[j]
        out[j] = [round(math.degrees(v), 2) for v in local.to_euler('XYZ')]
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--fbx', required=True)
    ap.add_argument('--clips', required=True)
    args = ap.parse_args()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=args.fbx)
    arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
    ours, table = wereclips.body_ways()
    sc = bpy.context.scene
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.matrix_basis = Matrix.Identity(4)
    bpy.context.view_layer.update()
    ground = min(at(arm, p).z for p in PAWS)
    size = (table['joints']['hip_L'][2] - table['tips']['toe_L'][2]) / (at(arm, 'hanche_L').z - ground)
    act = bpy.data.actions[RUN]
    arm.animation_data.action = act
    a, b = act.frame_range
    frames = []
    for k in range(FRAMES):
        t = a + (b - a) * k / FRAMES
        sc.frame_set(int(math.floor(t)), subframe=t - math.floor(t))
        frames.append({'rot': frame_turns(arm, ours),
                       'lift': round(max(0.0, (min(at(arm, p).z for p in PAWS) - ground) * size), 4)})
    clips = json.load(open(args.clips))
    clips['anims']['sprint'] = frames
    clips['sprint_source'] = SOURCE
    json.dump(clips, open(args.clips, 'w'), indent=1)
    print(f'sprint {len(frames)} frames, lifts {[f["lift"] for f in frames]}, size {size:.3f}')


if __name__ == '__main__':
    main()
