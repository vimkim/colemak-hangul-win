<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/hero-light.svg">
    <img src="./assets/readme/hero-light.svg" width="100%" alt="Colemak Hangul Win: Rust 기반 네이티브 Windows TSF IME">
  </picture>
</p>

<p align="center"><strong>한국어</strong> · <a href="./README.en.md">English</a></p>

Colemak Hangul Win은 Rust로 작성한 네이티브 Windows TSF(Text Services Framework) 입력기입니다. Colemak / Colemakp 영문 배열과 KS X 5002 한글 두벌식, `Right Alt` 및 한영키 전환을 하나의 입력기 안에서 처리하며, 64비트와 32비트(WOW64) 앱을 모두 지원합니다. 설정 UI나 프로세스 간 상태 동기화 없이 원하는 조합만 등록할 수 있도록 4개의 불변 DLL 변형으로 배포합니다.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/demo-dark.gif">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/demo-light.gif">
    <img src="./assets/readme/demo-light.gif" width="100%" alt="Colemakp Hangul 데모: 두벌식 한글 조합, 한글 모드 기호 반전({), Right Alt 한영 전환, Colemakp 영문 입력">
  </picture>
</p>

## 동작 구조

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/how-it-works-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/how-it-works-light.svg">
    <img src="./assets/readme/how-it-works-light.svg" width="100%" alt="spec/colemakp.json에서 colemak-hangul-win-core와 colemak-hangul-win-tsf를 거쳐 4개 불변 Windows TSF DLL로 이어지는 아키텍처">
  </picture>
</p>

전체 구조는 세 계층으로 나뉩니다. `colemak-hangul-win-core`는 [`spec/colemakp.json`](./spec/colemakp.json) SSOT에서 빌드 시점에 ANSI-104 47키 맵과 17키 Colemak `VK_*`/스캔코드 단축키 매핑을 생성하고, 두벌식 오토마타, `colemakp` 변형의 한글 모드 13개 기호/숫자 키(`` `1234567890 `` + `[ ]`) Shift 반전 일관성, 조합 중 `Space` 원자적 커밋, `Right Alt` 탭/조합 판정 로직을 실행합니다. `colemak-hangul-win-tsf`는 이를 x64 및 32비트(WOW64) COM `rlib`로 감싸 `ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfDisplayAttributeProvider`, `fInterimChar` 선택 영역과 `Ok(TF_E_SYNCHRONOUS)` 비동기 재시도를 포함한 `ITfEditSession`(카카오톡/CUAS 호환), `Ctrl+*`/`Alt+*` 단축키용 스레드 로컬 `WH_GETMESSAGE` 훅, 작업 표시줄 `A`/`가` `ITfLangBarItemButton`을 제공합니다. OS 전역 단축키(`Win+Shift+S` 등)와 비밀번호 입력칸(`ES_PASSWORD`)까지 Colemak 위치로 맞추려면 `kbd/`의 `kbd103.dll` 호환 네이티브 KBD DLL로 `LayerDriver KOR`을 교체하는 옵트인 설치 옵션을 선택합니다.

한글 조합 표시는 `ITfDisplayAttributeProvider`로 밑줄 속성을 제공하지만, 카카오톡/CUAS 받침 호환을 위해 `fInterimChar` 선택 영역을 유지하므로 Windows 11 메모장 등 일부 RichEdit 앱에서는 밑줄 대신 네모 블록 형태로 보일 수 있습니다. 세부 설계와 Windows 11 호환성 노트는 [`docs/windows-architecture.md`](./docs/windows-architecture.md)에서 확인할 수 있습니다.

## 제공 변형

원하는 DLL 하나만 등록해 깔끔하게 쓰거나, 여러 변형을 함께 설치한 뒤 Windows 기본 전환(`Win+Space`)으로 오갈 수 있습니다.

| 크레이트 | TSF DLL (x64 / x86) | 옵션 커널 KBD DLL | Windows 표시 이름 | 영문 배열 | `CapsLock` |
| --- | --- | --- | --- | --- | --- |
| `colemakp-capslock-unmapped` | `colemakp_capslock_unmapped.dll` | `colemakp_kr_kbd.dll` | `Colemakp Hangul` | `colemakp` | 건드리지 않음 (OS 그대로 통과) |
| `colemak-capslock-unmapped` | `colemak_capslock_unmapped.dll` | `colemak_kr_kbd.dll` | `Colemak Hangul` | `colemak` | 건드리지 않음 (OS 그대로 통과) |
| `colemakp-capslock-to-backspace` | `colemakp_capslock_to_backspace.dll` | `colemakp_caps_kr_kbd.dll` | `Colemakp Hangul (Caps->Bksp)` | `colemakp` | Backspace (`Shift+CapsLock`은 Caps) |
| `colemak-capslock-to-backspace` | `colemak_capslock_to_backspace.dll` | `colemak_caps_kr_kbd.dll` | `Colemak Hangul (Caps->Bksp)` | `colemak` | Backspace (`Shift+CapsLock`은 Caps) |

## 빠른 시작

로컬 빌드에는 Rust **MSRV `1.88+`**가 필요하며, 32비트(WOW64) DLL 빌드 시 `rustup target add i686-pc-windows-msvc`를 추가합니다. `kbd/` 네이티브 KBD DLL을 직접 빌드·검증하려면 Visual Studio Build Tools(MSVC x64/x86)와 Python 3.10+가 필요합니다.

```sh
just --choose
cargo test --workspace
cargo build --workspace
cargo run -p colemak-hangul-win-cli -- simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK
```

커널 KBD DLL 생성물 확인, 빌드, 검증 명령은 다음과 같습니다.

```powershell
python kbd/generate_kbd.py --check
pwsh -NoLogo -NoProfile -File kbd/build_kbd.ps1
python kbd/verify_kbd.py
```

`CapsLock`→`Backspace` 변형은 `simulate`에 `--capslock-to-backspace` 플래그를 붙여 확인하고, 전체 키맵은 `keymap --profile <qwerty|colemak|colemakp>`로 조회합니다.

## 실행 결과

Windows 11(`rustc 1.94.1`, MSRV `1.88+`)에서 검증한 테스트, 시뮬레이션, TSF PE export, 네이티브 KBD DLL 검증 결과입니다.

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
# (... 4개 변형 x x64/x86 전체 동일 5개 진입점 확인)

# python kbd/verify_kbd.py (x64 4개 + wow64 4개)
OK: colemak_kr_kbd.dll verified (47/47 colemak keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x14, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemak_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
OK: colemakp_kr_kbd.dll verified (47/47 colemakp keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x14, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemakp_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
OK: colemak_caps_kr_kbd.dll verified (47/47 colemak keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x8, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemak_caps_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
OK: colemakp_caps_kr_kbd.dll verified (47/47 colemakp keys, AltGr=off, KBD_VERSION=1, dwType=8/6, CapsLock_VK=0x8, E0_38=0x01A5, E0_F1=0x0519, E0_F2=0x0515, NLS=ok)
OK: wow64/colemakp_caps_kr_kbd.dll PE native (subsystem=1, checksum!=0, .data)
```

## 수동 등록 및 해제

빌드 과정은 Windows 레지스트리를 건드리지 않습니다. Rust, Git, `just` 없이 GitHub Releases의 사전 빌드 DLL을 바로 설치하려면 PowerShell에서 아래 한 줄을 실행합니다(SHA-256 검증 및 `Unblock-File` 후 x64/x86 `regsvr32` 등록). 기본 설치는 `LayerDriver KOR`을 변경하지 않습니다.

```powershell
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

다른 변형이나 특정 태그를 받으려면 환경 변수를 먼저 지정합니다.

```powershell
$env:COLEMAK_HANGUL_WIN_VARIANT = "colemak-capslock-to-backspace"
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

### 선택 옵션: 커널 한국어 기본 레이아웃 (`LayerDriver KOR`) 교체

Windows 11은 한국어 TSF IME(`type=1`) 활성 시 커널(`win32k`)이 `i8042prt\Parameters\LayerDriver KOR`(`kbd103.dll` / `kbd101a.dll` / `kbd101b.dll`)을 통해 `0x04120412` 기본 배열을 처리하므로, 기본 설치만으로는 `Win+Shift+S` 같은 OS 전역 단축키와 TSF가 꺼지는 비밀번호 입력칸(`ES_PASSWORD`)이 물리 QWERTY 위치로 동작합니다. 두 곳 모두 Colemak/Colemakp 위치로 쓰려면 옵트인 플래그를 지정합니다. 설치 스크립트는 기존 `OriginalLayerDriverKOR` → `LayerDriver KOR` → `OverrideKeyboardSubtype` 순으로 `103` / `101a`(101키 종류 1) / `101b`(101키 종류 2, SharpKeys `Right Alt → Right Ctrl` 환경 포함) ABI를 자동 감지해 한/영·한자 키 매핑을 보존합니다(원본 드라이버는 `HKLM:\SOFTWARE\ColemakHangulWin\OriginalLayerDriverKOR`에 백업되고 `uninstall.ps1` 실행 시 자동 복구되며, 적용/복구에 **재부팅 또는 로그아웃 1회**가 필요합니다):

```powershell
$env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
```

주요 설치 플래그: `-Variant <name>`, `-InstallBaseLayout`, `-BaseLayoutType <auto|103|101a|101b>`, `-SkipWow64`, `-DryRun`, `-Tag <tag>`.

LG Gram 등 한국어 노트북에서 `Right Alt`(한/영) 전환이 안 될 때(`00000412\Layout File` 덮어쓰기, SharpKeys `Right Alt → Right Ctrl`, `101a`/`101b` ABI 불일치)는 [`docs/troubleshooting-right-alt.md`](./docs/troubleshooting-right-alt.md)를 참고하세요.

저장소를 클론한 상태에서는 아래 `just` 레시피를 사용합니다. 모든 설치 레시피는 `C:\Program Files\ColemakHangulWin`(및 옵트인 시 `System32`/`SysWOW64`) 복사와 `regsvr32` 단계만 UAC로 권한을 요청하며 기존 입력기(날개셋 등)는 그대로 유지됩니다.

```sh
just install-remote-bin
just install-remote-with-base-layout
just install
just install-with-base-layout
just uninstall
just uninstall-all
```

개별 변형 레시피(`just install-remote-colemakp_capslock_unmapped`, `just install-colemakp_capslock_unmapped`, `just uninstall-colemak_capslock_to_backspace` 등)도 `just --choose`에서 선택할 수 있습니다. `LayerDriver KOR` 교체 후 긴급히 원래대로 돌려야 한다면 관리자 PowerShell에서 아래 명령을 실행한 뒤 재부팅합니다.

```powershell
Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters' -Name 'LayerDriver KOR' -Value 'kbd103.dll'
```

## 개발 및 라이선스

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

커밋 전 린트를 실행하거나 릴리스를 미리보기 및 배포합니다.

```sh
cargo clippy --workspace --all-targets -- -D warnings
just gh-release-dry-run
just gh-release
just gh-release-local
```

- 배열 명세 SSOT 및 영문 전용 구현(Right Alt 한영 전환 없음, Windows/Linux): [vimkim/colemakp](https://github.com/vimkim/colemakp)
- Linux 한글 자매 프로젝트: [vimkim/colemak-hangul-linux](https://github.com/vimkim/colemak-hangul-linux)
- 아키텍처 및 Windows IME 서베이: [Windows에서 커스텀 영문 자판(Colemak / Colemakp)과 한글 두벌식 병행 서베이](https://github.com/vimkim/my-docs/blob/main/workflow-tools/2026-12-29-windows-colemak-korean-ime-survey.md)
