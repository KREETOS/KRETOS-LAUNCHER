# Launcher commands

<!-- Generated from launcher/src/cli.rs by cli_tools::markdown(); a test fails when this file is out of date. Update it with: HORIZON_WRITE_DOCS=1 cargo test --manifest-path launcher/Cargo.toml the_launcher_reference -->

Every command of `kretos-launcher`, and the tool `kretos-launcher mcp` offers for it. A tool's arguments are the command's, in snake_case. A tool runs the command with `--json` and returns what it printed. The tools that change the player's things for good need `confirm: true`. The tools that send something or reach other people say "only when the player asks". The game's own tools, `game_*`, are in [horizon-ctl-commands.md](horizon-ctl-commands.md). With No AI on, `mcp` and `agent-config` are hidden and refuse; every other command stays. See [agent-control.md](agent-control.md#no-ai).

## `kretos-launcher completions`

Write a shell completion script to stdout.

    kretos-launcher completions <SHELL>

- `SHELL` (bash, elvish, fish, powershell, zsh)

MCP: none: the player's switch.

## `kretos-launcher versions`

List KRETOS releases, or the installed versions.

    kretos-launcher versions

- `--installed`: Only the versions installed here (no network)

MCP: `versions`.

## `kretos-launcher version list`

Print the ids of the released Minecraft: Java Edition versions from Mojang's manifest.

    kretos-launcher version list

MCP: `version_list`.

## `kretos-launcher version download`

Download and verify a version's client jar, libraries and assets into the launcher's Minecraft folder. Needs a fresh Microsoft or Ely.by sign-in.

    kretos-launcher version download <ID>

- `ID`

MCP: `version_download`.

## `kretos-launcher install`

Download and install a release (a tag such as v2026.10.13, or "latest").

    kretos-launcher install <TAG>

- `TAG`

MCP: `install`.

## `kretos-launcher remove`

Remove an installed version.

    kretos-launcher remove <TAG>

- `TAG`

MCP: `remove`, needs `confirm: true`.

## `kretos-launcher import-build`

Install a game program you have, such as a horizon-client built on your fork's Actions, as its own version on an installed release or Nightly's game files, and select it. Nothing signed it: it runs with your rights, and updates never replace it.

    kretos-launcher import-build <PATH>

- `PATH`: The program (horizon-client, horizon-client.exe on Windows), or a zip holding it
- `--trust-unsigned`: You picked this build yourself and trust it with full access to this computer

MCP: none: the player's switch.

## `kretos-launcher prepare`

Prepare a version's resources from your own Minecraft install, or from Mojang.

    kretos-launcher prepare

- `--minecraft`: The game folder of the official launcher, Prism Launcher, MultiMC, the Modrinth App, ATLauncher or GDLauncher (default: the launcher's, then every launcher's default)
- `--download`: Download Minecraft from Mojang for the signed-in account that owns it, instead of using an install

MCP: `prepare`.

## `kretos-launcher play`

Start the client (needs a signed-in Microsoft account that owns Minecraft: Java Edition).

    kretos-launcher play

- `--instance`: The instance to play (its name or id; default: the selected one). A Java instance starts its Minecraft: Java Edition, downloaded with its Java the first time
- `--world`: Open or create this world (a folder under saves) at once
- `--creative`: Creative mode for a new world
- `--join`: Join a friend's world with its invite code
- `--server`: Join this server at once: an address, or a server of the list by name or position
- `--arg`: An extra argument for the game, passed through as-is (repeatable), for example --server-thread
- `--account`: Play this launch as this signed-in account (its name or UUID), without changing the one `account select` picked: several games can play as several accounts at once

MCP: `play`, then the `game_*` tools.

## `kretos-launcher server`

Run a dedicated server here; type commands into its console.

    kretos-launcher server

- `--dir`: The server's folder (default: the one the launcher uses)
- `--accept-eula`: Agree to the Minecraft EULA (https://aka.ms/MinecraftEULA)

MCP: `server`, `server_command`, `server_log`, `server_stop`.

## `kretos-launcher native-build`

Native mods (docs/native-mods.md): compile mixin bundles on the KRETOS revision they pin, else the one the instance plays, with the launcher's own Rust, as the version the instance then plays. Not sandboxed: the mods' code runs with your rights.

    kretos-launcher native-build [FOLDER]

- `FOLDER`: A mod folder (horizon-mixin.toml, or an unpacked .hnmod), or a folder of them (default: the native mods installed and turned on in the instance)
- `--server-output`: Export mode: build a standalone dedicated-server engine into this folder instead of an instance's build. Needs a mod FOLDER; no instance is read or changed, and no launcher config is written
- `--instance`: The instance whose installed native mods to build, and which then plays the build (default: the selected one)
- `--update`: Move to the newest installed release or Nightly instead of the KRETOS the instance plays (a full rebuild)
- `--trust-native-code`: You read the mods' source and trust it with full access to this computer
- `--allow-version-mismatch`: Build mods made for different KRETOS versions together anyway, on the newest of them
- `--profile` (performance, dev, release): The build profile: performance (the default: incremental, quick to rebuild), dev (quickest to rebuild a mod, slow game) or release (thin LTO: slowest to build, slightly faster game). Default: the native-profile setting

MCP: none: the player's switch.

## `kretos-launcher notes`

Show a release's patch notes (default: the newest).

    kretos-launcher notes [TAG]

- `TAG`

MCP: `notes`.

## `kretos-launcher links`

Show the Discord, sponsor and website links.

    kretos-launcher links

MCP: `links`.

## `kretos-launcher account ely-configure`

Configure a public Ely.by Desktop client ID override. Read JSON containing client_id and optional redirect_uri from stdin. Client secrets are refused.

    kretos-launcher account ely-configure

MCP: none: the player's switch.

## `kretos-launcher account ely-status`

Show public Ely.by configuration of this installed build; never print credentials.

    kretos-launcher account ely-status

MCP: none: the player's switch.

## `kretos-launcher account ely-sign-in`

Sign in to Ely.by in your browser; passwords and two-factor codes stay on Ely.by.

    kretos-launcher account ely-sign-in

MCP: `account_ely_sign_in`.

## `kretos-launcher account list`

The signed-in accounts and which one plays.

    kretos-launcher account list

MCP: `account_list`.

## `kretos-launcher account sign-in`

Sign in with a Microsoft account in your browser (device code). Play needs one that owns Minecraft: Java Edition.

    kretos-launcher account sign-in

- `--for`: Sign this account (name or UUID) in again: another Microsoft account is refused and who plays stays the same

MCP: `account_sign_in`.

## `kretos-launcher account refresh`

Renew an account's session now, even when its access token is still fresh.

    kretos-launcher account refresh <WHO>

- `WHO`

MCP: `account_refresh`.

## `kretos-launcher account session`

Renew an account's session for a game already running: prints the read-once session file it hands over (`--json`: {"session_file"} or {"authentication"} when it can't).

    kretos-launcher account session <WHO>

- `WHO`

MCP: none: the game's own session handoff.

## `kretos-launcher account sign-out`

Sign out: the account's tokens leave the keychain (and the secrets file, where it kept them).

    kretos-launcher account sign-out <WHO>

- `WHO`: Its name or UUID

MCP: `account_sign_out`, needs `confirm: true`.

## `kretos-launcher account select`

Play as this account, or as one of your offline names.

    kretos-launcher account select <WHO>

- `WHO`

MCP: `account_select`.

## `kretos-launcher account offline`

Play offline (LAN, offline-mode servers) beside a signed-in account that owns the game: as NAME (kept to switch back to; 3 to 16 letters, digits or _), or as the name the game made up.

    kretos-launcher account offline [NAME]

- `NAME`

MCP: `account_offline`.

## `kretos-launcher account forget-offline`

Forget one of your offline names; its skin and cape go with it.

    kretos-launcher account forget-offline <NAME>

- `NAME`

MCP: `account_forget_offline`.

## `kretos-launcher account skin`

Show or set an offline name's skin and cape: a 64x64 (or 64x32) skin PNG, a 64x32 cape PNG, the model. Kept by the launcher and given to the game when that name plays.

    kretos-launcher account skin <NAME> [FILE]

- `NAME`
- `FILE`: The skin's PNG
- `--model`: classic or slim arms
- `--cape`: The cape's PNG
- `--no-skin`: Back to the default skin
- `--no-cape`: Take the cape off

MCP: `account_skin`.

## `kretos-launcher settings`

Show the launcher's settings, or set one (the Settings page): selected-version TAG, minecraft-dir PATH, server-dir PATH ("default" resets a folder), install-new-versions on|off, prune-old-versions on|off (delete old versions after an install, keeping the selected one, the ones instances use and the newest few), keep-versions N (how many of the newest to keep; "default" is 2), opening-animation on|off, proxy http://host:port ("default" removes it), while-playing stay|minimize|hide (what the window does while the game runs), language system|en|fr|ru|de|zh|es|uk|pl (the window's language; system follows the computer's), accent blue|violet|teal|green|amber|red|pink, background PATH (a picture behind Home; "default" shows KRETOS's landscape), native-profile performance|dev|release (the profile native mods build with: performance is incremental, dev rebuilds a mod quickest for a slow game, release is slowest to build and slightly faster to play).

    kretos-launcher settings [KEY] [VALUE]

- `KEY` (selected-version, minecraft-dir, server-dir, install-new-versions, prune-old-versions, keep-versions, opening-animation, proxy, while-playing, language, accent, background, native-profile)
- `VALUE`: The new value (with KEY)

MCP: `settings`.

## `kretos-launcher game-args`

Show or set the extra arguments the game starts with (for example --server-thread); quotes group a word with spaces in it.

    kretos-launcher game-args [ARGS]

- `ARGS`: Omit to show the current arguments

MCP: `game_args`.

## `kretos-launcher share-log`

Upload an instance's latest.log to mclo.gs (a paste service for Minecraft logs) and print its link, for a bug report: only when the player asks. The home folder, the user name and the account names are taken out first; the link expires after 90 days unread.

    kretos-launcher share-log

- `--instance`: The instance (default: the selected one)

MCP: `share_log`, only when the player asks.

## `kretos-launcher unshare-log`

Delete a log shared with share-log: the "<id>:<token>" it printed.

    kretos-launcher unshare-log <SHARED>

- `SHARED`

MCP: `unshare_log`, needs `confirm: true`.

## `kretos-launcher logs`

Print the end of the game's log (logs/latest.log in the game folder), or its newest crash report.

    kretos-launcher logs

- `--lines`: How many lines of latest.log
- `--crash`: The newest crash report instead

MCP: `logs`.

## `kretos-launcher update`

Look for a newer KRETOS release and launcher, and install them.

    kretos-launcher update

- `--check`: Only report what is available

MCP: `update`.

## `kretos-launcher desktop-entry`

Linux: put KRETOS in the applications menu (an entry and the icon, under $XDG_DATA_HOME), or take it out with --remove.

    kretos-launcher desktop-entry

- `--remove`: Remove the entry and the icon, and stop adding them back

MCP: `desktop_entry`.

## `kretos-launcher data status`

What is allowed, the install ID and how many items wait (the default).

    kretos-launcher data status

MCP: `data_status`.

## `kretos-launcher data allow`

Turn kinds on: performance, crashes, bugs, benchmarks, or all.

    kretos-launcher data allow <KINDS>...

- `KINDS`

MCP: `data_allow`, only when the player asks.

## `kretos-launcher data deny`

Turn kinds off: performance, crashes, bugs, benchmarks, or all.

    kretos-launcher data deny <KINDS>...

- `KINDS`

MCP: `data_deny`.

## `kretos-launcher data show`

Print exactly what would be sent.

    kretos-launcher data show

MCP: `data_show`.

## `kretos-launcher data delete`

Delete everything sent from here, and what waits, and take a new install ID.

    kretos-launcher data delete

MCP: `data_delete`, needs `confirm: true`.

## `kretos-launcher data send`

Send what is waiting now.

    kretos-launcher data send

MCP: `data_send`, only when the player asks.

## `kretos-launcher data bug`

Send a bug report you write; it is printed first, as it would leave.

    kretos-launcher data bug <TEXT>

- `TEXT`
- `--log`: Add the end of the game's log (scrubbed, without chat)
- `--yes`: Send without asking

MCP: `data_bug`, only when the player asks.

## `kretos-launcher data benchmark`

Upload a benchmark report (docs/benchmark-report.md); it is printed first.

    kretos-launcher data benchmark <FILE>

- `FILE`
- `--yes`

MCP: `data_benchmark`, only when the player asks.

## `kretos-launcher instance list`

The instances, each with its game folder (* = the one Play starts).

    kretos-launcher instance list

MCP: `instance_list`.

## `kretos-launcher instance create`

Make an instance: empty but for your options and name, or a copy of another one's worlds, options and packs.

    kretos-launcher instance create <NAME>

- `NAME`
- `--copy`: The instance to copy (its name or id)
- `--minecraft`: Make a Minecraft: Java Edition instance of this version (1.21.4, latest or latest-snapshot) instead of a KRETOS one
- `--loader`: With this mod loader: fabric or quilt
- `--loader-version`: The loader's version (default: its newest stable one)

MCP: `instance_create`.

## `kretos-launcher instance versions`

The versions of Minecraft: Java Edition a Java instance can play, the newest first.

    kretos-launcher instance versions

- `--snapshots`: Snapshots too
- `--old`: Old betas and alphas too

MCP: `instance_versions`.

## `kretos-launcher instance java`

A Java instance's Java: its own Java home or the automatic pick, memory and JVM arguments.

    kretos-launcher instance java <INSTANCE>

- `INSTANCE`
- `--home`: A Java home to run it on
- `--auto`: Go back to the Java the version needs, picked or downloaded by the launcher
- `--memory`: The most memory the game may use, in MiB
- `--args`: Extra JVM arguments (one string; "" clears them)
- `--window`: The game window's size, as 1280x720; "default" goes back to the game's own

MCP: `instance_java`.

## `kretos-launcher instance loader`

A Java instance's mod loader: fabric or quilt, or none. --list shows its versions.

    kretos-launcher instance loader <INSTANCE> <LOADER>

- `INSTANCE`
- `LOADER`
- `--list`: List the loader's versions for the instance's Minecraft instead

MCP: `instance_loader`.

## `kretos-launcher instance rename`

Rename an instance (its folder stays).

    kretos-launcher instance rename <INSTANCE> <NAME>

- `INSTANCE`
- `NAME`

MCP: `instance_rename`.

## `kretos-launcher instance delete`

Delete an instance: its folder (worlds, options, packs) goes to the Trash, where you can get it back. KRETOS's own instance stays.

    kretos-launcher instance delete <INSTANCE>

- `INSTANCE`

MCP: `instance_delete`.

## `kretos-launcher instance icon`

Set an instance's icon: a block or item name from your prepared files (grass_block), a colour (#3fa7d6), or none.

    kretos-launcher instance icon <INSTANCE> <ICON>

- `INSTANCE`
- `ICON`

MCP: `instance_icon`.

## `kretos-launcher instance group`

Put an instance in a sidebar group, or take it out with no group.

    kretos-launcher instance group <INSTANCE> [GROUP]

- `INSTANCE`
- `GROUP`

MCP: `instance_group`.

## `kretos-launcher instance select`

Make Play start this instance.

    kretos-launcher instance select <INSTANCE>

- `INSTANCE`

MCP: `instance_select`.

## `kretos-launcher instance version`

Keep an instance on one installed KRETOS version, or "latest" to follow updates again.

    kretos-launcher instance version <INSTANCE> <VERSION>

- `INSTANCE`

MCP: `instance_version`.

## `kretos-launcher instance export`

Export an instance (or a port) to share: its settings, packs, KRETOS mods and the worlds named, as a .mrpack (resource packs from Modrinth listed by download) or a zip. Never logs, screenshots or account data; worlds go without their per-player files.

    kretos-launcher instance export [INSTANCE]

- `INSTANCE`: The instance (default: the selected one)
- `--format` (mrpack, zip)
- `--world`: A world to put in it (its name or folder); repeat for more
- `--out`: Where to write it (default: "<name>.mrpack" in the current folder)

MCP: `instance_export`.

## `kretos-launcher instance launch`

Show or set what runs around an instance's game: a shell command before it (the game starts only if it succeeds), a wrapper it runs through (`nice -n 5`), environment variables ("NAME=value NAME2=value") and a shell command after it exits. An empty value clears one. The game and the commands also get INST_NAME, INST_ID, INST_DIR, INST_MC_DIR and, for a Java instance, INST_JAVA. On Linux, also GameMode, MangoHud and the dedicated graphics card, when the computer has them.

    kretos-launcher instance launch <INSTANCE>

- `INSTANCE`
- `--pre-launch`
- `--wrapper`
- `--post-exit`
- `--env`
- `--gamemode`: Linux: run it through GameMode (gamemoderun), on or off
- `--mangohud`: Linux: MangoHud's overlay, on or off
- `--dedicated-gpu`: Linux: the dedicated graphics card (DRI_PRIME, or NVIDIA's offload), on or off

MCP: `instance_launch`, needs `confirm: true`.

## `kretos-launcher instance shortcut`

Put a shortcut on the desktop that plays an instance (`play --instance`): a .desktop file (also in the applications menu) on Linux, an app on macOS, a .lnk on Windows.

    kretos-launcher instance shortcut [INSTANCE]

- `INSTANCE`: The instance (default: the selected one)
- `--remove`: Move the instance's shortcuts to the trash instead

MCP: `instance_shortcut`.

## `kretos-launcher instance import`

Import what a file is, as dropping it on the window does: a shared instance (a .mrpack without mod loaders, such as `instance export` writes, or a game folder zip) becomes a new instance; a Java modpack goes to the Modpacks import; a resource or shader pack into the instance (default: the selected one).

    kretos-launcher instance import <FILE>

- `FILE`
- `--instance`: The instance a pack goes into

MCP: `instance_import`.

## `kretos-launcher instance others`

List the instances other launchers keep (Prism Launcher, MultiMC, the official launcher, the CurseForge app, the Modrinth App), read without changing anything there.

    kretos-launcher instance others

- `--folder`: Look in this folder instead: a launcher's folder, its instances/ or one instance

MCP: `instance_others`.

## `kretos-launcher instance copy-from`

Copy another launcher's instance into a new Java instance: its Minecraft version and its game folder (worlds, mods, packs, options); the other launcher's copy stays as it is.

    kretos-launcher instance copy-from <NAME>

- `NAME`: Its name, as `instance others` lists it
- `--folder`: Look in this folder instead: a launcher's folder, its instances/ or one instance
- `--as`: The new instance's name (default: the same)
- `--minecraft`: The Minecraft version it plays, when its launcher doesn't say (the CurseForge app, the Modrinth App)

MCP: `instance_copy_from`.

## `kretos-launcher worlds list`

The worlds: name, mode, version, last played and size (the default).

    kretos-launcher worlds list

- `--instance`: The instance (default: the selected one)

MCP: `worlds_list`.

## `kretos-launcher worlds backup`

Zip a world into the instance's backups/ folder, as the game's Make Backup does.

    kretos-launcher worlds backup <WORLD>

- `WORLD`: Its folder or name
- `--instance`

MCP: `worlds_backup`.

## `kretos-launcher worlds copy`

Copy a world beside it, as "<name> (1)".

    kretos-launcher worlds copy <WORLD>

- `WORLD`
- `--instance`

MCP: `worlds_copy`.

## `kretos-launcher worlds delete`

Move a world to the system's trash.

    kretos-launcher worlds delete <WORLD>

- `WORLD`
- `--instance`

MCP: `worlds_delete`, needs `confirm: true`.

## `kretos-launcher worlds datapack-list`

A world's data packs, and which are on.

    kretos-launcher worlds datapack-list <WORLD>

- `WORLD`
- `--instance`

MCP: `worlds_datapack_list`.

## `kretos-launcher worlds datapack-add`

Copy a data pack zip into a world (the game turns it on when the world opens).

    kretos-launcher worlds datapack-add <WORLD> <FILE>

- `WORLD`
- `FILE`
- `--instance`

MCP: `worlds_datapack_add`.

## `kretos-launcher worlds datapack-remove`

Move a world's data pack to the system's trash.

    kretos-launcher worlds datapack-remove <WORLD> <PACK>

- `WORLD`
- `PACK`: Its file name, with or without .zip
- `--instance`

MCP: `worlds_datapack_remove`, needs `confirm: true`.

## `kretos-launcher packs list`

The resource and shader packs, and which are on (the default).

    kretos-launcher packs list

- `--kind` (resource, shader): Only this kind
- `--instance`: The instance (default: the selected one)

MCP: `packs_list`.

## `kretos-launcher packs add`

Copy a pack file in: a resource pack .zip, a shader pack .zip or a .hshader.

    kretos-launcher packs add <FILE>

- `FILE`
- `--instance`

MCP: `packs_add`.

## `kretos-launcher packs on`

Turn a pack on (a resource pack goes on top; a shader pack replaces the one that was on).

    kretos-launcher packs on <PACK>

- `PACK`: Its file name or title
- `--kind` (resource, shader)
- `--instance`

MCP: `packs_on`.

## `kretos-launcher packs off`

Turn a pack off.

    kretos-launcher packs off <PACK>

- `PACK`
- `--kind` (resource, shader)
- `--instance`

MCP: `packs_off`.

## `kretos-launcher packs remove`

Turn a pack off and move it to the system's trash.

    kretos-launcher packs remove <PACK>

- `PACK`
- `--kind` (resource, shader)
- `--instance`

MCP: `packs_remove`, needs `confirm: true`.

## `kretos-launcher java list`

The Java runtimes KRETOS downloaded from Mojang and the ones installed on this computer.

    kretos-launcher java list

MCP: `java_list`.

## `kretos-launcher java install`

Download Mojang's Java runtime: a major (8, 16, 17, 21, 25) or a component name from a version's JSON (java-runtime-delta).

    kretos-launcher java install <JAVA>

- `JAVA`

MCP: `java_install`.

## `kretos-launcher screenshots list`

The screenshots, the newest first, with their files (the default).

    kretos-launcher screenshots list

- `--instance`: The instance (default: the selected one)

MCP: `screenshots_list`.

## `kretos-launcher screenshots delete`

Move a screenshot to the system's trash.

    kretos-launcher screenshots delete <SCREENSHOT>

- `SCREENSHOT`: Its file name, with or without .png
- `--instance`

MCP: `screenshots_delete`, needs `confirm: true`.

## `kretos-launcher multiplayer list`

The servers of the game's Multiplayer screen (the default).

    kretos-launcher multiplayer list

- `--instance`: The instance (default: the selected one)

MCP: `multiplayer_list`.

## `kretos-launcher multiplayer add`

Add a server to the list.

    kretos-launcher multiplayer add <ADDRESS>

- `ADDRESS`: Its address, as in the game's Add Server (host or host:port)
- `--name`: Its name in the list (default: Minecraft Server)
- `--instance`

MCP: `multiplayer_add`.

## `kretos-launcher multiplayer remove`

Remove a server from the list: its position from 1, name or address.

    kretos-launcher multiplayer remove <SERVER>

- `SERVER`
- `--instance`

MCP: `multiplayer_remove`, needs `confirm: true`.

## `kretos-launcher modpack list`

The imported packs and their coverage (the default).

    kretos-launcher modpack list

MCP: `modpack_list`.

## `kretos-launcher modpack import`

Import a .mrpack, a CurseForge zip or an instance folder, and write its coverage report.

    kretos-launcher modpack import <PATH>

- `PATH`

MCP: `modpack_import`.

## `kretos-launcher modpack port`

Get the jars of what this computer can port and carry them over.

    kretos-launcher modpack port <PACK>

- `PACK`: The pack's folder name, as list shows it
- `--from`: A folder with your own jars (an installed instance, a downloads folder)

MCP: `modpack_port`.

## `kretos-launcher modpack play`

Play a ported pack as its own profile.

    kretos-launcher modpack play <PACK>

- `PACK`

MCP: `modpack_play`.

## `kretos-launcher modpack remove`

Remove an imported pack: its jars, ports and the profile's saves.

    kretos-launcher modpack remove <PACK>

- `PACK`

MCP: `modpack_remove`, needs `confirm: true`.

## `kretos-launcher mods list`

What the browser installed in an instance (the default).

    kretos-launcher mods list

- `--instance`: The instance (default: the selected one)

MCP: `mods_list`.

## `kretos-launcher mods search`

Search for packs KRETOS loads, or for what a Java instance runs (made for its Minecraft version and loader).

    kretos-launcher mods search [TEXT]...

- `TEXT`
- `--kind` (mod, resource, modpack, shader, datapack)
- `--everything`: Also what was made for other versions or runs only partly, each marked
- `--source` (modrinth, curseforge, kretos)
- `--instance`: The instance (default: the selected one)

MCP: `mods_search`.

## `kretos-launcher mods check`

Say how well a Java mod runs in KRETOS: its jar is downloaded (checksum checked), carried over and read; the answer is kept.

    kretos-launcher mods check <PROJECT>

- `PROJECT`
- `--everything`: Allow a version made for another Minecraft version (1.21 and later)
- `--source` (modrinth, curseforge, kretos)

MCP: `mods_check`.

## `kretos-launcher mods install`

Install a pack and what it needs into an instance, by its id or slug (checksums checked); a Java mod is ported into horizon-mods and turned on (a Java instance gets the jar made for its version and loader in mods/); a modpack is imported as an instance of its own; a data pack goes into the world `--world` names.

    kretos-launcher mods install <PROJECT>

- `PROJECT`
- `--world`: Install the project's data pack into this world of the instance (its name or folder)
- `--instance`: The instance (default: the selected one)
- `--everything`: Allow a version made for another Minecraft version
- `--source` (modrinth, curseforge, kretos)

MCP: `mods_install`.

## `kretos-launcher mods update`

Update what the browser installed (or one pack).

    kretos-launcher mods update [PROJECT]

- `PROJECT`
- `--check`: Only say what is newer
- `--instance`: The instance (default: the selected one)

MCP: `mods_update`.

## `kretos-launcher mods add-github`

Install a native mod from a GitHub link (docs/native-mods.md, "Install from GitHub"): https://github.com/OWNER/REPO (its latest release, else its default branch), .../releases/tag/TAG, .../tree/REF or .../commit/SHA. Resolved to an exact release file or commit, checked like a registry mod. NOT reviewed by the KRETOS registry.

    kretos-launcher mods add-github <URL>

- `URL`
- `--mod`: The mod to install when the link holds several
- `--all`: Install every mod the link holds
- `--instance`: The instance (default: the selected one)
- `--trust-native-code`: You read the mod's source (the link printed) and trust it with full access to this computer

MCP: none: the player's switch.

## `kretos-launcher mods update-github`

Look for newer versions of the native mods installed from GitHub (the latest release, or the default branch's head for a mod installed from a commit), and install them.

    kretos-launcher mods update-github [ID]

- `ID`: One mod (default: all of them)
- `--check`: Only say what is newer
- `--instance`: The instance (default: the selected one)
- `--trust-native-code`: You read the new source and trust it with full access to this computer

MCP: none: the player's switch.

## `kretos-launcher mods remove`

Remove a pack the browser installed.

    kretos-launcher mods remove <PROJECT>

- `PROJECT`
- `--instance`: The instance (default: the selected one)

MCP: `mods_remove`, needs `confirm: true`.

## `kretos-launcher mods enable`

Turn on a mod the browser installed (horizon-mods.txt, as the game's Options > Mods does; in a Java instance, its file loses `.disabled`).

    kretos-launcher mods enable <PROJECT>

- `PROJECT`
- `--instance`: The instance (default: the selected one)

MCP: `mods_enable`.

## `kretos-launcher mods disable`

Turn off a mod the browser installed; it stays installed (in a Java instance, as `<file>.disabled`).

    kretos-launcher mods disable <PROJECT>

- `PROJECT`
- `--instance`: The instance (default: the selected one)

MCP: `mods_disable`.

## `kretos-launcher rust status`

Whether it is installed, its version and whether this computer can link with it.

    kretos-launcher rust status

MCP: `rust_status`.

## `kretos-launcher rust install`

Download the pinned toolchain from static.rust-lang.org (once), checked by SHA-256.

    kretos-launcher rust install

MCP: `rust_install`.

## `kretos-launcher rust remove`

Delete the toolchain and the native builds' Cargo home.

    kretos-launcher rust remove

MCP: `rust_remove`.

## `kretos-launcher servers list`

The servers, their folder and whether they run.

    kretos-launcher servers list

MCP: `servers_list`.

## `kretos-launcher servers create`

Create a server; with no options it is a new world, survival, normal, 10 players, friends only.

    kretos-launcher servers create

- `--name`
- `--seed`: The new world's seed (default: random)
- `--copy-world`: Start from a copy of this world folder (one of your saves)
- `--mode` (survival, creative, adventure, spectator)
- `--difficulty` (peaceful, easy, normal, hard)
- `--max-players`
- `--open`: Let anyone in (no whitelist)
- `--offline`: Do not check players' Minecraft accounts (offline mode: anyone can use any name)
- `--player`: Who may join (repeatable); the first becomes an operator
- `--accept-eula`: Agree to the Minecraft EULA (https://aka.ms/MinecraftEULA)

MCP: `servers_create`, only when the player asks.

## `kretos-launcher servers set-up`

Copy an installed, prepared version's programs and game files for the servers (again).

    kretos-launcher servers set-up

MCP: `servers_set_up`.

## `kretos-launcher servers run`

Run a horizon-server command on a server, for example: servers run "My server" -- status.

    kretos-launcher servers run <SERVER> -- <ARGS>...

- `SERVER`: The server's name or folder
- `ARGS`

MCP: `servers_run`.

## `kretos-launcher servers forget`

Take a server off the list (its folder stays).

    kretos-launcher servers forget <SERVER>

- `SERVER`

MCP: `servers_forget`, needs `confirm: true`.

## `kretos-launcher mcp`

Serve the Model Context Protocol on stdin and stdout, for AI agents (refused while No AI is on).

    kretos-launcher mcp

MCP: none: this command is the MCP server.

## `kretos-launcher agent-config`

How to connect an AI agent (Claude Code, Codex, Cursor, any MCP client) to `mcp`: the config to paste and the command that adds it (refused while No AI is on).

    kretos-launcher agent-config

- `--client` (claude-code, codex, cursor, generic): Only this client
- `--test`: Start the MCP server as a client would and say whether it answered

MCP: none: it prints how to connect a client to `mcp`.

## `kretos-launcher no-ai`

Show or set No AI: on hides and turns off every AI feature (the companion, agent control, horizon-ctl and both MCP servers); off, the default, makes them available.

    kretos-launcher no-ai [STATE]

- `STATE` (on, off): Omit to show the current state

MCP: none: the player's switch.

## `kretos-launcher benchmark`

Measure the launcher: starts (the first is the cold one), page switching, idle CPU and memory, the release list fetch; writes a benchmark report to benchmarks/ in its data folder.

    kretos-launcher benchmark

- `--repeats`: How many times to start it

MCP: `benchmark`.
