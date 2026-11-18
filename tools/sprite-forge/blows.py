"""The blows: three strokes for each way a weapon is held, nine frames each, the same in every view. The game plays the
stroke the player swings: down the overhead, left, right or a diagonal the side cut, up the thrust.

The holds (`HOLDS`): one hand, the left fist empty; both hands on a haft (a war axe, a warhammer, a flail), the
right fist up it and the left on its foot; both on a long sword's hilt as a claymore, the left just under the right;
a pair, a blade in each fist; and a staff in both fists half a metre apart, struck with its head. Each stroke runs
the guard, the wind-up, the hit (frame 4), the follow-through and the way back.

Every stroke is captured whole from Quaternius's sword clips (`CAPTURED`, specs/moves.json), the body's turn, lean,
step and crouch as the clip moves them, in every hold: the overhead, his Sword_Attack; the side cut, Sword_Regular_A
and its recovery, a lunge; the thrust, Sword_Dash_RM's crouched charge with the sword arm driven straight ahead
(`THRUST`). A lunge's travel is kept in part and drawn home by the last frame (mocap.py `homed`). His rig has no
weapon slot: the weapon runs along the hand bone's +Z and its edge faces its +Y, as he held it (mocap.py `--blade`).
Both hands' holds draw the right fist in before the chest and close the left on the weapon (`drawn_in`,
`both`); a pair's left blade is held at guard before the chest while the right strikes (`guard_left`).

Points and ways are in body space, as poses.py's: the ground under the body, +X its left, -Y ahead, +Z up."""
from mathutils import Vector

import poses
import rig

STROKES = ('over', 'side', 'thrust')
HOLDS = ('1h', 'haft', 'hilt', 'pair', 'staff')
FRAMES = 9
AT = 4   # the frame the weapon lands on
BLOWS = {f'{stroke}{hold}': FRAMES for hold in HOLDS for stroke in STROKES}
PAIR = tuple(f'{stroke}pair' for stroke in STROKES)
# both hands on the weapon: (how far the weapon's own grip lies below the right fist, the left fist below the right),
# metres. A haft slides up through the right fist, the left on its foot; a claymore's left takes the hilt under it; a
# staff's right fist stays where it carries it, the left half a metre down the shaft, the head and the foot both free
TWO_HANDS = {'haft': (0.28, 0.28), 'hilt': (0.0, 0.10), 'staff': (0.0, 0.50)}

# each stroke's captured clip, the same for every hold (specs/moves.json)
CAPTURED = {f'{stroke}{hold}': f'{stroke}1h' for stroke in STROKES for hold in HOLDS}
FISTS = {'L': True, 'R': True}
# the thrust's sword arm by frame: the fist off the right shoulder (body space) and the weapon's way, drawn back by the
# hip as the body coils, driven straight out ahead at the shoulder's height on the hit, held, and drawn in; the guard
# and the last two frames as captured
THRUST = {1: ((0.02, 0.16, -0.34), (0.0, -0.95, 0.30)), 2: ((0.0, 0.22, -0.30), (0.0, -0.93, 0.36)),
          3: ((0.04, -0.20, -0.18), (0.0, -0.99, 0.12)), 4: ((0.10, -0.60, -0.06), (0.0, -1.0, 0.02)),
          5: ((0.09, -0.56, -0.08), (0.0, -1.0, 0.0)), 6: ((0.04, -0.34, -0.24), (0.0, -0.96, 0.28))}
THRUST_EDGE = (0.0, 0.0, 1.0)   # its edges up and down
THRUST_ELBOW = (-0.6, 0.2, -1.0)   # the right elbow down and out
# both hands' holds: a one-handed clip swings the arm wide of any left hand, so the right fist is drawn toward a point
# a forearm's length before the chest's middle (in the chest's turn), a share at a time, until the left reaches the
# weapon the hold's gap below it
MIDLINE = (0.0, 0.2, 0.4, 0.6, 0.8, 1.0)
BEFORE_CHEST = (0.0, -0.38, 0.0)
# a pair's left blade at guard before the chest while the right strikes, in the chest's turn: the fist off the left
# shoulder, the blade's way (up and out ahead) and its edge's, and the elbow's way
GUARD_L = ((-0.06, -0.34, -0.22), (0.20, -0.45, 0.87), (0.0, -1.0, 0.0))
GUARD_ELBOW = (0.6, 0.2, -1.0)


def thrust_arm(p, frame):
    """The thrust's right fist laid where `THRUST` puts it off the shoulder, or None where the capture keeps its own.
    Gives the weapon's way and its edge (body space)."""
    if frame not in THRUST:
        return None
    off, way = THRUST[frame]
    R = poses.root_matrix(p).inverted()
    shoulder = R @ p.world()['uarm_R'].translation
    poses.grip(p, 'R', tuple(shoulder + Vector(off)), way, THRUST_ELBOW)
    return way, THRUST_EDGE


def fist_of(p, side):
    """Where `side`'s closed fist is (body space)."""
    H = p.world()[f'hand_{side}']
    return poses.root_matrix(p).inverted() @ (H.translation + H.to_3x3() @ Vector((0, 0, -poses.FIST)))


def drawn_in(p, hold, blade):
    """Both hands' grip: the right fist drawn toward the point before the chest (`BEFORE_CHEST`, `MIDLINE`) until the
    left shoulder reaches the weapon the hold's gap below it, the weapon's way kept."""
    _, gap = TWO_HANDS[hold]
    w = Vector(blade).normalized()
    W = p.world()
    R = poses.root_matrix(p).inverted()
    left = R @ W['uarm_L'].translation
    middle = (left + R @ W['uarm_R'].translation) / 2 + (R.to_3x3() @ W['chest'].to_3x3()) @ Vector(BEFORE_CHEST)
    fist = fist_of(p, 'R')
    for share in MIDLINE:
        at = fist.lerp(middle, share)
        if (at - w * gap - left).length <= rig.reach('L') + poses.FIST:
            break
    if share:
        poses.grip(p, 'R', tuple(at), tuple(w), elbow_way(p, 'R'))


def guard_left(p):
    """A pair's left blade laid at guard before the chest (`GUARD_L`), turned with it. Gives its way and its edge's
    (body space)."""
    W = p.world()
    R = poses.root_matrix(p).inverted()
    chest = R.to_3x3() @ W['chest'].to_3x3()
    off, way, edge = (Vector(v) for v in GUARD_L)
    poses.grip(p, 'L', tuple(R @ W['uarm_L'].translation + chest @ off), tuple(chest @ way),
               tuple(chest @ Vector(GUARD_ELBOW)))
    return tuple(chest @ way), tuple(chest @ edge)


def both(p, hold, M, pole_l):
    """The weapon `M` held at the right fist slid down through it by the hold's slide, the left fist closed on it the
    hold's gap below the right, its elbow toward `pole_l` (body space)."""
    slide, gap = TWO_HANDS[hold]
    w = Vector(M.col[2][:3]).normalized()
    right = M.translation.copy()
    M.translation = right - w * slide
    R = poses.root_matrix(p).inverted()
    poses.grip(p, 'L', tuple(R @ (right - w * gap)), tuple(R.to_3x3() @ w), tuple(pole_l))
    return M


def elbow_way(p, side):
    """The way `side`'s elbow points off its shoulder-to-hand line (body space): where a captured arm bent it."""
    W = p.world()
    sh, el, hand = (W[f'{b}_{side}'].translation for b in ('uarm', 'farm', 'hand'))
    line = (hand - sh).normalized()
    return tuple(poses.root_matrix(p).to_3x3().inverted() @ ((el - sh) - (el - sh).project(line)))


def struck(p, name, frame):
    """Blow `name`'s weapons at `frame` in the hands of body `p`: the thrust's arm laid, both hands' grip drawn in, a
    pair's left at guard."""
    stroke = next(s for s in STROKES if name.startswith(s))
    hold, clip = name[len(stroke):], CAPTURED[name]
    pole_l = elbow_way(p, 'L')
    blade, edge = (thrust_arm(p, frame) if stroke == 'thrust' else None) or poses.captured_blade(clip, frame)
    if hold in TWO_HANDS:
        drawn_in(p, hold, blade)
    M = poses.held(p, blade, 'R', blades=edge, upright=False)
    gear = {'axe': both(p, hold, M, pole_l) if hold in TWO_HANDS else M, 'fist': dict(FISTS)}
    if hold == 'pair':
        blade, edge = guard_left(p)
        gear['off'] = poses.held(p, blade, 'L', blades=edge, upright=False)
    return gear


def aimed(name, frame):
    """Whether blow `name`'s arm at `frame` is laid off the shoulder (`THRUST`), not the capture's."""
    return name.startswith('thrust') and frame in THRUST


def blow(name):
    def frame_of(frame, view, yaw):
        p = poses.captured(CAPTURED[name], frame, yaw)
        return p, struck(p, name, frame)
    return frame_of


# the holds each held weapon is struck in, by its kind (layers.py `HELD`): a long sword in one hand, as a claymore
# and in a pair; a short sword, a dagger and a mace in one hand and in a pair; an axe as a battle axe (one hand) and
# as a war axe (a haft); a flail and a warhammer on a haft; a staff in both hands. The class sword and axe stand in
# for a weapon of a metal not drawn. A pair's left weapon (`<layer>_l`) in the pair's alone
HOLDS_OF = {'sword': ('1h', 'hilt', 'pair'), 'short': ('1h', 'pair'), 'dagger': ('1h', 'pair'),
            'mace': ('1h', 'pair'), 'axe': ('1h', 'haft'), 'flail': ('haft',), 'warhammer': ('haft',),
            'staff': ('staff',)}
# the hold a class look's records strike in: the long sword in one hand, the war axe on its haft, the staff in both
CLASS_HOLD = {'sword': '1h', 'axe': 'haft', 'staff': 'staff'}
# A look's own records hold each stroke, five views each, so the moves after them keep their records: its hold's once
# drawn, else the thrust's frames standing in for it (`stands`, the stroke's records: forgeMoves.js FORGE_MOVES)
STAND_IN = 'thrust'
STAND_IN_FRAMES = 6


def holds_of(layer):
    """The holds a held layer is struck in."""
    if layer.endswith('_l'):
        return ('pair',)
    kind = 'short' if layer.endswith('_short') else layer.split('_')[0]
    return HOLDS_OF.get(kind, ())


def blows_of(layer):
    """The blows a held layer is drawn in: each stroke of each of its holds."""
    return tuple(f'{stroke}{hold}' for hold in holds_of(layer) for stroke in STROKES)


def blow_records(hold, drawn):
    """The own records of the strokes for a look whose weapon strikes in `hold` (or none): each stroke's own where
    `drawn(blow)` says every layer it stacks is drawn in it, else the stand-in."""
    def rec(stroke, view):
        move = f'{stroke}{hold}' if hold else None
        if move and drawn(move):
            return {'anim': move, 'view': view, 'frames': FRAMES}
        return {'anim': STAND_IN, 'view': view, 'frames': STAND_IN_FRAMES, 'stands': f'blow{stroke}'}
    return [rec(s, v) for s in STROKES for v in range(5)]


ANIMS = {name: blow(name) for name in BLOWS}
poses.ANIMS.update(ANIMS)
poses.FISTS.update({a: 'LR' for a in ANIMS})
