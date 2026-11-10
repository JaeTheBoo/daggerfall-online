"""The forge's armour rendered into the paper doll's records (dollarmour.py fits each doll body). Each set is worn by the
forge's body in the fitted pose, its metal in the metal's own colours (the doll lays no dye on a replacement), and each
piece is rendered alone over the whole doll canvas, the body and the bare hands held out so only what lies before them
shows, seen square from the front and lit from the upper left as Daggerfall's doll is. Each of the piece's records is
cut from that canvas at its own box, so it stands where Daggerfall's stands."""
import math
import os

import numpy as np

PLATE = 0.67   # the plate grey a metal's own colour stands for: a brighter grey a brighter metal, all a step under a lit blade's


def _tint_metal(material):
    """Lay the metal's own colour on the set's grey plate, trim and shade (armour.py `palette`: `metal.<set>.<role>`),
    as much brighter or darker as its grey is than plate's, so ebony stays black and daedric a dark red."""
    import bpy
    import metals
    if material not in metals.LOOK:
        return
    rgb = metals._linear(metals.LOOK[material]['metal'])
    for m in bpy.data.materials:
        if not m.name.startswith(f'metal.{material}.') or not m.node_tree:
            continue
        b = m.node_tree.nodes.get('Principled BSDF')
        if b is None:
            continue
        k = b.inputs['Base Color'].default_value[0] / PLATE
        b.inputs['Base Color'].default_value = (min(rgb[0] * k, 1.0), min(rgb[1] * k, 1.0), min(rgb[2] * k, 1.0), 1.0)


# where a forge piece's part is drawn on the doll: Daggerfall's pauldrons carry the upper arm's plates and its greaves
# the belt's and hips', so the cuirass's rerebraces and couters go with the pauldron of their side, its tassets and the
# mail skirt with the greaves
MOVED = {'rere': 'pauldron', 'couter': 'pauldron', 'tasset': 'greaves'}


def _pieces(A, skins):
    """The set's objects by doll piece: the pauldrons split left and right (the forge's L is the body's own left)."""
    by = {}
    for ob in [ob for ob, _ in A.parts] + [c for _, c in A.covers]:
        if not ob.name.startswith('armour_'):
            continue
        bits = ob.name[len('armour_'):].split('.')
        head = bits[0]
        part = bits[1] if len(bits) > 1 else ''
        side = 'L' if part.endswith('_L') or 'L' in bits[1:2] else 'R'
        moved = MOVED.get(part.split('_')[0])
        if moved:
            head = moved
        if head in ('pauldrons', 'pauldron'):
            head = f'pauldron_{side}'
        by.setdefault(head, []).append(ob)
    by.setdefault('greaves', []).extend(sk.ob for sk in skins[1:])   # the mail skirt, worn at the hips
    return by


REGION = {'uarm': 'pauldron', 'farm': 'pauldron', 'clav': 'pauldron', 'hand': 'gauntlets', 'thigh': 'greaves',
          'shin': 'greaves', 'foot': 'boots', 'pelvis': 'greaves', 'root': 'greaves'}   # else the cuirass's


def split_under(sk):
    """The set's under-suit (its mail or leather under the plates) cut into the doll's pieces by the joint each face
    follows most: its sleeves with the pauldron of their side, its hips and legs with the greaves, the rest with the
    cuirass. Each part is its own object, posed as the suit stands. Answers piece -> [object]."""
    import bpy
    import bmesh
    lead = np.asarray(sk.w).argmax(axis=1)
    region = []
    for j in (sk.joints[i] for i in range(len(sk.joints))):
        base, _, side = j.partition('_')
        r = REGION.get(base, 'cuirass')
        region.append(f'pauldron_{side or "R"}' if r == 'pauldron' else r)
    out = {}
    me0 = sk.ob.data
    faces = [tuple(p.vertices) for p in me0.polygons]
    for name in sorted(set(region)):
        keep = [k for k, f in enumerate(faces) if np.bincount([lead[v] for v in f]).argmax() in
                [i for i, r in enumerate(region) if r == name]]
        if not keep:
            continue
        me = me0.copy()
        bm = bmesh.new()
        bm.from_mesh(me)
        bm.faces.ensure_lookup_table()
        drop = set(range(len(bm.faces))) - set(keep)
        bmesh.ops.delete(bm, geom=[bm.faces[k] for k in drop], context='FACES')
        bm.to_mesh(me)
        bm.free()
        ob = bpy.data.objects.new(f'{sk.ob.name}.{name}', me)
        ob.matrix_world = sk.ob.matrix_world
        bpy.context.scene.collection.objects.link(ob)
        out.setdefault(name, []).append(ob)
    sk.ob.hide_render = True
    return out


MARGIN = 16   # texels round the doll's canvas a render also covers: a box may stand past it (a helm over the head)


def _stage(f, samples, margin=0):
    import bpy
    from mathutils import Vector
    import dollarmour as D
    W, H = D.CANVAS[0] + 2 * margin, D.CANVAS[1] + 2 * margin
    k = f['scale']
    cx, cy = f['root'][0] + margin, f['root'][1] + margin
    sc = bpy.context.scene
    cam = bpy.data.objects.new('eye', bpy.data.cameras.new('eye'))
    sc.collection.objects.link(cam)
    cam.data.type = 'ORTHO'
    cam.data.ortho_scale = max(W, H) / k
    cam.location = ((W / 2 - cx) / k, -10.0, (cy - H / 2) / k)
    cam.rotation_euler = (math.radians(90), 0.0, 0.0)
    sc.camera = cam
    for way, energy in (((-0.6, -0.8, 0.7), 5.0), ((0.8, -0.4, -0.2), 1.6)):
        sun = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN'))
        sun.data.energy = energy
        sun.rotation_euler = (-Vector(way)).to_track_quat('-Z', 'Y').to_euler()
        sc.collection.objects.link(sun)
    sc.world = bpy.data.worlds.new('world')
    sc.world.use_nodes = True
    sc.world.node_tree.nodes['Background'].inputs['Color'].default_value = (0.4, 0.4, 0.4, 1)
    sc.render.engine = 'CYCLES'
    sc.cycles.samples = samples
    sc.cycles.filter_width = 0.01
    sc.render.film_transparent = True
    sc.render.resolution_x, sc.render.resolution_y = W, H
    sc.render.resolution_percentage = 100


def _render():
    import bpy
    from PIL import Image
    tmp = os.path.join(os.environ.get('TMPDIR', '/tmp'), f'.dollarmour-{os.getpid()}.png')   # each process its own
    bpy.context.scene.render.filepath = tmp
    bpy.ops.render.render(write_still=True)
    pic = np.array(Image.open(tmp).convert('RGBA'))
    os.remove(tmp)
    pic[..., 3] = np.where(pic[..., 3] > 127, 255, 0)
    pic[pic[..., 3] == 0] = 0
    return pic


def wear(gender, material, f):
    """The fitted body wearing `material`'s set, posed and widened as fitted: (the dressed body, its pieces)."""
    import bpy
    from mathutils import Matrix
    import armour
    import layers
    import rig
    bpy.ops.wm.read_factory_settings(use_empty=True)
    layers.load_body(gender)
    A = layers.Dressed(gender)
    mat, skins = armour.dress(A.M, A.skins[0], A.parts, material, woman=gender == 'female')
    A.skins += skins
    A.covers = armour.gauntlet_hands(A.hands, mat, armour.STYLE[material])
    _tint_metal(material)
    A.place(rig.Pose(rot={j: tuple(v) for j, v in f['rot'].items()}, yaw=f['yaw']), {'fist': {'L': True, 'R': True}})
    by = _pieces(A, skins)
    for piece, obs in split_under(skins[0]).items():
        by.setdefault(piece, []).extend(obs)
    widen = Matrix.Diagonal((f['width'], 1.0, 1.0, 1.0))
    for ob in bpy.context.scene.objects:
        if ob.type == 'MESH':
            ob.matrix_world = widen @ ob.matrix_world
    return A, by


def render_set(A, by, f, samples):
    """Each piece of the worn set over the whole doll canvas: piece -> (H, W, 4) uint8."""
    import bpy
    _stage(f, samples, MARGIN)
    body = [A.skins[0].ob] + [ob for kinds in A.hands.values() for ob in kinds.values()]
    shells = [sk.ob for sk in A.skins[1:4]]   # the face's painted shells: not drawn, the doll has its own head
    for ob in body:
        ob.is_holdout = True
    for ob in shells:
        ob.hide_render = True
    every = [ob for obs in by.values() for ob in obs]
    for ob in bpy.context.scene.objects:   # anything else the body carries (its weapon, its bow) is not drawn
        if ob.type == 'MESH' and ob not in body and ob not in every:
            ob.hide_render = True
    out = {}
    for piece, obs in by.items():
        for ob in every:
            ob.hide_render = ob not in obs
        out[piece] = _render()
    return out


def records_for(piece, material):
    """The doll records `material`'s `piece` is drawn in, and the dye its name carries (None: the bare name). Leather,
    Chain and Silver all go undyed, so where two of them share a record's bare name its owner (`BARE_OWNER`) draws it."""
    import dollarmour as D
    groups = dict(zip(('Leather', 'plate', 'Chain'), D.RECORDS[piece]))
    recs = groups['Leather' if material == 'Leather' else 'Chain' if material == 'Chain' else 'plate']
    dye = None if material in D.UNDYED else material
    if dye is not None:
        return recs, dye
    bare = {'Leather': groups['Leather'], 'Chain': groups['Chain'], 'Silver': groups['plate']}
    owner = D.BARE_OWNER.get(piece)
    keep = tuple(r for r in recs if material == owner or not any(r in bare[o] for o in bare if o != material))
    return keep, dye


def file_name(archive, record, dye):
    return f'{archive}_{record}-0.png' if dye is None else f'{archive}_{record}-0_{dye}.png'


def render_all(out, ref, spec, keys, sets, samples, shields=True):
    import bpy  # noqa: F401 - Blender's own modules (mathutils) come with it
    import armour
    import stage
    import dollarmour as D
    os.makedirs(out, exist_ok=True)
    if shields and not sets:
        render_shields(out, ref, keys, samples)
    for key in keys:
        gender, morph = key.split(':')
        archive = D.FIRST[gender] + int(morph)
        recs = ref[str(archive)]
        f = spec[key]
        for material in sets or armour.MATERIALS:
            A, by = wear(gender, material, f)
            pics = render_set(A, by, f, samples)
            for piece, pic in pics.items():
                if piece not in D.RECORDS:
                    continue
                todo, dye = records_for(piece, material)
                for rec in todo:
                    r = recs[str(rec)]
                    x0, y0 = r['offset']['x'] - D.ORIGIN[0] + MARGIN, r['offset']['y'] - D.ORIGIN[1] + MARGIN
                    cut = pic[y0:y0 + r['height'], x0:x0 + r['width']]
                    if not cut[..., 3].any():
                        continue
                    path = os.path.join(out, file_name(archive, rec, dye))
                    stage.write_png(path, np.ascontiguousarray(cut))
                    print(path, flush=True)


SHIELDS = (('buckler', 33), ('round', 34), ('kite', 35), ('tower', 36))
SHIELD_METALS = ('Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric')
TURNS = (-45.0, -30.0, -15.0, 0.0, 15.0, 30.0)   # the turns a shield is tried at, about its up


def shield_picture(kind, metal, rec, turn, samples):
    """`metal`'s `kind` of shield in a doll record: its face toward the viewer turned `turn` degrees about its up, as
    tall as the record's own shield and stood at its middle, its metal in its own colours."""
    import bpy
    from mathutils import Matrix
    import armour
    import materials
    import shields3p
    bpy.ops.wm.read_factory_settings(use_empty=True)
    M = materials.palette()
    obs = shields3p.build(kind, metal, M, armour.palette(metal, M))
    _tint_metal(metal)
    turn_m = Matrix.Rotation(math.radians(turn), 4, 'Z')
    for ob in obs:
        ob.matrix_world = turn_m @ ob.matrix_world
    pts = []
    for ob in obs:
        mw = np.array(ob.matrix_world)
        v = np.array([tuple(p.co) for p in ob.data.vertices], dtype=np.float64)
        pts.append(v @ mw[:3, :3].T + mw[:3, 3])
    pts = np.concatenate(pts)
    ys, xs = np.nonzero(np.array([[c != '0' for c in row] for row in rec['rows']], dtype=bool))
    k = float(ys.max() - ys.min() + 1) / float(pts[:, 2].max() - pts[:, 2].min())
    cx = (xs.min() + xs.max() + 1) / 2
    cy = (ys.min() + ys.max() + 1) / 2
    mx = (pts[:, 0].min() + pts[:, 0].max()) / 2
    mz = (pts[:, 2].min() + pts[:, 2].max()) / 2
    f = {'scale': k, 'root': [cx - mx * k, cy + mz * k]}
    w, h = rec['width'], rec['height']
    import dollarmour as D
    keep = D.CANVAS
    D.CANVAS = (w, h)
    try:
        _stage(f, samples)
    finally:
        D.CANVAS = keep
    return _render()[:h, :w]


def render_shields(out, ref, keys, samples):
    """Every shield kind in every metal in every body's doll records, each turned as the record's best fits."""
    import stage
    import dollarmour as D
    for key in keys:
        gender, morph = key.split(':')
        archive = D.FIRST[gender] + int(morph)
        for kind, record in SHIELDS:
            rec = ref[str(archive)][str(record)]
            want = np.array([[c != '0' for c in row] for row in rec['rows']], dtype=bool)
            best = max(TURNS, key=lambda t: _overlap(shield_picture(kind, 'Steel', rec, t, 8)[..., 3] > 0, want))
            for metal in SHIELD_METALS:
                pic = shield_picture(kind, metal, rec, best, samples)
                path = os.path.join(out, file_name(archive, record, None if metal in D.UNDYED else metal))
                stage.write_png(path, pic)
                print(path, flush=True)


def _overlap(a, b):
    return (a & b).sum() / max(1, (a | b).sum())
