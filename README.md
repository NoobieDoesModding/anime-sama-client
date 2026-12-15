# Anime-Sama Client

**Français** · [English](README.en.md) · [Site du projet](https://noobiedoesmodding.github.io/anime-sama-client/) · [Notes de version](https://github.com/NoobieDoesModding/anime-sama-client/releases/tag/Release-1)

Anime-Sama Client est une application non officielle pour parcourir le catalogue [Anime-Sama](https://anime-sama.tv/), regarder des épisodes et retrouver ses favoris sans créer de compte. Les applications pour ordinateur et mobile partagent un noyau Rust, également accessible en ligne de commande et sous forme de bibliothèque.

## Télécharger la version 1

| Plateforme | Téléchargement | Installation |
| --- | --- | --- |
| Windows 10 et 11 x64 | [Archive ZIP](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-Windows-x64.zip) | Extrayez tous les fichiers dans un même dossier, puis lancez `anime-sama.exe`. |
| Linux x86-64 | [Exécutable](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/anime-sama) | Installez libmpv, puis exécutez `chmod +x anime-sama` et `./anime-sama`. |
| Android 6 et versions ultérieures | [APK signé](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-Android.apk) | Ouvrez le fichier sur l’appareil et confirmez l’installation. |
| iOS 16 et versions ultérieures, ARM64 | [IPA non signé](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-iOS16-arm64-unsigned.ipa) | Signez le prototype avec votre certificat et votre profil de provisionnement avant l’installation. |

**Depuis Beta-1**, installez la version 1 manuellement. Sur mobile, conservez le même identifiant d’application et la même identité de signature, puis installez la mise à jour sans désinstaller l’application pour préserver vos favoris.

Windows 7 SP1 x64 reste expérimental. Donc non incluse dans le repository de la version 1.

## Nouveautés de la version 1

- **Mises à jour** — Au démarrage, le client recherche une mise à jour compatible sur [GitHub Releases](https://github.com/NoobieDoesModding/anime-sama-client/releases), au maximum une fois par jour. Vous pouvez désactiver cette vérification ou la lancer manuellement depuis les paramètres.
- **Interface** — Le client adopte un nouveau logo et de nouvelles icônes. Sur Android et iOS, une galerie présente sept thèmes et un mode automatique qui suit les préférences du système.
- **Performances sur iOS** — Le catalogue charge au maximum deux illustrations à la fois et les redimensionne avant affichage pour limiter la consommation de mémoire.

Chaque téléchargement de mise à jour nécessite votre accord. Le client vérifie la taille du fichier et son empreinte SHA-256. Sur ordinateur, relancez l’application après l’installation. Sur Android, confirmez l’installation lorsque le système vous y invite. Sur iOS, exportez le fichier IPA et signez-le avant de l’installer.

![Interface sur ordinateur avec les titres à la une et les derniers épisodes](assets/preview.png)

## Catalogue et lecture

Recherchez une série par son titre ou lancez une recherche vide pour parcourir le catalogue. Depuis la fiche, choisissez une saison, une langue et un épisode. Vous pouvez enregistrer vos favoris dans **Ma liste** sur chaque appareil.

Sur ordinateur, le client conserve également l’historique, le statut de chaque série et la position de lecture de chaque épisode. La lecture automatique permet d’enchaîner les épisodes d’une même saison.

### Saut automatique des génériques (expérimental)

Cette fonction est disponible dans le code source pour Windows, Linux et Android. Elle reste à intégrer sur iOS et ne figure pas dans les fichiers de la version 1.

Dans les versions de test, les options **Passer l’intro** et **Passer l’outro** sont activées par défaut et se règlent séparément dans les paramètres. Le lecteur utilise les repères [AniSkip](https://api.aniskip.com/docs) pour préserver les scènes avant le générique d’ouverture et après le générique de fin. Sans repères compatibles, la lecture continue normalement. Chaque générique est sauté une seule fois par lecture, ce qui permet de le revoir en revenant en arrière.

Pour rechercher les repères, le client envoie à AniSkip l’identifiant MyAnimeList de la série, le numéro de l’épisode et la durée de la vidéo. Désactivez les deux options pour éviter ces requêtes.

## Installation et compilation par plateforme

Les commandes de compilation se lancent depuis la racine du dépôt. Les scripts placent les fichiers générés dans `dist/`.

### Android

L’APK prend en charge les architectures ARMv7, ARM64, x86 et x86-64. Le lecteur AndroidX Media3 propose la lecture en plein écran, la reprise et le relancement. Sélectionnez **Source → Auto** pour essayer un autre hébergeur en cas d’erreur. **Ma liste** est enregistrée dans une base SQLite privée sur l’appareil.

Dans **Paramètres → Apparence**, touchez [un aperçu](assets/android-themes.png) pour appliquer le thème Clair, Sombre, Sakura, Matcha, Crépuscule, Aurore ou Noël. Sélectionnez **Automatique** pour suivre les préférences du système. L’application mémorise votre choix.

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

Extrayez l’archive dans un dossier dédié, puis lancez `anime-sama.exe`.

- Windows 10 et 11 x64 utilisent libmpv 0.42.0.
- La version Windows 7 est expérimentale et demande un système à jour avec le runtime C universel de Microsoft.
- Gardez `libmpv-2.dll` à côté de l’exécutable.
- Les deux versions demandent un pilote graphique compatible avec OpenGL.

Installez le client dans un dossier accessible en écriture pour permettre les mises à jour depuis l’application. L’archive de mise à jour Windows 7 nécessite une installation existante avec `libmpv-2.dll`. L’archive expérimentale complète est réservée à un usage personnel.

La compilation des archives Windows sous Linux nécessite la chaîne Rust nightly et les outils de compilation croisée MinGW-w64 et LLVM.

```sh
rustup toolchain install nightly --component rust-src
RUSTUP_TOOLCHAIN=nightly scripts/build-windows.sh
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

Choisissez le thème Indigo, Minuit ou Sakura, passez du français à l’anglais ou désactivez les animations. L’application enregistre ces préférences dans `settings.json`.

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
| Échap | Quitter le lecteur ou revenir en arrière |
| Espace ou K | Lecture / Pause |
| F | Plein écran |
| I | Statistiques vidéo |
| Gauche / Droite | Reculer / Avancer de 10 secondes |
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

Le client reconnaît les tags de version sémantique comme `v0.2.0` et les anciens tags `Beta-N`. Il ignore les tags comme `Release-1`. Pour les prochaines publications, utilisez une version sémantique supérieure qui correspond à celle de `Cargo.toml`. Conservez les noms de fichiers définis dans le [script de préparation](scripts/prepare-release.sh). Ce script prépare les fichiers localement sans les publier.

## Crédits et licences des polices

- [Bebas Neue](assets/bebas/OFL.txt) — SIL Open Font License.
- [Lato Bold](assets/OFL.txt) — SIL Open Font License.

Les captures d’écran peuvent afficher des visuels publics provenant du catalogue Anime-Sama.

Le projet a été développé avec l’aide de l’intelligence artificielle et testé sur les plateformes disponibles.
