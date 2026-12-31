<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/hero-light.svg">
    <img src="./assets/readme/hero-light.svg" width="100%" alt="Colemak Hangul Win: Native Windows TSF IME in Rust for Colemak and Colemakp with Korean Dubeolsik">
  </picture>
</p>

<p align="center"><a href="./README.md">한국어</a> · <strong>English</strong></p>

Colemak Hangul Win is a native Windows TSF (Text Services Framework) IME written in Rust. It pairs Colemak or Colemakp English layouts with KS X 5002 Korean Dubeolsik input and `Right Alt` / Hangul-key switching across both 64-bit and 32-bit (WOW64) apps. It ships four immutable DLL variants so users install only what they want with no settings UI or cross-process state sync.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/demo-dark.gif">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/demo-light.gif">
    <img src="./assets/readme/demo-light.gif" width="100%" alt="Colemakp Hangul demo: Korean Dubeolsik composition, inverted colemakp symbol ({) in Hangul mode, Right Alt toggle, and Colemakp English typing">
  </picture>
</p>

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/how-it-works-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/how-it-works-light.svg">
    <img src="./assets/readme/how-it-works-light.svg" width="100%" alt="Architecture dataflow from spec/colemakp.json through colemak-hangul-win-core and colemak-hangul-win-tsf into four immutable Windows TSF DLL variants">
  </picture>
</p>

The architecture has three layers. `colemak-hangul-win-core` generates all 47 ANSI-104 key mappings and the 17-key Colemak `VK_*`/scancode shortcut bijection from [`spec/colemakp.json`](./spec/colemakp.json) at build time, running the Dubeolsik automata, the 13-key `colemakp` Shift-swap consistency in Hangul mode (`` `1234567890 `` + `[ ]`), atomic composing-`Space` commit, and `Right Alt` tap/chord logic. `colemak-hangul-win-tsf` wraps that engine as a shared x64 and 32-bit (WOW64) COM `rlib` with `ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfDisplayAttributeProvider`, `ITfEditSession` (`fInterimChar` selection and `Ok(TF_E_SYNCHRONOUS)` async retry for KakaoTalk and CUAS hosts), a thread-local `WH_GETMESSAGE` hook for `Ctrl+*`/`Alt+*` shortcuts, and a taskbar `A`/`가` `ITfLangBarItemButton`. For OS-global hotkeys (`Win+Shift+S`, `Win+E`) and password fields (`ES_PASSWORD`), an opt-in installer flag swaps `LayerDriver KOR` to a `kbd103.dll`-compatible native layout DLL from `kbd/`.

Hangul composition exposes underline attributes via `ITfDisplayAttributeProvider`, while keeping `fInterimChar` enabled for KakaoTalk and CUAS compatibility, so RichEdit hosts such as Windows 11 Notepad may show an interim box instead of an underline. See [`docs/windows-architecture.md`](./docs/windows-architecture.md) for the full Windows 11 compatibility notes (in Korean).

## Variants

Install a single DLL for zero clutter, or install multiple variants side by side and switch with `Win+Space`.

| Crate | TSF DLL (x64 / x86) | Optional kernel KBD DLL | Windows display name | English layout | `CapsLock` |
| --- | --- | --- | --- | --- | --- |
| `colemakp-capslock-unmapped` | `colemakp_capslock_unmapped.dll` | `colemakp_kr_kbd.dll` | `Colemakp Hangul` | `colemakp` | Passed through untouched |
| `colemak-capslock-unmapped` | `colemak_capslock_unmapped.dll` | `colemak_kr_kbd.dll` | `Colemak Hangul` | `colemak` | Passed through untouched |
| `colemakp-capslock-to-backspace` | `colemakp_capslock_to_backspace.dll` | `colemakp_caps_kr_kbd.dll` | `Colemakp Hangul (Caps->Bksp)` | `colemakp` | Backspace (`Shift+CapsLock` toggles Caps) |
| `colemak-capslock-to-backspace` | `colemak_capslock_to_backspace.dll` | `colemak_caps_kr_kbd.dll` | `Colemak Hangul (Caps->Bksp)` | `colemak` | Backspace (`Shift+CapsLock` toggles Caps) |

## Quickstart

Local builds require Rust **MSRV `1.88+`** and `rustup target add i686-pc-windows-msvc` for 32-bit WOW64 DLLs. Building or verifying the optional native KBD DLLs under `kbd/` requires Visual Studio Build Tools (MSVC x64/x86) and Python 3.10+.

```sh
just --choose
cargo test --workspace
cargo build --workspace
cargo run -p colemak-hangul-win-cli -- simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK
```

Check, build, and verify the optional native kernel KBD DLLs:

```powershell
python kbd/generate_kbd.py --check
pwsh -NoLogo -NoProfile -File kbd/build_kbd.ps1
python kbd/verify_kbd.py
```

Use `--capslock-to-backspace` with `simulate` to test the CapsLock-to-Backspace variants, or inspect any keymap with `keymap --profile <qwerty|colemak|colemakp>`.

## Proof

Verified tests, typing simulation, TSF PE exports, and native KBD DLL checks on Windows 11 (`rustc 1.94.1`, MSRV `1.88+`):

```text
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s  # colemak-hangul-win-core
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s   # colemak-hangul-win-tsf

KeyG               mode=Hangul  committed="" composing=Some('ㅎ')
KeyK               mode=Hangul  committed="" composing=Some('하')
KeyS               mode=Hangul  committed="" composing=Some('한')
KeyR               mode=Hangul  committed="한" composing=Some('ㄱ')
KeyM               mode=Hangul  committed="" composing=Some('그')
KeyF               mode=Hangul  committed="" composing=Some('글')
AltRight           mode=English committed="글" composing=None
Digit1             mode=English committed="!" composing=None
BracketLeft        mode=English committed="{" composing=None
KeyE               mode=English committed="f" composing=None
KeyK               mode=English committed="e" composing=None
Final output: 한글!{fe

# x64 + i686 WOW64 TSF DLLs (8 DLLs)
OK: target/release/colemakp_capslock_unmapped.dll exports ['DllCanUnloadNow', 'DllGetClassObject', 'DllMain', 'DllRegisterServer', 'DllUnregisterServer']
OK: target/i686-pc-windows-msvc/release/colemakp_capslock_unmapped.dll exports ['DllCanUnloadNow', 'DllGetClassObject', 'DllMain', 'DllRegisterServer', 'DllUnregisterServer']
# (... all 4 variants verified on both x64 and x86 with the same 5 entry points)

# python kbd/verify_kbd.py (4 x64 + 4 wow64)
OK: colemak_kr_kbd.dll verified (47/47 colemak keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x14, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemak_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
OK: colemakp_kr_kbd.dll verified (47/47 colemakp keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x14, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemakp_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
OK: colemak_caps_kr_kbd.dll verified (47/47 colemak keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x8, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemak_caps_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
OK: colemakp_caps_kr_kbd.dll verified (47/47 colemakp keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x8, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemakp_caps_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
```

## Manual registration

Automated builds never modify the Windows Registry. To install prebuilt x64 and x86/WOW64 DLLs from GitHub Releases without Rust, Git, or `just` (verifies SHA-256 and clears Mark-of-the-Web before `regsvr32`):

```powershell
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

The default install leaves `LayerDriver KOR` unchanged. To pick a different variant or tag, set environment variables first:

```powershell
$env:COLEMAK_HANGUL_WIN_VARIANT = "colemak-capslock-to-backspace"
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

### Optional: Replace Kernel Korean Base Layout (`LayerDriver KOR`)

On Windows 11, when a Korean TSF IME (`type=1`) is active, the kernel (`win32k`) routes `0x04120412` through `i8042prt\Parameters\LayerDriver KOR` (`kbd103.dll` / `kbd101a.dll` / `kbd101b.dll`). Without replacing it, OS-global hotkeys such as `Win+Shift+S` and password fields (`ES_PASSWORD`, where TSF is disabled) stay on physical QWERTY positions. Opt in to swap `LayerDriver KOR` to the matching native layout. The installer auto-detects `103` / `101a` (101-key Type 1) / `101b` (101-key Type 2, including SharpKeys `Right Alt -> Right Ctrl` setups) from `OriginalLayerDriverKOR` → `LayerDriver KOR` → `OverrideKeyboardSubtype` so Hangul/Hanja key mappings are preserved (the original driver is backed up to `HKLM:\SOFTWARE\ColemakHangulWin\OriginalLayerDriverKOR` and automatically restored by `uninstall.ps1`; **1 reboot or sign-out** is required to apply or revert):

```powershell
$env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

Key installer flags: `-Variant <name>`, `-InstallBaseLayout`, `-BaseLayoutType <auto|103|101a|101b>`, `-SkipWow64`, `-DryRun`, `-Tag <tag>`.

If `Right Alt` (Han/Eng) toggling does not work on an LG Gram or other Korean laptop (`00000412\Layout File` override, SharpKeys `Right Alt -> Right Ctrl`, or `101a`/`101b` ABI mismatch), see [`docs/troubleshooting-right-alt.md`](./docs/troubleshooting-right-alt.md) (in Korean).

From a cloned repository, use the `just` recipes below. Every install recipe self-elevates only the file copy to `C:\Program Files\ColemakHangulWin` (plus `System32`/`SysWOW64` when opted in) and `regsvr32`, keeping existing IMEs such as Nalgaeset intact:

```sh
just install-remote-bin
just install-remote-with-base-layout
just install
just install-with-base-layout
just uninstall
just uninstall-all
```

Per-variant recipes are also available in `just --choose` (for example `just install-remote-colemakp_capslock_unmapped`, `just install-colemakp_capslock_unmapped`, or `just uninstall-colemak_capslock_to_backspace`). For immediate rollback of `LayerDriver KOR` in an elevated PowerShell (followed by a reboot):

```powershell
Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters' -Name 'LayerDriver KOR' -Value 'kbd103.dll'
```

## Development and license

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

Run lint checks before committing, or preview and cut a release:

```sh
cargo clippy --workspace --all-targets -- -D warnings
just gh-release-dry-run
just gh-release
just gh-release-local
```

- Layout specification SSOT and global English-only Windows/Linux implementations (no Right-Alt Hangul toggle): [vimkim/colemakp](https://github.com/vimkim/colemakp)
- Linux Korean sibling implementation: [vimkim/colemak-hangul-linux](https://github.com/vimkim/colemak-hangul-linux)
- Architecture and Windows IME survey: [Windows에서 커스텀 영문 자판(Colemak / Colemakp)과 한글 두벌식 병행 서베이](https://github.com/vimkim/my-docs/blob/main/workflow-tools/2026-12-29-windows-colemak-korean-ime-survey.md)
