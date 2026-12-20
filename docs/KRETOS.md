# KRETOS Launcher

This is KREETOS's local build of [Elyhorizon](https://github.com/kkerneldev/Elyhorizon)
(base commit `faf034f`, itself a fork of [Horizon](https://github.com/horizon-rust/horizon)).
It is not affiliated with Mojang, Microsoft, the Horizon team or Ely.by. The
original MIT license and credits in [LICENSE](../LICENSE) and the README still apply.

GitHub: https://github.com/KREETOS/KRETOS-LAUNCHER

## Local changes

| Change | Files |
| --- | --- |
| Public sign-in IDs bundled, so both providers work in a source build | `launcher/src/account.rs`, `launcher/src/account/ely/oauth.rs` |
| First-run sign-in and the sign-in gate offer **Ely.by**, **Microsoft** or **Offline** (offline turns on offline play for existing files, no owner account needed) | `launcher/src/owner_page.rs`, `launcher/src/wizard.rs`, `launcher/src/account.rs`, `launcher/src/backend.rs`, `launcher/src/java_launch.rs` |
| Settings has a visible **Local offline play** toggle (offline names with existing files) | `launcher/src/dev_options.rs` |
| Legacy-style **Install and play** panel: account, version and loader picker with one button | `launcher/src/install_play.rs`, `launcher/src/main.rs` |
| Recent installed versions as chips; new Minecraft release notice on startup | `launcher/src/install_play.rs`, `launcher/src/backend.rs`, `launcher/src/main.rs` |
| Memory presets: Auto / 2 GB / 4 GB / 8 GB | `launcher/src/launch_page.rs` |
| Performance presets (Potato / Low / Balanced / High): graphics options + a heap that fits the computer, original `options.txt` kept | `launcher/src/performance.rs`, `launcher/src/launch_page.rs` |
| One-click performance mods for Fabric/Quilt (Sodium, Lithium, FerriteCore, Krypton, ImmediatelyFast, EntityCulling, MoreCulling, ModernFix): stable releases only, checksums checked, an update check that repairs missing or damaged jars, OptiFine and manual copies reported | `launcher/src/performance_mods.rs`, `launcher/src/launch_page.rs` |
| Java preflight in Install-and-play: needed major shown, one-click Mojang runtime install | `launcher/src/install_play.rs` |
| Unified **Get mods & packs** panel (Mods / Resource packs / Data packs), auto-filtered and one-click install | `launcher/src/mods_page.rs`, `launcher/src/main.rs` |
| **Data packs** tab on the full Mods page (Modrinth + world picker) | `launcher/src/mods_page.rs` |
| Registry index accepts a native mod published as `.hmod` (upstream registry bug) | `crates/horizon-mods/src/index.rs` |
| Java-only UI: Rust tab and Horizon instances hidden; Horizon **Versions** and **Patch notes** pages, version picker, update banners/buttons and launcher self-update UI removed; no Rust versions installed | `launcher/src/glass_home.rs`, `launcher/src/frame.rs`, `launcher/src/instances_page.rs`, `launcher/src/main.rs` |
| KRETOS branding: blue accent, blue night scene, K logo in the UI and the Windows icon, **Horizon official server removed**, all visible Horizon names replaced by KRETOS, launcher exe/data/install folders named KRETOS (`kretos-launcher.exe`, `%APPDATA%\KRETOS LAUNCHER`, `%APPDATA%\KRETOS`, `%LOCALAPPDATA%\Programs\KRETOS LAUNCHER`), old folders migrated on first start | `launcher/src/main.rs`, `launcher/src/scene.rs`, `launcher/src/multiplayer_page.rs`, `launcher/src/backend.rs`, `launcher/src/installer.rs`, `crates/horizon-theme/src/{night,glass}.rs`, `launcher/build.rs` |
| World backups before Play (last 5), Back up now / Open backups / Restore latest | `launcher/src/worlds.rs`, `launcher/src/main.rs`, `launcher/src/backend.rs` |
| Update badge on Java Home with one-click Update all | `launcher/src/main.rs`, `launcher/src/mods_page.rs` |
| First-run setup wizard (version → Ely.by/Microsoft/Offline account → instance), replayable from Settings | `launcher/src/wizard.rs`, `launcher/src/main.rs` |
| Crash assistant: plain reason + fix button from `latest.log` / crash report | `launcher/src/main.rs` |
| Discord Rich Presence: "In the launcher" while the launcher is open, "Playing Minecraft {version}" with elapsed time while a game runs; `KRETOS_DISCORD_APP_ID` sets the application, `KRETOS_NO_DISCORD=1` turns it off | `launcher/src/discord.rs`, `launcher/src/main.rs` |
| Launcher never self-updates (protects local patches) | `launcher/src/backend.rs` |
| Windows per-user setup shipped as `KRETOS-LAUNCHER-Setup.exe` (no administrator, Start menu shortcut, Uninstall entry) | `launcher/src/installer.rs`, `launcher/src/setup_page.rs`, `.github/workflows/launcher.yml` |
| `version list` / `version download <id>` CLI, with SHA-1 checks and authorization gate | `launcher/src/cli.rs`, `launcher/src/minecraft_versions.rs` |

## Paths (Windows)

- Launcher: `C:\Users\Admin\Desktop\KRETOS LAUNCHER\launcher\target\release\kretos-launcher.exe`
- Launcher data: `C:\Users\Admin\AppData\Roaming\KRETOS LAUNCHER` (old `horizon-launcher` moved here on first start)
- Minecraft files: `%APPDATA%\KRETOS LAUNCHER\minecraft\`
- Instances and saves: `%APPDATA%\KRETOS\` (old `horizon` moved here on first start)

## Download (Windows)

Players download **KRETOS LAUNCHER** from the Releases page:

<https://github.com/KREETOS/KRETOS-LAUNCHER/releases/latest/download/KRETOS-LAUNCHER-Setup.exe>

The setup installs for the current Windows account into
`%LOCALAPPDATA%\Programs\KRETOS LAUNCHER`, adds the Start menu shortcut and the
Uninstall entry, needs no administrator, and starts the installed launcher. The
portable `kretos-launcher.exe` also runs by itself.

## Rebuild

```powershell
cargo build --manifest-path launcher/Cargo.toml --release --locked --bin kretos-launcher
```

Toolchain: Rust 1.100, Python 3.14, Temurin JDK 25, Visual Studio C++ tools.

## Playing

- **Java Edition (any version):** `+` next to Instances → **Vanilla** (or **Modded**
  for Fabric/Quilt) → pick a version → **Play**. The launcher downloads the
  client, libraries, assets and Java runtime from Mojang, with SHA-1 checks.
- From the terminal: `kretos-launcher version list` and
  `kretos-launcher version download 1.20.4`. Downloads require a fresh
  Microsoft or Ely.by sign-in; offline names work with files already on disk.
- **Rust Edition (Horizon):** disabled in this fork. The Rust tab, built-in
  Horizon instances and Rust version installs are hidden, so only Java Edition
  is offered. The Rust source is kept so upstream changes still merge.

## Discord Rich Presence

While the launcher is open, the player's Discord profile shows **KRETOS LAUNCHER**
("In the launcher"); while a Minecraft game runs it shows the Minecraft version and
a timer that starts when the game starts. It clears when the game closes and the
launcher quits. The launcher speaks Discord's local IPC directly and retries when
Discord starts later.

1. Create an application named **KRETOS LAUNCHER** at
   <https://discord.com/developers/applications> and upload its icon.
2. Copy its Application ID into `DISCORD_APP_ID` in `launcher/src/discord.rs`, or set
   `KRETOS_DISCORD_APP_ID` when building.
3. Rebuild the launcher.

`KRETOS_NO_DISCORD=1` turns presence off for one run. The older `HORIZON_NO_DISCORD=1`
and `HORIZON_DISCORD_IPC_DIR` are still accepted.

## Git

```sh
origin     https://github.com/KREETOS/KRETOS-LAUNCHER.git   # your project
upstream   https://github.com/kkerneldev/Elyhorizon.git     # original fork
```
