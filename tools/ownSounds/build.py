#!/usr/bin/env python3
"""The game's own sounds, cut from public-domain recordings (the owner approved each by ear).

Fetches every pack in sources.json into a cache, cuts each clip the sound mods ask for by name - Immersive Footsteps,
Better Ambience, Windfall, Come Sail Away's oar - at the rate and length the game plays it, and writes
vendor/cc0-sounds/clips/<mod>/<name>.mp3 (the rain loop a WAV, so it loops without a gap) and clips.json. Each clip
peaks at -1 dBFS here; the game sets its level when it decodes it (src/audio/recordedClips.js).

usage: python3 -I tools/ownSounds/build.py [--cache DIR]   (needs numpy and ffmpeg, 7z for .7z packs)"""
import argparse, json, os, subprocess, sys, urllib.parse, urllib.request
import numpy as np

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
OUT = os.path.join(ROOT, 'vendor', 'cc0-sounds')
SR = 44100
args = argparse.ArgumentParser()
args.add_argument('--cache', default=os.path.join(ROOT, '.cache', 'own-sounds'))
CACHE = os.path.abspath(args.parse_args().cache)
SOURCES = json.load(open(os.path.join(os.path.dirname(__file__), 'sources.json')))['packs']


# ---------------------------------------------------------------- the packs
def fetch():
    for p in SOURCES:
        names = p.get('files') or [urllib.parse.unquote(os.path.basename(p['url']))]
        for n in names:
            url = p['url'] + urllib.parse.quote(n) if p.get('files') else p['url']
            dest = os.path.join(CACHE, 'dl', p['dir'], n)
            if not os.path.exists(dest):
                os.makedirs(os.path.dirname(dest), exist_ok=True)
                print('fetch', url)
                urllib.request.urlretrieve(url, dest)
            if p.get('archive') and not os.path.isdir(os.path.join(CACHE, 'x', p['dir'])):
                x = os.path.join(CACHE, 'x', p['dir'])
                os.makedirs(x)
                cmd = ['unzip', '-q', '-o', dest, '-d', x] if dest.endswith('.zip') else ['7z', 'x', '-y', f'-o{x}', dest]
                subprocess.run(cmd, check=True, capture_output=True)


# ---------------------------------------------------------------- cutting
def load(p, af=None, sr=SR):
    cmd = ['ffmpeg', '-nostdin', '-v', 'error', '-i', os.path.join(CACHE, p)] + (['-af', af] if af else [])
    b = subprocess.run(cmd + ['-ac', '1', '-ar', str(sr), '-f', 'f32le', '-'], capture_output=True, check=True).stdout
    return np.frombuffer(b, np.float32).copy()


def env_db(x, fr=441):
    n = max(1, len(x) // fr)
    e = np.sqrt((x[: n * fr].reshape(n, fr) ** 2).mean(1) + 1e-12)
    return 20 * np.log10(e / (e.max() + 1e-12))


def trim(x, floor=-40, pre=0.004, tail=0.03):
    """The sound itself: from just before it rises over `floor` dB of its peak to where it falls under for good."""
    a = np.abs(x)
    idx = np.where(a > a.max() * 10 ** (floor / 20))[0]
    if not len(idx):
        return x
    return x[max(0, idx[0] - int(pre * SR)): min(len(x), idx[-1] + int(tail * SR))].copy()


def fade(x, fin=0.003, fout=0.02):
    x = x.copy()
    i, o = min(len(x), int(fin * SR)), min(len(x), int(fout * SR))
    if i:
        x[:i] *= np.linspace(0, 1, i)
    if o:
        x[-o:] *= np.linspace(1, 0, o)
    return x


def one(p, af=None):
    return fade(trim(load(p, af)))


def short(p, secs, fout=0.08, af=None):
    return fade(trim(load(p, af))[: int(secs * SR)], 0.003, fout)


def window(p, start, secs, af=None, fin=0.4, fout=0.8):
    x = load(p, af)
    s = int(start * SR)
    return fade(x[s: s + int(secs * SR)], fin, fout)


def onsets(x, rise=6, floor=-22, gap=0.15):
    db, out, last = env_db(x), [], -1e9
    for i in range(1, len(db)):
        if db[i] > floor and db[i] - db[i - 1] > rise and i - last > gap * 100:
            out.append(i / 100)
            last = i
    return out


def cut(p, n, maxlen=0.6):
    """`n` single steps cut from a recording of many at its onsets: the loudest n, in their order."""
    x = load(p)
    on, segs = onsets(x), []
    for k, t in enumerate(on):
        end = on[k + 1] if k + 1 < len(on) else t + maxlen
        seg = x[int(max(0, t - 0.01) * SR): int(min(end - 0.005, t + maxlen) * SR)]
        if len(seg) > 0.06 * SR:
            segs.append(fade(trim(seg)))
    if len(segs) > n:
        keep = sorted(sorted(range(len(segs)), key=lambda k: -np.abs(segs[k]).max())[:n])
        segs = [segs[k] for k in keep]
    return segs[:n]


def pitch(x, ratio):
    n = int(len(x) / ratio)
    return np.interp(np.arange(n) * ratio, np.arange(len(x)), x).astype(np.float32)


def fill(takes, n):
    """`n` takes from the real ones; past them, a real take played a little slower or faster."""
    ratios = [0.94, 1.06, 0.97, 1.03, 0.91, 1.09]
    out, k = list(takes[:n]), 0
    while len(out) < n:
        out.append(pitch(takes[k % len(takes)], ratios[(k // len(takes)) % len(ratios)]))
        k += 1
    return out


def mix(a, b, gain_b=0.5, at=0.0):
    out = np.zeros(max(len(a), int(at * SR) + len(b)), np.float32)
    out[: len(a)] += a
    out[int(at * SR): int(at * SR) + len(b)] += b * gain_b
    return out


def db(v):
    return 10 ** (v / 20)


def swell_peaks(p, n, secs):
    """Where the `n` strongest swells of a long wind recording peak, none within `secs` of another."""
    x = load(p)
    e = env_db(x, SR // 10)
    picks = []
    for i in np.argsort(-e):
        t = i / 10
        if secs / 2 < t < len(x) / SR - secs / 2 and all(abs(t - u) > secs for u in picks):
            picks.append(t)
        if len(picks) == n:
            break
    return x, sorted(picks)


def expander(x, thr_db=-38, ratio=2.5):
    fr = int(0.02 * SR)
    n = len(x) // fr
    r = np.sqrt((x[: n * fr].reshape(n, fr) ** 2).mean(1) + 1e-12)
    lvl = 20 * np.log10(r / (np.abs(x).max() + 1e-12))
    g = np.convolve(np.where(lvl < thr_db, db((lvl - thr_db) * (ratio - 1)), 1.0), np.ones(5) / 5, 'same')
    out = x.copy()
    out[: n * fr] *= np.repeat(g, fr)
    return out


def stroke(p, period, start, af):
    """The oar stroke that stands furthest above the water's bed, its bed quieted between strokes."""
    x, band = load(p, af), load(p, 'highpass=f=400,lowpass=f=5000')
    fr = SR // 10
    m = len(band) // fr
    e = np.sqrt((band[: m * fr].reshape(m, fr) ** 2).mean(1) + 1e-12)
    for i in np.argsort(-(e / np.median(e))):
        t = i / 10
        if start <= t <= len(x) / SR - period - 1:
            return fade(expander(x[int((t - 0.35) * SR): int((t - 0.35 + period) * SR)]), 0.02, 0.25)


def loop(x, secs, rate, xfade=1.0):
    """A seamless loop `secs` long at `rate`: its last second crossfaded into its first."""
    n, f = int(secs * rate), int(xfade * rate)
    body = x[: n + f].astype(np.float64)
    out = body[:n].copy()
    w = np.linspace(0, 1, f)
    out[:f] = body[:f] * w + body[n: n + f] * (1 - w)
    return out.astype(np.float32)


def at_length(x, samples, rate):
    """`x` (at SR) cut, or padded with silence, to `samples` at `rate` - the writer resamples it there."""
    n = round(samples * SR / rate)
    return np.pad(x[:n], (0, max(0, n - len(x)))).astype(np.float32)


# ---------------------------------------------------------------- the clips, as approved
CLIPS = {}


def put(mod, name, x, rate=SR, sources=(), wav=False, at_rate=False):
    """A clip at SR (written at `rate`), or `at_rate` already there."""
    CLIPS[f'{mod}/{name}'] = {'x': x, 'rate': rate, 'sources': list(sources), 'wav': wav, 'at_rate': at_rate}


def build():
    K, LA, RPG, FZ = 'x/kenneyrpg/OGG/', 'x/leatherarmor/footsteps/', 'x/rpgpack/RPG Sound Pack/inventory/', 'x/fantozzi/Fantozzi-footsteps/flac/Fantozzi-'
    SG, S40, V2 = 'x/snowgravel/Corsica_S-Walking_in_Snow/Corsica_S-Walking_on_snow_covered_gravel_', 'x/splash40/', 'x/cc0sfx100b/sfx100v2_'
    AP, F75, OW = 'x/apparel/sfx/', 'x/falls75/', 'x/owlish/Footsteps/'
    LR = (('L', 1), ('R', 1), ('L', 2), ('R', 2), ('L', 3), ('R', 3))

    # Immersive Footsteps: the High clips (Low is made from them as the game decodes them)
    steps = {
        'Grass_Footstep': (fill(cut('dl/fantozzigrass/fallfantozi.ogg', 6), 6), ['fantozzigrass']),
        'Gravel_Footstep': ([one(f'{SG}{i:02d}.flac') for i in range(7, 13)], ['snowgravel']),
        'Mud_Footstep': ([one(f'x/mud25/mud_{i:02d}.ogg') for i in (5, 9, 15, 18, 21, 22)], ['mud25']),
        'Path_Footstep': ([one(f'{K}footstep{i:02d}.ogg') for i in range(6)], ['kenneyrpg']),
        'Sand_Footstep': ([one(f'{FZ}Sand{s}{i}.flac') for s, i in LR], ['fantozzi']),
        'Snow_Footstep': ([one(f'{SG}{i:02d}.flac') for i in range(1, 7)], ['snowgravel']),
        'Tile_Footstep': ([one(f'{FZ}Stone{s}{i}.flac') for s, i in LR], ['fantozzi']),
        'Wood_Footstep': ([one(f'x/kddsteps/wood0{i}.ogg') for i in (1, 2, 3)] + [one(f'{V2}footstep_wood_0{i}.ogg') for i in (1, 2, 3)], ['kddsteps', 'cc0sfx100b']),
        'Deep_Water_Footstep': ([one(f'{S40}splash_{i:02d}.ogg') for i in (3, 5, 7, 9, 11, 13)], ['splash40']),
        'Shallow_Water_Footstep': ([one(f'{V2}footstep_wet_0{i}.ogg') for i in (1, 2, 3)] + [short(f'{S40}splash_{i:02d}.ogg', 0.4) for i in (1, 2, 3)], ['cc0sfx100b', 'splash40']),
    }
    chain = [one(f'{RPG}chainmail1.wav'), one(f'{RPG}chainmail2.wav')]
    leather = [one(f'{LA}step_lth{i}.ogg') for i in ('1', '2', '33', '4')] + [one(f'{K}handleSmallLeather.ogg'), one(f'{K}handleSmallLeather2.ogg')]
    cloth = [one(f'{LA}step_cloth{i}.ogg') for i in range(1, 5)] + [one(f'{K}cloth1.ogg'), one(f'{K}cloth2.ogg')]
    boots = [one(f'x/metalsteps/metal_steps_{i:02d}.wav') for i in range(1, 7)]
    clank = [short(f'{F75}bfh1_metal_hit_0{i}.ogg', 0.45) for i in range(1, 7)]
    steps['Chainmail_Footstep'] = (fill(chain, 6), ['rpgpack'])
    steps['Leather_Footstep'] = (leather, ['leatherarmor', 'kenneyrpg'])
    steps['Unarmored_Footstep'] = (cloth, ['leatherarmor', 'kenneyrpg'])
    steps['Plate_Footstep'] = ([mix(boots[k] * 1.4, clank[k], 1.0, 0.012) for k in range(6)], ['metalsteps', 'falls75'])
    for stem, (takes, src) in steps.items():
        for n, x in enumerate(takes, 1):
            put('if', f'{stem}_{n}', x, sources=src)
    sways = {'Chainmail_Swaying': (fill(chain, 4), ['rpgpack']), 'Leather_Swaying': (leather[:4], ['leatherarmor']), 'Plate_Swaying': (clank[:4], ['falls75'])}
    for stem, (takes, src) in sways.items():
        for n, x in enumerate(takes, 1):
            put('if', f'{stem}_{n}', x, sources=src)
    land = one(f'{AP}boots-leather-jump-01.wav')
    hurt = mix(one(f'{AP}boots-leather-jump-02.wav'), one('x/towel/wet_towel_on_floor/wet_towel_on_floor-03.flac'), 0.8)
    lay = {'Unarmored': (None, None, []), 'Chainmail': (one('x/rpg80/chain_01.ogg'), None, ['rpg80']), 'Plate': (short(f'{F75}bfh1_metal_hit_02.ogg', 0.5), None, ['falls75']), 'Leather': (leather[0], leather[1], ['leatherarmor'])}
    for armour, (a, b, src) in lay.items():
        base = ['apparel', 'towel'] + src
        if a is None:
            put('if', f'{armour}_Hard_Landing_1', land, sources=base)
            put('if', f'{armour}_Hard_Landing_2', hurt, sources=base)
        elif armour == 'Leather':
            put('if', f'{armour}_Hard_Landing_1', mix(land, a, 0.6, 0.01), sources=base)
            put('if', f'{armour}_Hard_Landing_2', mix(hurt, b, 0.7, 0.01), sources=base)
        else:
            put('if', f'{armour}_Hard_Landing_1', mix(land, a, 0.55, 0.01), sources=base)
            put('if', f'{armour}_Hard_Landing_2', mix(hurt, a, 0.65, 0.01), sources=base)
    big = sorted(((np.sqrt((one(f'{S40}splash_{i:02d}.ogg') ** 2).mean()), i) for i in range(1, 16)), reverse=True)[0][1]
    put('if', 'Water_Landing_1', mix(one(f'{S40}splash_{big:02d}.ogg'), land, 0.6), sources=['splash40', 'apparel'])

    # Better Ambience
    for i in range(4):
        put('ba', f'sfx_footstep_wood_{i:03d}', one(f'{V2}footstep_wood_0{i + 1}.ogg'), sources=['cc0sfx100b'])
    for i, n in enumerate(('heel-reverb2', 'heel-reverb4', 'reverb_step_1', 'step2_reverb')):
        put('ba', f'sfx_footstep_stone_{i:03d}', one(f'{OW}{n}.wav'), sources=['owlish'])
    light = leather + cloth[:5]
    for k, x in enumerate(light):
        put('ba', f'sfx_footstep_armor_light_{k:03d}', mix(x, chain[k % 2], db(-12)) if k % 2 == 0 else x, sources=['leatherarmor', 'kenneyrpg'] + (['rpgpack'] if k % 2 == 0 else []))
    grass = fill([one('x/kddsteps/leaves01.ogg'), one('x/kddsteps/leaves02.ogg')] + cut('dl/fantozzigrass/fallfantozi.ogg', 2, 0.5), 4)
    for i, x in enumerate(grass):
        put('ba', f'sfx_footstep_crunchy-grass_{i:03d}', x, sources=['kddsteps', 'fantozzigrass'])
    wading = [one(f'{V2}footstep_wet_0{i}.ogg') for i in (1, 2, 3)] + [short(f'{S40}splash_{i:02d}.ogg', 0.4) for i in (1, 2)]
    for i, x in zip((0, 2, 3, 4, 5), wading):
        put('ba', f'sfx_footstep_water_{i:03d}', x, rate=22050, sources=['cc0sfx100b', 'splash40'])
    rain = load('dl/rain2/amb_rain2.flac', sr=22050)[30 * 22050:]
    put('ba', 'AmbientRaining', loop(rain, 29.546, 22050), rate=22050, sources=['rain2'], wav=True, at_rate=True)

    # Windfall: each clip its table's rate and exact length (systems/windfallEffects.js WINDFALL_CLIP_TABLE)
    table = json.loads(subprocess.run(['node', '--input-type=module', '-e',
        "import { WINDFALL_CLIP_TABLE as T } from './src/systems/windfallEffects.js'; process.stdout.write(JSON.stringify(T))"],
        cwd=ROOT, capture_output=True, check=True, text=True).stdout)
    row = {r['name']: r for r in table}
    gusts = []
    for p, n in (('dl/goldwind/G55-11-Cold Wind Gusts.wav', 6), ('dl/goldwind/G56-14-Dry Wind Gusts.wav', 6)):
        x, peaks = swell_peaks(p, n, 4.5 if 'Cold' in p else 5.0)
        gusts += [(x, t) for t in peaks]
    for k, (x, t) in enumerate(gusts, 1):
        r = row[f'wind_gust_{k:02d}']
        secs = r['samples'] / r['rate']
        s = max(0, int((t - secs / 2) * SR))
        put('wind', r['name'], at_length(fade(x[s: s + int(secs * SR)], 0.6, 1.2), r['samples'], r['rate']), r['rate'], ['goldwind'])
    park = 'dl/parkwind/park_ambience_wind.wav'
    nobirds = 'lowpass=f=2500'
    secs = lambda r: r['samples'] / r['rate']
    for k, s in enumerate((2, 112, 143), 1):
        r = row[f'wind_blowing_0{k}_ultrasoft']
        put('wind', r['name'], at_length(window(park, s, secs(r), nobirds), r['samples'], r['rate']), r['rate'], ['parkwind'])
    for k, (s, w) in enumerate(((2, 0.5), (112, 10), (143, 20)), 1):
        r = row[f'whistling_wind_0{k}_ultrasoft']
        bed = window(park, s, secs(r), nobirds)
        put('wind', r['name'], at_length(mix(bed, window('dl/redwind/R22-14-Classic Whistling Wind.wav', w, secs(r), 'lowpass=f=4500'), 0.3), r['samples'], r['rate']), r['rate'], ['parkwind', 'redwind'])
    for k, s in enumerate((20, 100, 180), 1):
        r = row[f'open_wind_0{k}_ultrasoft']
        put('wind', r['name'], at_length(window(park, s, secs(r)), r['samples'], r['rate']), r['rate'], ['parkwind'])
    for k, i in enumerate(range(7, 13), 1):
        r = row[f'leaf_ruffle_0{k}']
        put('wind', r['name'], at_length(fade(trim(load(f'x/rustle/rustle/rustle{i:02d}.flac'))[: int(1.0 * SR)], 0.01, 0.3), r['samples'], r['rate']), r['rate'], ['rustle'])

    # Come Sail Away: one soft whole stroke on the oar's sweep (its catch and lift are silent)
    put('csa', 'Oars_Sweep', stroke('dl/rowmeare/RowingMeareTHorpnessMarch2025.mp3', 2.6, 10, 'highpass=f=250,lowpass=f=3000'), rate=22050, sources=['rowmeare'])


def write():
    os.makedirs(OUT, exist_ok=True)
    index, used = {}, set()
    for key, c in sorted(CLIPS.items()):
        mod, name = key.split('/', 1)
        x = c['x'] / (np.abs(c['x']).max() + 1e-12) * db(-1)
        src_rate = c['rate'] if c['at_rate'] else SR
        ext = 'wav' if c['wav'] else 'mp3'
        rel = f'clips/{mod}/{name}.{ext}'
        os.makedirs(os.path.join(OUT, 'clips', mod), exist_ok=True)
        enc = ['-c:a', 'pcm_s16le'] if c['wav'] else ['-c:a', 'libmp3lame', '-b:a', '128k' if c['rate'] == SR else '96k']
        subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(src_rate), '-ac', '1', '-i', '-', '-ar', str(c['rate']),
                        '-af', 'aresample=resampler=soxr'] + enc + [os.path.join(OUT, rel)],
                       input=x.astype(np.float32).tobytes(), check=True)
        index[key] = {'file': rel, 'rate': c['rate'], 'samples': round(len(x) * c['rate'] / src_rate), 'sources': c['sources']}
        used.update(c['sources'])
    packs = {p['dir']: {k: p[k] for k in ('name', 'page', 'licence')} for p in SOURCES if p['dir'] in used}
    json.dump({'clips': index, 'packs': packs}, open(os.path.join(OUT, 'clips.json'), 'w'), indent=1, sort_keys=True)
    readme(index, packs)
    print(f'{len(index)} clips from {len(packs)} packs')


def readme(index, packs):
    use = {'if': 'footsteps', 'ba': 'indoor steps and rain', 'wind': 'wind', 'csa': 'oars'}
    uses = {}
    for key, c in index.items():
        for s in c['sources']:
            uses.setdefault(s, set()).add(use[key.split('/')[0]])
    lines = ['# Recorded sounds (public domain)', '',
             "The game's footsteps, indoor steps and rain, wind and oar stroke, cut from recordings their makers put in the",
             'public domain. Each pack below is marked **CC0** (or the Public Domain Mark) on its own page, so the game needs no',
             'permission to carry it and owes no credit. This file records where each recording came from.', '',
             '`tools/ownSounds/build.py` fetches every pack from its page, cuts each clip the game asks for by name, at its rate and',
             "length, and writes `clips/` and `clips.json` (each clip's file, rate, length and packs). The owner chose every clip by",
             "ear, over five rounds. The game sets each clip's level as it decodes it (`src/audio/recordedClips.js`).", '',
             '| Pack | Page | Licence (as the page states it) | Used for |', '|---|---|---|---|']
    rows = {}
    for d, p in packs.items():   # a pack fetched in two parts is one row
        row = rows.setdefault(p['page'], {**p, 'uses': set()})
        row['uses'] |= uses[d]
    for p in sorted(rows.values(), key=lambda r: (r['name'].lower(), r['page'])):
        lines.append(f"| {p['name']} | {p['page']} | {p['licence']} | {', '.join(sorted(p['uses']))} |")
    lines += ['', 'The two ship loops (at rest and under way) are not here: the game makes them (`src/systems/comeSailAway/csaSynth/`).', '']
    open(os.path.join(OUT, 'README.md'), 'w').write('\n'.join(lines))


fetch()
build()
write()
