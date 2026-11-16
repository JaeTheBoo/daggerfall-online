"""The werewolf (TEXTURE.264): a dark brown wolf-man, silvercrow101's werewolf model (CC BY 4.0, wereprep.py) on the
were-creatures' shared skeleton and moves (were.py, weremodel.py), with red eyes set where its muzzle meets its brow.

Rotations are degrees about a joint's rest axes (+X left, +Y back, +Z up; it faces -Y)."""
import were
import weremodel
from were import CLASS, GRADE_RGB, ref_class  # noqa: F401

EYES = (0.082, -0.478, 1.865)   # the left eye on the model's face, where the brow meets the muzzle
JAW = (-0.4, 1.74)   # the mouth's hinge (y, z): the model's mouth is closed, so nothing hangs on it

CROWN = 1.97   # where its mane starts: the crown between its ears

KIND = weremodel.ModelWere('werewolf', EYES, JAW, CROWN)
SKELETON = KIND.skel


def rest(j):
    return SKELETON.rest(j)


def palette():
    return were.coat((0.09, 0.05, 0.022), (0.1, 0.05, 0.02), (0.42, 0.24, 0.1))


def build(M):
    return KIND.build(M)


ANIMS = KIND.anims()


def pose_for(anim, frame, yaw, adj=None):
    return KIND.pose_for(anim, frame, yaw, adj)


PARAMS = KIND.params()
