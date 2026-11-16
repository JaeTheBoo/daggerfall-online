"""The forge's own attacks, beside Daggerfall's two: a thrust, an overhead chop and a two-handed swing, six frames
each, keyed in body space as the one-handed moves are (onehand.py) and the same in every view. They are own moves
(poses.py `OWN`): every look draws them in its own archive, its weapon in its fist, and the game swings with them
(src/characters/enemy/foeOwnMoves.js).

The strikes (`STRIKES`) are captured blows, eight frames each, one for each kind of melee weapon: a sword's cut, a
dagger's or a fist's stab, a mace's or a battle axe's hack, and a two-handed weapon's cleave. Each starts and ends at its
own guard, and is turned once so its weapon's far end is straight ahead at the frame it lands (`STRIKE_AT`).

Each key: (the right fist, the weapon's line up from it), the chest's turn and lean, and the legs. A one-handed weapon's
edge leads its stroke: down the chop, across the swing; a thrust's flat lies level. The two-handed swing holds the left
fist on the haft above the right (`TWO_HANDS` up it).

Points and ways are in body space, as poses.py's: the ground under the body, +X its left, -Y ahead, +Z up."""
import math

from mathutils import Vector

import poses
from gear import SWORD_TIP
from onehand import GUARD, SWORD_GUARD, sword

ATTACKS = {'thrust': 6, 'chop': 6, 'swing2h': 6}
TWO_HANDS = 0.28   # the right fist up the haft from the left at its foot, metres: apart, as a war axe is held

# the legs: the weight back as the blow winds up, thrown onto the bent left knee as it lands, the right driving behind
BACK = {'thigh_L': (-14, -8, -12), 'shin_L': (8, 0, 0), 'thigh_R': (6, 10, 16), 'shin_R': (32, 0, 0)}
LUNGE = {'thigh_L': (-40, -8, -12), 'shin_L': (40, 0, 0), 'thigh_R': (30, 10, 16), 'shin_R': (4, 0, 0)}
DRIVE = {'thigh_L': (-30, -8, -12), 'shin_L': (30, 0, 0), 'thigh_R': (22, 10, 16), 'shin_R': (10, 0, 0)}

# the thrust: drawn back to the ribs, driven out on a lunge, held, drawn back to the guard. The point rises a little and
# crosses the body toward its middle, as a thrust at a standing foe's chest does: a line straight ahead points at the
# front view's eye and draws no blade in the view a foe attacks from.
THRUST = [(SWORD_GUARD, 0, 0, {}),
          (((-0.28, 0.04, 1.14), (0.28, -0.90, 0.33)), -22, -2, BACK),
          (((-0.18, -0.34, 1.18), (0.32, -0.84, 0.43)), -4, 6, DRIVE),
          (((-0.06, -0.62, 1.24), (0.36, -0.80, 0.48)), 14, 12, LUNGE),
          (((-0.10, -0.48, 1.20), (0.33, -0.83, 0.45)), 8, 8, DRIVE),
          (SWORD_GUARD, 0, 0, {})]

# the chop: raised high over the head, the head behind it, brought straight down before the body and through, back
CHOP = [(SWORD_GUARD, 0, 0, {}),
        (((-0.12, -0.02, 1.92), (0.0, 0.75, 0.66)), -10, -6, BACK),
        (((-0.10, -0.28, 1.84), (0.0, -0.3, 0.95)), -4, 2, DRIVE),
        (((-0.06, -0.56, 1.24), (0.0, -0.86, -0.5)), 6, 16, LUNGE),
        (((-0.04, -0.46, 0.94), (0.0, -0.4, -0.92)), 8, 20, LUNGE),
        (SWORD_GUARD, 0, 0, {})]

# the two-handed swing: wound back over the right shoulder, swept down and round from the right, through the front and
# out to the left, and back to the ready, both fists on the haft. The sweep falls from high right to low left, and at
# the blow the head is already past the middle: a head swept flat through the middle points at the front view's eye.
SWING2H = [(((-0.12, -0.30, 1.00), (0.2, -0.5, 0.85)), 0, 0, {}),
           (((-0.28, 0.04, 1.30), (-0.6, 0.5, 0.62)), -36, -4, BACK),
           (((-0.30, -0.28, 1.18), (-0.82, -0.30, 0.48)), -12, 4, DRIVE),
           (((-0.04, -0.50, 1.10), (0.42, -0.86, 0.22)), 12, 10, LUNGE),
           (((0.22, -0.34, 1.00), (0.84, -0.36, -0.40)), 36, 12, LUNGE),
           (((-0.12, -0.30, 1.00), (0.2, -0.5, 0.85)), 0, 0, {})]

def _stance(turn, lean, legs, yaw):
    rot = dict(GUARD)
    rot['chest'] = (rot['chest'][0] + lean, rot['chest'][1], rot['chest'][2] + turn)
    rot.update(legs)
    return poses.stance(rot, yaw)


def _leading(way, axis):
    """The way a weapon's edge faces as it moves: across its line, about the stroke's own axis (body space)."""
    return tuple(Vector(axis).cross(Vector(way)).normalized())


FISTS = {'L': True, 'R': True}


def thrust(frame, view, yaw):
    key, turn, lean, legs = THRUST[frame]
    p = _stance(turn, lean, legs, yaw)
    return p, {'axe': sword(p, 'R', key), 'fist': dict(FISTS)}


def chop(frame, view, yaw):
    key, turn, lean, legs = CHOP[frame]
    p = _stance(turn, lean, legs, yaw)
    at, way = key
    return p, {'axe': poses.axe_at(p, at, way, _leading(way, (1.0, 0.0, 0.0)), pole_r=(-1, 0.6, -0.3)),
               'fist': dict(FISTS)}


def swing2h(frame, view, yaw):
    key, turn, lean, legs = SWING2H[frame]
    p = _stance(turn, lean, legs, yaw)
    at, way = key
    return p, {'axe': poses.axe_at(p, at, way, _leading(way, (0.0, 0.0, 1.0)), left_at=TWO_HANDS,
                                   pole_r=(-1, 0.6, -0.3)), 'fist': dict(FISTS)}


# The strikes: each move's frames, the frame its weapon lands on, and the captured keys it plays (specs/moves.json):
# the two-handed cleave is the hack's blow with the left fist up the haft
STRIKES = {'cut': 8, 'stab': 8, 'hack': 8, 'cleave2h': 8}
STRIKE_AT = {'cut': 4, 'stab': 2, 'hack': 4, 'cleave2h': 4}
STRIKE_KEYS = {'cleave2h': 'hack'}
# the strikes each held layer is drawn in, by its kind (layers.py `HELD`): a long sword cuts and, as a claymore,
# cleaves; a battle axe (one hand) hacks and a war axe (two) cleaves. The class sword and axe stand in for a weapon of a metal not drawn
STRIKES_OF = {'sword': ('cut', 'cleave2h'), 'dagger': ('stab',), 'mace': ('hack',), 'axe': ('hack', 'cleave2h'),
              'flail': ('cleave2h',), 'warhammer': ('cleave2h',)}
CLASS_STRIKES = {'sword': tuple(STRIKES), 'axe': ('hack', 'cleave2h')}
# the strike a class look's records swing: the long sword's cut, the war axe's cleave
CLASS_STRIKE = {'sword': 'cut', 'axe': 'cleave2h'}
# A look's own records hold every strike, five views each, so the moves after them keep their records: its weapon's
# strike once drawn, and each other (or its own, not yet drawn) as the thrust's frames standing in for it (`stands`)
STAND_IN = 'thrust'

# how far past the fist the weapon's far end is, for the aim: a long sword's point, a dagger's, a mace's head
AIM_REACH = {'cut': SWORD_TIP, 'stab': 0.30, 'hack': 0.62, 'cleave2h': 0.62 - TWO_HANDS}
# A haft in a fist the clip holds empty and open (the throw the hack is made from) has no line of its own: keyed in
# body space a frame, the head carried low ahead, raised up and back over the shoulder, brought over and down onto the
# foe, carried on ahead at the knee (never down into the floor) as the body rises, and carried again. The dagger's
# stab is a punch, its blade out along the forearm
HACK_HAFTS = [(-0.12, -0.55, -0.82), (0.0, 0.6, 0.8), (0.0, 0.75, 0.66), (0.0, -0.3, 0.95), (0.0, -0.9, -0.3),
              (0.0, -0.92, -0.38), (-0.08, -0.62, -0.78), (-0.12, -0.55, -0.82)]
# the most the chest turns from the body's facing, degrees: a clip that winds up or follows through further (the cut's
# wrap round to the left, the throw's wind-up) is turned back on its feet that far
TWIST_MOST = 60
_aim = {}


def strike_records(strike, drawn):
    """The own records of the strikes for a look whose weapon swings `strike` (or none): the strike's own where
    `drawn(strike)` says every layer it stacks is drawn in it, else the stand-in."""
    def rec(move, view):
        if move == strike and drawn(move):
            return {'anim': move, 'view': view, 'frames': STRIKES[move]}
        return {'anim': STAND_IN, 'view': view, 'frames': ATTACKS[STAND_IN], 'stands': move}
    return [rec(m, v) for m in STRIKES for v in range(5)]


def _weapon(p, move, frame):
    """The strike's weapon frame (world) as the captured right hand holds it."""
    if move == 'cut':   # the clip's hand holds a sword
        return poses.in_hand(p)
    if move == 'stab':
        W = p.world()
        way = poses.root_matrix(p).inverted().to_3x3() @ (W['hand_R'].translation - W['farm_R'].translation)
    else:
        way = Vector(HACK_HAFTS[frame])
    way = tuple(way.normalized())
    return poses.held(p, way, blades=_leading(way, (1.0, 0.0, 0.0)))


def aim(move):
    """Degrees the whole strike is turned so the weapon's far end is straight ahead at the frame it lands: the clip's
    own facing would land the blow off to one side, and a body turned by its wind-up would stand side-on."""
    if move not in _aim:
        p = poses.captured(STRIKE_KEYS.get(move, move), STRIKE_AT[move], 0.0)
        M = _weapon(p, move, STRIKE_AT[move])
        R = poses.root_matrix(p).inverted()
        tip = R @ (M.translation + Vector(M.col[2][:3]).normalized() * AIM_REACH[move])
        _aim[move] = -math.degrees(math.atan2(tip.x, -tip.y))
    return _aim[move]


def strikes_of(layer):
    """The strikes a held layer is drawn in: a short sword's the cut alone, any other its kind's."""
    if layer in CLASS_STRIKES:
        return CLASS_STRIKES[layer]
    return ('cut',) if layer.endswith('_short') else STRIKES_OF.get(layer.split('_')[0], ())


def _twist(p):
    """Degrees the chest is turned left of the body's facing: its shoulders' line in the root's frame."""
    W = p.world()
    sh = poses.root_matrix(p).inverted().to_3x3() @ (W['uarm_L'].translation - W['uarm_R'].translation)
    return math.degrees(math.atan2(sh.y, sh.x))


def strike(move):
    def frame_of(frame, view, yaw):
        keys = STRIKE_KEYS.get(move, move)
        p = poses.captured(keys, frame, yaw + aim(move))
        over = _twist(p) + aim(move)   # from the way the body faces its foe
        if abs(over) > TWIST_MOST:   # the whole body turned back on its feet, so it never shows its back to the foe
            p = poses.captured(keys, frame, yaw + aim(move) - math.copysign(abs(over) - TWIST_MOST, over))
        gear = {'axe': _weapon(p, move, frame), 'fist': {'L': move in ('stab', 'cleave2h'), 'R': True}}
        if move == 'cleave2h':   # the haft slid down through the right fist, the left closed on its foot below it
            way = Vector(gear['axe'].col[2][:3]).normalized()
            gear['axe'].translation = gear['axe'].translation - way * TWO_HANDS
            R = poses.root_matrix(p).inverted()
            poses.grip(p, 'L', tuple(R @ gear['axe'].translation), tuple(R.to_3x3() @ way), (1, 0.3, -0.5))
        return p, gear
    return frame_of


ANIMS = {'thrust': thrust, 'chop': chop, 'swing2h': swing2h, **{m: strike(m) for m in STRIKES}}
poses.ANIMS.update(ANIMS)
poses.OWN.update(ATTACKS)
poses.FISTS.update({a: 'LR' for a in ANIMS})
