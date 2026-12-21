# Décors de Frigost en HD (Rust)

Affiche les cartes de **ton** Dofus 3 en HD, avec ombres, nuit, fenêtres allumées, rayons de lumière, lucioles et pluie.

**C'est une visionneuse de décors, pas un jeu** : ni personnages, ni combats, ni lien avec un serveur. Aucune image de Dofus n'est fournie ; elles appartiennent à Ankama. Garde celles que tu extrais pour ton usage personnel.

## Il te faut
- Windows 64 bits et une carte graphique récente.
- Dofus 3 installé avec l'Ankama Launcher.
- [Python 3](https://www.python.org/downloads/) : coche « Add python.exe to PATH » pendant l'installation.

Le programme (`frigost.exe`) et l'outil HD sont déjà dans ce dossier. Rust n'est pas nécessaire.

## Utiliser
1. Une seule fois, ouvre PowerShell dans ce dossier et lance :

```powershell
python -m pip install -r requirements.txt
```

2. Double-clique sur **`Voir-Frigost.bat`**, puis appuie sur Entrée pour voir le village.

La première fois, compte une à quelques minutes : le programme dresse la liste des cartes du jeu. Ensuite, une carte déjà préparée s'ouvre vite.

Pour une autre carte, tape son id : ceux de Frigost sont dans `../donnees/cartes.csv`.

## Se déplacer dans Frigost
Clique sur les flèches au bord de la fenêtre, ou utilise les flèches du clavier, pour passer à la carte voisine. Une flèche n'apparaît que si le jeu permet de passer.

Une carte jamais visitée s'ouvre en quelques secondes, puis passe en HD avec ses ombres au bout d'une minute environ. Tu peux continuer à te déplacer pendant ce temps. Ensuite, elle s'ouvre tout de suite en HD.

Dans les salles de donjon et les maisons, il n'y a pas de flèches : utilise Page préc. et Page suiv., ou lance `Voir-Frigost.bat` avec un autre id.

## Régler les lumières avec ChatGPT
Tout est dans `eclairage.json` : couleurs, intensité, rayons, nuit, pluie, lampes en plus. Donne ce fichier à ChatGPT, enregistre sa réponse, et la fenêtre change aussitôt. Mode d'emploi et message prêt à copier : [REGLER-LES-LUMIERES.md](REGLER-LES-LUMIERES.md).

## Touches
| Touche | Effet |
|---|---|
| **Flèches** | Carte voisine |
| Glisser, molette | Se déplacer, zoomer |
| **N** | Jour / nuit |
| **+** et **-** | Intensité des lumières |
| **R** | Pluie |
| L | Lucioles et lampe de la souris |
| O | Ombres |
| P | Position de la souris, pour ajouter une lampe |
| V | HD, image d'origine ou vectoriel |
| Page préc. / suiv. | Parcourir les cartes déjà préparées |
| Échap | Quitter |

## En cas de problème
- **Windows bloque le programme** : il n'est pas signé. Tu peux le recompiler toi-même avec [Rust](https://rustup.rs) : `cargo build --release`, le résultat est dans `target\release`.
- **« Dofus 3 introuvable »** : le jeu est ailleurs. Dans PowerShell : `$env:DOFUS3 = "D:\Jeux\dofus"` (le dossier qui contient `Dofus_Data`), puis `.\Voir-Frigost.bat`.
- **Une fleur ou un fruit s'allume comme une lampe** : ajoute son numéro d'image dans `images_eteintes` de `eclairage.json`.

Essayé sur un seul PC, avec quelques cartes. Les ombres sont parfois approximatives. `AGENTS.md` donne les détails techniques à ChatGPT ou Codex.

`outils/realesrgan` contient Real-ESRGAN, de Xintao Wang (licences jointes).
