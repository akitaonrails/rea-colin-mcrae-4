# Changelog


## Unreleased

## [0.6.8] - 2026-12-30

### Changed

- Updated bundled Xidi (`dinput8.dll` and `Xidi.32.dll`) from `v5.0.0` to
  `v5.0.1`, restoring `[Import]` config support and fixing legacy DirectInput
  buffered controller input data ([#9](https://github.com/akitaonrails/rea-colin-mcrae-4/issues/9)).

## [0.6.7] - 2026-12-20

### Changed

- Updated `rea-launcher-sdk` to `v0.17.1`.

### Fixed

- Wheel layer (`rea_dinput.dll`): recognises Logitech's RS50 direct-drive
  wheel base (`046d:c276`) and keeps `lY`/`lRz` for accelerator and brake when
  rim dual-clutch paddles on `lRx`/`lRy` also rest at `+32767`
  (`rea-launcher-sdk` `v0.15.3`).
- Wheel layer (`rea_dinput.dll`): `SetCooperativeLevel` now returns `E_HANDLE`
  for null or invalid exclusive/foreground window handles, and zero-duration
  force-feedback effects are created on the physical wheel with `INFINITE`
  duration (`rea-launcher-sdk` `v0.17.1`).

## [0.6.6] - 2026-12-14

### Changed

- A `cmr4.exe` the launcher doesn't know (such as the German retail DVD patched to 1.01) now gets the widescreen fix when the fix's 12-byte instruction signature occurs exactly once in it, inside the program's code; `launcher.log` names the SHA-256 and the file offset. A missing or repeated signature, or one outside the code, still leaves the build unpatched with its own view, and the player is still asked to report the version. Known builds keep the SHA-256 table and offset; on them the signature path gives byte-identical output ([#5](https://github.com/akitaonrails/rea-colin-mcrae-4/issues/5)).

## [0.6.5] - 2026-12-14

### Changed

- Updated `rea-launcher-sdk` to `v0.15.0`.
- Updated bundled Wine/Proton DXVK (`x32/d3d11.dll` and `dxgi.dll`) from `v3.2` to `v3.2.1`, a bugfix release ([#7](https://github.com/akitaonrails/rea-colin-mcrae-4/issues/7)).
- The weekly upstream watch matches any innoextract version (`innoextract-*-windows.zip`) instead of 1.9 only, so a new innoextract release is reported as an update rather than as a missing file.

### Fixed

- Windows 10/11: the private copy of the game's executable now lists
  `rea_dinput.dll` the way Windows' loader expects (the address slots are
  filled on disk, and an IAT directory is declared when the game has none),
  the SDK fix for the same defect that crashed OutRun 2006 at start with the
  wheel on; Wine was never affected (rea-launcher-sdk v0.14.2).

## [0.6.4] - 2026-12-06

### Changed

- Updated `rea-launcher-sdk` to `v0.13.0`. Its wheel layer (`rea_dinput.dll`)
  now finds pedals that read all zeros until they move (a Fanatec CSL DD
  standing still) and takes a pedal's rest only once it has held still for
  2 seconds; without a calibration of your own it uses the shared
  `wheel.ini` the rea arcade hubs and RAD Mobile's wheel wizard write, also
  under Wine on Linux (through the Linux helper)
  ([akitaonrails/rea-launcher-sdk#5](https://github.com/akitaonrails/rea-launcher-sdk/issues/5)).

## [0.6.3] - 2026-12-04

### Changed

- Updated bundled Wine/Proton DXVK (`x32/d3d11.dll` and `dxgi.dll`) from `v3.1.1` to `v3.2` ([#4](https://github.com/akitaonrails/rea-colin-mcrae-4/issues/4)).

## [0.6.2] - 2026-12-01

### Added

- Recognized the Czech retail DVD `cmr4.exe` (`9da6d7dc…`, verified identical at widescreen camera site `0x077826`; [#3](https://github.com/akitaonrails/rea-colin-mcrae-4/issues/3)).

## [0.6.1] - 2026-11-21

### Changed

- Changed the settings window palette to cool Alpine Slate & Ice-Cyan so CMR04 is visually distinct from DiRT's charcoal & red-orange palette; replaced placeholder launcher icon with custom 256×256 CMR04 artwork for Windows and Linux shortcuts.

All notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.6.0] - 2026-11-13

### Added

- **Wheel support.** CMR04 reads wheels itself and gets modern ones
  wrong: a 900–1080° wheel turns its whole range into full lock, pedals
  on their own USB can't drive with the wheel, and the pedals share one
  axis. The launcher now shows the game one virtual wheel, "rea wheel",
  made from your wheel and, when separate, your pedals: steering after a
  steering lock (540° by default), deadzone and curve, throttle and brake
  on separate analogue axes, and the game's force feedback on your wheel
  at your strength. With **Auto** (the default) it's there when a wheel is
  plugged in as the game starts.
- A **Wheel** tab in the settings window: wheel support (Auto/On/Off),
  which wheel and pedals drive, a live check of what the game will get,
  steering lock, deadzone, curve, pedal inversion, pedal calibration,
  force-feedback strength and direction, and a force-feedback test. Every
  setting is also a `launcher.cfg` key and a flag
  (`wheel`, `wheel_device`, `wheel_pedals`, `wheel_lock`,
  `wheel_deadzone`, `wheel_curve`, `wheel_invert_throttle`,
  `wheel_invert_brake`, `wheel_ffb`, `wheel_ffb_invert`, `wheel_log`).
- A profile never set up drives with the wheel at once, as it does with
  the pad, and your own wheel and pad setups are kept when you switch
  between wheel and pad runs.
- **Not tested on real wheels yet**: it was checked in the game with a
  stand-in wheel. If something is off, start the launcher with
  `--wheel-log on` (or set `wheel_log = on` in `launcher.cfg`) and open an
  issue with `rea_wheel.log` (in the private copy) and `launcher.log`, and
  say which wheel and pedals you have.

### Changed

- With the wheel shown, the pad becomes the game's second controller.
- `launcher.log` names each controller setup step (`controller setup:`).
- Updated rea-launcher-sdk to v0.9.0 (the wheel layer, the Wheel tab and
  the wheel options).

### Fixed

- The installer tests no longer fail when the Windows tests are run twice
  in the same Wine prefix.

## [0.5.2] - 2026-11-10

### Changed

- The window shown while the game is unpacked from your installer has
  the settings window's photo of Colin McRae, with its credit.

- Updated rea-launcher-sdk to v0.7.0. An unpacked game folder whose
  files were deleted is unpacked again on the next start instead of
  failing the game check.

## [0.5.1] - 2026-11-09

### Fixed

- The game's settings no longer depend on Windows' registry
  virtualization. Without administrator rights the launcher's writes to
  the machine-wide key landed in a per-user copy (the VirtualStore) that
  Windows doesn't always show the game; then the game could miss its
  install path (no data) and your resolution (and the widescreen fix's
  4:3 mode) while `--check` said ready (the same problem as
  akitaonrails/rea-colin-mcrae#6). The settings now live in
  `HKCU\Software\Codemasters\Colin McRae Rally 04`, and the hook DLL
  in the private copy points the game there. No administrator rights
  needed, on Windows and under Wine alike.
- Your settings are carried over: on the first start of this version the
  game's language, graphics choices, adapter and (with the Original look)
  resolution are copied from where an older launcher left them.
- Play and `--check` stop with a clear list when the game would not see
  its settings (the hook DLL missing or not loadable into the game, or a
  value that doesn't read back), instead of starting a game that can't
  find its data. `--check` names the settings key.

### Changed

- Only what `cmr4.exe` reads is written: `INSTALL_PATH`, `Width`/`Height`,
  `LANGUAGE`, `ADAPTER_VID`/`ADAPTER_PID`. `AUDIO_PATH`, `CD_PATH`,
  `VIDEO_PATH`, `Adapter`, `BitDepth`, `ZDepth`, `SHADERS`, `FSAA`,
  `Gamma` and `MOVIE_QUALITY` are not in the game at all and are no
  longer written.
- Updated rea-launcher-sdk to v0.6.0 (the hook's registry redirect).

## [0.5.0] - 2026-11-09

### Added

- Play from the game's installer: point the launcher at the folder of
  Magipack's Colin McRae Rally 04 repack and the first **Play** unpacks
  the game once, with a progress window and a **Stop unpacking** button,
  into a folder beside the private copy (`CMR4-game`; about 2.9 GB free
  needed). The installer is never run, and its files are only read. Then
  the Game folder setting points at the unpacked game, so the installer
  files are no longer needed (with `--game`, the launcher only says where
  the game is). The repack's own dgVoodoo files are left out (the launcher
  brings its tested one), and its optional livery doesn't replace the
  default Peugeot 206 files. Verified: the unpacked game is identical to
  an installed copy.
- The settings window accepts that installer's folder ("Found the Magipack
  repack…"); any other installer is left alone, with its code and a
  **Report this installer…** button. `--check` says where the game will
  be unpacked and how much space it needs, and never unpacks.
- innoextract 1.9 (zlib) is bundled in the Windows zip and the AppImage
  (`components/innoextract.exe`, licences in `licenses/innoextract/`),
  checked at start and listed in `launcher.log`.

### Changed

- Updated rea-launcher-sdk to v0.5.0 (installer support).

## [0.4.5] - 2026-11-09

### Changed

- Updated Xidi, the gamepad bridge, from 4.3.1 to 5.0.0 (#1). Xidi 5
  needs its main file, `Xidi.32.dll`, next to the game as well, so the
  launcher now installs both and takes both out again when the gamepad is
  turned off. `Xidi.ini` no longer has an `[Import]` section, which Xidi 5
  would report as a configuration error. The pad layout the game sees is
  unchanged, so saved controller bindings keep working, and game copies
  made by earlier releases are upgraded in place (an earlier release's
  `Xidi.ini` is also taken out when the gamepad is off).

## [0.4.4] - 2026-11-07

### Changed

- Updated rea-launcher-sdk to v0.4.4: the AppImage's portable Wine is
  now 11.21, which fixes the startup crash on machines that cannot
  reserve ~64 GiB of address space (16 GB handhelds).

## [0.4.3] - 2026-11-06

### Fixed

- Windows: bundled the 32-bit Microsoft Visual C++ 2015–2022 runtime DLLs
  (`msvcp140.dll`, `msvcp140_atomic_wait.dll`, `concrt140.dll` and
  `vcruntime140.dll`) alongside Xidi, so the game starts out of the box on
  a clean Windows 10/11 install where the 32-bit Visual C++ Redistributable
  is not installed.
- If `cmr4.exe` exits with a fatal Windows status code (`0xC0000000` and
  above), the launcher now shows a clear error dialog with the status code
  and log path instead of closing silently.

## [0.4.2] - 2026-11-05

Fewer antivirus false positives on Windows: a player's antivirus flagged
another rea launcher, and this one had the same two habits.

### Changed

- `CMR4Launcher.exe` now says what it is: its name, version, publisher
  and icon show in Explorer's Properties, so antivirus programs are less
  likely to flag it.
- The close hook that lets Alt+F4 and closing the window end the game is
  now loaded by the game itself: the private copy's `cmr4.exe` lists
  `rea_close_hook.dll`, which now sits next to it. Before, the launcher
  reached into the running game to install it, which antivirus programs
  can mistake for a keylogger. Alt+F4 and window close work as before.
- Updated rea-launcher-sdk to v0.4.3.

## [0.4.1] - 2026-11-03

From a native Windows 10 test of the Windows launchers by an outside
tester (rea-launcher-sdk#1).

### Fixed

- A mistyped option or a bad value (`--bogus-flag`, `--look invalid`)
  started from a terminal opened a message box and the launcher waited
  for OK, so a script with a typo hung. It now prints the error and the
  usage and exits with code 2 (it exited 1, the code for "refused"). A
  message box is shown only when nobody can see a terminal, such as a
  shortcut.
- `--check` said "Ready to play" when the runtime folder (`--runtime`)
  was inside the game folder or the game folder itself. It now gives the
  same refusal as Play and exits 1.
- `launcher.log` now says when the launcher sets the high-performance GPU
  for the private copy's `cmr4.exe` on Windows.

### Changed

- The README lists every registry entry the launcher writes in "Where
  things live" and "Uninstall", including the Windows GPU choice under
  `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, and says what to
  do when Windows SmartScreen warns about the unsigned launcher.
- A weekly check now reports new Xidi and DXVK releases, so the bundled
  versions can be updated after testing.
- Updated rea-launcher-sdk to v0.4.2 (the shared rules for bad command
  lines and for actions such as `--check` while the launcher window is
  open, which already exits 5 here).

## [0.4.0] - 2026-11-03

### Fixed

- On a fresh Wine prefix (first start through Proton, the AppImage or
  `cmr4-play`) the settings window now opens on the first try. Before, it
  often showed nothing until the second start.
- If the launcher was ended while you played, starting it again no longer
  starts a second game over the one still running from its private copy.
  It says the game is already running instead.

### Changed

- A second launcher that is turned away (the game is running, or
  `--check` while the launcher is open) now exits with code 5 instead
  of 1, like the other rea launchers. `cmr4-play --play` while the game
  runs also exits 5 and says "already running". Starting the launcher
  again while its window is open still brings that window to the front.
- Under `cmr4-play`, the settings window run and `--check --linux` no
  longer show their own error dialog: the window or `cmr4-play` reports
  the problem. A problem in the game run still shows a dialog.
- Updated rea-launcher-sdk to v0.4.1. The launcher now uses the SDK's
  shared code for deciding who sees a message, for refusing a second
  start, for sizing gamescope from the look in `cmr4-play`, and for the
  golden snapshot tests. The looks, `--help` and `launcher.cfg` are
  unchanged.

## [0.3.1] - 2026-11-02

### Fixed

- The --help golden snapshot no longer contains the version, which made
  the v0.3.0 release build fail; v0.3.0 was tagged but never published,
  so this release carries everything listed under 0.3.0.

## [0.3.0] - 2026-11-02

### Removed

- **The Widescreen switch** (`widescreen`, `--widescreen`). It only ever
  worked together with an exact 16:9 resolution, so the resolution now
  decides: a 16:9 size gets the widescreen view, other shapes the game's
  own view (owner decision, 2026-11-02). An old `widescreen = …` line or
  `--widescreen` flag is accepted and ignored; saving from the window
  comments the line out. A player who had `widescreen = off` with a 16:9
  resolution now gets the widescreen view; pick a 4:3 or 16:10 size (or
  Original) to keep the game's own view.

### Added

- One launcher at a time. Starting a second `CMR4Launcher.exe` brings the
  open settings window to the front, or, while the game is running, says
  so and doesn't start a second copy.
- `--look original|widescreen|steam_deck` (and `look =` in
  `launcher.cfg`): sets a look's values for one run, like the window's
  look cards. Values set explicitly next to it win.
- Picture tab: 4:3 (1600×1200), 16:10 (1920×1200) and ultrawide
  (2560×1080) resolutions; a resolution or frame-rate cap saved from the
  file or the command line that isn't listed shows as a "(saved)" choice
  and is kept.

### Changed

- A `cmr4.exe` the launcher doesn't know (anything but 1.0.0.0, plain or
  with the community 16:9 fix) no longer gets the widescreen fix: the
  launcher only patches builds it has identified by SHA-256 (rea launcher
  standard: no patching by guesswork). The game still runs with its own
  view, and the message now says so and asks for the code so we can add
  that build.
- Updated rea-launcher-sdk to v0.3.3 (crates, vendored `sdk/` with the
  SDK's standards and playbooks in `sdk/docs/`, CI workflows). The Linux
  helper now reads `display_mode`, the resolution and the scaler in any
  case, and `--flag=value` works like `--flag value`. Screen
  readers now name the two folder fields by their headings ("Game
  folder", "Private copy folder").
- The option table now uses the SDK for what the launcher did by hand: the
  `off` spelling of `fps_limit`, the removed `widescreen` key, the
  switches in `--help`, Ctrl+Tab/Ctrl+PageDown tab switching, the chip
  rows' and Play's screen-reader text. `--help`, `launcher.cfg` and the
  window are unchanged.
- The close hook is now the SDK's `rea_close_hook.dll`
  (`rea-launcher-close-hook`, set to `class=PC_CMR4;strategy=terminate`)
  instead of our own `cmr4close.dll`. It behaves the same: Alt+F4 or
  closing the game's window ends the game, and the intro movies are left
  alone.
- README and `linux/README.md` follow the rea launcher layout: a
  problems table, screenshots, separate First run, Options (one table with
  every key, flag, window label and unset value), Where things live,
  Known limitations and Uninstall sections, and Steam Deck, Proton,
  Environment and Troubleshooting sections for Linux. Download links name
  no release; the screenshots are JPEG (`docs/images/launcher-play.jpg`,
  `launcher-picture.jpg`, `gameplay.jpg`).
- Issue forms follow the rea launcher layout: "Bug report" (it replaces
  "Test report" and keeps its "What worked?" checklist), "Unknown
  edition", and a link to the SDK for shared launcher code.
- CI: a weekly `sdk-update` workflow opens a pull request when a newer
  rea-launcher-sdk tag exists, listing what the update asks of the
  launcher. It never merges.
- Agent instructions: `CLAUDE.md` imports `AGENTS.md` and the SDK's
  vendored `sdk/docs/STANDARDS.md`; `AGENTS.md` keeps only CMR04's own
  rules and owner decisions and points to the standards and playbooks.
- Docs: README rewritten for this release (download links that don't
  name an old version, where saves live and how to uninstall, the
  generated `--help`, developer checks including `wine-test` and
  `cargo deny`, Built on rea-launcher-sdk, Contributing, Credits);
  THIRD_PARTY lists the SDK, appimagetool, the community widescreen fix,
  the README screenshots and video, and the verified photo source;
  `docs/RESEARCH.md` has the community-project table, the edition table
  and a survey of old-game trouble spots; `docs/CONTRIBUTIONS.md` holds
  the CMR04 drafts for PCGamingWiki; AGENTS.md points to the SDK's
  standards and playbooks. The game screenshot is a JPEG (408 KB).
- Packaging: `dgVoodoo2_80.zip` is no longer in Git; it is fetched from
  the repository's `thirdparty` release, pinned by SHA-256 (the owner
  uploads it once; see `packaging/mirror/README.md`). The package is
  unchanged.
- One option table (`config::OPTIONS`) declares every setting once: the
  `launcher.cfg` parser, the flags, `--help` (now listing `--settings` and
  `--linux` too) and the first-run template come from it, and a test
  checks the window has a control for each. The template's unset values
  are `#key =` lines now; files from earlier versions read as before.
- Settings window, in plain words: the "4K" look is now **Widescreen**
  (its note names the size it picks for your screen), every Picture row
  says what it does, the line under Resolution says what you'll see
  (widescreen view or the game's own view), the Gamepad switch replaces
  "Gamepad through Xidi", and the game-folder check says "Found cmr4.exe
  1.0.0.0" instead of "PE32 found; widescreen check: Patched". The photo
  caption sits on a solid band. The window's drawing moved into the
  library (`src/window.rs`), so it is tested headless.
- Settings window accessibility: Ctrl+Tab / Ctrl+Shift+Tab (and
  Ctrl+PageDown/PageUp) change tabs, so the keyboard reaches every tab;
  error messages say how to fix the problem; an unknown game version
  gets a "Report this version…" button that opens the issue form; the
  Controls tab no longer shows the pad mapping when Gamepad is off.
- `launcher.log` also records the look, each bundled DLL's SHA-256 and
  version, and starts afresh once it is past 1 MiB (the SDK's cap; it
  used to grow without end). `--help`, `--check` and errors print to the terminal the
  launcher was started from (or a redirected output); a dialog appears
  only when there is none.
- A launch is planned first (`src/plan.rs`: files, registry values, the
  game's environment, patch sets), then carried out; `launcher.log` now
  records the components installed and taken out and the game's
  `WINEDLLOVERRIDES`. A disabled Play button tells screen readers why.
- Golden snapshots (`tests/snapshots/`, `src/snapshots.rs`): `--help`, the
  first-run `launcher.cfg`, and the full launch plan for each look and
  three option combinations (native Windows, Wine on a second monitor
  without the gamepad, gamescope with an unknown build), so an SDK update
  can't change what the launcher writes unnoticed.
- Tests: every option end to end (window control and flag → the same
  `launcher.cfg` key → dgVoodoo.conf, Xidi, the registry, the environment
  or the patch), headless GUI tests of every tab (`egui_kittest`, on the
  host and under Wine), keyboard and pad navigation, an upgrade test with
  a v0.2.0 settings file, and game/runtime paths with apostrophes and
  accents.
- `fps_limit = 0` means no cap, like `off` (it already did; the docs said
  1–1000).

- Updated rea-launcher-sdk to v0.2.0 (crates, vendored `sdk/`, CI
  workflows, which now also run the Windows-target tests under Wine).
  Control borders in the settings window are lighter (`#6b6e75`) so they
  reach 3:1 contrast; the window fits the screen's DPI on native Windows
  as before (now opted in explicitly). `cmr4-play`'s tests load it with
  the SDK's `REA_FUNCTIONS_ONLY`/`REA_PLAY_HERE` convention; the old
  `CMR4_PLAY_FUNCTIONS_ONLY` hook is gone.
- Built on the shared [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk)
  v0.1.0: the runtime copy, component ledger, `launcher.cfg` editing, patch
  and registry helpers, game start, settings-window kit and `cmr4-play`'s
  session handling (`rea-play.sh`, shipped beside it in the zip and the
  AppImage) are the SDK's. Files, settings, commands and environment names
  are unchanged.
- `launcher.cfg`: setting a key that is only present as a commented
  `#key =` line fills that line in place instead of appending one; `;`
  starts a comment too; a UTF-8 BOM is dropped; `×` is accepted in sizes.
- Settings window: the Browse button's text is white, the focused control
  shows a focus ring, and the d-pad's left/right step through a row of
  choices.
- `cmr4-play`: the settings window's errors go to
  `~/.config/cmr4-launcher/settings.log`; an interrupted launch also ends
  the prefix's wineserver; a `launcher.cfg` next to `CMR4Launcher.exe` is
  read first; `--settings`, `--status`, `--stop` and `--help` are accepted.
- Old `.cmr4-new` temp files in the runtime are removed once.

### Fixed

- Under plain Wine or Proton (the launcher started without `cmr4-play`,
  e.g. as a Steam non-Steam game) the game loaded Wine's own `dinput8`
  and `dsound` instead of Xidi and a player's DSOAL: Wine ignores
  `WINEDLLOVERRIDES` in the game's environment block. The launcher now
  also writes `cmr4.exe`'s per-program overrides
  (`HKCU\Software\Wine\AppDefaults\cmr4.exe\DllOverrides`:
  `dinput8` with the gamepad on, `dsound`, `d3d9`, `d3d11`, `dxgi` as
  `native,builtin`), only where no value exists, and takes Xidi's back
  when the gamepad is turned off (rea-launcher-sdk v0.3.3). Checked in
  the game with `WINEDEBUG=+loaddll`: all five load from the private copy
  as native, under plain `wine` and through `cmr4-play`.
- With a `cmr4.exe` the launcher doesn't know, the Play tab ran under the
  footer: the long report text pushed the private-copy folder and its
  note below the Play button (seen in the real-game run of 2026-11-02).
  The window now says it in one line next to a **Report this version…**
  button, whose link fills the code into the issue form; the full text
  with the code is still in `launcher.log`.
- Errors reach the player again under `cmr4-play`, the AppImage and
  Proton. Since the SDK v0.3.0 update an error such as a wrong game
  folder went only to the helper's log, because the launcher took the
  redirected output for a terminal, so the game just never started. Now
  any error that stops a launch shows a dialog whenever a person may be
  watching (under Wine always, on Windows unless `--no-window` was given)
  and is printed to the log too. `--help` and `--check` still print to the
  terminal, with a dialog only when nobody sees it (SDK
  `rea_launcher_win32::report`).
- A second start looked for the open launcher by its window title only, so
  an Explorer window on a folder named "Colin McRae Rally 04", or the
  game's own window, counted as the launcher: the second start exited
  without a word. It now accepts only a window of the launcher's own
  program (`CMR4Launcher.exe`), and otherwise says the game is running.
- `--check` while another launcher (or the game it started) is open now
  says so and exits with 1, instead of bringing that window forward and
  exiting 0, which a script read as a passed check.
- `cmr4-play`: a look set in `launcher.cfg` or with `--look`, with no
  resolution next to it, sized gamescope at the 1024x768 fallback: the
  Steam Deck look's 1280x800 ran in a 1024x768 output, and Widescreen
  shrank to 1024x576 (the largest 16:9 in that output). gamescope
  now gets the look's size (Steam Deck 1280x800, Widescreen the screen,
  Original 1024x768), and `--resolution`/`--look` on `cmr4-play --play`
  count for that run like they do for the launcher.
- The close hook's setup (`REA_CLOSE_HOOK=class=PC_CMR4;strategy=terminate`)
  is part of the launch plan: `launcher.log` lists it with the game's
  other environment values, and the golden snapshots show it. The hook is
  installed by the SDK's export name (`rea_close_hook::EXPORT`) instead of
  a copy of it. `RUNTIME_NOTES.md` names the screenshots by their real
  `.jpg` names.
- The Windows build is linked with LLD (`.cargo/config.toml`, i686 and
  x86_64). GNU ld 2.47 left some kernel32 imports of `CMR4Launcher.exe`
  outside every import descriptor, so the launcher could crash on its
  first call to one of them; `sdk/packaging/check-imports.sh` now finds
  none.
- An unknown `cmr4.exe` no longer stops the launch. Builds are identified
  by SHA-256 (`src/edition.rs`); the widescreen fix is a patch table
  applied only to the known 1.0.0.0 build (also when it already carries
  the community fix) and verified against its expected hash. Any other
  build runs unpatched, with the game's own view, and the window and log
  say so in plain words with the code to report and a link to the new
  "Unknown edition" issue form.
- Settings window under Wine: Wine's own DPI setting (e.g. 144 or 192 in
  `winecfg`) is divided out of the zoom the window is created with, so it is
  no longer enlarged twice (2.25x/3x, taller than a 4K screen).
- Saving a `launcher.cfg` written by v0.1.0/v0.2.0 replaces its header line
  "Command-line options override these values and are saved.", which is no
  longer true, with the current rule.
- `cmr4-play`: an interrupted launch (Ctrl+C, the AppImage closed) now waits
  for the game session to end after signalling it, so a start right after
  never finds the old session still running.
- Wine DLL overrides: a player's rule spelled with `.dll` (`d3d9.dll=b`, any
  case) for a DLL the launcher manages is replaced like `d3d9=b` instead of
  being kept next to the launcher's own.
- Game and runtime folders on drives that can't be canonicalized (Windows
  RAM disks, `subst` drives, some FUSE/network filesystems: "Incorrect
  function") are normalised lexically instead of refusing to launch; a
  missing game folder is still an error.
- `cmr4-play stop` also runs `wineserver -k` for the launcher's private
  prefix after ending the session group, so Wine processes outside the group
  (or left by a crashed launcher) end too.
- First run: the settings window opens on the recommended look (Steam Deck on
  a 1280x800 screen, 4K elsewhere) only when there is no `launcher.cfg` yet.
  Before, a Deck got the 4K look, and an unreadable file counted as a first
  run.
- `launcher.cfg` is no longer rewritten wholesale: saving from the window
  changes only the launcher's own keys and keeps your comments and other
  lines (and CRLF line endings). Unknown keys are logged as warnings.
- Command-line options are one-run overrides again: only the game folder is
  remembered in `launcher.cfg` (when it has none, or `--game` names another).
  Before, every flag (and the resolved runtime) was saved. A resolution the
  launcher picks from the screen, when neither the file nor `--resolution`
  sets one, is still saved, except inside gamescope: there the screen is
  `cmr4-play`'s 1024x768 fallback, which would otherwise be kept for good.
- A `launcher.cfg` that exists but can't be read stops the launch with an
  error instead of being replaced by defaults. One saved by Notepad in ANSI
  (not UTF-8), e.g. with an accented folder name, is read as Latin-1 instead
  of blocking every launch, and saved back as UTF-8.
- The game's `OPTIONS` save, the patched `cmr4.exe`, `dgVoodoo.conf`,
  `Xidi.ini` and the launcher's own bookkeeping files are written to a temp
  file and renamed into place, so a crash or full disk can't leave them torn.
  On Windows a rename refused while an antivirus scans the new file is
  retried a few times (5 × 100 ms).
- Wine: winebus `Map Controllers` is written only when the prefix has no
  value, so a player's own setting is kept instead of being reset to 1 on
  every launch.
- The Controls tab no longer tells players to choose the controller and
  analogue pedals in the game's Options; the launcher does that for a
  profile whose controls were never set up.
- AppImage build: the runtime is pinned to the dated type2-runtime release
  `20251108` instead of the `continuous` tag, which is rebuilt in place and
  would break the checksum pin.
- `THIRD_PARTY.md` lists Xidi under its real licence, BSD-3-Clause (the
  upstream `LICENSE` was already shipped in `licenses/Xidi/`).

### Changed

- The settings window looks XInputGetState up once instead of loading the
  XInput DLL on every frame.
- A golden fixture (`tests/fixtures/xidi.ini`) pins the generated
  `Xidi.ini` byte for byte.
- CI builds with `--locked`, pins its actions by commit, fails when a
  package artifact is missing, checks the tag against the crate version and
  publishes `SHA256SUMS` with each release.
- `.gitignore` also ignores `/dist/`, `/runtime-data/`, `/original-data/`
  and `/build/`, so local packages and game data can't be committed.

## [0.2.0] - 2026-11-02

### Added

- `cmr4close.dll` (a workspace crate): ends the game on Alt+F4 or a window
  close aimed at its window, which CMR04 itself ignores.
- Look presets (Original, 4K, Steam Deck, Custom) and a CMR04 palette in
  the settings window.
- For a profile whose controls were never set up, the launcher selects the
  connected pad, analogue pedals and axis tuning in the game's OPTIONS save.
  Hand-configured profiles are left alone.

### Fixed

- Widescreen: the game renders 4:3 and dgVoodoo stretches it to 16:9, which
  is what the 16:9 Low patch expects; native 16:9 had squeezed the 3D view.
- With a portrait primary display the picture goes to the largest landscape
  monitor (dgVoodoo `FullScreenOutput`) instead of a thin strip.
- Gamepad axes reach the game: Xidi keeps the StandardGamepad layout with
  RT/LT on the pedal axis instead of mapping the pad to keyboard keys.
- Turning Xidi (or DXVK on Windows) off no longer fails when the game folder
  ships its own DLL of that name.
- `cmr4-play` reads `launcher.cfg` resolutions as leniently as the launcher.
- Wine detection also accepts the Wine/Proton environment variables.

## [0.1.0] - 2026-11-01

The first release: a launcher that plays your own copy of Colin McRae
Rally 04 on Windows 10/11 and on Linux (Wine, Proton, AppImage).

### Added

- A private runtime copy of the game, synced from the installed folder,
  which is never changed; saves, settings and user DLLs survive later syncs.
- Registry install paths written on every launch, first-run graphics
  defaults added only when missing.
- The tested 16:9 Low widescreen byte patch, applied to the runtime copy by
  signature only (unknown executables fail safely and report their SHA-256).
- dgVoodoo2 2.80 D3D9, Xidi 4.3.1 and (under Wine/Proton) DXVK 3.1.1,
  installed with a SHA-256 ownership ledger that never deletes a user's DLL.
- Settings window, commented `launcher.cfg` and command-line flags.
- `linux/cmr4-play` (session lock, gamescope, GPU selection, `stop`) and a
  Linux AppImage with portable Wine 11.20.
- Windows zip and AppImage built in CI from pinned component archives, with
  a package inventory check that rejects unlisted files and game assets.

[Unreleased]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.6.7...HEAD
[0.6.7]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.6.6...v0.6.7
[0.6.6]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.6.5...v0.6.6
[0.6.5]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.6.4...v0.6.5
[0.6.4]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.6.3...v0.6.4
[0.6.3]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.6.2...v0.6.3
[0.6.1]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.4.5...v0.5.0
[0.4.5]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.4.4...v0.4.5
[0.4.4]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.4.3...v0.4.4
[0.4.2]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.3.1...v0.4.0
[0.2.0]: https://github.com/akitaonrails/rea-colin-mcrae-4/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/akitaonrails/rea-colin-mcrae-4/releases/tag/v0.1.0
