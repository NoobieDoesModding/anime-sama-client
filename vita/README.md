# Anime-Sama pour PS Vita

Le fichier **Anime-Sama.vpk** contient l’application native, les certificats HTTPS et une mire de test. La Vita se connecte au catalogue et aux hébergeurs vidéo par Wi-Fi. Une fois installée, l’application fonctionne sans ordinateur, serveur local ni APK.

![Accueil dans Vita3K](../assets/vita-preview.png)

## Lecture hors ligne

Les épisodes récents se trouvent dans **Découvrir**. Choisissez une série, une saison, une langue puis un épisode. Sélectionnez **Télécharger cet épisode** ou **Télécharger la saison**. Le bouton de retour interrompt le transfert. Relancez la même demande pour reprendre les segments terminés. La taille estimée varie selon le débit vidéo.

L’onglet **Hors ligne** ouvre les copies locales sans interroger le catalogue. Si le chargement de l’accueil est bloqué, revenez au menu puis choisissez cet onglet. En cas de coupure pendant la lecture, confirmez la reprise sur la copie locale au début du segment correspondant. Le dossier de téléchargement se trouve à côté du fichier des favoris.

## Installer depuis un téléphone

Cette édition nécessite une PS Vita configurée pour les applications homebrew et équipée de VitaShell. Si votre console est encore d’origine, consultez le [guide PS Vita](https://vita.hacks.guide/fr_FR/) avant de transférer le fichier.

1. Téléchargez `Anime-Sama.vpk` sur le téléphone. Gardez le fichier tel quel.
2. Connectez la Vita et le téléphone au même réseau Wi-Fi privé. Dans VitaShell, appuyez sur **START**, choisissez **FTP** pour **SELECT button**, fermez les réglages et appuyez sur **SELECT**.
3. Dans un client FTP sur le téléphone, saisissez l’adresse et le port affichés par VitaShell. Envoyez le VPK dans `ux0:data/`.
4. Coupez le transfert FTP dans VitaShell, ouvrez `ux0:data/Anime-Sama.vpk` et confirmez l’installation. Lancez **Anime-Sama** depuis l’écran d’accueil.

Le transfert USB est également possible. Voir les [instructions VitaShell pour transférer et installer un VPK](https://vita.hacks.guide/installing-vitadeploy.html).

## Historique

**Ma liste → Historique** permet de relancer les 128 derniers épisodes depuis le début. La mire de test et les chapitres sont exclus. Le client écrit l’historique dans `ux0:data/AnimeSama/history.json`, séparément des favoris.

Avant la première lecture, vous pouvez copier une sauvegarde JSON Anime-Sama v1 (1 Mio maximum) sous le nom `import.json` dans le même dossier. Le client la lit au démarrage uniquement si le fichier d’historique est absent. Le fichier source reste intact.

## Utiliser l’application

Touchez une vignette, choisissez une saison, une langue puis un épisode. Balayez vers le haut ou vers le bas pour changer de page. Les favoris sont enregistrés dans `ux0:data/AnimeSama/list.bin` (128 séries maximum).

| Commande | Fonction |
| --- | --- |
| L / R | Onglet précédent ou suivant |
| Croix directionnelle | Naviguer, changer de page ou d’affiche |
| Croix (×) | Ouvrir, saisir une lettre ou mettre en pause et reprendre |
| Rond (○) | Revenir ou annuler un chargement |
| Carré (□) | Ajouter ou retirer un favori, effacer une lettre au clavier |
| Triangle (△) ou START | Ouvrir la recherche ou envoyer le texte saisi |
| SELECT ou bouton Test | Lancer une mire animée avec une tonalité de 440 Hz |
| Gauche / droite ou balayage horizontal du pavé arrière | Reculer ou avancer d’environ dix secondes |

Pendant la lecture, touchez l’image pour mettre en pause et afficher les commandes. Touchez **Retour** ou appuyez sur Rond pour revenir aux épisodes. Pour vérifier le lecteur sans réseau, fermez le message de connexion avec Rond et appuyez sur SELECT.

## Compatibilité

Le VPK a été testé dans Vita3K 0.2.1, build 4651, avec le rendu OpenGL. Dans Vita3K, installez le VPK puis lancez Anime-Sama. Le clic gauche simule l’écran avant et le glissement avec le bouton droit simule le pavé arrière dans la version testée. Les performances et l’installation sur une PS Vita physique restent à confirmer.

Le lecteur choisit le débit le plus faible des sources HLS compatibles (Uqload puis Vidmoly). Il décode la vidéo H.264 jusqu’à 1280 × 720 avec SceVideodec et mixe le son AAC en mono à 48 kHz. Les flux doivent utiliser des segments MPEG-TS indépendants non chiffrés avec délimiteurs d’unités d’accès et audio ADTS. Les sous-titres doivent être intégrés à l’image. Certains épisodes peuvent être indisponibles. Le déplacement reprend en début de segment, avec un décalage possible et parfois une courte coupure. La position de lecture n’est pas sauvegardée.

## Compiler

Sous Linux x86-64, utilisez Bash, curl, tar, xz, bzip2, les utilitaires GNU, CMake, Make, FFmpeg avec libx264 et Python 3 avec Pillow ou uv. À la racine du dépôt, lancez la commande suivante.

```sh
scripts/build-vita.sh
```

Le script télécharge [VitaSDK](https://vitasdk.org/) et les bibliothèques nécessaires dans `target/vita/` et vérifie leurs empreintes SHA-256. Une installation existante peut être sélectionnée avec `VITASDK`. Utilisez `VITA_CA_BUNDLE` si votre magasin de certificats diffère de `/etc/ssl/certs/ca-certificates.crt`. Les fichiers produits sont `dist/Anime-Sama.vpk` et `dist/Anime-Sama.vpk.sha256`. L’identifiant de l’application est `ANSM00001`.

Le code commun du catalogue, de la navigation, du réseau, du démultiplexage MPEG-TS et des textes est dans `wiiu/`. Les [tests du catalogue et des playlists](../wiiu/README.md#tests-hors-ligne-du-catalogue-et-du-lecteur-hls) s’appliquent aux deux plateformes.

Les bibliothèques liées comprennent libcurl, mbed TLS, zlib, Zstandard, libwebp, Jansson et FAAD2. Les polices Lato et Bebas Neue sont sous SIL Open Font License. Le décodeur FAAD2 est sous licence GPL v2 ou ultérieure. Code from FAAD2 is copyright (c) Nero AG, www.nero.com
