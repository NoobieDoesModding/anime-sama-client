# Anime-Sama

**Languages: [Français](README.md) · [English](README.en.md)**

An unofficial client for browsing the [Anime-Sama](https://anime-sama.tv/) catalogue and watching episodes. It provides a desktop interface, experimental mobile apps, and a command-line tool.

The project is written in Rust, with a shared core used by the different clients. It was developed with AI assistance and reviewed and tested on the available project builds and platforms. Additional platforms may be supported in the future.

> Anime-Sama is independent of this project. Always check the official website for content availability and applicable rights.

## Preview

![Desktop client showing featured titles and the latest episodes](assets/preview.png)

## Features

- Browse the catalogue, new releases, and featured titles.
- Search for a series by name, or use an empty search to browse the catalogue.
- View series details, seasons, audio languages, and episodes.
- Play episodes in a fullscreen player.
- Automatically switch between available hosts if the main stream is unavailable.
- Choose Eco, Auto, or HD according to your preferred quality.
- Resume playback after a network interruption or while returning to the app.
- Save a personal list of favorite titles.
- Track viewing status, progress, and the latest position of each episode on desktop.
- Automatically continue to the next episode when enabled.
- Choose between three desktop layouts: Magazine, Mosaic, and Compact.
- Customize themes, animations, and the interface language.
- Open a title directly on Anime-Sama from the app.
- Access catalogue features through the Rust library or the terminal.

## Supported platforms

| Platform | Status | Download or launch |
| --- | --- | --- |
| Android 6+ | Available app | [APK](dist/Anime-Sama-Android.apk) |
| Windows 10 / 11 x64 | Available app | [Windows ZIP](dist/Anime-Sama-Windows-x64.zip) |
| Windows 7 SP1 x64 | Experimental build | [Windows 7 ZIP](dist/Anime-Sama-Windows-7-x64-experimental.zip) |
| Linux | Desktop interface and terminal | [x86-64 binary](dist/anime-sama) |
| iOS 16+ | Unsigned ARM64 prototype | [iOS 16 IPA](dist/Anime-Sama-iOS16-arm64-unsigned.ipa) |

The mobile archives are prototypes that are not published in official app stores. The Android APK is signed. The iOS IPA requires Apple signing before installation.

Additional platforms may be added in the future, including macOS, native ports for more systems, and improved mobile-device support.

### Automatic updates

Starting with **0.2.0-beta.2**, all five editions check GitHub Releases at startup once a day. You can turn this off or check manually in settings. Downloads require confirmation and are verified against GitHub’s SHA-256 digest. Restart the desktop app after installation. Android requests installer confirmation. The iOS app exports an IPA for signing and installation. See the [release guide in French](UPDATES.md).

### Android

Install `Anime-Sama-Android.apk` on Android 6 or newer. The APK includes ARM 32-bit, ARM 64-bit, x86, and x86-64 builds.

- Search for a title or display the catalogue using an empty search.
- Choose a season, audio language, and episode from the title page.
- Use **Source → Auto** to try alternate hosts after a playback error.
- The AndroidX Media3 player supports fullscreen, resume, and retry.
- **My List** is stored locally in a private SQLite database.
- In **Paramètres → Apparence**, tap [a preview](assets/android-themes.png) to apply Sakura, Matcha, Crépuscule, Aurore, Noël, Clair or Sombre. **Automatique** follows the system. The app remembers your choice on this device.

On Android 6 and 7, the app adds the [ISRG Root X1 root certificate](https://letsencrypt.org/docs/certificate-compatibility/) to the authorities used for video playback. Certificate and domain verification remain enabled.

To build the APK on Linux x86-64, you need JDK 17, stable Rust, Bash, C/C++ tools, CMake, OpenSSL, and the Android SDK.

```sh
export ANDROID_HOME="/path/to/android-sdk"
sdkmanager "platforms;android-36" "build-tools;35.0.0" "ndk;28.2.13676358"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
scripts/build-android.sh
(cd dist && sha256sum -c Anime-Sama-Android.apk.sha256)
```

Run the Android integration tests with:

```sh
cargo test --locked --manifest-path android/native/Cargo.toml
```

### iOS

The **iOS 16+** app includes thumbnails and a floating navigation bar. On iOS 26 or later, use **Réglages → Liquid Glass** to change the bar’s background. The same themes as on Android are available under **Réglages → Apparence**.

The IPA requires an ARM64 device, a suitable certificate and a provisioning profile. See the [iOS build instructions](ios/README.md) before compiling or installing.

### Windows

Extract the ZIP into a dedicated folder, then launch `anime-sama.exe`.

- Windows 10 and 11 x64 use libmpv 0.42.0.
- The Windows 7 build is experimental and requires an up-to-date system with the Microsoft Universal C Runtime.
- Keep `libmpv-2.dll` next to the executable.
- Both builds require a graphics driver with OpenGL support.

The watch list is stored in `%LOCALAPPDATA%\anime-sama\watchlist`, or `%APPDATA%\anime-sama\watchlist` if the first location is unavailable.

To build the Windows archives from Linux:

```sh
rustup toolchain install nightly --component rust-src
RUSTUP_TOOLCHAIN=nightly scripts/build-windows.sh
(cd dist && sha256sum -c SHA256SUMS)
```

### Linux

The desktop build has been tested on Linux with Wayland. The x86-64 binary requires a graphical environment, OpenGL and libmpv. Building from source also requires stable Rust and the libmpv development files.

On Arch Linux, the `mpv` package usually provides the required dependencies:

```sh
cargo run --release --locked
```

## Desktop interface

The gear icon or **Ctrl+,** opens Settings. **Back** or **Escape** returns to the previous page.

- **Magazine**: featured selection, themed rows, and classics.
- **Mosaic**: navigation at the top and large title artwork.
- **Compact**: one row per title and icon-only navigation.
- **Themes**: Indigo, Midnight, and Sakura.
- **Languages**: French and English interface options.
- **Animations**: can be disabled without affecting core functionality.

Preferences are saved to `settings.json`, next to the library.

### My List on desktop

**My List** keeps followed titles, their viewing status, and viewing history. Starting the first episode automatically places a title in **Watching**.

Progress is saved every ten seconds, while paused, and during a normal shutdown. Data is stored in `library.sqlite3`, next to `settings.json`.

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

The optional page number starts at 1. An empty search browses the catalogue. For `info`, use the slug from a title result, for example `one-piece` for `/catalogue/one-piece/`.

To build only the terminal client and library:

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

On desktop, application data is saved outside the project folder:

- Windows: `%LOCALAPPDATA%\anime-sama`
- Linux: `$XDG_DATA_HOME/anime-sama`, usually `~/.local/share/anime-sama`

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

To test live stream resolution:

```sh
cargo test --locked --lib live_stream -- --ignored
```

## Font licenses

- [Bebas Neue](assets/bebas/OFL.txt): SIL Open Font License.
- [Lato Bold](assets/OFL.txt): SIL Open Font License.

Screenshots may show public artwork from the Anime-Sama catalogue.
