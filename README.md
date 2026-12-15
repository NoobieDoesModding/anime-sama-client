# Anime-Sama

**Langues : [Français](README.md) · [English](README.en.md)**

Un client non officiel pour parcourir le catalogue [Anime-Sama](https://anime-sama.tv/) et regarder ses épisodes. Il propose une interface graphique sur ordinateur, des applications mobiles expérimentales, ainsi qu’un outil en ligne de commande.

Le projet est écrit en Rust, avec un noyau partagé entre les différents clients. Il a été réalisé avec l’assistance de l’intelligence artificielle, puis vérifié et testé sur le projet et les plateformes disponibles. D’autres plateformes pourront être prises en charge ultérieurement.

> Anime-Sama est indépendant de ce projet. Consultez toujours le site officiel pour vérifier les disponibilités et les droits associés au contenu.

## Aperçu

![Desktop client showing featured titles and the latest episodes](assets/preview.png)

## Fonctionnalités

- Parcourir le catalogue, les nouveautés et les titres à la une.
- Rechercher une série par nom, même en saisissant une recherche vide pour afficher le catalogue.
- Consulter les fiches, saisons, langues audio et épisodes.
- Lire les épisodes dans un lecteur plein écran.
- Basculer automatiquement entre les hébergeurs disponibles lorsque le flux principal est indisponible.
- Choisir entre les modes Éco, Auto et HD selon la qualité souhaitée.
- Reprendre la lecture après une coupure ou un passage en arrière-plan.
- Sauvegarder une liste personnelle de favoris.
- Suivre la progression, les statuts de visionnage et la dernière position de chaque épisode sur ordinateur.
- Enchaîner automatiquement les épisodes, lorsque cette option est activée.
- Utiliser trois présentations sur ordinateur : Magazine, Mosaïque et Liste compacte.
- Personnaliser les thèmes, les animations et la langue de l’interface.
- Ouvrir une fiche directement sur Anime-Sama depuis l’application.
- Utiliser les fonctionnalités du catalogue depuis une bibliothèque Rust ou depuis le terminal.

## Plateformes prises en charge

| Plateforme | État | Téléchargement ou lancement |
| --- | --- | --- |
| Android 6 et plus | Application disponible | [APK](dist/Anime-Sama-Android.apk) |
| Windows 10 / 11 x64 | Application disponible | [ZIP Windows](dist/Anime-Sama-Windows-x64.zip) |
| Windows 7 SP1 x64 | Édition expérimentale | [ZIP Windows 7](dist/Anime-Sama-Windows-7-x64-experimental.zip) |
| Linux | Interface graphique et terminal | [Exécutable x86-64](dist/anime-sama) |
| iOS 16+ | Prototype ARM64 non signé | [IPA iOS 16](dist/Anime-Sama-iOS16-arm64-unsigned.ipa) |

Les archives mobiles sont des prototypes non publiés sur les magasins officiels. L’APK Android est signé. L’IPA iOS nécessite une signature Apple avant installation.

D’autres plateformes pourront être ajoutées dans une prochaine étape du projet, notamment macOS, ainsi que des ports natifs supplémentaires et une meilleure prise en charge des appareils mobiles.

### Mises à jour automatiques

Depuis la **0.2.0-beta.2**, les cinq éditions vérifient GitHub Releases au démarrage une fois par jour. Vous pouvez désactiver cette vérification ou la lancer depuis les paramètres. Le téléchargement demande votre accord et le client vérifie l’empreinte SHA-256. Relancez le client sur ordinateur après installation. Android demande confirmation et la version iOS exporte un IPA à signer. Consultez le [guide des mises à jour](UPDATES.md).

### Android

Installez `Anime-Sama-Android.apk` sur un appareil Android 6 ou plus récent. L’APK contient les architectures ARM 32 bits, ARM 64 bits, x86 et x86-64.

- Recherchez un titre ou affichez le catalogue avec une recherche vide.
- Choisissez la saison, la langue et l’épisode depuis la fiche.
- Utilisez **Source → Auto** pour essayer les autres hébergeurs après une erreur.
- Le lecteur AndroidX Media3 prend en charge le plein écran, la reprise et le relancement.
- **Ma liste** est enregistrée localement dans une base SQLite privée à l’application.
- Dans **Paramètres → Apparence**, touchez [un aperçu](assets/android-themes.png) pour appliquer Sakura, Matcha, Crépuscule, Aurore, Noël, Clair ou Sombre. **Automatique** suit le système. Votre choix reste enregistré sur l’appareil.

Sur Android 6 et 7, l’application ajoute le [certificat racine ISRG Root X1](https://letsencrypt.org/docs/certificate-compatibility/) aux autorités utilisées pour la lecture vidéo. La vérification des noms de domaine reste active.

Pour compiler l’APK sous Linux x86-64, un JDK 17, Rust stable, Bash, les outils C/C++, CMake, OpenSSL et le SDK Android sont nécessaires.

```sh
export ANDROID_HOME="/chemin/vers/le/sdk"
sdkmanager "platforms;android-36" "build-tools;35.0.0" "ndk;28.2.13676358"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
scripts/build-android.sh
(cd dist && sha256sum -c Anime-Sama-Android.apk.sha256)
```

Les tests d’intégration du lecteur Android peuvent être lancés avec :

```sh
cargo test --locked --manifest-path android/native/Cargo.toml
```

### iOS

L’application pour **iOS 16+** propose une barre flottante et des vignettes. Sur iOS 26 ou plus récent, **Réglages → Liquid Glass** change le fond de la barre. Vous trouverez les mêmes thèmes que sur Android dans **Réglages → Apparence**.

L’IPA nécessite un appareil ARM64, un certificat et un profil de provisionnement adaptés. Consultez les [instructions iOS](ios/README.md) avant toute compilation ou installation.

### Windows

Extrayez l’archive dans un dossier dédié, puis lancez `anime-sama.exe`.

- Windows 10 et 11 x64 utilisent libmpv 0.42.0.
- La version Windows 7 est expérimentale et demande un système à jour avec le runtime C universel de Microsoft.
- Gardez `libmpv-2.dll` à côté de l’exécutable.
- Les deux versions demandent un pilote graphique compatible avec OpenGL.

La bibliothèque de visionnage est enregistrée dans `%LOCALAPPDATA%\anime-sama\watchlist`, ou dans `%APPDATA%\anime-sama\watchlist` si le premier emplacement n’est pas disponible.

Pour compiler les archives Windows depuis Linux :

```sh
rustup toolchain install nightly --component rust-src
RUSTUP_TOOLCHAIN=nightly scripts/build-windows.sh
(cd dist && sha256sum -c SHA256SUMS)
```

### Linux

La version bureau a été testée sous Linux avec Wayland. L’exécutable x86-64 demande un environnement graphique, OpenGL et libmpv. Pour compiler, ajoutez Rust stable et les fichiers de développement de libmpv.

Sur Arch Linux, le paquet `mpv` fournit généralement les dépendances nécessaires :

```sh
cargo run --release --locked
```

## Interface graphique

La roue dentée ou le raccourci **Ctrl+,** ouvre les paramètres. **Retour** ou **Échap** revient à la page précédente.

- **Magazine** : sélection à la une, rangées thématiques et classiques.
- **Mosaïque** : navigation en haut de page et grandes images.
- **Liste compacte** : une ligne par titre et une navigation réduite à des icônes.
- **Thèmes** : Indigo, Minuit et Sakura.
- **Langues** : interface disponible en français et en anglais.
- **Animations** : peuvent être désactivées sans modifier l’expérience principale.

Les préférences sont enregistrées dans `settings.json`, à côté de la bibliothèque.

### Ma liste sur ordinateur

**Ma liste** conserve les titres suivis, leur statut et l’historique de visionnage. Le premier épisode démarré place automatiquement le titre dans **En cours**.

La progression est enregistrée toutes les dix secondes, lorsqu’une vidéo est mise en pause et lors de la fermeture normale. Les données sont conservées dans `library.sqlite3`, à côté de `settings.json`.

### Lecteur

Depuis une fiche, choisissez une saison, une langue et un épisode, puis lancez la lecture. Déplacez la souris pour afficher les commandes.

- **Serveur Auto** tente Uqload puis Vidmoly selon les sources disponibles.
- **Qualité Auto** vise jusqu’à 720p avec environ 2,5 Mbit/s.
- **Éco** privilégie le débit minimal.
- **HD** demande la meilleure qualité disponible.
- **Relancer** demande un nouveau lien et tente de reprendre à la position précédente.
- **Cache vidéo** peut précharger jusqu’à 60 secondes sur disque ; il est désactivé par défaut.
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

Le numéro de page est facultatif et commence à 1. Une recherche vide parcourt le catalogue. Pour `info`, utilisez le slug présent dans l’adresse du résultat, par exemple `one-piece` pour `/catalogue/one-piece/`.

Pour construire uniquement le client terminal et la bibliothèque :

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

Sur ordinateur, les données sont enregistrées hors du dossier du projet :

- Windows : `%LOCALAPPDATA%\anime-sama`
- Linux : `$XDG_DATA_HOME/anime-sama`, soit généralement `~/.local/share/anime-sama`

La bibliothèque utilise `library.sqlite3` et les préférences utilisent `settings.json`. La liste compatible avec les anciennes versions reste enregistrée dans le dossier `watchlist`.

Chaque modification de la liste crée une nouvelle sauvegarde numérotée et un fichier `.bak`. Les fichiers sont vérifiés au démarrage, puis les sauvegardes peuvent être utilisées si le fichier principal est endommagé.

Gardez une copie séparée de ce dossier sur un autre appareil : une sauvegarde locale ne protège pas contre la perte du disque ou la suppression complète du dossier.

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

Pour vérifier une résolution de flux en ligne :

```sh
cargo test --locked --lib live_stream -- --ignored
```

## Licence des polices

- [Bebas Neue](assets/bebas/OFL.txt) : SIL Open Font License.
- [Lato Bold](assets/OFL.txt) : SIL Open Font License.

Les captures d’écran peuvent afficher des visuels publics provenant du catalogue Anime-Sama.
