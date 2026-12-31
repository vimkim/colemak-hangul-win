<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/hero-light.svg">
    <img src="./assets/readme/hero-light.svg" width="100%" alt="Colemak Hangul Win: Rust 기반 네이티브 Windows TSF IME">
  </picture>
</p>

<p align="center"><strong>한국어</strong> · <a href="./README.en.md">English</a></p>

Colemak 또는 Colemakp 영문 자판과 한글 두벌식을 Windows 입력기 하나로 묶었습니다. `Right Alt`(한영키)로 한영을 바로 전환하고, 64비트 앱은 물론 카카오톡 같은 32비트 앱에서도 그대로 동작합니다. 백그라운드 상주 프로그램이나 별도 설정 창이 없고, 기존에 쓰던 입력기도 지우지 않습니다.

> [!TIP]
> **Linux 사용자라면** 자매 프로젝트 [vimkim/colemak-hangul-linux](https://github.com/vimkim/colemak-hangul-linux)를 참고해 보세요. Ubuntu, Rocky Linux, Fedora, Arch Linux 등 여러 배포판과 `fcitx5`/`kime` 환경에서 시스템 파일 수정 없이 같은 키 배열과 `Right Alt` 한영 전환을 쓸 수 있습니다.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/demo-dark.gif">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/demo-light.gif">
    <img src="./assets/readme/demo-light.gif" width="100%" alt="Colemakp Hangul 데모: 두벌식 한글 조합, 한글 모드 기호 반전({), Right Alt 한영 전환, Colemakp 영문 입력">
  </picture>
</p>

## 만든 배경

Windows에서 Colemak과 두벌식 한글을 함께 쓰려고 여러 조합을 시도해 봤습니다. 제작자는 2015년부터 MSKLC 1.4와 날개셋 입력기 조합으로 `colemakp`를 써 왔지만, 2026년 12월부터 발생한 Windows 버그로 기존 방식이 제대로 동작하지 않게 되면서 결국 Rust로 네이티브 Windows TSF 한글 입력기를 직접 만들었습니다.

Windows 기본 한글 IME 조합과 달리 한국어 단일 입력기 안에서 `Right Alt`(한/영) 키로 Colemak/Colemakp과 KS X 5002 두벌식을 바로 전환합니다. 한글 입력 상태에서도 `Ctrl`/`Alt` 단축키가 QWERTY가 아닌 Colemak 위치 기준으로 동작하고, 복잡한 설정 없이 기본 Windows 한글 IME와 가장 가까운 사용감을 줍니다. Windows와 Linux 실사용을 바탕으로 오픈소스로 유지보수하고 있으며, 버그 제보나 기능 개선 요청은 [GitHub Issues](https://github.com/vimkim/colemak-hangul-win/issues)에 남겨 주세요.

## 나에게 맞는 옵션 고르기

설치 전에 아래 세 가지만 정하면 됩니다.

1. **영문 자판**:
   - `Colemak`: 표준 Colemak 배열입니다. 숫자와 기호는 평소처럼 입력합니다.
   - `Colemakp`: Colemak을 바탕으로 숫자 줄과 `[ ]` 키의 Shift 상태를 뒤집었습니다. Shift 없이 `! @ # { }` 같은 기호를 바로 치고, `1 2 3 [ ]`는 Shift를 눌러 입력합니다. 한글 모드에서도 똑같이 동작합니다.
2. **`CapsLock` 키 동작**:
   - 그대로 두기 (`capslock-unmapped`): `CapsLock` 키를 건드리지 않습니다.
   - Backspace로 쓰기 (`capslock-to-backspace`): `CapsLock`을 누르면 지우기로 동작하고, 대소문자 고정은 `Shift+CapsLock`으로 바뀝니다.
3. **시스템 기본 레이아웃 교체 여부 (선택, `COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"`)**:
   - **필요 없는 경우 (기본값, 재부팅 없음)**: Chrome, 카카오톡, 메모장, VS Code 같은 일반 앱과 `Ctrl+C`/`Ctrl+V`/`Ctrl+F` 단축키만 쓰면 기본 설치로 충분합니다.
   - **켜면 좋은 경우 (재부팅 또는 로그아웃 1회 필요)**: `Win+Shift+S` 같은 Windows 전역 단축키와 비밀번호 입력칸까지 Colemak 위치로 맞추고 싶을 때 켭니다. 설치할 때 기존 드라이버를 자동 백업하고, 삭제할 때 원래대로 되돌립니다.

아래 표에서 원하는 `COLEMAK_HANGUL_WIN_VARIANT` 값을 고르세요. 여러 개를 나란히 설치하고 `Win+Space`로 오갈 수도 있습니다.

| `COLEMAK_HANGUL_WIN_VARIANT` | Windows 표시 이름 | 영문 자판 | `CapsLock` 동작 | 추천 대상 |
| --- | --- | --- | --- | --- |
| `colemakp-capslock-unmapped` | `Colemakp Hangul` | Colemakp | 그대로 둠 | 기본값. 기호를 자주 치고 `CapsLock`은 바꾸고 싶지 않은 분 |
| `colemak-capslock-unmapped` | `Colemak Hangul` | Colemak | 그대로 둠 | 표준 Colemak과 일반 숫자/기호 입력을 원하는 분 |
| `colemakp-capslock-to-backspace` | `Colemakp Hangul (Caps->Bksp)` | Colemakp | Backspace (`Shift+CapsLock`으로 Caps 전환) | 기호 입력이 잦고 `CapsLock`을 Backspace로 쓰는 분 |
| `colemak-capslock-to-backspace` | `Colemak Hangul (Caps->Bksp)` | Colemak | Backspace (`Shift+CapsLock`으로 Caps 전환) | 표준 Colemak과 `CapsLock` Backspace를 함께 쓰는 분 |

## 설치 방법

Rust, Git 같은 개발 도구는 필요 없습니다. Windows에 기본으로 들어 있는 PowerShell만 있으면 됩니다.

1. 시작 메뉴에서 **PowerShell**을 엽니다. 관리자 모드로 열지 않아도 되며, 등록 단계에서만 권한 확인(UAC) 창이 한 번 뜹니다.
2. 아래 명령 묶음 중 원하는 **하나**를 복사해 붙여 넣고 Enter를 누릅니다.

   - **기본 설치** (`colemakp-capslock-unmapped`, 재부팅 없음):

     ```powershell
     irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
     ```

   - **다른 옵션으로 설치** (표의 값으로 바꿔 실행):

     ```powershell
     $env:COLEMAK_HANGUL_WIN_VARIANT = "colemak-capslock-to-backspace"
     irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
     ```

   - **전역 단축키(`Win+Shift+S`)와 비밀번호 입력칸까지 적용** (재부팅 또는 로그아웃 1회 필요):

     ```powershell
     $env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"
     irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/install-release.ps1 | iex
     ```

   두 옵션을 함께 쓰려면 `$env:COLEMAK_HANGUL_WIN_VARIANT` 줄과 `$env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT = "1"` 줄을 같이 먼저 실행한 뒤 `irm ... | iex`를 실행합니다.

3. UAC 창이 뜨면 **예**를 누릅니다. 스크립트가 GitHub Releases에서 64비트/32비트 파일을 받아 SHA-256 검증과 다운로드 차단 해제(`Unblock-File`)를 마친 뒤 등록합니다.
4. 작업 표시줄이나 `Win+Space`로 새 입력기를 선택합니다.

> **참고**: 설치하기 전에 이미 열어 둔 앱(카카오톡, 브라우저 등)은 새 입력기를 바로 불러오지 못할 수 있습니다. 해당 앱을 완전히 종료했다가 다시 열거나 Windows에서 한 번 로그아웃 후 다시 로그인하세요. 카카오톡은 창 오른쪽 위 `X` 버튼을 눌러도 트레이에 숨기만 하므로, 작업 표시줄 오른쪽 트레이 아이콘에서 우클릭해 완전히 종료한 뒤 다시 실행해야 합니다.

## 사용 팁과 삭제 방법

- **일상 사용**: `Right Alt`(또는 한/영 키)를 눌러 영문과 한글을 전환합니다. 작업 표시줄의 `A` / `가` 표시로 현재 상태를 확인합니다.
- **다른 입력기 정리 (선택)**: 기존 입력기는 그대로 남아 있습니다. 안 쓰는 입력기를 지우려면 Windows 설정(`시간 및 언어 > 언어 및 지역 > 한국어 > 언어 옵션`)에서 직접 제거하거나, 저장소를 클론한 폴더에서 `just ime-prune`을 실행합니다.
- **LG Gram 등 한국어 노트북에서 `Right Alt` 전환이 안 될 때**: [`docs/troubleshooting-right-alt.md`](./docs/troubleshooting-right-alt.md)의 점검 순서와 해결 방법을 확인하세요.
- **Windows 11 메모장에서 한글 조합 중 점선 밑줄 대신 네모 박스가 보일 때**: 정상 동작입니다. 카카오톡 같은 32비트 앱에서 받침 조합이 끊기지 않도록 임시 문자 선택 영역(`fInterimChar`)을 유지하기 때문에 메모장에서는 밑줄 대신 블록으로 표시됩니다.

저장소를 클론하지 않아도 PowerShell에서 아래 두 줄을 실행하면 설치된 모든 변형을 한 번에 지우고, 시스템 기본 레이아웃을 바꾼 경우 원래 드라이버까지 복원합니다(재부팅 또는 로그아웃 1회 필요). 한 가지 변형만 지우려면 `-All` 대신 `-Variant <이름>`을 넘깁니다.

```powershell
irm https://raw.githubusercontent.com/vimkim/colemak-hangul-win/main/scripts/uninstall.ps1 -OutFile "$env:TEMP\colemak-uninstall.ps1"
powershell -NoProfile -ExecutionPolicy Bypass -File "$env:TEMP\colemak-uninstall.ps1" -All
```

시스템 기본 레이아웃(`LayerDriver KOR`)을 교체한 뒤 긴급히 원래대로 돌려야 한다면, 관리자 PowerShell에서 아래 명령을 실행하고 재부팅합니다.

```powershell
Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters' -Name 'LayerDriver KOR' -Value 'kbd103.dll'
```

## 동작 구조

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/how-it-works-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="./assets/readme/how-it-works-light.svg">
    <img src="./assets/readme/how-it-works-light.svg" width="100%" alt="spec/colemakp.json에서 colemak-hangul-win-core와 colemak-hangul-win-tsf를 거쳐 4개 불변 Windows TSF DLL로 이어지는 아키텍처">
  </picture>
</p>

구조는 세 계층으로 나뉩니다. `colemak-hangul-win-core`는 [`spec/colemakp.json`](./spec/colemakp.json) SSOT에서 빌드 시점에 ANSI-104 47키 맵과 17키 Colemak `VK_*`/스캔코드 단축키 매핑을 만들고, 두벌식 오토마타와 `colemakp` 한글 모드 13키(`` `1234567890 `` + `[ ]`) Shift 반전, 조합 중 `Space` 원자적 커밋, `Right Alt` 탭/조합 판정을 담당합니다. `colemak-hangul-win-tsf`는 이를 x64 및 32비트(WOW64) COM `rlib`로 감싸 `ITfTextInputProcessorEx`, `ITfKeyEventSink`, `ITfDisplayAttributeProvider`, `fInterimChar` 선택 영역 및 `Ok(TF_E_SYNCHRONOUS)` 비동기 재시도를 포함한 `ITfEditSession`(카카오톡/CUAS 호환), `Ctrl+*`/`Alt+*` 단축키용 스레드 로컬 `WH_GETMESSAGE` 훅, 작업 표시줄 `A`/`가` `ITfLangBarItemButton`을 구현합니다.

옵트인 기본 레이아웃 설치(`-InstallBaseLayout`)를 켜면 `kbd/`의 네이티브 KBD DLL로 `LayerDriver KOR`을 교체합니다. 이때 설치 스크립트는 `OriginalLayerDriverKOR` -> `LayerDriver KOR` -> `OverrideKeyboardSubtype` 순으로 `103` / `101a`(101키 종류 1) / `101b`(101키 종류 2) ABI를 자동 감지해 한/영·한자 키 매핑을 보존하고, `00000412\Layout File`이 `KBDKOR.DLL`이 아닌 값으로 덮어써져 있으면 백업 후 복원합니다. 세부 설계와 호환성 노트는 [`docs/windows-architecture.md`](./docs/windows-architecture.md)에서 확인할 수 있습니다.

## 개발 및 직접 빌드

### 변형별 크레이트 및 DLL 매핑

| 크레이트 | TSF DLL (x64 / x86) | 옵션 커널 KBD DLL | Windows 표시 이름 |
| --- | --- | --- | --- |
| `colemakp-capslock-unmapped` | `colemakp_capslock_unmapped.dll` | `colemakp_kr_kbd.dll` | `Colemakp Hangul` |
| `colemak-capslock-unmapped` | `colemak_capslock_unmapped.dll` | `colemak_kr_kbd.dll` | `Colemak Hangul` |
| `colemakp-capslock-to-backspace` | `colemakp_capslock_to_backspace.dll` | `colemakp_caps_kr_kbd.dll` | `Colemakp Hangul (Caps->Bksp)` |
| `colemak-capslock-to-backspace` | `colemak_capslock_to_backspace.dll` | `colemak_caps_kr_kbd.dll` | `Colemak Hangul (Caps->Bksp)` |

### 빌드 요구 사항

- Rust **MSRV `1.88+`** (`edition = "2024"`)
- 32비트(WOW64) DLL 빌드 시 `rustup target add i686-pc-windows-msvc`
- `kbd/` 네이티브 KBD DLL 직접 빌드 및 검증 시 Visual Studio Build Tools(MSVC x64/x86)와 Python 3.10+

### 설치, 제거 및 릴리스 `just` 레시피

```sh
just install-remote-bin
just install-remote-with-base-layout
just install
just install-with-base-layout
just uninstall
just uninstall-all
just ime-prune
```

개별 변형 레시피(`just install-remote-colemakp_capslock_unmapped`, `just install-colemakp_capslock_unmapped`, `just uninstall-colemak_capslock_to_backspace` 등)와 릴리스 명령(`just gh-release-dry-run`, `just gh-release`, `just gh-release-local`)도 `just --choose`에서 고를 수 있습니다.

### 주요 설치 스크립트 플래그

- `scripts/install-release.ps1` / `scripts/install.ps1` 공통: `-Variant <name>`, `-InstallBaseLayout`, `-BaseLayoutType <auto|103|101a|101b>`, `-SkipWow64`
- `scripts/install-release.ps1` 전용: `-DryRun`, `-Tag <tag>` (환경 변수 `COLEMAK_HANGUL_WIN_VARIANT`, `COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT`, `COLEMAK_HANGUL_WIN_BASE_LAYOUT_TYPE`, `COLEMAK_HANGUL_WIN_TAG` 지원)

### 테스트, 린트 및 시뮬레이션

```sh
just --choose
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo run -p colemak-hangul-win-cli -- simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK
```

`CapsLock` Backspace 변형은 `simulate`에 `--capslock-to-backspace`를 붙여 확인하고, 전체 키맵은 `keymap --profile <qwerty|colemak|colemakp>`로 조회합니다.

커널 KBD DLL 생성물 확인, 빌드, 검증 명령은 아래와 같습니다.

```powershell
python kbd/generate_kbd.py --check
pwsh -NoLogo -NoProfile -File kbd/build_kbd.ps1
python kbd/verify_kbd.py
```

### 검증 요약

- `colemak-hangul-win-core`: `26 passed`
- `colemak-hangul-win-tsf`: `10 passed`
- CLI 시뮬레이션 (`simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK`): `한글!{fe`
- TSF DLL PE export (4개 변형 x x64/x86 = 8개 DLL): `DllCanUnloadNow`, `DllGetClassObject`, `DllMain`, `DllRegisterServer`, `DllUnregisterServer`
- `kbd/verify_kbd.py`: `103` 기준 x64 4개와 wow64 4개 PE 네이티브 플래그, `KBDTABLES`, `KBDNLSTABLES` 검증 (`kbd/src/`에 `101a`/`101b` 생성 소스 포함)

### 디렉터리 구조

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

### 관련 프로젝트

- 배열 명세 SSOT 및 영문 전용 구현 (Right Alt 한영 전환 없음, Windows/Linux): [vimkim/colemakp](https://github.com/vimkim/colemakp)
- Linux 한글 자매 프로젝트: [vimkim/colemak-hangul-linux](https://github.com/vimkim/colemak-hangul-linux)
- 아키텍처 및 Windows IME 서베이: [Windows에서 커스텀 영문 자판(Colemak / Colemakp)과 한글 두벌식 병행 서베이](https://github.com/vimkim/my-docs/blob/main/workflow-tools/2026-12-29-windows-colemak-korean-ime-survey.md)
