# Anime-Sama Client — Release 3 (version 1.3)

Cette version regroupe les changements depuis la Release 2. Vous pouvez désormais lancer un téléchargement depuis la fiche d’une série, suivre sa progression et retrouver vos épisodes dans **Hors ligne**. Sur les consoles, **Ma liste → Mangas** ouvre le lecteur MangaDex.

## Téléchargements et lecture hors ligne

- **Windows et Linux** — Le tiroir Téléchargements affiche les demandes en attente, le pourcentage, le débit moyen et une estimation du temps restant. Chaque demande peut être suspendue, reprise ou annulée.
- **Android** — Un service de premier plan maintient le transfert lorsque l’application est réduite. La notification affiche la progression et les commandes. Android peut interrompre le service selon ses restrictions d’arrière-plan.
- **iOS** — L’écran Hors ligne affiche la tâche en cours et ses commandes. Les transferts dépendent de la durée d’exécution accordée par iOS.
- **Consoles** — La file accepte douze demandes. Le téléchargement écrit les segments par blocs dans un tampon circulaire de 47 Kio. La navigation et la lecture passent en priorité. Sur PS4, dans Hors ligne, utilisez **□** pour suspendre ou reprendre et **△** pour annuler.

Le lecteur accepte les listes HLS terminées contenant des segments MPEG-TS indépendants et non chiffrés. Une nouvelle tentative réutilise les segments terminés lorsque la source reste compatible. Les éléments en attente ne survivent pas tous à la fermeture de l’application.

## Interface et commandes

- Le bureau propose 63 dispositions réparties en sept familles. Le focus animé agrandit la carte active. La bannière réagit au pointeur et les aperçus en cours de chargement affichent un reflet.
- Les cartes Android réagissent au focus. Les appareils compatibles peuvent afficher une couche de flou sur la bannière.
- Le port PS4 utilise un rendu 1080p, des repères DualShock, la navigation au stick gauche et une animation de démarrage créditant NoobieDoesModding.
- Sur console, ouvrez **Ma liste → Apparence** pour choisir un thème. Les dispositions Classique, Cinéma et Galerie sont disponibles sur PS4 et Xbox 360. La Switch prend aussi en charge le tactile.
- Un générateur crée les icônes de douze plateformes à partir du torii et du serpent d’Anime-Sama. Les icônes PS5, Nintendo 3DS, Android, Xbox 360 et Switch ont été redessinées pour mieux distinguer chaque plateforme.

## Lecteur de mangas

Le lecteur console utilise un adaptateur C dérivé du profil MangaDex de Kotatsu Parsers Redo. Il propose la recherche, la sélection de chapitres français et anglais hébergés sur MangaDex, le zoom, le défilement et un signet pour la dernière page lue. La lecture des mangas nécessite une connexion. La PS4 privilégie les pages originales et les petites consoles demandent d’abord les images compressées.

## Compilation et migration

Cette publication fournit le code source. Depuis la racine du dépôt, générez les icônes avant de compiler le client de bureau ou les consoles.

```sh
python -m pip install Pillow resvg-py
python scripts/platform-icons.py
```

Le tag Git est `Release-3`. La version de l’application est `1.3.0`. Les anciens clients peuvent ignorer ce tag. Pour mettre à jour une application mobile sans perdre vos données, conservez son identifiant et sa clé de signature.

## Vérifications et limites

- Tests locaux du cœur Rust, de l’interface de bureau et des composants iOS indépendants d’UIKit.
- Compilation Android pour ARMv7, ARM64, x86 et x86-64. La persistance des transferts écran éteint reste à vérifier sur appareil.
- Compilation PS4, Switch, 3DS et Wii U. Les essais sous shadPS4 ont couvert la navigation, la lecture de mangas et le démarrage de transferts HLS.
- PS3 et PS5 restent au stade des vérifications de compilation. Les versions Vita et Xbox 360 restent expérimentales. Les performances n’ont pas été mesurées sur consoles physiques.

Consultez les guides du dépôt pour la compilation, les commandes par plateforme et les limites des lecteurs.
