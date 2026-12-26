# Anime-Sama pour Nintendo Switch

**Ma liste → Apparence** propose 38 thèmes. Déplacez la sélection pour prévisualiser les couleurs, puis validez avec A ou touchez un thème. B annule la prévisualisation. Le choix reste dans `theme.bin` sur la carte SD.

En mode portable, touchez les onglets, les fiches, les épisodes ou les touches du clavier. Balayez vers le haut ou la gauche pour avancer dans la liste et dans le sens inverse pour revenir. En lecture, touchez le centre pour mettre en pause ou reprendre, les côtés pour reculer ou avancer de dix secondes et le coin supérieur gauche pour quitter la vidéo.

Port expérimental destiné à une Switch disposant déjà de l’Homebrew Menu. Copiez `Anime-Sama.nro` dans `sdmc:/switch/Anime-Sama/`. Les favoris, le domaine configuré, l’historique et les vidéos restent dans ce dossier.

Utilisez la croix ou le stick pour naviguer, A pour valider, B pour revenir, X pour chercher et Y pour les favoris. L et R changent d’onglet. Le bouton moins lance la vidéo de test intégrée. Le bouton plus quitte le client.

Pour enregistrer une saison, ouvrez la fiche, la saison, la langue puis un épisode. Choisissez **Télécharger la saison**. Le bouton B interrompt le transfert. Relancez la même demande pour réutiliser les segments complets. Retrouvez les épisodes dans **Hors ligne**.

La compilation utilise devkitPro avec switch-dev, switch-curl, switch-ffmpeg et switch-jansson, ainsi que Python avec Pillow et FFmpeg sur l’ordinateur. Lancez `bash scripts/build-switch.sh` à la racine du projet. Le fichier produit est `dist/Anime-Sama.nro`.

La compilation est vérifiée. Le fonctionnement sur console physique reste à tester. Ce port ne cible pas la Switch 2.
