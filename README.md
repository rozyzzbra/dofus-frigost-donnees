# Frigost pour Dofus Retro : données et sorts

Données chiffrées de l'île de Frigost (Dofus 3, relevées le 21/12/2026) et sorts de monstres préparés pour un serveur **StarLoco (Dofus Retro)**.

**Rien n'a encore été installé ni testé en jeu.** C'est une base de travail : l'équilibrage reste à faire.

Projet de fan, non officiel. Dofus, Frigost et les noms du jeu appartiennent à Ankama. Il n'y a ici ni image, ni son, ni décor, ni dialogue du jeu.

## Utiliser avec ChatGPT

1. Sur la page GitHub : **Code**, puis **Download ZIP**.
2. Dans ChatGPT, joins le ZIP (ou seulement les fichiers utiles).
3. Envoie ce message :

> Lis d'abord AGENTS.md. Je veux ajouter le monstre [nom] à mon serveur StarLoco. Dis-moi quels sorts, stats et butins utiliser, puis prépare le SQL. Demande-moi la structure de mes tables avant d'écrire du SQL.

Avec Codex, ouvre simplement le dossier : `AGENTS.md` est lu automatiquement.

## Contenu

| Dossier | Contenu |
|---|---|
| `donnees/` | 17 fichiers CSV : zones, cartes (coordonnées), donjons, 153 monstres, butins, objets, recettes, panoplies, sorts |
| `sorts-retro/` | 362 sorts convertis pour Retro (dégâts x0,4), plus 4 sorts de glyphe ou piège, et le rapport de ce qui a été simplifié |
| `sorts-originaux/` | 79 sorts inventés, pour ceux qui n'ont pas d'équivalent Retro. À lire : `SORTS-ORIGINAUX.md` |
| `convertisseur-rust/` | Programme prêt à lancer : affiche les cartes de ton Dofus 3 en HD, avec ombres, nuit et lumières. Voir son `README.md` |
| `extraction/` | Scripts qui ont lu les données de Dofus 3. Pas nécessaires pour utiliser le reste |

## Avant d'installer un fichier SQL

- **Sauvegarde ta base.** Chaque `sorts.sql` commence par un `DELETE` : ids 11000 à 11365 pour `sorts-retro`, 11400 à 11478 pour `sorts-originaux`.
- Vérifie que ces ids sont libres et que ta table `sorts` a les mêmes colonnes.
- Commence par un seul monstre, sur un serveur de test.
