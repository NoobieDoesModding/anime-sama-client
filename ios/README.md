# Prototype iOS en Rust

L’[archive IPA](../dist/Anime-Sama-iOS10-arm64-unsigned.ipa) cible les iPhone et iPad ARM64 sous iOS 10.0 ou ultérieur. Elle ne contient ni signature de distribution ni profil de provisionnement. Une installation standard exige une signature et un profil Apple valides correspondant à l’appareil et à l’identifiant de l’application. Les appareils 32 bits et le simulateur sont exclus.

Le prototype utilise UIKit depuis Rust, le catalogue partagé, une recherche paginée, une sélection locale dans NSUserDefaults, les saisons et les langues proposées par le site. Il tente Uqload puis Vidmoly à la résolution de l’adresse et confie la lecture HLS à AVPlayer. La progression, les thèmes et le changement de serveur en cours de lecture de la version ordinateur ne sont pas inclus.

## Compilation

Depuis la racine du dépôt, avec Rust installé via rustup et les utilitaires zip et unzip disponibles, exécuter les commandes suivantes.

```sh
rustup target add aarch64-apple-ios
scripts/build-ios.sh
```

- **macOS** utilise le SDK iPhoneOS actif dans Xcode. Choisir une chaîne compatible avec la cible 10.0. Le script vérifie la version minimale après édition des liens. Cette voie reste à tester sur Mac. Voir les [cibles Rust Apple](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html) et le [tableau de compatibilité Xcode](https://developer.apple.com/xcode/system-requirements).
- **Linux** utilise Clang, LLVM, LLD et shasum. Le fichier TargetConditionals.h déclare les conditions ARM64 nécessaires à ring. Les fichiers .tbd du dossier link décrivent les imports attendus et les chemins des bibliothèques système. Il s’agit d’une édition de liens expérimentale sans SDK Apple. Le champ SDK du Mach-O est renseigné par LLD. La disponibilité réelle des symboles, des certificats HTTPS et des codecs sur iOS 10 reste à confirmer.

Le script produit un IPA non signé dans dist et sa somme SHA-256. Pour un essai sur appareil, privilégier la compilation macOS, adapter CFBundleIdentifier dans Info.plist au profil de développement, puis signer le paquet avec ce profil et le certificat associé avant installation.

## Vérification

```sh
cargo test --manifest-path ios/Cargo.toml --locked -- --include-ignored
(cd dist && shasum -a 256 -c Anime-Sama-iOS10-arm64-unsigned.ipa.sha256)
```

Le test en ligne passe de la recherche de Naruto à une adresse HLS. Il ne lance pas AVPlayer. Sur appareil, vérifier le démarrage, la recherche, la persistance de Ma liste après fermeture et la lecture d’un épisode avec le son.
