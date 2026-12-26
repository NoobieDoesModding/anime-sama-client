# Anime-Sama pour Xbox 360

Appuyez sur A ou B pour passer l’animation de démarrage. Sous **Ma liste**,
choisissez **Apparence** pour les 38 thèmes et **Disposition** pour les vues
Classique, Cinéma et Galerie de l’accueil et du catalogue. Validez avec A.
La sauvegarde Xbox conserve les deux choix séparément si elle est disponible.
Pendant la lecture, A met en pause et affiche la progression de l’épisode.

Cette version expérimentale affiche le catalogue en 720p. Elle récupère les fiches et les épisodes directement en HTTPS. Les polices, les certificats et une mire de test sont intégrés au XEX. Aucun serveur local ni autre appareil n’est nécessaire pendant l’utilisation.

## Lecture hors ligne

Les épisodes récents se trouvent dans **Découvrir**. Choisissez une série, une saison, une langue puis un épisode. Sélectionnez **Télécharger cet épisode** ou **Télécharger la saison**. Le bouton de retour interrompt le transfert. Relancez la même demande pour reprendre les segments terminés. La taille estimée varie selon le débit vidéo.

L’onglet **Hors ligne** ouvre les copies locales sans interroger le catalogue. Si le chargement de l’accueil est bloqué, revenez au menu puis choisissez cet onglet. En cas de coupure pendant la lecture, confirmez la reprise sur la copie locale au début du segment correspondant. Le dossier de téléchargement se trouve à côté du fichier des favoris.

## Essai dans Xenia

1. Ouvrez `Anime-Sama.xex` dans Xenia Edge. Si vous avez choisi le ZIP, décompressez-le et ouvrez `Anime-Sama/default.xex`.
2. Connectez une manette ou configurez les touches qui correspondent aux boutons Xbox dans l’émulateur.
3. Appuyez sur **START** depuis le menu pour vérifier la vidéo et le son sans Internet. La mire animée dure une minute et émet un son de 440 Hz. **B** revient au menu.
4. Pour lire un épisode, choisissez une série, une saison, une langue puis un épisode. L’accès à Internet est nécessaire pour le catalogue et les vidéos en ligne.

| Bouton Xbox | Action |
| --- | --- |
| Croix ou stick gauche | Naviguer, faire défiler les affiches ou les pages |
| A | Valider, saisir une lettre, mettre en pause ou reprendre |
| B | Revenir en arrière, ouvrir le menu latéral ou arrêter la vidéo |
| X | Ouvrir la recherche ou envoyer le texte saisi |
| Y | Ajouter ou retirer un favori, effacer une lettre au clavier |
| LB / RB | Changer d’onglet |
| Gauche / droite en lecture | Reculer ou avancer d’environ dix secondes, au début du segment disponible |
| START | Lancer le test audio et vidéo depuis le menu |
| BACK | Quitter l’application |

Les favoris sont enregistrés dans une sauvegarde Xbox appelée `MaListe`. Si le stockage Xbox est indisponible, le client essaie d’écrire `anime-sama-list.bin` à côté du XEX. Si l’émulateur refuse l’écriture, les favoris restent en mémoire pendant la session et un message le signale.

## Historique

**Ma liste → Historique** permet de relancer les 128 derniers épisodes depuis le début. La mire de test et les chapitres sont exclus. Le client écrit l’historique dans `anime:/history.json`, séparément des favoris.

Avant la première lecture, vous pouvez copier une sauvegarde JSON Anime-Sama v1 (1 Mio maximum) sous le nom `import.json` dans le même dossier. Le client la lit au démarrage uniquement si le fichier d’historique est absent. Le fichier source reste intact. Si le stockage Xbox est indisponible, les fichiers de secours sont `game:/anime-sama-history.json` et `game:/anime-sama-import.json`.

## Compatibilité

Tests effectués dans Xenia Edge 20261216.1 sous Linux avec Vulkan. Le catalogue, la recherche, la sauvegarde après redémarrage, la mire à 440 Hz, plusieurs segments du premier épisode de *Blue Box*, la pause et le déplacement dans la vidéo ont fonctionné. Sur les passages mesurés, Xenia indiquait environ 24 images par seconde. Le menu est redessiné sur action ou à intervalles de 500 ms. Le faible compteur d’images au repos est donc normal.

Le contrôle statique de xsdk signale des instructions PowerPC `mcrf` et `rldic` susceptibles de poser problème dans certaines versions de Xenia. Si une autre variante bloque, essayez la version Edge testée ci-dessus.

Le lecteur décode en logiciel des flux HLS en segments MPEG-TS avec image H.264 et son AAC. Les listes chiffrées, les pistes audio séparées et les lecteurs nécessitant un navigateur ne sont pas pris en charge. La fluidité dépend du flux et du système. La vidéo est réduite à 640 × 360 avant l’affichage en 720p.

Si la résolution de noms de l’émulateur échoue, l’application essaie le DNS chiffré de Cloudflare à l’adresse `https://1.1.1.1/dns-query` pour la session. En cas d’erreur réseau, vérifiez l’horloge, l’accès à Internet et le fonctionnement du site. La vérification des certificats reste active.

Le XEX homebrew est destiné aux émulateurs et aux consoles capables de lancer du code non signé. Les essais sur Xbox 360 physique restent à faire.

## Compilation sous Linux x86-64

Il faut Git, Bash, GCC et G++, Make, CMake, Bison, Flex, les en-têtes GMP, MPFR et MPC, Texinfo, curl, patch, tar, xz, zip, Python 3 avec Pillow ou uv, et FFmpeg avec libx264 pour générer la mire. La première compilation construit la chaîne PowerPC et peut prendre plusieurs minutes. Depuis la racine du dépôt, lancez les commandes suivantes.

```sh
scripts/build-xbox360.sh
(cd dist && sha256sum -c Anime-Sama-Xbox360.sha256)
```

Le script utilise [xsdk](https://github.com/xenosworks/xsdk), les versions Xbox 360 de libcurl et Mbed TLS, Jansson et les décodeurs de FFmpeg 6.0. Le compilateur et les bibliothèques restent dans `target/xbox360`. La variable `JOBS` règle le nombre de tâches parallèles, `XSDK_TOOLCHAIN` permet d’utiliser un compilateur xsdk existant et `XBOX360_CA_BUNDLE` désigne un autre fichier PEM de certificats racines.

Le paquet de sources contient les fichiers communs des répertoires `wiiu` et `3ds`, les fichiers propres à la Xbox 360 et les sources de FFmpeg sous LGPL 2.1 ou ultérieure. Le script `xbox360/dependencies.sh` permet de modifier la configuration de la bibliothèque avant de rééditer les liens. Les licences des composants sont fournies avec le ZIP de l’application.
