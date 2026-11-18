"""On the move: an action played while walking. The action's chest, arms, head and what it holds, over the legs and
hips of the walk that action's weapon walks in, one stride over the action's frames.

The upper body keeps the turn the action gives it in the world: the walk's hips are laid under it and the spine is
turned against them. What the action holds (a weapon, a bow's nock, a crossbow's aim, a spell's spark) moves with the
chest. A blow's crouch and lunge are a standing body's: on the move the legs walk, so the blow is struck from the
stride, at the walk's height, where the body stands.

Each moving animation is its action's name and `walk`: the blows (`over1hwalk`), the bow's shot (`bowshotwalk`, its
legs the bow's own walk), the rifle's, the pistol's and the braced pistols' shots and the reloads (`gunshotwalk`),
and the cast (`castwalk`)."""
from mathutils import Matrix, Vector

import blows
import bowhold  # noqa: F401  the bow's walk, registered in poses
import casting
import gunplay
import poses

# each moving animation: the action it plays and the walk its legs take
WALKS = {**{f'{b}walk': (b, 'walk') for b in blows.BLOWS},
         'bowshotwalk': ('bow', 'bowwalk'), 'castwalk': ('cast', 'walk'),
         'gunshotwalk': ('gunshot', 'gunwalk'), 'gunreloadwalk': ('gunreload', 'gunwalk'),
         'pistolshotwalk': ('pistolshot', 'pistolwalk'), 'pistolreloadwalk': ('pistolreload', 'pistolwalk'),
         'braceshotwalk': ('braceshot', 'bracewalk')}
# the actions' frames, each moving animation as many as its action
FRAMES_OF = {**blows.BLOWS, 'bow': 4, **casting.CAST, **gunplay.RIFLE, **gunplay.PISTOL, **gunplay.BRACE}
MOVES = {name: FRAMES_OF[act] for name, (act, _) in WALKS.items()}
STRIDE = 4   # a walk's frames: one stride over the action
LEGS = tuple(f'{j}_{s}' for s in 'LR' for j in ('thigh', 'shin', 'foot'))


def act_of(anim):
    """The action a moving animation plays, or the animation itself."""
    return WALKS[anim][0] if anim in WALKS else anim


def _turn(p, j):
    """Joint `j`'s local turn as a quaternion, set by IK or keyed."""
    return p.quat[j].copy() if j in p.quat else p.local(j).to_quaternion()


def _carried(T, key, v):
    """What an action holds, moved with the chest by `T`: a matrix or a point whole, a way turned."""
    R = T.to_3x3()
    if isinstance(v, (Matrix, Vector)):
        return T @ v
    if key == 'xbow':   # its stock's place, its aim and its lift, and how it is held
        at, aim, lift, hold = v
        return T @ at, R @ aim, R @ lift, hold
    if key == 'spark':
        M, spark = v
        return T @ M, spark
    return v


def moving(name):
    act, walk = WALKS[name]
    frames = MOVES[name]

    def frame_of(frame, view, yaw):
        p, gear = poses.ANIMS[act](frame, view, yaw)
        w, _ = poses.ANIMS[walk](frame * STRIDE // frames, view, yaw)
        before = p.world()
        p.root_loc = w.root_loc.copy()
        for j in ('pelvis', *LEGS):
            p.quat[j] = _turn(w, j)
        p.quat['spine'] = p.world()['pelvis'].to_quaternion().inverted() @ before['spine'].to_quaternion()
        T = p.world()['spine'] @ before['spine'].inverted()
        return p, {k: _carried(T, k, v) for k, v in gear.items()}
    return frame_of


ANIMS = {name: moving(name) for name in WALKS}
poses.ANIMS.update(ANIMS)
poses.FISTS.update({name: poses.FISTS.get(act, 'LR') for name, (act, _) in WALKS.items()})
