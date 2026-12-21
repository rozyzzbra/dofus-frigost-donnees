# Guide pour l'assistant (ChatGPT, Codex ou autre)

Tu aides une personne qui a un serveur Dofus Retro (émulateur StarLoco, base MySQL/MariaDB). Réponds en français, simplement.

## Règles
- Rien ici n'a été testé en jeu. Ne dis jamais qu'un sort ou un équilibrage fonctionne sans essai.
- Demande la structure des tables (`SHOW CREATE TABLE sorts;`, `monsters`, `drops`) avant d'écrire du SQL : elle varie selon les versions de StarLoco.
- Les `sorts.sql` font d'abord un `DELETE` sur leurs ids : faire vérifier que les ids sont libres et sauvegarder la base avant.
- Les données viennent de Dofus 3 : stats, XP et taux de butin sont à adapter à Retro, pas à recopier.
- Avancer un monstre à la fois : sorts, stats, butin, client, puis essai.

## Lire les CSV
Séparateur `;`, UTF-8 avec BOM, listes séparées par `/`. Une ligne par grade dans `monstres.csv`, `sorts.csv` et `sorts_effets.csv`.

| Pour savoir | Fichier et liaison |
|---|---|
| Monstres d'une zone | `zones.csv` (`monstres`) -> `monstres.csv` (`id`) |
| Sorts d'un monstre | `monstres.csv` (`sorts`) = ids Dofus 3 |
| Version Retro d'un sort | `sorts-retro/correspondance.csv`, sinon `sorts-originaux/correspondance.csv` |
| Ce qui a été simplifié | `sorts-retro/rapport.txt` (« A CREER » = monstre invoqué manquant) |
| Butin | `drops.csv` (`monstre`) -> `objets_stats.csv` (`id`) |
| Salles et boss d'un donjon | `donjons.csv` (`salles`, `boss`) |

- Effets : `min..max/valeur`. Un maximum de 0 veut dire que la valeur est fixe (le minimum).
- `drops.csv` : 1346 lignes sur 1734 ont une condition. 100 % ne veut donc pas dire « à chaque combat ».
- `archimonstres.csv` est vide : aucun lien trouvé dans les données.

## Modifier les sorts
- Originaux : modifier `SORTS` dans `sorts-originaux/generer.py`, puis `python generer.py` (Python seul suffit). Cela réécrit `sorts.sql`, `correspondance.csv` et `SORTS-ORIGINAUX.md` : les notes de la colonne « Testé » sont perdues.
- Convertis : leur nom est neutre. Le changer directement dans `sorts-retro/sorts.sql` (le convertisseur n'est pas dans ce dépôt).
- Le client doit aussi connaître le nom, la description et l'animation de chaque sort, sinon il s'affiche mal.

## Absent du dépôt
PNJ, quêtes, dialogues, composition des groupes par salle, contenu des cartes, images et sons.
Les scripts de `extraction/` ont besoin d'un cache de données Dofus 3 (variable `D3_CACHE`) et d'UnityPy : inutiles pour se servir des données.

## Décors
`convertisseur-rust/` est un projet à part, avec son propre `AGENTS.md`. Il ne sert pas à créer des monstres ou des sorts.
