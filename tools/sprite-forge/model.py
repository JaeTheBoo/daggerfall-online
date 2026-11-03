"""The medium fighters: an organic body (body.py) dressed in layers over it. The man ('medium') wears a silver helm and
pauldrons over a mail coif, a muscled cuirass, mail legs, a loincloth, cuffed boots and bracers. The woman
('medium_f') wears a horned helm, the silver pauldrons, a dark bodice open at the bust, teal leggings with dark plates
over the thighs, green boots, bracers and a plate at the small of her back; she wears no hood, only mail at her neck.
The guard ('guard') is the man in plate sleeves from shoulder to wrist, mail to the boots with no loincloth or belt,
and brown leather boots. The archer ('archer') is the man bare to the waist and the knee: a dark helm, bracers, the
belt and loincloth and the cuffed boots. The fighters and the guard carry a double-bit war axe, the archer a long
sword (build_weapon); all but the guard a long bow too. The woman archer ('archer_f') wears a green top open at the
bust, teal panels at the hips, dark plates over her bare thighs, green boots, bracers and a grey pointed helm
closed round the back of her head.

`build_body` answers the rigid parts as (object, joint), the skinned parts (body.Skinned), and each hand's open and
closed meshes. Weapons are built in their own frame: the grip at the origin, the haft (or the bow's riser) along +Z."""
import math

import numpy as np
from mathutils import Matrix, Vector

import anatomy
from body import blob, bone, face_materials, rest_attr
from rig import arm_z, rest
from shapes import ellipsoid, loft, plate, sheet, tube_path


def _hang(parts, ob, joint):
    ob.data.transform(Matrix.Translation(-rest(joint)))
    rest_attr(ob.data)
    parts.append((ob, joint))


def _mirror(fn):
    for s, x in (('L', 1.0), ('R', -1.0)):
        fn(s, x)


def _rigid(name, me, mat):
    import bpy
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    me.materials.append(mat)
    return ob


BRACER = (arm_z(0.972), arm_z(1.163))   # the arm's faces between these heights are its bracer


# the four fingers, index first: across the palm (toward the thumb +), each knuckle's depth below the wrist joint,
# the finger's length and radius; each finger's three bones as shares of its length
FINGERS = [(0.03, 0.093, 0.074, 0.0106), (0.0105, 0.096, 0.082, 0.0109), (-0.009, 0.093, 0.077, 0.0102),
           (-0.0265, 0.086, 0.060, 0.0092)]
PHALANX = (0.46, 0.30, 0.24)
GRIP_AT = 0.075   # wrist joint to the held haft's centre (poses.py FIST)


def _hand(x, closed):
    """A hand's blobs about its wrist joint: the palm faces the thigh, the thumb comes off its front, the four fingers
    lie front to back, the index foremost. Open, each finger's three bones curl a little toward the palm, the little
    finger most. Closed, each wraps the haft's circle at the grip, its tip pressed back into the palm, and the thumb
    crosses them outside."""
    s = 1.0 if x > 0 else -1.0
    J = rest('hand_L' if x > 0 else 'hand_R')

    def P(o, f, d):   # o out of the hand's back, f toward the thumb, d down the hand, from the wrist joint
        return tuple(J + Vector((o * s, -f, -d)))
    parts = [blob(P(0.0, 0.001, 0.004), (0.02, 0.027, 0.033)),        # the wrist, run up into the forearm
             blob(P(0.003, 0.003, 0.042), (0.016, 0.034, 0.028)),     # the palm's heel
             blob(P(-0.007, -0.025, 0.054), (0.01, 0.012, 0.028)),    # its outer pad
             blob(P(-0.006, 0.025, 0.046), (0.013, 0.015, 0.023))]    # the thumb's pad
    if not closed:
        parts += [blob(P(0.002, 0.002, 0.08), (0.0135, 0.041, 0.022)),    # the knuckles' row
                  blob(P(-0.001, 0.002, 0.096), (0.0105, 0.036, 0.01))]   # the web between the fingers
        for i, (f, d, length, r) in enumerate(FINGERS):
            splay, flex = (1.5 - i) * 0.05, (12 + 4 * i, 22 + 4 * i, 14)
            o, ang = 0.002, 0.0
            for k, share in enumerate(PHALANX):
                ang += math.radians(flex[k])
                n = length * share
                o2, d2, f2 = o - n * math.sin(ang), d + n * math.cos(ang), f + n * splay * math.cos(ang)
                parts.append(bone(P(o, f, d), P(o2, f2, d2), r * (1 - 0.08 * k), 0.35, 0.3 if k < 2 else 0.05))
                o, d, f = o2, d2, f2
        thumb = [P(-0.004, 0.022, 0.03), P(-0.014, 0.046, 0.058), P(-0.02, 0.058, 0.084), P(-0.024, 0.063, 0.104)]
    else:
        parts.append(blob(P(0.022, 0.002, 0.07), (0.013, 0.041, 0.024)))   # the palm against the haft
        wrap = 0.0275
        for f, d, length, r in FINGERS:
            pts = [(0.019, GRIP_AT + 0.019 + (d - 0.093) * 0.4)]
            pts += [(wrap * math.cos(math.radians(a)), GRIP_AT + wrap * math.sin(math.radians(a))) for a in (118, 192, 250)]
            parts.append(blob(P(0.024, f, pts[0][1] - 0.002), (0.012, r * 1.05, 0.012)))   # the knuckle
            for k in range(3):
                (o1, d1), (o2, d2) = pts[k], pts[k + 1]
                parts.append(bone(P(o1, f, d1), P(o2, f, d2), r * (1 - 0.08 * k), 0.3, 0.3 if k < 2 else 0.05))
        thumb = [P(-0.002, 0.024, 0.03), P(-0.016, 0.044, 0.054), P(-0.036, 0.036, 0.072), P(-0.04, 0.015, 0.083)]
    for k, r in enumerate((0.0128, 0.0112, 0.0102)):
        parts.append(bone(thumb[k], thumb[k + 1], r, 0.3, 0.3 if k < 2 else 0.05))
    return parts


# the armour over the naked body: each layer the body's own surface over a region, pushed out this far (metres)
CUIRASS = 0.018
COIF = 0.008
MAIL_HIPS, MAIL_LEGS = 0.015, 0.024   # the mail hangs looser round the legs
BRACER_PUSH = 0.007
FACE_Z = 1.55   # the head's skin above this is the face's material, shadowed under the helm
HOOD_Z, FACE_Y = 1.47, -0.055   # the woman archer's helm closes over her head behind FACE_Y, down to HOOD_Z
# the heights at rest where the layers end: the cuirass's top and bottom, the coif's foot, the mail's waist and the
# boot's cuff, each with a ring of overlap, and the bracer's band
CUIRASS_Z, COIF_Z, MAIL_Z, CUFF_Z = (1.09, 1.475), 1.465, 1.105, (0.39, 0.40, 0.41)


OUTFITS = ('medium', 'medium_f', 'guard', 'archer', 'archer_f', 'naked')
TOP_Z = (0.95, 1.44)   # the woman archer's top: from her hips to under her bare shoulders
ARM_PLATE = 0.009   # the guard's sleeves of plate
# the woman's layers: the bodice from the crotch to the collar, over the legs' tops to TIGHTS_Z[1]; the leggings from
# the boots' cuff to TIGHTS_Z[0]; the plates over the thighs' fronts between THIGH_PLATE_Z
BODICE, TIGHTS, THIGH_PLATE = 0.012, 0.006, 0.016
TIGHTS_Z, THIGH_PLATE_Z = (0.95, 0.97), (0.62, 0.92)


def build_body(M, outfit='medium'):
    """The fighter: (rigid parts, skinned parts, hands {side: {'open': ob, 'fist': ob}}). The skinned parts are the
    naked body (anatomy.py) and, dressed, the armour laid over it as layers of its own surface."""
    cuts = (*CUIRASS_Z, COIF_Z, MAIL_Z, *CUFF_Z, *BRACER, BRACER[0] + 0.01, BRACER[1] - 0.01)
    if outfit == 'medium_f':
        cuts = (CUIRASS_Z[1], COIF_Z, *TIGHTS_Z, *THIGH_PLATE_Z, *CUFF_Z, *BRACER, BRACER[0] + 0.01, BRACER[1] - 0.01)
    if outfit == 'archer_f':
        cuts = (*TOP_Z, *THIGH_PLATE_Z, *CUFF_Z, *BRACER, BRACER[0] + 0.01, BRACER[1] - 0.01)
    guard, bare = outfit == 'guard', outfit == 'archer'
    if guard:
        cuts = (*CUIRASS_Z, COIF_Z, MAIL_Z, *CUFF_Z, BRACER[0], BRACER[0] + 0.01)
    if bare:
        cuts = (*CUFF_Z, *BRACER, BRACER[0] + 0.01, BRACER[1] - 0.01)
    body, parts, hands = anatomy.build(M, _hand, _rigid, _hang, () if outfit == 'naked' else cuts)
    if outfit == 'naked':
        return parts, [body], hands
    if outfit == 'medium_f':
        return _medium_f(M, body, parts, hands)
    if outfit == 'archer_f':
        return _archer_f(M, body, parts, hands)
    body.me.materials.append(M['face'])
    face_materials(body.me, lambda c: 1 if c[2] > FACE_Z else 0)
    skins = [body]
    piece = np.array(anatomy.PIECES)[np.argmax(body.alpha, axis=1)]
    z = body.rest[:, 2]
    torso, leg = piece == 'torso', np.char.startswith(piece, 'leg_')
    arm = np.char.startswith(piece, 'arm_')

    def layer(name, mat, mask, push):
        sub = body.alpha[mask]

        def axis(p):   # the limb's own axis under the mail's lattice, blended where pieces meet
            return sum((sub[:, k:k + 1] * ax(p) for k, ax in enumerate(body.axes) if ax is not None), 0.0 * p)
        skins.append(body.shell(name, mat, mask, push, axis=axis))
    # the layers overlap a ring where they meet, so no skin shows between them
    def band(lo, hi):   # the vertices on the cuts count as inside
        return (z > lo - 1e-5) & (z < hi + 1e-5)
    if not bare:
        layer('cuirass', M['cuirass'], torso & band(*CUIRASS_Z), CUIRASS)
        layer('coif_neck', M['coif'], torso & band(COIF_Z, 9), COIF)
        layer('mail', M['mail'], (torso & band(0, MAIL_Z)) | (leg & band(CUFF_Z[1], 9)),
              np.where(leg, MAIL_LEGS, MAIL_HIPS))
    # the skin under the layers and the boots goes; a margin of it stays under each layer's edge
    under = torso | (leg & ~band(*CUFF_Z[::2])) | np.char.startswith(piece, 'barefoot_')
    if bare:   # only the boots hide him
        under = (leg & band(0, CUFF_Z[0])) | np.char.startswith(piece, 'barefoot_')
    if guard:   # plate from the wrist to the shoulder, under the pauldron
        layer('arm_plate', M['armplate'], arm & band(BRACER[0], 9), ARM_PLATE)
        under |= arm & band(BRACER[0] + 0.01, 9) & ~band(BRACER[0] + 0.01, BRACER[0] + 0.01)
    else:
        layer('bracers', M['bracer'], arm & band(*BRACER), BRACER_PUSH)
        under |= arm & band(BRACER[0] + 0.01, BRACER[1] - 0.01) & ~band(BRACER[0] + 0.01, BRACER[0] + 0.01) \
            & ~band(BRACER[1] - 0.01, BRACER[1] - 0.01)
    body.cut(~under)

    _boots(M, parts, M['leatherboot' if guard else 'boot'])

    # head: the mail coif over the body's own head (none on the archer), the helm with its nasal and cheek guards
    if not bare:
        _hang(parts, loft('coif', (0, -0.025, 1.72), (0, -0.02, 1.47), [
            (0.0, 0.10, 0.10, 0, 0.018), (0.25, 0.108, 0.112, 0, 0.022), (0.55, 0.10, 0.10, 0, 0.03),
            (0.8, 0.088, 0.088, 0, 0.026), (1.0, 0.075, 0.075, 0, 0.02)],
            M['coif'], cap=(True, False)), 'head')
    _pointed_helm(parts, M['plate'] if bare else M['silver'])   # the archer's helm is dark

    # shoulders and waist: the pauldrons hugging the shoulder, a silver rim under the collar, belt and loincloth
    if not bare:
        _hang(parts, loft('collar', (0, 0, 1.415), (0, 0, 1.44), [(0, 0.215, 0.13, 0, -0.002),
                                                                (1, 0.212, 0.128, 0, -0.004)],
                          M['silver'], subsurf=1, cap=(False, False)), 'chest')
        _pauldrons(M, parts)
    if guard:
        return parts, skins, hands
    _hang(parts, loft('belt', (0, 0, 1.10), (0, 0, 1.15), [(0, 0.182, 0.125, 0, 0.0), (1, 0.18, 0.124, 0, 0.0)],
                      M['leather'], subsurf=1, cap=(False, False)), 'pelvis')
    _loincloth(parts, M['cloth'])
    return parts, skins, hands


def _pointed_helm(parts, metal, guards=None):
    """The classic fighter's helm: its dome drawn in toward the crown, with a nasal and cheek guards (of `guards`, if
    given, else of the dome's metal)."""
    guards = guards or metal
    _hang(parts, ellipsoid('helm', (0, -0.04, 1.645), (0.108, 0.13, 0.188), metal, z_cut=1.66,
                           subsurf=2, tilt_x=-14, squash=lambda v: Vector((v.x * (1 - 0.32 * max(v.z, 0) ** 2),
                                                                          v.y * (1 - 0.32 * max(v.z, 0) ** 2), v.z))),
          'head')
    _hang(parts, plate('nasal', [(-0.013, 1.71), (0.013, 1.71), (0.009, 1.625), (-0.009, 1.625)], 0.01,
                       guards, 'XZ', (0, -0.165, 0)), 'head')
    _mirror(lambda s, x: _hang(parts, plate(f'cheek_{s}', [(-0.108, 1.668), (-0.04, 1.668), (-0.045, 1.608),
                                                          (-0.078, 1.59), (-0.1, 1.615)], 0.008,
                                            guards, 'YZ', (0.094 * x, 0, 0)), 'head'))


LOIN = ((1.135, 0.085, 0.128), (0.99, 0.075, 0.122), (0.84, 0.07, 0.126), (0.69, 0.064, 0.134))   # (height, half, depth)
# the woman archer's: from under her top, the front panel to below the knee, the back one broad over her hips
LOIN_F = {'front': ((0.97, 0.08, 0.118), (0.84, 0.074, 0.12), (0.69, 0.068, 0.126), (0.55, 0.062, 0.132)),
          'back': ((0.97, 0.12, 0.13), (0.91, 0.13, 0.15), (0.85, 0.12, 0.15), (0.79, 0.09, 0.14))}


def _loincloth(parts, mat, rows_at=LOIN):
    """Front and back panels wrapping the hips: each row an arc, its edges drawn in toward the body. `rows_at` is one
    list of rows for both panels, or one a panel."""
    for side, y in (('front', -1.0), ('back', 1.0)):
        rows = []
        for z, half, depth in (rows_at[side] if isinstance(rows_at, dict) else rows_at):
            d = depth if y < 0 else depth + 0.04
            rows.append([(u * half, (d + 0.004 - 0.04 * u * u) * y, z) for u in (-1.0, -0.5, 0.0, 0.5, 1.0)])
        _hang(parts, sheet(f'loin_{side}', rows, mat, thickness=0.006), 'pelvis')


def _boots(M, parts, mat):
    def limb(s, x):
        # the boot: its turned-down cuff, a shaft to the ankle, the foot
        _hang(parts, loft(f'cuff_{s}', (0.106 * x, 0.0, 0.47), (0.107 * x, 0.002, 0.40), [
            (0.0, 0.098, 0.1), (0.4, 0.104, 0.106), (1.0, 0.088, 0.09)], mat, subsurf=1), f'shin_{s}')
        _hang(parts, loft(f'boot_{s}', (0.107 * x, 0.002, 0.42), (0.11 * x, 0.012, 0.06), [
            (0.0, 0.08, 0.084), (0.3, 0.076, 0.082), (0.7, 0.064, 0.068), (1.0, 0.06, 0.064)], mat), f'shin_{s}')
        _hang(parts, loft(f'foot_{s}', (0.11 * x, 0.06, 0.055), (0.115 * x, -0.20, 0.036), [
            (0.0, 0.056, 0.054), (0.3, 0.064, 0.058), (0.8, 0.058, 0.04), (1.0, 0.038, 0.026)], mat), f'foot_{s}')
    _mirror(limb)


def _pauldrons(M, parts):
    _mirror(lambda s, x: _hang(parts, ellipsoid(f'pauldron_{s}', (0.19 * x, 0.0, 1.46), (0.14, 0.135, 0.105),
                                                M['silver'], z_cut=1.45, subsurf=2, tilt_y=28 * x, tilt_x=8),
                               f'clav_{s}'))


def _medium_f(M, body, parts, hands):
    """The woman's medium armour over her body (see the module's note). Her helm leaves her face open, so her face is
    skin as Daggerfall shows it, not the man's shadow under his helm."""
    skins = [body]
    piece = np.array(anatomy.PIECES)[np.argmax(body.alpha, axis=1)]
    x, y, z = body.rest[:, 0], body.rest[:, 1], body.rest[:, 2]
    torso, leg = piece == 'torso', np.char.startswith(piece, 'leg_')
    arm = np.char.startswith(piece, 'arm_')

    def band(lo, hi):   # the vertices on the cuts count as inside
        return (z > lo - 1e-5) & (z < hi + 1e-5)
    # the bodice's neck opens in a V down to the bust, where her skin shows
    vee = torso & (y < -0.02) & (z > 1.30) & (np.abs(x) < 0.55 * (z - 1.30) + 0.01)
    # a thigh's front: the two-thirds of its round facing forward of its own axis
    side = np.sign(x)
    dx, dy = x - 0.105 * side, y
    front = dy < -0.35 * np.hypot(dx, dy)
    skins.append(body.shell('bodice', M['cuirass'], (torso & band(0, CUIRASS_Z[1]) & ~vee) | (leg & band(TIGHTS_Z[0], 9)),
                            BODICE))
    skins.append(body.shell('coif_neck', M['coif'], torso & band(COIF_Z, 9), COIF))
    skins.append(body.shell('tights', M['tights'], leg & band(CUFF_Z[1], TIGHTS_Z[1]), TIGHTS))
    skins.append(body.shell('thigh_plates', M['plate'], leg & band(*THIGH_PLATE_Z) & front, THIGH_PLATE))
    skins.append(body.shell('bracers', M['bracer'], arm & band(*BRACER), BRACER_PUSH))
    under = (torso & ~vee) | (leg & ~band(*CUFF_Z[::2])) | np.char.startswith(piece, 'barefoot_')
    under |= arm & band(BRACER[0] + 0.01, BRACER[1] - 0.01) & ~band(BRACER[0] + 0.01, BRACER[0] + 0.01) \
        & ~band(BRACER[1] - 0.01, BRACER[1] - 0.01)
    body.cut(~under)
    _boots(M, parts, M['greenboot'])
    # head: no hood, only mail at the neck (above); the dark helm open at the face, its two horns curving up and forward
    _hang(parts, ellipsoid('helm', (0, -0.04, 1.65), (0.112, 0.134, 0.17), M['plate'], z_cut=1.66, subsurf=2,
                           tilt_x=-14), 'head')
    # each horn sweeps out from the helm's crown, then up, its tip hooked forward
    _mirror(lambda s, x: _hang(parts, tube_path(f'horn_{s}', [
        (0.08 * x, -0.01, 1.745), (0.15 * x, -0.02, 1.77), (0.172 * x, -0.04, 1.83), (0.15 * x, -0.085, 1.875),
        (0.115 * x, -0.115, 1.885)], lambda t: 0.022 * (1 - t) + 0.004, M['horn'], n=8), 'head'))
    _pauldrons(M, parts)
    # the plate at the small of her back
    _hang(parts, plate('back_plate', [(-0.07, 1.10), (0.07, 1.10), (0.05, 0.92), (-0.05, 0.92)], 0.01,
                       M['silver'], 'XZ', (0, 0.135, 0)), 'pelvis')
    return parts, skins, hands


def _archer_f(M, body, parts, hands):
    """The woman archer (see the module's note): bare-armed and bare-thighed, her face shadowed under the helm."""
    body.me.materials.append(M['face'])
    body.me.materials.append(M['plate'])
    # her helm closes round the back and sides of her head to the neck: there the head is the helm's dark metal
    face_materials(body.me, lambda c: 2 if c[2] > HOOD_Z and c[1] > FACE_Y else 1 if c[2] > FACE_Z else 0)
    skins = [body]
    piece = np.array(anatomy.PIECES)[np.argmax(body.alpha, axis=1)]
    x, y, z = body.rest[:, 0], body.rest[:, 1], body.rest[:, 2]
    torso, leg = piece == 'torso', np.char.startswith(piece, 'leg_')
    arm = np.char.startswith(piece, 'arm_')

    def band(lo, hi):   # the vertices on the cuts count as inside
        return (z > lo - 1e-5) & (z < hi + 1e-5)
    vee = torso & (y < -0.02) & (z > 1.30) & (np.abs(x) < 0.55 * (z - 1.30) + 0.01)
    side = np.sign(x)
    dx, dy = x - 0.105 * side, y
    front = dy < -0.35 * np.hypot(dx, dy)
    skins.append(body.shell('top', M['cloth'], torso & band(*TOP_Z) & ~vee, BODICE))
    skins.append(body.shell('thigh_plates', M['plate'], leg & band(*THIGH_PLATE_Z) & front, THIGH_PLATE))
    skins.append(body.shell('bracers', M['bracer'], arm & band(*BRACER), BRACER_PUSH))
    under = (torso & band(TOP_Z[0] + 0.01, TOP_Z[1] - 0.01) & ~vee) | (leg & band(0, CUFF_Z[0]))
    under |= np.char.startswith(piece, 'barefoot_')
    under |= arm & band(BRACER[0] + 0.01, BRACER[1] - 0.01) & ~band(BRACER[0] + 0.01, BRACER[0] + 0.01) \
        & ~band(BRACER[1] - 0.01, BRACER[1] - 0.01)
    body.cut(~under)
    _boots(M, parts, M['greenboot'])
    _pointed_helm(parts, M['helmet'], M['plate'])
    _loincloth(parts, M['tights'], LOIN_F)
    return parts, skins, hands


def build_weapon(M, kind):
    """The weapon a spec names ('axe', 'sword'), in the axe's frame: grip at the origin, the business end up +Z."""
    return {'axe': build_axe, 'sword': build_sword}[kind](M)


SWORD_TIP = 1.02   # grip to the blade's point


def build_sword(M):
    """The long sword in the axe's frame: the right fist's grip at the origin under the guard, the blade up +Z and
    flat in the XZ plane, the hilt long enough below for the left fist."""
    obs = [tube_path('sword_hilt', [(0, 0, -0.17), (0, 0, 0.02)], 0.016, M['haft'])]
    obs.append(loft('sword_pommel', (0, 0, -0.205), (0, 0, -0.165), [(0, 0.022, 0.022), (0.5, 0.03, 0.03),
                                                                    (1, 0.022, 0.022)], M['blade'], subsurf=1))
    obs.append(plate('sword_guard', [(-0.1, 0.02), (0.1, 0.02), (0.1, 0.045), (-0.1, 0.045)], 0.022, M['blade'], 'XZ'))
    obs.append(plate('sword_blade', [(-0.026, 0.045), (0.026, 0.045), (0.02, 0.88), (0.0, SWORD_TIP), (-0.02, 0.88)],
                     0.008, M['steel'], 'XZ'))
    return obs


def build_axe(M):
    """The war axe in its own frame: grip at the origin, haft up +Z, blades in the XZ plane."""
    obs = [tube_path('axe_haft', [(0, 0, -0.12), (0, 0, 0.4), (0, 0, 0.80)], 0.019, M['haft'])]
    obs.append(loft('axe_socket', (0, 0, 0.48), (0, 0, 0.77), [(0, 0.03, 0.03), (1, 0.03, 0.03)],
                    M['blade'], subsurf=0))
    for x in (1.0, -1.0):
        pts = [(0.025, 0.51), (0.07, 0.54), (0.135, 0.475), (0.195, 0.495), (0.215, 0.62), (0.195, 0.745),
               (0.135, 0.765), (0.07, 0.70), (0.025, 0.73)]
        obs.append(plate('axe_blade', [(a * x, b) for a, b in pts], 0.02, M['blade'], 'XZ'))
        obs.append(plate('axe_edge', [(a * x, b) for a, b in
                                      ((0.19, 0.492), (0.222, 0.62), (0.19, 0.748), (0.205, 0.62))],
                         0.022, M['edge'], 'XZ'))
    obs.append(plate('axe_spike', [(-0.022, 0.77), (0.022, 0.77), (0.0, 0.92)], 0.02, M['blade'], 'XZ'))
    return obs


BOW_HALF = 0.66   # the length of each limb, grip to tip
BOW_ARC = 0.336   # radians each braced limb's tip turns from straight: the tips 0.11 m behind the grip


def build_bow(M):
    """The long bow in its own frame: the left-hand grip at the origin, limbs along +-Z, its back toward -Y. It is
    made straight; shape.py bends it, braced and as far as it is drawn, and lays on its fitted size."""
    pts = [(0, 0, i * BOW_HALF / 12) for i in range(-12, 13)]
    return [tube_path('bow', pts, lambda t: 0.011 + 0.007 * (1 - abs(2 * t - 1)), M['wood'], n=6)]


def bow_tips(draw=0.0):
    import shape
    return tuple(Vector(shape.bow_point((0, 0, z), draw=draw)) for z in (BOW_HALF, -BOW_HALF))


def string_mesh(M, a, nock, b):
    return tube_path('bowstring', [a, nock, b], 0.003, M['string'], n=4, subsurf=0)


def arrow_mesh(M, nock, tip):
    return tube_path('arrow', [nock, tip], 0.005, M['wood'], n=4, subsurf=0)

