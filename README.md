# Leonida Companion

A free Windows app that finds, tunes and fixes GTA VI PC runners. Press **Scan my PC** and it does the rest.

One `.exe`. No installer, no administrator rights, no internet connection.

![Start screen](docs/images/start.png)

## Download

1. Get `Leonida-Companion.exe` from the [latest release](https://github.com/ralphchr/leonida-companion/releases/latest).
2. Double-click it.
3. Press **Scan my PC**.

The file is not signed, so Windows may warn you. Choose **More info**, then **Run anyway**, or [build it yourself](#build-it-yourself).

Needs Windows 10 or 11 (64-bit). Windows 10 may also need [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/).

## What it does

| Tab | What you get |
| --- | --- |
| **Home** | Memory, storage and runner status at a glance |
| **Settings** | About 75 real VODKA settings, saved the moment you change them |
| **Optimize** | Settings picked for your hardware, with before and after |
| **Crash & lag** | What went wrong, in plain English, with a fix |
| **Storage** | Moves big folders off C: and clears old shaders |
| **Controls** | Driving camera, mouse speed and keys |
| **Playtime** | Real play time without loading screens |

![Home](docs/images/home.png)

![Settings](docs/images/settings.png)

![Optimize](docs/images/optimize.png)

![Crash and lag](docs/images/doctor.png)

## Quick help

- **It stutters:** open **Optimize**, choose **Smooth**, press **Apply**.
- **It crashed:** open **Crash & lag** and press the first button.
- **C: is full:** open **Storage** and press **Clean**.
- **The camera fights me:** press **Fix driving camera** on Home.
- **Undo something:** press **Backups**, then **Undo**.
- **New runner:** open the menu at the top and choose **Scan this PC again**.

A check mark in **Settings** means the game's own log says it loaded that value. **Advanced** shows real setting names, exact numbers and log lines.

## Safety

- Every change is backed up first. Each backup has a `rollback.ps1` that works without the app.
- Only the lines that change are edited, then read back to check them.
- Nothing is saved while the launcher is open, because it would undo the change.
- Saves and the GTA VI shader cache are protected.
- Nothing is sent anywhere.

## Supported runners

| Runner | Settings | Crash checks | Playtime |
| --- | --- | --- | --- |
| VODKA | Yes | Yes | From logs |
| larp, larp AMD, VODKA RDNA, Larp More Better, Darner, Clancy, OceanDrive, Tequila, Whiskey | Yes | Yes | From logs |
| VIctory, ReVIctory, CGBJ, XCL | Windows variables | Windows variables | While the app is open |
| AmericasLauncher | No | No | From its own record |
| Mandy, Leila, your own runner | No | If you pick the log folder | While the app is open |

Only VODKA was checked on a real install. AMD cards and the Adrenalin sync were only tested with sample files. Found a problem? [Open an issue](https://github.com/ralphchr/leonida-companion/issues).

## Build it yourself

You need [Node.js](https://nodejs.org) (LTS) and [Rust](https://rustup.rs).

```powershell
git clone https://github.com/ralphchr/leonida-companion
cd leonida-companion
powershell -ExecutionPolicy Bypass -File build.ps1
```

The app is then in `release\Leonida Companion.exe`.

For development, use `npm run tauri dev` and `cargo test -p leonida-core`. Set `LEONIDA_SANDBOX` to an empty folder to test without touching your real files.

```
core/        The logic, with tests
src-tauri/   Connects the window to core
src/         The interface (React, Tailwind)
```

To add a runner, add a line to `SPECS` in `core/src/runners.rs`.

## Legal

MIT licensed. An unofficial fan project, not affiliated with Rockstar Games, Take-Two Interactive or any runner's authors. It contains no game files, game artwork or runner code. All trademarks belong to their owners.
