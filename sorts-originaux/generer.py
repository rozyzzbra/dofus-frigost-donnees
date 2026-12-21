"""Sorts ORIGINAUX (noms et effets a nous) pour les 79 emplacements que convertir_sorts.py n'a pas pu convertir.
  python -I generer.py  -> sorts.sql, correspondance.csv (D3 -> Retro, noms). N'installe rien. Modifier SORTS puis relancer.
Une ligne : id D3 | nom | PA | PO min-max | relance | effets separes par +
Effet : action:valeur:tours:zone:cible   valeur = d (degats), h (soin), b (bonus de degats), ou un nombre
cible : e ennemis, a allies (lanceur compris), s lanceur, t tous. Les valeurs d/h/b suivent le niveau du monstre."""
import csv, os
ICI = os.path.dirname(os.path.abspath(__file__)); BASE = 11400
SORTS = """
681|Appuis de granit|3|0-0|4|265:b:2:Pa:s+128:1:2:Pa:s
844|Haleine de caveau|5|0-0|2|98:d:0:Cd:e+116:2:2:Cd:e
2219|Pacte de ronces|4|1-5|4|107:b:2:Pa:a
2252|Garde du sanglier|3|0-0|3|265:b:1:Pa:s+112:b:2:Pa:s
2255|Pas de l'orage|3|0-0|3|128:2:2:Pa:s+115:10:2:Pa:s
2258|Colere rentree|4|0-0|3|112:b:3:Pa:s
2261|Cercle des veilleurs|5|0-0|4|265:b:2:Cd:a+108:h:0:Cd:a
2269|Baume de tourbe|4|1-8|3|108:h:0:Cb:a
2275|Ecailles de cendre|4|0-0|4|213:20:3:Pa:s+99:d:0:Xb:e
2293|Source tiede|4|0-0|3|108:h:0:Cc:a
2302|Dette de sang|4|1-8|3|94:d:0:Pa:e
2303|Braise lente|4|4-8|2|99:d:3:Pa:e
2305|Chant de la meute|4|0-0|4|112:b:2:Cd:a
2310|Etincelle rampante|4|3-6|2|99:d:0:Pa:e+127:1:1:Pa:e
2311|Contrecoup de plomb|4|0-0|3|97:d:0:Cb:e+5:2:0:Cb:e
2314|Longue inspiration|4|0-0|4|108:h:0:Pa:s+111:1:2:Pa:s
2315|Rempart commun|4|0-0|4|265:b:2:Cc:a
2318|Seve epaisse|3|0-0|3|108:h:0:Pa:s
2321|Pied de brume|3|0-0|3|9:40:1:Pa:s+128:2:1:Pa:s
2349|Aiguille du matin|2|2-9|1|96:d:0:Pa:e
2351|Aiguille du soir|2|2-9|3|100:d:0:Pa:e+116:1:2:Pa:e
2365|Manteau d'oursins|4|0-0|3|107:b:1:Pa:s
2377|Derniere epine|2|0-0|5|107:b:2:Pa:s+100:d:0:Xb:e
2415|Appel du puits|3|1-10|3|6:4:0:Pa:e+96:d:0:Pa:e
2439|Sablier fendu|2|1-10|2|101:1:1:Pa:e
2440|Lest de fonte|2|1-10|2|127:1:1:Pa:e
2442|Enclume sourde|5|1-1|4|97:d:0:Pa:e+101:2:1:Pa:e
2479|Fureur mesuree|4|0-0|3|138:25:2:Pa:s+115:10:2:Pa:s
2481|Table ronde|4|0-0|3|108:h:0:Ce:a+178:10:2:Ce:a
2489|Peau de lac|3|0-0|3|211:15:2:Pa:s+96:d:0:Xb:e
2493|Peau de foudre|3|0-0|3|212:15:2:Pa:s+98:d:0:Xb:e
2502|Longue-vue brisee|3|1-15|4|116:3:2:Pa:e+98:d:0:Pa:e
2510|Coup d'epaule|4|1-1|2|97:d:0:Pa:e+5:4:0:Pa:e
2545|Marque du corbeau|2|3-6|2|145:b:2:Pa:e+98:d:0:Pa:e
2564|Ventre plein|4|0-0|4|125:h:4:Pa:s
2565|Gifle de vase|3|1-1|2|96:d:0:Pa:e+127:1:1:Pa:e
2592|Refrain martial|4|0-0|3|112:b:2:Cc:a+117:1:2:Cc:a
2668|Onguent partage|4|0-0|4|108:h:0:Cb:a+265:b:1:Cb:a
2671|Mauvais oeil|4|1-4|3|186:20:2:Pa:e+116:1:2:Pa:e
2681|Rage a vif|4|0-0|3|112:b:3:Pa:s+100:d:0:Xb:e
2684|Mue de tempete|5|0-0|5|138:30:3:Pa:s+128:1:3:Pa:s
2686|Caillou siffleur|4|3-6|1|100:d:0:Pa:e
2687|Reveil du dormeur|4|0-0|5|108:h:0:Pa:s+138:20:3:Pa:s
2691|Filet de lianes|4|0-0|2|127:2:1:Cc:e
2693|Poing referme|4|0-0|3|112:b:2:Pa:s+265:b:1:Pa:s
2704|Bec crochu|5|1-6|2|93:d:0:Pa:e
3446|Tison a retardement|3|1-10|2|99:d:2:Pa:e
3448|Poussiere d'os|3|1-10|4|178:5:1:Pa:s+145:b:2:Cb:e
3471|Remous|4|0-0|2|96:d:0:Cb:e+5:1:0:Cb:e
3478|Toile de givre noir|4|0-0|3|127:1:1:Cd:e+98:d:0:Cd:e
3483|Entrave salee|4|1-5|3|96:d:2:Pa:e+127:1:1:Pa:e
3484|Second souffle|4|0-0|4|108:h:0:Pa:s+112:b:2:Pa:s
3499|Pas de cote|4|0-0|3|128:2:2:Pa:s+98:d:0:Xb:e
3507|Secousse de grange|4|0-0|3|97:d:0:Cc:e
3519|En avant toute|2|0-0|4|128:2:1:Ce:a
3527|Haie vive|4|0-0|4|107:b:2:Cc:a
3530|Porte-malheur|4|1-6|3|171:10:2:Pa:e+100:d:0:Pa:e
3535|Coffre scelle|4|0-0|4|265:b:3:Pa:s
3538|Clou rouille|4|1-6|1|95:d:0:Pa:e
3539|Racines de fer|4|0-0|4|265:b:2:Pa:s+97:d:0:Xb:e
3543|Mot de passe|4|0-0|4|117:2:2:Cd:a+115:10:2:Cd:a
3562|Mare aux ombres|4|1-8|4|96:d:0:Cc:e+101:1:1:Cc:e
3575|Pied leger|3|0-0|4|161:15:3:Pa:s+128:1:3:Pa:s
3586|Festin du tyran|5|0-0|4|94:d:0:Cc:e+112:b:2:Pa:s
3601|Coup de butoir|4|1-2|3|97:d:0:Pa:e+5:3:0:Pa:e
3620|Miroir de poche|3|0-6|4|107:b:2:Pa:a+214:10:2:Pa:a
3624|Ligne de tireurs|4|0-0|4|117:1:2:Cd:a+112:b:2:Cd:a
3635|Aile battante|4|0-0|2|98:d:0:Cb:e+5:2:0:Cb:e
4051|Cloche felee|4|0-0|3|100:d:0:Cc:e+186:10:1:Cc:e
4955|Bourrasque plate|4|1-3|2|98:d:0:Lc:e
9066|Noyade seche|4|1-8|2|96:d:0:Pa:e+168:1:1:Pa:e
9076|Fil tranche|4|1-10|3|97:d:0:Pa:e+145:b:2:Pa:e
9454|Vent dans le dos|4|0-0|4|128:1:2:Cd:a+117:1:2:Cd:a
9460|Grondement|4|0-0|4|100:d:0:Cd:e+145:b:1:Cd:e
9463|Oeuf de pierre|3|0-0|4|210:25:2:Pa:s+214:25:2:Pa:s
9545|Ordre du capitaine|4|0-10|3|111:1:1:Pa:a+112:b:2:Pa:a
10340|Charge du belier|4|1-6|2|6:3:0:Pa:e+97:d:0:Pa:e
12343|Casse-croute|2|0-0|4|108:h:0:Pa:s
29413|Couverture chaude|2|1-6|3|265:b:1:Pa:a+108:h:0:Pa:a
"""
L = [[y.strip() for y in x.split('|')] for x in SORTS.strip().splitlines()]
C = {'e': 1, 'a': 4, 's': 32, 't': 0}
mon = list(csv.DictReader(open(os.path.join(ICI, '..', 'donnees', 'monstres.csv'), encoding='utf-8-sig'), delimiter=';'))
def niv(d3):
    n = [int(m['level']) for m in mon if m['grade'] == '1' and d3 in m['sorts'].split('/')]
    return min(200, sorted(n)[len(n) // 2]) if n else 200
def val(v, n, g, pa, nb, tours, zone):
    if v not in 'dhb': return int(v), int(v)
    x = (8 + n * .12) * (1 + .05 * g) * pa / 4
    if v == 'd': x *= (.8 if nb > 1 else 1) * (.6 if tours > 1 else 1) * (.85 if zone != 'Pa' else 1); return round(x * .9), round(x * 1.15)
    if v == 'h': x *= 2.2 if zone == 'Pa' else 1.4; return round(x * .9), round(x * 1.1)
    x *= .5; return round(x), round(x)
def niveau(pa, po, cd, ef, n, g):
    out = []
    for a, v, t, z, c in ef:
        x, y = val(v, n, g, pa, len(ef), int(t), z)
        out.append('%s;%d;%d;-1;%s;0;%s' % (a, x, y if y > x or a == '107' else -1, t, '1d%d+%d' % (y - x + 1, x - 1) if y > x else '0d0+%d' % x))
    a, b = po.split('-')
    return '%s,-1, %d, %s, %s, 0, 100, false, true, false, false, 0, 1, 1, %s, %s,-1,18; 19; 3; 1; 41, 0, false' % ('|'.join(out), pa, a, b, cd, ''.join(e[3] for e in ef))
def ia(ef):
    k = {int(e[0]) for e in ef if e[4] == 'e'}
    if k & set(range(91, 101)): return 0
    if k: return 2
    return 3 if ef[0][0] == '108' else 1
q = lambda s: "'" + s.replace("'", "''") + "'"
sql, cor = [], []
for i, (d3, nom, pa, po, cd, ef) in enumerate(L):
    ef = [e.split(':') for e in ef.split('+')]; n = niv(d3); rid = BASE + i
    lv = [niveau(int(pa), po, cd, ef, n, min(g, 4)) for g in range(6)]; tg = ';'.join(str(C[e[4]]) for e in ef)
    sql.append("INSERT INTO sorts (id,nom,sprite,spriteInfos,lvl1,lvl2,lvl3,lvl4,lvl5,lvl6,effectTarget,type,duration,invalid_state,needed_state) VALUES (%d,%s,-1,'0,0,0',%s,%s,%d,300,'','');"
               % (rid, q(nom), ','.join(q(x) for x in lv), q(tg + ':' + tg), ia(ef)))
    cor.append([d3, rid, nom, n])
open(os.path.join(ICI, 'sorts.sql'), 'w', encoding='utf-8', newline='\n').write('SET NAMES utf8;\nDELETE FROM sorts WHERE id BETWEEN %d AND %d;\n' % (BASE, BASE + len(L) - 1) + '\n'.join(sql) + '\n')
with open(os.path.join(ICI, 'correspondance.csv'), 'w', encoding='utf-8-sig', newline='') as h:
    w = csv.writer(h, delimiter=';'); w.writerow(['d3', 'retro', 'nom', 'niveau']); w.writerows(cor)
print(len(L), 'sorts,', BASE, 'a', BASE + len(L) - 1)

# ---- fiche lisible SORTS-ORIGINAUX.md
EL = {'5': 'Neutre', '1': 'Terre', '2': 'Eau', '3': 'Air', '4': 'Feu'}
TX = {'5': 'repousse de {} case(s)', '6': 'attire de {} case(s)', '9': '{} % de chance d\'esquiver un coup en reculant', '101': '-{} PA (esquivable)', '107': 'renvoie {} dommages',
      '108': 'soigne {} PV', '111': '+{} PA', '112': '+{} dommages', '115': '+{} coups critiques', '116': '-{} portée', '117': '+{} portée', '125': '+{} vitalité', '127': '-{} PM (esquivable)',
      '128': '+{} PM', '138': '+{} % dommages', '145': '-{} dommages', '161': '+{} esquive PM', '168': '-{} PA (non esquivable)', '171': '-{} coups critiques', '178': '+{} soins',
      '186': '-{} % dommages', '210': '+{} % résistance Terre', '211': '+{} % résistance Eau', '212': '+{} % résistance Air', '213': '+{} % résistance Feu', '214': '+{} % résistance Neutre', '265': 'réduit les dommages subis de {}'}
for i in range(5):
    e = ['Eau', 'Terre', 'Air', 'Feu', 'Neutre'][i]; TX[str(91 + i)] = 'vole {} PV (%s)' % e; TX[str(96 + i)] = '{} dégâts %s' % e
CI = {'e': 'ennemis', 'a': 'alliés', 's': 'lanceur', 't': 'tous'}; ZO = {'C': 'cercle', 'X': 'croix', 'L': 'ligne'}
IA = {0: 'Attaque', 1: 'Bonus', 2: 'Malus', 3: 'Soin'}
def lisible(e, n, g, pa, nb):
    a, v, t, z, c = e; x, y = val(v, n, g, pa, nb, int(t), z)
    s = TX[a].format(x if x == y else '%d à %d' % (x, y)) + (', %s tour(s)' % t if t != '0' else '')
    zz = '' if z[0] == 'P' else ', %s %d' % (ZO[z[0]], ord(z[1]) - 97)
    return '%s (%s%s)' % (s, CI[c], zz)
groupes = {k: [] for k in IA}
for i, (d3, nom, pa, po, cd, ef) in enumerate(L):
    ef = [e.split(':') for e in ef.split('+')]; n = niv(d3)
    ms = sorted({int(m['id']) for m in mon if d3 in m['sorts'].split('/')})
    f = lambda g: '<br>'.join(lisible(e, n, g, int(pa), len(ef)) for e in ef)
    groupes[ia(ef)].append('| %d | **%s** | %s | %s | %s | %s | %s | %s | %d | %s | %s |' % (BASE + i, nom, pa, po.replace('-', ' à ') if po != '0-0' else 'soi', cd, f(0), f(4), d3, n,
                           ', '.join(map(str, ms[:4])) + (' + %d autres' % (len(ms) - 4) if len(ms) > 4 else ''), ''))
md = ['# Sorts originaux de Frigost', '', '%d sorts à nous (noms et effets inventés), ids %d à %d. Ils remplacent les sorts sans équivalent Retro.' % (len(L), BASE, BASE + len(L) - 1), '',
      '**État : pas installés, jamais testés en jeu.** La colonne « Testé » est à remplir.', '',
      '- Fiche générée par `generer.py` : pour changer un sort, modifier `SORTS` puis relancer (les notes de la colonne « Testé » seraient perdues).',
      '- Tous : 1 lancer par tour, pas de coup critique, ligne de vue obligatoire, portée non modifiable.', '- « Remplace » = id du sort Dofus 3 ; « Monstres » = ids Dofus 3.', '']
for k in IA:
    md += ['## %s (%d)' % (IA[k], len(groupes[k])), '', '| Id | Nom | PA | Portée | Relance | Effets grade 1 | Effets grade 5 | Remplace | Niveau | Monstres | Testé |', '|' + '---|' * 11] + groupes[k] + ['']
md += ['## À faire avant de jouer', '', '- [ ] Vérifier que les ids sont libres, base allumée', '- [ ] Sauvegarder la base, puis installer `sorts.sql`', '- [ ] Attribuer les sorts aux monstres (`correspondance.csv`)',
       '- [ ] Déclarer noms et descriptions dans le client', '- [ ] Choisir les animations', '- [ ] Tester un boss et ajuster les valeurs', '']
open(os.path.join(ICI, 'SORTS-ORIGINAUX.md'), 'w', encoding='utf-8', newline='\n').write('\n'.join(md))
