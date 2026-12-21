"""Inventaire factuel de Frigost (Dofus 3) depuis outils/d3/cache : ids, noms, niveaux, stats, butin, coordonnees.
Volontairement sans graphismes, decors/contenu de cartes, descriptions ni dialogues.
  python -I extraire.py   -> CSV (;, UTF-8 BOM) dans donnees/. Detail d'un id : outils/d3/d3.py"""
import json, csv, os, collections
ICI = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'donnees'); C = os.environ.get('D3_CACHE', 'cache').rstrip('/') + '/'
T = lambda n: json.load(open(C + n + '.json', encoding='utf-8'))
fr = T('fr'); nom = lambda d: fr.get(str(d.get('nameId')), '?')
AIRE = 48
def ecrire(f, tete, lignes):
    with open(os.path.join(ICI, f), 'w', encoding='utf-8-sig', newline='') as h:
        w = csv.writer(h, delimiter=';'); w.writerow(tete); w.writerows(lignes)
    print(f, len(lignes))
Z = {z['id']: z for z in T('subareas').values() if z.get('areaId') == AIRE}
MI = T('mapsinformation'); cartes = {m['id']: m for m in MI.values() if m.get('subAreaId') in Z}
ecrire('zones.csv', ['id', 'nom', 'niveau', 'nb_cartes', 'monstres', 'zaap_carte'],
       [[z['id'], nom(z), z['level'], len(z['mapIds']), '/'.join(map(str, z['monsters'])), z['associatedZaapMapId']] for z in Z.values()])
ecrire('cartes.csv', ['id', 'x', 'y', 'zone_id', 'zone', 'worldmap'],
       [[m['id'], m['posX'], m['posY'], m['subAreaId'], nom(Z[m['subAreaId']]), m['worldMap']] for m in cartes.values()])
M = T('monsters'); I = T('items'); D = T('dungeons')
dj = [d for d in D.values() if d.get('entranceMapId') in cartes or any(i in cartes for i in d['mapIds'])]
où = collections.defaultdict(set)
for z in Z.values():
    for i in z['monsters']: où[i].add(z['id'])
for d in dj:
    for i in d['bosses']: où[i]
for m in M.values():
    for s in m['subareas']:
        if s in Z: où[m['id']].add(s)
mon = {i: M[str(i)] for i in sorted(où) if str(i) in M}
absents = [i for i in où if str(i) not in M]
boss = {b for d in dj for b in d['bosses']}
ecrire('donjons.csv', ['id', 'nom', 'niveau', 'niv_min', 'entree', 'sortie', 'salles', 'boss', 'boss_noms', 'objets_requis'],
       [[d['id'], nom(d), d['optimalPlayerLevel'], d['minLevel'], d['entranceMapId'], d['exitMapId'], '/'.join(map(str, d['mapIds'])),
         '/'.join(map(str, d['bosses'])), '/'.join(nom(M[str(b)]) for b in d['bosses'] if str(b) in M),
         '/'.join('%sx%s' % (o['id'], o['quantity']) for o in d['requiredObjects'])] for d in dj])
G = ['grade', 'level', 'lifePoints', 'actionPoints', 'movementPoints', 'strength', 'wisdom', 'intelligence', 'chance', 'agility',
     'reductionNeutral', 'reductionEarth', 'reductionFire', 'reductionWater', 'reductionAir', 'xp']
ecrire('monstres.csv', ['id', 'nom', 'boss', 'zones', 'sorts'] + G,
       [[m['id'], nom(m), int(m['id'] in boss), '/'.join(map(str, sorted(où[m['id']]))), '/'.join(map(str, m['spells']))] + [g[k] for k in G]
        for m in mon.values() for g in m['grades']])
lig, objs = [], set()
for m in mon.values():
    for d in m['drops']:
        o = I.get(str(d['objectId'])); objs.add(d['objectId'])
        p = [v for k, v in sorted(d.items()) if k.startswith('percentDrop')]
        if len(p) == 1 and isinstance(p[0], (list, dict)): p = p[0].get('values', p[0]) if isinstance(p[0], dict) else p[0]
        lig.append([m['id'], nom(m), d['objectId'], nom(o) if o else '?', '/'.join(map(str, p)), d.get('count'), d.get('criterions', '')])
ecrire('drops.csv', ['monstre', 'nom', 'objet', 'nom_objet', 'taux_par_grade', 'nombre', 'condition'], lig)
IT = T('itemtypes')
ecrire('objets_droppes.csv', ['id', 'nom', 'type', 'niveau', 'pods', 'recettes_de'],
       [[o['id'], nom(o), nom(IT.get(str(o['typeId']), {})), o['level'], o['realWeight'], len(o['recipeIds'])] for i in sorted(objs) if (o := I.get(str(i)))])
S = T('spells'); L = T('spelllevels'); sl = []
for i in sorted({s for m in mon.values() for s in m['spells']}):
    s = S.get(str(i))
    for l in (s or {}).get('spellLevels', []):
        n = L.get(str(l))
        if n: sl.append([i, nom(s), n['grade'], n['apCost'], n['minRange'], n['range'], n['maxCastPerTurn'], n['maxCastPerTarget'], n['minCastInterval'], n['criticalHitProbability']])
ecrire('sorts.csv', ['id', 'nom', 'grade', 'PA', 'PO_min', 'PO_max', 'par_tour', 'par_cible', 'relance', 'critique'], sl)
idx = T('cartes_index')
liste = {i for z in Z.values() for i in z['mapIds']}
print('monstres', len(mon), 'absents', absents, '| boss', len(boss), '| cartes listees par zones', len(liste), 'sans fiche', len(liste - set(cartes)),
      '| hors liste', len(set(cartes) - liste), '| lisibles dans le client', sum(str(i) in idx for i in cartes))
print('noms manquants', sum(nom(m) == '?' for m in mon.values()), '| taux exemple', lig[0])
