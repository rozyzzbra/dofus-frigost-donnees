# Régler les lumières et la pluie avec ChatGPT

Les lumières et la pluie se règlent dans **`eclairage.json`**. La fenêtre relit ce fichier dès qu'il est enregistré : l'effet se voit tout de suite, sans rien relancer.

## Comment faire
1. Ouvre une carte avec `Voir-Frigost.bat` et appuie sur **N** pour la nuit.
2. Joins `eclairage.json` et ce guide à ChatGPT, avec ce message (une capture d'écran aide beaucoup) :

> Voici mon fichier eclairage.json et son guide. Je veux : [par exemple « des fenêtres plus orange, des rayons plus forts et une nuit plus violette »]. Rends-moi le fichier eclairage.json complet, sans commentaire dedans.

3. Remplace le contenu de `eclairage.json` par sa réponse et enregistre.

Si le fichier contient une erreur, le titre de la fenêtre commence par `ERREUR` et les anciens réglages restent. Copie ce message à ChatGPT.

Avec Codex, ouvre ce dossier et demande simplement ce que tu veux : il modifie le fichier lui-même.

## Les réglages
Couleurs : `[rouge, vert, bleu]`, de 0 à 1. Forces : 1 = normal, 0 = éteint, 2 = double.

| Réglage | Effet | Valeurs utiles |
|---|---|---|
| `intensite` | Toutes les lumières ensemble | 0 à 2 |
| `nuit_au_demarrage` | Ouvre la carte de nuit | `true` ou `false` |
| `couleur_nuit` | Teinte de la nuit. Plus petit = plus sombre | 0.05 à 0.6 |
| `fenetres.couleur` | Couleur des fenêtres et des lampes | |
| `fenetres.portee` | Distance éclairée | 0.5 à 2 |
| `fenetres.sol` | Lumière sur le sol et les murs | 0 à 2 |
| `fenetres.halo` | Lueur autour des fenêtres | 0 à 2 |
| `fenetres.rayons` | Rayons qui sortent des fenêtres | 0 à 3 |
| `fenetres.scintillement` | Tremblement de la flamme | 0 à 4 |
| `halos_du_jeu` | Halos déjà présents dans la carte (glace bleue, lueurs) | 0 à 2 |
| `couleur_halos_du_jeu` | Recolore ces halos. `null` = couleur d'origine. Dans les villages, à changer en même temps que `fenetres.couleur` | `[0.25, 1.0, 0.45]` |
| `ombres` | Force des ombres | 0 à 1 |
| `lucioles.nombre` | Nombre de lucioles | 0 à 24 |
| `lucioles.couleur`, `lucioles.force` | Couleur et éclat des lucioles | force 0 à 3 |
| `pluie.active` | Fait pleuvoir | `true` ou `false` |
| `pluie.force` | Quantité de gouttes | 0.3 (bruine) à 3 (orage) |
| `pluie.couleur` | Couleur des gouttes. Près d'une lampe, elles prennent sa couleur | |
| `pluie.vitesse` | Vitesse de chute | 0.5 à 2 |
| `pluie.inclinaison` | Vent : négatif = l'autre sens | -0.6 à 0.6 |
| `pluie.eclaboussures` | Éclaboussures au sol | 0 à 1 |
| `images_eteintes` | Numéros d'images prises à tort pour des lampes | `[22241]` |
| `lampes_ajoutees` | Lampes en plus (20 au maximum par carte) | voir dessous |

## Ajouter une lampe
Place la souris à l'endroit voulu et appuie sur **P** : `x` et `y` s'affichent dans le titre de la fenêtre.

```json
"lampes_ajoutees": [
  { "carte": "54172969", "x": 0, "y": 60, "couleur": [0.2, 1.0, 0.4], "portee": 350, "force": 1.2 }
]
```

## Exemples
- **Taverne chaude** : `fenetres.couleur` `[1.0, 0.5, 0.15]`, `rayons` 1.8, `couleur_nuit` `[0.28, 0.22, 0.30]`
- **Temple vert** : `fenetres.couleur` et `couleur_halos_du_jeu` `[0.25, 1.0, 0.45]`, `halo` 1.6, `rayons` 2.2, `couleur_nuit` `[0.16, 0.20, 0.42]`
- **Orage** : `pluie` avec `active` `true`, `force` 2.5, `vitesse` 1.5, `inclinaison` 0.3, et `couleur_nuit` `[0.10, 0.14, 0.28]`
- **Nuit très sombre** : `couleur_nuit` `[0.07, 0.10, 0.22]`, `intensite` 1.4
