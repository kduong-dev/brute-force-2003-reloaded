"""The Confederation capital ship (Bratton's) of Brute Force, made for Brute Force Reloaded.

It's our own work, shaped after what the game's movies show of the ship, with none of the game's files in it: the shapes
are built from the numbers below, and the textures are painted by this script (`textures()`). Nothing is read from the
game or from its movies; no file is opened except the ones written.
Run:  blender -b --python capital_ship.py -- [--out DIR] [--scale METRES_PER_UNIT] [--no-save]
Writes capital-ship.glb (near), capital-ship-far.glb, capital-ship-collision.glb and capital-ship.blend.

Model frame: X forward, Y port, Z up. The ship's own shapes are in units, a tenth of its length or so; their proportions
were measured in the movies' shots of it. What people use (walkway, stairs, doors, rails) is in real metres, `M` of them to
a unit, and keeps its size if the ship's scale changes. As a module: `build(lod, scale)`, lod 'near' or 'far'.
"""
import bpy, bmesh, math, random, sys, os
import numpy as np
from mathutils import Vector, Matrix, noise

SCALE = 800 / 9.68  # metres per unit: 800 m from nose to tail, the product owner's size

# ---------------------------------------------------------------- hull stations
# X, half deck, deck z, half chine, chine z, half belly, belly z
ST = [
 (5.32,.10,-.13,.12,-.26,.09,-.44),
 (4.65,.20, .07,.39,-.18,.24,-.50),
 (4.05,.26, .14,.58,-.15,.34,-.53),
 (3.30,.34, .17,.72,-.16,.46,-.55),
 (2.40,.48, .26,.90,-.12,.57,-.58),
 (1.80,.56, .31,1.04,-.11,.64,-.60),
 (1.20,.61, .35,1.15,-.08,.69,-.62),
 (0.60,.62, .40,1.21, .00,.71,-.63),
 (0.00,.62, .45,1.23, .06,.72,-.62),
 (-.88,.58, .46,1.21, .08,.70,-.52),
 (-1.48,.47,.47,1.17, .06,.66,-.49),
 (-2.10,.44,.45,1.00, .10,.50,-.46),
 (-2.80,.39,.42, .80, .13,.40,-.43),
 (-3.50,.33,.39, .54, .17,.30,-.39)]
BAY = (-.28, .50)            # bay centre X, drum radius, both as in the movies
BAY_WELL = (-.86, .30, .58)  # X range and half width of the square well round it
CAGE = (1.85, 3.05)          # scaffolded recess on the fore deck
RECESS = .17                 # its depth
DISC_X, DISC_R, DISC_Z = -1.10, .25, .60    # the round pad: centre, radius, top
BRIDGE_X = .26
POD = (-2.55, -3.73, .72, .08, .175)   # engine pods: X from, X to, y, z, radius
TAIL = (-2.30, -4.36, .0, .03, .225)   # centre tail tube

# ---------------------------------------------------------------- what people use, in metres
FLOOR = -5.0                 # the walkway's floor, from the ship's centre line; the stair and the lift start here
WALK_IN = 36.0               # the walkway's inner edge, from the bay's axis; its outer edge is the bay's wall
JETTY_IN, JETTY_W = 31.8, 8.0   # how far in the two boarding jetties reach, and their width
RAIL_H, RAIL_T = 1.1, .2     # parapets
HALL = (-85.0, -73.0, 32.0, 4.5)    # the hall behind the bay: X from, X to, half width, height
CORRIDOR_W, CORRIDOR_H = 5.0, 4.0
DOOR_W, DOOR_H = 3.2, 3.5
LIFT = (-79.0, -38.0, 6.0)   # the lift shaft: centre X, Y, side
LIFT_T = .4                  # the platform's thickness
STAIR = (-84.9, -73.1, 33.2, 40.8)   # the stair well: X from, X to, Y from, Y to
STAIR_FLIGHTS, STAIR_STEPS, STAIR_TREAD, STAIR_LAND = 12, 12, .45, 3.2
RAMP_W, RAMP_ANGLE = 8.0, 28.0      # the pad's ramps, and the recess's (6 m)

def lerp(a, b, t): return a + (b - a) * t
def station(x):
    if x >= ST[0][0]: return ST[0][1:]
    for a, b in zip(ST, ST[1:]):
        if b[0] <= x <= a[0]:
            t = (a[0] - x) / (a[0] - b[0]); return tuple(lerp(p, q, t) for p, q in zip(a[1:], b[1:]))
    return ST[-1][1:]
def top_cut(x):
    """Half width and depth of the recess in the deck at x (scaffold yard, stern V: it slopes in at 30 degrees)."""
    if CAGE[0] < x < CAGE[1]: return station(x)[0] * .78, RECESS
    if x < -1.60: return lerp(.02, .21, min(1, (-1.60 - x) / 1.5)), min(.21, (-1.60 - x) * .577)
    return 0, 0
def low_cut(x):
    """Half width and depth of the service trench in the belly."""
    if BAY_WELL[0] < x < BAY_WELL[1]: return BAY_WELL[2], .20
    if -3.5 <= x < 4.3: return station(x)[4] * .60, .20
    return 0, 0

# ---------------------------------------------------------------- textures, painted here
TILE = dict(plates=12.0, floor=1.2)   # metres one repeat covers
MEAN = dict(plates=.74, floor=.70)    # their mean brightness: the colours are divided by it
def textures(size=1024):
    """Two repeating pictures with their bumps: hull plates of 2 to 4 m with seams, rivets, hatches and streaks, and a
    tread plate for floors. Grey, as the colours are the model's vertex colours. Returns {name: (colour, normal)}."""
    rng = np.random.default_rng(11)
    def soft(n, cells, seed):               # smooth noise that repeats
        r = np.random.default_rng(seed); out = np.zeros((n, n)); amp = 1.; tot = 0
        while cells < n // 4:
            g = r.random((cells, cells)); t = np.arange(n) * cells / n; i = t.astype(int); f = t - i; f = f*f*(3-2*f); j = (i+1) % cells
            a = g[np.ix_(i, i)]*(1-f)[None] + g[np.ix_(i, j)]*f[None]; b = g[np.ix_(j, i)]*(1-f)[None] + g[np.ix_(j, j)]*f[None]
            out += amp * (a*(1-f)[:, None] + b*f[:, None]); tot += amp; amp *= .55; cells *= 2
        return out / tot
    def normal(h, k):
        dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * k; dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * k
        n = np.dstack([-dx, -dy, np.ones_like(h)]); n /= np.linalg.norm(n, axis=2, keepdims=True); return n*.5 + .5
    n = size; ppm = n / TILE['plates']; h = np.zeros((n, n)); c = np.full((n, n), .80)
    def px(m): return int(round(m * ppm))
    y = 0.
    for rh in (3.0, 2.0, 4.0, 3.0):         # rows of plates; every row is 12 m of plates 2 to 4 m long
        ws = {3.0: (4., 2., 3., 3.), 2.0: (3., 3., 2., 4.), 4.0: (2., 4., 4., 2.)}[rh]; x = 0.
        if y > 8: ws = ws[::-1]
        for w in ws:
            x0, x1, y0, y1 = px(x), px(x+w), px(y), px(y+rh); lift = rng.uniform(-.35, .35)
            h[y0:y1, x0:x1] += lift; c[y0:y1, x0:x1] *= rng.uniform(.86, 1.10); s = 2
            for a, b in ((slice(y0, y0+s), slice(x0, x1)), (slice(y1-s, y1), slice(x0, x1)), (slice(y0, y1), slice(x0, x0+s)), (slice(y0, y1), slice(x1-s, x1))): h[a, b] = -1.6; c[a, b] = .36
            for a, b in ((slice(y0+s, y0+s+2), slice(x0+s, x1-s)), (slice(y0+s, y1-s), slice(x0+s, x0+s+2))): c[a, b] *= 1.14   # worn edge
            for i in np.arange(.25, w - .1, .5):          # rivets along the plate's long edges
                for yy in (y0 + px(.14), y1 - px(.14)): xx = x0 + px(i); h[yy-1:yy+2, xx-1:xx+2] += .7; c[yy+1:yy+2, xx-1:xx+2] *= .8
            if rng.random() < .45:                        # a hatch, a grille or a raised doubler plate
                hw, hh = rng.uniform(.5, .9), rng.uniform(.4, min(.8, rh/2-.4)); cx, cy = rng.uniform(.4+hw, max(.41+hw, w-.4-hw)), rng.uniform(.3+hh, max(.31+hh, rh-.3-hh))
                a, b, d, e = y0+px(cy-hh), y0+px(cy+hh), x0+px(cx-hw), x0+px(cx+hw); k = rng.integers(3)
                if k == 0:
                    for q in range(a, b, 6): h[q:q+3, d:e] -= 1.2; c[q:q+3, d:e] *= .62
                else:
                    h[a:b, d:e] += (.9 if k == 1 else -.7); c[a:a+2, d:e] *= .55; c[b-2:b, d:e] *= .55; c[a:b, d:d+2] *= .55; c[a:b, e-2:e] *= .55
                    if k == 1: h[a+px(.1):a+px(.16), d+px(.1):e-px(.1)] += .9
            x += w
        y += rh
    st = soft(n, 4, 3); fine = soft(n, 32, 4); streak = np.repeat(soft(n, 32, 5)[:1], n, 0) * soft(n, 4, 6)
    c *= .80 + .34*st + .14*(fine-.5) - .22*np.clip(streak-.30, 0, 1); h += .25*(fine-.5)
    f = 512; q = np.zeros((f, f)); g = np.full((f, f), .74); yy, xx = np.mgrid[0:f, 0:f]        # tread: crossed lozenges, 7.5 cm apart
    for ph, s in ((0, 1), (32, -1)):
        u = ((xx + ph) % 64) - 32; v = ((yy + (32 if ph else 0)) % 64) - 32; a = (u + s*v) / 1.414; b = (u - s*v) / 1.414
        q = np.maximum(q, np.clip(1.4 - np.hypot(a/17., b/5.), 0, .5) * 2)
    g = g * (.86 + .16*q) * (.80 + .36*soft(f, 4, 8) + .1*(soft(f, 64, 9)-.5)); q[:3] = q[-3:] = -1; q[:, :3] = q[:, -3:] = -1; g[:3] = g[-3:] = .36; g[:, :3] = g[:, -3:] = .36
    MEAN['plates'], MEAN['floor'] = float(np.clip(c,0,1).mean()), float(np.clip(g,0,1).mean())
    out = {}
    for name, col, nor in (('plates', np.dstack([c]*3), normal(h, .55)), ('floor', np.dstack([g]*3), normal(q, .6))):
        r = []
        for tag, a in (('colour', col), ('bumps', nor)):
            k = a.shape[0]; im = bpy.data.images.new(name + '_' + tag, k, k); im.colorspace_settings.name = 'sRGB' if tag == 'colour' else 'Non-Color'
            px_ = np.ones((k, k, 4), np.float32); px_[..., :3] = np.clip(a, 0, 1); im.pixels.foreach_set(px_.ravel()); im.update(); im.pack(); r.append(im)
        out[name] = r
    return out

# ---------------------------------------------------------------- materials
MATS = {}; LOOK = {}
# name: colour, cloud (how strong the stain is), which material draws it
COL = dict(panel=((.34,.41,.47), .42, 'plates'), hull=((.040,.049,.063), .4, 'plates'), dark=((.013,.015,.021), .2, 'plates'), greeble=((.036,.043,.055), .3, 'plates'),
    beam=((.066,.076,.092), .3, 'plates'), drum=((.10,.125,.165), .2, 'drum'), petal=((.50,.50,.50), 0, 'petal'), wall=((.16,.18,.20), .15, 'plates'), orange=((.55,.20,.03), .15, 'plates'),
    floor=((.075,.085,.10), .2, 'floor'), pad=((.36,.41,.44), .2, 'floor'), mark=((.62,.42,.05), .2, 'floor'), step=((.10,.11,.125), .1, 'floor'),
    win_green=((1,1,1),0,'win_green'), win_red=((1,1,1),0,'win_red'), lamp=((1,1,1),0,'lamp'), lamp_cyan=((1,1,1),0,'lamp_cyan'), engine=((1,1,1),0,'engine'), glow=((1,1,1),0,'glow'))
def materials():
    MATS.clear(); T = textures()
    def new(name, rough, metal, tex=None, emit=None, strength=0, col=None):
        m = bpy.data.materials.new(name); m.use_nodes = True; m.use_backface_culling = True; nt = m.node_tree; b = nt.nodes['Principled BSDF']; L = nt.links.new
        b.inputs['Roughness'].default_value = rough; b.inputs['Metallic'].default_value = metal
        if emit: b.inputs['Emission Color'].default_value = (*emit, 1); b.inputs['Emission Strength'].default_value = strength
        if col: b.inputs['Base Color'].default_value = (*col, 1)
        else:
            vc = nt.nodes.new('ShaderNodeVertexColor'); vc.layer_name = 'Col'; src = vc.outputs['Color']
            if tex:
                ti = nt.nodes.new('ShaderNodeTexImage'); ti.image = T[tex][0]; mx = nt.nodes.new('ShaderNodeMix'); mx.data_type = 'RGBA'; mx.blend_type = 'MULTIPLY'; mx.inputs[0].default_value = 1
                L(ti.outputs[0], mx.inputs[6]); L(src, mx.inputs[7]); src = mx.outputs[2]
                tn = nt.nodes.new('ShaderNodeTexImage'); tn.image = T[tex][1]; nm = nt.nodes.new('ShaderNodeNormalMap'); L(tn.outputs[0], nm.inputs['Color']); L(nm.outputs[0], b.inputs['Normal'])
            L(src, b.inputs['Base Color'])
        MATS[name] = m
    new('plates', .55, .25, 'plates'); new('floor', .6, .3, 'floor'); new('drum', .7, .1, 'plates', (.10,.125,.165), .10); new('petal', .6, .2, None, (.5,.5,.5), .22)
    new('win_green', .5, 0, None, (.62,.85,.22), 1.3, (.6,.75,.2)); new('win_red', .5, 0, None, (1,.27,.13), 1.3, (.8,.25,.12)); new('lamp', .5, 0, None, (1,.36,.05), 1.2, (1,.6,.2))
    new('lamp_cyan', .5, 0, None, (.35,1,.75), 1.6, (.5,1,.85)); new('engine', .5, 0, None, (.50,1,.62), 2.2, (.7,1,.8)); new('glow', .5, 0, None, (.95,.97,1), 1.4, (1,1,1))
def stain(p, cloud):
    if not cloud: return 1.
    n = noise.fractal(Vector((p.x*3.5, p.y*6, p.z*5)) * 1.1, 1., 2., 4)
    return lerp(1 - cloud, 1 + cloud*.6, max(0, min(1, .5 + n*.95)))

# ---------------------------------------------------------------- mesh collectors
CELL = 13.0      # metres: large pale plates are cut into cells this size, to carry the stain in their corners
class Part:
    def __init__(s, name, scale): s.name, s.k, s.v, s.f, s.m, s.c, s.uv, s.sm = name, scale, [], [], [], [], [], []
    def face(s, pts, mat, tint=1.0, smooth=False, uv=None):
        """One face, outward by its winding. uv: metres along the face, made from its plane when not given."""
        q, w = [], []
        for i, p in enumerate(pts):         # drop doubled corners of collapsed quads
            p = Vector(p)
            if not q or (p - q[-1]).length > 1e-5: q.append(p); w.append(uv[i] if uv else None)
        if len(q) > 2 and (q[0] - q[-1]).length < 1e-5: q.pop(); w.pop()
        if len(q) < 3: return
        n = Vector((0,0,0))
        for i in range(len(q)): n += q[i].cross(q[(i+1) % len(q)])
        if n.length < 1e-7: return
        n.normalize(); col, cloud, draw = COL[mat]
        if not uv:
            t = X - n*n.x if abs(n.x) < .9 else Y - n*n.y
            t.normalize(); b = n.cross(t); o = q[0]; r = (hash((round(o.x, 3), round(o.y, 3), round(o.z, 3))) % 997) / 997. * 12
            if draw == 'floor': o = Vector((0,0,0)); r = 0
            w = [((p-o).dot(t)*s.k + r, (p-o).dot(b)*s.k + r*.6) for p in q]
        nu = nv = 1
        if len(q) == 4 and cloud > .4 and mat == 'panel' and CELL:
            nu = max(1, min(8, round(max((q[1]-q[0]).length, (q[2]-q[3]).length) * s.k / CELL))); nv = max(1, min(8, round(max((q[3]-q[0]).length, (q[2]-q[1]).length) * s.k / CELL)))
        if nu * nv > 1:
            bi = lambda c, a, b: (c[0]*(1-a) + c[1]*a)*(1-b) + (c[3]*(1-a) + c[2]*a)*b
            P = lambda i, j: (bi(q, i/nu, j/nv), (bi([k[0] for k in w], i/nu, j/nv), bi([k[1] for k in w], i/nu, j/nv)))
            cells = [[P(i,j), P(i+1,j), P(i+1,j+1), P(i,j+1)] for i in range(nu) for j in range(nv)]
        else: cells = [list(zip(q, w))]
        tl = TILE['floor' if draw == 'floor' else 'plates']; mean = MEAN['floor' if draw == 'floor' else 'plates'] if draw in ('plates','drum','floor') else 1
        for ce in cells:
            i = len(s.v); s.v += [p for p, _ in ce]; s.f.append(range(i, i + len(ce))); s.m.append(draw); s.sm.append(smooth)
            s.uv += [(a/tl, b/tl) for _, (a, b) in ce]; s.c += [tuple(min(1, k*tint*stain(p, cloud)/mean) for k in col) for p, _ in ce]
    def make(s, coll):
        me = bpy.data.meshes.new(s.name); me.from_pydata([tuple(p * s.k) for p in s.v], [], [list(f) for f in s.f])
        names = sorted(set(s.m)); [me.materials.append(MATS[n]) for n in names]; ix = {n: i for i, n in enumerate(names)}
        me.polygons.foreach_set('material_index', [ix[m] for m in s.m]); me.polygons.foreach_set('use_smooth', s.sm)
        a = me.color_attributes.new('Col', 'BYTE_COLOR', 'CORNER'); a.data.foreach_set('color', [x for c in s.c for x in (*c, 1)])
        u = me.uv_layers.new(name='UVMap'); u.data.foreach_set('uv', [x for c in s.uv for x in c])
        bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=s.k * 2e-5); bm.to_mesh(me); bm.free()
        me.set_sharp_from_angle(angle=math.radians(40)); me.validate()
        o = bpy.data.objects.new(s.name, me); coll.objects.link(o); return o
class Solids:
    """The collision: closed solids, one for each thing drawn that a body or a craft can meet. They may overlap."""
    def __init__(s, scale): s.k, s.all = scale, []
    def add(s, v, f): s.all.append(([Vector(p) for p in v], [tuple(q) for q in f]))
    def make(s, name, coll):
        V, F = [], []
        for v, f in s.all: b = len(V); V += [tuple(p * s.k) for p in v]; F += [[i + b for i in q] for q in f]
        me = bpy.data.meshes.new(name); me.from_pydata(V, [], F); bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.triangulate(bm, faces=bm.faces); bm.to_mesh(me); bm.free()
        o = bpy.data.objects.new(name, me); coll.objects.link(o); return o
SOLID = None          # where the shapes below also leave their solid, or None
THIN = .35            # metres: what stands out less than this is drawn only
def solid(v, f):
    if SOLID is not None: SOLID.add(v, f)
def volume(v, f): return sum(v[q[0]].dot(v[q[i]].cross(v[q[i+1]])) for q in f for i in range(1, len(q)-1)) / 6
CUBE = [(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]

def box(P, c, ax, ay, az, sx, sy, sz, mat, tint=1, bottom=False, bevel=0, col=None, top=None):
    """A box sitting on c (its bottom centre) with half sizes sx, sy along ax, ay and height sz along az. top: its top's material."""
    c = Vector(c); b = [c + ax*sx*i + ay*sy*j for i, j in ((-1,-1),(1,-1),(1,1),(-1,1))]
    k = 1 - bevel; t = [c + ax*sx*i*k + ay*sy*j*k + az*sz for i, j in ((-1,-1),(1,-1),(1,1),(-1,1))]
    if ax.cross(ay).dot(az) < 0: b.reverse(); t.reverse()
    P.face(t, top or mat, tint)
    for i in range(4): j = (i+1) % 4; P.face([b[i], b[j], t[j], t[i]], mat, tint * .92)
    if bottom: P.face(b[::-1], mat, tint * .8)
    if col or (col is None and sz*P.k >= THIN and max(sx, sy)*2*P.k >= THIN): solid(b + t, CUBE)
X, Y, Z = Vector((1,0,0)), Vector((0,1,0)), Vector((0,0,1))
def cbox(P, lo, hi, mat, tint=1, **k):
    lo, hi = Vector(lo), Vector(hi); c = (lo + hi) / 2; c.z = lo.z; d = (hi - lo) / 2
    box(P, c, X, Y, Z, d.x, d.y, d.z * 2, mat, tint, True, **k)
def bar(P, a, b, r, mat, n=4, tint=1, caps=True, col=None):
    a, b = Vector(a), Vector(b); d = (b - a).normalized(); u = d.cross(Z if abs(d.z) < .9 else X).normalized(); w = d.cross(u)
    ring = [(u * math.cos(2*math.pi*(i+.5)/n) + w * math.sin(2*math.pi*(i+.5)/n)) * r for i in range(n)]
    for i in range(n): j = (i+1) % n; P.face([a+ring[i], a+ring[j], b+ring[j], b+ring[i]], mat, tint, n > 6)
    if caps: P.face([a+p for p in ring][::-1], mat, tint); P.face([b+p for p in ring], mat, tint)
    if col or (col is None and r*P.k >= .2): solid([a+p for p in ring] + [b+p for p in ring], [tuple(range(n))[::-1], tuple(range(n, 2*n))] + [(i, (i+1)%n, (i+1)%n+n, i+n) for i in range(n)])
def lathe(P, c, axis, prof, n, mat, tint=1, u=None, checker=0, phase=0, col=0):
    """Turn prof [(along axis, radius)] about axis at c. Facing is outward when prof runs up the axis. col: sides of its solid, closed at both ends."""
    c = Vector(c); axis = axis.normalized(); u = u or axis.cross(Y if abs(axis.y) < .9 else X).normalized(); w = axis.cross(u)
    P3 = lambda h, r, i, n=n: c + axis*h + (u*math.cos(2*math.pi*(i+phase)/n) + w*math.sin(2*math.pi*(i+phase)/n)) * r
    rng = random.Random(7); s = 0
    if P:
        for k, ((h0, r0), (h1, r1)) in enumerate(zip(prof, prof[1:])):
            l = math.hypot(h1-h0, r1-r0); rm = max(r0, r1)*P.k*2*math.pi/n
            for i in range(n):
                t = tint * (rng.choice((.7, 1.0, 1.35)) if checker and (i // checker + k) % 2 else 1)
                P.face([P3(h0,r0,i), P3(h0,r0,i+1), P3(h1,r1,i+1), P3(h1,r1,i)], mat if isinstance(mat, str) else mat[k], t, True, [(i*rm, s*P.k), ((i+1)*rm, s*P.k), ((i+1)*rm, (s+l)*P.k), (i*rm, (s+l)*P.k)])
            s += l
    if col:
        v, f, rows = [], [], []
        for h, r in prof:
            if r < 1e-6: rows.append([len(v)]*col); v.append(c + axis*h)
            else: rows.append(list(range(len(v), len(v)+col))); v += [P3(h, r, i, col) for i in range(col)]
        for a, b in zip(rows, rows[1:]):
            for i in range(col):
                q = [a[i], a[(i+1)%col], b[(i+1)%col], b[i]]; q = [x for k, x in enumerate(q) if x != q[k-1]]
                if len(q) > 2: f.append(q)
        if len(set(rows[0])) > 1: f.append(rows[0][::-1])
        if len(set(rows[-1])) > 1: f.append(rows[-1])
        solid(v, f)
def tube(P, c, r0, r1, z0, z1, n, mat, tint=1, top=None, a0=0, a1=2*math.pi, col=True, uvz=True):
    """An upright ring of wall between radii r0 and r1, or a stretch of one from angle a0 to a1, on every side closed."""
    c = Vector(c); full = a1 - a0 > 6.28; D = [Vector((math.cos(a), math.sin(a), 0)) for a in (lerp(a0, a1, i/n) for i in range(n+1))]
    q = lambda i, r, z: c + D[i]*r + Z*z; s = lambda r: r*P.k*(a1-a0)/n
    for i in range(n):
        for pts, m, l, h in (([q(i,r1,z0), q(i+1,r1,z0), q(i+1,r1,z1), q(i,r1,z1)], mat, r1, z1-z0), ([q(i+1,r0,z0), q(i,r0,z0), q(i,r0,z1), q(i+1,r0,z1)], mat, r0, z1-z0), ([q(i,r0,z1), q(i,r1,z1), q(i+1,r1,z1), q(i+1,r0,z1)], top or mat, 0, 0), ([q(i,r1,z0), q(i,r0,z0), q(i+1,r0,z0), q(i+1,r1,z0)], mat, 0, 0)):
            uv = [(i*s(l), 0), ((i+1)*s(l), 0), ((i+1)*s(l), h*P.k), (i*s(l), h*P.k)] if l else None
            P.face(pts, m, tint, bool(l), uv)
        if col: solid([q(i,r0,z0), q(i,r1,z0), q(i+1,r1,z0), q(i+1,r0,z0), q(i,r0,z1), q(i,r1,z1), q(i+1,r1,z1), q(i+1,r0,z1)], CUBE)
    if not full:
        P.face([q(0,r0,z0), q(0,r1,z0), q(0,r1,z1), q(0,r0,z1)], mat, tint); P.face([q(n,r1,z0), q(n,r0,z0), q(n,r0,z1), q(n,r1,z1)], mat, tint)
def prism(P, prof, y0, y1, mat, tint=1, frame_=None, mats=None, col=True):
    """A flat outline [(x, z)], anticlockwise seen from the starboard side, drawn out from y0 to y1; frame_ (origin, x, y) places it."""
    o, ex, ey = frame_ or (Vector((0,0,0)), X, Y); n = len(prof); a = [o + ex*x + ey*y0 + Z*z for x, z in prof]; b = [o + ex*x + ey*y1 + Z*z for x, z in prof]
    v = a + b; f = [tuple(range(n)), tuple(range(n, 2*n))[::-1]] + [(i, i+n, (i+1)%n+n, (i+1)%n) for i in range(n)]
    if volume(v, f) < 0: f = [q[::-1] for q in f]
    for i, q in enumerate(f): P.face([v[j] for j in q], mats[i-2] if mats and i > 1 else mat, tint)
    if col: solid(v, f)
def hoop(P, c, R, r, n, mat, tint=1, m=4, col=True):
    c = Vector(c)
    def q(i, j):
        a = 2*math.pi*i/n; b = 2*math.pi*(j+.5)/m; return c + Vector((math.cos(a)*(R + r*math.cos(b)), math.sin(a)*(R + r*math.cos(b)), r*math.sin(b)))
    for i in range(n):
        for j in range(m): P.face([q(i,j), q(i+1,j), q(i+1,j+1), q(i,j+1)], mat, tint, True)
    if col: solid([q(i,j) for i in range(n) for j in range(m)], [(i*m+j, (i+1)%n*m+j, (i+1)%n*m+(j+1)%m, i*m+(j+1)%m) for i in range(n) for j in range(m)])
def surf(x, face, u, side):
    """A point on the hull: face 'deck' (u 0..1 out from the middle), 'side' (deck edge to chine), 'low' (chine to belly), 'belly'."""
    wd, zt, wc, zc, wb, zb = station(x); lw = low_cut(x)[0]; cw = top_cut(x)[0]
    a, b = {'deck': ((cw, zt), (wd, zt)), 'side': ((wd, zt), (wc, zc)), 'low': ((wc-.03, zc-.07), (wb, zb)), 'belly': ((lw, zb), (wb, zb))}[face]
    return Vector((x, side * lerp(a[0], b[0], u), lerp(a[1], b[1], u)))
def frame(x, face, u, side):
    p = surf(x, face, u, side); e = .02
    tx = (surf(x+e, face, u, side) - surf(x-e, face, u, side)).normalized(); tu = (surf(x, face, min(1, u+.05), side) - surf(x, face, max(0, u-.05), side)).normalized()
    n = tx.cross(tu).normalized()
    if n.z * (1 if face in ('deck', 'side') else -1) < 0: n = -n
    tu = n.cross(tx); return p, tx, tu, n
def on_hull(P, x, face, u, side, sx, su, h, mat, tint=1, sink=.01, bevel=0, **k):
    p, tx, tu, n = frame(x, face, u, side); box(P, p - n*sink, tx, tu, n, sx, su, h + sink, mat, tint, False, bevel, **k)

# ---------------------------------------------------------------- the hull as one closed solid, hollowed out
def loft(xs, ring):
    """A closed solid through the outlines ring(x), [(y, z)] all of one length."""
    v, f = [], []; n = len(ring(xs[0]))
    for x in xs: v += [Vector((x, y, z)) for y, z in ring(x)]
    for i in range(len(xs)-1):
        for j in range(n): f.append((i*n+j, i*n+(j+1)%n, (i+1)*n+(j+1)%n, (i+1)*n+j))
    f += [tuple(range(n))[::-1], tuple(range((len(xs)-1)*n, len(xs)*n))]
    if volume(v, f) < 0: f = [q[::-1] for q in f]
    return v, f
def carve(k, near):
    """The hull less its hollows, by Blender's exact solver, in metres. Each hollow's walls carry a material of its own."""
    m = 1/k; names = ['hull', 'dark', 'drum', 'wall']
    def ob(v, f, mat):
        me = bpy.data.meshes.new('t'); me.from_pydata([tuple(p*k) for p in v], [], f)
        for n in names: me.materials.append(bpy.data.materials.get('carve_'+n) or bpy.data.materials.new('carve_'+n))
        me.polygons.foreach_set('material_index', [names.index(mat)]*len(f)); bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.triangulate(bm, faces=bm.faces); bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(me); bm.free(); o = bpy.data.objects.new('t', me); bpy.context.scene.collection.objects.link(o); return o
    st = .275 if near else .7; xs = sorted({s[0] for s in ST} | {round(5.0 - st*i, 4) for i in range(int(8.4/st))}, reverse=True); xs = [x for i, x in enumerate(xs) if i in (0, len(xs)-1) or x in {s[0] for s in ST} or min(abs(x - s[0]) for s in ST) > st*.3]
    def outer(x):
        wd, zt, wc, zc, wb, zb = station(x); h = [(wd, zt), (wc, zc), (wc-.03, zc-.07), (wb, zb)]; return h + [(-y, z) for y, z in h[::-1]]
    H = ob(*loft(xs, outer), 'hull'); cut = []
    def trench(a, b, n):
        def r(x): w = station(x)[4]*.60; z = station(x)[5]; return [(w, z-.2), (w, z+.20), (-w, z+.20), (-w, z-.2)]
        return loft([lerp(a, b, i/n) for i in range(n+1)], r)
    cut.append((*trench(4.3, BAY_WELL[1]-.02, 8), 'dark')); cut.append((*trench(BAY_WELL[0]+.02, -3.51, 5), 'dark'))
    def bx(a, b, mat): v = [Vector((x, y, z)) for z in (a[2], b[2]) for x, y in ((a[0], a[1]), (b[0], a[1]), (b[0], b[1]), (a[0], b[1]))]; return v, CUBE, mat
    cut.append(bx((BAY_WELL[0], -BAY_WELL[2], -1), (BAY_WELL[1], BAY_WELL[2], -.47), 'dark'))
    def yard(x): w = station(x)[0]*.78; z = station(x)[1]; return [(w, z-RECESS), (w, z+.1), (-w, z+.1), (-w, z-RECESS)]
    cut.append((*loft([lerp(CAGE[0], CAGE[1], i/4) for i in range(5)], yard), 'dark'))
    def vee(x): w, d = top_cut(x); z = station(x)[1]; return [(w, z-d), (w, z+.1), (-w, z+.1), (-w, z-d)]
    cut.append((*loft([-1.601, -1.78, -1.95, -1.97, -2.1, -2.45, -2.8, -3.1, -3.51], vee), 'dark'))
    # the bay's bore, with the lips of its wall and its dome
    cx, r = BAY; zt = .12; prof = [(-.75,0),(-.75,r),(zt-.40,r),(zt-.39,r-.016),(zt-.36,r-.016),(zt-.35,r),(zt-.09,r),(zt-.08,r-.014),(zt-.05,r-.014),(zt-.04,r),(zt+.10,r),(zt+.185,.15),(zt+.185,0)]
    n = 48 if near else 20; v, f = [], []
    for h, q in prof: v += [Vector((cx + q*math.cos(2*math.pi*i/n), q*math.sin(2*math.pi*i/n), h)) for i in range(n)] if q else [Vector((cx, 0, h))]
    row = lambda j: [0]*n if j == 0 else ([len(v)-1]*n if j == len(prof)-1 else [1+(j-1)*n+i for i in range(n)])
    for j in range(len(prof)-1):
        a, b = row(j), row(j+1)
        for i in range(n): q = (a[i], a[(i+1)%n], b[(i+1)%n], b[i]); f.append(tuple(x for t, x in enumerate(q) if x != q[t-1]))
    cut.append((v, f, 'drum'))
    if near:                                 # the rooms, in metres
        def rm(x0, x1, y0, y1, z0, z1): cut.append(bx((x0*m, y0*m, z0*m), (x1*m, y1*m, z1*m), 'wall'))
        F, bxm = FLOOR, cx*k; hx0, hx1, hy, hh = HALL; zd = deck_z(STAIR[1]*m)*k
        rm(bxm + 25, bxm + 47.5, -9, 9, F, 10.); rm(bxm - 9, bxm + 9, -51., -25., F, 10.)      # the two docks a troop ship puts its nose in
        rm(hx1 - 1, bxm - r*k + 2, -CORRIDOR_W/2, CORRIDOR_W/2, F, F + CORRIDOR_H); rm(hx0, hx1, -hy, hy, F, F + hh)
        lx, ly, ls = LIFT; rm(lx - ls/2, lx + ls/2, ly - ls/2, ly + ls/2, F - LIFT_T, zd + 5); rm(lx - DOOR_W/2, lx + DOOR_W/2, ly + ls/2 - 1, -hy + 1, F, F + DOOR_H)
        x0, x1, y0, y1 = STAIR; rm(x0, x1, y0, y1, F, zd + 5); rm(x1 - .05 - DOOR_W + .05, x1 - .05, hy - 1, y0 + 1, F, F + DOOR_H)
    for c in cut:
        o = ob(*c); md = H.modifiers.new('b', 'BOOLEAN'); md.operation = 'DIFFERENCE'; md.solver = 'EXACT'; md.object = o; md.material_mode = 'INDEX'
        me = bpy.data.meshes.new_from_object(H.evaluated_get(bpy.context.evaluated_depsgraph_get())); H.modifiers.clear(); old = H.data; H.data = me; bpy.data.meshes.remove(old); bpy.data.objects.remove(o)
    bm = bmesh.new(); bm.from_mesh(H.data); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=2e-3); bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=2e-3); bmesh.ops.triangulate(bm, faces=bm.faces)
    out = [Vector(v.co)*m for v in bm.verts], [(tuple(v.index for v in f.verts), names[f.material_index]) for f in bm.faces]; bm.free(); bpy.data.objects.remove(H); return out
def deck_z(x): return station(x)[1]

# ---------------------------------------------------------------- the ship
def build(lod='near', scale=SCALE, name=None, seed=3):
    """The ship as (collection, objects, root, solids). 'near' has the rooms and what people use; 'far' is for a distance."""
    global SOLID
    near = lod == 'near'; coll = bpy.data.collections.new(name or 'capital_ship_' + lod); bpy.context.scene.collection.children.link(coll)
    k, m = scale, 1/scale; SOLID = Solids(k) if near else None; N = 24 if near else 10; parts = {}
    R = random.Random(seed)                              # one for each part, so that far and near agree
    def part(n):
        if n not in parts: parts[n] = Part(('' if near else 'far_') + n, k)
        return parts[n]
    def at(x, y, z): return Vector((x*m, y*m, z*m))      # a place in metres
    zdk = lambda x: deck_z(x*m)*k                        # the deck's height in metres at x metres
    # ---- the hull
    H = part('hull'); V, F = carve(k, near)
    if near: solid(V, [f for f, _ in F])
    for f, mat in F:
        p = [V[i] for i in f]; c = sum(p, Vector())/len(p); n = (p[1]-p[0]).cross(p[2]-p[0]).normalized(); t = 1. + .12*noise.noise(c*9); uv = None
        if mat == 'drum':
            rel = c - Vector((BAY[0], 0, 0)); a = [math.atan2(q.y, q.x - BAY[0]) for q in p]; a = [x + 2*math.pi if x - a[0] < -3 else x - 2*math.pi if x - a[0] > 3 else x for x in a]
            if abs(n.z) < .5: uv = [(x*BAY[1]*k, q.z*k) for x, q in zip(a, p)]
            t = 2.0 if -.24 < c.z < .03 else .55 if c.z > .03 else 1.1
            if abs(n.z) > .3: mat, t = 'dark', 1.6
        elif mat == 'wall' and n.z > .7: mat = 'floor'
        elif mat == 'dark' and n.z > .7: mat, t = 'floor', .55
        elif mat == 'hull':
            if c.x > 5.31: mat = 'panel'
            elif n.z > .85 and c.z > .1 and -1.40 < c.x < CAGE[1]: mat, t = 'floor', .8*t       # the middle deck, walked on
        H.face(p, mat, t, False, uv)
    # ---- plating
    PL = part('plating'); R = random.Random(seed+1)
    for sd in (1, -1):
        e_ = (-1.48, -1.79, -2.10, -2.45, -2.80, -3.15, -3.49)      # joints where the hull's stations bend, so that no edge stands up
        for x0, x1 in zip(e_, e_[1:]):                    # the pale strips beside the stern V
            x1 += .003; xm = (x0+x1)/2; w = station(xm)[0]-max(top_cut(x0)[0], top_cut(x1)[0])
            p, tx, tu, nn = frame(xm, 'deck', .5, sd); y = station(xm)[0] - w/2 - .004
            box(PL, Vector((xm, sd*y, station(xm)[1]-.004)), tx, tu, nn, (x0-x1)/2, w/2 - .006, .004 + .2*m, 'panel', R.uniform(.95, 1.25), col=True)
        for dx, dw in ((-3.30, .06), (-3.08, .025)): on_hull(PL, dx, 'deck', .55, sd, dw, .035 if dw > .05 else .015, .020, 'dark', 2.5)
        for i in range(4):                                # sloped aft shoulders
            for j in range(2):
                xm = -1.40 - 2.08*(i+.5)/4; l = math.dist(station(xm)[:2], station(xm)[2:4]) / 4
                on_hull(PL, xm, 'side', (j+.5)/2, sd, 2.08/8*.996, l*.995, .018, 'hull', R.uniform(1.05, 1.35))
        e_ = (3.12, 3.30, 3.675, 4.05, 4.35, 4.65, 4.955, 5.26)
        for x0, x1 in zip(e_, e_[1:]):                    # the bow
            xm = (x0+x1)/2; hl = (x1-x0)/2
            for j in range(2): on_hull(PL, xm, 'side', .27+.47*j, sd, .996*hl, math.dist(station(xm)[:2], station(xm)[2:4])*.234, .015, 'hull', R.uniform(1.2, 1.9))
            on_hull(PL, xm, 'deck', .5, sd, hl, station(xm)[0]*.5, .15*m, 'panel', R.uniform(.8, 1.1), col=True)
        nu, nv = (8, 6) if near else (4, 4)               # the two pale swollen panels beside the bridge (MB02, MB10, MB11)
        def bl(i, j, dn=0):
            a, b = i/nu, j/nv; x = lerp(-.62 if sd < 0 else -.30, .55, a); r = (1 - max(0, (a-.72)/.28)**2.5); u0 = lerp(1.25 if sd < 0 else 1.0, .72, a**.7) + .12*(1-r); u1 = 1.88 - .35*(1-r)
            u = lerp(u0, u1, b); p = frame(x, 'deck', u, sd)[0] if u < 1 else frame(x, 'side', min(1, u-1), sd)[0]
            nn = frame(x, 'deck', .5, sd)[3].lerp(frame(x, 'side', .5, sd)[3], max(0, min(1, (u-.6)/.8))).normalized()
            return p + nn * (-.05 if dn else .02 + .07 * min(1, 3.2*min(b, 1-b)+.0)**.5 * min(1, 5*min(a, 1-a))**.5)
        for i in range(nu):
            for j in range(nv): q = [bl(i,j), bl(i+1,j), bl(i+1,j+1), bl(i,j+1)]; PL.face(q if sd > 0 else q[::-1], 'panel', 1.2, True)
        g = [bl(i,j,d) for d in (1, 0) for i in range(nu+1) for j in range(nv+1)]; ix = lambda i, j, d: d*(nu+1)*(nv+1) + i*(nv+1) + j; f = []
        for i in range(nu):
            for j in range(nv): f += [(ix(i,j,1), ix(i+1,j,1), ix(i+1,j+1,1)), (ix(i,j,1), ix(i+1,j+1,1), ix(i,j+1,1)), (ix(i,j,0), ix(i+1,j+1,0), ix(i+1,j,0)), (ix(i,j,0), ix(i,j+1,0), ix(i+1,j+1,0))]
        for i in range(nu): f += [(ix(i,0,0), ix(i+1,0,0), ix(i+1,0,1), ix(i,0,1)), (ix(i+1,nv,0), ix(i,nv,0), ix(i,nv,1), ix(i+1,nv,1))]
        for j in range(nv): f += [(ix(0,j+1,0), ix(0,j,0), ix(0,j,1), ix(0,j+1,1)), (ix(nu,j,0), ix(nu,j+1,0), ix(nu,j+1,1), ix(nu,j,1))]
        solid(g, f if volume(g, f) > 0 else [q[::-1] for q in f])
        for q in f[nu*nv*4:]:                             # its rim, down to the hull
            q = [g[i] for i in q]; PL.face(q if volume(g, f) > 0 else q[::-1], 'panel', .9)
    # ---- the sides: ribs above the chine, slabs below it
    SD = part('sides'); R = random.Random(seed+2)
    for sd in (1, -1):
        for i in range(10):
            x = 2.1 - i*.37; u0, u1 = (.88, 1.0) if -.75 < x < .62 else (.12, 1.0)
            l = math.dist(station(x)[:2], station(x)[2:4]); on_hull(SD, x, 'side', (u0+u1)/2, sd, .125, l*(u1-u0)/2, .085 + .025*(i % 2), 'hull', R.uniform(1.2, 1.5), bevel=.10)
        x = 4.9; i = 0                                    # pale slabs under the chine (MB05)
        while x > -3.2:
            w = R.choice((.16, .24, .32)); xm = x - w; hh, tt = R.choice((.03, .05, .07)), R.uniform(.5, .95)
            if not (BAY_WELL[0]-.9 < xm < 1.95):
                l = math.dist((station(xm)[2]-.03, station(xm)[3]-.07), station(xm)[4:6]); on_hull(SD, xm, 'low', .5, sd, w*.93, l*.46, hh if xm > -1.3 else .02, 'panel', tt, bevel=.04)
            x -= 2*w + (.06 if i % 3 else .14); i += 1
        for q_, (a, b, h) in enumerate(((.36,.92,.13),(.98,1.10,.19),(1.12,1.52,.14),(1.56,1.68,.20),(1.70,1.82,.15),(-.92,-1.42,.07),(-1.46,-1.60,.10))):   # stepped blocks abreast of the bay (EndGame)
            n = 1 if b - a < .2 and b > a else 2
            for q in range(n):
                x0, x1 = lerp(a, b, q/n), lerp(a, b, (q+1)/n); xm = (x0+x1)/2; l = math.dist((station(xm)[2]-.03, station(xm)[3]-.07), station(xm)[4:6])
                on_hull(SD, xm, 'low', .52, sd, abs(x1-x0)/2*.985, l*.47, h, 'panel', 1.15 + .12*(q_ % 2), bevel=.05)
        rr = .014; pts = [(2.05 - .39*i) for i in range(10)]                                                # lattice girders along the chine (MB13, MB02, MB19)
        def rail(x, a, h): s = station(x); q = min(1, (2.55-x)/.5) if x > 2.05 else 1; return Vector((x, sd*(s[2] + .03 + a*q), s[3] + h))
        for a, h in ((.07,.02),(.07,.12),(.00,.10)) if near else ((.07,.07),):
            for p, q in zip(pts, pts[1:]): bar(SD, rail(p,a,h), rail(q,a,h), rr if near else .03, 'beam', 4, 1, False)
        for i, p in enumerate(pts if near else ()):
            bar(SD, rail(p,.07,.02), rail(p,.07,.12), rr*.8, 'beam', 4, 1, False); bar(SD, rail(p,-.05,.02), rail(p,.07,.02), rr, 'beam', 4, 1, False)
            if i+1 < len(pts): bar(SD, rail(p,.07,.02 if i%2 else .12), rail(pts[i+1],.07,.12 if i%2 else .02), rr*.7, 'beam', 4, 1, False)
        if near:
            for a in (.04, .08): bar(SD, rail(2.08, a, .08), rail(2.08, a, .08) + Vector((.42, -sd*.05, 0)), .01, 'beam', 4)
        for i in range(8 if near else 4):                 # stepped fins at the shoulder (MB19)
            x = -1.1 + .16*i*(1 if near else 2); p = rail(x, .02, -.02); cbox(SD, p - Vector((.05, .09, .04)), p + Vector((.05, .09, .10 + .03*(i%2))), 'greeble', R.uniform(.9, 1.4))
    # ---- the yard on the fore deck with its scaffold (MB11, MB13)
    SC = part('scaffold'); R = random.Random(seed+3); x0, x1 = CAGE; zt = deck_z
    for sd in (1, -1):
        for y, r in ((.17, .018), (.40, .024)): bar(SC, (x0-.12, sd*y, zt(x0)+.09), (x1+.10, sd*y*.86, zt(x1)+.05), r, 'beam', 5 if near else 4, 1.2)
        if near:
            for i in range(6):
                x = x0 + .08 + (x1-x0)*i/6.; y = .40*lerp(1,.86,i/6)
                bar(SC, (x, sd*y, zt(x)+.08), (x, sd*(y+.10), zt(x)-.05), .013, 'beam', 4, 1.2); bar(SC, (x, sd*.17, zt(x)+.08), (x+.05, sd*y, zt(x)+.08), .010, 'beam', 4, 1.3)
        for x in (x0+.35, x0+.78):                        # the white forked arms
            bar(SC, (x, sd*.42, zt(x)+.10), (x+.14, sd*.55, zt(x)+.03), .022, 'panel', 4, 1.6); bar(SC, (x+.16, sd*.42, zt(x)+.10), (x+.14, sd*.55, zt(x)+.03), .022, 'panel', 4, 1.6)
        for i in range(4):
            x = x0 + .12 + i*.2; box(SC, (x, sd*.25, zt(x)-RECESS-.005), X, Y, Z, .075, .060, .065 + .04*(i % 2), 'panel' if i < 3 else 'greeble', 1.2 - .12*i, bevel=.15)
    for i in range(5): x = x0 + .1 + i*.15; box(SC, (x, 0, zt(x)-RECESS-.005), X, Y, Z, .050, .11, .055 + .03*(i % 3), 'greeble', R.uniform(.7, 1.1))
    lathe(SC, (1.32, 0, .37), Z, [(0,.30),(.065,.30),(.075,.24),(.115,.24),(.125,.15),(.185,.12),(.205,0)], N+4, 'greeble', 1.1, col=16)     # dome turret (MB13)
    cbox(SC, (1.60, -.20, .30), (1.82, .20, .40), 'dark', 2)
    # ---- the bridge: ribbed box, crossbar, mast, prow plates (MB11, MB02)
    B = part('bridge'); bx = BRIDGE_X; ez = lambda z: .40 + (z - .55)*(.96 if z < 1.0 else 1.0) - (.24 if z > 1.0 else 0)
    def bb(lo, hi, *a): cbox(B, (lo[0], lo[1], ez(lo[2])), (hi[0], hi[1], ez(hi[2])), *a)
    bb((bx-.52, -.26, .55), (bx+.30, .26, .70), 'greeble', .8); bb((bx-.20, -.15, .68), (bx+.16, .15, .90), 'dark', 2)
    for i in range(5): y = -.12 + .06*i; bb((bx-.18, y-.018, .70), (bx+.20, y+.018, .94), 'panel', 1.05)
    bb((bx-.32, -.09, .68), (bx-.19, .09, .98), 'panel', .9); bb((bx-.38, -.06, .68), (bx-.30, .06, .99), 'greeble')
    for sd in (1, -1):                                    # the crossbar, a tapering yard
        z0, z1 = ez(.88), ez(.925); b = [Vector((bx+.14, sd*.10, z0)), Vector((bx+.25, sd*.10, z0)), Vector((bx+.19, sd*.41, z0+.035)), Vector((bx+.16, sd*.41, z0+.035))]; t = [q + Vector((0,0,.045 if i < 2 else .015)) for i, q in enumerate(b)]
        if sd < 0: b.reverse(); t.reverse()
        B.face(t, 'panel', 1.3); B.face(b[::-1], 'panel', 1); solid(b + t, CUBE)
        for i in range(4): j = (i+1) % 4; B.face([b[i], b[j], t[j], t[i]], 'panel', 1.1)
        bb((bx+.30, min(sd*.12, sd*.26), .55), (bx+.42, max(sd*.12, sd*.26), .66), 'greeble', 1.2)
    bb((bx+.26, -.13, .55), (bx+.46, .13, .74), 'greeble', .9)
    # ---- the round pad on the after deck (MB19)
    D = part('pad'); R_ = DISC_R; z0 = .43; hz = DISC_Z - z0; nn = 48 if near else 20
    lathe(D, (DISC_X, 0, z0), Z, [(0,R_+.09),(.035,R_+.07),(.045,R_-.02),(.10,R_-.02),(.13,R_+.03),(hz,R_+.03)], nn, ['dark','dark','dark','greeble','panel'], 1.4)
    lathe(None, (DISC_X, 0, z0-.02), Z, [(0,R_+.09),(.055,R_+.07),(.065,R_-.02),(.12,R_-.02),(.15,R_+.03),(hz+.02,R_+.03)], 0, "dark", col=48 if near else 0)
    for r0, r1, mt, t in ((R_+.03, R_-.005, 'panel', 1.2), (R_-.005, R_*.80, 'pad', 1), (R_*.80, R_*.76, 'mark', 1), (R_*.76, R_*.42, 'pad', 1.08), (R_*.42, R_*.385, 'mark', 1), (R_*.385, 0, 'pad', .95)):     # painted rings
        for i in range(nn):
            a, b = 2*math.pi*i/nn, 2*math.pi*(i+1)/nn; q = [Vector((DISC_X + r*math.cos(c), r*math.sin(c), DISC_Z)) for r, c in ((r1, a), (r0, a), (r0, b), (r1, b))]; D.face(q, mt, t)
    for a in (-1.50, -1.44): cbox(D, (a-.008, -.10, .46), (a+.012, .10, .495), 'dark', 2)
    # ---- the engines: two pods and the centre tail tube
    E = part('engines'); n = 16 if near else 10; a, b, y, z, r = POD
    for sd in (1, -1):
        L = b - a
        prof = [(0,.02),(.10,r*.75),(.30,r*.96),(.78,r),(.79,r*.92),(.82,r*.92),(.83,r*1.04),(-L-.18,r*1.04),(-L-.17,r*.93),(-L-.12,r*.93),(-L-.11,r*1.0),(-L,r*.94),(-L,r*.74)]
        lathe(E, (a, sd*y, z), -X, prof if near else [prof[i] for i in (0,2,3,6,7,11,12)], n, ['hull','panel','panel','dark','dark','dark','panel','dark','dark','dark','greeble','greeble'] if near else ['panel','panel','dark','panel','greeble','greeble'], 1.05)
        lathe(E, (b, sd*y, z), -X, [(0,r*.74),(-.12,r*.60)], n, 'dark'); lathe(E, (b+.12, sd*y, z), -X, [(0,r*.60),(0,0)], n, 'engine')
        lathe(None, (a, sd*y, z), -X, [(0,.02),(.10,r*.75),(.30,r*.98),(-L-.18,r*1.04),(-L,r*.96),(-L,r*.74),(-L-.12,r*.60),(-L-.12,0)], 0, "dark", col=16 if near else 0)
        cbox(E, (b+.35, min(sd*(y-.32), sd*(y-.05)), z-.10), (a+.2, max(sd*(y-.32), sd*(y-.05)), z+.12), 'hull', .9)
    a, b, y, z, r = TAIL; L = a - b
    prof = [(0,.1),(.05,r*.9),(L-.62,r*.9),(L-.60,r*1.04),(L-.48,r*1.04),(L-.47,r*.88),(L-.40,r*.88),(L-.39,r*1.0),(L-.28,r*1.0),(L-.27,r*.86),(L-.20,r*.86),(L-.19,r*.97),(L,r*.92),(L,r*.72)]
    lathe(E, (a, y, z), -X, prof if near else [prof[i] for i in (0,1,2,3,4,12,13)], n, ['dark','hull','dark','panel','dark','dark','dark','greeble','dark','dark','dark','greeble','greeble'] if near else ['dark','hull','dark','panel','greeble','greeble'], 1.1)
    lathe(E, (b, y, z), -X, [(0,r*.72),(-.12,r*.5)], n, 'dark'); lathe(E, (b+.12, y, z), -X, [(0,r*.5),(0,0)], n, 'engine')
    lathe(None, (a, y, z), -X, [(0,.1),(.05,r*.9),(L-.62,r*.9),(L-.60,r*1.04),(L-.48,r*1.04),(L-.47,r*.95),(L,r*.92),(L,r*.72),(L-.12,r*.5),(L-.12,0)], 0, 'dark', col=16 if near else 0)
    # ---- the pale keel under the tail (MB05)
    KL = part('keel')
    for i, (a, b, w, z0, z1) in enumerate(((-1.0,-1.9,.40,-.58,-.30),(-1.93,-2.8,.34,-.54,-.26),(-2.83,-3.40,.26,-.50,-.22),(-3.42,-3.66,.18,-.45,-.20))): cbox(KL, (b, -w, z0), (a, w, z1), 'panel', .95 - .05*(i % 2))
    cbox(KL, (-3.78, -.12, -.42), (-3.5, .12, -.18), 'greeble')
    # ---- the bay's cage, door and petals (MB07, MB18, MB01, EndGame); its wall is the hull's own
    Q = part('bay'); cx, r = BAY; C0 = Vector((cx, 0, 0)); zr = -.47; zt_ = .12; R = random.Random(seed+4); n = 48 if near else 20
    def ang(i, q): a = 2*math.pi*i/q; return Vector((math.cos(a), math.sin(a), 0))
    tube(Q, C0, r, r+.03, zr-.17, zr+.02, n, 'drum', 1.1)
    lathe(Q, C0, -Z, [(-(zt_+.178),.135),(-(zt_+.178),.0)], n//2, 'glow')                          # the lit round door
    lathe(Q, C0, -Z, [(-(zt_+.186),.155),(-(zt_+.172),.15),(-(zt_+.178),.135)], n//2, 'beam', 1.3)
    np_ = 40 if near else 16
    for i in range(np_):                                  # the petals: uneven pale streaks that run out from the door
        d = ang(i + R.uniform(-.2,.2), np_); t = Vector((-d.y, d.x, 0)); l = R.uniform(.72, .99); zc = lambda q: zt_ + .10 + .085*(r - q)/(r - .15) - .003
        a0, a1 = .16, (r-.02)*l; A, C = C0 + d*a0 + Z*zc(a0), C0 + d*a1 + Z*zc(a1); wa, wc = .15*math.pi/np_*.8, r*math.pi/np_*R.uniform(.22,.6)
        Q.face([A - t*wa, A + t*wa, C + t*wc, C - t*wc], 'petal', R.uniform(.2, 1.3))
    zb = -.98; nb = 16 if near else 8
    for z, R2, r2 in ((-.67,.585,.018),(-.705,.585,.007),(-.78,.60,.020),(-.815,.60,.007),(-.875,.585,.018)) if near else ((-.67,.585,.02),(-.79,.60,.025),(-.875,.585,.02)): hoop(Q, (cx,0,z), R2, r2, 32 if near else 16, 'beam', 1.0)
    for i in range(nb):
        d = ang(i+.5, nb); p = C0 + d*.575; bar(Q, p + Z*(zr-.04), p + Z*-.89, .008, 'beam', 4, .9, col=True); bar(Q, p + Z*-.89, C0 + d*.515 + Z*zb, .008, 'beam', 4, .9, col=True)
    tube(Q, C0, .486, .535, zb-.03, zb+.03, 32 if near else 16, 'beam', .8)
    for i in range(7):                                    # seven lamp places, one dark in both close shots
        d = ang(i+.2, 7); box(Q, C0 + d*.51 + Z*(zb-.028), Vector((-d.y, d.x, 0)), d, -Z, .034, .017, .018, 'lamp' if i != 3 else 'dark')
    for i in range(24 if near else 0): box(Q, C0 + ang(i, 24)*(r+.005) + Z*(zr-.166), X, Y, -Z, .005, .005, .008, 'lamp_cyan')
    # ---- under the hull: beams, the trench's cross-bars and pipes, the truss arm (MB04, MB12, MB16, EndGame)
    U = part('underside'); R = random.Random(seed+5)
    for sd in (1, -1):
        for q_, (u, w, h) in enumerate(((.12,.045,.10),(.42,.03,.06),(.72,.05,.09),(.95,.025,.05))):
            for a, b in ((4.1, 2.6), (2.55, BAY_WELL[1]+.08), (BAY_WELL[0]-.08, -2.0), (-2.05, -3.3)):
                for i in range(3 if near else 1):
                    n = 3 if near else 1; p, q = surf(lerp(a,b,i/n), 'belly', u, sd), surf(lerp(a,b,(i+1)/n), 'belly', u, sd); d = q-p; l = d.length/2; d.normalize()
                    box(U, (p+q)/2 + Z*.01, d, d.cross(Z).normalized(), -Z, l, w, h*(1 if q_ % 2 else 1.15)+.01, 'beam', R.uniform(.7, 1.15))
        for i in range(26 if near else 8):
            x = lerp(4.1, -3.2, (i+.5)/(26 if near else 8)); lw = low_cut(x)[0]; zc = station(x)[5] + .20; l = R.uniform(.10,.34); y = R.uniform(.05, lw*.9); ww, hh, mt, tt = R.uniform(.012,.045), R.uniform(.06,.19), R.choice(('greeble','beam','beam','dark','dark')), R.uniform(.7,1.4)
            if BAY_WELL[0]-l-.02 < x < BAY_WELL[1]+l+.02: continue        # kept out of the bay's opening
            if sd > 0 and i % 6 == 0: cbox(U, (x-.018, -lw, zc-.07), (x+.018, lw, zc-.03), 'beam', .8)
            box(U, (x, sd*y, zc+.01), X, Y, -Z, l, ww, hh, mt, tt)
        if near:
            for a, b in ((4.0, .45), (-.95, -3.2)):       # round pipes in the trench
                for yk in (.45, .85): bar(U, (a, sd*low_cut(a)[0]*yk, station(a)[5]+.10), (b, sd*station(b)[4]*.6*yk, station(b)[5]+.10), .022, 'beam', 5, 1.2, False)
        for a, b, u0, u1, h in ((.34,.70,.45,.98,.15),(.73,1.02,.30,.98,.12),(1.05,1.62,.55,.98,.14),(-.92,-1.5,.35,.98,.12),(-1.54,-2.3,.55,.98,.10)):      # pale plates by the bay (EndGame)
            xm = (a+b)/2; w = station(xm)[4]-low_cut(xm)[0]; on_hull(U, xm, 'belly', (u0+u1)/2, sd, abs(b-a)/2, w*(u1-u0)/2, h, 'panel', .8, bevel=.08)
    if near:
        arc = [Vector((lerp(2.0, .60, t) - .10*math.sin(math.pi*t), lerp(.40, 1.04, t) + .05*math.sin(math.pi*t), lerp(-.76, -.56, t) - .10*math.sin(math.pi*t))) for t in (i/6 for i in range(7))]
        for p, q in zip(arc, arc[1:]): bar(U, p, q, .028, 'beam', 4, 1.2); bar(U, p + Vector((-.05,.03,.05)), q + Vector((-.05,.03,.05)), .016, 'beam', 4, .9)
        for i in (1, 3, 5): bar(U, arc[i], arc[i] + Vector((-.14, -.10, .16)), .034, 'panel', 4, .9)
    for x in (4.12, 1.9, -1.75):                          # curved cross ribs under the belly
        s = station(x); pr = [(-s[4]-.05, s[5]+.04), (-s[4]*.5, s[5]-.10), (0, s[5]-.13), (s[4]*.5, s[5]-.10), (s[4]+.05, s[5]+.04)]
        for p, q in zip(pr, pr[1:]):
            lo = [Vector((x-.06, p[0], p[1])), Vector((x+.06, p[0], p[1])), Vector((x+.06, q[0], q[1])), Vector((x-.06, q[0], q[1]))]; up = [v + Z*.12 for v in lo]
            U.face(lo[::-1], 'beam', .9); U.face(up, 'beam', .7); solid(lo + up, CUBE)
            for i, j in ((0,3),(2,1)): U.face([lo[i], lo[j], up[j], up[i]], 'beam', .8)
    # ---- clutter on the flanks and the belly
    G = part('greebles'); R = random.Random(seed+6)
    def scatter(count, xr, face, ur, sx, su, h, mats, skip=None):
        for i in range(count):
            x, u, sd = R.uniform(*xr), R.uniform(*ur), R.choice((1,-1)); a, b, c, mt, tt, bv = R.uniform(*sx), R.uniform(*su), R.uniform(*h), R.choice(mats), R.uniform(.55, 1.5), R.choice((0,0,.2))
            if (skip and skip(x, u, sd)) or not (near or i % 6 == 0): continue
            z = 1.35 if near else 2.0; on_hull(G, x, face, u, sd, a*z, b*z, c, mt, tt, bevel=bv)
    scatter(230, (-1.35, 1.9), 'side', (0.14, 1), (.012,.08), (.012,.05), (.02,.08), ('greeble','dark','hull','greeble'), lambda x, u, sd: (-.62 < x < .57 and u < .94) or (sd < 0 and 1.42 < x < 1.62))
    scatter(36, (-3.4, -1.45), 'side', (0, 1), (.02,.10), (.006,.018), (.018,.026), ('greeble','dark'))
    scatter(175, (-3.3, 4.9), 'low', (0, 1), (.03,.20), (.008,.025), (.05,.10), ('greeble','dark','dark','beam'), lambda x,u,s: BAY_WELL[0] < x < BAY_WELL[1])
    scatter(330, (-3.2, 4.1), 'belly', (0, 1), (.04,.18), (.012,.04), (.04,.13), ('greeble','beam','dark','dark'), lambda x,u,s: BAY_WELL[0]-.28 < x < BAY_WELL[1]+.28)
    for i in range(38 if near else 8):                    # tail clutter
        t = R.uniform(math.pi*1.25, math.pi*1.75); d = Vector((0, math.cos(t), math.sin(t))); box(G, Vector((R.uniform(-3.8,-2.7), 0, .02)) + d*.205, X, X.cross(d), d, R.uniform(.03,.12), R.uniform(.02,.05), R.uniform(.04,.07), R.choice(('greeble','dark','hull')), R.uniform(.6,1.5))
    # ---- lights
    W = part('lights'); R = random.Random(seed+7)
    for i in range(60 if near else 24):
        x, sd = R.gauss(R.choice((1.3,.7,-.7,-1.1)), .25), R.choice((1,-1)); u = R.uniform(.05, 1)
        if x > 1.8 or x < -1.35 or (-.62 < x < .57 and u < .94) or (sd < 0 and 1.46 < x < 1.54): continue      # the last leaves no slot beside a rib
        on_hull(W, x, 'side', u, sd, .015, .007, R.uniform(.05,.08), 'win_red')
    for sd in (1, -1):
        for g in range(16):
            x = lerp(3.8, -3.1, g/15) + R.uniform(-.1,.1)
            if BAY_WELL[0]-.35 < x < BAY_WELL[1]+.1: continue
            for i in range(3):
                for f, u in (('belly', .28), ('low', .80)):
                    if R.random() < (.8 if f == 'belly' else .12) and (near or i == 0): on_hull(W, x + i*.085, f, u, sd, .02 if near else .04, .010, .055 if f == 'belly' else .11, 'win_green')
    cbox(W, (4.545,-.005,.05), (4.555,.005,.10), 'lamp_cyan'); cbox(W, (1.715,-.01,.39), (1.735,.01,.42), 'lamp_cyan')
    for sd in (1,-1): cbox(W, (3.2, sd*.725-.02, -.18), (3.25, sd*.725+.02, -.14), 'lamp_cyan')
    # ---- the middle deck's blocks: cover with 2 m and more between them, and streets
    DK = part('deck'); R = random.Random(seed+8); pit = 2.4; cell = 7.4
    x0, x1, y0, y1 = STAIR; lx, ly, ls = LIFT; houses = [(x0-5, x1+9, y0-6, y1+9), (lx-ls/2-6, lx+ls/2+6, ly-ls/2-9, ly+ls/2+9)]
    def free(a, b, c, d):          # may a block stand on x a..b, y c..d (metres)?
        def hit(p, q, r, s): return a < q and b > p and c < s and d > r
        xm, ym = (a+b)/2, (c+d)/2; e = station(max(a, b)*m)[0]*k
        if max(abs(c), abs(d)) > e - 3.2: return False                                               # the way along the deck's edge
        if math.hypot(max(abs(xm - DISC_X*k) - (b-a)/2, 0), max(abs(ym) - (d-c)/2, 0)) < (DISC_R+.09)*k + 3: return False
        if math.hypot(max(abs(xm - 1.32*k) - (b-a)/2, 0), max(abs(ym) - (d-c)/2, 0)) < .30*k + 3: return False
        if hit((BRIDGE_X-.52)*k-3, (BRIDGE_X+.46)*k+3, -.26*k-2.5, .26*k+2.5) or hit(1.60*k-3, 1.82*k+3, -.2*k-3, .2*k+3) or b > CAGE[0]*k - 3 or a < -1.40*k: return False
        if hit(-72, -20, -8, 8) or any(hit(*h) for h in houses): return False                        # the forward ramp's foot, the doors
        if hit(-20, 160, 27, 30.5) or hit(-20, 160, -30.5, -27) or hit(-58, -20, 21, 24.5) or hit(-58, -20, -24.5, -21): return False     # two streets past the bridge
        if -.68*k < xm < .60*k and max(abs(c), abs(d)) > .70*station(xm*m)[0]*k - 1: return False      # the swollen panels
        return True
    gx = -112.; row = 0
    while gx < 150:
        gy = -52. + (0, 2.6, 1.2)[row % 3]; row += 1
        while gy < 50:
            w, d = cell - pit, cell - pit
            if not free(gx, gx + w, gy, gy + d): gy += .8; continue           # slide on to the next free place
            if R.random() < .30 and free(gx, gx + 2*cell - pit, gy, gy + d): w += cell
            h = R.choice((1.2, 1.2, 2.2, 3.2, 4.5, 6.0)); mt = R.choice(('greeble','greeble','hull','beam','panel')); tt = R.uniform(.7, 1.5) * (.55 if mt == 'panel' else 1); it = [(R.random(), R.random(), R.uniform(.5,1.4), R.uniform(.5,1.2), R.uniform(.4,1.6), R.choice(('greeble','dark','beam')), R.random()) for _ in range(4)]
            if free(gx, gx + w, gy, gy + d) and all(not (gx < q[1] + pit*.95 and gx + w > q[0] - pit*.95 and gy < q[3] + pit*.95 and gy + d > q[2] - pit*.95) for q in houses[2:]):
                houses.append((gx, gx + w, gy, gy + d)); zz = min(zdk(gx), zdk(gx+w)) - .3; cbox(DK, at(gx, gy, zz), at(gx+w, gy+d, zz + .3 + h), mt, tt)
                if near:
                    for a, b, sx, sy, hh, m2, l in it: px, py = lerp(gx+sx, gx+w-sx, a), lerp(gy+sy, gy+d-sy, b); cbox(DK, at(px-sx, py-sy, zz+.2+h), at(px+sx, py+sy, zz+.3+h+hh), m2, tt)
                    if it[0][6] < .45 and h > 2: yy = gy - .06 if gy > 0 else gy + d - .06; cbox(W, at(gx+1, yy, zz+1.9), at(gx+2.2, yy+.12, zz+2.3), 'win_red')
            gy += cell
        gx += cell
    for i in range(620 if near else 60):                  # low plates and pipe covers between the blocks, up to .2 m: drawn only, stepped over
        x, y, sx, sy, hh, mt, tt = R.uniform(-1.38*k, 1.83*k), R.uniform(-52, 52), R.uniform(.5, 3.2), R.uniform(.3, 1.6), R.uniform(.05, .2), R.choice(('greeble','greeble','beam','hull','panel')), R.uniform(.7, 2.2)
        if i % 5 == 0: sx, sy = R.uniform(4, 11), .22
        if i % 2: sx, sy = sy, sx
        e = station(x*m)[0]*k - 1.5; s = 1 if near else 2.2; sx *= s; sy *= s
        if abs(y) + sy > e or math.hypot(x - DISC_X*k, y) < 30 or math.hypot(x - 1.32*k, y) < 27 or any(q[0]-2.5 < x+sx and x-sx < q[1]+4 and q[2]-2.5 < y+sy and y-sy < q[3]+4 for q in ((x0, x1, y0, y1), (lx-ls/2, lx+ls/2, ly-ls/2, ly+ls/2), ((BRIDGE_X-.52)*k, (BRIDGE_X+.46)*k, -.26*k, .26*k))) or x + sx > CAGE[0]*k - 1: continue
        box(DK, at(x, y, zdk(x)-.03), X, Y, Z, sx*m, sy*m, (hh+.03)*m, mt, tt*(.45 if mt == 'panel' else 1), col=False)
    # ---- what people use: from here on in metres
    if near: people(part, at, k, m, zdk)
    objs = [p.make(coll) for p in parts.values()]; root = bpy.data.objects.new(coll.name + '_root', None); coll.objects.link(root)
    for o in objs: o.parent = root
    s = SOLID; SOLID = None; return coll, objs, root, s

# ---------------------------------------------------------------- walkway, rooms, lift, stair, ramps, rails, cover
MOVING = {}      # the lift's parts: name -> (origin in metres, drawn part, its solids, other stop's offset)
def people(part, at, k, m, zdk):
    """All that is made for a body on foot. Every number here is in metres."""
    R = random.Random(41); bay = BAY[0]*k; rb = BAY[1]*k; F = FLOOR; C0 = at(bay, 0, 0); NO = Part('unused', k)
    WK, RM, ST_, DE, LT = part('walkway'), part('rooms'), part('stairs'), part('deck_fittings'), part('room_lights')
    def cb(P, x0, x1, y0, y1, z0, z1, mat, tint=1, col=None, top=None): cbox(P, at(min(x0,x1), min(y0,y1), z0), at(max(x0,x1), max(y0,y1), z1), mat, tint, col=col, top=top)
    def rad(P, deg, r, side, z, sr, ss, h, mat, tint=1, **q):       # a box on the walkway: at angle and radius, sr along the radius
        a = math.radians(deg); d = Vector((math.cos(a), math.sin(a), 0)); t = Vector((-d.y, d.x, 0)); box(P, C0 + d*r*m + t*side*m + Z*z*m, d, t, Z, sr*m, ss*m, h*m, mat, tint, **q)
    def crate(P, x, y, z, s, h, mat='greeble', tint=1.6):           # a crate with a lid and a band
        cb(P, x-s/2, x+s/2, y-s/2, y+s/2, z, z+h, mat, tint, True); cb(P, x-s/2-.04, x+s/2+.04, y-.12, y+.12, z, z+h+.04, 'orange', .8, False)
    # ---- the walkway round the bay
    n = 48; tube(WK, C0, WALK_IN*m, rb*m, (F-.5)*m, F*m, n, 'beam', 1.6, 'floor', col=False); tube(NO, C0, WALK_IN*m, (rb+.5)*m, (F-.5)*m, F*m, n, 'beam')
    jets = (0, 270); ha = math.degrees(math.asin(JETTY_W/2/WALK_IN))
    for a, b in ((ha, 270-ha), (270+ha, 360-ha)):                   # its parapet, open at the jetties
        tube(WK, C0, WALK_IN*m, (WALK_IN+RAIL_T)*m, F*m, (F+RAIL_H)*m, max(4, round((b-a)/7.5)), 'panel', .55, 'orange', math.radians(a), math.radians(b))
    for i in range(24):                                             # brackets under it
        a = math.radians(15*i + 7.5); d = Vector((math.cos(a), math.sin(a), 0)); prism(WK, [(WALK_IN*m+.004, (F-.5)*m), (rb*m-.001, (F-3.6)*m), (rb*m-.001, (F-.5)*m)], -.3*m, .3*m, 'beam', 1.6, (C0, d, Vector((-d.y, d.x, 0))))
    for i in range(24):                                             # lamps on the wall, and a warm line under the rail
        a = 15*i + 7.5
        if min(abs((a - q + 180) % 360 - 180) for q in (0, 270, 180)) > 14: rad(LT, a, rb-.12, 0, F+3.1, .06, 1.1, .16, 'glow', col=False); rad(WK, a, rb-.10, 0, F+2.95, .1, 1.3, .12, 'dark', 2, col=False)
        if i % 2 and min(abs((a - q + 180) % 360 - 180) for q in (0, 270)) > 10: rad(LT, a, WALK_IN-.03, 0, F-.32, .04, .5, .14, 'lamp', col=False)
    for a, r, s1, s2, h, mt in ((28,40.3,.8,1.5,1.25,'greeble'),(47,37.2,.8,.8,1.2,'greeble'),(66,40.4,.7,2.2,1.9,'wall'),(90,37.2,.8,1.2,1.2,'greeble'),(112,40.3,.8,.8,1.3,'greeble'),(135,37.2,.8,1.6,1.2,'greeble'),(156,40.4,.7,1.8,1.9,'wall'),
        (204,40.4,.7,1.8,1.9,'wall'),(224,37.2,.8,1.2,1.2,'greeble'),(244,40.3,.8,1.4,1.25,'greeble'),(300,40.4,.7,1.6,1.9,'wall'),(318,37.2,.8,1.2,1.2,'greeble'),(336,40.3,.8,.8,1.3,'greeble')):    # cover: at least 3.3 m left beside it
        rad(WK, a, r, 0, F, s1, s2, h, mt, 1.7, col=True); rad(WK, a, r, 0, F, s1+.04, .14, h+.05, 'orange', .8, col=False)
    for i in range(24):                                             # ribs and pipes on the bay's wall under the walkway, flat enough to be drawn only
        rad(WK, 15*i, rb-.12, 0, F-28, .14, .35, 27.4, 'beam', 1.9, col=False)
        if i % 3 == 0: rad(WK, 15*i+4, rb-.14, 0, F-26, .16, .16, 25.4, 'greeble', 2.6, col=False)
        if min(abs((15*i - q + 180) % 360 - 180) for q in (0, 270, 180)) > 14: rad(WK, 15*i, rb-.12, 0, F, .14, .3, 12.6, 'beam', 1.9, col=False)
    # ---- two jetties, and the docks behind them
    for deg in jets:
        a = math.radians(deg); d = Vector((round(math.cos(a)), round(math.sin(a)), 0)); t = Vector((-d.y, d.x, 0)); w = JETTY_W/2
        rc = (JETTY_IN + WALK_IN + .3)/2; box(WK, C0 + d*rc*m + Z*(F-.5)*m, d, t, Z, (WALK_IN+.3-JETTY_IN)/2*m, w*m, .5*m, 'beam', 1.6, True, col=True, top='floor')
        box(WK, C0 + d*(JETTY_IN+.3)*m + Z*F*m, d, t, Z, .3*m, w*m, .02*m, 'mark', 1, col=False)
        for s in (-1, 1): box(WK, C0 + d*((JETTY_IN+WALK_IN)/2+.1)*m + t*s*(w-.1)*m + Z*F*m, d, t, Z, (WALK_IN-JETTY_IN+.2)/2*m, .1*m, RAIL_H*m, 'panel', .55, col=True, top='orange'); box(LT, C0 + d*(JETTY_IN+.02)*m + t*s*(w-.6)*m + Z*(F-.36)*m, d, t, Z, .05*m, .3*m, .16*m, 'lamp', col=False)
        far = 47.5 if deg == 0 else 51.
        for s in (-1, 1):
            for r in (43.4, far-2.2): box(RM, C0 + d*r*m + t*s*8.6*m + Z*F*m, d, t, Z, .4*m, .4*m, 15*m, 'beam', 1.8, col=True)
            box(LT, C0 + d*(far-.06)*m + t*s*5*m + Z*(F+3.4)*m, d, t, Z, .06*m, 1.6*m, .22*m, 'glow', col=False)
            box(RM, C0 + d*(far-1.1)*m + t*s*5.6*m + Z*F*m, d, t, Z, .8*m, 1.4*m, 1.25*m, 'greeble', 1.8, col=True)
        box(RM, C0 + d*(far-.15)*m + Z*F*m, d, t, Z, .15*m, 2.4*m, 3.4*m, 'wall', 1.6, col=True)
    # ---- the corridor and the hall
    hx0, hx1, hy, hh = HALL
    def gate(c, along, thru, w, h, z):                              # a door's frame on the wall it stands in; thru points out of the wall
        for s in (-1, 1): box(RM, c + along*s*(w/2+.2)*m + Z*z*m, along, thru, Z, .2*m, .14*m, (h+.4)*m, 'orange', 1.1, col=False)
        box(RM, c + Z*(z+h)*m, along, thru, Z, w/2*m, .14*m, .4*m, 'orange', 1.1, True, col=False); box(LT, c + thru*.15*m + Z*(z+h+.12)*m, along, thru, Z, .8*m, .02*m, .16*m, 'lamp_cyan', col=False)
    xb = bay - math.sqrt(rb*rb - 6.25)
    gate(at(xb+.05, 0, 0), Y, X, CORRIDOR_W, CORRIDOR_H, F); gate(at(hx1, 0, 0), Y, -X, CORRIDOR_W, CORRIDOR_H, F)
    crate(RM, -69.6, 1.75, F, 1.3, 1.2); cb(LT, xb-1.5, hx1+1.5, -.15, .15, F+CORRIDOR_H-.08, F+CORRIDOR_H+.1, 'glow', col=False)
    lx, ly, ls = LIFT; x0, x1, y0, y1 = STAIR; xm = (hx0+hx1)/2; dx = x1 - .05 - DOOR_W/2
    for y in (-24, -13, 13, 24): cb(RM, xm-.5, xm+.5, y-.5, y+.5, F, F+hh+.05, 'beam', 2.4, True); cb(RM, xm-.56, xm+.56, y-.56, y+.56, F, F+.9, 'orange', .9, False)
    for y in (-28, -18.5, -7, 7, 18.5, 28): cb(LT, xm-2.5, xm+2.5, y-.14, y+.14, F+hh-.07, F+hh+.1, 'glow', col=False)
    for x, y, s, h in ((-83.9,-9,1.5,1.3),(-83.9,-7.3,1.3,1.2),(-74.1,-17,1.5,1.3),(-83.9,17,1.5,1.3),(-74.1,9,1.4,1.2),(-83.9,27,1.3,1.2),(-74.1,-27,1.4,1.2),(-79,3.2,1.5,1.25),(-79,-3.2,1.5,1.25)): crate(RM, x, y, F, s, h)
    for y in (-22, 0, 22): cb(RM, hx0, hx0+.5, y-2, y+2, F, F+2.4, 'wall', 1.8, True); cb(LT, hx0+.5, hx0+.54, y-1.2, y+1.2, F+1.5, F+1.8, 'win_green', col=False)
    for i in range(13):                                             # ribs and pipe runs on the hall's walls
        y = -30 + 5*i
        if abs(y) > 3: cb(RM, hx1-.12, hx1, y-.2, y+.2, F, F+hh, 'beam', 2.6, False)
        if min(abs(y-q) for q in (-22, 0, 22)) > 2.3: cb(RM, hx0, hx0+.12, y-.2, y+.2, F, F+hh, 'beam', 2.6, False)
    for z, q in ((3.75, .13), (4.1, .09)): cb(RM, hx0, hx0+2*q, -hy, hy, F+z-q, F+z+q, 'greeble', 3, False); cb(RM, hx1-2*q, hx1, -hy, hy, F+z+.25-q, F+z+.25+q, 'orange', .5, False) if z > 4 else None
    gate(at(lx, -hy, 0), X, Y, DOOR_W, DOOR_H, F); gate(at(dx, hy, 0), X, -Y, DOOR_W-.1, DOOR_H, F)
    # ---- the stair: flights up in one lane and back in the other, round a solid wall
    top = zdk(x1); nf, ns, tr, ld = STAIR_FLIGHTS, STAIR_STEPS, STAIR_TREAD, STAIR_LAND; rise = (top - F)/(nf*ns); ym = (y0+y1)/2; fl = ns*rise; xa, xb_ = x1 - ld, x0 + ld
    for i in range(nf):
        z0 = F + i*fl; up = i % 2 == 0; s = -1 if up else 1; xs = xa if up else xb_; l0, l1 = (y0-.05, ym-.2) if up else (ym+.2, y1+.05); pr = []
        for j in range(ns): pr += [(xs + s*j*tr, z0 + j*rise), (xs + s*j*tr, z0 + (j+1)*rise)]
        xe = xs + s*ns*tr; pr += [(xe, z0 + fl)]
        pr += [(xe, F - .1), (xs, F - .1)] if i < 2 else [(xe, z0 + fl - .35), (xs, z0 - .35)]
        prism(ST_, [(x*m, z*m) for x, z in pr], l0*m, l1*m, 'step', 1.0, None, ['mark' if j % 2 == 0 and j in (0, 2*ns-2) else 'step' for j in range(2*ns)] + ['wall']*3)
        z1 = z0 + fl; a, b = (x0-.05, xb_) if up else (xa, x1+.05); cb(ST_, a, b, y0-.05, y1+.05, F-.1 if i == 0 else z1-.35, z1, 'wall', 1.5, True, 'floor')
        yl = y0+.03 if up else y1-.03; cb(LT, (xs+xe)/2-1, (xs+xe)/2+1, yl-.05, yl+.05, z0+fl/2+2.5, z0+fl/2+2.7, 'glow', col=False)
        for q in ((x0+.03,) if up else (x1-.03,)): cb(LT, q-.05, q+.05, ym-1, ym+1, z1+2.6, z1+2.8, 'glow' if i < nf-1 else 'lamp_cyan', col=False) if i < nf-1 else None
    cb(ST_, xb_, xa, ym-.2, ym+.2, F-.1, top+RAIL_H, 'wall', 1.9, True, 'orange')
    cb(ST_, xa, xa+.2, y0-.05, ym+.2, top, top+RAIL_H, 'panel', .55, True, 'orange')              # the rail at the top landing's open edge
    # ---- the two deckhouses
    def house(x0, x1, y0, y1, h, door, floor):                      # walls .4 m thick round a well; door: '+x' or '+y', its middle
        t = .4; zb = floor - .4; zt = floor + h; side, mid = door; w = DOOR_W/2; zd = floor + DOOR_H; W_ = lambda *a: cb(ST_, *a, 'panel', .9, True)
        W_(x0-t, x0, y0-t, y1+t, zb, zt); W_(x0, x1, y0-t, y0, zb, zt)
        if side == '+x':
            W_(x0, x1, y1, y1+t, zb, zt); W_(x1, x1+t, y0-t, mid-w, zb, zt); W_(x1, x1+t, mid+w, y1+t, zb, zt); W_(x1, x1+t, mid-w, mid+w, zd, zt); cb(ST_, x1-.02, x1+t, mid-w, mid+w, zb, zdk(x1), 'floor', 1, True)
            gate(at(x1+t, mid, 0), Y, X, DOOR_W, DOOR_H, floor)
        else:
            W_(x1, x1+t, y0-t, y1+t, zb, zt); W_(x0, mid-w, y1, y1+t, zb, zt); W_(mid+w, x1, y1, y1+t, zb, zt); W_(mid-w, mid+w, y1, y1+t, zd, zt); cb(ST_, mid-w, mid+w, y1-.02, y1+t, zb, floor, 'floor', 1, True)
            gate(at(mid, y1+t, 0), X, Y, DOOR_W, DOOR_H, floor)
        cb(ST_, x0-t-.3, x1+t+.3, y0-t-.3, y1+t+.3, zt, zt+.45, 'hull', 2, True); cb(ST_, x0+1, x0+3, y0+1, y0+3, zt+.45, zt+1.3, 'greeble', 1.5, True); cb(LT, (x0+x1)/2-1.4, (x0+x1)/2+1.4, (y0+y1)/2-.15, (y0+y1)/2+.15, zt-.08, zt+.1, 'glow', col=False)
    house(x0, x1, y0, y1, 4.4, ('+x', ym+1.2), top); up_ = zdk(lx); house(lx-ls/2, lx+ls/2, ly-ls/2, ly+ls/2, 4.4, ('+y', lx), up_)
    # ---- the lift: platform and two doors are parts of their own, at their own origins
    global SOLID
    MOVING.clear(); keep = SOLID
    def moving(name, origin, stop, draw):
        SOLID_ = Solids(k); P = Part(name, k); globals()['SOLID'] = SOLID_; draw(P); globals()['SOLID'] = keep; MOVING[name] = (origin, P, SOLID_, stop)
    h = ls/2 - .05
    def platform(P):                                                # its origin is the middle of its top, where feet stand
        cb(P, -h, h, -h, h, -LIFT_T, 0, 'beam', 1.5, True, 'floor')
        for s in (-1, 1): cb(P, s*h, s*(h-.15), -h, h, 0, RAIL_H, 'panel', .55, True, 'orange')
        cb(P, -h, h, -h, -h+.15, 0, RAIL_H, 'panel', .55, True, 'orange'); cb(P, -h+.15, h-.15, h-.35, h, 0, .02, 'mark', 1, False); cb(P, h-.75, h-.2, h-1., h-.6, 0, 1.2, 'orange', 1, True); cb(P, h-.7, h-.25, h-.6, h-.57, .8, 1.1, 'win_green', col=False)
    moving('lift_platform', (lx, ly, F), (0, 0, up_-F), platform); w = DOOR_W/2
    def leaf(P): cb(P, -w-.1, w+.1, -.08, .08, 0, DOOR_H+.1, 'panel', .8, True); cb(P, -w-.1, w+.1, -.1, .1, 1.1, 1.4, 'orange', 1, False)
    moving('lift_door_top', (lx, ly+ls/2+.12, up_), (DOOR_W+.2, 0, 0), leaf)          # shut until the lift works
    moving('lift_door_bottom', (lx-DOOR_W-.75, -hy+.08, F), (DOOR_W+.75, 0, 0), leaf)     # stands open, beside its door
    # ---- the pad's three ramps and its low walls
    px, ro, pz = DISC_X*k, (DISC_R+.03)*k, DISC_Z*k; tn = math.tan(math.radians(RAMP_ANGLE)); PD = at(px, 0, 0); w = RAMP_W/2
    for deg in (0, 150, 210):
        a = math.radians(deg); d = Vector((math.cos(a), math.sin(a), 0)); t = Vector((-d.y, d.x, 0)); low = min(zdk(px + d.x*r) for r in (30, 45)) - .25; rf = ro + (pz-low)/tn
        prism(DE, [(q*m, z*m) for q, z in ((ro-1, low-1), (rf, low-1), (rf, low), (ro, pz-.01), (ro-1, pz-.01))], -w*m, w*m, 'panel', .6, (PD, d, t), ['panel','panel','floor','floor','panel'])
        for s in (-1, 1): prism(DE, [(q*m, z*m) for q, z in ((ro+.1, pz-.6), (rf-1.5, low+.2), (rf-1.5, low+.8+RAIL_H), (ro+.1, pz+RAIL_H))], (s*w-.125)*m, (s*w+.125)*m, 'panel', .7, (PD, d, t), ['panel','panel','orange','panel'])
    for a, b in ((14, 48), (62, 98), (112, 136), (164, 196), (224, 248), (262, 298), (312, 346)): tube(DE, PD, (ro-.9)*m, (ro-.5)*m, (pz-.05)*m, (pz+RAIL_H)*m, max(2, round((b-a)/9)), 'panel', .7, 'orange', math.radians(a), math.radians(b))
    for i in range(16): a = 2*math.pi*(i+.5)/16; cb(LT, px+math.cos(a)*20.2-.15, px+math.cos(a)*20.2+.15, math.sin(a)*20.2-.15, math.sin(a)*20.2+.15, pz-.02, pz+.08, 'lamp_cyan', col=False)
    # ---- the yard's ramps, down 14 m
    c0, c1 = CAGE[0]*k, CAGE[1]*k; dp = RECESS*k
    def ramp(xt, s, ya, yb, open_):                                 # from the deck at xt, down along s
        zt = zdk(xt); zb = min(zdk(xt), zdk(xt + s*27)) - dp; l = (zt - zb + .3)/tn
        prism(DE, [(q*m, z*m) for q, z in ((xt-s*.6, zb-1), (xt+s*l, zb-1), (xt+s*l, zb-.3), (xt, zt), (xt-s*.6, zt))], ya*m, yb*m, 'panel', .6, None, ['panel','panel','floor','floor','panel'])
        for y in open_: prism(DE, [(q*m, z*m) for q, z in ((xt, zt-.6), (xt+s*(l-1.5), zb+.2), (xt+s*(l-1.5), zb+.5+RAIL_H), (xt, zt+RAIL_H))], (y-.125)*m, (y+.125)*m, 'panel', .7, None, ['panel','panel','orange','panel'])
    for s in (1, -1): ramp(c0, 1, min(s*29, s*37), max(s*29, s*37), (s*29.1,))
    ramp(c1, -1, -4, 4, (-3.9, 3.9))
    for sd in (-1, 1):                                              # rails along the yard's edge, open at the ramps
        for a, b in ((c0+3, c0+30), (c0+34, c0+62), (c0+66, c1-3)):
            p, q = [Vector((x*m, sd*(station(x*m)[0]*.78 + .25*m), deck_z(x*m))) for x in (a, b)]; e = (q-p).normalized(); box(DE, (p+q)/2 - Z*.1*m, e, Z.cross(e).normalized(), Z, (q-p).length/2, .12*m, (RAIL_H+.1)*m, 'panel', .7, col=True, top='orange')
        cb(DE, c0-.4, c0-.15, sd*28.8, sd*3, zdk(c0)-.1, zdk(c0)+RAIL_H, 'panel', .7, True, 'orange'); yb = station(c1*m)[0]*.78*k; cb(DE, c1+.15, c1+.4, sd*4.2, sd*yb, zdk(c1)-.1, zdk(c1)+RAIL_H, 'panel', .7, True, 'orange')
    # ---- the bulwark along the deck's edge, with gaps
    x = -3.47*k
    while x < 4.55*k:
        a, b = x, min(x + 26, 4.6*k); g = 2.0 if int((x + 400)//28) % 2 else 4.5; x = b + g
        if b > -.70*k and a < .62*k: continue
        for sd in (-1, 1):
            cutp = [s_[0]*k for s_ in ST if a + 2 < s_[0]*k < b - 2]; seg = [a] + sorted(cutp) + [b]
            for u, v in zip(seg, seg[1:]):
                p, q = [Vector((z*m, sd*(station(z*m)[0] - .30*m), deck_z(z*m))) for z in (u, v)]; e = (q-p).normalized(); box(DE, (p+q)/2 - Z*.15*m, e, Z.cross(e).normalized(), Z, (q-p).length/2, .15*m, (RAIL_H+.15)*m, 'panel', .8, col=True, top='orange')
    for sd in (-1, 1): cb(DE, -3.495*k, -3.495*k+.3, sd*.215*k, sd*.325*k, zdk(-3.49*k)-.2, zdk(-3.49*k)+RAIL_H, 'panel', .8, True, 'orange')
    # ---- low cover, vents and hatches on the after strips, the bow and the pad's approaches
    def fitting(x, y, kind, yaw, z=None):
        z = zdk(x) - .15 if z is None else z; c = at(x, y, z); e = Vector((math.cos(yaw), math.sin(yaw), 0)); g = Vector((-e.y, e.x, 0)); q = .15 + .2
        if kind == 'wall': box(DE, c, e, g, Z, 1.5*m, .3*m, (q+1.1)*m, 'panel', .8, col=True, top='orange')
        elif kind == 'vent':
            box(DE, c, e, g, Z, 1.1*m, 1.1*m, (q+1.3)*m, 'greeble', 2.2, col=True); box(DE, c + Z*(q+1.3)*m, e, g, Z, 1.25*m, 1.25*m, .18*m, 'panel', .8, True, col=False)
            for i in (-.6, 0, .6): box(DE, c + g*1.1*m + Z*(q+.35+i*.4)*m, e, X.cross(e) if 0 else Z, g, .8*m, .06*m, .05*m, 'dark', 1, col=False)
        elif kind == 'hatch':
            box(DE, c, e, g, Z, .9*m, .9*m, (.15+.32)*m, 'beam', 2.4, col=False); box(DE, c + Z*.47*m, e, g, Z, .7*m, .7*m, .05*m, 'orange', .8, col=False)
        else: box(DE, c, e, g, Z, .9*m, .9*m, (q+1.2)*m, 'greeble', 1.8, col=True); box(DE, c, e, g, Z, .94*m, .15*m, (q+1.24)*m, 'orange', .8, col=False)
    kinds = ('wall', 'vent', 'wall', 'crate', 'hatch', 'wall')
    for sd in (-1, 1):
        x = -3.35*k; i = 0
        while x < -1.72*k:
            lo, hi = top_cut(x*m)[0]*k + 2.5, station(x*m)[0]*k - 3.5; y = lerp(lo, hi, (i*.41 + (.25 if sd > 0 else 0)) % 1) if hi - lo > 5 else (lo+hi)/2
            if hi - lo > 3: fitting(x, sd*y, kinds[(i + (sd > 0)) % 6], (.0, 1.57, .5)[i % 3])
            x += 8.5; i += 1
        x = 3.16*k; i = 0
        while x < 4.5*k:
            hi = station(x*m)[0]*k - 4; fitting(x, sd*lerp(5.5 if x < 268 else 2, hi, (i*.37 + (.3 if sd > 0 else 0)) % 1), kinds[(i + 2*(sd > 0)) % 6], (1.57, .0, .6)[i % 3]); x += 9; i += 1
        for x, y in ((2.0*k, 40), (2.45*k, 35), (2.8*k, 31)): pass
        for x, y, q in ((205, 16, 'crate'), (222, 14, 'wall'), (196, 8, 'wall'), (187.7, 26, 'wall'), (236, 14, 'vent')): fitting(x, sd*y, q, 1.57, zdk(x) - dp - .15)
    for x, y, q in ((-60, 14, 'wall'), (-60, -14, 'wall'), (-42, 12, 'crate'), (-42, -12, 'crate'), (-62, 27, 'hatch'), (-122, 0, 'vent'), (-126, 9, 'wall'), (-126, -9, 'wall'), (-108, 33, 'vent'), (-108, -33, 'vent'), (-96, 36, 'wall'), (-96, -36, 'wall')): fitting(x, y, q, 1.57)
    if NO: SOLID = keep

# ---------------------------------------------------------------- writing it out
def tris(objs): return {o.name: sum(len(p.vertices) - 2 for p in o.data.polygons) for o in objs if o.type == 'MESH'}
def ship(lod='near', scale=SCALE, name=None):
    """build(), with the lift's parts as objects at their own origins and, for 'near', the collision as objects of its own."""
    coll, objs, root, sol = build(lod, scale, name); col = None
    if sol:
        col = bpy.data.collections.new(coll.name + '_collision'); bpy.context.scene.collection.children.link(col); c = sol.make('col_ship', col)
        for n, (o, P, S, stop) in MOVING.items():
            a = P.make(coll); b = S.make('col_' + n, col); a.location = b.location = o; a.parent = root; objs.append(a)
            for q in (a, b): q['other_stop_offset_m'] = [float(v) for v in stop]
    return coll, objs, root, col, sol
def main():
    argv = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
    opt = lambda n, d: argv[argv.index(n)+1] if n in argv else d
    out = opt('--out', os.path.dirname(os.path.abspath(__file__))); sc = float(opt('--scale', SCALE))
    bpy.ops.wm.read_factory_settings(use_empty=True); materials()
    nc, no, nr, col, sol = ship('near', sc); fc, fo, fr, _, _ = ship('far', sc)
    a, b, c = tris(no), tris(fo), tris(col.objects); print('TRIS near', sum(a.values()), a); print('TRIS far', sum(b.values()), b); print('TRIS collision', sum(c.values()), c, 'solids', len(sol.all))
    if '--no-save' in argv: return
    for cc, f, kw in ((nc, 'capital-ship.glb', dict(export_image_format='JPEG', export_image_quality=88, export_jpeg_quality=88)), (fc, 'capital-ship-far.glb', dict(export_image_format='NONE')), (col, 'capital-ship-collision.glb', dict(export_materials='NONE', export_normals=False, export_texcoords=False))):
        for o in bpy.context.scene.objects: o.select_set(o.name in cc.objects)
        bpy.ops.export_scene.gltf(filepath=os.path.join(out, f), use_selection=True, export_yup=True, export_apply=True, export_extras=True, **kw); print('WROTE', f, os.path.getsize(os.path.join(out, f)))
    for q in (fc, col): q.hide_render = True; bpy.context.view_layer.layer_collection.children[q.name].hide_viewport = True
    bpy.context.preferences.filepaths.save_version = 0; bpy.ops.wm.save_as_mainfile(filepath=os.path.join(out, 'capital-ship.blend'), compress=True)
if __name__ == '__main__': main()
