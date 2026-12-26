# Anime-Sama pour Nintendo 3DS

Dans **Ma liste → Apparence**, parcourez les 38 thèmes à la manette pour prévisualiser leurs couleurs. Validez pour enregistrer le choix ou revenez en arrière pour annuler.

Cette version expérimentale se connecte au catalogue et aux hébergeurs en Wi-Fi. Une fois le fichier copié, aucun PC ni serveur local n’est nécessaire. Les fiches et la vidéo occupent l’écran du haut. Le clavier, les listes et les commandes de lecture sont sur l’écran tactile.

![Accueil sur les deux écrans dans Azahar](../assets/3ds-preview.png)

## Lecture hors ligne

Les épisodes récents se trouvent dans **Découvrir**. Choisissez une série, une saison, une langue puis un épisode. Sélectionnez **Télécharger cet épisode** ou **Télécharger la saison**. Le bouton de retour interrompt le transfert. Relancez la même demande pour reprendre les segments terminés. La taille estimée varie selon le débit vidéo.

L’onglet **Hors ligne** ouvre les copies locales sans interroger le catalogue. Si le chargement de l’accueil est bloqué, revenez au menu puis choisissez cet onglet. En cas de coupure pendant la lecture, confirmez la reprise sur la copie locale au début du segment correspondant. Le dossier de téléchargement se trouve à côté du fichier des favoris.

## Lancement

- **Dans Azahar**, ouvrez directement `Anime-Sama.3dsx`. Cliquez dans l’écran du bas pour simuler le stylet.
- **Sur une console déjà équipée du Homebrew Launcher**, extrayez le dossier `3ds` de `Anime-Sama-3DS.zip` à la racine de la carte SD. Vérifiez le chemin `/3ds/Anime-Sama/Anime-Sama.3dsx`. Ouvrez ensuite Anime-Sama depuis le Homebrew Launcher.
- **Pour tester sans Internet**, revenez au menu avec B si l’accueil attend le réseau ou affiche une erreur. Appuyez sur SELECT pour lire une mire animée avec un son de 440 Hz. B arrête la mire.

Le catalogue et le téléchargement initial nécessitent Internet. Les vidéos locales sont enregistrées dans `/3ds/Anime-Sama/downloads/`. Les favoris sont stockés sur la carte SD dans `/3ds/Anime-Sama/list.bin`. Conservez ce fichier lors des mises à jour.

## Historique

**Ma liste → Historique** permet de relancer les 128 derniers épisodes depuis le début. La mire de test et les chapitres sont exclus. Le client écrit l’historique dans `/3ds/Anime-Sama/history.json`, séparément des favoris.

Avant la première lecture, vous pouvez copier une sauvegarde JSON Anime-Sama v1 (1 Mio maximum) sous le nom `import.json` dans le même dossier. Le client la lit au démarrage uniquement si le fichier d’historique est absent. Le fichier source reste intact.

## Commandes

| Bouton | Action |
| --- | --- |
| Croix ou pad circulaire | Parcourir les titres et les pages |
| L / R | Changer d’onglet entre Découvrir, Catalogue, Hors ligne et Ma liste |
| A | Ouvrir une fiche, valider ou mettre en pause et reprendre |
| B | Revenir en arrière ou arrêter la lecture |
| X | Ouvrir le clavier ou lancer la recherche |
| Y | Ajouter ou retirer un favori, effacer une lettre au clavier |
| Gauche / droite pendant la lecture | Reculer ou avancer d’environ 10 secondes, au début du segment disponible |
| SELECT depuis le menu | Tester la vidéo et le son |
| START | Quitter l’application |

## État des tests

Dans Azahar 2127.1.1, le catalogue, la recherche tactile, la persistance d’un favori, la mire et plusieurs segments d’un épisode ont été testés. La lecture peut saccader ou prendre du retard sur le son. Aucun test sur une console physique pour le moment.

Le lecteur choisit le débit le plus faible annoncé. Il décode en logiciel les flux HLS non chiffrés en segments MPEG-TS avec vidéo H.264 et son AAC. Chaque segment est limité à 4 Mio et 30 secondes. Certains hébergeurs et formats restent incompatibles. Le client demande le mode rapide sur New 3DS. Il n’utilise pas le décodeur matériel MVD. Pour le son, il essaie NDSP puis CSND. Si aucun des deux services ne fonctionne, l’écran tactile le signale.

## Compilation sous Linux x86-64

Installez Bash, les outils de compilation usuels, Make, curl, bsdtar, tar, xz, zip, FFmpeg avec libx264 pour générer la mire, Python 3 et Pillow ou uv. À la racine du projet, lancez ces commandes.

```sh
scripts/build-3ds.sh
(cd dist && sha256sum -c Anime-Sama-3DS.sha256)
```

Le script installe devkitARM, libctru et les bibliothèques nécessaires dans `target/3ds`. Il vérifie les empreintes des archives avant extraction. Pour utiliser un SDK déjà complet, définissez `N3DS_SDK` sur sa racine. Le certificat utilisé par défaut provient de `/etc/ssl/certs/ca-certificates.crt`. La variable `N3DS_CA_BUNDLE` permet de choisir un autre fichier PEM.

Les sources de l’interface et du lecteur se trouvent dans `3ds/`. Le catalogue, la gestion des listes et le traitement HLS sont partagés avec la Wii U et la Vita dans `wiiu/`. L’archive séparée `Anime-Sama-3DS-sources.zip` contient ces fichiers, les ressources, les scripts et le code source de FFmpeg 6.0. Pour recompiler avec des modifications de FFmpeg, adaptez `3ds/dependencies.sh` après l’extraction des sources. Le lecteur utilise libavcodec et libavutil sous LGPL 2.1 ou ultérieure. Les polices Lato et Bebas Neue sont sous SIL Open Font License.
