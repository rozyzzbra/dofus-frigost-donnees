"""Complement chiffre de extraire.py (a lancer apres) : effets des sorts, recettes, objets fabriques + stats, panoplies, recoltes.
Sans textes de description, dialogues, quetes ni graphismes.   python -I completer.py"""
import sys, warnings, collections
warnings.filterwarnings('ignore')
import json, csv, os, UnityPy
UnityPy.config.FALLBACK_UNITY_VERSION = '2022.3.10f1'
ICI = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'donnees'); C = os.environ.get('D3_CACHE', 'cache').rstrip('/') + '/'
DATA = os.environ.get('LOCALAPPDATA', '').replace('\\', '/') + '/Ankama/Games/dofus/Dofus_Data/StreamingAssets/Content/Data/data_assets_%sdataroot.asset.bundle'
T = lambda n: json.load(open(C + n + '.json', encoding='utf-8'))
fr = T('fr'); nom = lambda d: fr.get(str((d or {}).get('nameId')), '?')
def lire(f): return list(csv.DictReader(open(os.path.join(ICI, f), encoding='utf-8-sig'), delimiter=';'))
def ecrire(f, tete, l):
    with open(os.path.join(ICI, f), 'w', encoding='utf-8-sig', newline='') as h:
        w = csv.writer(h, delimiter=';'); w.writerow(tete); w.writerows(l)
    print(f, len(l))
def refs(n):
    env = UnityPy.load(DATA % n)
    t = [o for o in env.objects if o.type.name == 'MonoBehaviour'][0].read_typetree()
    return {r['rid']: r['data'] for r in t['references']['RefIds'] if isinstance(r.get('data'), dict)}
E = T('effects'); K = T('characteristics'); I = T('items'); S = T('spells'); L = T('spelllevels'); R = T('recipes'); IT = T('itemtypes'); J = T('jobs')
def lib(a):
    e = E.get(str(a), {}); k = K.get(str(e.get('characteristic')), {}).get('keyword', '') if e.get('characteristic') else ''
    return (e.get('characteristicOperator') or '') + k if k else ''
manq = collections.Counter()
def eff(rids, table):
    out = []
    for r in rids:
        d = table.get(r['rid'])
        if d is None: manq['rid'] += 1; continue
        a = d.get('actionId'); out.append('%s[%s]=%s..%s/%s' % (lib(a), a, d.get('diceNum', ''), d.get('diceSide', ''), d.get('value', '')))
    return ' | '.join(out)
l = []
for i in sorted({int(x['id']) for x in lire('sorts.csv')}):
    s = S[str(i)]
    for lv in s['spellLevels']:
        n = L.get(str(lv))
        for crit, cle in ((0, 'effects'), (1, 'criticalEffect')):
            for e in (n or {}).get(cle) or []:
                z = e.get('zoneDescr') or {}; sh = z.get('shape') or 0
                l.append([i, nom(s), n['grade'], crit, e['actionId'], lib(e['actionId']), E.get(str(e['actionId']), {}).get('elementId', ''), e.get('diceNum'), e.get('diceSide'),
                          e.get('value'), e['duration'], e['delay'], e['random'], e['targetMask'], chr(sh) if sh else '', z.get('param1'), z.get('param2'), e['triggers']])
ecrire('sorts_effets.csv', ['sort', 'nom', 'grade', 'critique', 'action', 'caracteristique', 'element', 'de_min', 'de_max', 'valeur', 'tours', 'delai', 'chance', 'cibles', 'zone', 'zone_p1', 'zone_p2', 'declencheur'], l)
drops = {int(x['id']) for x in lire('objets_droppes.csv')}
rec = [r for r in R.values() if drops & set(r['ingredientIds'])]
ecrire('recettes.csv', ['objet', 'nom', 'niveau', 'metier', 'ingredients', 'ingredients_noms'],
       [[r['resultId'], nom(I.get(str(r['resultId']))), r['resultLevel'], nom(J.get(str(r['jobId']))), '/'.join('%sx%s' % p for p in zip(r['ingredientIds'], r['quantities'])),
         ' + '.join('%s %s' % (q, nom(I.get(str(i)))) for i, q in zip(r['ingredientIds'], r['quantities']))] for r in rec])
ri = refs('items'); objs = sorted(drops | {r['resultId'] for r in rec}); objs = [I[str(i)] for i in objs if str(i) in I]
ecrire('objets_stats.csv', ['id', 'nom', 'type', 'niveau', 'panoplie', 'criteres', 'PA', 'PO_min', 'PO_max', 'critique', 'par_tour', 'effets action=min..max/valeur'],
       [[o['id'], nom(o), nom(IT.get(str(o['typeId']))), o['level'], o['itemSetId'], o['criterions']] + [o.get(k, '') for k in ('apCost', 'minRange', 'range', 'criticalHitProbability', 'maxCastPerTurn')] + [eff(o['possibleEffects'], ri)] for o in objs])
P = T('itemsets'); rp = refs('itemsets'); ps = sorted({o['itemSetId'] for o in objs if o['itemSetId'] > 0})
ecrire('panoplies.csv', ['id', 'nom', 'objets', 'nb_portes', 'bonus'],
       [[p, nom(P[str(p)]), '/'.join(map(str, P[str(p)]['items'])), n + 1, eff(v['values'], rp)] for p in ps if str(p) in P for n, v in enumerate(P[str(p)]['effects']) if v['values']])
ecrire('recoltes.csv', ['zone_id', 'zone', 'objet', 'nom', 'niveau'],
       [[z['id'], nom(z), h, nom(I.get(str(h))), I.get(str(h), {}).get('level', '')] for z in T('subareas').values() if z['areaId'] == 48 for h in z['harvestables']])
print('effets non resolus', dict(manq))
