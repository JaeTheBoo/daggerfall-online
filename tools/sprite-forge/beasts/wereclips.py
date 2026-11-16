"""The were-creatures' moves baked from imitate's "Werewolf Stylized Animated" (Sketchfab 16cefdf83e5e457eb6e53f1fbd97edb5,
CC BY 4.0) onto the forge's were skeleton (weremodel.py), as each frame's joint turns.

    python -I tools/sprite-forge/beasts/wereclips.py --glb <werewolf.glb> --out tools/sprite-forge/beasts/specs/were-clips.json

Each forge joint follows one bone of the source (`BONES`). The trunk, the head, the jaw and the legs take the bone's
turn from its rest, so the body keeps its own stance; an arm takes the bone's way itself, since the source rests in a T
and the body with its arms hanging (`ABSOLUTE`). The lope's four frames are its Run at even quarters; the swipe's
three are its Attack's first blow: the arm raised, at its height, and raked down (`SWIPE`). A frame's lift is how far
its lowest toe stands off the ground, at the body's size. The lope's trunk sways half as far as the run's (`SWAY`)."""
import argparse
import json
import math
import os

import bpy
import numpy as np
from mathutils import Matrix, Vector

SOURCE = {'title': 'Werewolf Stylized Animated', 'author': 'imitate', 'licence': 'CC BY 4.0',
          'url': 'https://sketchfab.com/3d-models/werewolf-stylized-animated-16cefdf83e5e457eb6e53f1fbd97edb5'}
MODEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'models', 'werewolf.json')
# each forge joint, the source bone it follows and the source bone whose tail ends its way (the bone's own if None)
BONES = {'pelvis': ('Pelvis', None), 'spine': ('Spine1', None), 'chest': ('Spine2', None), 'head': ('Head', None),
         'jaw': ('Jaw', None)}
for s, x in (('L', 'L'), ('R', 'R')):
    BONES.update({f'hip_{s}': (f'Leg1.{x}', None), f'knee_{s}': (f'Leg2.{x}', None), f'ankle_{s}': (f'Leg3.{x}', f'Foot.{x}'),
                  f'shoulder_{s}': (f'Arm2.{x}', None), f'elbow_{s}': (f'Arm1.{x}', 'Foraerm.' + x),
                  f'wrist_{s}': (f'Palm.{x}', None)})
ABSOLUTE = {f'{j}_{s}' for j in ('shoulder', 'elbow', 'wrist') for s in 'LR'}
ORDER = ('pelvis', 'spine', 'chest', 'neck', 'head', 'jaw', 'hip_L', 'knee_L', 'ankle_L', 'hip_R', 'knee_R', 'ankle_R',
         'shoulder_L', 'elbow_L', 'wrist_L', 'shoulder_R', 'elbow_R', 'wrist_R')
PARENT = {'pelvis': None, 'spine': 'pelvis', 'chest': 'spine', 'neck': 'chest', 'head': 'neck', 'jaw': 'head',
          **{f'hip_{s}': 'pelvis' for s in 'LR'}, **{f'knee_{s}': f'hip_{s}' for s in 'LR'},
          **{f'ankle_{s}': f'knee_{s}' for s in 'LR'}, **{f'shoulder_{s}': 'chest' for s in 'LR'},
          **{f'elbow_{s}': f'shoulder_{s}' for s in 'LR'}, **{f'wrist_{s}': f'elbow_{s}' for s in 'LR'}}
SWIPE = 'L'   # the arm Daggerfall's were-creatures raise and rake with: their left
# the run pitches and rolls its trunk hard for a body as squat as its own: the lope keeps the run's mean lean and
# this share of its sway about it, as Daggerfall's leans steadily through its stride
TRUNK = ('pelvis', 'spine', 'chest', 'neck', 'head')
SWAY = 0.5


def steadied(frames):
    """`frames` with each trunk joint's turns pulled toward their mean over the frames (`SWAY`)."""
    for j in TRUNK:
        mean = np.mean([f['rot'][j] for f in frames], axis=0)
        for f in frames:
            f['rot'][j] = [round(float(m + SWAY * (v - m)), 2) for v, m in zip(f['rot'][j], mean)]
    return frames


def bone(arm, short):
    """The source's bone of a short name (its importer adds `_<n>` to every name)."""
    return next(b for b in arm.pose.bones if b.name.rsplit('_', 1)[0] == short)


def body_ways():
    """Each forge joint's rest way, to its child joint or its tip (weremodel.py's model table)."""
    t = json.load(open(MODEL))
    J, tips = {k: Vector(v) for k, v in t['joints'].items()}, {k: Vector(v) for k, v in t['tips'].items()}
    out = {}
    for s in 'LR':
        out.update({f'hip_{s}': J[f'knee_{s}'] - J[f'hip_{s}'], f'knee_{s}': J[f'ankle_{s}'] - J[f'knee_{s}'],
                    f'ankle_{s}': tips[f'toe_{s}'] - J[f'ankle_{s}'], f'shoulder_{s}': J[f'elbow_{s}'] - J[f'shoulder_{s}'],
                    f'elbow_{s}': J[f'wrist_{s}'] - J[f'elbow_{s}'], f'wrist_{s}': tips[f'finger_{s}'] - J[f'wrist_{s}']})
    return {k: v.normalized() for k, v in out.items()}, t


def way(arm, j, rest=False):
    """The way of joint `j`'s source bone (to its end bone's tail), at rest or posed, in the world."""
    b, end = BONES[j]
    pb, pe = bone(arm, b), bone(arm, end or b)
    if rest:
        return ((arm.matrix_world @ pe.bone.tail_local) - (arm.matrix_world @ pb.bone.head_local)).normalized()
    return ((arm.matrix_world @ pe.tail) - (arm.matrix_world @ pb.head)).normalized()


def turn(arm, j):
    """Joint `j`'s source bone's turn from its rest, in the world."""
    pb = bone(arm, BONES[j][0])
    pose = (arm.matrix_world @ pb.matrix).to_3x3()
    rest = (arm.matrix_world @ pb.bone.matrix_local).to_3x3()
    return pose @ rest.inverted()


def frame_turns(arm, ours):
    """The forge's local turns (degrees, XYZ about each joint's rest axes) for the source's current frame."""
    world = {}
    for j in ORDER:
        if j == 'neck':
            world[j] = world['chest']
        elif j in ABSOLUTE:   # the rest's way onto the source's posed way, from the parent's turn
            base = world[PARENT[j]]
            have = base @ ours[j]
            world[j] = have.rotation_difference(way(arm, j)).to_matrix() @ base
        else:
            world[j] = turn(arm, j)
    out = {}
    for j in ORDER:
        p = PARENT[j]
        local = world[j] if p is None else world[p].inverted() @ world[j]
        out[j] = [round(math.degrees(a), 2) for a in local.to_euler('XYZ')]
    return out


def lowest_toe(arm):
    return min((arm.matrix_world @ bone(arm, f'Foot.{s}').tail).z for s in 'LR')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--glb', required=True)
    ap.add_argument('--out', required=True)
    args = ap.parse_args()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=args.glb)
    arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
    ours, table = body_ways()
    sc = bpy.context.scene
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.matrix_basis = Matrix.Identity(4)
    sc.frame_set(0)
    ground = lowest_toe(arm)
    size = table['joints']['pelvis'][2] / ((arm.matrix_world @ bone(arm, 'Pelvis').bone.head_local).z - ground)

    def sample(name, t):
        arm.animation_data.action = bpy.data.actions[name]
        sc.frame_set(int(math.floor(t)), subframe=t - math.floor(t))
        return {'rot': frame_turns(arm, ours), 'lift': round(max(0.0, (lowest_toe(arm) - ground) * size), 4)}
    run = bpy.data.actions['Run']
    a, b = run.frame_range
    walk = steadied([sample('Run', a + (b - a) * k / 4) for k in range(4)])
    act = bpy.data.actions['Attack']
    a, b = act.frame_range
    arm.animation_data.action = act
    heights = []
    for f in range(int(a), int(b) + 1):
        sc.frame_set(f)
        heights.append(((arm.matrix_world @ bone(arm, f'Palm.{SWIPE}').tail).z, f))
    first = [h for h in heights if h[1] <= a + (b - a) / 2]   # the first blow, in the clip's first half
    top = max(first)[1]
    low = min((h for h in heights if h[1] > top), default=heights[-1])[1]
    swipe = [sample('Attack', t) for t in (a + (top - a) * 0.5, top, low)]
    json.dump({'source': SOURCE, 'anims': {'walk': walk, 'attack': swipe},
               'frames': {'attack': [round(a + (top - a) * 0.5, 2), top, low]}}, open(args.out, 'w'), indent=1)
    print(f'walk {len(walk)} frames, attack frames {a + (top - a) * 0.5:.1f}, {top}, {low}; size {size:.4f}')


if __name__ == '__main__':
    main()
