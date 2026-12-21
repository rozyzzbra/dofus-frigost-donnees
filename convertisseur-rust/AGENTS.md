# Décors de Frigost en Rust : guide pour un agent (GPT-6.3, Codex, Claude…)

But : afficher les cartes de Dofus 3 avec des décors vectoriels nets, des ombres au sol, la nuit et des lumières.
Visionneuse seulement : pas de personnages, combats ni réseau. Aucun service en ligne, aucune clé : la seule IA est Real-ESRGAN (agrandissement d'images), en local dans `outils/realesrgan` (fourni).
Ordre pour une nouvelle carte : exporter -> agrandir par IA -> convertir -> capturer.
L'utilisateur parle français : répondre, commenter et documenter en français.

## Commandes (depuis ce dossier)
| But | Commande |
|---|---|
| Compiler | `cargo build --release`, puis copier `target/release/frigost.exe` à la racine |
| Exporter des cartes | `python exporter.py 16000=54176047 [nom=idDofus3 ...]` ou `--zone 602 --max 20` |
| Agrandir x4 par IA (avant de convertir) | `python agrandir_ia.py` (`--tout` = refaire) : environ 45 s pour 220 images, carte graphique occupée |
| Convertir les images | `./frigost.exe convertir --json` (`--tout` après un changement du convertisseur) |
| Capturer sans fenêtre | `./frigost.exe capture 16000 sortie.png --nuit 1 --zoom 2 --centre 60,-60` |
| Ouvrir la fenêtre | `./frigost.exe voir 16000` (bloque jusqu'à la fermeture) |
| Aide / liste des cartes | `frigost.exe aide` / `frigost.exe cartes --json` |

Codes de sortie : 0 = ok, 1 = échec, 2 = mauvaise commande.

## Fichiers
- `exporter.py` : lit le jeu Dofus 3 (lecture seule, dossier réglable par la variable `DOFUS3`) -> `donnees/cartes/<nom>.json`, `donnees/sprites/<gfx>.png`
- `agrandir_ia.py` : `donnees/sprites` -> `donnees/sprites_hd` (x4). Couleur et transparence traitées à part ; ombres peintes et halos agrandis sans IA (elle y met du grain) ; images de 1 200 px et plus laissées telles quelles
- Modes d'affichage (`--mode`, touche V) : `hd` = images IA (défaut, le plus beau), `vecteur` = formes, `origine` = images du jeu
- `src/convertir.rs` : PNG -> triangles (`donnees/formes/<gfx>.bin`), plus `.png` HD pour le givre, les halos et les traits très fins. Changer le format ou les réglages = augmenter `VERSION`
  - Part de `sprites_hd` si le fichier existe. Sinon : `agrandir` (jusqu'à x6, bords resserrés) -> `preparer` (aplats) -> tracé. Les images de 1 200 px et plus ne sont pas agrandies.
  - Réglages sensibles : `0.7` / `0.22` (resserrement : plus haut = net mais fondu), `900.0` (lissage : plus bas = moins de détails), `layer_difference` (plus bas = plus de nuances et de triangles)
  - Tri image / vectoriel : ligne `t.opaque > 0.12 ...`
- `src/scene.rs` : placement des éléments, choix debout / à plat, pied des ombres
- `src/rendu.rs`, `src/shader.wgsl` : ombres -> flou -> décor éclairé -> halos
- `src/lumiere.rs` : repère les sources. Jaune vif dans un grand bâtiment ou entouré d'un halo = fenêtre ou lampe ; image très floue en mode additif = halo peint. `images_eteintes` dans `eclairage.json` éteint une image
- **Demande sur les lumières ou la pluie (couleur, force, nuit, lampe en plus) : modifier seulement `eclairage.json`**, voir `REGLER-LES-LUMIERES.md`. JSON strict, sans commentaire ; un nom inconnu est refusé. Vérifier avec `./frigost.exe capture <carte> essai.png --nuit 1` (code 1 = fichier invalide) et regarder l'image. Aucune recompilation
- Pluie : `vs_pluie` / `fs_pluie` dans `shader.wgsl` ; `capture ... --pluie 1 --temps 3`. Elle tombe aussi dans les salles fermées : à couper avec R ou `active`
- Formules des lumières, si `eclairage.json` ne suffit pas : `src/shader.wgsl` : `eclaire` (sol et murs), `fs_halo`, `fs_rayon` ; partage entre fenêtres proches à la fin de `scene.rs` (sans lui, les façades deviennent blanches). Option `--lumiere 0..2`, touches + et -
- `src/voyage.rs` : cartes voisines (champ `voisins` du JSON : haut, bas, gauche, droite ; 0 = pas de passage), ouvrier en arrière-plan (export, puis HD, puis conversion), dessin des flèches. La fenêtre lance `python exporter.py` et `agrandir_ia.py` elle-même
- `src/fenetre.rs` : souris et clavier ; `src/main.rs` : commandes
- `donnees/debout.json` (facultatif) : corrections, ex. `{"403533": true, "21593": false}` (true = debout, projette une ombre)

## Vérifier un changement
1. Compiler, puis capturer de jour et de nuit, et REGARDER les images.
2. Placement : comparer avec la même carte dans Dofus 3.
3. Vectoriel : comparer la même capture avec `--mode vecteur` et `--mode hd`.

## Pièges
- Rust : variante `gnullvm` (fixée par `rust-toolchain.toml`), sans Visual Studio. La variante `gnu` plantait au démarrage. Pas de bibliothèque qui demande un compilateur C.
- `libs/libopengl32.a` est nécessaire pour compiler.
- wgpu est en version 24 : ne pas utiliser d'exemples d'une autre version.
- Axe y : vers le haut dans Dofus 3 et le JSON, vers le bas dans l'affichage et `--centre`.
- Textures et écran sans conversion sRGB, alpha prémultiplié : sinon les couleurs changent.
- Éléments transparents, et images surtout floues (neige, brume) : gardés en image, c'est voulu.
- Ne jamais ajouter `donnees/` au dépôt (ignoré par `.gitignore`) : images d'Ankama.

## Reste à faire
- Très petites fleurs (moins de 30 px) : l'IA les redessine approximativement.
- Mode `hd` : l'ensemble de la carte graphique occupait 1,5 Go sur 4 avec la carte 16000 ouverte ; surveiller les cartes plus chargées.
- Ombres des objets faits de plusieurs morceaux (citerne, tuyaux) : chaque morceau projette la sienne.
- Tout Frigost : 1 930 cartes (zone 48). Exporter par lots, surveiller la place disque et la mémoire.
- Neige qui tombe, eau et particules de Dofus 3 : non reprises.
