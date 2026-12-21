"""Exporte des cartes de TON Dofus 3 installe (lecture seule) pour la visionneuse.
  python exporter.py 16000=54176047 54165834      nom=id, ou id seul
  python exporter.py --zone 602 --max 20          cartes d'une zone (ids dans ../donnees/zones.csv)
Jeu ailleurs que dans le dossier habituel : variable d'environnement DOFUS3 = dossier qui contient Dofus_Data.
-> donnees/cartes/<nom>.json et donnees/sprites/<gfx>.png. La premiere fois, construit la liste des cartes (quelques minutes)."""
import sys, os, json, glob, csv, warnings
warnings.filterwarnings('ignore')
import numpy as np
from PIL import Image
import UnityPy
UnityPy.config.FALLBACK_UNITY_VERSION = '2022.3.10f1'
ICI = os.path.dirname(os.path.abspath(__file__)); D = os.path.join(ICI, 'donnees')
JEU = os.path.join(os.environ.get('DOFUS3') or os.path.join(os.environ.get('LOCALAPPDATA', ''), 'Ankama', 'Games', 'dofus'), 'Dofus_Data', 'StreamingAssets', 'Content', 'Map')
COUCHES = ('backgroundMapElements', 'middlegroundMapElements', 'foregroundMapElements')
_paquets = {}

def index():
    f = os.path.join(D, 'index.json')
    if os.path.exists(f): return json.load(open(f))
    out = {}; L = sorted(glob.glob(os.path.join(JEU, 'Data', 'mapdata_assets_world_*.bundle')))
    if not L: sys.exit('Dofus 3 introuvable dans %s : installe le jeu ou regle la variable DOFUS3' % JEU)
    for k, p in enumerate(L):
        for o in UnityPy.load(p).objects:
            if o.type.name == 'MonoBehaviour':
                n = o.peek_name() or ''
                if n.startswith('map_') and n[4:].isdigit(): out[n[4:]] = [os.path.basename(p), o.path_id]
        if k % 50 == 0: print('liste des cartes', k, '/', len(L), flush=True)
    json.dump(out, open(f, 'w')); print(len(out), 'cartes dans le jeu'); return out

def charger(idx, i):
    if str(i) not in idx: return None
    p, pid = idx[str(i)]
    for o in UnityPy.load(os.path.join(JEU, 'Data', p)).objects:
        if o.path_id == pid: return o.read_typetree()

def sprite(gfx):
    p = os.path.join(D, 'sprites', '%d.png' % gfx)
    if os.path.exists(p) and os.path.exists(p + '.json'): return json.load(open(p + '.json'))
    b = os.path.join(JEU, 'Textures', '1x', 'mapgfx_1x_%d_assets_all.bundle' % (gfx // 100 * 100))
    if b not in _paquets:
        if len(_paquets) > 60: _paquets.clear()
        _paquets[b] = {d.m_Name: d for d in (o.read() for o in UnityPy.load(b).objects if o.type.name == 'Sprite')} if os.path.exists(b) else {}
    s = _paquets[b].get(str(gfx))
    if s is None: return None
    im = s.image.convert('RGBA'); inf = dict(px=s.m_Pivot.x, py=s.m_Pivot.y, w=im.width, h=im.height)
    im.save(p); json.dump(inf, open(p + '.json', 'w')); return inf

def voile(gfx):
    # grande image unie et presque opaque : brume qui cacherait toute la carte
    a = np.asarray(Image.open(os.path.join(D, 'sprites', '%d.png' % gfx)).resize((64, 64))); v = a[a[..., 3] > 10][:, :3]
    return len(v) > 0 and a[..., 3].mean() > 200 and v.std(0).max() < 6

def voisins(t, idx):
    # haut, bas, gauche, droite ; 0 = pas de passage. mapChangeData = bords par ou l'on sort (E 1, SE 2, S 4, SO 8, O 16, NO 32, N 64, NE 128)
    b = 0
    for c in t['cellsData']: b |= c.get('mapChangeData') or 0
    return [v if b & m and str(v) in idx else 0 for v, m in zip((t[k + 'NeighbourId'] for k in ('top', 'bottom', 'left', 'right')), (224, 14, 56, 131))]

def exporter(nom, t, idx):
    R = {r['rid']: r for r in t['references']['RefIds']}; L = []; manque = brume = 0
    for couche, c in enumerate(COUCHES):
        for e in (e for g in t[c] for e in g['mapElements']):
            r = R.get(e['rid'])
            if not (r and r['type']['class'].startswith('Client') and 'gfxId' in r.get('data', {})): continue
            d = r['data']; inf = sprite(d['gfxId'])
            if inf is None: manque += 1; continue
            v = d['color']['value']; a, k = v >> 24 & 255, [v >> 16 & 255, v >> 8 & 255, v & 255]
            if inf['w'] >= 2000 and (a < 255 or couche == 2 and voile(d['gfxId'])): brume += 1; continue        # brouillard plein ecran : cacherait tout
            k = [1, 1, 1] if k == [255] * 3 else [round(x / 127, 4) for x in k]
            L.append(dict(gfx=d['gfxId'], couche=couche, x=d['position']['x'], y=d['position']['y'], sx=d['scale']['x'], sy=d['scale']['y'], rot=d.get('rotation') or 0,
                          px=inf['px'], py=inf['py'], w=inf['w'], h=inf['h'], teinte=k, alpha=round(a / 255, 4), mode=d.get('displayBehaviour') or 0))
    json.dump(dict(nom=nom, d3=t.get('id'), voisins=voisins(t, idx), elements=L), open(os.path.join(D, 'cartes', nom + '.json'), 'w'))
    print(nom, ':', len(L), 'elements,', len({e['gfx'] for e in L}), 'images, manquants', manque, ', brumes', brume, flush=True)

if __name__ == '__main__':
    a = sys.argv[1:]; opt = lambda n: a[a.index(n) + 1] if n in a else None
    if not a: sys.exit(__doc__)
    for s in ('cartes', 'sprites'): os.makedirs(os.path.join(D, s), exist_ok=True)
    z, m = opt('--zone'), int(opt('--max') or 10 ** 9)
    if z: V = [(r['id'], r['id']) for r in csv.DictReader(open(os.path.join(ICI, '..', 'donnees', 'cartes.csv'), encoding='utf-8-sig'), delimiter=';') if r['zone_id'] == z][:m]
    else: V = [tuple(x.split('=')) if '=' in x else (x, x) for x in a]
    I = index(); rates = []
    for n, i in V:
        t = charger(I, i)
        if t is None: rates.append(i); print('carte', i, 'introuvable'); continue
        exporter(n, t, I)
    sys.exit(1 if rates else 0)
