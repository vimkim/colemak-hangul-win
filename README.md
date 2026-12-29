# Colemak KRW

A native Windows TSF (Text Services Framework) IME written in Rust providing Colemak-family English layouts alongside Korean Dubeolsik input and native `Right Alt` / Hangul-key switching.

## Layout Profiles

- **`colemak`** — Colemak for Korean Windows Users
- **`colemakp`** — Colemak for Korean Windows Programmers (vendored SSOT at [`spec/colemakp.json`](./spec/colemakp.json), synced from [vimkim/colemakp](https://github.com/vimkim/colemakp) v1.0.0)

## Workspace Structure

```text
spec/
  colemakp.json          # Vendored ANSI-104 SSOT (47 keys)
crates/
  colemak-krw-core/      # Pure Rust SSOT keymaps, Dubeolsik automata, InputEngine
  colemak-krw-tsf/       # Windows TSF COM cdylib (colemak_krw_tsf.dll)
  colemak-krw-cli/       # Terminal keymap inspector and typing simulator
```

## Build, Test, and CLI Usage

```sh
cargo test --workspace
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings

cargo run -p colemak-krw-cli -- keymap --profile colemakp
cargo run -p colemak-krw-cli -- simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK
```

## Manual TSF DLL Registration (Optional)

The workspace build produces `target/debug/colemak_krw_tsf.dll` (or `target/release/colemak_krw_tsf.dll`). Automated builds never touch the Windows Registry. To test registration manually from an elevated prompt:

```sh
regsvr32 target\release\colemak_krw_tsf.dll
# To unregister:
regsvr32 /u target\release\colemak_krw_tsf.dll
```

## Background & Design Survey

- [Windows에서 커스텀 영문 자판(Colemak / Colemakp)과 한글 두벌식 병행 서베이](https://github.com/vimkim/my-docs/blob/main/workflow-tools/2026-12-29-windows-colemak-korean-ime-survey.md)
