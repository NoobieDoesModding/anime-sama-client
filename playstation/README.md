# Anime-Sama sur PlayStation

## PS4 avec OpenOrbis

### Lecture de mangas

Ouvrir **Ma liste → Mangas**, puis utiliser □ pour rechercher un titre
MangaDex. Choisir un chapitre FR ou EN. Gauche et droite ou L1 et R1 changent
de page, ✕ bascule entre page entière et pleine largeur, haut et bas font
défiler la page, □ masque les commandes et ○ revient à la liste.
**Reprendre** restaure le dernier chapitre et la dernière page affichée
depuis `/data/Anime-Sama/manga.bin`. La lecture nécessite Internet.
Le catalogue demande les titres classés « safe » et les chapitres hébergés
par MangaDex. Les liens externes ne sont pas ouverts.

### Personnalisation

L’animation de démarrage dure 2,2 secondes. Appuyer sur ✕ ou ○ pour la passer.
Le crédit NoobieDoesModding apparaît en bas à droite.

Dans **Ma liste**, ouvrir **Apparence** pour prévisualiser les 38 thèmes ou
**Disposition** pour choisir Classique, Cinéma ou Galerie. Valider avec ✕.
La disposition change l’accueil et le catalogue. En mode Cinéma, naviguer
entre les cartes avec gauche et droite, puis par groupe avec haut et bas.
Dans le lecteur, ✕ affiche la pause avec la durée et la barre de progression.

Sous Windows, extraire l’archive Anime-Sama-PS4.zip puis ouvrir
`Lancer-PS4.cmd`. Le lanceur utilise shadPS4 installé dans
`%LOCALAPPDATA%\Programs\shadPS4\core`. Pour une autre installation,
définir SHADPS4 avec le chemin complet de l’exécutable. Une copie isolée
dans `%LOCALAPPDATA%\Anime-Sama\shadPS4` active le réseau et conserve
les données dans `user\data\Anime-Sama`. On peut aussi ouvrir directement
`ANSM00001/eboot.bin` avec le réseau activé dans l’émulateur.

La version PS4 utilise VideoOut en 1920 × 1080, Pad, AudioOut et HTTP.
Elle demande les illustrations de 1280 pixels de large et se rabat sur
les miniatures si nécessaire. Pour les playlists HLS, elle privilégie
le débit le plus élevé compatible avec le plafond de 1080p annoncé.
La résolution réelle dépend de la source.

| Manette | Clavier shadPS4 par défaut | Action |
| --- | --- | --- |
| ✕ | N | Valider, lecture ou pause |
| ○ | B | Retour ou arrêt |
| □ | V | Rechercher |
| △ | C | Favoris ou effacer |
| L1 / R1 | Q / U | Changer d’onglet |
| Pavé directionnel | Flèches | Naviguer, avancer ou reculer de 10 secondes |
| Options | Entrée | Vidéo de test depuis le menu |

Testé avec shadPS4 0.22.0 sous Windows pour le catalogue, les favoris,
la recherche à l’écran, la vidéo de test, le début d’un épisode en ligne
et la pause. Le PKG homebrew, les téléchargements et le fonctionnement
sur PS4 physique restent à vérifier.

### Compilation PS4 sous Windows

Installer Python 3.11 ou supérieur avec Pillow, FFmpeg avec libx264,
Zig 0.13.0, LLD et le runtime .NET Core 3.1 pour PkgTool.
Définir ZIG, LLD et DOTNET avec les chemins des exécutables si nécessaire.
Le script récupère OpenOrbis 0.5.4, FFmpeg 6.0 et Jansson 2.14 et vérifie
les archives par SHA-256. OO_PS4_TOOLCHAIN permet de réutiliser un SDK.

```powershell
python -m pip install Pillow
python -m pip install --target target/ps-tools ziglang==0.13.0
python scripts/build-ps4.py
```

Le dossier `dist` reçoit le PKG, le lanceur, le dossier ANSM00001 et le ZIP.
La configuration C de FFmpeg est dans `playstation/ps4-ffmpeg`.
Après modification de ces fichiers, recompiler avec `--clean`.

## Prototype SDL2 et vérifications multiplateformes

Les archives de vérification ne sont pas installables.
L’interface SDL2 affiche le catalogue en 1280 × 720 et agrandit la vidéo
640 × 360. Elle partage avec les autres consoles le réglage du domaine,
les favoris, le téléchargement par épisode ou par saison et la lecture locale.

Croix valide, Rond revient en arrière, Carré ouvre la recherche et Triangle
gère les favoris. L1 et R1 changent d’onglet.

## Vérification de la compilation

Depuis la racine, installer Python 3, Pillow, FFmpeg avec libx264 et Zig 0.13.0.
Définir ZIG avec le chemin de l’exécutable si nécessaire. Sous Windows, le
chemin par défaut correspond à la première commande ci-dessous.

```sh
python -m pip install --target target/ps-tools ziglang==0.13.0
python -m pip install Pillow
python scripts/check-playstation.py
```

Le script récupère les en-têtes des révisions indiquées dans le script.
Utiliser ensuite `--cached` pour réutiliser les fichiers téléchargés.
Les résultats sont dans `target/playstation`.

| Fichier | Portée du contrôle |
| --- | --- |
| powerpc-linux-check.a | PowerPC Linux 32 bits avec les en-têtes de PSL1GHT pour la manette, les événements système et le stockage. Deux déclarations réseau remplacent net/net.h pour éviter un conflit entre musl et newlib. |
| ps4-headers.a | Objets x86-64 compilés avec les en-têtes C de ps4dev/ps4sdk. |
| ps5-headers.a | Objets x86-64 compilés avec les en-têtes C de PS5Dev/PS5SDK et les corrections locales de compat.h. |

Sur PS3, avec ppu-gcc et ppu-ar dans le PATH, définir PSL1GHT à la racine
du SDK et PS3_PORTLIBS au préfixe des bibliothèques PPU. La commande
`python scripts/check-playstation.py --ppu` utilise les vrais en-têtes
réseau et produit l’archive intermédiaire ppu/client.a. Cette variante
reste à tester avec la chaîne PPU.

## Test local

Après génération des ressources, sur un PC avec SDL2 et pkg-config,
exécuter depuis la racine les commandes suivantes.

```sh
cc -std=gnu11 -DANIME_PLAYSTATION -Iwiiu -Itarget/playstation playstation/test.c $(pkg-config --cflags --libs sdl2) -o target/playstation/test
target/playstation/test
```

Le test utilise les pilotes fictifs de SDL2 et une image extraite par FFmpeg.
Il vérifie le doublement des pixels, une entrée manette, le traitement en
arrière-plan et la file audio. Le test séparé wiiu/tests/offline.c simule
une coupure puis vérifie la reprise et la réouverture des fichiers.

## Intégration restante pour le prototype SDL2

Chaque cible nécessite une bibliothèque C compatible et des versions natives
de SDL2, libcurl avec TLS, Jansson et FFmpeg (libavcodec et libavutil avec
H.264, AAC et WebP). Dans le prototype SDL2, les entrées PS4 et PS5 passent par SDL GameController.
Il reste à intégrer les pilotes de chaque cible, à réaliser l’édition de liens
et le conditionnement, puis à vérifier le fonctionnement sur console.

Les chemins par défaut sont /dev_hdd0/game/ANSM00001/USRDIR sur PS3 et
/data/Anime-Sama sur PS4 et PS5. Vérifier les droits et adapter DATA_DIR
à l’installation. Définir ANIME_CA_FILE si libcurl exige un fichier de
certificats explicite. Tester les coupures réseau et le manque de place
avant de valider les téléchargements sur chaque appareil.
