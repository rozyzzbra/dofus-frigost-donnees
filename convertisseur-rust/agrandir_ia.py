# Agrandit x4 par IA (Real-ESRGAN, sur la carte graphique, hors ligne) : donnees/sprites -> donnees/sprites_hd
#   python -I agrandir_ia.py [--tout] [--modele realesrgan-x4plus-anime]
# Couleur et transparence sont agrandies separement : pas de lisere noir autour des decors. Saute ce qui est deja fait.
import sys, os, glob, subprocess, tempfile, time, shutil
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from concurrent.futures import ThreadPoolExecutor
ICI = os.path.dirname(os.path.abspath(__file__)); S = ICI + '/donnees/sprites/'; D = ICI + '/donnees/sprites_hd/'; X = ICI + '/outils/realesrgan/'
M, LOT, MAXI = 8, 400, 1200         # marge, images par lot, cote au-dela duquel on n'agrandit pas (fonds flous)
modele = sys.argv[sys.argv.index('--modele') + 1] if '--modele' in sys.argv else 'realesrgan-x4plus-anime'
os.makedirs(D, exist_ok=True)

def preparer(n, d):
    im = np.asarray(Image.open(S + n + '.png').convert('RGBA'))
    if max(im.shape[:2]) >= MAXI or not (im[..., 3] > 10).any(): return None
    im = np.pad(im, ((M, M), (M, M), (0, 0)))
    # couleur des pixels transparents = celle du pixel visible le plus proche
    bas = im[..., 3] < 24; i = nd.distance_transform_edt(bas, return_distances=False, return_indices=True)
    Image.fromarray(im[i[0], i[1], :3]).save('%s/%s_c.png' % (d, n)); Image.fromarray(np.repeat(im[..., 3:], 3, 2)).save('%s/%s_a.png' % (d, n))
    return n

def assembler(n, d):
    c = np.asarray(Image.open('%s/%s_c.png' % (d, n)).convert('RGB')); a = np.asarray(Image.open('%s/%s_a.png' % (d, n)).convert('L')).astype(int)
    # zones semi-transparentes (ombres peintes, halos) : agrandissement simple, l'IA y ajoute du grain
    o = np.pad(np.asarray(Image.open(S + n + '.png').convert('RGBA'))[..., 3], M); t = (o.shape[1] * 4, o.shape[0] * 4)
    doux = np.asarray(Image.fromarray(((nd.maximum_filter(o, 5) < 215) * 255).astype(np.uint8)).resize(t, Image.BILINEAR)) / 255
    a = (a * (1 - doux) + np.asarray(Image.fromarray(o).resize(t, Image.BICUBIC)) * doux).round().astype(int)
    a = np.where(a < 6, 0, np.where(a > 249, 255, a)).astype(np.uint8); m = M * 4
    Image.fromarray(np.dstack([c, a])[m:-m, m:-m]).save(D + n + '.png')

L = sorted(os.path.splitext(os.path.basename(p))[0] for p in glob.glob(S + '*.png'))
if '--tout' not in sys.argv: L = [n for n in L if not os.path.exists(D + n + '.png')]
t0 = time.time(); fait = 0
for k in range(0, len(L), LOT):
    with tempfile.TemporaryDirectory() as t, ThreadPoolExecutor(8) as ex:
        os.mkdir(t + '/e'); os.mkdir(t + '/s')
        N = [n for n in ex.map(lambda n: preparer(n, t + '/e'), L[k:k + LOT]) if n]
        if not N: continue
        r = subprocess.run([X + 'realesrgan-ncnn-vulkan.exe', '-i', t + '/e', '-o', t + '/s', '-n', modele, '-s', '4', '-g', '0', '-m', X + 'models'], capture_output=True, text=True, errors='replace')
        if r.returncode: sys.exit('Real-ESRGAN a echoue : ' + r.stderr[-800:])
        if k == 0: print([l for l in r.stderr.splitlines() if l.startswith('[0')][:1])
        list(ex.map(lambda n: assembler(n, t + '/s'), N)); fait += len(N); print(fait, 'images,', round(time.time() - t0), 's', flush=True)
print('termine :', fait, 'agrandies,', len(L) - fait, 'laissees telles quelles')
