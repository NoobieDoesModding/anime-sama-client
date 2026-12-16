# Anime-Sama Client

[Français](README.md) · **English** · [Project website](https://noobiedoesmodding.github.io/anime-sama-client/) · [Release notes](https://github.com/NoobieDoesModding/anime-sama-client/releases/tag/Release-1)

Anime-Sama Client is an independent app for browsing the [Anime-Sama](https://anime-sama.tv/) catalogue, watching episodes and accessing your favourites without an account. The desktop and mobile apps, command-line tool and Rust library share the same core.

[Download](#download-release-1) · [Explore features](#catalogue-and-playback) · [Build the client](#installation-and-builds-by-platform) · [Use the terminal](#use-the-terminal-client)

[![Desktop home screen with featured shows and recent episodes](assets/preview.png)](https://noobiedoesmodding.github.io/anime-sama-client/#apercus)

- **Desktop** — Choose the magazine, grid or compact list layout. See [My List on desktop](#my-list-on-desktop) for favourites and playback progress.
- **Mobile** — Browse the catalogue and access your favourites on Android and iOS. See the [Android screenshots](#mobile-interface-in-development).
- **Consoles** — Builds for Wii U, PS Vita, Nintendo 3DS and Xbox 360 are experimental. The [platform guides](#installation-and-builds-by-platform) explain how to build them and which devices have been tested.

## Download Release 1

| Platform | Download | Installation |
| --- | --- | --- |
| Windows 10 and 11 x64 | [ZIP archive](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-Windows-x64.zip) | Extract all files into the same folder and run `anime-sama.exe`. |
| Linux x86-64 | [Executable](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/anime-sama) | Install libmpv, then run `chmod +x anime-sama` and `./anime-sama`. |
| Android 6 and later | [Signed APK](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-Android.apk) | Open the file on your device and confirm installation. |
| iOS 16 and later, ARM64 | [Unsigned IPA](https://github.com/NoobieDoesModding/anime-sama-client/releases/download/Release-1/Anime-Sama-iOS16-arm64-unsigned.ipa) | Sign the prototype with your certificate and provisioning profile before installing it. |

**Upgrading from Beta-1** requires a manual installation of Release 1. To keep your favourites on mobile, use the same application ID and signing identity and install the update over the existing app.

Windows 7 SP1 x64 support remains experimental and is not included in this release.

## What’s new in Release 1

- **Updates** — At startup, the client checks [GitHub Releases](https://github.com/NoobieDoesModding/anime-sama-client/releases) for a compatible version at most once a day. You can disable automatic checks or run a manual check in Settings.
- **Interface** — The client has a new logo and icons. Android and iOS offer a gallery with seven theme previews and an automatic mode that follows the system appearance.
- **iOS performance** — The catalogue loads up to two images at a time and resizes them before display to reduce memory use.

Each update download requires your approval. The client verifies the file size and SHA-256 digest. Restart the desktop app after installation. Android prompts you to confirm installation. On iOS, export the IPA and sign it before installing it.

## Catalogue and playback

Search for a series by name or submit an empty search to browse the catalogue. Open a title, then choose a season, language and episode. You can save favourites in **My List** on each device.

### History and JSON backups (development builds)

Open **My List → History** to revisit episodes, most recent first. Each device keeps its own history. French dubbed and subtitled versions are separate. Temporary media links are never saved.

| Version | How to use history |
| --- | --- |
| Windows and Linux | Drop the JSON file onto the History tab or paste its path and click **Import**. Use a new filename to **Export**. |
| Android and iOS | Open **Ma liste → Historique** to import or export JSON. The app keeps up to 500 entries. |
| Wii U, PS Vita, Nintendo 3DS and Xbox 360 | Select **Historique** at the top of **Ma liste** to replay one of the last 128 episodes. See the console guides for initial backup locations. |

[Sample JSON with fictional data](examples/history.json) · The importer reads the `histo` category from Anime-Sama v1 backups and leaves favourites and statuses unchanged. On desktop and mobile, imported chapters open the scans page in a browser. Consoles and TVs only keep videos. Keep your JSON file private.

JSON identifies episodes without a playback position. The desktop app preserves existing SQLite playback positions and supports autoplay within the same season.

With the desktop executable you can also use these commands.

```sh
./anime-sama import-history backup.json
./anime-sama export-history history.json
```

### Automatic intro and outro skipping (experimental)

This feature is available in the Windows, Linux and Android source code. The Release 1 downloads do not include it. iOS support is still pending.

In test builds, **Skip intro** and **Skip outro** are enabled by default and can be changed independently in Settings. The player uses [AniSkip](https://api.aniskip.com/docs) timestamps to preserve scenes before the opening credits and after the ending credits. Playback continues normally if no matching timestamps are available. The player skips each segment only once per playback session, so you can rewind to watch it.

To look up timestamps, the client sends the series’ MyAnimeList ID, episode number and video duration to AniSkip. Disable both options to prevent these requests.

## Installation and builds by platform

Run the build commands from the repository root. The build scripts place generated files in `dist/`.

### Mobile interface in development

The Android and iOS 16+ development builds share a floating navigation bar with four tabs, **Découvrir** (Discover), **Catalogue**, **Épisodes** (Episodes) and **Ma liste** (My List). The home screen features a spotlight banner and horizontal rows. Tap the sliders icon at the top to open settings.

[Android light theme preview](assets/android-preview.png) · [Crépuscule theme](assets/android-dusk.png)

### Wii U — Aroma and Cemu (experimental)

[Anime-Sama Wii U](wiiu/README.md) loads the catalogue and streams episodes directly over the internet. No PC or local server is required on the console. The home screen follows the desktop and mobile layouts. The GamePad provides touch navigation, a keyboard and playback controls. All actions are also accessible using the D-pad and buttons without a GamePad.

Copy `Anime-Sama.wuhb` to `wiiu/apps/` on the SD card for Aroma. In Cemu, open `Anime-Sama.rpx` directly. Playback was tested with compatible HLS streams in Cemu 2.6. Testing on a physical Wii U is still pending.

[Wii U screenshot](assets/wiiu-tv.png) · [GamePad screen](assets/wiiu-gamepad.png) · [Setup, controls and build instructions in French](wiiu/README.md)

### PS Vita — VitaShell and Vita3K (experimental)

[Anime-Sama for PS Vita](vita/README.md) connects directly over Wi-Fi to browse the catalogue and stream episodes. Install `Anime-Sama.vpk` with VitaShell on a homebrew-enabled console. You can transfer it from a phone. Use the touchscreen to search and browse, the shoulder buttons to switch tabs and the rear touch pad to seek.

[Vita3K screenshot](assets/vita-preview.png) · [Installation, controls and build instructions in French](vita/README.md). Playback has been tested in Vita3K. Testing on a physical PS Vita is still pending.

### Nintendo 3DS — Homebrew Launcher and Azahar (experimental)

[Anime-Sama for 3DS](3ds/README.md) loads the catalogue and streams episodes directly over Wi-Fi without a PC. The upper screen shows series details and video. The touch screen has four tabs, a keyboard and playback controls. You can also use the buttons.

[Azahar screenshot](assets/3ds-preview.png) · [Setup and controls in French](3ds/README.md). Software playback can stutter. Testing was limited to Azahar. Physical consoles remain untested.

### Xbox 360 — Xenia Edge (experimental)

[Anime-Sama for Xbox 360](xbox360/README.md) loads the catalogue and streams episodes directly over HTTPS. Open `Anime-Sama.xex` in Xenia Edge or unpack the ZIP and open `Anime-Sama/default.xex`. Press **X** for search, **Y** for favourites and **START** for the offline audio and video test.

[Xenia Edge screenshot](assets/xbox360-preview.png) · [Controls and build instructions in French](xbox360/README.md). Playback was tested in the emulator. Physical consoles remain untested.

### Android

The APK supports ARMv7, ARM64, x86 and x86-64. The AndroidX Media3 player supports fullscreen playback, resume and retry. Choose **Source → Auto** to try another host after a playback error. **My List** is stored in a private SQLite database on the device.

Under **Réglages → Apparence**, tap a [theme preview](assets/android-themes.png) to apply Clair, Sombre, Sakura, Matcha, Crépuscule, Aurore or Noël. Select **Automatique** to follow the system appearance. The app remembers your choice.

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

The Windows 10 and 11 x64 client uses libmpv 0.42.0 and requires a graphics driver with OpenGL support. Extract the ZIP into a writable folder to allow in-app updates, then launch `anime-sama.exe`. Keep `libmpv-2.dll` next to the executable.

Building the Windows archive on Linux requires stable Rust, MinGW-w64 and LLVM.

```sh
rustup target add x86_64-pc-windows-gnu
scripts/build-windows.sh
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
