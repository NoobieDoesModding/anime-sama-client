# Animations et téléchargements

## Utilisation

- **Windows et Linux** — Choisir un épisode ou la saison dans la fiche. Ouvrir le tiroir Téléchargements pour suivre le débit, le temps estimé et les demandes en attente. Le tiroir est masqué pendant la lecture. Les fichiers terminés restent dans Hors ligne.
- **Android** — Les actions de l’écran Hors ligne et de la notification contrôlent le transfert actif. Autoriser les notifications pour voir les commandes système. Les images du catalogue utilisent le défilement natif. Le service de type dataSync garde un verrou de veille partiel pendant un transfert. Android peut suspendre ou arrêter le service. Le processus ne redémarre pas automatiquement après un arrêt forcé.
- **iOS** — L’écran Hors ligne contient la progression et les commandes de la tâche active. Le travail utilise un thread Rust tant que le processus est actif. Il peut être suspendu par iOS.
- **Consoles** — Ouvrir un épisode et sélectionner Télécharger cet épisode ou Télécharger la saison. Pendant un transfert, dans Hors ligne, la commande Recherche suspend puis relance et la commande Favoris annule. Utiliser carré et triangle sur PS4, triangle et carré sur Vita, X et Y sur Switch, 3DS et Xbox 360. Les fichiers terminés sont indexés après validation. Rouvrir Hors ligne pour actualiser la liste.

Les flux pris en charge sont les listes HLS finies avec segments MPEG-TS indépendants et sans chiffrement. Un segment incomplet est exclu de la bibliothèque. Les segments terminés restent disponibles pour une nouvelle tentative du même média. Les tâches en attente sont conservées en mémoire. Sur ordinateur, le fichier pending.json permet de relancer la tâche interrompue. La vitesse indiquée est une moyenne et les estimations dépendent de la taille des segments.

## Architecture et compilation

Le calcul des ressorts et de la courbe de Bézier se trouve dans `src/animation.rs`. Le bureau utilise egui, les vues Android communiquent avec Rust via JNI et les vues iOS utilisent UIKit. La version native des consoles conserve le lecteur, le réseau et la bibliothèque existants en C. Le module `src/console_motion.rs` expose les animations par ABI C sur les cibles compatibles. Les scripts exécutent rustc en plus des outils de chaque plateforme.

```sh
rustup target add x86_64-unknown-freebsd  # PS4 et vérifications des en-têtes PS4/PS5
rustup target add aarch64-unknown-none    # Switch
cargo test --locked --lib --no-default-features
cargo check --locked --tests
cargo check --locked --manifest-path android/native/Cargo.toml
cargo check --locked --manifest-path ios/Cargo.toml
```

Le test `wiiu/tests/offline.c` se lance dans un dossier vide. Il découpe des paquets MPEG-TS à des positions arbitraires et teste plusieurs tours du tampon, une corruption, une panne réseau et une reprise.

La file C accepte douze demandes. Le worker réseau écrit par blocs de 12 032 octets dans un tampon circulaire de quatre blocs. Une requête prioritaire peut interrompre un transfert. La reprise se fait après la lecture ou la navigation, à la prochaine disponibilité du worker. Un appel système bloqué peut retarder la prise en compte d’une commande. Les consoles n’utilisent pas deux sessions HTTP en parallèle.

## Limites de rendu

Le bureau prépare une couche gaussienne sur le thread de décodage. Android utilise un effet de flou matériel sur les appareils compatibles à partir de l’API 31 disposant d’une classe mémoire suffisante. Les consoles conservent leurs surfaces et leur présentation natives, avec des transformations calculées sur CPU et des animations à la demande. Les consoles anciennes n’ont pas été migrées vers des passes GPU dédiées. L’absence d’allocation concerne le calcul des ressorts et le pool statique. Elle ne s’étend pas à l’ensemble des bibliothèques d’interface ou au décodage. Les fréquences de rafraîchissement dépendent des appareils.
