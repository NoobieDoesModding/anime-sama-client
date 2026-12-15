# Anime-Sama sur iOS

L’[application pour iOS 16 et plus](../dist/Anime-Sama-iOS16-arm64-unsigned.ipa) est destinée aux iPhone et iPad ARM64. L’IPA est fourni sans signature.

Pour conserver vos favoris lors d’une mise à jour, gardez le même identifiant d’application et la même identité de signature. Installez la nouvelle version sans désinstaller la précédente.

## Apparence

Ouvrez **Réglages → Apparence**. Touchez un paysage pour appliquer le thème et le conserver sur l’appareil. Une coche indique votre choix.

- **Clair**, **Sakura**, **Matcha** et **Noël** utilisent des fonds clairs.
- **Sombre**, **Crépuscule** et **Aurore** utilisent des fonds foncés.
- **Automatique** suit le système et utilise **Clair** sur les versions sans mode sombre.

## Liquid Glass

Ouvrez **Réglages** dans la barre du bas. Sur iOS 26 ou plus récent, **Liquid Glass** applique immédiatement l’[effet natif Apple](https://developer.apple.com/documentation/uikit/uiglasseffect) à cette barre. L’effet est actif par défaut et le choix est conservé dans les préférences locales. Le désactiver rend la barre opaque. Les commandes système et AVPlayer conservent le style choisi par iOS.

Sur les versions sans cet effet, le commutateur est grisé. L’option **Réduire la transparence** des réglages d’accessibilité d’iOS impose également un fond opaque sans effacer votre préférence.

L’application utilise UIKit depuis Rust, le catalogue partagé, une recherche paginée, une sélection locale dans NSUserDefaults, les saisons et les langues proposées par le site. Il tente Uqload puis Vidmoly à la résolution de l’adresse et confie la lecture HLS à AVPlayer. La progression et le changement de serveur en cours de lecture de la version ordinateur ne sont pas inclus.

## Compilation

Depuis la racine du dépôt, avec Rust installé via rustup et les utilitaires zip et unzip disponibles, exécuter les commandes suivantes.

```sh
rustup target add aarch64-apple-ios
scripts/build-ios.sh
```

- **macOS** utilise le SDK iPhoneOS actif dans Xcode. Utilisez le SDK iPhoneOS 26 ou plus récent. Le script vérifie la version minimale après édition des liens. Cette voie reste à tester sur Mac. Voir les [cibles Rust Apple](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html) et le [tableau de compatibilité Xcode](https://developer.apple.com/xcode/system-requirements).
- **Linux** utilise Clang, LLVM, LLD et shasum. Le fichier TargetConditionals.h déclare les conditions ARM64 nécessaires à ring. Les fichiers .tbd du dossier link décrivent les imports attendus et les chemins des bibliothèques système. Il s’agit d’une édition de liens expérimentale sans SDK Apple. Le champ SDK du Mach-O est renseigné par LLD.

Le script produit un IPA non signé dans dist et sa somme SHA-256. Pour un essai sur appareil, privilégier la compilation macOS, adapter CFBundleIdentifier dans Info-modern.plist au profil de développement, puis signer le paquet avec ce profil et le certificat associé avant installation.

## Mises à jour

Ouvrez **Réglages → Mises à jour** sur iOS 16 ou plus récent. Vous pouvez désactiver la vérification quotidienne ou rechercher une version maintenant. Le client vérifie l’IPA de son édition avant d’ouvrir la feuille de partage. Signez-le avec la même identité d’application puis installez-le sans supprimer la version précédente. Voir le [guide des mises à jour](../UPDATES.md).

## Vérification

```sh
cargo test --manifest-path ios/Cargo.toml --locked --features modern -- --include-ignored
(cd dist && shasum -a 256 -c Anime-Sama-iOS16-arm64-unsigned.ipa.sha256)
```

Le test en ligne passe de la recherche de Naruto à une adresse HLS. Il ne lance pas AVPlayer. Sur appareil, vérifier le démarrage, la recherche et la persistance de Ma liste après fermeture.

Pour vérifier le son sur l’appareil, régler le volume multimédia à un niveau audible et activer le mode silencieux avant de lancer un épisode. Le son doit rester audible quand on change de mode. Fermer le lecteur en pleine lecture et vérifier que le son s’arrête. Ouvrir un autre épisode et vérifier qu’une seule piste est audible. Répéter avec des écouteurs.

Sur iOS 26 ou plus récent, faites défiler le catalogue derrière la barre. Désactivez Liquid Glass, relancez l’application puis réactivez-le. Vérifiez aussi l’effet du réglage d’accessibilité pendant que l’application est ouverte. Les tests sur ordinateur vérifient la logique de sélection du rendu. Le rendu UIKit nécessite un appareil.
