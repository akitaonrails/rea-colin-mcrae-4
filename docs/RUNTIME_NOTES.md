# Runtime verification notes

This page distinguishes controlled runtime evidence from coverage that is
still unknown. Portable tests and package inspection support the implementation
but are not treated as gameplay evidence.

## 2026-12-14: unknown builds through the widescreen signature (#5)

Release build of branch `fix/widescreen-signature-2` (SDK v0.15.0, DXVK
3.2.1) packaged by `packaging/build-windows.sh` into `.work/sig-dist`;
Wine 11.23 and gamescope 3.17.0 in the `gaming` box; `env -i`, a private
prefix, `HOME` and `XDG_RUNTIME_DIR`, a private PipeWire with one null
sink, gamescope forced to `--backend headless` by a wrapper on `PATH`
(`.work/sig-run/`, local). The German 1.01 build of #5 is not on this
machine; the stand-in is the owner's 1.0.0.0 with its last byte (`.rsrc`
padding) flipped, SHA-256 `1bd9f638…cdb0`, in a folder of symlinks to the
read-only install.

| Check | Result |
|---|---|
| Real builds, the signature (`the_signature_is_unique_in_the_real_build`, copies of the exe) | **VERIFIED**: 1.0.0.0 (`7dca9f4c…1b41`): the signature once, at `0x77820` in `.text`, no patched form; its widescreen build (`60e0267b…c0b2`): the patched form once at the same place, no original. The search turns one into the other byte for byte |
| Signature path against the SHA-256 path (`an_altered_real_build_takes_the_signature_path_to_the_same_bytes`) | **VERIFIED**: the altered 1.0.0.0 gets the SHA-256 path's bytes, 16:9 and 4:3, but for the altered byte |
| `cmr4-play --play --resolution 1920x1080` with the altered build | **VERIFIED**: `launcher.log`: "unknown build; widescreen fix applied (unknown build: located by its signature, one match, site at file offset 0x077826)", the report warning with the SHA-256, "game renders 1440x1080"; `dgVoodoo.conf` `ScalingMode = stretched`, `Resolution = h:1920, v:1080`. The runtime `cmr4.exe` differs from the source past the headers only at `0x77829` (`80` → `40`), plus the appended close-hook section. Screenshots: the intro movie, then the attract demo in 3D filling the 16:9 frame (`logs/shot-60.png`) |

The game folder's hashes were the same afterwards and no file in it was
newer than the run; the run's session was empty afterwards. Not checked:
the German 1.01 build itself, native Windows, driving a stage.

## 2026-11-13: wheel support (rea-launcher-sdk feat/dinput-wheel)

Release package built by `packaging/build-windows.sh` into
`.work/wheel-dist`; the owner's install of `cmr4.exe` (`7dca9f4c…1b41`,
read-only, its files' SHA-256 the same before and after), Wine 11.21 and
gamescope 3.17.0 in the `gaming` box, the 2026-11-05 harness
(`.work/rgwheel/`: `env -i`, a fresh private prefix, `gamescope --backend
headless`, one null sink, XTest input), and the game's state read from our
own `cmr4.exe`'s memory at the addresses of the seed research. Re-run
against the SDK's review fixes (f022a0c, the `dll` profile): the checks,
Wine tests, package exports and the wheel-on game run
(`logs/wheel-on-2/`) gave the same results. (That build applied the
strength as the wheel's gain; v0.9.0 scales each effect again and passes
the game's `DIPROP_FFGAIN` through. No run here reached force feedback.)
2026-11-13, pinned to rea-launcher-sdk v0.9.0 (`c8afb83`): the wheel-on
run through the launcher passed again (layer 0.9.0, the virtual wheel
created and its ranges set, the memory checks, Alt+F4 ending the game in
0.27 s; `logs/wheel-090/`).

| Check | Result |
|---|---|
| Profile seeding, stash and restore (`src/profile.rs`) | **VERIFIED (host tests)** against fixtures built from the offsets: the pad seed is byte for byte 0.5.2's; wheel↔pad runs restore the player's tweaked records; player 1's slot only for a profile never set up |
| Wheel tab, options, launch decision | **VERIFIED (host and Wine e2e)**: every wheel key from the window and as a flag reaches `launcher.cfg`, the runtime `rea_wheel.ini` and `REA_WHEEL_MODE`; Auto/On/Off with stand-in device lists; tab cycling and pad navigation |
| Close hook and wheel layer in one `cmr4.exe` | **VERIFIED**: `cmr4-play --play --wheel on --wheel-log on`: the launcher logs both added to the imports; `rea_wheel.log` shows the layer loaded (`mode on (REA_WHEEL_MODE on)`), the game's `CreateDevice` of the virtual wheel, `SetDataFormat`, four `DIPROP_RANGE` by object ID and `Acquire`; Alt+F4 (XTest) ended the game in 0.27 s through the close hook (`.work/rgwheel/logs/wheel-on/`) |
| The game binds the seeded record | **VERIFIED** in memory at the main menu, both runs: player 1 slot 2; slot 2's record accelerate 36, brake 37, steering 34, IDs 5245/1209; the device 32 buttons, 4 axes, 1 hat, 38 controls; the mapper's actions 7/9/10 on 34/36/37 and accelerate's seeded tuning (range 65535, applied only when the IDs match). `OPTIONS` on disk holds the seed (slot 2, 36/37, the IDs, flags 0x13, autocentre off) |
| Auto with a wheel attached | **VERIFIED** with the layer's test-only `fake = wheel` (added by hand to the runtime `rea_wheel.ini` for one direct `cmr4.exe` run, then removed): `mode auto (REA_WHEEL_MODE unset)`, the fake wheel found, hidden from the game, used for the virtual wheel and taken exclusively in the background; the same memory checks pass; Alt+F4 ended the game in 0.01 s (`logs/direct-fake/`) |
| Xidi's virtual pad without an XInput pad | **SEEN**: Xidi lists "Xidi Virtual Controller 1" (IDs 0000:0000) with no pad connected, so behind the wheel it takes slot 3 even then; the launcher only seeds a pad whose IDs XInput reports |
| Force feedback in a stage, the game re-saving `OPTIONS` with the wheel | **NOT RUN**: the runs stopped at the main menu (no effects are made there) |
| Real wheels (force direction and feel, Fanatec twins and separate pedals, Logitech, Thrustmaster, re-plugging mid-stage, Wine's hidraw/SDL backends) | **NEEDS A REAL WHEEL** |

## 2026-11-09: the game's key in HKCU, redirected (rea-launcher-sdk v0.6.0)

The launcher writes the game's values to
`HKCU\Software\Codemasters\Colin McRae Rally 04` and sets
`REA_REGISTRY` so `rea_close_hook.dll`, already in the private copy's
imports, sends `cmr4.exe`'s opens of
`HKLM\SOFTWARE\CODEMASTERS\Colin McRae Rally 04` there (the VirtualStore
fallback is gone: akitaonrails/rea-colin-mcrae#6). Release build packaged
by `packaging/build-windows.sh` into `.work/reg-dist`; the same
`cmr4.exe` (`7dca9f4c…1b41`), Wine 11.21 and gamescope in the `gaming`
box, the 2026-11-05 harness copied to `.work/rgreg/` and `.work/rgcarry/`
(`env -i`, new private prefixes, `gamescope --backend headless`, one null
sink, only our own processes signalled, our prefix's `wineserver -k`).
Registry read from the prefixes' `user.reg`/`system.reg`.

| Check | Result |
|---|---|
| New prefix with no key for the game anywhere (HKLM both views, HKCU, VirtualStore); `cmr4-play --play --resolution 640x480` | **VERIFIED**: main menu reached (`hkcu-640/menu.jpg`); afterwards only `HKCU\Software\Codemasters\Colin McRae Rally 04` exists, with INSTALL_PATH (the private copy), Width/Height 640x480, LANGUAGE, ADAPTER_VID/PID, and SPEC_SELECTION1–3, which the game wrote itself through the redirected handle; nothing under HKLM or the VirtualStore |
| Resolution applied: `CMR4Launcher.exe --no-window --resolution 640x480` then `1440x1080`, both in a fixed 1920x1080 gamescope | **VERIFIED**: both reach the menu; the 640x480 run is visibly softer, upscaled by dgVoodoo (`compare-640-vs-1440.png`, `zoom-compare.png`): in the same text crop, 10.5 blurred edge pixels per solid pixel against 4.0 at 1440x1080 |
| Control: the runtime `cmr4.exe` started directly with the launcher's environment minus `REA_REGISTRY`, HKLM empty | **The old failure**: the game created its own HKLM key with `INSTALL_PATH = D:\cmr4_pc_data` (its built-in default) and crashed (page fault at 0x524B7A) before any menu |
| With that stale HKLM key left in place, Play at 1440x1080 | **VERIFIED**: menu reached; the HKLM values are ignored |
| Carry-over: a new prefix seeded with an older launcher's VirtualStore copy (LANGUAGE F, 800x600, SPEC_SELECTION3, INSTALL_PATH `C:\old\place`) and HKLM (LANGUAGE G, SPEC_SELECTION1); `--look original` | **VERIFIED**: log "carrying over the game's own values from its old key: LANGUAGE, SPEC_SELECTION1, SPEC_SELECTION3"; HKCU then holds LANGUAGE F (VirtualStore over HKLM), Width/Height 800x600, both SPEC_SELECTIONs, INSTALL_PATH replaced by the private copy; menu reached; the old keys left untouched. The menu stayed in English with LANGUAGE F, so whether this build honours the value is not shown here |
| `--check --linux` | **VERIFIED**: "Ready to play" with "Game settings: HKCU\Software\Codemasters\Colin McRae Rally 04", exit 0; with `rea_close_hook.dll` removed from a copy of the package: "Not ready to play: … rea_close_hook.dll is not in the launcher's components folder" and what to do, exit 1 |

Every run ended with SC_CLOSE (game exit 0) and no process of the test
left; the game folder's hashes were the same afterwards and no file in it
was newer than the first run.

Pending: native Windows without administrator rights (the game reaches
its menu at the chosen resolution, the key exists only under HKCU), and a
player's existing VirtualStore settings carried over there.

## 2026-11-09: playing from the Magipack repack (rea-launcher-sdk v0.5.0)

Debug i686 build under Wine 11.21 in the `gaming` box, headless (`env -i`,
private prefixes, Wine's null graphics driver); the repack and the
installed game only read. Details of the repack in `RESEARCH.md`,
"Installers".

| Check | Result |
|---|---|
| Unpack through `unpack::run` with the pinned innoextract.exe, no window (`wine-test`, opt-in real-installer test) | **VERIFIED**: 89.5 s with a second start; `p206.big#base` kept twice, dgVoodoo's three files dropped, `cmr4.exe` 1.0.0.0; `diff -r` with the installed copy shows only the installed copy's save files and our marker |
| `--check --linux --game <repack>`, new runtime | **VERIFIED**: "Ready to play from the installer", names the repack and its SHA-256, the destination (`<runtime>-game`), "needs about 2.9 GB free there (… free now)", "Nothing was unpacked by this check"; nothing created |
| `--check` with the unpack already there | **VERIFIED**: "It is already unpacked into …; Play uses that copy." |
| `--check --game <unpacked folder>` | **VERIFIED**: `cmr4.exe 1.0.0.0; widescreen fix applied`, exit 0 |
| A play start with `launcher.cfg` naming the repack (unpack reused) | **VERIFIED**: `launcher.cfg`'s `game` now names `…\CMR4-game`, its other lines kept; `launcher.log` says "The game was unpacked into …. The game folder setting now points there; the installer files are no longer needed." (The run then stopped at the debug build's missing DLLs, on purpose, before any game start.) |

Pending (needs a person or a full package): the progress window during a
real first-start unpack on Windows and in the AppImage (with the time it
takes there), Stop unpacking on a real unpack, and a game run from the
unpacked copy (it is byte-identical to the installed game the earlier
notes played).

## 2026-11-09: Xidi 5.0.0 (#1)

Release build with Xidi 5.0.0 (the `dinput8.dll` wrapper and its
`Xidi.32.dll` main binary, `Xidi.ini` without `[Import]`), packaged by
`packaging/build-windows.sh` into `.work/xidi5-dist`; the same `cmr4.exe`
(`7dca9f4c…1b41`), Wine 11.21 and gamescope in the `gaming` box, with the
2026-11-05 harness copied to `.work/rgx5/` (`env -i`, fresh private
prefix, `gamescope --backend headless`, one null sink, only our own
processes listed or signalled). Logs in `.work/rgx5/logs/` (local, not in
Git).

| Check | Result |
|---|---|
| `cmr4-play --play --look widescreen`, fresh prefix | **VERIFIED**: `launcher.log` names both files as Xidi 5.0.0 and installs `dinput8.dll`, `Xidi.32.dll` and the four VC++ DLLs; the main menu is drawn (`xidi5-menu/menu.jpg`); the game's only window is `PC_CMR4` (no Xidi message box); Alt+F4 ended it in 0.27 s |
| Xidi's own log (the runtime's `cmr4.exe` started directly, `[Log]` on in the runtime copy only) | **VERIFIED**: version 5.0.0 loaded from the runtime's `Xidi.32.dll`, system DirectInput found without `[Import]`, no error or warning lines; `CMR04Gamepad` has 4 axes (X, Y, Z, RotZ), 12 buttons and a hat, and the game selected X, Y, Z, RotZ, the hat and buttons 1–12 |
| The same with Xidi 4.3.1 and its `[Import]` (baseline) | **Same layout and selection**, line for line; the only difference is Xidi 5's extra "Selected physical controller backend" line. So the pedal axis new profiles bind (`src/profile.rs`, 16) still matches |
| Xidi 5.0.0 with the old `[Import]` section (negative control) | Xidi logs "Import: Unrecognized section name" and "None of the settings in the configuration file were applied": the pedals would have stayed on the stick. This is the error the new `Xidi.ini` avoids |

The game folder's hashes were the same afterwards and no file in it was
newer than the first run; no process of the test was left. Not checked:
driving with a real pad (needs a person; the layout above is what the
bindings depend on) and native Windows.

## 2026-11-05: rea-launcher-sdk v0.4.3 bump, close hook loaded with the game

The close hook no longer comes from the launcher (`Running::message_hook`
from outside, which antivirus heuristics take for a keylogger): the
private copy's `cmr4.exe` imports `rea_close_hook.dll` (new `.reahook`
section, `rea_close_hook::import_into`), the DLL sits next to it, and
`REA_CLOSE_HOOK_ATTACH=1` makes it install the hook itself. Checked with
the release build packaged by `packaging/build-windows.sh` into
`.work/bump-043-dist`, the same `cmr4.exe` (`7dca9f4c…1b41`), Wine 11.21
and gamescope 3.17.0 in the `gaming` box, with the 2026-11-03 harness
(`.work/rg043/bin/`: `env -i`, fresh private prefix, `gamescope --backend
headless`, PipeWire with one null sink, XTest and the Windows helper for
input, only our own processes listed or signalled). Logs and screenshots
in `.work/rg043/logs/` (local, not in Git).

| Check | Result |
|---|---|
| The game starts from the rewritten exe (`--look widescreen`, fresh prefix) | **VERIFIED**: intro drawn (`intro-xaltf4/shot.jpg`), main menu reached (`menu-*/menu.jpg`); `launcher.log` says "close hook: rea_close_hook.dll added to the runtime cmr4.exe's imports" and gives the game `REA_CLOSE_HOOK` and `REA_CLOSE_HOOK_ATTACH=1` |
| Runtime `cmr4.exe` against the player's | **VERIFIED**: 4,096 bytes longer (the `.reahook` section); past the headers the only changed byte is the widescreen fix's (0x77829); the next starts reused it unchanged |
| Alt+F4 (XTest) in the intro | **VERIFIED**: game gone 0.34 s, helper 1.10 s, game exit code 0 |
| Alt+F4 (XTest) in the main menu | **VERIFIED**: 0.32 s / 0.82 s |
| Window close (`WM_DELETE_WINDOW`, as a compositor sends) | **VERIFIED**: 0.09 s / 0.84 s |
| `WM_SYSCOMMAND SC_CLOSE` | **VERIFIED**: 0.59 s / 1.35 s |
| The game's own Quit (Escape → YES) | **VERIFIED**: 0.46 s / 0.71 s |

After every run no process of the test was left (game, launcher,
`wineserver`, gamescope, helper); the helper's exit code was gamescope's
own exit segfault (139), as before. The game folder's hashes were the
same afterwards and no file in it was newer than the first run. Not
checked: native Windows (the SDK's `attach` test covers the mechanism
under Wine only).

## 2026-11-03: rea-launcher-sdk v0.4.1 bump, headless real-game check

Launcher on branch `sdk-update/v0.4.1` (SDK v0.4.1), release build
packaged with `packaging/build-windows.sh` into `.work/bump-041-dist`;
same `cmr4.exe` (`7dca9f4c…1b41`), Wine 11.21 and gamescope 3.17.0 in
the `gaming` box. As on 2026-11-02 (`gamescope --backend headless`,
private prefix, `HOME`/`XDG_*` under `.work/rg041/`, PipeWire with one
null sink and WirePlumber's device monitors off, XTest and a small
Windows helper for input), with a new harness (`.work/rg041/bin/`): every
run starts from `env -i`; our processes are matched by our prefix or
runtime folder silently, listed by pid, state and name only, and only
they are signalled. The box has no screen, so a stand-in `xrandr`
reports a 1920x1080 desktop. The game folder's hashes were the same
afterwards and no file in it was newer than the first run.

| Check | Result |
|---|---|
| `--look widescreen` / `original` / `steam_deck` through `cmr4-play --play` (`REA_LOOK_SIZES`) | **VERIFIED**: gamescope 1920x1080 / 1024x768 / 1280x800, game resolution 1920x1080 / original / 1280x800, the game draws its intro (`look-*/shot.jpg`) |
| `look = steam_deck` in `launcher.cfg`, no flag | **VERIFIED**: gamescope 1280x800, the launcher logs the look from the file |
| Play-time error under `cmr4-play` (`--game` a missing folder) | **VERIFIED**: dialog "game folder Z:/mnt/no-such-cmr4: File not found." inside gamescope; OK ends the run |
| Second `CMR4Launcher.exe --no-window` while the game runs | **VERIFIED**: dialog "Colin McRae Rally 04 is already running. Quit the game (Alt+F4 works)…", **exit 5**, game untouched |
| Second `cmr4-play --play` while the game runs | **VERIFIED**: "already running", **exit 5** |
| Launcher killed while the game runs (plain Wine, no `cmr4-play`), then a second start | **VERIFIED**: the game kept running; the second launcher got past the instance check and `find_running` refused Play: same dialog, exit 5, game untouched. Under `cmr4-play` killing the launcher ends the whole session, so this case only arises without the helper |
| Second start while the settings window is open (private Xvfb, fresh prefix) | **VERIFIED**: exit 0, log "brought the running launcher's window forward", one window |
| `--check` while the settings window is open | **VERIFIED**: dialog "The Colin McRae Rally 04 launcher is already open…", exit 5 |
| First start on a fresh prefix draws the settings window (`prefer_glx_or_restart`) | **VERIFIED**: `UseEGL` absent before, `N` after; the log shows the launcher started twice, then "settings window opened"; the window drew normally (same layout as `docs/images/launcher-play.jpg`) |

Quitting from the main menu, `--look widescreen`; after each, no process
of the test was left (game, launcher, `wineserver`, gamescope, helper):

| Way | Game gone / helper gone | Helper exit |
|---|---|---|
| The game's own Quit (Escape → exit cmr04 → YES) | 0.15 s / 0.66 s | 139 (gamescope's own exit segfault, as before) |
| Alt+F4 (XTest), in the intro and in the menu | 0.31 s / 0.81 s | 139 |
| Window close (`WM_DELETE_WINDOW`, as a compositor sends) | 0.07 s / 0.58 s | 139 |
| `WM_SYSCOMMAND SC_CLOSE` | 0.45 s / 0.95 s | 139 |
| gamescope closed (SIGTERM to our gamescope) | 0.41 s / 0.66 s | 139 |
| Ctrl+C (SIGINT to the helper's group) | 0.06 s / 0.31 s | 143 |
| SIGTERM to `cmr4-play` | 0.05 s / 0.31 s | 143 |
| `cmr4-play stop` | 0.21 s / 0.22 s | 0 (stop itself 0) |

Found on the way: without a screen to ask (no `xrandr` answer), the
Widescreen look now sizes gamescope from `REA_DEFAULT_SIZE` (1024x768,
the game then picks 1024x576) where the old local hook used 1920x1080.
A desktop or a Deck always answers `xrandr`, so players shouldn't see it.

## 2026-11-02: headless real-game verification (owner's install, read-only)

Launcher at `5a51cb6` (SDK v0.3.2), release build packaged with
`packaging/build-windows.sh` into `.work/realgame/pkg`; `cmr4.exe`
SHA-256 `7dca9f4c…1b41` (FileVersion 1.0.0.0). Wine 11.21, gamescope
3.17.0 and PipeWire 1.6.10 in the `gaming` distrobox, RTX 5090.

**How it ran.** Every run went through `linux/cmr4-play --play` inside the
box under a supervisor with a finite timeout (`.work/realgame/bin/run.sh`):
a throwaway prefix, `HOME`/`XDG_*` and `XDG_RUNTIME_DIR` under
`.work/realgame/`, credentials removed from the environment, `gamescope`
wrapped to `--backend headless`, sound to a private PipeWire (own runtime
dir, WirePlumber with every hardware monitor off) with one null sink.
Input was XTest on gamescope's Xwayland (real Alt+F4 key events, a real
`WM_DELETE_WINDOW` as a compositor sends), Windows-side requests from a
small test helper (`PostMessage`, `SendInput`). Frame rates are Wine's
`WINEDEBUG=fps` trace; screenshots are `gamescopectl screenshot`. After
every run the process table was checked by name, by `WINEPREFIX`/
`XDG_RUNTIME_DIR` in `/proc/*/environ` (match only, never printed) and by
the session of the game's gamescope (gamescope has file capabilities, so
its environ is unreadable). Logs, configs and screenshots per run are in
`.work/realgame/logs/<run>/` (local, not in Git). The game folder's files
were unchanged afterwards (no file newer than the first run; hashes of
`cmr4.exe`, `OPTIONS`, `CHAMPIONSHIP_SLOT_1` and `BESTTIMES_GHOSTS`
recorded).

### Game and looks

| Check | Result | Evidence (`.work/realgame/logs/…`) |
|---|---|---|
| First launch: runtime built, game starts and renders | **VERIFIED**: 1652 files copied (~80 s from the NAS), DXVK swapchain 1920x1080, title, intro movies, attract demo, menus and Quick Race stages | `first-widescreen/`, `nav-stage/` |
| Widescreen look (16:9) | **VERIFIED**: fix applied, renders 1440x1080, `ScalingMode = stretched`, `Resolution = h:1920, v:1080` | `ws-*/`, `nav-stage/n6.jpg` |
| Original look | **VERIFIED**: unpatched, `Resolution = unforced`, `stretched_ar`, gamescope 1024x768; stage renders 4:3 | `cfg-original/`, `look-original/stage.jpg` |
| Steam Deck look | **VERIFIED**: unpatched, renders 1280x800, `FPSLimit = 60`, gamescope 1280x800 | `cfg-steamdeck/`, `look-steamdeck/stage.jpg` |
| 16:10 (`--resolution 1920x1200`) | **VERIFIED**: unpatched, renders 1920x1200, `stretched_ar` | `cfg-1920x1200/`, `res-1920x1200/stage.jpg` |
| `--look` with `--no-window` | **VERIFIED**: every run above (cmr4-play passes `--no-window`); the snapshots' values were written | as above |
| v0.2.0 `launcher.cfg` with `widescreen = off` and a 16:9 resolution | **VERIFIED**: plays with the fix (`widescreen fix applied`, renders 1440x1080) | `cfg-v020-widescreen-off/` |
| Unknown build (one copyright byte changed, SHA-256 `ab95d57e…c519`, through a symlink copy of the folder) | **VERIFIED**: log has the SHA-256 and the warning, game starts unpatched with `stretched_ar`. The window showed the message and Report button **but ran under the footer** (fixed, see below) | `unknown-16x9/`, `.work/realgame/shots/unknown-4k*.jpg` |
| Source exe already patched (`60e0267b…c0b2`, made from the owner's exe) | **VERIFIED**: 16:9 plays patched (`stretched`), Original plays unpatched (`stretched_ar`) | `prepatched-16x9/`, `prepatched-original/` |
| Command-line runs remember only `--game`; no resolution stored inside gamescope | **VERIFIED**: `launcher.cfg` gained only `game =` | `*/launcher.cfg` |
| winebus `Map Controllers` | **VERIFIED**: seeded in a fresh prefix (`seeded (absent before)`); set to 0 by hand it stays 0 | `first-widescreen`, `misc-winebus-log/`, `misc-pre.txt` |
| `launcher.log` past 1 MiB | **VERIFIED**: a 1,100,000-byte log started afresh (1766 bytes after the run) | `misc-pre.txt` |
| Sound | **NOT CHECKED**: routed to the private null sink, not recorded | — |

### Frame-rate cap and VSync (re-measured on a free GPU)

The first measurements ran while another workload used the GPU and were
discarded; these are from 15:00 on, GPU otherwise idle. Quick Race stage,
car standing, gamescope headless at 60 Hz; last ten one-second readings of
Wine's present trace.

| Setting | dgVoodoo.conf | Present mode | Frame rate | Stage timer over 7.6 s / 16.6 s of wall time |
|---|---|---|---|---|
| `--fps-limit 0 --vsync off` | `FPSLimit = 0`, `ForceVerticalSync = false` | MAILBOX | 910–970 fps | 7.63 s / 16.64 s |
| `--fps-limit 30` | `FPSLimit = 30` | MAILBOX | 29.99–30.01 fps | 7.64 s / 16.60 s |
| `--fps-limit 60` | `FPSLimit = 60` | MAILBOX | 59.96–60.07 fps | 7.62 s / 16.61 s |
| `--fps-limit 144` | `FPSLimit = 144` | MAILBOX | 143.90–144.09 fps | 7.62 s / 16.63 s |
| `--fps-limit 0 --vsync on` | `ForceVerticalSync = true` | FIFO | 59.95–60.03 fps (the 60 Hz output) | 7.64 s / 16.61 s |

- **VERIFIED:** each cap holds exactly; VSync switches DXVK to FIFO and
  locks to the output's refresh; the stage timer runs at wall-clock speed
  under every setting (within the 0.04 s reading error of the
  screenshots).
- **NOT CHECKABLE HEADLESS:** tearing (needs eyes on a real display) and
  car physics at different caps (Quick Race picks a random car and stage;
  a person should drive the same stage at 30 and at 144 fps and compare
  the time).

### Quitting (each: game and helper gone, then the process table checked)

| Way | Result | Time to game gone / helper gone |
|---|---|---|
| Alt+F4 (XTest keys) in intros, title, main menu, save-slot screens, a stage countdown | **VERIFIED** | 0.3 s / 0.8 s |
| Alt+F4 (`SendInput` from a Windows helper), main menu | **VERIFIED** | 0.7 s / 1.3 s |
| Compositor close (`WM_DELETE_WINDOW`, as Super+W) | **VERIFIED** | 0.07 s / 0.8 s |
| `WM_SYSCOMMAND SC_CLOSE` posted to `PC_CMR4` | **VERIFIED** | 0.4 s / 0.9 s |
| `WM_CLOSE` posted, and `wine taskkill /im cmr4.exe` (no `/f`, sends `WM_CLOSE`) | **Ignored by design**: the hook leaves `WM_CLOSE` alone (the intro movies use it); the game kept running | — |
| The game's own Quit (Escape → "exit cmr04" → YES) | **VERIFIED** | 0.5 s / 1.0 s |
| `cmr4-play stop` | **VERIFIED** (exit 0), next start fine | 0.13 s / 0.4 s |
| Ctrl+C (SIGINT to the helper's process group) | **VERIFIED** (exit 143) | 0.06 s / 0.8 s |
| SIGTERM to `cmr4-play` | **VERIFIED** (exit 143) | 0.06 s / 0.3 s |
| gamescope closed (SIGTERM) | **VERIFIED** | 0.1 s / 0.6 s |
| Intro movies play to the end and can be skipped (Return) without ending the game | **VERIFIED** (the first run reached the attract demo; Return skipped to the menu) | `ws-skip-menu-altf4/` |
| Steam's Stop | **NOT CHECKABLE HEADLESS** here (no Steam in the box) | — |

After every one of these the process table had no `cmr4.exe`,
`CMR4Launcher.exe`, `wineserver`, gamescope or helper of the test left.
Two notes:

- gamescope 3.17.0 itself **segfaults on exit** after its child is gone
  ("Primary child shut down!", then `Segmentation fault (core dumped)`),
  so `cmr4-play` returns 139 after an in-game quit although everything
  ended cleanly. That is gamescope's bug, not the launcher's; a core dump
  is written each time.
- One Alt+F4 out of about fifteen did nothing (save-slot screen, VSync on,
  sent right after a screenshot). Six attempts to reproduce it on the same
  screens, with and without VSync, all quit. Likely a lost XTest event in
  gamescope's input bridge (its log has "Unhandled libei event"); listed
  in case a player sees it.

### One launcher at a time (under Wine, without cmr4-play)

| Check | Result |
|---|---|
| Second `CMR4Launcher.exe` while the settings window is open | **VERIFIED**: exit 0 in 0.4 s, log "brought its window forward", one window only |
| Second `CMR4Launcher.exe --no-window` while the game runs | **VERIFIED**: dialog "Colin McRae Rally 04 is already running. Quit the game (Alt+F4 works)…", exit 1, game untouched (`second-start/second-dialog.jpg`) |
| Second `cmr4-play --play` while the game runs | **VERIFIED**: "already running", exit 0 |
| `--check` while a window is open | **VERIFIED**: refused with the "already open" message (as a dialog under Wine) |
| The game's window is not mistaken for the launcher's | **VERIFIED**: the game's top-level window is class and title `PC_CMR4`, the launcher's is titled "Colin McRae Rally 04" and the lookup also checks the process image, so the CMR3 title clash can't happen here |

### Settings window (private Xvfb, Wine at 96 DPI unless noted)

- 4K screen, 96 DPI: 1320x960 (1.5x), fully drawn. **VERIFIED.**
- 4K, Wine DPI 144: 1320x960, fully drawn. 4K, DPI 192: 1760x1280 (2x),
  fits and fully drawn. **VERIFIED** (192 gives 2x, not "about 1.5x"; it
  fits, so left as it is).
- 1280x800 screen, no `launcher.cfg`: the window opens on the **Steam Deck**
  look. **VERIFIED** under Wine; a real Deck's Desktop Mode is untested.
  With a file that has only `game =` (left by a command-line run) it opens
  on Widescreen, by design (the recommendation applies to a first run only).
- **Bug found and fixed** (`5a51cb6`): an unknown build's five-line message
  and Report button pushed the private-copy field and its note under the
  footer. Now one line beside the Report button, whose link fills the
  code into the issue form (`unknown-4k-fixed-root.jpg`).
- README screenshots retaken from this build (`9ec2e57`).

### Wine DLL overrides (rea-launcher-sdk v0.3.3)

The launcher started with plain `wine` inside a headless gamescope (no
`cmr4-play`, no `WINEDLLOVERRIDES` in its environment: `env -i` with
only `HOME`, `USER`, `PATH`, `XDG_RUNTIME_DIR`, `WINEPREFIX`, `WINEDEBUG`),
`WINEDEBUG=+loaddll`, then Alt+F4. Loader lines for the game's DLLs
(`.work/realgame/logs/plain-*-v033/loaddll.txt`):

| DLL (from the private copy) | Before (`5a51cb6`, SDK v0.3.2) | After (SDK v0.3.3, per-program overrides) |
|---|---|---|
| `d3d9.dll` (dgVoodoo 2.80) | native | native |
| `D3D11.DLL`, `DXGI.DLL` (DXVK 3.1.1) | native | native |
| `DINPUT8.dll` (Xidi) | **builtin** (Wine's, so no stick/pedal mapping) | native (it then loads Wine's `system32\dinput8.dll` itself, as `Xidi.ini` says) |
| `DSOUND.dll` (the player's DSOAL, copied from the game folder) | **builtin** | native |
| `rea_close_hook.dll` | native | native |

`launcher.log`: "Wine DLL overrides for cmr4.exe: native,builtin set for
dinput8, dsound, d3d9, d3d11, dxgi" on the first run, "already" after.
Through `cmr4-play` (which also exports `WINEDLLOVERRIDES` in the Unix
environment) all five load native as before
(`helper-after-v033/loaddll.txt`). Alt+F4 ended the game at once in all
three runs (close hook). dgVoodoo's `D3DImm.dll` is not shipped (only its
`D3D9.dll`; see "Final component and display policy"), so there is no
d3dimm to check.

### What a person still has to do

- Look at the screenshots: `.work/realgame/logs/look-original/stage.jpg`,
  `look-steamdeck/stage.jpg`, `res-1920x1200/stage.jpg`,
  `nav-stage/n6.jpg` (16:9), `.work/realgame/shots/unknown-4k-fixed-root.jpg`.
- Tearing with VSync off/on on a real display; drive one stage at 30 and
  144 fps and compare times; the pad in a fresh prefix; Steam's Stop;
  everything on native Windows (Defender, `subst` drives, console output).

## 2026-11-02: picture, closing, gamepad (development package, gaming box)

Wine 11.21 in the `gaming` distrobox, Hyprland at scale 1.5 with a portrait
4K primary (DP-2) and a landscape 4K monitor (DP-1), RTX 5090, 8BitDo
Ultimate 2 (`2dc8:310b`). Builds linked with lld (see the binutils note in
the README).

- **Portrait primary:** before the fix the game showed a 3829x682 strip
  (aspect (16/9)³) on DP-1. A probe showed Wine reporting DP-2 as primary
  `DISPLAY1` 2160x3840. With dgVoodoo `FullScreenOutput = 2` the game filled
  DP-1 (window 2560x1440 logical, fullscreen) in menus and stages.
- **Widescreen proportions:** native 16:9 render with the patch made cars too
  narrow. Rendering 2880x2160 with dgVoodoo forcing 3840x2160 `stretched`
  restored proportions (car rear 0.88 → 1.21 width/height); the user confirmed
  cars and scenery look right. The HUD stays 640x480-based and slightly wide.
- **Closing:** the hook logged `close hook installed`; the user closed the
  game with Super+W (exit 0). The first hook version also ended the game when
  the intro movie closed; it now only reacts to `SC_CLOSE`/Alt+F4 for the
  `PC_CMR4` window. Alt+F4 itself was not separately exercised.
- **Gamepad:** with the old keyboard-only Xidi mapping, menus worked but
  nothing drove. With Xidi off, buttons/hat worked and axes did not. With the
  `CMR04Gamepad` mapping and the pedals bound by pulling RT/LT, the user drove
  stages with stick steering and analogue pedals. A factory profile written by
  the launcher (log: `gamepad setup: profile now uses pad 2dc8:310b with
  analogue pedals`) drove a stage without opening Options, once the input
  device byte (0xA71AC) was included. Choosing the controller in the game's
  own menu froze the game twice; the choice was saved anyway.
- **Launcher fixes found in the field:** turning Xidi off twice failed when the
  game folder itself ships Xidi's `dinput8.dll` (now accepted as an untouched
  game file); a dgVoodoo/registry trial confirmed `OPTIONS` and saves survive
  re-syncs.
- **Settings window:** presets and the graphite/red-orange palette rendered
  under Wine; the Play/Picture screenshots in `docs/images` are from this build.

Not exercised: native Windows, Alt+F4, other pad models, Steam Deck, two pads
connected at once (Xidi reads XInput slot 0 only).

## Verified with the exact final Windows package and AppImage (v0.1.0)

### Fresh Windows-package Wine runtime

- The launcher seeded the required install registry paths.
- First launch copied **1661 files**; the second copied **0**, confirming that
  the persistent runtime was reused.
- CMR04 reached the **3840x2160 title and main menu**. The 3D attract path had
  already been reached in the preceding controlled sequence.
- The DXVK swapchain was valid at **3840x2160**, with the **RTX 5090** selected.
- The tested dgVoodoo2 2.80 mirror showed no wrapper watermark.
- Source `cmr4.exe`, `OPTIONS`, and `CHAMPIONSHIP_SLOT_1` hashes were unchanged
  after the runs.

### Raw desktop Wine

- The bounded run did not crash and produced a valid swapchain while the
  fake/borderless policy was active.
- Capture was interrupted, so this is **not visual verification** of the raw
  desktop image. No claim about the captured frame is made.

### Exact final AppImage

- Portable Wine with headless gamescope launched successfully at **3840x2160**.
- A virtual Xbox 360 uinput pad navigated title/options, gearbox, and car-class
  screens using **A and the D-pad**. This verifies the Xidi menu mapping.
- Analog steering, RT/LT pedals, and a full driven stage were not exercised.
- No task-owned processes remained after cleanup.

The settings-window capture was also correct after the final-size Wine window
policy. That is UI evidence, not evidence of a full stage.

## Earlier controlled history

1. Phase 3A started `runtime\cmr4.exe` and then crashed; it lacked DXVK.
2. dgVoodoo2 2.87.6 still crashed with registry paths and forced D3D11. It is
   not shipped or used by the final package.
3. Fresh-prefix testing established the required install paths. The launcher
   now always writes `AUDIO_PATH`, `CD_PATH`, `INSTALL_PATH`, and `VIDEO_PATH`,
   and seeds language/adapter/depth/shader/FSAA/gamma/movie defaults only when
   missing.
4. dgVoodoo2 2.80 plus DXVK then reached the title and 3D attract demo after
   those paths were seeded.

A screenshot from another session was not attributable to the failed run and
is excluded from evidence.

## Final component and display policy

- Only the tested dgVoodoo2 2.80 `D3D9.dll` is shipped, with SHA-256
  `6f0eae6d0fbe836490b1aa3361304d2398fdb5d815a929e126b5ae7b13b16e47`.
  Provenance is in `packaging/mirror/README.md`; the archive now lives in
  the repository's `thirdparty` release. D3D8/D3DImm/DDraw are not
  installed, and the watermark is disabled.
- DXVK 3.1.1 x32 `d3d11.dll` and `dxgi.dll` install only under Wine/Proton.
- Default resolution is the largest exact 16:9 fit to the active landscape
  screen, capped at 3840x2160; unknown screens use 1920x1080. Explicit custom
  values persist. The widescreen fix follows the resolution (16:9 only).
- Raw Wine uses borderless dgVoodoo fullscreen. Native Windows and gamescope
  use normal fullscreen. A portrait primary monitor is avoided with dgVoodoo
  `FullScreenOutput`. Widescreen renders 4:3 and is stretched to 16:9;
  other modes keep their aspect with `stretched_ar`.
- Wine creates settings windows at final scaled size and seeds `UseEGL=N` only
  if missing. Native Windows keeps high-performance GPU preference.
- Linux exports both SDL background-event variables independently and keeps
  existing user choices.

## Unreleased changes awaiting a game check

Most items below were checked headless on 2026-11-02; results in
"headless real-game verification" at the top. What is still open there
is listed under "What a person still has to do".

Host tests and the Windows cross-build cover these; none has been exercised
in the game yet.

- **winebus `Map Controllers`** is now seeded only when absent (it was forced
  to 1 every launch). Check that a fresh prefix still drives with the pad, and
  that a prefix where it was set to 0 by hand keeps 0.
- **`launcher.cfg` writing** keeps comments and unknown lines, and command-line
  runs remember only `--game`. Check that Play in the window under Wine and on
  Windows still saves every picture value, and that `cmr4-play --play` after a
  window save keeps using the saved resolution for gamescope. Outside
  gamescope a first run with no saved resolution stores the one it picked;
  inside gamescope it stores none (a `--resolution` flag is never stored).
- **First run on a Steam Deck** now opens on the Steam Deck look (1280x800,
  widescreen off, 60 fps) instead of 4K (1280x720 widescreen). The look itself
  is unchanged; check that the window sees the Deck's 1280x800 screen in
  Desktop Mode.
- **`cmr4-play stop`** now also runs `wineserver -k` on the private prefix.
  Check with a running stage that the game, its wineserver and the AppImage
  exit cleanly and that the next start works.
- **Atomic writes on Windows** retry a denied rename 5 × 100 ms (antivirus
  holding the fresh patched `cmr4.exe`). Check a first launch on Windows with
  Defender active.
- **Folders that can't be canonicalized** (RAM disk, `subst`) now fall back
  to lexical normalisation. Check a game or runtime folder on such a drive on
  Windows.
- **Settings window with Wine's DPI at 144 and 192** (`winecfg` → Graphics)
  on a 4K screen: it must fit the screen at about 1.5x and be fully drawn;
  at 96 DPI it must still open at 1.5x.

### rea-launcher-sdk v0.2.0 pass (2026-11-02)

Most items below were checked headless on 2026-11-02; results in
"headless real-game verification" at the top. What is still open there
is listed under "What a person still has to do".

Host tests, the GUI tests (headless, host and Wine) and the Windows build
cover these; none has been run in the game yet.

- **Frame-rate cap and VSync have never been checked in the game.** Both
  only write dgVoodoo's `FPSLimit` / `ForceVerticalSync`. Check with an FPS
  overlay that 30/60/144 cap the game, that VSync removes tearing, and
  that a cap doesn't change car physics or the stage timer. Until then
  they stay as they were (recommendation to the owner in the pass report).
- **Widescreen follows the resolution.** A 16:9 resolution always applies
  the fix (rendering 4:3, stretched); 4:3/16:10/ultrawide and Original run
  unpatched. Check one 16:9 and one 16:10 stage; check that a v0.2.0
  `launcher.cfg` with `widescreen = off` and a 16:9 resolution now plays
  with the widescreen view.
- **Unknown builds.** With an exe the launcher doesn't know (any byte
  changed outside the fix), check that the window says so with the Report
  button and the log has the SHA-256. Since issue #5 such a build gets the
  widescreen fix where its signature occurs exactly once (the log names
  the offset); with the signature missing or repeated, the game starts with
  the game's own view and `ScalingMode = stretched_ar`.
- **The source exe already carrying the fix** (`60e0267b…`, the owner's
  earlier copies): the launcher now rebuilds the runtime exe from the
  identified pristine bytes each launch. Check that 16:9 still plays
  patched and Original unpatched from such a source.
- **`--look`** (original, widescreen, steam_deck) with `--no-window`.
- **Windows console:** `CMR4Launcher.exe --help` and `--check` from
  `cmd.exe` print in the terminal; a double-click with a bad
  `launcher.cfg` still shows a dialog.
- **Settings window:** the reworked Picture tab, the Widescreen look card
  and Ctrl+Tab between tabs were only tested headless; look at them once
  in a real window under Wine and on Windows (the screenshots in
  `docs/images/launcher-*.jpg` were retaken on 2026-11-02 from this build,
  headless: Xvfb at 3840x2160, Wine at 96 DPI, window at 1.5x).
- **`launcher.log`** starts afresh past 1 MiB (it never did before).

### rea-launcher-sdk v0.3.0 bump (2026-11-02)

Most items below were checked headless on 2026-11-02; results in
"headless real-game verification" at the top. What is still open there
is listed under "What a person still has to do".

Host tests, the Windows-target tests under Wine and the release build
cover these; none has been run with the game yet.

- **Linked with LLD.** GNU ld had left kernel32 imports of the exe
  unresolved; `check-imports.sh` now reports none. Start the packaged
  launcher once on Windows and once under Wine and play a stage.
- **Close hook from the SDK** (`rea_close_hook.dll`,
  `REA_CLOSE_HOOK=class=PC_CMR4;strategy=terminate`, replacing
  `cmr4close.dll`). Check every way of quitting with the real game,
  headless (`gamescope --backend headless`), and that nothing is left
  afterwards (no `cmr4.exe`, launcher, `wineserver` or gamescope):
  - Alt+F4 in a stage and in the menus;
  - the window's close / the compositor's close (Super+W), which Wine
    turns into `SC_CLOSE`;
  - the intro movies still play to the end and can be skipped without
    ending the game (they are closed with `WM_CLOSE`);
  - the game's own Quit;
  - `cmr4-play stop`, Ctrl+C / SIGTERM to `cmr4-play`, Steam's Stop, and
    closing gamescope.
- **One launcher at a time.** A second `CMR4Launcher.exe` while the
  settings window is open must bring that window forward and exit; while
  the game runs it must say the game is already running and not start a
  second copy. Check on Windows and under Wine (without `cmr4-play`, whose
  session lock covers Linux). The launcher has no stop path of its own
  (it waits for the game), so `Running::close_gracefully` is not used.

## Remaining unknowns

- **Native Windows:** startup, dgVoodoo-to-system-D3D11 behavior, native GPU
  preference, and clean exit are untested.
- **Driving coverage:** stick steering and analogue RT/LT pedals were driven
  in stages on 2026-11-02 with one 8BitDo pad; other pads and two-pad setups
  are untested.
- **Steam Deck / Proton:** no separate result beyond the verified Wine and
  AppImage paths.
- **Raw desktop visuals:** capture was interrupted; only no-crash and valid
  swapchain observations are established.
- **Protected retail media:** compatibility remains unknown. Older secondary
  reports indicate it may not run under Wine; there is no project result.
- **Executable variants:** only the owner's build (and its patched form)
  is identified. Its version resource says 1.0.0.0, but it was compiled
  on 12 May 2004 (`__DATE__` string "May 12 2004 16:52:47"), after the
  2 April 2004 retail release and a month before patch 1.01 (16-17 June
  2004), so it is most likely the 1.01 exe, which kept the 1.0.0.0
  version resource; see `RESEARCH.md`. The original retail exe and other
  regional or budget builds are unknown and run unpatched until reported.
- **Old-game trouble spots** surveyed in `RESEARCH.md` but not run: EAX
  without DSOAL, behaviour on focus loss, WMV intros on a Wine without
  GStreamer.

## Evidence for future reports

Record launcher/package version, OS/Wine/Proton version, GPU, game edition,
executable SHA-256 (never the executable), settings without personal paths,
observed results, and `launcher.log`. Associate screenshots and process
identity with the same owned session. Do not attach game assets or saves.
