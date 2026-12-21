"""Ajouts chiffres (apres extraire.py et completer.py) : etats, invocations, archimonstres, aggro, zones voisines.  python -I ajouts.py"""
import json, csv, os
ICI = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'donnees'); C = os.environ.get('D3_CACHE', 'cache').rstrip('/') + '/'
T = lambda n: json.load(open(C + n + '.json', encoding='utf-8'))
def lire(f): return list(csv.DictReader(open(os.path.join(ICI, f), encoding='utf-8-sig'), delimiter=';'))
def ecrire(f, t, l):
    with open(os.path.join(ICI, f), 'w', encoding='utf-8-sig', newline='') as h:
        w = csv.writer(h, delimiter=';'); w.writerow(t); w.writerows(l)
    print(f, len(l))
M = T('monsters'); ST = T('spellstates'); eff = lire('sorts_effets.csv'); ids = sorted({int(x['id']) for x in lire('monstres.csv')})
FL = ['preventsSpellCast', 'preventsFight', 'cantBeMoved', 'cantBePushed', 'cantDealDamage', 'invulnerable', 'invulnerableMelee', 'invulnerableRange', 'cantSwitchPosition', 'incurable', 'cantTackle', 'cantBeTackled']
u = {}
for x in eff:
    if x['action'] in ('950', '951', '952'): u.setdefault(int(x['valeur']), set()).add(int(x['sort']))
ecrire('etats.csv', ['etat'] + FL + ['sorts'], [[e] + [ST.get(str(e), {}).get(k, '?') for k in FL] + ['/'.join(map(str, sorted(s)))] for e, s in sorted(u.items())])
G = ['grade', 'level', 'lifePoints', 'actionPoints', 'movementPoints', 'strength', 'wisdom', 'intelligence', 'chance', 'agility', 'reductionNeutral', 'reductionEarth', 'reductionFire', 'reductionWater', 'reductionAir', 'xp']
def fiches(l, lien): return [[i, lien[i], '/'.join(map(str, M[str(i)]['spells']))] + [g[k] for k in G] for i in l if str(i) in M for g in M[str(i)]['grades']]
inv = {}
for x in eff:
    if x['action'] in ('181', '405'): inv.setdefault(int(x['de_min']), set()).add(int(x['sort']))
inv = {k: '/'.join(map(str, sorted(v))) for k, v in inv.items()}
ecrire('invocations.csv', ['id', 'invoque_par_sorts', 'sorts'] + G, fiches(sorted(inv), inv))
print('invocations', len(inv), 'deja dans monstres.csv', len(set(inv) & set(ids)), 'introuvables', [i for i in inv if str(i) not in M])
arc = {M[str(i)]['correspondingMiniBossId']: i for i in ids if M[str(i)]['correspondingMiniBossId']}
ecrire('archimonstres.csv', ['id', 'monstre_normal', 'sorts'] + G, fiches(sorted(arc), arc))
ecrire('aggro.csv', ['id', 'distance', 'ecart_niveau', 'delai_ms'], [[i] + [M[str(i)][k] for k in ('aggressiveZoneSize', 'aggressiveLevelDiff', 'aggressiveAttackDelay')] for i in ids])
ecrire('zones_voisines.csv', ['zone', 'voisines'], [[z['id'], '/'.join(map(str, z['neighbors']))] for z in T('subareas').values() if z['areaId'] == 48])
