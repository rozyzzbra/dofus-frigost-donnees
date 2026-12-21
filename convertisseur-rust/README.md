# Convertisseur et visionneuse de décors (Rust)

Prend les cartes de **ton** Dofus 3 installé, agrandit les images en HD, les convertit en vectoriel et les affiche avec ombres, nuit et lumières.

**C'est une visionneuse de décors, pas un jeu** : ni personnages, ni combats, ni lien avec un serveur. Aucune image de Dofus n'est fournie ici ; elles appartiennent à Ankama. Garde celles que tu extrais pour ton usage personnel.

## Il te faut
- Windows 64 bits et une carte graphique récente.
- Dofus 3 installé avec l'Ankama Launcher.
- [Python 3](https://www.python.org/downloads/) et [Rust](https://rustup.rs) (Visual Studio n'est pas nécessaire).

## Installer
Dans PowerShell, depuis ce dossier :

```powershell
python -m pip install -r requirements.txt
cargo build --release
```

Pour la HD (conseillé), télécharge [Real-ESRGAN pour Windows](https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip) (45 Mo) et décompresse-le dans `outils\realesrgan\`. Le fichier `realesrgan-ncnn-vulkan.exe` doit être directement dans ce dossier. Sans lui, saute l'étape `agrandir_ia.py` : ça marche, en moins beau.

## Afficher une carte

```powershell
python exporter.py 16000=54176047
python agrandir_ia.py
.\target\release\frigost.exe convertir
.\target\release\frigost.exe voir 16000
```

- `16000` est un nom libre, `54176047` l'id de la carte dans Dofus 3. Les ids de Frigost sont dans `../donnees/cartes.csv`.
- Le premier export dresse la liste des cartes du jeu : compte quelques minutes.
- Plusieurs cartes d'une zone : `python exporter.py --zone 602 --max 20`
- Dofus installé ailleurs : `$env:DOFUS3 = "D:\Jeux\dofus"` (le dossier qui contient `Dofus_Data`).

Touches : N nuit, O ombres, L lumières, V mode d'affichage, Page préc./suiv. pour changer de carte, Échap pour quitter.

## État
Essayé sur un seul PC, avec quatre cartes. La brume plein écran est retirée. Les ombres sont parfois approximatives. `AGENTS.md` donne les détails techniques à ChatGPT ou Codex.
