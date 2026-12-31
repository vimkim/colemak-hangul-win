<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/hero-light.svg">
    <img src="./assets/readme/hero-light.svg" width="100%" alt="Colemak Hangul Win: Native Windows TSF IME in Rust for Colemak and Colemakp with Korean Dubeolsik">
  </picture>
</p>

<p align="center"><a href="./README.md">한국어</a> · <strong>English</strong></p>

Colemak Hangul Win combines Colemak or Colemakp English typing with Korean Dubeolsik in a single Windows input method. Press `Right Alt` (or the Hangul key) to switch between English and Korean in both 64-bit apps and 32-bit apps like KakaoTalk. There is no background daemon, no settings app, and your existing input methods stay untouched.

> [!TIP]
> **Using Linux?** Check out the companion project [vimkim/colemak-hangul-linux](https://github.com/vimkim/colemak-hangul-linux). It brings the same keymap and `Right Alt` Hangul switching to Ubuntu, Rocky Linux, Fedora, Arch Linux, and more with `fcitx5` or `kime`, installed cleanly under `$HOME` without touching system files.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/demo-dark.gif">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/demo-light.gif">
    <img src="./assets/readme/demo-light.gif" width="100%" alt="Colemakp Hangul demo: Korean Dubeolsik composition, inverted colemakp symbol ({) in Hangul mode, Right Alt toggle, and Colemakp English typing">
  </picture>
</p>

## Why this exists

Pairing Colemak with Korean Dubeolsik on Windows has always meant juggling workarounds. I used `colemakp` with MSKLC 1.4 and the Nalgaeset IME starting in 2015, until a Windows bug in December 2026 broke that setup and pushed me to build a native Windows TSF IME in Rust from scratch.

Unlike stacking the built-in Microsoft Korean IME with separate layouts, a single Korean input method switches directly between Colemak/Colemakp and KS X 5002 Dubeolsik with `Right Alt` (Han/Eng). `Ctrl`/`Alt` shortcuts keep working at Colemak positions even in Hangul mode, and everyday typing feels close to the default Windows Korean IME without complex configuration. This project is open source and maintained from daily Windows and Linux use; report bugs or suggest features in [GitHub Issues](https://github.com/vimkim/colemak-hangul-win/issues).

## Choose your options

Pick three simple options before installing:

1. **English layout**:
   - `Colemak`: standard Colemak with normal number and symbol positions.
   - `Colemakp`: Colemak with the shifted number row and `[ ]` keys inverted so you type `! @ # { }` without Shift and `1 2 3 [ ]` with Shift. The same rule applies in Hangul mode.
2. **`CapsLock` key**:
   - Leave untouched (`capslock-unmapped`): keeps `CapsLock` working as normal.
   - Map to Backspace (`capslock-to-backspace`): turns `CapsLock` into Backspace and moves Caps Lock toggling to `Shift+CapsLock`.
3. **Optional system-level layout (`COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"`)**:
   - **When you do not need it (default, no reboot)**: everyday typing in Chrome, KakaoTalk, Notepad, VS Code, and shortcuts like `Ctrl+C`/`Ctrl+V`/`Ctrl+F` work right away without touching system layout drivers.
   - **When you want it (1 reboot or sign-out)**: turn this on if you also want global Windows hotkeys such as `Win+Shift+S` and password fields to match Colemak positions. The installer backs up the original driver and restores it automatically on uninstall.

Pick a `COLEMAK_HANGUL_WIN_VARIANT` value from the table below. You can install multiple variants side by side and switch with `Win+Space`.

| `COLEMAK_HANGUL_WIN_VARIANT` | Windows display name | English layout | `CapsLock` behavior | Best for |
| --- | --- | --- | --- | --- |
| `colemakp-capslock-unmapped` | `Colemakp Hangul` | Colemakp | Untouched | Default choice: frequent symbol typing with normal `CapsLock` |
| `colemak-capslock-unmapped` | `Colemak Hangul` | Colemak | Untouched | Standard Colemak with normal numbers and symbols |
| `colemakp-capslock-to-backspace` | `Colemakp Hangul (Caps->Bksp)` | Colemakp | Backspace (`Shift+CapsLock` toggles Caps) | Frequent symbol typing plus `CapsLock` as Backspace |
| `colemak-capslock-to-backspace` | `Colemak Hangul (Caps->Bksp)` | Colemak | Backspace (`Shift+CapsLock` toggles Caps) | Standard Colemak plus `CapsLock` as Backspace |

## Install

You do not need Rust, Git, or any developer tools. Built-in Windows PowerShell is all you need.

1. Open **PowerShell** from the Start menu as a regular user. Windows will show one UAC prompt automatically when registering the input method.
2. Copy and paste **one** of the blocks below and press Enter.

   - **Default install** (`colemakp-capslock-unmapped`, no reboot):

     ```powershell
     irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
     ```

   - **Choose another variant** (replace the value with any row from the table above):

     ```powershell
     $env:COLEMAK_HANGUL_WIN_VARIANT = "colemak-capslock-to-backspace"
     irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
     ```

   - **Enable global hotkeys (`Win+Shift+S`) and password fields** (requires 1 reboot or sign-out):

     ```powershell
     $env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"
     irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
     ```

   To combine both options, set `$env:COLEMAK_HANGUL_WIN_VARIANT` and `$env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"` in the same window before running `irm ... | iex`.

3. Click **Yes** on the UAC prompt. The script downloads the prebuilt 64-bit and 32-bit DLLs from GitHub Releases, checks SHA-256 hashes, clears Mark-of-the-Web (`Unblock-File`), and registers them.
4. Switch to the new input method from the taskbar or with `Win+Space`.

> **Tip**: Apps that were already open (such as KakaoTalk or browsers) may not pick up a new or updated input method until you fully restart them or sign out of Windows once. Clicking KakaoTalk's `X` button only hides it to the system tray, so quit it from the tray icon and relaunch.

## Usage tips and uninstall

- **Everyday use**: press `Right Alt` (or the Hangul key) to toggle between English and Korean. The taskbar `A` / `가` indicator shows the active mode.
- **Cleaning up other input methods (optional)**: existing IMEs remain installed. Remove any you do not need from Windows Settings (`Time & language > Language & region > Korean > Options`), or run `just ime-prune` from a cloned repo.
- **`Right Alt` not toggling on LG Gram or Korean laptops**: see the step-by-step diagnosis in [`docs/troubleshooting-right-alt.md`](./docs/troubleshooting-right-alt.md) (in Korean).
- **Block/box instead of a dotted underline in Windows 11 Notepad**: this is expected. The IME keeps an interim character selection (`fInterimChar`) enabled so final consonant (batchim) composition stays reliable in 32-bit apps like KakaoTalk, and Notepad renders that state as a block.

To uninstall every variant without cloning the repository, run these two lines in PowerShell (pass `-Variant <name>` instead of `-All` to remove a single variant). If you opted into the base layout, uninstalling restores the backed-up driver automatically and needs one reboot or sign-out.

```powershell
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/uninstall.ps1 -OutFile "$env:TEMP\colemak-uninstall.ps1"
powershell -NoProfile -ExecutionPolicy Bypass -File "$env:TEMP\colemak-uninstall.ps1" -All
```

For an emergency rollback of `LayerDriver KOR`, run this in an elevated PowerShell and reboot:

```powershell
Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters' -Name 'LayerDriver KOR' -Value 'kbd103.dll'
```

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/how-it-works-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/how-it-works-light.svg">
    <img src="./assets/readme/how-it-works-light.svg" width="100%" alt="Architecture dataflow from spec/colemakp.json through colemak-hangul-win-core and colemak-hangul-win-tsf into four immutable Windows TSF DLL variants">
  </picture>
</p>

The architecture has three layers. `colemak-hangul-win-core` generates the 47-key ANSI-104 mappings and 17-key Colemak `VK_*`/scancode shortcut bijection from [`spec/colemakp.json`](./spec/colemakp.json) at build time, running the Dubeolsik automata, the 13-key `colemakp` Shift-swap rule in Hangul mode (`` `1234567890 `` + `[ ]`), atomic composing-`Space` commit, and `Right Alt` tap/chord logic. `colemak-hangul-win-tsf` wraps that engine into an x64 and 32-bit (WOW64) COM `rlib` with `ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfDisplayAttributeProvider`, `ITfEditSession` (`fInterimChar` selection and `Ok(TF_E_SYNCHRONOUS)` async retry for KakaoTalk and CUAS hosts), a thread-local `WH_GETMESSAGE` hook for `Ctrl+*`/`Alt+*` shortcuts, and a taskbar `A`/`가` `ITfLangBarItemButton`.

When `-InstallBaseLayout` is enabled, the installer swaps `LayerDriver KOR` to a native KBD DLL from `kbd/`. It auto-detects the `103` / `101a` (101-key Type 1) / `101b` (101-key Type 2) ABI from `OriginalLayerDriverKOR` -> `LayerDriver KOR` -> `OverrideKeyboardSubtype` to preserve Hangul/Hanja keys, and restores `00000412\Layout File` to `KBDKOR.DLL` (after backing up any override). See [`docs/windows-architecture.md`](./docs/windows-architecture.md) for full Windows 11 compatibility notes (in Korean).

## Development and building from source

### Variant crate and DLL mapping

| Crate | TSF DLL (x64 / x86) | Optional kernel KBD DLL | Windows display name |
| --- | --- | --- | --- |
| `colemakp-capslock-unmapped` | `colemakp_capslock_unmapped.dll` | `colemakp_kr_kbd.dll` | `Colemakp Hangul` |
| `colemak-capslock-unmapped` | `colemak_capslock_unmapped.dll` | `colemak_kr_kbd.dll` | `Colemak Hangul` |
| `colemakp-capslock-to-backspace` | `colemakp_capslock_to_backspace.dll` | `colemakp_caps_kr_kbd.dll` | `Colemakp Hangul (Caps->Bksp)` |
| `colemak-capslock-to-backspace` | `colemak_capslock_to_backspace.dll` | `colemak_caps_kr_kbd.dll` | `Colemak Hangul (Caps->Bksp)` |

### Build prerequisites

- Rust **MSRV `1.88+`** (`edition = "2024"`)
- `rustup target add i686-pc-windows-msvc` for 32-bit WOW64 DLLs
- Visual Studio Build Tools (MSVC x64/x86) and Python 3.10+ for building or verifying native KBD DLLs under `kbd/`

### Install, uninstall, and release `just` recipes

```sh
just install-remote-bin
just install-remote-with-base-layout
just install
just install-with-base-layout
just uninstall
just uninstall-all
just ime-prune
```

Per-variant recipes (such as `just install-remote-colemakp_capslock_unmapped`, `just install-colemakp_capslock_unmapped`, or `just uninstall-colemak_capslock_to_backspace`) and release recipes (`just gh-release-dry-run`, `just gh-release`, `just gh-release-local`) are listed under `just --choose`.

### Key installer flags

- Shared by `scripts/install-release.ps1` and `scripts/install.ps1`: `-Variant <name>`, `-InstallBaseLayout`, `-BaseLayoutType <auto|103|101a|101b>`, `-SkipWow64`
- `scripts/install-release.ps1` only: `-DryRun`, `-Tag <tag>` (also supports env vars `COLEMAK_HANGUL_WIN_VARIANT`, `COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT`, `COLEMAK_HANGUL_WIN_BASE_LAYOUT_TYPE`, `COLEMAK_HANGUL_WIN_TAG`)

### Tests, lints, and simulation

```sh
just --choose
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo run -p colemak-hangul-win-cli -- simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK
```

Pass `--capslock-to-backspace` to `simulate` for the CapsLock-to-Backspace variants, or inspect any layout with `keymap --profile <qwerty|colemak|colemakp>`.

Check, build, and verify the native kernel KBD DLLs:

```powershell
python kbd/generate_kbd.py --check
pwsh -NoLogo -NoProfile -File kbd/build_kbd.ps1
python kbd/verify_kbd.py
```

### Verification summary

- `colemak-hangul-win-core`: `26 passed`
- `colemak-hangul-win-tsf`: `10 passed`
- CLI simulation (`simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK`): `한글!{fe`
- TSF DLL PE exports (4 variants x x64/x86 = 8 DLLs): `DllCanUnloadNow`, `DllGetClassObject`, `DllMain`, `DllRegisterServer`, `DllUnregisterServer`
- `kbd/verify_kbd.py`: verifies PE native flags, `KBDTABLES`, and `KBDNLSTABLES` for the 4 x64 and 4 wow64 `103` DLLs (`101a`/`101b` generated sources also live in `kbd/src/`)

### Directory layout

```text
spec/
  colemakp.json                          # Vendored SSOT v1.0.0 (47 keys)
crates/
  colemak-hangul-win-core/               # Zero-runtime-dep keymaps, Dubeolsik automata, InputEngine
  colemak-hangul-win-tsf/                # Shared TSF COM rlib + A/가 Language Bar + export macro
  colemak-hangul-win-cli/                # Terminal keymap inspector and typing simulator
  variants/
    colemakp-capslock-unmapped/          # Primary target -> colemakp_capslock_unmapped.dll
    colemak-capslock-unmapped/           # -> colemak_capslock_unmapped.dll
    colemakp-capslock-to-backspace/      # -> colemakp_capslock_to_backspace.dll
    colemak-capslock-to-backspace/       # -> colemak_capslock_to_backspace.dll
kbd/
  generate_kbd.py                        # Generate kbd103/101a/101b 0412 KBD C sources
  build_kbd.ps1                          # Build x64 and wow64 native KBD DLLs via MSVC
  verify_kbd.py                          # Verify PE native flags, KBDTABLES, and KBDNLSTABLES
  src/                                   # Generated C sources, header, and .def
docs/
  windows-architecture.md                # x64/WOW64, CUAS Hangul, and LayerDriver KOR deep dive
  troubleshooting-right-alt.md           # LG Gram / Korean laptop Right Alt troubleshooting
.github/workflows/
  ci.yml                                 # Windows test, clippy, KBD & x64/x86 release build, PE checks
  release.yml                            # Tag-triggered Windows release workflow (35 assets)
scripts/
  install.ps1                            # Local build-and-register helper (opt-in -InstallBaseLayout)
  install-release.ps1                    # Zero-build GitHub Release installer (SHA-256 + Unblock-File)
  release.ps1                            # Hybrid release helper (CI tag push or local gh upload)
  uninstall.ps1                          # Unregister, remove DLLs, and restore LayerDriver KOR
  ime-prune.ps1                          # Prune other IMEs and flush ghost layouts
  generate-demo-gif.mjs                  # Generate light/dark README demo GIFs from spec & CLI
assets/readme/                           # Light/dark Pure SVGs, demo GIFs, and diagram source
```

### Related projects

- Layout specification SSOT and global English-only Windows/Linux implementations (no Right-Alt Hangul toggle): [vimkim/colemakp](https://github.com/vimkim/colemakp)
- Linux Korean sibling implementation: [vimkim/colemak-hangul-linux](https://github.com/vimkim/colemak-hangul-linux)
- Architecture and Windows IME survey: [Windows에서 커스텀 영문 자판(Colemak / Colemakp)과 한글 두벌식 병행 서베이](https://github.com/vimkim/my-docs/blob/main/workflow-tools/2026-12-29-windows-colemak-korean-ime-survey.md)
