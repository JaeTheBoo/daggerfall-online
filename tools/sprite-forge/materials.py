"""The forge's materials. Patterns read each mesh's rest position, so a scale or a lamella rides its part and never
swims. `TINT` holds the fitted colour of each (fit.py --colour): a factor a channel, laid on every colour it holds."""
import json
import os

import bpy

TINT = {}


def load_tint(path):
    TINT.clear()
    if os.path.exists(path):
        TINT.update(json.load(open(path)))


def tint(m, f):
    """Multiply every colour material `m` holds (its base colour, its ramps' stops) by the factors `f`."""
    def mul(c):
        return (c[0] * f[0], c[1] * f[1], c[2] * f[2], c[3])
    for n in m.node_tree.nodes:
        if n.type == 'BSDF_PRINCIPLED' and not n.inputs['Base Color'].is_linked:
            n.inputs['Base Color'].default_value = mul(n.inputs['Base Color'].default_value)
        if n.type == 'VALTORGB':
            for e in n.color_ramp.elements:
                e.color = mul(e.color)


def _principled(name, rgb, metal=0.0, rough=0.5, spec=0.5):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value = (*rgb, 1)
    b.inputs['Metallic'].default_value = metal
    b.inputs['Roughness'].default_value = rough
    b.inputs['Specular IOR Level'].default_value = spec
    return m, b


def plain(name, rgb, metal=0.0, rough=0.5, spec=0.5):
    return _principled(name, rgb, metal, rough, spec)[0]


def _rest(nt):
    """The mesh's rest position (body.py): a pattern read from it stays put however the mesh is posed."""
    at = nt.nodes.new('ShaderNodeAttribute')
    at.attribute_type = 'GEOMETRY'
    at.attribute_name = 'rest'
    return at.outputs['Vector']


def _coords(m, scale):
    nt = m.node_tree
    mp = nt.nodes.new('ShaderNodeMapping')
    mp.inputs['Scale'].default_value = scale
    nt.links.new(_rest(nt), mp.inputs['Vector'])
    return mp.outputs['Vector']


def chain(name, dark, light, around=11.0, rows=95.0, rough=0.45):
    """Mail: a regular diamond lattice wrapped round the part's own axis (object Z), bright rings on dark gaps.
    `around` is diamonds round the limb, `rows` the lattice's frequency up it (radians a metre)."""
    m, b = _principled(name, light, metal=0.55, rough=rough)
    nt = m.node_tree
    L = nt.links
    xyz = nt.nodes.new('ShaderNodeSeparateXYZ')
    L.new(_rest(nt), xyz.inputs[0])

    def op(kind, a, b_=None, val=None):
        n = nt.nodes.new('ShaderNodeMath')
        n.operation = kind
        L.new(a, n.inputs[0]) if not isinstance(a, float) else n.inputs[0].__setattr__('default_value', a)
        if b_ is not None:
            L.new(b_, n.inputs[1]) if not isinstance(b_, float) else n.inputs[1].__setattr__('default_value', b_)
        return n.outputs[0]
    ang = op('ARCTAN2', xyz.outputs['Y'], xyz.outputs['X'])
    u = op('MULTIPLY', ang, float(around))
    v = op('MULTIPLY', xyz.outputs['Z'], float(rows))
    p1 = op('ABSOLUTE', op('SINE', op('ADD', u, v)))
    p2 = op('ABSOLUTE', op('SINE', op('SUBTRACT', u, v)))
    f = op('MULTIPLY', p1, p2)
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position = 0.12
    ramp.color_ramp.elements[0].color = (*dark, 1)
    ramp.color_ramp.elements[1].position = 0.7
    ramp.color_ramp.elements[1].color = (*light, 1)
    L.new(f, ramp.inputs['Fac'])
    L.new(ramp.outputs['Color'], b.inputs['Base Color'])
    return m


# a horizon reflected in polished metal, by the reflected ray's height: (height from -1 to 1, its light)
HORIZON = ((0.0, 0.02), (0.46, 0.06), (0.5, 1.0), (0.56, 0.25), (1.0, 0.42))


def polish(m, glow=1.0, horizon=HORIZON, floor=0.0):
    """Polished metal's look laid on material `m`: a horizon reflected in it - the ground dark, a bright band at the
    horizon, the sky above - in its own colour, over the lamp's highlight. A face's light then turns with its slope as
    a mirror's does, so plate reads as metal under any lamp. `floor` is the least its reflection takes of each
    channel, so a near-black metal (ebony's) still shows its horizon, as black glass does. Gives back `m`."""
    nt = m.node_tree
    b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    sep = nt.nodes.new('ShaderNodeSeparateXYZ')
    nt.links.new(nt.nodes.new('ShaderNodeTexCoord').outputs['Reflection'], sep.inputs[0])
    up = nt.nodes.new('ShaderNodeMapRange')
    up.inputs['From Min'].default_value = -1.0
    nt.links.new(sep.outputs['Z'], up.inputs['Value'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    nt.links.new(up.outputs['Result'], ramp.inputs['Fac'])
    els = ramp.color_ramp.elements
    for k, (at, v) in enumerate(horizon):
        el = els[k] if k < len(els) else els.new(at)
        el.position, el.color = at, (v, v, v, 1)
    lift = nt.nodes.new('ShaderNodeMix')   # the base colour, each channel at least `floor`
    lift.data_type, lift.blend_type = 'RGBA', 'LIGHTEN'
    lift.inputs['Factor'].default_value = 1.0
    lift.inputs['A'].default_value = (floor, floor, floor, 1)
    base = b.inputs['Base Color']
    if base.links:
        nt.links.new(base.links[0].from_socket, lift.inputs['B'])
    else:
        lift.inputs['B'].default_value = base.default_value
    tint = nt.nodes.new('ShaderNodeMix')
    tint.data_type, tint.blend_type = 'RGBA', 'MULTIPLY'
    tint.inputs['Factor'].default_value = 1.0
    nt.links.new(ramp.outputs['Color'], tint.inputs['A'])
    nt.links.new(lift.outputs['Result'], tint.inputs['B'])
    nt.links.new(tint.outputs['Result'], b.inputs['Emission Color'])
    b.inputs['Emission Strength'].default_value = glow
    return m


def polished(name, rgb, rough=0.28, glow=1.0, metal=1.0, floor=0.0):
    """Polished metal in colour `rgb` (linear): `metal` metallic, its highlight the lamp's, a horizon in it (polish)."""
    return polish(_principled(name, rgb, metal=metal, rough=rough)[0], glow, floor=floor)


def lamellar(name, dark, light, bands=36.0, rough=0.35):
    """Plates in rows: horizontal bands with bright upper rims."""
    m, b = _principled(name, dark, metal=0.9, rough=rough)
    nt = m.node_tree
    vec = _coords(m, (1.0, 1.0, 1.0))
    wave = nt.nodes.new('ShaderNodeTexWave')
    wave.wave_type = 'BANDS'
    wave.bands_direction = 'Z'
    wave.wave_profile = 'SAW'
    wave.inputs['Scale'].default_value = bands / 6.0
    wave.inputs['Distortion'].default_value = 0.0
    nt.links.new(vec, wave.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position = 0.55
    ramp.color_ramp.elements[0].color = (*dark, 1)
    ramp.color_ramp.elements[1].position = 0.95
    ramp.color_ramp.elements[1].color = (*light, 1)
    nt.links.new(wave.outputs['Fac'], ramp.inputs['Fac'])
    nt.links.new(ramp.outputs['Color'], b.inputs['Base Color'])
    bump = nt.nodes.new('ShaderNodeBump')
    bump.inputs['Strength'].default_value = 0.5
    bump.inputs['Distance'].default_value = 0.01
    nt.links.new(wave.outputs['Fac'], bump.inputs['Height'])
    nt.links.new(bump.outputs['Normal'], b.inputs['Normal'])
    return m


def speckle(name, dark, light, scale=30.0, at=0.5, rough=0.4, metal=0.6):
    """Dark worked plate with soft lighter patches: the cuirass's metal."""
    m, b = _principled(name, dark, metal=metal, rough=rough)
    nt = m.node_tree
    vec = _coords(m, (scale, scale, scale))
    nz = nt.nodes.new('ShaderNodeTexNoise')
    nz.inputs['Scale'].default_value = 1.0
    nz.inputs['Detail'].default_value = 1.0
    nt.links.new(vec, nz.inputs['Vector'])
    ramp = nt.nodes.new('ShaderNodeValToRGB')
    ramp.color_ramp.elements[0].position = at
    ramp.color_ramp.elements[0].color = (*dark, 1)
    ramp.color_ramp.elements[1].position = at + 0.15
    ramp.color_ramp.elements[1].color = (*light, 1)
    nt.links.new(nz.outputs['Fac'], ramp.inputs['Fac'])
    nt.links.new(ramp.outputs['Color'], b.inputs['Base Color'])
    return m


def sculpted(name, rgb, scale=18.0, strength=0.55):
    """Glossy dark plate worked in shallow relief: its highlight breaks into patches, as a sculpted cuirass's does."""
    m, b = _principled(name, rgb, metal=0.85, rough=0.25)
    nt = m.node_tree
    vec = _coords(m, (scale, scale, scale))
    nz = nt.nodes.new('ShaderNodeTexNoise')
    nz.inputs['Scale'].default_value = 1.0
    nz.inputs['Detail'].default_value = 2.0
    nt.links.new(vec, nz.inputs['Vector'])
    bump = nt.nodes.new('ShaderNodeBump')
    bump.inputs['Strength'].default_value = strength
    bump.inputs['Distance'].default_value = 0.02
    nt.links.new(nz.outputs['Fac'], bump.inputs['Height'])
    nt.links.new(bump.outputs['Normal'], b.inputs['Normal'])
    return m


def palette():
    """Every material the medium fighters wear, by role, in its fitted colour."""
    mats = _palette()
    for name, f in TINT.items():
        if name in mats:
            tint(mats[name], f)
    return mats


def _palette():
    return {
        'skin': plain('skin', (0.42, 0.13, 0.03), rough=0.9, spec=0.08),
        'silver': plain('silver', (0.62, 0.62, 0.64), metal=0.55, rough=0.32),
        'cuirass': sculpted('cuirass', (0.07, 0.07, 0.075)),
        'mail': chain('mail', (0.015, 0.015, 0.02), (0.30, 0.30, 0.33)),
        'coif': chain('coif', (0.02, 0.02, 0.025), (0.22, 0.22, 0.24), around=14.0, rows=120.0),
        'leather': plain('leather', (0.16, 0.07, 0.025), rough=0.6),
        'cloth': plain('cloth', (0.045, 0.14, 0.015), rough=0.75, spec=0.25),
        'boot': plain('boot', (0.012, 0.17, 0.18), rough=0.4, spec=0.45),
        'tights': plain('tights', (0.012, 0.17, 0.18), rough=0.6, spec=0.35),
        'greenboot': plain('greenboot', (0.05, 0.16, 0.02), rough=0.45, spec=0.45),
        'plate': plain('plate', (0.06, 0.06, 0.065), metal=0.85, rough=0.3),
        'helmet': plain('helmet', (0.22, 0.22, 0.23), metal=0.75, rough=0.35),
        'horn': plain('horn', (0.45, 0.30, 0.14), rough=0.4, spec=0.5),
        'armplate': lamellar('armplate', (0.05, 0.05, 0.055), (0.34, 0.34, 0.37), bands=40.0),
        'leatherboot': plain('leatherboot', (0.20, 0.09, 0.035), rough=0.55, spec=0.3),
        'bracer': plain('bracer', (0.42, 0.42, 0.45), metal=1.0, rough=0.3),
        'blade': plain('blade', (0.32, 0.32, 0.34), metal=1.0, rough=0.3),
        'edge': plain('edge', (0.75, 0.75, 0.78), metal=1.0, rough=0.2),
        # a long flat blade mirrors the dark stage whole, so the sword's is half metal: its diffuse part takes the light
        'steel': plain('steel', (0.46, 0.46, 0.46), metal=0.45, rough=0.35, spec=0.6),
        'haft': plain('haft', (0.07, 0.05, 0.04), rough=0.5),
        'wood': plain('wood', (0.35, 0.17, 0.06), rough=0.5),
        'string': plain('string', (0.75, 0.70, 0.60), rough=0.8),
        'face': plain('face', (0.12, 0.04, 0.012), rough=0.9, spec=0.08),
    }
