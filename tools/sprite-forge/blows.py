"""The blows: three strokes for each way a weapon is held, nine frames each, the same in every view. The game plays the
stroke the player swings: down the overhead, left, right or a diagonal the side cut, up the thrust.

The holds (`HOLDS`): one hand, the left fist empty; both hands on a haft (a war axe, a warhammer, a flail), the right
fist up it and the left on its foot; both on a long sword's hilt as a claymore, the left just under the right; and a
pair, a blade in each fist. Each stroke runs the guard, the wind-up, the hit (frame 4), the follow-through and the way
back.

Every stroke is captured whole from Quaternius's sword clips (`CAPTURED`, specs/moves.json), the body's turn, lean,
step and crouch as the clip moves them, in every hold: the overhead, his Sword_Attack; the side cut, Sword_Regular_A
and its recovery, a lunge; the thrust, Sword_Dash_RM's crouched charge with the sword arm driven straight ahead
(`THRUST`). A lunge's travel is kept in part and drawn home by the last frame (mocap.py `homed`). His rig has no
weapon slot, so the weapon lies along the captured fist, out past the thumb (`fist_blade`). Both hands' holds close
the left fist on the weapon (`both`); a pair's left blade lies along the left fist as captured.

Points and ways are in body space, as poses.py's: the ground under the body, +X its left, -Y ahead, +Z up."""
from mathutils import Vector

import poses

STROKES = ('over', 'side', 'thrust')
HOLDS = ('1h', 'haft', 'hilt', 'pair')
FRAMES = 9
AT = 4   # the frame the weapon lands on
BLOWS = {f'{stroke}{hold}': FRAMES for hold in HOLDS for stroke in STROKES}
PAIR = tuple(f'{stroke}pair' for stroke in STROKES)
# both hands on the weapon: (how far the weapon's own grip lies below the right fist, the left fist below the right),
# metres. A haft slides up through the right fist, the left on its foot; a claymore's left takes the hilt under it
TWO_HANDS = {'haft': (0.28, 0.28), 'hilt': (0.0, 0.10)}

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


def fist_blade(p, side):
    """The way a weapon runs from a captured fist and the way its edge faces (body space): out past the thumb, its
    edge along the knuckles (poses.py `in_hand`)."""
    M = poses.in_hand(p, side)
    R = poses.root_matrix(p).to_3x3().inverted()
    return tuple(R @ Vector(M.col[2][:3])), tuple(R @ Vector(M.col[0][:3]))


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


def blow(name):
    stroke = next(s for s in STROKES if name.startswith(s))
    hold = name[len(stroke):]

    def frame_of(frame, view, yaw):
        clip = CAPTURED[name]
        p = poses.captured(clip, frame, yaw)
        pole_l = elbow_way(p, 'L')
        held_r = poses.captured_blade(clip, frame) or fist_blade(p, 'R')
        blade, edge = (thrust_arm(p, frame) if stroke == 'thrust' else None) or held_r
        M = poses.held(p, blade, 'R', blades=edge)
        gear = {'axe': both(p, hold, M, pole_l) if hold in TWO_HANDS else M, 'fist': dict(FISTS)}
        if hold == 'pair':
            blade, edge = poses.captured_blade(clip, frame, 'L') or fist_blade(p, 'L')
            gear['off'] = poses.held(p, blade, 'L', blades=edge)
        return p, gear
    return frame_of


# the holds each held weapon is struck in, by its kind (layers.py `HELD`): a long sword in one hand, as a claymore and
# in a pair; a short sword, a dagger and a mace in one hand and in a pair; an axe as a battle axe (one hand) and as a
# war axe (a haft); a flail and a warhammer on a haft. The class sword and axe stand in for a weapon of a metal not
# drawn. A pair's left weapon (`<layer>_l`) in the pair's alone
HOLDS_OF = {'sword': ('1h', 'hilt', 'pair'), 'short': ('1h', 'pair'), 'dagger': ('1h', 'pair'),
            'mace': ('1h', 'pair'), 'axe': ('1h', 'haft'), 'flail': ('haft',), 'warhammer': ('haft',)}
# the hold a class look's records strike in: the long sword in one hand, the war axe on its haft
CLASS_HOLD = {'sword': '1h', 'axe': 'haft'}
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
