# Anime-Sama Client

[Français](README.md) · **English** · [Project website](https://noobiedoesmodding.github.io/anime-sama-client/) · [Release notes](https://github.com/NoobieDoesModding/anime-sama-client/releases/tag/Release-1)

Anime-Sama Client is an unofficial app for browsing the [Anime-Sama](https://anime-sama.tv/) catalogue, watching episodes and saving favourites without an account. The desktop and mobile apps share a Rust core that is also available as a command-line tool and a library.

## Download Release 1

| Platform | Download | Installation |
| --- | --- | --- |
| Windows 10 and 11 x64 | [ZIP archive](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-Windows-x64.zip) | Extract all files into the same folder and run `anime-sama.exe`. |
| Linux x86-64 | [Executable](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/anime-sama) | Install libmpv, then run `chmod +x anime-sama` and `./anime-sama`. |
| Android 6 and later | [Signed APK](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-Android.apk) | Open the file on your device and confirm installation. |
| iOS 16 and later, ARM64 | [Unsigned IPA](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-iOS16-arm64-unsigned.ipa) | Sign the prototype with your certificate and provisioning profile before installing it. |

**Upgrading from Beta-1** requires a manual installation of Release 1. To keep your favourites on mobile, use the same application ID and signing identity and install the update over the existing app.

Windows 7 SP1 x64 support remains experimental. This is thus not included in the release.

## What’s new in Release 1

- **Updates** — At startup, the client checks [GitHub Releases](https://github.com/NoobieDoesModding/anime-sama-client/releases) for a compatible version at most once a day. You can disable automatic checks or run a manual check in Settings.
- **Interface** — The client has a new logo and icons. Android and iOS offer a gallery with seven theme previews and an automatic mode that follows the system appearance.
- **iOS performance** — The catalogue loads up to two images at a time and resizes them before display to reduce memory use.

Each update download requires your approval. The client verifies the file size and SHA-256 digest. Restart the desktop app after installation. Android prompts you to confirm installation. On iOS, export the IPA and sign it before installing it.

![Desktop client showing featured titles and the latest episodes](assets/preview.png)

## Catalogue and playback

Search for a series by name or submit an empty search to browse the catalogue. Open a title, then choose a season, language and episode. You can save favourites in **My List** on each device.

The desktop app also tracks viewing history, series status and the last playback position for each episode. Enable autoplay to continue to the next episode in the same season.

### Automatic intro and outro skipping (experimental)

This feature is available in the Windows, Linux and Android source code. The Release 1 downloads do not include it. iOS support is still pending.

In test builds, **Skip intro** and **Skip outro** are enabled by default and can be changed independently in Settings. The player uses [AniSkip](https://api.aniskip.com/docs) timestamps to preserve scenes before the opening credits and after the ending credits. Playback continues normally if no matching timestamps are available. The player skips each segment only once per playback session, so you can rewind to watch it.

To look up timestamps, the client sends the series’ MyAnimeList ID, episode number and video duration to AniSkip. Disable both options to prevent these requests.

## Installation and builds by platform

Run the build commands from the repository root. The build scripts place generated files in `dist/`.

### Android

The APK supports ARMv7, ARM64, x86 and x86-64. The AndroidX Media3 player supports fullscreen playback, resume and retry. Choose **Source → Auto** to try another host after a playback error. **My List** is stored in a private SQLite database on the device.

Under **Paramètres → Apparence**, tap a [theme preview](assets/android-themes.png) to apply Clair, Sombre, Sakura, Matcha, Crépuscule, Aurore or Noël. Select **Automatique** to follow the system appearance. The app remembers your choice.

On Android 6 and 7, the app adds the [ISRG Root X1 root certificate](https://letsencrypt.org/docs/certificate-compatibility/) to the authorities used for video playback. Certificate and domain verification remain enabled.

To build the APK on Linux x86-64, you need JDK 17, stable Rust, Bash, C/C++ tools, CMake, OpenSSL, and the Android SDK.

```sh
export ANDROID_HOME="/path/to/android-sdk"
sdkmanager "platforms;android-36" "build-tools;35.0.0" "ndk;28.2.13676358"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
scripts/build-android.sh
(cd dist && sha256sum -c Anime-Sama-Android.apk.sha256)
```

The following command runs the Android Rust module tests.

```sh
cargo test --locked --manifest-path android/native/Cargo.toml
```

### iOS

The iOS 16+ prototype includes a floating navigation bar, catalogue thumbnails and local favourites. Open **Réglages → Apparence** to choose from the same themes as on Android. On iOS 26 and later, **Réglages → Liquid Glass** switches the navigation bar between the native glass effect and an opaque background.

See the [iOS build and signing instructions](ios/README.md) in French. The following commands build the unsigned IPA.

```sh
rustup target add aarch64-apple-ios
scripts/build-ios.sh
```

### Windows

Extract the ZIP into a dedicated folder, then launch `anime-sama.exe`.

- Windows 10 and 11 x64 use libmpv 0.42.0.
- The Windows 7 build is experimental and requires an up-to-date system with the Microsoft Universal C Runtime.
- Keep `libmpv-2.dll` next to the executable.
- Both builds require a graphics driver with OpenGL support.

Install the desktop client in a writable folder to allow in-app updates. The Windows 7 update archive requires an existing installation with `libmpv-2.dll`. The full experimental archive is for personal use only.

Building Windows archives on Linux requires nightly Rust and the MinGW-w64 and LLVM cross-compilation tools.

```sh
rustup toolchain install nightly --component rust-src
RUSTUP_TOOLCHAIN=nightly scripts/build-windows.sh
(cd dist && sha256sum -c SHA256SUMS)
```

### Linux

The desktop build has been tested on Linux with Wayland. The x86-64 binary requires a graphical environment, OpenGL and libmpv. Building from source also requires stable Rust and the libmpv development files.

On Arch Linux, the `mpv` package usually provides the required dependencies.

```sh
cargo run --release --locked
```

## Desktop interface

Open [Settings](assets/settings.png) with the gear icon or **Ctrl+,**. Use **Back** or **Escape** to return to the previous page.

| Layout | Navigation |
| --- | --- |
| [Magazine](assets/preview.png) | Featured titles, themed rows and classics |
| [Mosaic](assets/mosaic.png) | Top navigation and large artwork |
| [Compact list](assets/compact.png) | One row per title and icon-only navigation |

Choose the Indigo, Midnight or Sakura theme, switch between French and English, or disable animations. The desktop app saves these preferences in `settings.json`.

### My List on desktop

**My List** keeps followed titles, their viewing status, and viewing history. Starting the first episode automatically places a title in **Watching**.

The app saves progress every ten seconds during playback, when you pause and on normal shutdown. Data is stored in `library.sqlite3`, next to `settings.json`.

### Player

Open a title page, choose a season, audio language, and episode, then start playback. Move the pointer to show the controls.

- **Auto host** tries Uqload and then Vidmoly when those sources are available.
- **Auto quality** targets up to 720p at approximately 2.5 Mbit/s.
- **Eco** prefers the lowest available bitrate.
- **HD** requests the highest quality available.
- **Retry** requests a fresh link and tries to resume at the previous position.
- **Video cache** can pre-load up to 60 seconds to disk and is disabled by default.
- **Stats** shows resolution, decoder, and playback information.

| Shortcut | Action |
| --- | --- |
| Ctrl+K | Open search |
| Enter | Confirm |
| Escape | Leave the player or go back |
| Space or K | Play / Pause |
| F | Fullscreen |
| I | Video statistics |
| Left / Right | Seek back / forward 10 seconds |
| Up / Down | Adjust volume |
| M | Mute / Unmute |
| Ctrl+Q or Ctrl+W | Close the window |

## Use the terminal client

```sh
cargo run -- latest
cargo run -- scans
cargo run -- search "one piece"
cargo run -- search "a" 2
cargo run -- info naruto
```

On Linux x86-64, run `./anime-sama check-update` to check for updates. With the desktop build, `./anime-sama update` downloads and installs the available update. Restart the app afterwards.

The optional page number starts at 1. An empty search browses the catalogue. For `info`, use the slug from a title result, for example `one-piece` for `/catalogue/one-piece/`.

Use `--no-default-features` to run the command-line client without building the desktop interface.

```sh
cargo run --locked --no-default-features -- search "blue box"
```

## Use the Rust library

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

The blocking client uses `ureq` for HTTPS requests and `scraper` to read HTML pages. The library does not use an account or authenticate with the website.

## Local backups

On desktop, application data is saved outside the project folder.

- Windows — `%LOCALAPPDATA%\anime-sama` or `%APPDATA%\anime-sama` if the first location is unavailable
- Linux — `$XDG_DATA_HOME/anime-sama`, usually `~/.local/share/anime-sama`

The library uses `library.sqlite3`, while preferences use `settings.json`. Legacy watch-list entries remain stored in the `watchlist` folder.

Every watch-list edit creates a numbered backup and a matching `.bak` file. Files are checked at startup, and a backup can be used if the main file is damaged.

Keep a separate copy of this folder on another device. A local backup does not protect against disk failure or the deletion of the entire folder.

## Compatibility and limitations

The catalogue is read from Anime-Sama's public pages without signing in or running the site's JavaScript. Text usually reflects the language and formatting published by the site.

Playback supports Uqload and Vidmoly streams that can be resolved automatically. Other hosts remain accessible through the **Anime-Sama** button, which opens the page in a browser. Website, link, or CDN changes may temporarily prevent playback.

Signed video URLs are not saved in the local library. Special episodes may be identified from their season position when the site's numbering cannot be parsed.

## Checks

Unit tests mainly use local HTML samples and do not contact Anime-Sama.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --no-default-features
cargo clippy --locked --all-targets -- -D warnings
```

These optional tests use the network to check stream resolution, AniSkip timestamps and GitHub downloads. The GitHub test downloads the Beta-1 APK without running it.

```sh
cargo test --locked --lib live_stream -- --ignored
cargo test --locked --lib live_markers -- --ignored
cargo test --locked --lib github_download -- --ignored
```

## Preparing future releases

The updater recognises semantic version tags such as `v0.2.0` and historical `Beta-N` tags. It ignores tags such as `Release-1`. For future releases, use a higher semantic version that matches the version in `Cargo.toml`. Keep the asset names defined in [the release preparation script](scripts/prepare-release.sh). The script prepares files locally without publishing them.

## Credits and font licences

- [Bebas Neue](assets/bebas/OFL.txt) — SIL Open Font License.
- [Lato Bold](assets/OFL.txt) — SIL Open Font License.

Screenshots may show public artwork from the Anime-Sama catalogue.

The project was developed with AI assistance and tested on the available platforms.
