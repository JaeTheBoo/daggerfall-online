"""Measures every forge animation on both bodies, posed as layers.py poses it, without a render: what a frame can get
wrong that its keys can be checked for.

    python -I tools/sprite-forge/animcheck.py [--body male,female] [--anims walk,attack_axe] [--json out.json]

Each view and keyed frame is posed as the strips are, and its rig is read:

- **ground**: a foot meant to stand that floats over the ground, a knee, a hand or a weapon's far end under it;
- **slide**: a foot on the ground in two frames running that moved in the picture (a step moves it further, `STEP`);
  a walk's standing foot is read against its stride instead, as the picture walks;
- **pop**: a joint turned further from one frame to the next than its motion allows (`POP`), and a walk or a loop
  whose last frame does not lead into its first;
- **limit**: a joint past its natural reach: a knee or an elbow bent backward, a wrist bent or twisted too far, a hip
  or a shoulder thrown past where it goes, the trunk or the neck wrung round;
- **through**: an arm, a hand or a leg passing into the trunk, the head or the other limbs, and a weapon through the
  body (its own blade, in an attack the forge keys);
- **grip**: a second fist short of its haft (poses.py `gap`) or off its grip, and a fist closed on nothing;
- **same**: a body posed exactly as the other body is, where an animation is keyed for each;
- **read**: in an attack, the weapon at a blow turned end on to the eye, so the picture does not show it.

Each finding names the body, animation, view and frame, and how far past its bound it is. Daggerfall's own frames
and the forge's renders are compared beside this, by eye."""
import argparse
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy  # noqa: E402,F401
from mathutils import Vector  # noqa: E402

import attacks  # noqa: E402
import layers  # noqa: E402
import onehand  # noqa: E402
import playing  # noqa: E402
import poses  # noqa: E402
import riding  # noqa: E402
import stage  # noqa: E402
from rig import JOINTS  # noqa: E402
from gear import AXE_BUTT, STAFF_FIST, STAFF_POLE, STAFF_REACH, STAFF_TOP, SWORD_TIP  # noqa: E402

PLANTED = 0.015   # metres: a sole point this near the ground stands on it
FLOAT = 0.03      # metres: a foot meant to stand that rises further over the ground floats
SLIDE = 0.025     # metres: a standing foot moved further than this between frames slid
STEP = 0.15       # metres: a foot moved this far between frames stepped
SINK = 0.01       # metres: a knee, a hand or a weapon this far under the ground went through it
SWIVEL = 100.0    # degrees: an elbow swung further round its arm's line from one frame to the next popped (a knee: half)
FLIP = 135.0      # degrees: a hand turned over further than this, moving little, popped
SPIN = 60.0       # degrees: the whole body turned further than this from one frame to the next popped
BENT = 0.04       # metres an elbow or a knee stands off its limb's line before the way it points is read
LOOP = 1.6        # a loop's last step longer than this times its longest other step does not close
THROUGH = 0.02    # metres a limb sinks into another before it passes through
READ = 0.45       # the share of its length a weapon shows on screen at a blow
# what moves the whole body over the ground on purpose: a walk carries its standing foot back as the picture walks
WALKS = {'walk', 'walk_staff', 'walk_bow', 'march', 'twinmarch'}
LOOPS = WALKS | {'breathe', 'breathe_bow', 'horsewalk', 'horsegallop', *playing.PLAY}
# where both feet stand all through (a body keyed or captured standing); others lift a foot on purpose
STANDING = {'idle', 'idle_staff', 'idle_bow', 'attack_axe', 'attack_sword', 'attack_staff', 'bow', 'spell', 'parry',
            'parry_bow', 'breathe', 'breathe_bow', 'warcry', 'warcry_bow', 'guard', 'block', 'twinguard',
            *playing.PLAY, *attacks.ATTACKS}
OFF_GROUND = set(riding.RIDE) | {'death', 'fallen'}   # in the saddle, or going down: no foot stands
# each limb's segments: the joint it runs from and to and its radius (m); a hand's from the wrist to its middle
LIMB_R = {'uarm': 0.05, 'farm': 0.042, 'hand': 0.045, 'thigh': 0.075, 'shin': 0.052}
TRUNK_R, HEAD_R = 0.10, 0.10
# each joint's natural reach, degrees: how far a knee and an elbow bend, how far a wrist bends and twists against
# its forearm, the trunk turns over the hips and the head over the chest, a hip swings forward, back and out
KNEE_MAX, ELBOW_MAX, WRIST_TWIST, HYPER = 150.0, 155.0, 100.0, 0.015
WRIST_FLEX, WRIST_BACK, WRIST_RADIAL, WRIST_ULNAR = 85.0, 75.0, 30.0, 45.0   # a wrist's reach each way, with a little to spare
TRUNK_TURN, HEAD_TURN, HIP_FLEX, HIP_EXT, HIP_OUT, SHOULDER_BACK = 70.0, 85.0, 125.0, 45.0, 60.0, 0.85


def seg_dist(p0, p1, q0, q1):
    """The least distance between segments p0-p1 and q0-q1."""
    d1, d2, r = p1 - p0, q1 - q0, p0 - q0
    a, e, f = d1.dot(d1), d2.dot(d2), d2.dot(r)
    if a < 1e-9 and e < 1e-9:
        return (p0 - q0).length
    if a < 1e-9:
        s, t = 0.0, min(max(f / e, 0.0), 1.0)
    else:
        c = d1.dot(r)
        if e < 1e-9:
            t, s = 0.0, min(max(-c / a, 0.0), 1.0)
        else:
            b = d1.dot(d2)
            den = a * e - b * b
            s = min(max((b * f - c * e) / den, 0.0), 1.0) if den > 1e-12 else 0.0
            t = (b * s + f) / e
            if t < 0:
                t, s = 0.0, min(max(-c / a, 0.0), 1.0)
            elif t > 1:
                t, s = 1.0, min(max((b - c) / a, 0.0), 1.0)
    return ((p0 + d1 * s) - (q0 + d2 * t)).length


def on_screen(d):
    """How far a move shows in the picture (m): across it and up it, the camera looking down at the stage's angle."""
    e = math.radians(stage.ELEVATION)
    return math.hypot(d.x, d.dot(Vector((0, math.sin(e), math.cos(e)))))


def angle(a, b):
    return math.degrees(a.angle(b)) if a.length > 1e-9 and b.length > 1e-9 else 0.0


def reach_of(kind):
    """The weapon's grip to its far end, and the stretch of its haft a second fist may hold (from, to)."""
    if kind == 'staff':   # from the attack's own fist, which holds it lower than the carry does (gear.py STAFF_FIST)
        return STAFF_REACH, (-(STAFF_POLE - STAFF_TOP) - STAFF_FIST, STAFF_TOP - STAFF_FIST - 0.25)
    if kind == 'axe':
        return poses.AXE_REACH + 0.25, (-AXE_BUTT, 0.42)
    return SWORD_TIP, (-0.24, 0.0)


class Frame:
    """One posed frame's rig: joints, soles, segments, weapon."""

    def __init__(self, anim, key, view, weapon=None, posed=None):
        self.p, self.gear = posed or layers.pose(anim, key, view, layers.PER, weapon)
        self.kind = poses.WEAPON[0]
        self.W = self.p.world()
        W = self.W
        self.at = {j: W[j].translation.copy() for j in W}
        self.soles = {s: [W[f'foot_{s}'] @ q for q in poses.SOLE] for s in 'LR'}
        self.fist = {s: W[f'hand_{s}'] @ Vector((0, 0, -poses.FIST)) for s in 'LR'}

    def seg(self, limb, s):
        a = self.at
        if limb == 'uarm':
            return a[f'uarm_{s}'], a[f'farm_{s}']
        if limb == 'farm':
            return a[f'farm_{s}'], a[f'hand_{s}']
        if limb == 'hand':
            return a[f'hand_{s}'], self.fist[s]
        if limb == 'thigh':
            return a[f'thigh_{s}'], a[f'shin_{s}']
        return a[f'shin_{s}'], a[f'foot_{s}']

    def trunk(self):
        return self.at['pelvis'] + Vector((0, 0, 0.02)), self.at['neck']

    def weapon(self):
        """The weapon's grip, its line and its far end, or None."""
        m = self.gear.get('axe')
        if m is None:
            return None
        o, z = m.translation.copy(), m.to_3x3() @ Vector((0, 0, 1))
        far, _ = reach_of(self.kind)
        if self.kind == 'staff':
            o = o + z * STAFF_FIST
        return o, z.normalized(), o + z.normalized() * far

def to_local(W, parent, child_dir):
    return W[parent].to_3x3().inverted() @ child_dir


def check_frame(f, anim, body, view, key, out):
    """A frame's own findings: the ground, its joints' reach, limbs through limbs, its grip."""
    W, a = f.W, f.at
    tag = dict(body=body, anim=anim, view=view, frame=key)

    def find(kind, what, by, **more):
        out.append(dict(tag, kind=kind, what=what, by=round(by, 3), **more))
    # the ground
    if anim not in OFF_GROUND:
        lows = {s: min(q.z for q in f.soles[s]) for s in 'LR'}
        if anim in STANDING:
            for s in 'LR':
                if lows[s] > FLOAT:
                    find('ground', f'foot_{s} floats', lows[s])
        for s in 'LR':
            for j in (f'shin_{s}', f'hand_{s}'):
                if a[j].z < -SINK:
                    find('ground', f'{j} under the ground', -a[j].z)
    wp = f.weapon()
    if wp and anim not in OFF_GROUND:
        o, z, far = wp
        low = min(o.z, far.z)
        if low < -SINK:
            find('ground', 'weapon under the ground', -low)
    # each joint's reach
    for s in 'LR':
        hip, knee, ankle = a[f'thigh_{s}'], a[f'shin_{s}'], a[f'foot_{s}']
        u, sh = (knee - hip).normalized(), (ankle - knee).normalized()
        bend = angle(u, sh)
        # a knee bends forward over the foot: one that stands behind the hip-to-ankle line, against the toe, is bent
        # backward
        line = (ankle - hip).normalized()
        off = (knee - hip) - line * (knee - hip).dot(line)
        toe = W[f'foot_{s}'].to_3x3() @ Vector((0, -1, 0))
        toe = toe - line * toe.dot(line)
        if toe.length > 0.2 and off.dot(toe.normalized()) < -HYPER:
            find('limit', f'knee_{s} bent backward', -off.dot(toe.normalized()))
        if bend > KNEE_MAX:
            find('limit', f'knee_{s} bent past its reach', bend - KNEE_MAX)
        sho, elb, wri = a[f'uarm_{s}'], a[f'farm_{s}'], a[f'hand_{s}']
        u, fa = (elb - sho).normalized(), (wri - elb).normalized()
        bend = angle(u, fa)
        if bend > ELBOW_MAX:
            find('limit', f'elbow_{s} bent past its reach', bend - ELBOW_MAX)
        # the wrist bent toward the palm or back from it, toward the thumb or the little finger, each to its own reach
        H = W[f'hand_{s}'].to_3x3()
        hand, palm, thumb = H @ Vector((0, 0, -1)), H @ Vector((-1 if s == 'L' else 1, 0, 0)), H @ Vector((0, -1, 0))
        flex = math.degrees(math.atan2(hand.dot(palm), hand.dot(fa)))
        dev = math.degrees(math.atan2(hand.dot(thumb), hand.dot(fa)))
        for name, v, lo, hi in (('flexed', flex, -WRIST_BACK, WRIST_FLEX), ('turned aside', dev, -WRIST_ULNAR, WRIST_RADIAL)):
            if v > hi or v < lo:
                find('limit', f'wrist_{s} {name}', max(v - hi, lo - v))
        # the forearm's turn: with the elbow bent, the palm faces within a quarter turn either way of the arm's inner
        # side, the hinge's own (pronation and supination); past that the forearm is wrung
        if bend > 25:
            medial = fa.cross(u) * (1 if s == 'R' else -1)
            palm = W[f'hand_{s}'].to_3x3() @ Vector((-1 if s == 'L' else 1, 0, 0))
            pm, md = palm - fa * palm.dot(fa), medial - fa * medial.dot(fa)
            tw = angle(pm, md)
            if tw > WRIST_TWIST:
                find('limit', f'forearm_{s} wrung', tw - WRIST_TWIST)
        # the upper arm against the chest: thrown far back behind the body
        ua = to_local(W, 'chest', u)
        if ua.y > SHOULDER_BACK:
            find('limit', f'shoulder_{s} thrown back', ua.y - SHOULDER_BACK)
        # the thigh against the pelvis
        th = to_local(W, 'pelvis', (knee - hip).normalized())
        flex = math.degrees(math.atan2(-th.y, -th.z))   # forward from hanging
        if flex > HIP_FLEX:
            find('limit', f'hip_{s} flexed', flex - HIP_FLEX)
        if -flex > HIP_EXT:
            find('limit', f'hip_{s} thrown back', -flex - HIP_EXT)
        out_ = math.degrees(math.asin(max(-1.0, min(1.0, th.x * (1 if s == 'L' else -1)))))   # out to the side
        if out_ > HIP_OUT:
            find('limit', f'hip_{s} thrown out', out_ - HIP_OUT)
    # the trunk and the head wrung round
    for child, parent, bound in (('chest', 'pelvis', TRUNK_TURN), ('head', 'chest', HEAD_TURN)):
        fwd = (W[parent].to_3x3().inverted() @ W[child].to_3x3()) @ Vector((0, -1, 0))
        turn = abs(math.degrees(math.atan2(fwd.x, -fwd.y)))
        if turn > bound:
            find('limit', f'{child} turned over the {parent}', turn - bound)
    # limbs through limbs
    t0, t1 = f.trunk()
    head = a['head'] + W['head'].to_3x3() @ Vector((0, -0.02, 0.10))
    segs = {f'{limb}_{s}': f.seg(limb, s) for limb in LIMB_R for s in 'LR'}
    rad = {n: LIMB_R[n.split('_')[0]] for n in segs}
    for n in ('farm_L', 'farm_R', 'hand_L', 'hand_R'):
        p0, p1 = segs[n]
        d = seg_dist(p0, p1, t0, t1) - rad[n] - TRUNK_R
        if -d > THROUGH:
            find('through', f'{n} into the trunk', -d)
        d = seg_dist(p0, p1, head, head) - rad[n] - HEAD_R
        if -d > THROUGH:
            find('through', f'{n} into the head', -d)
        for m in ('thigh_L', 'thigh_R'):
            q0, q1 = segs[m]
            d = seg_dist(p0, p1, q0.lerp(q1, 0.25), q1) - rad[n] - rad[m]
            if -d > THROUGH:
                find('through', f'{n} into {m}', -d)
    for x, y in (('farm_L', 'farm_R'), ('uarm_L', 'farm_R'), ('farm_L', 'uarm_R')):
        p0, p1 = segs[x]
        q0, q1 = segs[y]
        if x.startswith('uarm'):
            p0 = p0.lerp(p1, 0.4)
        if y.startswith('uarm'):
            q0 = q0.lerp(q1, 0.4)
        d = seg_dist(p0, p1, q0, q1) - rad[x] - rad[y]
        if -d > THROUGH:
            find('through', f'{x} into {y}', -d)
    for x, y in (('thigh_L', 'thigh_R'), ('shin_L', 'shin_R'), ('thigh_L', 'shin_R'), ('shin_L', 'thigh_R')):
        p0, p1 = segs[x]
        q0, q1 = segs[y]
        p0, q0 = p0.lerp(p1, 0.35 if x.startswith('thigh') else 0), q0.lerp(q1, 0.35 if y.startswith('thigh') else 0)
        d = seg_dist(p0, p1, q0, q1) - rad[x] - rad[y]
        if -d > THROUGH:
            find('through', f'{x} into {y}', -d)
    if wp and (anim in attacks.ATTACKS or '--weapons' in sys.argv):
        o, z, far = wp
        w0 = o + z * 0.12   # past the fist
        for n, (q0, q1) in [('trunk', (t0, t1)), ('head', (head, head)),
                            *[(m, segs[m]) for m in ('thigh_L', 'thigh_R', 'shin_L', 'shin_R', 'uarm_L', 'uarm_R')]]:
            r = TRUNK_R if n == 'trunk' else HEAD_R if n == 'head' else rad[n]
            d = seg_dist(w0, far, q0, q1) - r - 0.02
            if d < 0:
                find('through', f'weapon into {n}', -d)
    # the grip
    gap = f.gear.get('gap', 0.0)
    if gap > 0.01:
        find('grip', 'second fist short of the haft', gap)
    fists = f.gear.get('fist', {})
    if wp:
        o, z, far = wp
        _, (lo, hi) = reach_of(f.kind)
        for s in 'LR':
            q = f.fist[s]
            along = (q - o).dot(z)
            off = (q - o - z * along).length
            near = off < 0.06 and lo - 0.05 <= along <= hi + 0.05
            if fists.get(s) and not near and s == 'L' and anim not in onehand.ONEHAND:
                if (anim in attacks.ATTACKS and attacks.KEYS[anim][body][key].get('left') is not None) or \
                        poses.FISTS.get(poses.AT_REST.get(anim, anim), '') == 'LR':
                    find('grip', f'fist_{s} off the haft', off + max(0.0, lo - along, along - hi))
            if near and s == 'L' and (lo > along or along > hi):
                find('grip', 'fist_L past the grip', max(lo - along, along - hi))


def swivel(a, top, mid, end, b):
    """How far the middle joint swung round its limb's line (top to end) between frames `a` and `b`, degrees."""
    def way(f):
        t, m, e = f.at[top], f.at[mid], f.at[end]
        line = (e - t).normalized()
        off = (m - t) - line * (m - t).dot(line)
        return line, off
    la, oa = way(a)
    lb, ob = way(b)
    if oa.length < BENT or ob.length < BENT:   # a limb near straight has no way its joint points
        return 0.0
    q = la.rotation_difference(lb)   # the limb's own swing taken out
    return angle(q @ oa, ob)


def pose_angles(f):
    """Each joint's turn against its parent, as a quaternion (for the frame-to-frame steps)."""
    W = f.W
    return {j: ((W[JOINTS[j][0]].inverted() @ W[j]) if JOINTS[j][0] else W[j]).to_quaternion() for j in W}


def check_steps(frames, anim, body, view, out):
    """Between frames running (and a loop's last back to its first): a foot that slid, a joint that popped."""
    n = len(frames)
    pairs = [(i, i + 1) for i in range(n - 1)]
    if anim in LOOPS and n > 1:
        pairs.append((n - 1, 0))
    steps = []
    for i, j in pairs:
        a, b = frames[i], frames[j]
        tag = dict(body=body, anim=anim, view=view, frame=f'{i}>{j}')
        if anim not in OFF_GROUND:
            for s in 'LR':
                pa, pb = a.soles[s], b.soles[s]
                on = [k for k in range(3) if pa[k].z <= PLANTED and pb[k].z <= PLANTED]
                if not on:
                    continue
                if min(Vector((pb[k].x - pa[k].x, pb[k].y - pa[k].y)).length for k in on) >= STEP:
                    continue   # a step, however short it shows
                moved = min(on_screen(pb[k] - pa[k]) for k in on)
                if anim in WALKS:
                    continue   # read against the stride below
                if SLIDE < moved < STEP:
                    out.append(dict(tag, kind='slide', what=f'foot_{s} slid', by=round(moved, 3)))
        for s in 'LR':   # an elbow or a knee flipped round its limb's line, a hand turned over in place
            for top, mid, end, bound in ((f'uarm_{s}', f'farm_{s}', f'hand_{s}', SWIVEL),
                                         (f'thigh_{s}', f'shin_{s}', f'foot_{s}', SWIVEL / 2)):
                d = swivel(a, top, mid, end, b)
                if d > bound:
                    out.append(dict(tag, kind='pop', what=f'{mid} swung round', by=round(d, 1)))
            ha, hb = a.W[f'hand_{s}'].to_quaternion(), b.W[f'hand_{s}'].to_quaternion()
            d = math.degrees(ha.rotation_difference(hb).angle)
            moved = (b.at[f'hand_{s}'] - a.at[f'hand_{s}']).length
            if min(d, 360 - d) > FLIP and moved < 0.15:
                out.append(dict(tag, kind='pop', what=f'hand_{s} turned over in place', by=round(min(d, 360 - d), 1)))
        turn = abs((b.p.yaw - a.p.yaw + 180) % 360 - 180)
        if turn > SPIN:
            out.append(dict(tag, kind='pop', what='the body spun', by=round(turn, 1)))
        # the body's joints moved, frame to frame: a loop's last step against its others
        steps.append(max((b.at[jn] - a.at[jn] - (b.at['root'] - a.at['root'])).length for jn in a.at))
    if anim in LOOPS and len(steps) > 2:
        last, others = steps[-1], max(steps[:-1])
        if last > LOOP * others and last > 0.05:
            out.append(dict(body=body, anim=anim, view=view, frame=f'{n - 1}>0', kind='pop',
                            what='the loop does not close', by=round(last / others, 2)))
    if anim in WALKS and n == 4:   # the standing foot carried back evenly, never sideways, as the picture walks
        for s in 'LR':
            moves = []
            for i, j in pairs:
                pa, pb = frames[i].soles[s], frames[j].soles[s]
                if min(q.z for q in pa) <= PLANTED and min(q.z for q in pb) <= PLANTED:
                    k = min(range(3), key=lambda k: pa[k].z + pb[k].z)
                    moves.append(on_screen(pb[k] - pa[k]))
            if len(moves) >= 2:
                lens = moves
                if max(lens) > 2.0 * max(min(lens), 0.01) and max(lens) - min(lens) > SLIDE:
                    out.append(dict(body=body, anim=anim, view=view, frame='stance', kind='slide',
                                    what=f'foot_{s} carried back unevenly', by=round(max(lens) - min(lens), 3)))


def check_read(frames, anim, body, view, out):
    """An attack's weapon at each blow as the picture shows it: its share of its length across the screen."""
    if anim not in attacks.ATTACKS:
        return
    e = math.radians(stage.ELEVATION)
    up = Vector((0, math.sin(e), math.cos(e)))
    for k in attacks.BLOW[attacks.KIND[anim]]:
        wp = frames[k].weapon()
        if not wp:
            continue
        _, z, _ = wp
        shown = math.hypot(z.x, z.dot(up))
        if shown < READ:
            out.append(dict(body=body, anim=anim, view=view, frame=k, kind='read', what='weapon end on at a blow',
                            by=round(READ - shown, 3)))


def check_same(per_body, anim, out):
    """A body posed as the other is in every frame: an animation keyed for one only."""
    m, f = per_body.get('male'), per_body.get('female')
    if not m or not f:
        return
    worst = 0.0
    for fm, ff in zip(m, f):
        qa, qb = pose_angles(fm), pose_angles(ff)
        for jn in qa:
            d = math.degrees(qa[jn].rotation_difference(qb[jn]).angle)
            worst = max(worst, min(d, 360 - d))
    if worst < 1.0:
        out.append(dict(body='female', anim=anim, view=0, frame='*', kind='same', what="posed as the man is",
                        by=round(worst, 2)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--body', default='male,female')
    ap.add_argument('--anims', default='')
    ap.add_argument('--json', default='')
    ap.add_argument('--weapons', action='store_true', help="a weapon through the body in every animation, not only "
                                                          "the forge's own attacks")
    args = ap.parse_args()
    out, posed = [], {}
    for body in args.body.split(','):
        spec, per = layers.load_body(body)
        layers.PER.clear()
        layers.PER.update(per)
        poses.CARRY[0] = True
        anims = [a for a in (args.anims.split(',') if args.anims else layers.ANIMS) if a in layers.ANIMS]
        for anim in anims:
            for view in range(5):
                weapon = 'staff' if anim in layers.STAFF_ANIMS else None
                frames = [Frame(anim, k, view, weapon) for k in range(layers.ANIMS[anim])]
                for k, f in enumerate(frames):
                    check_frame(f, anim, body, view, k, out)
                check_steps(frames, anim, body, view, out)
                check_read(frames, anim, body, view, out)
                posed.setdefault(anim, {}).setdefault(body, []).extend(frames)
    for anim, per_body in posed.items():
        check_same(per_body, anim, out)
    by = {}
    for r in out:
        by.setdefault((r['kind'], r['anim']), []).append(r)
    print(f'{len(out)} findings')
    for (kind, anim), rows in sorted(by.items()):
        worst = max(rows, key=lambda r: r['by'])
        print(f"{kind:8} {anim:22} {len(rows):4}  worst {worst['by']:7} {worst['body']:6} v{worst['view']} "
              f"f{worst['frame']}: {worst['what']}")
    if args.json:
        json.dump(out, open(args.json, 'w'), indent=1)


if __name__ == '__main__':
    main()
