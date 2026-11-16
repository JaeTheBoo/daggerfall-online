"""The werewolf model's mesh made into the beast forge's own were body (weremodel.py reads what this writes).

    python -I tools/sprite-forge/beasts/wereprep.py --blend <werewolf.blend> --out tools/sprite-forge/beasts/models

The source is silvercrow101's "werewolf" (Sketchfab 2dd83cb880f047d3bb2085f13e1efc08, CC BY 4.0), a base mesh skinned
on Mixamo's skeleton. Its outer skin is kept (slot `SKIN`); the inner body and the head's second shell under it are
dropped. The rest is its bind pose, even on both sides, with the arms let down from the T to hang (`ARM_DROP`): the
were body's moves hunch it as they hunch the forge's own. It is scaled so the head's joint stands where the forge's
were body has its own, the ground under it. Each vertex keeps its four heaviest Mixamo bones, laid onto the forge's
joints (`JOINTS`, `joint_of`); the tail, which the source weights to the thighs, rides the hips and is drawn thin
(`tail_of`, `thinned`). The joints are the bones' heads in that pose."""
import argparse
import json
import math
import os

import bpy
import numpy as np
from mathutils import Matrix

SKIN = 2   # the outer skin's material slot: the whole body, head and tail
HEAD_AT = 1.75   # where the were body's head joint stands (were.py SPINE), metres
ARM_DROP = 72.0   # degrees each arm is let down from the bind pose's T, about the body's front-to-back axis
# the tail: behind the legs (+Y past this) and below the buttocks; drawn this share as thick, Daggerfall's being thin
TAIL_BACK, TAIL_TOP, TAIL_THIN = 0.2, 0.88, 0.25
SOURCE = {'title': 'werewolf', 'author': 'silvercrow101', 'licence': 'CC BY 4.0',
          'url': 'https://sketchfab.com/3d-models/werewolf-2dd83cb880f047d3bb2085f13e1efc08'}

# each forge joint and the Mixamo bones whose weights it takes (a hand's and a foot's own bones go to the wrist and
# the ankle); `HEAD` is the bone whose head stands at the joint
JOINTS = {'pelvis': 'Hips', 'spine': 'Spine', 'chest': 'Spine2', 'neck': 'Neck', 'head': 'Head',
          'hip': 'UpLeg', 'knee': 'Leg', 'ankle': 'Foot', 'shoulder': 'Arm', 'elbow': 'ForeArm', 'wrist': 'Hand'}
SIDED = ('hip', 'knee', 'ankle', 'shoulder', 'elbow', 'wrist')


def tail_of(co):
    """The tail's vertices (placed, metres): behind the legs, below the buttocks, near the middle."""
    return (co[:, 1] > TAIL_BACK) & (co[:, 2] < TAIL_TOP) & (np.abs(co[:, 0]) < 0.12)


def thinned(co, tail):
    """`co` with the tail drawn `TAIL_THIN` as thick about its own middle, slice by slice down it."""
    out = co.copy()
    zs = co[tail, 2]
    for z in np.arange(zs.min(), zs.max() + 0.02, 0.02):
        s = tail & (np.abs(co[:, 2] - z) < 0.01)
        if s.sum() < 3:
            continue
        mid = co[s].mean(axis=0)
        out[s, :2] = mid[:2] + (co[s, :2] - mid[:2]) * TAIL_THIN
    return out


def joint_of(bone):
    """The forge joint a Mixamo bone's weights go to."""
    b = bone.split(':')[-1]
    for side, s in (('Left', 'L'), ('Right', 'R')):
        if b.startswith(side):
            rest = b[len(side):]
            if rest.startswith('Hand'):
                return f'wrist_{s}'
            if rest in ('Foot', 'ToeBase', 'Toe_End'):
                return f'ankle_{s}'
            if rest == 'Shoulder':
                return 'chest'
            return {'UpLeg': f'hip_{s}', 'Leg': f'knee_{s}', 'Arm': f'shoulder_{s}', 'ForeArm': f'elbow_{s}'}[rest]
    return {'Hips': 'pelvis', 'Spine': 'spine', 'Spine1': 'spine', 'Spine2': 'chest', 'Neck': 'neck', 'Head': 'head',
            'HeadTop_End': 'head'}[b]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--blend', required=True)
    ap.add_argument('--out', required=True)
    args = ap.parse_args()
    bpy.ops.wm.open_mainfile(filepath=args.blend)
    body, arm = bpy.data.objects['dog'], bpy.data.objects['Armature']
    bpy.context.scene.frame_set(1)
    if arm.animation_data:
        arm.animation_data.action = None
    for pb in arm.pose.bones:   # its control rig's constraints would pull the bones back to its controls
        for c in pb.constraints:
            c.mute = True
        pb.matrix_basis = Matrix.Identity(4)
    bpy.context.view_layer.update()
    for side, sign in (('Left', 1.0), ('Right', -1.0)):   # the left arm lies along +X, the right along -X
        pb = arm.pose.bones[f'mixamorig:{side}Arm']
        h = pb.head.copy()
        pb.matrix = (Matrix.Translation(h) @ Matrix.Rotation(math.radians(sign * ARM_DROP), 4, 'Y')
                     @ Matrix.Translation(-h) @ pb.matrix)
        bpy.context.view_layer.update()
    me = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    M = np.array(body.matrix_world)
    co = np.array([v.co[:] for v in me.vertices]) @ M[:3, :3].T + M[:3, 3]
    heads = {b.name.split(':')[-1]: np.array((arm.matrix_world @ b.head)[:]) for b in arm.pose.bones}
    s = HEAD_AT / heads['Head'][2]
    shift = np.array((heads['Hips'][0], heads['Hips'][1], 0.0))

    def place(p):
        return (np.asarray(p) - shift) * s
    faces = np.array([p.vertices[:] for p in me.polygons if p.material_index == SKIN and len(p.vertices) == 3]
                     + [tri for p in me.polygons if p.material_index == SKIN and len(p.vertices) == 4
                        for tri in ((p.vertices[0], p.vertices[1], p.vertices[2]),
                                    (p.vertices[0], p.vertices[2], p.vertices[3]))], dtype=np.int64)
    used = np.unique(faces)
    remap = np.full(len(co), -1, dtype=np.int64)
    remap[used] = np.arange(len(used))
    names = sorted({joint_of(g.name) for g in body.vertex_groups})
    groups = {g.index: names.index(joint_of(g.name)) for g in body.vertex_groups}
    idx = np.zeros((len(used), 4), dtype=np.uint8)
    w = np.zeros((len(used), 4), dtype=np.float32)
    for k, v in enumerate(used):
        acc = {}
        for g in me.vertices[int(v)].groups:
            if g.group in groups and g.weight > 0:
                acc[groups[g.group]] = acc.get(groups[g.group], 0.0) + g.weight
        top = sorted(acc.items(), key=lambda kv: -kv[1])[:4]
        total = sum(x for _, x in top) or 1.0
        for i, (j, x) in enumerate(top):
            idx[k, i], w[k, i] = j, x / total
    bare = w.sum(axis=1) == 0   # a few claw tips carry no weight: each takes its nearest weighted vertex's
    if bare.any():
        from scipy.spatial import cKDTree
        _, near = cKDTree(co[used][~bare]).query(co[used][bare])
        idx[bare], w[bare] = idx[~bare][near], w[~bare][near]
    print(f'{int(bare.sum())} vertices without weights took their nearest neighbour\'s')
    out = place(co[used])
    tail = tail_of(out)   # the tail rides the hips, not the thighs the source weights it to, and is drawn thin
    idx[tail], w[tail] = names.index('pelvis'), np.array([1.0, 0.0, 0.0, 0.0], dtype=np.float32)
    out = thinned(out, tail)
    print(f'{int(tail.sum())} tail vertices on the hips, {TAIL_THIN} as thick')
    joints = {j: place(heads[b]).round(4).tolist() for j, b in JOINTS.items() if j not in SIDED}
    for j in SIDED:
        for side, sx in (('Left', 'L'), ('Right', 'R')):
            joints[f'{j}_{sx}'] = place(heads[side + JOINTS[j]]).round(4).tolist()
    tips = {'toe_L': place(heads['LeftToe_End']), 'toe_R': place(heads['RightToe_End']),
            'finger_L': place(heads['LeftHandMiddle4']), 'finger_R': place(heads['RightHandMiddle4']),
            'crown': place(heads['HeadTop_End'])}
    os.makedirs(args.out, exist_ok=True)
    np.savez_compressed(os.path.join(args.out, 'werewolf.npz'), co=out.astype(np.float32),
                        faces=remap[faces].astype(np.uint16 if len(used) < 65536 else np.uint32), idx=idx,
                        w=w.astype(np.float16))
    json.dump({'source': SOURCE, 'joints': joints, 'weights': names,
               'tips': {k: v.round(4).tolist() for k, v in tips.items()}},
              open(os.path.join(args.out, 'werewolf.json'), 'w'), indent=1)
    print(f'{len(used)} vertices, {len(faces)} triangles, scale {s:.4f}, joints {len(joints)}')


if __name__ == '__main__':
    main()
