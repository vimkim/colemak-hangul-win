<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/hero-light.svg">
    <img src="./assets/readme/hero-light.svg" width="100%" alt="Colemak Hangul Win: Native Windows TSF IME in Rust for Colemak and Colemakp with Korean Dubeolsik">
  </picture>
</p>

<p align="center"><a href="./README.md">한국어</a> · <strong>English</strong></p>

Colemak Hangul Win is a native Windows TSF (Text Services Framework) IME written in Rust. It pairs Colemak or Colemakp English layouts with KS X 5002 Korean Dubeolsik input and `Right Alt` / Hangul-key switching, shipping four immutable DLL variants so users install only what they want with no settings UI or cross-process state sync.

## How it works

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/how-it-works-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/how-it-works-light.svg">
    <img src="./assets/readme/how-it-works-light.svg" width="100%" alt="Architecture dataflow from spec/colemakp.json through colemak-hangul-win-core and colemak-hangul-win-tsf into four immutable Windows TSF DLL variants">
  </picture>
</p>

`colemak-hangul-win-core` generates all 47 ANSI-104 key mappings (plus the 17-key Colemak `VK_*` and scancode shortcut bijection) at build time from the vendored [`spec/colemakp.json`](./spec/colemakp.json) SSOT and runs the Dubeolsik composition automata and `Right Alt` tap/chord logic. `colemak-hangul-win-tsf` wraps that engine as a shared COM `rlib` implementing `ITfTextInputProcessorEx`, `ITfKeyEventSink` (including `OnTestKeyUp` handling for standalone `Right Alt` taps), a thread-local `WH_GETMESSAGE` hook that remaps `Ctrl+*` and `Alt+*` shortcuts to Colemak virtual keys, `ITfEditSession`, and a taskbar `A`/`가` `ITfLangBarItemButton`. Each crate under `crates/variants/` invokes `export_tsf_variant!` to produce an independent DLL with its own CLSID and profile GUID.

## Variants

Install a single DLL for zero clutter, or install multiple variants side by side and switch with `Win+Space`.

| Crate | DLL | Windows display name | English layout | `CapsLock` |
| --- | --- | --- | --- | --- |
| `colemakp-capslock-unmapped` | `colemakp_capslock_unmapped.dll` | `Colemakp Hangul` | `colemakp` | Passed through untouched |
| `colemak-capslock-unmapped` | `colemak_capslock_unmapped.dll` | `Colemak Hangul` | `colemak` | Passed through untouched |
| `colemakp-capslock-to-backspace` | `colemakp_capslock_to_backspace.dll` | `Colemakp Hangul (Caps->Bksp)` | `colemakp` | Backspace (`Shift+CapsLock` toggles Caps) |
| `colemak-capslock-to-backspace` | `colemak_capslock_to_backspace.dll` | `Colemak Hangul (Caps->Bksp)` | `colemak` | Backspace (`Shift+CapsLock` toggles Caps) |

## Quickstart

Browse tasks interactively with `just --choose`, or build, test, and simulate typing directly:

```sh
just --choose
cargo test --workspace
cargo build --workspace
cargo run -p colemak-hangul-win-cli -- simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK
```

Use `--capslock-to-backspace` with `simulate` to test the CapsLock-to-Backspace variants, or inspect any keymap with `keymap --profile <qwerty|colemak|colemakp>`.

## Proof

Verified workspace test, typing simulation, and PE export output on Windows (`rustc 1.85.1`):

```text
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s  # colemak-hangul-win-core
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

OK: colemak_capslock_unmapped.dll exports ['DllCanUnloadNow', 'DllGetClassObject', 'DllMain', 'DllRegisterServer', 'DllUnregisterServer']
OK: colemakp_capslock_unmapped.dll exports ['DllCanUnloadNow', 'DllGetClassObject', 'DllMain', 'DllRegisterServer', 'DllUnregisterServer']
OK: colemak_capslock_to_backspace.dll exports ['DllCanUnloadNow', 'DllGetClassObject', 'DllMain', 'DllRegisterServer', 'DllUnregisterServer']
OK: colemakp_capslock_to_backspace.dll exports ['DllCanUnloadNow', 'DllGetClassObject', 'DllMain', 'DllRegisterServer', 'DllUnregisterServer']
```

## Manual registration

Automated builds never modify the Windows Registry. To install a prebuilt DLL from GitHub Releases without Rust, Git, or `just` (verifies SHA-256 and clears Mark-of-the-Web before `regsvr32`):

```powershell
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

To pick a different variant or tag with the one-liner, set environment variables first:

```powershell
$env:COLEMAK_HANGUL_WIN_VARIANT = "colemak-capslock-to-backspace"
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

From a cloned repository, download and install without building locally using `just install-remote-bin` (or `just install-remote-<variant>`), or build and install locally with `just install`. Both x64 and 32-bit (WOW64, e.g., KakaoTalk) TSF DLLs are installed automatically. Every install recipe self-elevates only the copy to `C:\Program Files\ColemakHangulWin` and `regsvr32`, keeping existing IMEs such as Nalgaeset intact:

```sh
just install-remote-bin
just install
just uninstall
just uninstall-all
```

### Optional: Replace Kernel Korean Base Layout (`LayerDriver KOR`)

On Windows 11, when a Korean TSF IME (`type=1`) is active, the kernel (`win32k`) routes `0x04120412` through `i8042prt\Parameters\LayerDriver KOR` (`kbd103.dll`). Without replacing it, OS-global hotkeys such as `Win+Shift+S` and password fields (`ES_PASSWORD`, where TSF is disabled) stay on physical QWERTY positions. Opt in to `-InstallBaseLayout` to swap `LayerDriver KOR` to the matching Colemak/Colemakp `kbd103`-compatible native layout (the original driver is backed up to `HKLM:\SOFTWARE\ColemakHangulWin\OriginalLayerDriverKOR` and automatically restored by `uninstall.ps1`; **1 reboot or sign-out** is required to apply or revert):

```powershell
$env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

From a cloned repository, run `just install-with-base-layout` or `just install-remote-with-base-layout`.

Per-variant recipes are also available in `just --choose` (for example `just install-remote-colemakp_capslock_unmapped`, `just install-colemakp_capslock_unmapped`, or `just uninstall-colemak_capslock_to_backspace`). When multiple variants are registered, switch between them using Windows `Win+Space`.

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
  generate_kbd.py                        # Generate kbd103-compatible 0412 KBD C sources
  build_kbd.ps1                          # Build x64 and wow64 native KBD DLLs via MSVC
  verify_kbd.py                          # Verify PE native flags, KBDTABLES, and KBDNLSTABLES
  src/                                   # Generated C sources, header, and .def
.github/workflows/
  ci.yml                                 # Windows test, clippy, release build, and PE export check
  release.yml                            # Hybrid tag-triggered Windows release workflow
scripts/
  install.ps1                            # Local build-and-register helper
  install-release.ps1                    # Zero-build GitHub Release installer (SHA-256 + Unblock-File)
  release.ps1                            # Hybrid release helper (CI tag push or local gh upload)
  uninstall.ps1                          # Unregister and remove variant DLL(s)
  ime-prune.ps1                          # Prune other IMEs and flush ghost layouts
assets/readme/                           # Light/dark Pure SVGs and diagram source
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
