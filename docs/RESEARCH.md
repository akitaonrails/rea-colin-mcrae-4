# CMR04 research and component rationale

## Community projects

What the community already made for CMR04, and what the launcher does with
it (surveyed 2026-11-02; PCGamingWiki read through Wayback snapshots).

| Project | What it fixes | Licence | Maintained | Decision |
|---|---|---|---|---|
| AuToMaNiAk005's 16:9 widescreen fix ("16:9 Low") | Hor+ 16:9 view: one camera constant in `cmr4.exe` | none stated (a hex edit) | no (2000s fix) | **Reimplemented as data**: the same one-byte change is our `edition::WIDESCREEN` patch set, applied only to identified builds; credited |
| Registry widescreen (PCGW) | Sets Width/Height to a 16:9 mode: Vert- (crops the view) | — (a setting) | — | Used for every non-16:9 shape (the game's own view); the launcher writes Width/Height |
| dgVoodoo2 (Dege) | D3D9 → D3D11 wrapper: forced output size, scaling, fps cap, vsync, monitor | no licence text | yes, but 2.80 archive gone; 2.87.6 crashed CMR04 | **Bundled 2.80 `D3D9.dll`** from our `thirdparty` release (owner exception) |
| DXVK | D3D11 → Vulkan under Wine/Proton | zlib | yes | **Bundled** 3.1.1 x32, Wine only |
| Xidi | DirectInput from XInput pads with a custom mapping | BSD-3-Clause | yes | **Bundled** 5.0.0 (`dinput8.dll` + `Xidi.32.dll`) with the `CMR04Gamepad` mapping |
| DSOAL (+ OpenAL Soft) | DirectSound3D/EAX through OpenAL | LGPL-2.1+ | yes | **Kept when the player installed it** (runtime keeps any `.dll`; `dsound=n,b`); not bundled: the game works without it, and bundling an LGPL HRTF setup is a separate decision for the owner |
| PCGW "force feedback restore module" | XInput rumble | unknown | unknown | Not used: Xidi covers input; rumble untested |
| PCGW FOV camera hack | Wider in-car FOV | unknown | no | Not used: changes the look beyond Original/widescreen; no request |

## Editions

Builds are identified by SHA-256 (`src/edition.rs`); the widescreen patch
set applies only to known builds and is verified against its result hash.

| Build | Size | SHA-256 | Widescreen fix |
|---|---|---|---|
| `cmr4.exe` 1.0.0.0 (FileVersion), as installed | 3,756,032 | `7dca9f4cab16bc1a98df8871f3d20aec4cd931a818ea0899db86c83c1f712b41` | applied → `60e0267b…c0b2` |
| the same with the community fix already applied | 3,756,032 | `60e0267bebb5894aa4e2f2b791ca9e338c9469433c9b9192c5772174c1bcc0b2` | accepted as it is; turned back for other shapes |
| `cmr4.exe` Czech retail DVD re-release ([#3](https://github.com/akitaonrails/rea-colin-mcrae-4/issues/3)) | 7,290,880 | `9da6d7dc272c9899eb316fdd3d095f8e629a5b2163f29eddc6adee4cfe26e6ac` | verified identical at `0x077826` (`24 c7 44 24 04 00 00 80 3f e8 60 02 0a 00`); applied |

PCGamingWiki says the community fix needs the 1.01 patch, while this
build's version resource reads 1.0.0.0 (FileVersion and ProductVersion,
fixed and string tables). The version resource doesn't settle it: the
exe's compiler date string reads "May 12 2004 16:52:47", after the PC
retail release (2 April 2004 in Europe) and about a month before
Codemasters released patch 1.01 (16-17 June 2004, a 3.3 MB multiplayer
fix). A disc exe can't carry a build date six weeks after release, so
this is almost certainly the 1.01 exe, which left the version resource at
1.0.0.0. The PE header's timestamp and checksum are zero, so they don't
help. Not proven against an unpatched retail exe (none at hand); the
widescreen site (`04 00 00 80 3F E8`) occurs exactly once in it, at
`0x77826`. Any other build gets the fix only where the 12-byte signature
`83 EC 24 C7 44 24 04 00 00 80 3F E8` (`sub esp,24h; mov dword [esp+4],
1.0f; call`, the camera setup function's start at `0x77820`) and its
patched form (`… 00 00 40 3F E8`) together occur exactly once, and that
match lies inside an executable section of a 32-bit PE image (STANDARDS
rule 7: identified by a byte signature that matches exactly once, the
digest logged; the original bytes are the signature itself, so they are
checked before the one byte is written). Without that the build is played
unpatched, with the game's own view. Either way the player is asked to
report its SHA-256 (issue form "Unknown edition"; issue #5, a German
retail DVD 1.01 we have no copy of).

Checked 2026-12-14 on every real build on the development machine (copies,
the game folder only read): 1.0.0.0 (`7dca9f4c…1b41`) has the signature
once, at `0x77820` in `.text`, and no patched form; its widescreen build
(`60e0267b…c0b2`) has the patched form once at the same place and no
original. The search alone turns one into the other byte for byte, and a
copy of 1.0.0.0 with one padding byte changed (so its SHA-256 is unknown)
gets exactly the bytes the SHA-256 path gives, both ways (ignored tests
`the_signature_is_unique_in_the_real_build`,
`an_altered_real_build_takes_the_signature_path_to_the_same_bytes`). The
Czech DVD (issue #3) is in the SHA-256 table; its recorded bytes from
`0x77822` match 10 of the signature's 12 bytes (the first two weren't
recorded). The German 1.01 build of issue #5 was not available, so whether
its camera code still has this signature is not known here.

The patch table (from `patch::describe`):

| File offset | Original | Patched | Note |
|---|---|---|---|
| `0x00077826` | `04 00 00 80 3F E8` | `04 00 00 40 3F E8` | camera horizontal factor 1.0 → 0.75 (16:9 Low) |

## Established recipe and executable boundary

The launcher uses the tested CMR04 setup rather than generic CMR1 options:

- `cmr4.exe` is PE32. The widescreen fix changes one camera constant
  (`04 00 00 80 3f e8` → `04 00 00 40 3f e8` at file offset 0x077826),
  only in the private runtime and only on an identified build.
- **What the patch does** (function at 0x477820): every camera gets two
  numbers, a horizontal factor (the patched constant, 1.0 → 0.75) and the
  render's width/height. The 3D projection scales horizontally by the first
  and vertically by the second, so the patch is correct for a **4:3 render
  stretched to 16:9**. Rendering 16:9 natively applies the 16:9 correction
  twice and squeezes the view by 0.75. With widescreen on, the launcher
  therefore writes a 4:3 game mode (height × 4/3, e.g. 2880x2160) and has
  dgVoodoo force the 16:9 output with `ScalingMode = stretched`. Measured on a
  car's rear in the same scene: width/height 0.88 before, 1.21 after (×1.37,
  expected 1/0.75 = 1.33).
- The HUD is drawn on a fixed 640x480 grid (main loop scales by width/640 and
  height/480), so it always fills the screen and looks slightly wide at 16:9.
  Correcting it would need a second code patch; not done.
- Width and Height are written every launch. The fix applies exactly when
  the resolution is 16:9 (there is no separate switch since 0.3.0: it only
  ever worked with 16:9); Original, 4:3, 16:10 and ultrawide run the
  unpatched game, which keeps correct proportions at any aspect (Vert-).
- The default is the largest exact 16:9 mode fitting the chosen monitor,
  capped at 3840x2160. Unknown screens use 1920x1080.
- CMR04 requires install path strings and first-run defaults in its 32-bit
  registry key. They are seeded without exposing language/graphics options.
- **Monitor:** the game sizes its window from the primary display and dgVoodoo
  presents on the adapter's default output. A portrait primary monitor (seen:
  Wine `DISPLAY1` 2160x3840) produced a full-width strip (9/16)² of the screen
  height. `display::choose` keeps a landscape primary, otherwise passes the
  largest landscape monitor as dgVoodoo `FullScreenOutput` (1-based,
  enumeration order). Raw Wine still uses `FullscreenAttributes = fake`
  (borderless); gamescope and native Windows use normal fullscreen.
- **Closing:** the window procedure (0x501EF0) returns 0 for `WM_CLOSE` and
  swallows Alt-key presses other than Tab/Enter; the main loop (0x503000)
  ignores `WM_QUIT`. The SDK's `rea_close_hook.dll`
  (`REA_CLOSE_HOOK=class=PC_CMR4;strategy=terminate`; CMR4's own
  `cmr4close.dll` until 0.3.0) puts a `WH_GETMESSAGE` hook on the game's
  main thread that ends the process on `SC_CLOSE` or Alt+F4 aimed at the
  `PC_CMR4` window. Plain `WM_CLOSE` is ignored because the intro movie's
  window receives one on the same thread. Since 0.4.2 the DLL is in the
  private copy's `cmr4.exe` imports (`rea_close_hook::import_into`, a new
  `.reahook` section) and installs the hook itself
  (`REA_CLOSE_HOOK_ATTACH=1`); until then the launcher installed it from
  outside, which antivirus heuristics take for a keylogger.
- **Gamepad:** CMR04 reads a DirectInput joystick, requests X/Y/Z/RX/RY/RZ, a
  hat and buttons, and sets every axis to 0..255. Analogue pedals use one axis
  for accelerate and brake. Xidi's `CMR04Gamepad` keeps StandardGamepad's
  layout (stick X, hat, buttons 1–12), puts RT/LT on that pedal axis (Y, shown
  as "Z axis" in the game's menu), ignores the left stick's Y, and maps no
  keyboard keys. The earlier keyboard-only mapping hid the pad's axes from the
  game. Without Xidi, Wine's own pad worked for buttons and hat but its axes
  did not drive in our tests.
- **Profile (`OPTIONS`, 987,056 bytes, no checksum):** see `src/profile.rs`.
  Player 1's input device type is at 0xA71AC (0 keyboard, 2 controller); the
  controller block at 0x4AA4 holds steering/pedal modes, button bindings, the
  pedal axis, the pad's USB product/vendor IDs (0x4B18) and axis tuning
  (0x4BE0); players 2–4 repeat it every 0x29C40 bytes. The game picks the pad
  whose IDs match at startup. A factory profile that the launcher filled in
  matched, byte for byte, the file the game saved after the same setup by hand,
  and drove a stage without opening Options.

References:

- [PCGamingWiki: Colin McRae Rally 04](https://www.pcgamingwiki.com/wiki/Colin_McRae_Rally_04)
- [Xidi](https://github.com/samuelgr/Xidi)
- [dgVoodoo2 official project](https://dege.freeweb.hu/dgVoodoo2/dgVoodoo2/)
- [Dege's official dgVoodoo2 repository](https://github.com/dege-diosg/dgVoodoo2)
- [DXVK](https://github.com/doitsujin/dxvk)

The in-game Advanced Graphics menu rewrote the tested resolution and hung;
users are advised to avoid it. A 1920x1440 fallback also failed in the recipe
and is not presented as known-good.

## Controlled runtime evidence

The exact sequence that determined the final policy:

1. dgVoodoo2 2.87.6 crashed even after required registry paths were present
   and D3D11 was forced. It is not used anywhere in the final package.
2. Fresh-prefix testing showed that CMR04 also needed `AUDIO_PATH`, `CD_PATH`,
   `INSTALL_PATH`, and `VIDEO_PATH` pointed at the private runtime. The
   launcher now always writes those paths and seeds game defaults only if
   missing, preserving player choices thereafter. (2026-11-09, launcher 0.5.1: `cmr4.exe` contains only the
   `INSTALL_PATH` name of those four, and with only `INSTALL_PATH` the game
   reaches its menu; the other three, and the graphics defaults, were never
   read. See `RUNTIME_NOTES.md`.)
3. dgVoodoo2 2.80 plus DXVK reached CMR04's title and 3D attract demo at 4K
   after those paths were seeded. The measured swapchain was 3840x2160.
4. The exact final package copied 1661 files on its first launch and zero on
   its second. It reached the 4K title/main menu on an RTX 5090 without a
   watermark, and source executable/settings hashes remained unchanged.
5. Settings-window capture was correct after final-size creation under Wine.
6. The exact AppImage reached 4K title/options, gearbox, and car-class screens
   with a virtual Xbox pad using A and the D-pad, verifying Xidi menu input.
   Analog steering/pedals and a full stage were not exercised.
7. Raw desktop Wine did not crash and had a valid swapchain, but its capture
   was interrupted and is not visual verification. Native Windows, a full
   stage, separate Proton/Deck, and protected retail media remain unknown.

A screenshot from another session was not attributable to the failed run and
was excluded from evidence.

## Old-game trouble spots

Desk research and reading the executable's imports and strings; nothing
here was run in the game for this survey. Checks still to do are in
`RUNTIME_NOTES.md`.

- **Timers and frame pacing:** the game times frames with
  `QueryPerformanceCounter` (imported), which is stable on modern CPUs.
  The only frame-rate tools are dgVoodoo's `FPSLimit` and
  `ForceVerticalSync` (the `fps_limit` and `vsync` options); their effect
  on pacing and physics has **not been checked in the game**.
- **Multi-core:** `cmr4.exe` imports `SetProcessAffinityMask` and links
  Intel's OpenMP runtime (`__kmp_runtime_initialize`), so it manages its
  own threads/affinity. No multi-core problem was seen in the Wine runs;
  the launcher sets no affinity.
- **DirectSound3D / EAX:** the game uses DirectSound and ships EAX reverb
  presets (`EAX_%i`, `Data/Textures/EAXSB.big`). Wine's and modern
  Windows' DirectSound have no EAX, so EAX effects need DSOAL. The launcher
  keeps a player's own DSOAL `dsound.dll` (and `dsoal-aldrv.dll`) in the
  runtime and prefers native `dsound` under Wine; it does not bundle DSOAL.
- **CD audio:** none known; the game needs only `CD_PATH` in the registry,
  which the launcher points at the runtime. No disc check was met with the
  tested build.
- **Intro videos:** 20 WMV files in `Data/Videos`. They played under Wine
  11 (the close hook had to ignore the intro window's `WM_CLOSE`); native
  Windows plays WMV itself. A Wine build without GStreamer's WMV support
  would skip them; not seen.
- **Resolution and aspect tables:** the game takes any Width/Height from
  the registry; dgVoodoo enumerates the forced mode
  (`ExtraEnumeratedResolutions`). The in-game Advanced Graphics menu
  rewrote the resolution and hung (avoid it).
- **Focus loss:** under raw Wine the game runs borderless
  (`FullscreenAttributes = fake`), so Alt+Tab doesn't change modes. What
  the game does when it loses focus (pause, audio) was not checked.

## Installers

A player who has the game's installer instead of an installed game points
the launcher at the installer's folder. The launcher never runs it: it
reads it with the bundled innoextract 1.9 (`components/innoextract.exe`,
pinned in `packaging/components.pins`) into `<runtime>-game`, checks the
result is a `cmr4.exe` it knows, and plays from there
(`src/source.rs`, `rea_launcher::installer`, sdk
`docs/playbooks/installers.md`).

**Owner decision (2026-11-09):** support Magipack's repack, the owner's
copy. Repacks are third-party builds of the game; this one is supported
because the owner chose to, and its unpacked game was checked against an
installed copy file by file (below). It carries no DRM change the
launcher relies on: its `cmr4.exe` is the same 1.0.0.0 (1.01) build as
the installed copy.

| | Magipack repack ("Colin McRae Rally 04", EN/FR/DE/ES/IT) |
|---|---|
| Setup program | `Colin McRae Rally 04_Repack_Setup.exe`, 651 KB, SHA-256 `05ad4eb2d39672b1856413a74fb937d6fec9ebbd8dc09a3437ee3d2e89b9a96c` |
| Data parts (exact sizes) | `…_Setup-1.bin` 735,348,224; `…_Setup-2.bin` 736,000,000; `…_Setup-3.bin` 461,475,044 |
| Inno Setup | setup data 5.4.2 (unicode), one language (English), not passworded (`innoextract --info`) |
| Repack notes | "Patch v1.01", optional dgVoodoo widescreen, an optional Peugeot 206 OMV livery (off by default), advanced particles, EAX on Windows 7+ |
| Unpacked `app/` | 2,675,404,801 bytes as innoextract lists it; 2,671,281,536 after the lists below |
| `cmr4.exe` | `7dca9f4c…1b41`, the known 1.0.0.0 build |
| `prefer` | `base`: the optional livery (component `base\p206`) installs `Data/Cars/P206/p206.big` and `Data/Cars/P206/Two_play/p206.big` too (innoextract marks the default ones "overwritten"); the default install keeps `base`'s copies, 3,641,344 and 772,096 bytes |
| `drop` | `D3D9.dll`, `dgVoodoo.conf`, `dgVoodooCpl.exe`: the repack's own dgVoodoo setup. Kept, the launcher would treat the DLL as the player's own and never replace it with the tested 2.80 one |

**Verification (2026-11-09).** The repack (read-only) was unpacked through
the launcher's own code path, `unpack::run` with the pinned Windows
innoextract.exe, under `sdk/scripts/wine-test` (Wine 11.21, headless,
`CMR4_REAL_*` opt-in test `unpack::tests::the_owners_repack_unpacks_into_a_known_game`)
into `.work/inst/CMR4-game`: 89.5 s for the unpack and a second start
(which only re-checked the game). The launcher kept
`Data/Cars/P206/p206.big#base` and `Data/Cars/P206/Two_play/p206.big#base`
(3,641,344 and 772,096 bytes) and removed the three dgVoodoo files.
`diff -r` against the owner's installed copy
(`…/games/Colin-McRae-Rally-04`): **every file identical**; the only
differences are files the game writes while playing, present only in the
installed copy (`OPTIONS`, `CHAMPIONSHIP_SLOT_1`, `BESTTIMES_GHOSTS`,
`netopts`, `SpecSelection.bin`), and the launcher's `.rea-unpacked` marker.
The repack's DSOAL files (`dsound.dll`, `dsoal-aldrv.dll`, `alsoft.ini`) are
the installed copy's too, and stay (the player's own DLLs). The unpack
output was deleted afterwards.

Any other Inno Setup installer is left alone and reported with its
SHA-256; discs and other installers are installed the usual way.

## Compatibility pins and the hosted archive

`packaging/components.pins` records official downloads. Archives are cached,
SHA-256 checked, and exact members are installed. No compatibility binary is
taken from the installed Codemasters game.

### dgVoodoo2 2.80

The official v2.8 release has only the unrelated dgVoodoo API archive; the
full 2.80 binary distribution is unavailable from Dege. The documented
exception is `dgVoodoo2_80.zip` in this repository's `thirdparty` release
(pin `dgvoodoo`; until 2026-11-02 it was committed under
`packaging/mirror/`), containing only the tested third-party
`MS/x86/D3D9.dll` and no game data:

- DLL SHA-256: `6f0eae6d0fbe836490b1aa3361304d2398fdb5d815a929e126b5ae7b13b16e47`
- ZIP SHA-256: `cec7e2c8eeaec0065cc8f41d8e0f176ae28d55074c4295ce3670589dc9f29d30`
- Provenance and official links: `packaging/mirror/README.md`

CMR04 imports D3D9 and the working test needs only this dgVoodoo DLL. Unused
D3D8.dll, D3DImm.dll, and DDraw.dll are not packaged or installed. The
configuration disables the dgVoodoo watermark.

### Xidi 5.0.0

- URL: <https://github.com/samuelgr/Xidi/releases/download/v5.0.0/Xidi-v5.0.0.zip>
- SHA-256: `41b6d23692d7e8043deef032ae5e619ee96aaef1586f58e4a541d4c15429b8cd`
- Payload: `Xidi-v5.0.0/Win32/dinput8.dll` and `Win32/Xidi.32.dll` (the
  wrapper loads its main binary from beside the game) plus license notices.
  Both import the 32-bit VC++ runtime DLLs bundled beside them.

Adopted on 2026-11-09 (#1) after the CMR3 launcher ran it in its game and
a headless CMR04 run showed the same pad layout as 4.3.1
(`docs/RUNTIME_NOTES.md`). Xidi 5 rejects the `[Import]` section 4.3.1
used, so `Xidi.ini` has none. Until then, 4.3.1 (SHA-256
`78120f44…17ff`) was bundled.

### DXVK 3.1.1

- URL: <https://github.com/doitsujin/dxvk/releases/download/v3.1.1/dxvk-3.1.1.tar.gz>
- SHA-256: `40565b4a724aadc4433fa4e010b4b23916d9b1f1baeee64e17186db94f54e608`
- Payloads: `dxvk-3.1.1/x32/d3d11.dll` and `dxgi.dll`, only under Wine/Proton.
- License: zlib/libpng from the official v3.1.1 repository.

Native Windows does not require or install DXVK and retains dgVoodoo to system
D3D11. Ownership/source-byte conflict checks apply to every wrapper.

## Display and Linux details

CMR3's measured Wine results showed exclusive fullscreen selecting a portrait
monitor and cropping output, while borderless or gamescope worked. CMR04 uses
`FullscreenAttributes=fake` only for raw Wine. Borderless alone was not enough
for CMR04: with a portrait primary monitor the picture was still fitted to it,
so the launcher also sets dgVoodoo's `FullScreenOutput` (see above). Under
gamescope there is a single output and the default is kept.
`GAMESCOPE_WAYLAND_DISPLAY` selects context without adding a user option.

Wine's settings window seeds `UseEGL=N` only if absent and is created at its
final scaled size. Linux passes both SDL controller and joystick background
event variables independently, preserving existing user values.

## Wheels

Community fixes first: none exists for a modern wheel in CMR04 (searched
2026-11-13: PCGamingWiki, GitHub, mod sites). The PCGW "force feedback
restore module" is a Xidi ini for pad rumble. So the wheel goes through
rea-launcher-sdk's in-game DirectInput layer (`rea-launcher-dinput`), and
the launcher seeds the game's controls for its fixed virtual wheel.

What the game does (static analysis of `cmr4.exe` `7dca9f4c…`, shared with
CMR3 and CMR2005; V = seen in the binary):

- `EnumDevices(DI8DEVCLASS_GAMECTRL, ATTACHEDONLY)` opens every controller
  with no filter, sets every axis to `DIPROP_RANGE` 0..255 by object ID
  (0x533633), and numbers controls as buttons, two codes per hat, then the
  axes in `EnumObjects` order (0x533940). The virtual wheel (32 buttons,
  one hat, X/Y/Z/Rz) is therefore 34/35/36/37 for steering, combined
  pedals, throttle and brake (V).
- Force feedback runs only if `GetProperty(DIPROP_FFGAIN)` succeeds (V);
  the layer answers it.
- One controller per player; no steering lock setting anywhere (V).

`OPTIONS` (987,056 bytes, no checksum): one 0x2520-byte record per
player and controller slot at `0x64 + player*0x29C40 + slot*0x2520`
(0x41F1F0); slots 0 keyboard, 1 mouse, then controllers in `EnumDevices`
order (0x533CC6). With the virtual wheel listed first it is slot 2
(0x4AA4) and the pad slot 3 (0x6FC4). `0xA71AC + 4*player` is the
player's **slot number** (0x4B4E0B), not a device type. On load a record
whose `+0x74` PID / `+0x78` VID don't match the device in its slot is
reset to that device's defaults (0x4B4E30, 0x4FBF30), so the player's
tweaks for another device are lost; hence the launcher's stash of
records by device. The wheel seed (`src/profile.rs`, `wheel_record`):
flags `0x13` (attached, force feedback on, strength step 4: full; the
layer applies the player's strength, V 0x457BC7), analogue steering and
pedals (`+1` = 0), the game's driving defaults with accelerate on Z (36)
and brake on Rz (37), tunings without deadzone for steering (action 7)
and the pedals (9, 10) (semantics at 0x532BB0), autocentre off
(`+0x251C` = 1, 0x457660). The research notes with every offset are the
SDK's `.work/wheels/seed-cmr4.md`.

See [RUNTIME_NOTES.md](RUNTIME_NOTES.md) for remaining verification.
