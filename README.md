# Anime-Sama Client — Release 3 (version 1.3)

**Français** · [English](README.en.md) · [Notes de la Release 3](RELEASE-3.md) · [Versions publiées](https://github.com/NoobieDoesModding/anime-sama-client/releases)

Anime-Sama Client est une application indépendante pour explorer le catalogue d’[Anime-Sama](https://anime-sama.tv/), regarder des épisodes, lire des mangas et retrouver ses favoris sans compte.

![Accueil du client de bureau](assets/preview.png)

## Nouveautés de la version 1.3

- **Téléchargements** — Choisissez un épisode ou une saison. La file affiche la progression et le débit. Sur Android, la notification permet de piloter le transfert lorsque l’application est réduite.
- **Lecture de mangas** — Sur console, ouvrez **Ma liste → Mangas** pour rechercher un titre sur MangaDex, lire en français ou en anglais et reprendre à la dernière page.
- **Interface** — Le bureau propose [63 dispositions](LAYOUTS.md). Le focus animé accompagne la navigation. Sur console, ouvrez **Ma liste → Apparence** pour choisir un thème.
- **Consoles** — Le port PS4 prend en charge les touches DualShock, les affiches en haute définition et le rendu en 1080p. Sur Switch, les menus et le lecteur prennent aussi en charge le tactile.

## Choisir sa plateforme

| Plateforme | Installation et état |
| --- | --- |
| Windows et Linux | [Compilation du client de bureau](#windows). Le lecteur utilise libmpv. |
| Android | [Compilation de l’APK](#android). Pour conserver vos données, utilisez le même identifiant et la même clé de signature. |
| iOS 16+ | [Compilation et signature](ios/README.md). Le système peut suspendre les transferts lorsque l’application passe en arrière-plan. |
| PS4 | [Guide PS4 et shadPS4](playstation/README.md). Port expérimental. |
| Switch | [Compilation et commandes](switch/README.md). |
| Wii U, 3DS, Vita et Xbox 360 | [Wii U](wiiu/README.md) · [3DS](3ds/README.md) · [Vita](vita/README.md) · [Xbox 360](xbox360/README.md). Ports expérimentaux. |
| PS3 et PS5 | [Vérifications de compilation](playstation/README.md). Aucun paquet installable fourni. |

La Release 3 correspond au tag `Release-3` et à la version logicielle `1.3.0`. Consultez les [publications GitHub](https://github.com/NoobieDoesModding/anime-sama-client/releases) pour les fichiers disponibles. Les archives de code source nécessitent une compilation.

[Catalogue et lecture](#catalogue-et-lecture) · [Compilation](#installation-et-compilation-par-plateforme) · [Commandes hors ligne](MOTION.md) · [Terminal](#utiliser-lapplication-dans-le-terminal)

## Catalogue et lecture

Recherchez une série par son titre ou lancez une recherche vide pour parcourir le catalogue. Depuis la fiche, choisissez une saison, une langue et un épisode. Vous pouvez enregistrer vos favoris dans **Ma liste** sur chaque appareil.

### Historique et sauvegardes JSON (version de développement)

Ouvrez **Ma liste → Historique** pour retrouver les épisodes lancés, du plus récent au plus ancien. Les éditions VF et VOSTFR sont distinctes. Chaque appareil conserve son historique localement. Les liens vidéo temporaires ne sont jamais enregistrés.

| Version | Utilisation |
| --- | --- |
| Windows et Linux | Déposez le JSON dans l’onglet Historique ou collez son chemin, puis cliquez sur **Importer**. Pour **Exporter**, choisissez un nouveau nom de fichier. |
| Android et iOS | Dans **Historique**, choisissez un fichier JSON à importer ou exportez votre historique. Le client conserve jusqu’à 500 entrées. |
| Wii U, PS Vita, Nintendo 3DS et Xbox 360 | Ouvrez **Historique** en tête de liste pour relancer l’un des 128 derniers épisodes. Les guides des consoles indiquent où copier une sauvegarde initiale. |

[Exemple JSON fictif](examples/history.json) · L’import lit la catégorie `histo` des sauvegardes Anime-Sama v1. Les favoris et les statuts restent inchangés. Sur ordinateur et mobile, les chapitres importés ouvrent la page des scans dans le navigateur. Les consoles conservent uniquement les vidéos. Un fichier JSON contient des données de visionnage personnelles. Ne le publiez pas.

Le JSON identifie l’épisode sans préciser la seconde de lecture. Sur ordinateur, les positions déjà enregistrées dans SQLite restent prioritaires. La lecture automatique permet d’enchaîner les épisodes d’une même saison.

Avec l’exécutable de bureau, vous pouvez également utiliser le terminal.

```sh
./anime-sama import-history sauvegarde.json
./anime-sama export-history historique.json
```

### Saut automatique des génériques (expérimental)

Cette fonction est disponible dans le code source pour Windows, Linux et Android. L’intégration iOS reste à réaliser.

### Modifier l’adresse d’Anime-Sama

Sur ordinateur, ouvrez **Paramètres → Site Anime-Sama**. Sur Android et iOS, ouvrez **Réglages → Site Anime-Sama**. Saisissez le domaine ou son adresse HTTPS sans chemin, puis choisissez **Enregistrer**. **Rétablir** restaure l’adresse par défaut.

Sur Wii U, 3DS, Vita et Xbox 360, ouvrez **Ma liste → Réglages : site Anime-Sama**. Saisissez uniquement le domaine puis validez avec **OK**. Le client ajoute HTTPS. Videz le champ et validez pour rétablir l’adresse par défaut. La console enregistre le domaine à côté des favoris si le stockage est accessible en écriture.

Utilisez un domaine de confiance qui conserve le format du catalogue et du lecteur. Ce réglage ne modifie ni MangaDex ni les mises à jour.

### Profils et reprise sur Android

Au démarrage, choisis un profil ou crée le tien. Touche l’avatar dans l’en-tête pour changer de profil ou modifier le nom et la couleur. Le profil « Moi » conserve la liste et l’historique des versions précédentes. Les six profils locaux possibles partagent les téléchargements et les réglages. Ils ne sont pas protégés par un code.

Chaque profil a ses favoris, son historique dans **Ma liste** et ses positions de lecture vidéo. L’export JSON contient les épisodes, sans les minutages ni les lectures MangaDex. Dans **Mangas**, sélectionne un chapitre pour le lire, fais glisser la page pour avancer ou reculer, et touche deux fois ou pince pour zoomer. La rangée **Reprendre** retrouve la dernière page affichée pour les 30 derniers chapitres.

Sur iOS et les consoles, ouvre **Ma liste → Historique** pour revoir un épisode. Les consoles enregistrent aussi les lectures hors ligne. Sur PC, la commande `anime-sama history` utilise la bibliothèque de la version bureau.

### Lecture hors ligne

Depuis la fiche d’une série, sélectionnez la saison et la langue, puis téléchargez un épisode ou la saison. Sur console, ouvrez d’abord l’épisode pour afficher ces choix. Les épisodes récents sont dans **Découvrir**. L’onglet **Hors ligne** donne accès aux téléchargements terminés même si le site ne répond plus.

Le lecteur prend en charge les listes HLS terminées avec segments MPEG-TS non chiffrés. L’estimation de l’espace nécessaire se base sur un segment et peut varier. Le téléchargement conserve les segments terminés. Après une longue coupure, relancez le même téléchargement à qualité identique. Sur ordinateur, **Hors ligne → Reprendre le téléchargement** relance la dernière demande interrompue. Sur ordinateur et console, laissez l’application ouverte. Sur Android, utilisez la notification pour suspendre, reprendre ou annuler un transfert.

Sur ordinateur et Android, si la lecture en ligne se bloque, choisissez **Continuer hors ligne** lorsqu’une copie locale existe. Sur console, validez la proposition pour reprendre au début du segment correspondant. Sur iOS, le lecteur utilise d’abord la copie déjà disponible.

Les fichiers sont stockés dans le dossier de données de l’application sur ordinateur et mobile, et à côté des favoris sur console. Sur Xbox 360, la limite de la sauvegarde se manifeste à l’écriture. Utilisez uniquement des contenus dont vous avez le droit de conserver une copie.

### MangaDex

Sur console, ouvrez **Ma liste → Mangas**. Recherchez un titre dans cette
rubrique puis choisissez un chapitre FR ou EN. Gauche et droite changent de
page, haut et bas font défiler, la touche de validation change le zoom et
la touche de recherche masque les commandes. **Reprendre** rouvre le dernier
chapitre à la page enregistrée dans `manga.bin`. La lecture nécessite Internet.
Voir [le lecteur pour consoles](wiiu/MANGA.md).

Les versions bureau, Android et iOS proposent un onglet **Mangas** connecté à MangaDex. Vous pouvez parcourir les titres, ouvrir les chapitres disponibles en français ou en anglais et lire les pages depuis l’application.

Dans les versions de test, les options **Passer l’intro** et **Passer l’outro** sont activées par défaut et se règlent séparément dans les paramètres. Le lecteur utilise les repères [AniSkip](https://api.aniskip.com/docs) pour préserver les scènes avant le générique d’ouverture et après le générique de fin. Sans repères compatibles, la lecture continue normalement. Chaque générique est sauté une seule fois par lecture, ce qui permet de le revoir en revenant en arrière.

Pour rechercher les repères, le client envoie à AniSkip l’identifiant MyAnimeList de la série, le numéro de l’épisode et la durée de la vidéo. Désactivez les deux options pour éviter ces requêtes.

## Installation et compilation par plateforme

Les commandes de compilation se lancent depuis la racine du dépôt. Les scripts placent les fichiers générés dans `dist/`.

### Préparer les icônes

Après clonage, générez les icônes avant de compiler le client de bureau ou les consoles. Les fichiers produits restent locaux.

```sh
python -m pip install Pillow resvg-py
python scripts/platform-icons.py
```

Pour la PS4 et les vérifications PS5, installez la cible Rust avec `rustup target add x86_64-unknown-freebsd`. Pour la Switch, utilisez `rustup target add aarch64-unknown-none`.

### Interface mobile en développement

Les versions de développement Android et iOS 16+ partagent une barre flottante avec quatre onglets, **Découvrir**, **Catalogue**, **Épisodes** et **Ma liste**. L’accueil réunit une sélection à l’affiche et des rangées horizontales. Touchez l’icône des curseurs en haut de l’écran pour ouvrir les réglages.

[Aperçu Android en mode clair](assets/android-preview.png) · [Thème Crépuscule](assets/android-dusk.png)

### Wii U — Aroma et Cemu (expérimental)

[Anime-Sama Wii U](wiiu/README.md) accède directement au catalogue et aux épisodes par Internet. Aucun PC ni serveur local n’est nécessaire sur la console. L’accueil reprend les rubriques des versions mobile et PC. Le GamePad propose la navigation tactile, un clavier et les commandes de lecture. La croix et les boutons permettent aussi de tout contrôler sans GamePad.

Copiez `Anime-Sama.wuhb` dans `wiiu/apps/` sur la carte SD pour Aroma. Dans Cemu, ouvrez directement `Anime-Sama.rpx`. La lecture a été testée dans Cemu 2.6 avec des flux HLS compatibles. Le fonctionnement sur console physique reste à confirmer.

[Aperçu Wii U](assets/wiiu-tv.png) · [Écran du GamePad](assets/wiiu-gamepad.png) · [Installation, commandes et compilation](wiiu/README.md)

### PS Vita — VitaShell et Vita3K (expérimental)

[Anime-Sama pour PS Vita](vita/README.md) se connecte directement en Wi-Fi au catalogue et aux épisodes. Installez `Anime-Sama.vpk` avec VitaShell sur une console compatible homebrew. Vous pouvez transférer le fichier depuis un téléphone. La recherche et les listes sont tactiles. Les gâchettes changent d’onglet et le pavé arrière permet de parcourir la vidéo.

[Capture dans Vita3K](assets/vita-preview.png) · [Installation, commandes et compilation](vita/README.md). La lecture a été testée dans Vita3K. Le fonctionnement sur console physique reste à confirmer.

### Nintendo 3DS — Homebrew Launcher et Azahar (expérimental)

[Anime-Sama sur 3DS](3ds/README.md) charge le catalogue et les épisodes directement en Wi-Fi, sans PC. L’écran du haut affiche les fiches et la vidéo. En bas, utilisez le clavier tactile, les quatre onglets et les commandes de lecture. Les boutons permettent aussi de naviguer.

[Aperçu dans Azahar](assets/3ds-preview.png) · [Installation et commandes](3ds/README.md). La lecture logicielle peut saccader. Les tests ont été réalisés dans Azahar, sans essai sur console physique.

### Xbox 360 — Xenia Edge (expérimental)

[Anime-Sama sur Xbox 360](xbox360/README.md) charge le catalogue et les épisodes directement en HTTPS. Ouvrez `Anime-Sama.xex` dans Xenia Edge ou extrayez le ZIP et lancez `Anime-Sama/default.xex`. Utilisez **X** pour rechercher, **Y** pour les favoris et **START** pour une mire avec son sans connexion.

[Aperçu dans Xenia Edge](assets/xbox360-preview.png) · [Commandes et compilation](xbox360/README.md). La lecture a été testée sur émulateur. Le fonctionnement sur console physique reste à confirmer.

### Android

L’APK prend en charge les architectures ARMv7, ARM64, x86 et x86-64. Le lecteur AndroidX Media3 propose la lecture en plein écran, la reprise et le relancement. Sélectionnez **Source → Auto** pour essayer un autre hébergeur en cas d’erreur. **Ma liste** est enregistrée dans une base SQLite privée sur l’appareil.

Dans **Réglages → Apparence**, touchez [un aperçu](assets/android-themes.png) pour choisir parmi les palettes disponibles. Sélectionnez **Automatique** pour suivre les préférences du système. L’application mémorise votre choix.

Sur Android 6 et 7, l’application ajoute le [certificat racine ISRG Root X1](https://letsencrypt.org/docs/certificate-compatibility/) aux autorités utilisées pour la lecture vidéo. La vérification des noms de domaine reste active.

Pour compiler l’APK sous Linux x86-64, un JDK 17, Rust stable, Bash, les outils C/C++, CMake, OpenSSL et le SDK Android sont nécessaires.

```sh
export ANDROID_HOME="/chemin/vers/le/sdk"
sdkmanager "platforms;android-36" "build-tools;35.0.0" "ndk;28.2.13676358"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
scripts/build-android.sh
(cd dist && sha256sum -c Anime-Sama-Android.apk.sha256)
```

La commande suivante exécute les tests du module Rust pour Android.

```sh
cargo test --locked --manifest-path android/native/Cargo.toml
```

### iOS

Le prototype iOS 16 et versions ultérieures propose une barre de navigation flottante, des vignettes dans le catalogue et des favoris locaux. **Réglages → Apparence** donne accès aux mêmes thèmes que sur Android. À partir d’iOS 26, **Réglages → Liquid Glass** permet de choisir entre l’effet de verre natif et un fond opaque pour la barre de navigation.

Consultez les [instructions de compilation et de signature pour iOS](ios/README.md). Les commandes suivantes génèrent l’IPA non signé.

```sh
rustup target add aarch64-apple-ios
scripts/build-ios.sh
```

### Windows

Le client pour Windows 10 et 11 x64 utilise libmpv 0.42.0 et nécessite un pilote graphique compatible avec OpenGL. Extrayez l’archive dans un dossier accessible en écriture pour permettre les mises à jour, puis lancez `anime-sama.exe`. Gardez `libmpv-2.dll` à côté de l’exécutable.

La compilation de l’archive Windows sous Linux nécessite Rust stable, MinGW-w64 et LLVM.

```sh
rustup target add x86_64-pc-windows-gnu
scripts/build-windows.sh
(cd dist && sha256sum -c SHA256SUMS)
```

### Linux

La version bureau a été testée sous Linux avec Wayland. L’exécutable x86-64 demande un environnement graphique, OpenGL et libmpv. Pour compiler, ajoutez Rust stable et les fichiers de développement de libmpv.

Sur Arch Linux, le paquet `mpv` fournit généralement les dépendances nécessaires.

```sh
cargo run --release --locked
```

## Interface sur ordinateur

Ouvrez les [paramètres](assets/settings.png) avec la roue dentée ou **Ctrl+,**. Utilisez **Retour** ou **Échap** pour revenir à la page précédente.

| Présentation | Navigation |
| --- | --- |
| [Magazine](assets/preview.png) | Sélection à la une, rangées thématiques et classiques |
| [Mosaïque](assets/mosaic.png) | Navigation en haut de page et grandes illustrations |
| [Liste compacte](assets/compact.png) | Une ligne par titre et navigation par icônes |

Dans **Paramètres → Interface**, choisissez parmi [63 dispositions réparties en sept familles](LAYOUTS.md). Le sélecteur près de la recherche permet aussi de changer de disposition en parcourant le catalogue. Survolez les miniatures dans Cinéma et Double vue, utilisez les flèches pour changer de groupe ou faites défiler les rangées de Pellicule horizontalement. Terminal affiche une liste sans couvertures.

Une palette est suggérée pour chaque disposition. Choisissez parmi les thèmes partagés et les trois thèmes classiques du bureau, passez du français à l’anglais ou désactivez les animations. L’application enregistre ces préférences dans `settings.json`.

### Ma liste sur ordinateur

**Ma liste** conserve les titres suivis, leur statut et l’historique de visionnage. Le premier épisode démarré place automatiquement le titre dans **En cours**.

Le client enregistre la progression toutes les dix secondes pendant la lecture, à la mise en pause et lors de la fermeture normale. Les données sont conservées dans `library.sqlite3`, à côté de `settings.json`.

### Lecteur

Depuis une fiche, choisissez une saison, une langue et un épisode, puis lancez la lecture. Déplacez la souris pour afficher les commandes.

- **Serveur Auto** tente Uqload puis Vidmoly selon les sources disponibles.
- **Qualité Auto** vise jusqu’à 720p avec environ 2,5 Mbit/s.
- **Éco** privilégie le débit minimal.
- **HD** demande la meilleure qualité disponible.
- **Relancer** demande un nouveau lien et tente de reprendre à la position précédente.
- **Cache vidéo** peut précharger jusqu’à 60 secondes sur disque. Il est désactivé par défaut.
- **Infos** affiche la résolution, le décodeur et les statistiques de lecture.

| Raccourci | Action |
| --- | --- |
| Ctrl+K | Ouvrir la recherche |
| Entrée | Valider |
| Échap | Fermer le menu, quitter le plein écran puis revenir en arrière |
| Clic / double-clic sur la vidéo | Lecture ou pause / plein écran |
| Clic sur le compteur | Alterner entre durée écoulée et temps restant |
| S | Régler la vitesse de 0,5× à 2× |
| E | Afficher les épisodes |
| P / N | Épisode précédent / suivant |
| Espace ou K | Lecture / Pause |
| F | Plein écran |
| I | Statistiques vidéo |
| J / L ou Gauche / Droite | Reculer / Avancer de 10 secondes |
| Haut / Bas | Régler le volume |
| M | Activer / Désactiver le son |
| Ctrl+Q ou Ctrl+W | Fermer la fenêtre |

## Utiliser l’application dans le terminal

```sh
cargo run -- latest
cargo run -- scans
cargo run -- search "one piece"
cargo run -- search "a" 2
cargo run -- info naruto
```

Sous Linux x86-64, utilisez `./anime-sama check-update` pour rechercher une mise à jour. Avec la version de bureau, `./anime-sama update` télécharge et installe la mise à jour disponible. Relancez ensuite l’application.

Le numéro de page est facultatif et commence à 1. Une recherche vide parcourt le catalogue. Pour `info`, utilisez le slug présent dans l’adresse du résultat, par exemple `one-piece` pour `/catalogue/one-piece/`.

Utilisez `--no-default-features` pour lancer le client en ligne de commande sans compiler l’interface graphique.

```sh
cargo run --locked --no-default-features -- search "blue box"
```

## Utiliser la bibliothèque Rust

```rust
use anime_sama::Client;

fn main() -> Result<(), anime_sama::Error> {
    let client = Client::default();
    let page = client.search("one piece", 1)?;

    if let Some(title) = page.titles.first() {
        let details = client.details(&title.slug)?;
        println!("{}\n{}", details.name, details.synopsis);
    }

    Ok(())
}
```

Le client bloquant utilise `ureq` pour les requêtes HTTPS et `scraper` pour lire les pages HTML. La bibliothèque n’utilise pas de compte et ne s’authentifie pas sur le site.

## Sauvegarde locale

Sur ordinateur, les données sont enregistrées hors du dossier du projet.

- Windows — `%LOCALAPPDATA%\anime-sama` ou, à défaut, `%APPDATA%\anime-sama`
- Linux — `$XDG_DATA_HOME/anime-sama`, soit généralement `~/.local/share/anime-sama`

La bibliothèque utilise `library.sqlite3` et les préférences utilisent `settings.json`. La liste compatible avec les anciennes versions reste enregistrée dans le dossier `watchlist`.

Chaque modification de la liste crée une nouvelle sauvegarde numérotée et un fichier `.bak`. Les fichiers sont vérifiés au démarrage, puis les sauvegardes peuvent être utilisées si le fichier principal est endommagé.

Gardez une copie séparée de ce dossier sur un autre appareil. Une sauvegarde locale ne protège pas contre la perte du disque ou la suppression complète du dossier.

## Compatibilité et limites

Le catalogue est lu depuis les pages publiques d’Anime-Sama, sans connexion ni exécution du JavaScript du site. Les textes sont généralement ceux publiés par le site.

La lecture prend en charge les flux Uqload et Vidmoly identifiés automatiquement. Les autres hébergeurs restent accessibles depuis le bouton **Anime-Sama**, qui ouvre la page dans le navigateur. Les changements du site, des liens ou des CDN peuvent empêcher temporairement la lecture.

Les adresses vidéo signées ne sont pas conservées dans la bibliothèque locale. Certains épisodes spéciaux peuvent être identifiés à partir de leur position dans la saison lorsque la numérotation du site ne peut pas être interprétée.

## Vérifications

Les tests unitaires utilisent principalement des exemples HTML locaux et ne contactent pas Anime-Sama.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --no-default-features
cargo clippy --locked --all-targets -- -D warnings
```

Les tests facultatifs suivants vérifient la résolution d’un flux, la récupération des repères AniSkip et le téléchargement depuis GitHub. Ils nécessitent une connexion réseau. Le dernier test télécharge l’APK de Beta-1 sans l’exécuter.

```sh
cargo test --locked --lib live_stream -- --ignored
cargo test --locked --lib live_markers -- --ignored
cargo test --locked --lib github_download -- --ignored
```

## Préparation des prochaines versions

La version 1.3.0 reconnaît le tag `Release-3`. Pour les versions suivantes, préférez un tag sémantique correspondant à `Cargo.toml`. Le [script de préparation](scripts/prepare-release.sh) vérifie les fichiers locaux sans les publier.

## Crédits et licences des polices

- [Bebas Neue](assets/bebas/OFL.txt) — SIL Open Font License.
- [Lato Bold](assets/OFL.txt) — SIL Open Font License.

Les captures d’écran peuvent afficher des visuels publics provenant du catalogue Anime-Sama.

Le projet a été développé avec l’aide de l’intelligence artificielle et testé sur les plateformes disponibles.
