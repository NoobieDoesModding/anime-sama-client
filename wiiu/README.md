# Anime-Sama pour Wii U

Dans **Ma liste → Apparence**, parcourez les 38 thèmes à la manette pour prévisualiser leurs couleurs. Validez pour enregistrer le choix ou revenez en arrière pour annuler.

Cette édition autonome se connecte directement en HTTPS à Anime-Sama et aux hébergeurs vidéo. Elle fonctionne sans serveur local ni PC allumé. Le catalogue et le téléchargement initial nécessitent Internet. La mire de test est intégrée à l’application.

## Lecture hors ligne

Les épisodes récents se trouvent dans **Découvrir**. Choisissez une série, une saison, une langue puis un épisode. Sélectionnez **Télécharger cet épisode** ou **Télécharger la saison**. Le bouton de retour interrompt le transfert. Relancez la même demande pour reprendre les segments terminés. La taille estimée varie selon le débit vidéo.

L’onglet **Hors ligne** ouvre les copies locales sans interroger le catalogue. Si le chargement de l’accueil est bloqué, revenez au menu puis choisissez cet onglet. En cas de coupure pendant la lecture, confirmez la reprise sur la copie locale au début du segment correspondant. Le dossier de téléchargement se trouve à côté du fichier des favoris.

## Installation

- **Wii U avec Aroma** — Depuis l’archive `Anime-Sama-WiiU.zip`, copiez le dossier `wiiu` à la racine de la carte SD en conservant les autres applications. Le fichier doit se trouver dans `sd:/wiiu/apps/Anime-Sama.wuhb`. Lancez Anime-Sama depuis le menu Wii U.
- **Cemu** — Décompressez l’archive puis ouvrez `Anime-Sama.rpx` via **Fichier → Charger**. Pour le tactile, configurez le joueur 1 en Wii U GamePad et ouvrez la vue séparée du GamePad. Un clic dans cette vue simule un appui. Pour tester sans GamePad, choisissez uniquement le profil Wii U Pro Controller et assignez la croix, A, B, + et −.

La console doit être connectée à Internet et son horloge doit être à jour pour la vérification des certificats HTTPS. Aucune adresse de PC à saisir.

## Historique

**Ma liste → Historique** permet de relancer les 128 derniers épisodes depuis le début. La mire de test et les chapitres sont exclus. Le client écrit l’historique dans `sd:/anime-sama-history.json`, séparément des favoris.

Avant la première lecture, vous pouvez copier une sauvegarde JSON Anime-Sama v1 (1 Mio maximum) sous le nom `anime-sama-import.json` dans le même dossier. Le client la lit au démarrage uniquement si le fichier d’historique est absent. Le fichier source reste intact.

## Utilisation

Le téléviseur affiche la sélection à l’affiche, les dernières sorties et les fiches. Sur le GamePad, touchez un onglet puis une vignette. Choisissez une saison, une langue et un épisode. Pendant la lecture sur le téléviseur, le GamePad affiche le temps écoulé et sert de télécommande.

La manette Pro Wii U, la manette classique et la Wiimote sont prises en charge en parallèle du GamePad. Il n’y a aucun mode à activer.

| Action | Manette |
| --- | --- |
| Changer de sélection ou de page | Croix directionnelle |
| Ouvrir, choisir une lettre ou mettre en pause et reprendre | A |
| Revenir, annuler un chargement ou arrêter la vidéo | B |
| Ouvrir le menu latéral depuis l’accueil | B, puis haut ou bas et A |
| Ouvrir la recherche ou envoyer le texte saisi | + |
| Ajouter ou retirer un favori, effacer une lettre au clavier | − |
| Reculer ou avancer d’environ 10 secondes | Gauche ou droite pendant la lecture |

**Ma liste** conserve jusqu’à 128 séries dans `sd:/anime-sama-list.bin`. Si l’écriture échoue, les favoris restent en mémoire jusqu’à la fermeture.

**Test vidéo** joue une mire animée avec une tonalité pendant une minute. Touchez **Test** ou, depuis Découvrir, appuyez sur **B → Haut → A**. Si la connexion échoue au démarrage, fermez le message avec B puis sélectionnez **Test vidéo** dans le menu.

## Compatibilité

Le RPX a été testé dans Cemu 2.6, avec la vue tactile du GamePad puis avec un profil Pro seul. Le WUHB contient le même RPX. Le fonctionnement sur Wii U physique reste à vérifier.

- Le lecteur essaie Uqload puis Vidmoly et sélectionne le débit le plus faible pour limiter la charge sur la console. Certains épisodes ou hébergeurs peuvent rester indisponibles.
- La lecture prend en charge les playlists HLS à la demande non chiffrées, avec segments MPEG-TS indépendants, vidéo H.264 avec délimiteurs d’unités d’accès et audio AAC ADTS. Les sous-titres doivent être intégrés à l’image.
- L’image est traitée en 640 × 360 puis agrandie à 720p. Le son est mixé en mono à 48 kHz. Les sauts reviennent au début d’un segment et de brèves coupures sont possibles entre segments. La position de lecture n’est pas sauvegardée.

## Compiler depuis le dépôt

Ces outils ne servent qu’à produire les fichiers distribués. Sous Linux, installez devkitPro avec les paquets `wiiu-dev`, `wiiu-curl`, `wiiu-mbedtls`, `ppc-brotli`, `ppc-faad2`, `ppc-jansson`, `ppc-libwebp` et `ppc-zlib`. Prévoyez Bash, Python 3 avec Pillow ou uv, FFmpeg avec libx264 pour générer la mire, zip et les certificats racines du système.

```sh
scripts/build-wiiu.sh
```

Le script produit `dist/Anime-Sama.rpx`, `dist/Anime-Sama.wuhb` et `dist/Anime-Sama-WiiU.zip`. Les chemins par défaut sont `/opt/devkitpro` et `/etc/ssl/certs/ca-certificates.crt`. Ils peuvent être modifiés avec `DEVKITPRO` et `WIIU_CA_BUNDLE`. Pour utiliser des portlibs installées ailleurs, définissez `WIIU_PORTLIBS` sur le répertoire contenant `ppc/` et `wiiu/`. Le script accepte aussi les archives devkitPro de `wiiu/packages.sha256` dans `target/wiiu/deps/` avec bsdtar.

### Tests hors ligne du catalogue et du lecteur HLS

Avec un compilateur C et les en-têtes Jansson sur Linux, lancez depuis la racine du dépôt les tests de recherche, de navigation, de sélection de débit et de rejet des playlists incompatibles.

```sh
mkdir -p target/wiiu
cc -std=gnu11 -Wall -Wextra -Werror -Iwiiu wiiu/tests/catalogue.c wiiu/catalogue.c wiiu/hls.c -ljansson -o target/wiiu/tests
target/wiiu/tests
cc -std=gnu11 -Wall -Wextra -Werror -ffunction-sections -Wl,--gc-sections -Iwiiu wiiu/tests/history.c wiiu/catalogue.c wiiu/history.c -ljansson -o target/wiiu/test-history
target/wiiu/test-history
```

## Composants

L’application utilise wut, libcurl, mbed TLS, Brotli, zlib, Jansson, libwebp et FAAD2. Les polices Lato et Bebas Neue sont distribuées sous SIL Open Font License.

Le décodeur AAC FAAD2 est sous licence GPL v2 ou ultérieure. Code from FAAD2 is copyright (c) Nero AG, www.nero.com
