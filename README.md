# Leonida Companion

A free Windows app that helps you set up, fix and track GTA VI PC runners. Press one button and it finds your game, runner, settings, shaders, saves and playtime by itself. Then change real game settings, or let it pick the ones that fit your PC. Every change can be undone.

One `.exe`, no installer, no administrator rights, no internet connection.

![Scanning the PC](docs/images/scan.png)

## Download

1. Open the [latest release](https://github.com/ralphchr/leonida-companion/releases/latest) and download `Leonida-Companion.exe`.
2. Put it anywhere and double-click it.
3. Press **Scan my PC** and wait. You do not have to look for any folder.

Windows may say "Windows protected your PC" because the file is not signed. Choose **More info**, then **Run anyway**, or [build it yourself](#build-it-yourself). You need Windows 10 or 11 (64-bit) with the WebView2 runtime. Windows 11 already has it. On Windows 10 you can get it from [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).

## What it does

| Tab | What you get |
| --- | --- |
| **Scan** | Looks through every drive for runners, the game, settings, shaders, saves, crash logs and playtime. It only reads your game files. Usually takes less than a minute, and only once. |
| **Home** | Graphics memory, system memory, storage and runner status at a glance, plus four one-click fixes. |
| **Settings** | About 75 real settings for VODKA, in plain English. Each one is saved to the real file the moment you change it. Marks show which ones the game itself reported loading. |
| **Optimize** | Settings picked for your exact graphics card and processor, with a before and after list. You choose what to apply. |
| **Crash & lag** | Reads the runner's logs and crash reports, says what went wrong in plain English, and offers a fix when there is one. Shows whether your processor or your graphics card holds your FPS back. |
| **Storage** | Moves big folders off your C: drive and clears old shader files from NVIDIA, AMD, DirectX and Steam. |
| **Controls** | Driving camera, mouse speed, button pictures and keys. Changes work while you play. |
| **Playtime** | Total time and real play time without loading screens, for every session. Can copy the total to AMD Adrenalin. |

![Settings screen](docs/images/settings.png)

![Home screen](docs/images/home.png)

![Optimize screen](docs/images/optimize.png)

![Crash and lag screen](docs/images/doctor.png)

## How to use it

**I want to change a setting.** Open **Settings**, pick a group or type a word, and change it. There is no save button. If the launcher is open, the app offers to close it first.

**Is the change real?** Yes, and you can check. The path of the file is at the bottom of the page. After you play, a check mark means the game wrote in its own log that it loaded that value. VODKA has a few options that nothing in the game reads, and those are left out.

**I installed a new runner.** Open the runner menu at the top and choose **Scan this PC again**.

**My game stutters or runs slowly.** Close the game and its launcher. Open **Optimize**, pick a goal and press **Apply**. Start with "Stable 30 (60 with 2x)" if you have 6 or 8 GB of graphics memory. Do not click the launcher's own Quality Presets afterwards, because they overwrite these settings.

**My game crashed.** Open **Crash & lag**. The top card is the most likely reason. Press its button if it has one, then play again.

**My C: drive is full.** Open **Storage**. Clearing old shader files is quick. Moving the runner's folders frees the most. The app copies the files, checks them, changes the setting, and only then deletes the old copy.

**The camera fights me while driving.** Press **Fix driving camera** on the Home screen.

**I want to keep one of my settings.** Use the lock buttons on the **Optimize** tab. A locked setting is never changed.

**I want to undo something.** Press **Backups** at the top right and choose **Undo**. Every backup folder in `%LOCALAPPDATA%\LeonidaCompanion\backups` also has a `rollback.ps1` that works without the app.

Turn on **Advanced** at the bottom left to see the real setting names, exact numbers, log lines and every key.

## Safety

- Settings are not saved while the runner is open, because it would write its old ones back. The app offers to close it and never force-closes it.
- Only the lines that change are edited. The file is read again afterwards to check it.
- A setting that your runner version does not know is never written.
- Backup copies of launcher settings are recognized and never edited by mistake.
- Every change is backed up first. Undoing is backed up too.
- Saves are copied and checked before their folder is moved.
- The runner's own GTA VI shader files are locked by default, because rebuilding them takes a long time.
- Nothing is sent anywhere. The app has no network code of its own.

Only one action asks for administrator rights: letting Windows manage the page file.

## Supported runners

| Runner | Settings | Crash and lag checks | Playtime |
| --- | --- | --- | --- |
| VODKA | Yes | Yes | From its logs |
| larp, larp AMD, VODKA RDNA, Larp More Better, Darner, Clancy, OceanDrive, Tequila, Whiskey | Yes, for the settings each one has | Yes | From their logs |
| VIctory, ReVIctory, CGBJ, XCL | Windows variables | Windows variables only | While this app is open |
| AmericasLauncher | No | No | From its own record |
| Mandy, Leila, your own runner | No | Logs, if you pick the folder | While this app is open |

Only VODKA was checked against a real install. The others follow their public file layout and share the same code, so please [open an issue](https://github.com/ralphchr/leonida-companion/issues) if yours is not found or something looks wrong. AMD graphics cards and the Adrenalin sync were only tested with sample files.

## Build it yourself

You need [Node.js](https://nodejs.org) (LTS) and [Rust](https://rustup.rs). Rust also asks for the Visual Studio C++ Build Tools, and its installer sets them up for you.

```powershell
git clone https://github.com/ralphchr/leonida-companion
cd leonida-companion
powershell -ExecutionPolicy Bypass -File build.ps1
```

The finished program is `release\Leonida Companion.exe`.

For development, `npm run tauri dev` starts the app with live reload and `cargo test -p leonida-core` runs the tests. Set `LEONIDA_SANDBOX` to an empty folder to run the app against that folder instead of your real files and Windows variables.

```
core/        All the logic, with tests. Does not know about the window.
src-tauri/   Passes calls between the window and core.
src/         The interface (React, Tailwind, Framer Motion).
```

To add a runner, add a line to `SPECS` in `core/src/runners.rs`. If it stores its settings in a new way, write a type for it that implements `RunnerAdapter`.

## Legal

MIT licensed. This is an unofficial fan project. It is not affiliated with or endorsed by Rockstar Games, Take-Two Interactive or any runner's authors. It contains no game files, no game artwork and no runner code, and it does not help you get any of them. All trademarks belong to their owners.
