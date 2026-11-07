"""Weapons worn on the body: a dagger or a sword at the waist in its sheath, a great sword, a battle axe or a staff on
the back, a bow across the back with its quiver. Each is laid as the Morrowind body's Weapon Sheathing lays it
(src/systems/weaponSheathing.js; the addon's bones, vendor/weapon-sheathing xbase_anim_sh.nif): the one-handers at
the front of the left hip, run back and down past it; the two-handers on the upper back, the grip over the right
shoulder. Morrowind's units are 0.014 m on the forge's body (its pelvis and head joints at 76 and 119 units, the
forge's at 0.97 and 1.57 m), its +Y ahead the forge's -Y and its -X left the forge's +X.

Each piece is rigid on the joint it rides (the pelvis or the chest, gear.py `hang`), so it moves with the body, and is
pushed out until it lies clear of every armour set worn at once (layers.py `envelope`), so no plate or cloth shows
through it. It rides the trunk's part, not a weapon's, so a cloak hung over it is drawn over it (forgeLayers.js
`ordersMeet`). A worn weapon is two layers: sheathed (`sheath_<kind>`, the weapon in its sheath) and drawn (the empty
sheath, `scabbard_<kind>`, or the quiver alone), worn while the weapon is in the hand.

Points and ways are in body space, as poses.py's: the ground under the body, +X its left, -Y ahead, +Z up."""
import numpy as np
from mathutils import Matrix, Vector

import armour
import gear
from body import coords
from rig import rest
from shapes import tube_path

# where each is held: the joint it rides, its grip, the way its business end runs from the grip, its flat's way, and
# the way it is pushed clear of the armour. The hip is the addon's one-handers' bone; the back its two-handers'
HOLDS = {
    'hip': ('pelvis', (0.151, -0.084, 1.112), (0.11, 0.63, -0.77), (0.0, -0.77, -0.63), (1.0, 0.25, 0.0)),
    'back': ('chest', (-0.083, 0.139, 1.506), (0.18, 0.03, -0.98), (0.98, 0.0, 0.18), (0.0, 1.0, 0.0)),
    # an axe or a staff head up behind the right shoulder, as a sword's grip is
    'back_up': ('chest', (-0.06, 0.15, 1.16), (-0.25, 0.02, 0.97), (0.97, 0.0, 0.25), (0.0, 1.0, 0.0)),
    'staff': ('chest', (0.0, 0.15, 1.20), (-0.55, 0.0, 0.83), (0.83, 0.0, 0.55), (0.0, 1.0, 0.0)),
    'bow': ('chest', (0.02, 0.15, 1.25), (0.5, 0.0, 0.87), (-0.87, 0.0, 0.5), (0.0, 1.0, 0.0)),
    'quiver': ('chest', (-0.10, 0.16, 1.24), (-0.22, 0.06, 0.97), (0.97, 0.0, 0.22), (0.0, 1.0, 0.0)),
}
CLEAR = 0.015   # how far a sheath lies off the nearest armour
UNDER = 0.2     # how far behind a worn weapon a cloak may hang and still lie over it (forgeLayers.js `under`): past a
                # quiver's depth, short of a body's

# each kind's sheath: its hold, the scale of its hilt, the length of its sheath from the guard, its girth
SWORDS = {'dagger': ('hip', 0.75, 0.30, 0.014), 'sword': ('hip', 1.0, 0.86, 0.018),
          'greatsword': ('back', 1.2, 1.15, 0.022)}


def frame(hold):
    """A hold's frame: its grip at the origin, its business end up +Z, its flat in the XZ plane."""
    _, at, way, flat, _ = HOLDS[hold]
    z = Vector(way).normalized()
    x = Vector(flat)
    x = (x - x.project(z)).normalized()
    m = Matrix((x, z.cross(x), z)).transposed().to_4x4()
    m.translation = Vector(at)
    return m


def _laid(obs, m):
    for ob in obs:
        ob.data.transform(m)
        ob.data.update()
    return obs


def _scabbard(name, length, girth, A, top):
    """A sheath from the guard down `length`: leather, a metal mouth and a metal chape at its tip, its tip rounded."""
    pts = [(0.0, 0.0, top + length * t) for t in np.linspace(0.0, 1.0, 12)]
    body = tube_path(name, pts, lambda t: girth * (1.0 - 0.35 * t ** 4), A['strap'], n=8)
    mouth = tube_path(f'{name}.mouth', [(0.0, 0.0, top - 0.004), (0.0, 0.0, top + 0.03)], girth * 1.18, A['trim'], n=8)
    chape = tube_path(f'{name}.chape', [(0.0, 0.0, top + length * 0.86), (0.0, 0.0, top + length * 0.99)],
                      girth * 0.98, A['trim'], n=8)
    return [body, mouth, chape]


def _sword(kind, M, A, sheathed):
    """`kind`'s sheath (dagger, sword, great sword) in its hold's frame: the hilt over the mouth if sheathed."""
    import bpy
    import metals
    hold, k, length, girth = SWORDS[kind]
    top = metals.TOPS['Steel'] * k
    obs = _scabbard(f'{"sheath" if sheathed else "scabbard"}_{kind}', length, girth, A, top)
    if sheathed:
        made = gear.build_sword(M)
        hilt = [ob for ob in made if not ob.name.startswith('sword_blade')]
        for ob in made:
            if ob.name.startswith('sword_blade'):   # the blade is in the sheath, unseen
                bpy.data.objects.remove(ob, do_unlink=True)
        _laid(hilt, Matrix.Scale(k, 4))
        obs += hilt
    return hold, obs


def _quiver(M, A):
    """A quiver of leather, a metal rim, five arrows standing out of it, their feathers pale."""
    obs = [tube_path('quiver', [(0.0, 0.0, -0.30), (0.0, 0.0, 0.24)], lambda t: 0.042 + 0.006 * t, A['leather'], n=10),
           tube_path('quiver.rim', [(0.0, 0.0, 0.225), (0.0, 0.0, 0.25)], 0.05, A['trim'], n=10),
           tube_path('quiver.strap', [(-0.044, 0.0, -0.18), (-0.044, 0.0, 0.12)], 0.01, A['strap'], n=6)]
    for k, (x, y) in enumerate(((0.0, 0.0), (0.02, 0.012), (-0.02, 0.01), (0.012, -0.018), (-0.014, -0.016))):
        tip = 0.36 + 0.015 * (k % 2)
        obs.append(tube_path(f'quiver.arrow{k}', [(x, y, 0.0), (x, y, tip)], 0.0045, M['wood'], n=4))
        obs.append(tube_path(f'quiver.fletch{k}', [(x, y, tip - 0.09), (x, y, tip)], 0.011, A['trim'], n=4))
    return obs


def build(M, A):
    """Every worn weapon: {layer: [(object, joint)]}, each object laid in body space where its hold lays it, before it
    is pushed clear (`clear`) and hung on its joint."""
    out = {}
    for kind in SWORDS:
        for sheathed in (True, False):
            hold, obs = _sword(kind, M, A, sheathed)
            out[f'{"sheath" if sheathed else "scabbard"}_{kind}'] = (hold, _laid(obs, frame(hold)))
    out['sheath_axe'] = ('back_up', _laid(gear.build_axe(M), frame('back_up')))
    out['sheath_staff'] = ('staff', _laid(gear.build_staff(M), frame('staff')))
    out['sheath_bow'] = ('bow', _laid(gear.build_bow(M), frame('bow')) + _laid(_quiver(M, A), frame('quiver')))
    out['quiver'] = ('quiver', _laid(_quiver(M, A), frame('quiver')))
    return out


def envelope_points(E):
    """Every point of what `E` wears (layers.py `envelope`, every armour set at once), at rest, in body space."""
    pts = [sk.rest for sk in E.skins[1:]]
    pts += [coords(ob.data) + np.array(rest(j)) for ob, j in E.parts if ob.name.startswith('armour_')]
    return np.concatenate(pts) if pts else np.zeros((0, 3))


def clear(obs, hold, env):
    """Push `obs` out along their hold's way out until every point of them lies `CLEAR` past what is worn there."""
    out = np.array(HOLDS[hold][4], float)
    out /= np.linalg.norm(out)
    mine = np.concatenate([coords(ob.data) for ob in obs])
    need = 0.0
    if len(env):
        for p in mine[:: max(1, len(mine) // 400)]:
            d = env - p
            across = d - np.outer(d @ out, out)
            near = np.linalg.norm(across, axis=1) < 0.03   # what lies in line with this point along the way out
            if near.any():
                need = max(need, float((d[near] @ out).max()) + CLEAR)
    if need > 0.0:
        _laid(obs, Matrix.Translation(Vector(out * need)))
    return need


def hang_all(holder, made, env):
    """Each worn weapon pushed clear of `env` and hung on its joint in `holder`'s parts: {layer: [object]}."""
    layers = {}
    for name, (hold, obs) in made.items():
        clear(obs, hold, env)
        joint = HOLDS[hold][0]
        for ob in obs:
            gear.hang(holder.parts, ob, joint)
        layers[name] = obs
    return layers


def materials_for(M):
    """The worn weapons' materials: a set's leather and trim (armour.py `palette`, iron's: its metal grey, dyed by the
    weapon's metal) beside the body's own wood."""
    return armour.palette('Iron', M)

