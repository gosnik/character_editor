"""Generate the ranger's hooded cloak and strapped boot shafts as UV-mapped OBJs
around the neutral wardrobe template (Y-up, metres, hip origin, +Z front)."""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

body_path, out = sys.argv[1], sys.argv[2]
rng = np.random.default_rng(7)

# ---------- template body ----------
V, F = [], []
for line in open(body_path):
    if line.startswith('v '):
        V.append([float(t) for t in line.split()[1:4]])
    elif line.startswith('f '):
        F.append([int(t.split('/')[0]) - 1 for t in line.split()[1:]])
V = np.array(V)
F = np.array(F)  # quads
N = np.zeros_like(V)
for a, b, c in ((0, 1, 2), (0, 2, 3)):
    n = np.cross(V[F[:, b]] - V[F[:, a]], V[F[:, c]] - V[F[:, a]])
    for k in (a, b, c):
        np.add.at(N, F[:, k], n)
N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9)
used = np.zeros(len(V), bool)
used[F.ravel()] = True


class Mesh:
    def __init__(self):
        self.v, self.uv, self.f = [], [], []

    def add(self, verts, uvs, faces, double=False, inset=0.004):
        verts, uvs, faces = np.asarray(verts, float), np.asarray(uvs, float), np.asarray(faces, int)
        base = len(self.v)
        self.v += verts.tolist()
        self.uv += uvs.tolist()
        self.f += (faces + base).tolist()
        if double:  # reversed lining so the sheet is visible from both sides
            n = np.zeros_like(verts)
            for a, b, c in ((0, 1, 2), (0, 2, 3)):
                fn = np.cross(verts[faces[:, b]] - verts[faces[:, a]], verts[faces[:, c]] - verts[faces[:, a]])
                for k in (a, b, c):
                    np.add.at(n, faces[:, k], fn)
            n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
            base = len(self.v)
            self.v += (verts - n * inset).tolist()
            self.uv += uvs.tolist()
            self.f += (faces[:, ::-1] + base).tolist()

    def write(self, path):
        with open(path, 'w') as fh:
            for p in self.v:
                fh.write('v %.5f %.5f %.5f\n' % tuple(p))
            for t in self.uv:
                fh.write('vt %.5f %.5f\n' % tuple(t))
            for q in self.f:
                fh.write('f ' + ' '.join('%d/%d' % (i + 1, i + 1) for i in q) + '\n')


def grid_faces(rows, cols, wrap=False):
    f = []
    for r in range(rows - 1):
        for c in range(cols - (0 if wrap else 1)):
            a, b = r * cols + c, r * cols + (c + 1) % cols
            f.append([a, b, b + cols, a + cols])
    return np.array(f)


def back_z(x, y):
    """Rear-most body z near (x, y)."""
    m = used & (np.abs(V[:, 1] - y) < 0.03) & (np.abs(V[:, 0] - x) < 0.04)
    return V[m, 2].min() if m.any() else -0.10


# ---------- cloak ----------
cloak = Mesh()

# 1. shoulder mantle: body shell over shoulders / upper back, offset outward
fc = V[F].mean(1)
fn = N[F].mean(1)
sel = (fc[:, 1] > 0.455) & (fc[:, 1] < 0.585) & (np.abs(fc[:, 0]) < 0.235)
front = fc[:, 2] > 0.02
# open at the front: only the shoulder caps reach forward, the chest stays clear
sel &= ~(front & (np.abs(fc[:, 0]) < 0.105)) & ~(front & (fc[:, 1] < 0.47))
sel &= ~((fc[:, 1] < 0.50) & (fn[:, 2] > -0.2))          # low rows only on the back
sel &= ~((np.abs(fc[:, 0]) > 0.185) & (fc[:, 1] < 0.50))   # stay off the upper arms
mf = F[sel]
ids = np.unique(mf)
remap = -np.ones(len(V), int)
remap[ids] = np.arange(len(ids))
mv = V[ids] + N[ids] * 0.040
muv = np.c_[0.02 + 0.46 * (mv[:, 0] + 0.3) / 0.6, 0.98 - 0.25 * (0.62 - mv[:, 1]) / 0.25]
cloak.add(mv, muv, remap[mf], double=True)

# 2. main sheet hanging down the back
ROWS, COLS = 46, 121
top_y, hem_y = 0.535, -0.60
sv, suv = [], []
phase = rng.uniform(0, 6.28, 4)
for r in range(ROWS):
    v = r / (ROWS - 1)
    y = top_y + (hem_y - top_y) * v
    half = 0.235 + 0.255 * v ** 0.8
    for c in range(COLS):
        u = c / (COLS - 1) * 2 - 1
        x = half * u
        zb = min(back_z(np.clip(x, -0.2, 0.2), max(y, 0.0)), -0.085) if v < 0.35 else -0.10
        z_top = zb - 0.045
        z = (1 - min(v / 0.35, 1)) * z_top + min(v / 0.35, 1) * (-0.155 - 0.09 * v)
        # deep vertical folds that grow toward the hem
        amp = 0.006 + 0.040 * v
        fold = (np.sin(u * 15.5 + phase[0]) + 0.5 * np.sin(u * 27.0 + phase[1] + v * 1.5)
                + 0.3 * np.sin(u * 41.0 + phase[2]))
        z += amp * fold * 0.6
        z += 0.16 * abs(u) ** 3 * (0.25 + 0.75 * v)       # edges swing forward
        yy = y
        if r == ROWS - 1:                                  # ragged hem
            yy += -0.014 * abs(np.sin(c * 1.9 + phase[3])) - rng.uniform(0, 0.012)
        elif r == ROWS - 2:
            yy += -rng.uniform(0, 0.004)
        sv.append([x, yy, z])
        suv.append([0.02 + 0.96 * (u * 0.5 + 0.5), 0.70 - 0.68 * v])
cloak.add(sv, suv, grid_faces(ROWS, COLS), double=True)

# 3. hood: collar roll around the neck plus the empty hood lying on the upper back
neck = used & (np.abs(V[:, 1] - 0.585) < 0.02) & (np.abs(V[:, 0]) < 0.12)
ncx, ncz = 0.0, (V[neck, 2].min() + V[neck, 2].max()) / 2
hv, huv = [], []
RING, TUBE = 49, 14
for i in range(RING):
    a = np.radians(-118 + 236 * i / (RING - 1))           # 0 = straight back, open at the throat
    bulk = 0.5 + 0.5 * np.cos(a)                         # fattest behind the neck
    R = 0.112 + 0.022 * bulk
    r_t = 0.036 + 0.034 * bulk
    cx, cz = ncx + R * np.sin(a), ncz - R * np.cos(a) * 1.05
    cy = 0.600 + 0.012 * bulk - 0.045 * (1 - bulk)
    for j in range(TUBE):
        b = 2 * np.pi * j / TUBE
        rr = r_t * (1 + 0.12 * np.sin(3 * b + i * 0.7))
        hv.append([cx + rr * np.cos(b) * np.sin(a), cy + rr * np.sin(b) * 0.85,
                   cz - rr * np.cos(b) * np.cos(a)])
        huv.append([0.52 + 0.46 * i / (RING - 1), 0.74 + 0.24 * j / TUBE])
cloak.add(hv, huv, grid_faces(RING, TUBE, wrap=True))

hv, huv = [], []
HR, HC = 22, 33
for r in range(HR):
    v = r / (HR - 1)
    y = 0.60 - 0.34 * v
    w = 0.165 * np.sin(np.pi * (0.12 + 0.88 * (1 - v) ** 0.75) / 1.0 * 0.5) * (1.0 - 0.25 * v ** 3)
    w = max(w, 0.012)
    for c in range(HC):
        u = c / (HC - 1) * 2 - 1
        bulge = np.sqrt(max(1 - u * u, 0)) * (0.11 * np.sin(np.pi * min(v * 1.15, 1)) ** 0.8 + 0.015)
        zb = min(back_z(np.clip(w * u, -0.16, 0.16), y), -0.085)
        z = zb - 0.050 - bulge + 0.010 * np.sin(u * 9 + v * 4)
        hv.append([w * u, y, z])
        huv.append([0.52 + 0.46 * (u * 0.5 + 0.5), 0.72 - 0.25 * v])
cloak.add(hv, huv, grid_faces(HR, HC), double=True)
cloak.write(out + '/cloak.obj')

# cloak texture: charcoal boiled wool
S = 1024
n = rng.normal(0, 1, (S, S))
img = Image.fromarray(np.uint8(np.clip(128 + n * 60, 0, 255)))
fine = np.asarray(img.filter(ImageFilter.GaussianBlur(1.2)), float) - 128
coarse = np.asarray(Image.fromarray(np.uint8(np.clip(128 + rng.normal(0, 1, (S // 16, S // 16)) * 60, 0, 255)))
                    .resize((S, S), Image.BICUBIC), float) - 128
lum = 34 + fine * 0.28 + coarse * 0.05
rgb = np.stack([lum * 1.0, lum * 1.0, lum * 1.05], -1)
Image.fromarray(np.uint8(np.clip(rgb, 8, 255))).save(out + '/cloak.png')

# ---------- leathers: boot shafts, bracers, belts, chest strap ----------
lea = Mesh()
LEATHER = (0.02, 0.02, 0.46, 0.96)      # u0, v0, du, dv  worn black leather
STRAP = (0.52, 0.55, 0.46, 0.40)        # brown strap, buckle at u -> 1
PLAIN = (0.52, 0.05, 0.46, 0.40)        # brown strap, no buckle


def shell(faces, offset, uvfun, region, double=False):
    ids = np.unique(faces)
    rm = -np.ones(len(V), int)
    rm[ids] = np.arange(len(ids))
    p = V[ids]
    off = offset(p) if callable(offset) else offset
    uu, vv = uvfun(p)
    u0, v0, du, dv = region
    lea.add(p + N[ids] * np.reshape(off, (-1, 1)) if np.ndim(off) else p + N[ids] * off,
            np.c_[u0 + du * np.clip(uu, 0, 1), v0 + dv * np.clip(vv, 0, 1)], rm[faces], double=double, inset=0.012)


def tube(side, A, B, s0, s1, radius, base_off, bands, front_dir):
    """Sleeve of body faces around axis A->B between fractions s0..s1, plus raised strap bands."""
    A, B = np.array(A, float) * [side, 1, 1], np.array(B, float) * [side, 1, 1]
    ax = (B - A) / np.linalg.norm(B - A)
    L = np.linalg.norm(B - A)
    rel = fc - A
    sfrac = rel @ ax / L
    rad = np.linalg.norm(rel - np.outer(rel @ ax, ax), axis=1)
    faces = F[(sfrac > s0) & (sfrac < s1) & (rad < radius) & (fc[:, 0] * side > 0)]
    fd = np.array(front_dir, float) * [side, 1, 1]
    fd -= ax * (fd @ ax); fd /= np.linalg.norm(fd)
    sd = np.cross(ax, fd)

    def uv(p, lo=s0, hi=s1):
        r = p - A
        ang = np.abs(np.arctan2(r @ sd, r @ fd)) / np.pi      # 0 at the buckle side, mirrored: no seam
        return 1 - ang, ((r @ ax) / L - lo) / (hi - lo)
    shell(faces, base_off, uv, LEATHER)
    fs = sfrac[np.isin(np.arange(len(F)), np.flatnonzero((sfrac > s0) & (sfrac < s1) & (rad < radius) & (fc[:, 0] * side > 0)))]
    for lo, hi in bands:
        bf = faces[(fs > lo) & (fs < hi)]
        if len(bf):
            shell(bf, base_off + 0.010, lambda p, lo=lo, hi=hi: uv(p, lo, hi), STRAP, double=True)


for side in (-1, 1):
    # knee-high boot shafts with three buckled straps and a top cuff (buckles on the outer side)
    tube(side, (0.243, -0.775, -0.005), (0.229, -0.425, -0.012), 0.0, 1.0, 0.11, 0.021,
         [(0.14, 0.27), (0.42, 0.55), (0.70, 0.83), (0.90, 1.0)], (1, 0, 0.3))
    # forearm bracers with two straps
    tube(side, (0.300, 0.360, 0.020), (0.422, 0.244, 0.172), 0.12, 0.97, 0.075, 0.031,
         [(0.16, 0.32), (0.48, 0.64), (0.80, 0.95)], (0.6, 0.5, -0.3))

torso = (np.abs(fc[:, 0]) < 0.215)


def belt_uv(lo, hi):
    return lambda p: (1 - np.abs(np.arctan2(p[:, 0], p[:, 2])) / np.pi, (p[:, 1] - lo) / (hi - lo))


# two waist belts worn over the coat
for lo, hi in ((0.105, 0.150), (0.040, 0.085)):
    bf = F[torso & (fc[:, 1] > lo) & (fc[:, 1] < hi)]
    shell(bf, 0.047 if lo > 0.1 else 0.052, lambda p, f=belt_uv(lo, hi): (f(p)[0] * 0.8, f(p)[1]), PLAIN, double=True)
    ym = (lo + hi) / 2
    zf = V[used & (np.abs(V[:, 0]) < 0.03) & (np.abs(V[:, 1] - ym) < 0.03), 2].max() + (0.060 if lo > 0.1 else 0.066)
    bx, by = 0.030, 0.031
    lea.add([[-bx, ym - by, zf], [bx, ym - by, zf], [bx, ym + by, zf], [-bx, ym + by, zf]],
            [[0.905, 0.06], [0.975, 0.06], [0.975, 0.44], [0.905, 0.44]], [[0, 1, 2, 3]], double=True, inset=0.006)

# diagonal chest strap from the left shoulder to the right hip
P0, P1 = np.array([0.120, 0.545]), np.array([-0.185, 0.125])
d = (P1 - P0) / np.linalg.norm(P1 - P0)
nrm = np.array([-d[1], d[0]])
dist = (fc[:, :2] - P0) @ nrm
along = (fc[:, :2] - P0) @ d / np.linalg.norm(P1 - P0)
from scipy.interpolate import LinearNDInterpolator, NearestNDInterpolator
fm = used & (np.abs(V[:, 0]) < 0.24) & (V[:, 1] > 0.02) & (V[:, 1] < 0.62) & (N[:, 2] > 0.05)
surf_l = LinearNDInterpolator(V[fm][:, :2], np.c_[V[fm][:, 2], N[fm]])
surf_n = NearestNDInterpolator(V[fm][:, :2], np.c_[V[fm][:, 2], N[fm]])
surf = lambda x, y: (lambda r: r if np.isfinite(r).all() else np.ravel(surf_n(x, y)))(np.ravel(surf_l(x, y)))
SL, SW = 48, 5
sv, suv = [], []
for i in range(SL):
    for j in range(SW):
        a_, w_ = i / (SL - 1), (j / (SW - 1) - 0.5) * 0.046
        xy = P0 + (P1 - P0) * a_ + nrm * w_
        z, nx, ny, nz = surf(xy[0], xy[1])
        nvec = np.array([nx, ny, nz]); nvec /= np.linalg.norm(nvec)
        sv.append(np.array([xy[0], xy[1], z]) + nvec * 0.052)
        suv.append([PLAIN[0] + PLAIN[2] * a_ * 0.8, PLAIN[1] + PLAIN[3] * j / (SW - 1)])
sv = np.array(sv)
assert np.isfinite(sv).all()
lea.add(sv, suv, grid_faces(SL, SW), double=True, inset=0.012)
lea.write(out + '/leathers.obj')

# leather texture: left half worn black leather, right half brown straps (top row carries the buckle)
n = np.asarray(Image.fromarray(np.uint8(np.clip(128 + rng.normal(0, 1, (S, S)) * 50, 0, 255)))
               .filter(ImageFilter.GaussianBlur(2.0)), float) - 128
blot = np.asarray(Image.fromarray(np.uint8(np.clip(128 + rng.normal(0, 1, (S // 32, S // 32)) * 60, 0, 255)))
                  .resize((S, S), Image.BICUBIC), float) - 128
lum = 30 + n * 1.0 + blot * 0.10
tex = np.stack([lum * 1.10, lum * 0.98, lum * 0.90], -1)
tex[:, S // 2:] = np.stack([lum * 1.55 + 10, lum * 1.15 + 6, lum * 0.90 + 3], -1)[:, S // 2:]
im = Image.fromarray(np.uint8(np.clip(tex, 6, 255)))
dr = ImageDraw.Draw(im)
for r0, r1 in ((0.05, 0.45), (0.55, 0.95)):          # stitched edges on both strap rows (image rows)
    for yy in (int(S * r0) + 8, int(S * r1) - 8):
        dr.line([(S // 2, yy), (S, yy)], fill=(22, 16, 12), width=3)
# buckle: strap row is v 0.55..0.95 -> image rows 0.05..0.45; u -> 1 is the right edge
x1 = int(S * 0.98); x0 = x1 - 44
dr.rectangle([x0, int(S * 0.05) + 14, x1, int(S * 0.45) - 14], outline=(120, 92, 56), width=11)
dr.line([(x0 - 30, int(S * 0.25)), (x1, int(S * 0.25))], fill=(100, 78, 48), width=8)
# brass belt-buckle patch at the right end of the plain row (v 0.05..0.45 -> image rows 0.55..0.95)
bx0, bx1, by0, by1 = int(S * 0.90), int(S * 0.98), int(S * 0.55), int(S * 0.95)
dr.rectangle([bx0, by0, bx1, by1], fill=(58, 42, 30))
dr.rectangle([bx0 + 4, by0 + 20, bx1 - 4, by1 - 20], outline=(128, 98, 58), width=16)
dr.line([(bx0 + 8, (by0 + by1) // 2), (bx1 - 8, (by0 + by1) // 2)], fill=(110, 84, 50), width=10)
im.save(out + '/leathers.png')
print('cloak verts', len(cloak.v), 'leather verts', len(lea.v))
